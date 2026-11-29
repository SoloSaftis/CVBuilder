//! An agency's logo in a design file (`agency.logo`, format `cvbuilder-design/2`). Only PNG and
//! JPEG are read, both checked before anything large is allocated: at most [`MAX_BYTES`] of file
//! and [`MAX_W`] × [`MAX_H`] pixels, read from the header first, then decoded with a memory cap so
//! a picture that unpacks to far more than it claims (a decompression bomb) is refused. The
//! picture is then written out again, so no metadata, text chunks or anything else from the
//! original file is kept.
use std::io::Cursor;

use base64::Engine as _;
use image::{DynamicImage, ImageFormat, ImageReader, Limits};

/// The largest logo file, in bytes (200 KB).
pub const MAX_BYTES: usize = 200 * 1024;
/// The largest logo, in pixels.
pub const MAX_W: u32 = 1200;
pub const MAX_H: u32 = 400;
/// What the decoder may allocate: the pixels of the largest logo many times over, never more.
const MAX_ALLOC: u64 = 16 * 1024 * 1024;

/// Why a logo was refused, in plain Norwegian (the app translates it).
pub const WRONG_TYPE: &str = "«agency.logo» må være et PNG- eller JPEG-bilde.";
pub const TOO_LARGE_FILE: &str = "«agency.logo» er for stor. Bruk et bilde på høyst 200 KB.";
pub const TOO_LARGE_PIXELS: &str = "«agency.logo» er for stor. Bruk et bilde på høyst 1200 × 400 piksler.";
pub const UNREADABLE: &str = "«agency.logo» kunne ikke leses. Lagre bildet på nytt som PNG og prøv igjen.";

/// The kind of picture a logo is, from its first bytes (never from a name or a claim in the file).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Png,
    Jpeg,
}

impl Kind {
    pub fn sniff(bytes: &[u8]) -> Option<Kind> {
        if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
            Some(Kind::Png)
        } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
            Some(Kind::Jpeg)
        } else {
            None
        }
    }
    /// The file extension WordCraft stores the picture under.
    pub fn ext(self) -> &'static str {
        match self {
            Kind::Png => "png",
            Kind::Jpeg => "jpeg",
        }
    }
    fn format(self) -> ImageFormat {
        match self {
            Kind::Png => ImageFormat::Png,
            Kind::Jpeg => ImageFormat::Jpeg,
        }
    }
}

/// A logo that has passed every check: the clean, re-written file and its size in pixels.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Logo {
    pub bytes: Vec<u8>,
    pub kind: Kind,
    pub width: u32,
    pub height: u32,
}

impl Logo {
    /// The logo as the design file stores it.
    pub fn to_base64(&self) -> String {
        base64::engine::general_purpose::STANDARD.encode(&self.bytes)
    }
}

/// The base64 text of `agency.logo` → the file's bytes. A `data:image/png;base64,` (or jpeg)
/// prefix is allowed. The length is checked before anything is decoded.
pub fn from_base64(text: &str) -> Result<Vec<u8>, &'static str> {
    let text = text.trim();
    let text = ["data:image/png;base64,", "data:image/jpeg;base64,", "data:image/jpg;base64,"].iter().find_map(|p| text.strip_prefix(p)).unwrap_or(text);
    // Base64 holds 3 bytes in 4 characters; anything longer than the largest file is refused
    // without being decoded.
    if text.len() > MAX_BYTES.div_ceil(3) * 4 {
        return Err(TOO_LARGE_FILE);
    }
    let compact: String = text.chars().filter(|c| !c.is_ascii_whitespace()).collect();
    base64::engine::general_purpose::STANDARD.decode(compact).map_err(|_| UNREADABLE)
}

fn limits() -> Limits {
    let mut l = Limits::default();
    l.max_image_width = Some(MAX_W);
    l.max_image_height = Some(MAX_H);
    l.max_alloc = Some(MAX_ALLOC);
    l
}

/// Reads the picture with every limit on: the decoded pixels, at most `MAX_W` × `MAX_H`.
pub fn decode(bytes: &[u8]) -> Result<(DynamicImage, Kind), &'static str> {
    if bytes.len() > MAX_BYTES {
        return Err(TOO_LARGE_FILE);
    }
    let kind = Kind::sniff(bytes).ok_or(WRONG_TYPE)?;
    let reader = || {
        let mut r = ImageReader::with_format(Cursor::new(bytes), kind.format());
        r.limits(limits());
        r
    };
    // The size from the header first, so a picture that claims to be huge is refused before its
    // pixels are allocated.
    let (w, h) = reader().into_dimensions().map_err(|e| refused(&e))?;
    if w == 0 || h == 0 {
        return Err(UNREADABLE);
    }
    if w > MAX_W || h > MAX_H {
        return Err(TOO_LARGE_PIXELS);
    }
    let image = reader().decode().map_err(|e| refused(&e))?;
    if image.width() != w || image.height() != h {
        return Err(UNREADABLE);
    }
    Ok((image, kind))
}

