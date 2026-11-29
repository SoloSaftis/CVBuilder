//! A look over a PDF's raw bytes before any PDF reader opens it (175).
//!
//! pdf-extract (through lopdf) and hayro unpack a PDF's streams in full and without a limit: a
//! crafted file of a few megabytes can unpack to many gigabytes and take all the memory, and a
//! reader on its own thread can be stopped waiting for, but not made to give memory back. So
//! every stream is first unpacked here with a cap, counted and thrown away, and a file whose
//! streams would unpack to more than a CV ever holds, or that has more objects or streams than a
//! CV ever has, is refused before the readers see it.
//!
//! The look is meant to see at least what the readers see:
//! - every `stream` keyword in the file is looked at, whatever the cross-reference table says;
//! - each stream is unpacked through the filters its dictionary names (Flate, LZW, ASCII85,
//!   ASCIIHex and RunLength, in any chain, also when the filter is given by reference), with the
//!   same fallbacks the readers use for broken Flate data;
//! - a stream whose filters cannot be told is still unpacked when its data looks like Flate;
//! - an encrypted PDF that opens without a password is decrypted (with lopdf's own code) before
//!   its streams are unpacked;
//! - every unpacked layer counts, so many small layers cannot add up to a long wait.
use std::borrow::Cow;
use std::collections::HashMap;
use std::io::{Read, Write};
use std::sync::LazyLock;

use lopdf::{Dictionary, EncryptionState, Object, StringFormat};
use regex::bytes::Regex;

/// The most one stream may unpack to. A full A4 page scanned at 300 dpi in colour is about 26 MB;
/// a PDF of more than 50 MB is refused before it gets here anyway.
pub(crate) const MAX_STREAM: u64 = 32 << 20;
/// The most all of a file's streams (and every layer of them) may unpack to together.
pub(crate) const MAX_TOTAL: u64 = 128 << 20;
/// Objects in a file, counting those packed in object streams. A CV has a few thousand at most.
pub(crate) const MAX_OBJECTS: u64 = 200_000;
/// Streams in a file.
pub(crate) const MAX_STREAMS: usize = 50_000;
/// Filters on one stream.
const MAX_LAYERS: usize = 8;
/// How deep this module's own reader goes into nested arrays and dictionaries.
const MAX_DEPTH: usize = 32;
/// Values this module's own reader reads in one dictionary, and in the whole file.
const MAX_ITEMS: usize = 20_000;
const MAX_ITEMS_TOTAL: usize = 4_000_000;

/// Why a PDF is refused. The person sees one plain message for all of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refused {
    /// A stream, or all of them together, would unpack to more than is safe.
    TooMuchData,
    /// More objects or streams than any CV has.
    TooManyObjects,
    /// The file says it is encrypted, but how cannot be read.
    BadEncryption,
}

static HEADER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?-u)\b(\d{1,10})[\x00\t\n\x0C\r ]+(\d{1,5})[\x00\t\n\x0C\r ]+obj\b").expect("regex"));

fn is_ws(b: u8) -> bool {
    matches!(b, 0 | 9 | 10 | 12 | 13 | 32)
}

fn is_delim(b: u8) -> bool {
    matches!(b, b'(' | b')' | b'<' | b'>' | b'[' | b']' | b'{' | b'}' | b'/' | b'%')
}

/// Where a keyword starts, everywhere in the file.
fn find_all(hay: &[u8], needle: &str) -> Vec<usize> {
    let finder = Regex::new(&regex::escape(needle)).expect("regex");
    finder.find_iter(hay).map(|m| m.start()).collect()
}

/// A small reader of PDF values (numbers, names, strings, arrays, dictionaries, references),
/// with limits on depth and size; enough for stream dictionaries, trailers and the encryption
/// dictionary.
struct Values<'a> {
    b: &'a [u8],
    pos: usize,
    items: usize,
}

impl<'a> Values<'a> {
    fn at(b: &'a [u8], pos: usize) -> Self {
        Values { b, pos, items: 0 }
    }

    fn peek(&self) -> Option<u8> {
        self.b.get(self.pos).copied()
    }

    fn skip(&mut self) {
        loop {
            while self.peek().is_some_and(is_ws) {
                self.pos += 1;
            }
            if self.peek() == Some(b'%') {
                while self.peek().is_some_and(|c| c != b'\n' && c != b'\r') {
                    self.pos += 1;
                }
            } else {
                return;
            }
        }
    }

    fn regular(&mut self) -> &'a [u8] {
        let start = self.pos;
        while self.peek().is_some_and(|c| !is_ws(c) && !is_delim(c)) {
            self.pos += 1;
        }
        &self.b[start..self.pos]
    }

    fn name(&mut self) -> Vec<u8> {
        self.pos += 1;
        let raw = self.regular();
        let mut out = Vec::with_capacity(raw.len());
        let mut i = 0;
        while i < raw.len() {
            if raw[i] == b'#' {
                if let Some(v) = raw.get(i + 1..i + 3).and_then(|h| std::str::from_utf8(h).ok()).and_then(|h| u8::from_str_radix(h, 16).ok()) {
                    out.push(v);
                    i += 3;
                    continue;
                }
            }
            out.push(raw[i]);
            i += 1;
        }
        out
    }

    fn literal(&mut self) -> Option<Vec<u8>> {
        self.pos += 1;
        let mut out = Vec::new();
        let mut depth = 1usize;
        loop {
            let c = self.peek()?;
            self.pos += 1;
            match c {
                b'\\' => {
                    let e = self.peek()?;
                    self.pos += 1;
                    match e {
                        b'n' => out.push(b'\n'),
                        b'r' => out.push(b'\r'),
                        b't' => out.push(b'\t'),
                        b'b' => out.push(8),
                        b'f' => out.push(12),
                        b'\r' => {
                            if self.peek() == Some(b'\n') {
                                self.pos += 1;
                            }
                        }
                        b'\n' => {}
                        b'0'..=b'7' => {
                            let mut v = u32::from(e - b'0');
                            for _ in 0..2 {
                                match self.peek() {
                                    Some(d @ b'0'..=b'7') => {
                                        v = v * 8 + u32::from(d - b'0');
                                        self.pos += 1;
                                    }
                                    _ => break,
                                }
                            }
                            out.push((v & 0xFF) as u8);
                        }
                        other => out.push(other),
                    }
                }
                b'(' => {
                    depth += 1;
                    out.push(c);
                }
                b')' => {
                    depth -= 1;
                    if depth == 0 {
                        return Some(out);
                    }
                    out.push(c);
                }
                _ => out.push(c),
            }
        }
    }

    fn hex(&mut self) -> Option<Vec<u8>> {
        self.pos += 1;
        let mut digits = Vec::new();
        loop {
            let c = self.peek()?;
            self.pos += 1;
            match c {
                b'>' => break,
                c if c.is_ascii_hexdigit() => digits.push(c),
                c if is_ws(c) => {}
                _ => return None,
            }
        }
        if digits.len() % 2 == 1 {
            digits.push(b'0');
        }
        Some(digits.chunks(2).filter_map(|p| std::str::from_utf8(p).ok().and_then(|h| u8::from_str_radix(h, 16).ok())).collect())
    }

    fn number(&mut self) -> Option<Object> {
        let raw = self.regular();
        let text = std::str::from_utf8(raw).ok()?;
        if text.contains('.') {
            return text.parse::<f32>().ok().map(Object::Real);
        }
        let n: i64 = text.parse().ok()?;
        // «12 0 R» is a reference.
        if !text.starts_with(['+', '-']) {
            let back = self.pos;
            self.skip();
            let gen_start = self.pos;
            while self.peek().is_some_and(|c| c.is_ascii_digit()) {
                self.pos += 1;
            }
            if self.pos > gen_start {
                let generation = std::str::from_utf8(&self.b[gen_start..self.pos]).ok().and_then(|g| g.parse::<u16>().ok());
                self.skip();
                if let (Some(generation), Some(b'R')) = (generation, self.peek()) {
                    if self.b.get(self.pos + 1).is_none_or(|&c| is_ws(c) || is_delim(c)) {
                        self.pos += 1;
                        return Some(Object::Reference((u32::try_from(n).ok()?, generation)));
                    }
                }
            }
            self.pos = back;
        }
        Some(Object::Integer(n))
    }

    fn value(&mut self, depth: usize) -> Option<Object> {
        self.items += 1;
        if self.items > MAX_ITEMS || depth > MAX_DEPTH {
            return None;
        }
        self.skip();
        match self.peek()? {
            b'<' if self.b.get(self.pos + 1) == Some(&b'<') => {
                self.pos += 2;
                let mut d = Dictionary::new();
                loop {
                    self.skip();
                    match self.peek()? {
                        b'>' if self.b.get(self.pos + 1) == Some(&b'>') => {
                            self.pos += 2;
                            return Some(Object::Dictionary(d));
                        }
                        b'/' => {
                            let key = self.name();
                            let value = self.value(depth + 1)?;
                            d.set(key, value);
                        }
                        _ => return None,
                    }
                }
            }
            b'<' => self.hex().map(|s| Object::String(s, StringFormat::Hexadecimal)),
            b'(' => self.literal().map(|s| Object::String(s, StringFormat::Literal)),
            b'[' => {
                self.pos += 1;
                let mut items = Vec::new();
                loop {
                    self.skip();
                    if self.peek()? == b']' {
                        self.pos += 1;
                        return Some(Object::Array(items));
                    }
                    items.push(self.value(depth + 1)?);
                }
            }
            b'/' => Some(Object::Name(self.name())),
            b'+' | b'-' | b'.' | b'0'..=b'9' => self.number(),
            _ => match self.regular() {
                b"true" => Some(Object::Boolean(true)),
                b"false" => Some(Object::Boolean(false)),
                b"null" => Some(Object::Null),
                _ => None,
            },
        }
    }
}