fn refused(e: &image::ImageError) -> &'static str {
    match e {
        image::ImageError::Limits(_) => TOO_LARGE_PIXELS,
        image::ImageError::Unsupported(_) => WRONG_TYPE,
        _ => UNREADABLE,
    }
}

/// The kind and pixel size of a logo from its header alone, within the limits.
pub fn header(bytes: &[u8]) -> Option<(Kind, u32, u32)> {
    if bytes.len() > 2 * MAX_BYTES {
        return None;
    }
    let kind = Kind::sniff(bytes)?;
    let mut r = ImageReader::with_format(Cursor::new(bytes), kind.format());
    r.limits(limits());
    let (w, h) = r.into_dimensions().ok()?;
    (w > 0 && h > 0 && w <= MAX_W && h <= MAX_H).then_some((kind, w, h))
}

/// Checks a logo file and writes it out again: PNG stays PNG (with its transparency), JPEG stays
/// JPEG. Nothing but the pixels survives.
pub fn clean(bytes: &[u8]) -> Result<Logo, &'static str> {
    let (image, kind) = decode(bytes)?;
    let (width, height) = (image.width(), image.height());
    let mut out = Vec::new();
    match kind {
        Kind::Png => {
            let image = if image.color().has_alpha() { DynamicImage::ImageRgba8(image.into_rgba8()) } else { DynamicImage::ImageRgb8(image.into_rgb8()) };
            image.write_to(&mut Cursor::new(&mut out), ImageFormat::Png).map_err(|_| UNREADABLE)?;
        }
        Kind::Jpeg => {
            let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 92);
            DynamicImage::ImageRgb8(image.into_rgb8()).write_with_encoder(encoder).map_err(|_| UNREADABLE)?;
        }
    }
    // A clean copy is never allowed to grow past what a file may hold (a re-written PNG can be
    // a little larger than a well-packed original).
    if out.len() > 2 * MAX_BYTES {
        return Err(TOO_LARGE_FILE);
    }
    Ok(Logo { bytes: out, kind, width, height })
}

/// `agency.logo` as stored → a clean logo. Every error is one of the messages above.
pub fn clean_base64(text: &str) -> Result<Logo, &'static str> {
    clean(&from_base64(text)?)
}