/// Unpacking with a cap. `Err` means the cap was passed.
struct Over;

/// A writer that refuses to grow past its cap.
struct Capped {
    buf: Vec<u8>,
    cap: usize,
    over: bool,
}

impl Write for Capped {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        if self.buf.len() + b.len() > self.cap {
            self.over = true;
            return Err(std::io::Error::other("cap"));
        }
        self.buf.extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Everything a reader gives before it stops or fails, at most `cap` bytes.
fn read_capped(r: impl Read, cap: u64) -> Result<Vec<u8>, Over> {
    let mut out = Vec::new();
    // A read error keeps what was read before it, as the PDF readers do.
    let _ = r.take(cap + 1).read_to_end(&mut out);
    if out.len() as u64 > cap { Err(Over) } else { Ok(out) }
}

fn flate(data: &[u8], cap: u64) -> Result<Vec<u8>, Over> {
    let mut decoder = flate2::read::ZlibDecoder::new(data);
    let mut out = Vec::new();
    match (&mut decoder).take(cap + 1).read_to_end(&mut out) {
        Ok(_) if out.len() as u64 > cap => return Err(Over),
        Ok(_) => return Ok(out),
        Err(_) if out.len() as u64 > cap => return Err(Over),
        Err(_) => {}
    }
    // Broken zlib data: lopdf tries raw Deflate after the two header bytes, hayro on the whole
    // data. The most any of them gives counts.
    let raw = read_capped(flate2::read::DeflateDecoder::new(data), cap)?;
    let skipped = if data.len() > 2 { read_capped(flate2::read::DeflateDecoder::new(&data[2..]), cap)? } else { Vec::new() };
    Ok([out, raw, skipped].into_iter().max_by_key(Vec::len).unwrap_or_default())
}

fn lzw(data: &[u8], early_change: bool, cap: u64) -> Result<Vec<u8>, Over> {
    use weezl::{BitOrder, decode::Decoder};
    let mut decoder = if early_change { Decoder::with_tiff_size_switch(BitOrder::Msb, 8) } else { Decoder::new(BitOrder::Msb, 8) };
    let mut sink = Capped { buf: Vec::new(), cap: usize::try_from(cap).unwrap_or(usize::MAX), over: false };
    let _ = decoder.into_stream(&mut sink).decode_all(data);
    if sink.over { Err(Over) } else { Ok(sink.buf) }
}

fn ascii85(data: &[u8], cap: u64) -> Result<Vec<u8>, Over> {
    let mut out = Vec::new();
    let mut group = [0u8; 5];
    let mut n = 0;
    let mut i = 0;
    while i < data.len() {
        let c = data[i];
        i += 1;
        match c {
            b'~' => break,
            b'z' if n == 0 => out.extend_from_slice(&[0; 4]),
            b'!'..=b'u' => {
                group[n] = c - b'!';
                n += 1;
                if n == 5 {
                    let v = group.iter().fold(0u64, |v, d| v * 85 + u64::from(*d));
                    out.extend_from_slice(&(v as u32).to_be_bytes());
                    n = 0;
                }
            }
            c if is_ws(c) => {}
            _ => break,
        }
        if out.len() as u64 > cap {
            return Err(Over);
        }
    }
    if n > 1 {
        for slot in group.iter_mut().skip(n) {
            *slot = 84;
        }
        let v = group.iter().fold(0u64, |v, d| v * 85 + u64::from(*d));
        out.extend_from_slice(&(v as u32).to_be_bytes()[..n - 1]);
    }
    Ok(out)
}

fn ascii_hex(data: &[u8]) -> Vec<u8> {
    let mut digits = Vec::new();
    for &c in data {
        match c {
            b'>' => break,
            c if c.is_ascii_hexdigit() => digits.push(c),
            c if is_ws(c) => {}
            _ => break,
        }
    }
    if digits.len() % 2 == 1 {
        digits.push(b'0');
    }
    digits.chunks(2).filter_map(|p| std::str::from_utf8(p).ok().and_then(|h| u8::from_str_radix(h, 16).ok())).collect()
}

fn run_length(data: &[u8], cap: u64) -> Result<Vec<u8>, Over> {
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(&len) = data.get(i) {
        i += 1;
        match len {
            128 => break,
            0..=127 => {
                let end = (i + usize::from(len) + 1).min(data.len());
                out.extend_from_slice(&data[i..end]);
                i = end;
            }
            _ => {
                let Some(&byte) = data.get(i) else { break };
                i += 1;
                if (out.len() + 257 - usize::from(len)) as u64 > cap {
                    return Err(Over);
                }
                out.extend(std::iter::repeat_n(byte, 257 - usize::from(len)));
            }
        }
        if out.len() as u64 > cap {
            return Err(Over);
        }
    }
    Ok(out)
}

/// One filter, as the readers know it.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Filter {
    Flate,
    Lzw { early_change: bool },
    Ascii85,
    AsciiHex,
    RunLength,
    /// Decryption, done before the filters.
    Crypt,
    /// A picture's own coding (JPEG, JPEG 2000, JBIG2, fax) or one the readers do not know: the
    /// readers never unpack it into text, so the look stops here.
    End,
}

fn filter_of(name: &[u8], params: Option<&Dictionary>) -> Filter {
    match name {
        b"FlateDecode" | b"Fl" => Filter::Flate,
        b"LZWDecode" | b"LZW" => Filter::Lzw { early_change: params.and_then(|p| p.get(b"EarlyChange").ok()).and_then(|v| v.as_i64().ok()).is_none_or(|v| v != 0) },
        b"ASCII85Decode" | b"A85" => Filter::Ascii85,
        b"ASCIIHexDecode" | b"AHx" => Filter::AsciiHex,
        b"RunLengthDecode" | b"RL" => Filter::RunLength,
        b"Crypt" => Filter::Crypt,
        _ => Filter::End,
    }
}

fn looks_like_zlib(data: &[u8]) -> bool {
    data.len() > 2 && data[0] & 0x0F == 8 && data[0] >> 4 <= 7 && (u16::from(data[0]) << 8 | u16::from(data[1])) % 31 == 0
}

fn looks_like_hex(data: &[u8]) -> bool {
    let sample: Vec<u8> = data.iter().copied().filter(|c| !is_ws(*c)).take(64).collect();
    sample.len() >= 8 && sample.iter().all(|c| c.is_ascii_hexdigit() || *c == b'>')
}

/// What the whole file may still unpack to, counted down as streams are unpacked.
struct Budget {
    left: u64,
}

impl Budget {
    fn cap(&self) -> u64 {
        MAX_STREAM.min(self.left)
    }

    fn spend(&mut self, n: usize) -> Result<(), Over> {
        self.left = self.left.checked_sub(n as u64).ok_or(Over)?;
        Ok(())
    }
}