/// The logo's pixels for drawing it on screen (the app's design preview), with the same limits.
pub fn rgba(bytes: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    let (image, _) = decode(bytes).ok()?;
    let rgba = image.into_rgba8();
    Some((rgba.width(), rgba.height(), rgba.into_raw()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(w: u32, h: u32) -> Vec<u8> {
        let img = image::RgbaImage::from_fn(w, h, |x, y| image::Rgba([(x % 256) as u8, (y % 256) as u8, 90, if x < 2 { 0 } else { 255 }]));
        let mut out = Vec::new();
        DynamicImage::ImageRgba8(img).write_to(&mut Cursor::new(&mut out), ImageFormat::Png).unwrap();
        out
    }

    fn jpeg(w: u32, h: u32) -> Vec<u8> {
        let img = image::RgbImage::from_fn(w, h, |x, _| image::Rgb([(x % 256) as u8, 120, 60]));
        let mut out = Vec::new();
        DynamicImage::ImageRgb8(img).write_with_encoder(image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 80)).unwrap();
        out
    }

    /// A PNG chunk with its CRC.
    fn chunk(kind: &[u8; 4], data: &[u8]) -> Vec<u8> {
        let mut out = (data.len() as u32).to_be_bytes().to_vec();
        out.extend_from_slice(kind);
        out.extend_from_slice(data);
        let mut crc_in = kind.to_vec();
        crc_in.extend_from_slice(data);
        out.extend_from_slice(&crc32(&crc_in).to_be_bytes());
        out
    }

    fn crc32(data: &[u8]) -> u32 {
        let mut crc = 0xFFFF_FFFFu32;
        for &b in data {
            crc ^= u32::from(b);
            for _ in 0..8 {
                crc = if crc & 1 == 1 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 };
            }
        }
        !crc
    }

    fn ihdr(w: u32, h: u32) -> Vec<u8> {
        let mut d = w.to_be_bytes().to_vec();
        d.extend_from_slice(&h.to_be_bytes());
        d.extend_from_slice(&[8, 6, 0, 0, 0]); // 8-bit RGBA
        chunk(b"IHDR", &d)
    }

    fn zlib(data: &[u8]) -> Vec<u8> {
        use std::io::Write as _;
        let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::best());
        z.write_all(data).unwrap();
        z.finish().unwrap()
    }

    #[test]
    fn a_good_png_and_jpeg_are_kept_and_rewritten() {
        let logo = clean(&png(300, 100)).expect("png");
        assert_eq!((logo.kind, logo.width, logo.height), (Kind::Png, 300, 100));
        assert!(logo.bytes.starts_with(b"\x89PNG"));
        let logo = clean(&jpeg(400, 120)).expect("jpeg");
        assert_eq!((logo.kind, logo.width, logo.height), (Kind::Jpeg, 400, 120));
        // Through base64 and a data: prefix too.
        let text = format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(png(10, 10)));
        assert_eq!(clean_base64(&text).expect("data url").width, 10);
    }

    #[test]
    fn metadata_and_text_chunks_are_dropped() {
        let mut file = png(20, 10);
        // A text chunk right after IHDR (8 signature + 25 IHDR bytes).
        let secret = chunk(b"tEXt", b"Author\0Kari Nordmann kari@example.no");
        file.splice(33..33, secret);
        assert!(file.windows(8).any(|w| w == b"Nordmann"));
        let logo = clean(&file).expect("still a png");
        assert!(!logo.bytes.windows(8).any(|w| w == b"Nordmann"), "the text chunk must not survive");
    }

    #[test]
    fn too_large_files_are_refused_before_decoding() {
        let mut big = png(10, 10);
        big.resize(MAX_BYTES + 1, 0);
        assert_eq!(clean(&big), Err(TOO_LARGE_FILE));
        let text = "A".repeat(MAX_BYTES.div_ceil(3) * 4 + 4);
        assert_eq!(clean_base64(&text), Err(TOO_LARGE_FILE));
    }

    #[test]
    fn too_many_pixels_are_refused() {
        assert_eq!(clean(&png(1201, 50)), Err(TOO_LARGE_PIXELS));
        assert_eq!(clean(&png(100, 401)), Err(TOO_LARGE_PIXELS));
        assert_eq!(clean(&jpeg(1300, 100)), Err(TOO_LARGE_PIXELS));
        assert!(clean(&png(MAX_W, MAX_H)).is_ok(), "the limit itself is allowed");
    }

    #[test]
    fn a_header_claiming_a_huge_picture_is_refused_without_decoding() {
        // 100 000 × 100 000 RGBA would be 40 GB; only the header is read.
        let mut file = b"\x89PNG\r\n\x1a\n".to_vec();
        file.extend(ihdr(100_000, 100_000));
        file.extend(chunk(b"IDAT", &zlib(&[0; 64])));
        file.extend(chunk(b"IEND", &[]));
        assert_eq!(clean(&file), Err(TOO_LARGE_PIXELS));
    }

    #[test]
    fn a_decompression_bomb_is_refused() {
        // A small picture whose compressed data unpacks to 50 MB: far more than its 64 × 64
        // pixels need, and over the decoder's memory cap.
        let mut file = b"\x89PNG\r\n\x1a\n".to_vec();
        file.extend(ihdr(64, 64));
        let bomb = zlib(&vec![0u8; 50 * 1024 * 1024]);
        assert!(bomb.len() < MAX_BYTES, "the bomb itself fits the file limit ({} bytes)", bomb.len());
        file.extend(chunk(b"IDAT", &bomb));
        file.extend(chunk(b"IEND", &[]));
        let started = std::time::Instant::now();
        let r = clean(&file);
        // Either refused, or (when the decoder stops at the picture's own size) only the 64 × 64
        // pixels are kept: never 50 MB.
        match r {
            Err(_) => {}
            Ok(logo) => assert!(logo.bytes.len() < 64 * 1024, "only the picture's own pixels may come out"),
        }
        assert!(started.elapsed() < std::time::Duration::from_secs(10));
        // A compressed text chunk (zTXt) that unpacks to 50 MB.
        let mut file = png(16, 16);
        let mut z = b"Comment\0\0".to_vec();
        z.extend(zlib(&vec![b'a'; 50 * 1024 * 1024]));
        file.splice(33..33, chunk(b"zTXt", &z));
        assert!(file.len() < MAX_BYTES);
        if let Ok(logo) = clean(&file) {
            assert!(logo.bytes.len() < 64 * 1024);
        }
    }

    #[test]
    fn wrong_types_and_broken_files_are_refused() {
        assert_eq!(clean(b"GIF89a\x01\x00\x01\x00"), Err(WRONG_TYPE));
        assert_eq!(clean(b"<svg xmlns='http://www.w3.org/2000/svg'/>"), Err(WRONG_TYPE));
        assert_eq!(clean(b"RIFF\x00\x00\x00\x00WEBPVP8 "), Err(WRONG_TYPE));
        assert_eq!(clean(b"BM\x00\x00"), Err(WRONG_TYPE));
        assert_eq!(clean(b""), Err(WRONG_TYPE));
        // A PNG signature with garbage after it, and a cut-off file.
        let mut broken = b"\x89PNG\r\n\x1a\n".to_vec();
        broken.extend_from_slice(&[0x13; 200]);
        assert_eq!(clean(&broken), Err(UNREADABLE));
        let good = png(50, 50);
        assert!(clean(&good[..good.len() / 2]).is_err());
        // A cut-off JPEG may be refused or read as far as it goes, but never past its own size.
        let good = jpeg(50, 50);
        if let Ok(logo) = clean(&good[..good.len() / 2]) {
            assert_eq!((logo.width, logo.height), (50, 50));
        }
        assert_eq!(clean_base64("not base64 at all!!"), Err(UNREADABLE));
    }
}