/// Unpacks `data` through `filters` (or, when they cannot be told, as Flate or hex when it looks
/// like it), with every layer capped and counted.
fn unpack(data: &[u8], filters: Option<&[Filter]>, budget: &mut Budget) -> Result<(), Over> {
    let mut current: Cow<'_, [u8]> = Cow::Borrowed(data);
    for layer in 0..MAX_LAYERS {
        let filter = match filters {
            Some(list) => match list.get(layer) {
                Some(f) => *f,
                None => return Ok(()),
            },
            None if looks_like_zlib(&current) => Filter::Flate,
            None if looks_like_hex(&current) => Filter::AsciiHex,
            None => return Ok(()),
        };
        let cap = budget.cap();
        let out = match filter {
            Filter::Flate => flate(&current, cap)?,
            Filter::Lzw { early_change } => lzw(&current, early_change, cap)?,
            Filter::Ascii85 => ascii85(&current, cap)?,
            Filter::AsciiHex => ascii_hex(&current),
            Filter::RunLength => run_length(&current, cap)?,
            Filter::Crypt => continue,
            Filter::End => return Ok(()),
        };
        if out.len() as u64 > cap {
            return Err(Over);
        }
        budget.spend(out.len())?;
        current = Cow::Owned(out);
    }
    Ok(())
}

/// The file's objects by number (the last one in the file wins, as with incremental updates), and
/// a way to read their values.
struct Objects<'a> {
    bytes: &'a [u8],
    /// (where the header starts, where its value starts, number, generation), in file order.
    headers: Vec<(usize, usize, u32, u16)>,
    by_number: HashMap<u32, usize>,
    items: usize,
}

impl Objects<'_> {
    fn read_at(&mut self, pos: usize) -> Option<(Object, usize)> {
        if self.items > MAX_ITEMS_TOTAL {
            return None;
        }
        let mut v = Values::at(self.bytes, pos);
        let value = v.value(0);
        self.items += v.items;
        value.map(|o| (o, v.pos))
    }

    /// A value, with a reference followed once to the object it names (objects packed in an
    /// object stream cannot be followed here).
    fn resolve(&mut self, value: &Object) -> Option<Object> {
        match value {
            Object::Reference((n, _)) => {
                let at = *self.by_number.get(n)?;
                self.read_at(self.headers[at].1).map(|(o, _)| o)
            }
            other => Some(other.clone()),
        }
    }

    /// The filters a stream's dictionary names; `None` when they cannot be told.
    fn filters(&mut self, dict: &Dictionary) -> Option<Vec<Filter>> {
        let Ok(filter) = dict.get(b"Filter") else { return Some(Vec::new()) };
        let filter = self.resolve(filter)?;
        let params = dict.get(b"DecodeParms").ok().cloned().and_then(|p| self.resolve(&p));
        let param = |i: usize| -> Option<Dictionary> {
            match &params {
                Some(Object::Dictionary(d)) if i == 0 => Some(d.clone()),
                Some(Object::Array(a)) => a.get(i).and_then(|p| p.as_dict().ok()).cloned(),
                _ => None,
            }
        };
        match filter {
            Object::Name(n) => Some(vec![filter_of(&n, param(0).as_ref())]),
            Object::Array(list) => list.iter().enumerate().map(|(i, f)| f.as_name().ok().map(|n| filter_of(n, param(i).as_ref()))).collect(),
            Object::Null => Some(Vec::new()),
            _ => None,
        }
    }
}

/// A stream found in the file.
struct Found {
    /// Where its data starts.
    data: usize,
    /// Its object number and generation and its dictionary, when it is a stream right after an
    /// object's dictionary as it should be.
    owner: Option<((u32, u16), Dictionary)>,
}

/// The lopdf decryption state for a PDF encrypted with an empty password; `Ok(None)` when the
/// file is not encrypted or needs a real password (then the readers cannot open its streams
/// either).
fn encryption(objects: &mut Objects<'_>, trailers: &[Dictionary]) -> Result<Option<EncryptionState>, Refused> {
    let Some(trailer) = trailers.iter().rev().find(|t| t.has(b"Encrypt")) else { return Ok(None) };
    let encrypt = trailer.get(b"Encrypt").map_err(|_| Refused::BadEncryption)?.clone();
    let encrypt = objects.resolve(&encrypt).ok_or(Refused::BadEncryption)?;
    let Object::Dictionary(mut encrypt) = encrypt else { return Err(Refused::BadEncryption) };
    // Crypt filters given by reference are read too.
    if let Ok(cf) = encrypt.get(b"CF").cloned() {
        if let Some(Object::Dictionary(mut cf)) = objects.resolve(&cf) {
            let names: Vec<Vec<u8>> = cf.iter().map(|(k, _)| k.clone()).collect();
            for name in names {
                if let Some(v) = cf.get(&name).ok().cloned().and_then(|v| objects.resolve(&v)) {
                    cf.set(name, v);
                }
            }
            encrypt.set("CF", Object::Dictionary(cf));
        }
    }
    let mut doc = lopdf::Document::new();
    let id = (u32::MAX - 1, 0);
    doc.objects.insert(id, Object::Dictionary(encrypt));
    doc.trailer.set("Encrypt", Object::Reference(id));
    if let Some(file_id) = trailer.get(b"ID").ok().cloned().and_then(|v| objects.resolve(&v)) {
        doc.trailer.set("ID", file_id);
    }
    Ok(EncryptionState::decode(&doc, "").ok())
}

/// Looks over a PDF's bytes; `Err` when it should not be given to a PDF reader.
pub fn check(bytes: &[u8]) -> Result<(), Refused> {
    let mut objects = Objects { bytes, headers: Vec::new(), by_number: HashMap::new(), items: 0 };
    for caps in HEADER.captures_iter(bytes) {
        if objects.headers.len() as u64 >= MAX_OBJECTS {
            return Err(Refused::TooManyObjects);
        }
        let (Some(whole), Some(n), Some(g)) = (caps.get(0), caps.get(1), caps.get(2)) else { continue };
        let (Some(n), Some(g)) = (std::str::from_utf8(n.as_bytes()).ok().and_then(|n| n.parse::<u32>().ok()), std::str::from_utf8(g.as_bytes()).ok().and_then(|g| g.parse::<u16>().ok())) else { continue };
        objects.by_number.insert(n, objects.headers.len());
        objects.headers.push((whole.start(), whole.end(), n, g));
    }
    let mut total_objects = objects.headers.len() as u64;

    // Every «stream» keyword (not «endstream»), with the object it belongs to when it sits right
    // after that object's dictionary.
    let keywords: Vec<usize> = find_all(bytes, "stream").into_iter().filter(|&p| p < 3 || &bytes[p - 3..p] != b"end").collect();
    if keywords.len() > MAX_STREAMS {
        return Err(Refused::TooManyObjects);
    }
    let mut found = Vec::with_capacity(keywords.len());
    let mut trailers = Vec::new();
    let mut parsed: HashMap<usize, Option<(Object, usize)>> = HashMap::new();
    for &p in &keywords {
        let mut data = p + 6;
        while bytes.get(data).is_some_and(|c| *c == b' ' || *c == b'\t') {
            data += 1;
        }
        if bytes[data.min(bytes.len())..].starts_with(b"\r\n") {
            data += 2;
        } else if bytes.get(data).is_some_and(|c| *c == b'\n' || *c == b'\r') {
            data += 1;
        }
        let at = objects.headers.partition_point(|h| h.1 <= p);
        let mut owner = None;
        if at > 0 {
            let (_, value_start, n, g) = objects.headers[at - 1];
            let value = match parsed.get(&value_start) {
                Some(v) => v.clone(),
                None => {
                    let v = objects.read_at(value_start);
                    parsed.insert(value_start, v.clone());
                    v
                }
            };
            if let Some((Object::Dictionary(dict), end)) = value {
                let mut after = end;
                while bytes.get(after).is_some_and(|c| is_ws(*c)) {
                    after += 1;
                }
                if after == p {
                    owner = Some(((n, g), dict));
                }
            }
        }
        if let Some((_, dict)) = &owner {
            if dict.has_type(b"XRef") {
                trailers.push(dict.clone());
            }
            if dict.has_type(b"ObjStm") {
                let n = dict.get(b"N").ok().cloned().and_then(|v| objects.resolve(&v)).and_then(|v| v.as_i64().ok()).unwrap_or(0);
                total_objects += u64::try_from(n).unwrap_or(0);
                if total_objects > MAX_OBJECTS {
                    return Err(Refused::TooManyObjects);
                }
            }
        }
        found.push(Found { data: data.min(bytes.len()), owner });
    }
    if objects.items > MAX_ITEMS_TOTAL {
        return Err(Refused::TooManyObjects);
    }
    for p in find_all(bytes, "trailer") {
        if let Some((Object::Dictionary(d), _)) = objects.read_at(p + 7) {
            trailers.push(d);
        }
    }

    let state = encryption(&mut objects, &trailers)?;
    let ends = find_all(bytes, "endstream");
    let mut budget = Budget { left: MAX_TOTAL };
    // Decrypting copies a stream's data; this bounds how much, however the streams overlap.
    let mut decrypt_left = (bytes.len() as u64).saturating_mul(4).max(1 << 20);
    for stream in &found {
        let filters = match &stream.owner {
            Some((_, dict)) => objects.filters(dict),
            None => None,
        };
        let outcome = match (&state, &stream.owner) {
            (Some(state), Some((id, dict))) => {
                // The exact data is needed to decrypt: the /Length the dictionary gives, else up to
                // one of the next «endstream»s; the most any of them unpacks to counts.
                let mut lengths = Vec::new();
                if let Some(len) = dict.get(b"Length").ok().cloned().and_then(|v| objects.resolve(&v)).and_then(|v| v.as_i64().ok()) {
                    lengths.push(stream.data.saturating_add(usize::try_from(len).unwrap_or(usize::MAX)));
                }
                let next = ends.partition_point(|&e| e < stream.data);
                for &e in ends.iter().skip(next).take(2) {
                    let mut end = e;
                    lengths.push(end);
                    while end > stream.data && matches!(bytes[end - 1], b'\r' | b'\n') {
                        end -= 1;
                        lengths.push(end);
                    }
                }
                lengths.retain(|&e| e <= bytes.len() && e >= stream.data);
                lengths.sort_unstable();
                lengths.dedup();
                let mut most: Option<Budget> = None;
                let mut result = Ok(());
                for end in lengths {
                    decrypt_left = decrypt_left.checked_sub((end - stream.data) as u64).ok_or(Refused::TooMuchData)?;
                    let mut obj = Object::Stream(lopdf::Stream::new(dict.clone(), bytes[stream.data..end].to_vec()));
                    if lopdf::encryption::decrypt_object(state, *id, &mut obj).is_err() {
                        continue;
                    }
                    let Object::Stream(plain) = obj else { continue };
                    let mut trial = Budget { left: budget.left };
                    if unpack(&plain.content, filters.as_deref(), &mut trial).is_err() {
                        result = Err(Over);
                        break;
                    }
                    if most.as_ref().is_none_or(|m| trial.left < m.left) {
                        most = Some(trial);
                    }
                }
                if let Some(most) = most {
                    budget = most;
                }
                result
            }
            // Not encrypted (or not to be opened without a password): the data runs to the end of
            // the file, and each filter stops at its own end, so a /Length that says less hides
            // nothing.
            _ => unpack(&bytes[stream.data..], filters.as_deref(), &mut budget),
        };
        if outcome.is_err() {
            return Err(Refused::TooMuchData);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn zlib(data: &[u8]) -> Vec<u8> {
        let mut enc = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::best());
        enc.write_all(data).expect("pack");
        enc.finish().expect("pack")
    }

    #[test]
    fn values_are_read_as_lopdf_values() {
        let text = b"<< /Type /XObject /Filter [/AHx /Fl] /N 12 0 R /S (a\\(b\\)c\\101) /H <414> /R -1.5 /B true /D << /K null >> >>";
        let Some(Object::Dictionary(d)) = Values::at(text, 0).value(0) else { panic!("not a dictionary") };
        assert_eq!(d.get(b"N").expect("N"), &Object::Reference((12, 0)));
        assert_eq!(d.get(b"S").expect("S").as_str().expect("str"), b"a(b)cA");
        assert_eq!(d.get(b"H").expect("H").as_str().expect("str"), b"A@");
        assert!(matches!(d.get(b"Filter").expect("F"), Object::Array(a) if a.len() == 2));
    }

    #[test]
    fn deep_nesting_in_a_dictionary_is_not_followed() {
        let deep = format!("<< /A {}1{} >>", "[".repeat(10_000), "]".repeat(10_000));
        assert!(Values::at(deep.as_bytes(), 0).value(0).is_none());
    }

    #[test]
    fn every_filter_is_capped() {
        let big = vec![b'a'; 2_000];
        assert!(flate(&zlib(&big), 1_000).is_err());
        assert_eq!(flate(&zlib(&big), 4_000).ok().map(|v| v.len()), Some(2_000));
        // RunLength: 129 repeats the next byte 128 times.
        let rl: Vec<u8> = std::iter::repeat_n([129u8, b'x'], 100).flatten().collect();
        assert!(run_length(&rl, 1_000).is_err());
        assert_eq!(run_length(&rl, 20_000).ok().map(|v| v.len()), Some(12_800));
        // ASCII85: «z» is four zero bytes.
        assert!(ascii85(&vec![b'z'; 1_000], 1_000).is_err());
        let mut packed = Vec::new();
        {
            let mut enc = weezl::encode::Encoder::with_tiff_size_switch(weezl::BitOrder::Msb, 8);
            packed.extend(enc.encode(&big).expect("lzw"));
        }
        assert!(lzw(&packed, true, 1_000).is_err());
        assert_eq!(lzw(&packed, true, 4_000).ok().map(|v| v.len()), Some(2_000));
    }

    #[test]
    fn a_double_flate_bomb_is_counted_layer_by_layer() {
        let inner = zlib(&vec![0u8; 40 << 20]);
        let outer = zlib(&inner);
        let pdf = [b"%PDF-1.7\n1 0 obj\n<</Filter[/FlateDecode/FlateDecode]/Length 1>>\nstream\n".as_slice(), &outer, b"\nendstream\nendobj\n"].concat();
        assert_eq!(check(&pdf), Err(Refused::TooMuchData));
    }

    #[test]
    fn a_filter_given_by_reference_is_followed() {
        let bomb = zlib(&vec![0u8; 40 << 20]);
        let pdf = [b"%PDF-1.7\n2 0 obj\n/FlateDecode\nendobj\n1 0 obj\n<</Filter 2 0 R>>\nstream\n".as_slice(), &bomb, b"\nendstream\nendobj\n"].concat();
        assert_eq!(check(&pdf), Err(Refused::TooMuchData));
        // And one that cannot be followed is still unpacked when the data looks like Flate.
        let pdf = [b"%PDF-1.7\n1 0 obj\n<</Filter 9 0 R>>\nstream\n".as_slice(), &bomb, b"\nendstream\nendobj\n"].concat();
        assert_eq!(check(&pdf), Err(Refused::TooMuchData));
    }

    #[test]
    fn hex_around_flate_is_unpacked() {
        let bomb = zlib(&vec![0u8; 40 << 20]);
        let hex: String = bomb.iter().map(|b| format!("{b:02x}")).collect();
        let pdf = [b"%PDF-1.7\n1 0 obj\n<</Filter[/AHx/Fl]>>\nstream\n".as_slice(), hex.as_bytes(), b">\nendstream\nendobj\n"].concat();
        assert_eq!(check(&pdf), Err(Refused::TooMuchData));
    }

    #[test]
    fn many_object_headers_or_packed_objects_are_refused() {
        let many: String = (0..MAX_OBJECTS + 1).map(|i| format!("{i} 0 obj null endobj\n")).collect();
        assert_eq!(check(many.as_bytes()), Err(Refused::TooManyObjects));
        let pdf = b"%PDF-1.7\n1 0 obj\n<</Type/ObjStm/N 900000000/First 0>>\nstream\n\nendstream\nendobj\n";
        assert_eq!(check(pdf), Err(Refused::TooManyObjects));
    }

    #[test]
    fn a_small_ordinary_stream_passes() {
        let content = zlib(b"BT /F1 12 Tf (Hello) Tj ET");
        let pdf = [format!("%PDF-1.7\n1 0 obj\n<</Length {}/Filter/FlateDecode>>\nstream\n", content.len()).as_bytes(), &content, b"\nendstream\nendobj\n"].concat();
        assert_eq!(check(&pdf), Ok(()));
    }
}
