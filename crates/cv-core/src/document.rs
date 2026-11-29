//! Builds the CV as a WordCraft document. Word (.docx) and PDF are both written from this one
//! document and its one layout, so the page count and line breaks match between the two files.
use std::sync::Arc;

use base64::Engine as _;
use wordcraft_doc::para::{Anchor, Float, FloatAlign, InlineObject, Wrap};
use wordcraft_doc::props::{Border, BorderStyle, Borders, LineSpacing, NumRef, TabAlign, TabLeader, TabStop};
use wordcraft_doc::props::{CellProps, HeightRule, RowProps, TableProps};
use wordcraft_doc::{Align, Block, Cell, CharProps, Document, ListKind, Paragraph, PartKind, Rgb, Row, Table, TextColor, para_block};

use crate::layouts::{Agency, Align as HeaderAlign, DateStyle, Design, HeaderPlace, HeadingStyle, LogoPlace, Side as ColumnSide, effective, rgb};
use crate::model::Project;
use crate::text;

/// A4 in points.
pub const PAGE_W: f32 = 595.28;
pub const PAGE_H: f32 = 841.89;
/// 17 mm side and top margins, like the HTML builder's preview.
pub const MARGIN: f32 = 48.19;
pub const TEXT_W: f32 = PAGE_W - 2.0 * MARGIN;

const MM: f32 = 72.0 / 25.4;

/// The page as the CV's page setup says: size and margins in points.
#[derive(Debug, Clone, Copy)]
pub struct Geometry {
    pub page_w: f32,
    pub page_h: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

impl Geometry {
    pub fn of(project: &Project) -> Geometry {
        use crate::model::{Margins, PageSize};
        let p = &project.options.page;
        let (page_w, page_h) = match p.size {
            PageSize::A4 => (PAGE_W, PAGE_H),
            PageSize::Letter => (612.0, 792.0),
            PageSize::Legal => (612.0, 1008.0),
        };
        let [top, right, bottom, left] = match p.margins {
            Margins::Normal => [MARGIN, MARGIN, 42.5, MARGIN],
            Margins::Narrow => [36.0, 36.0, 36.0, 36.0],
            Margins::Moderate => [19.0 * MM, 25.4 * MM, 19.0 * MM, 25.4 * MM],
            Margins::Wide => [72.0, 72.0, 72.0, 72.0],
            Margins::Custom => p.custom_mm.map(|v| v.clamp(5.0, 40.0) * MM),
        };
        Geometry { page_w, page_h, top, right, bottom: bottom.max(30.0), left }
    }
    pub fn text_w(&self) -> f32 {
        self.page_w - self.left - self.right
    }
}
/// The agency's logo: at most this tall and wide on the page, points.
pub const LOGO_MAX_H: f32 = 36.0;
pub const LOGO_MAX_W: f32 = 170.0;

/// The agency's logo as placed in the document.
#[derive(Clone)]
struct LogoPrint {
    media: String,
    w: f32,
    h: f32,
    place: LogoPlace,
    alt: String,
}

/// Portrait box: 25 × 32 mm.
pub const PHOTO_W: f32 = 70.87;
pub const PHOTO_H: f32 = 90.71;

struct Builder<'a> {
    l: &'a Design,
    bullets: u32,
    body: Vec<Block>,
    /// The colour of the section being written.
    current: Rgb,
    /// The width of the column being written, points.
    width: f32,
    /// The CV is written right to left: borders and other physical sides are mirrored.
    rtl: bool,
}

fn color(value: Rgb) -> Option<TextColor> {
    Some(TextColor::Rgb(value))
}

impl Builder<'_> {
    fn ink(&self) -> Rgb {
        rgb(&self.l.ink)
    }
    fn accent(&self) -> Rgb {
        rgb(&self.l.accent)
    }
    fn muted(&self) -> Rgb {
        rgb(&self.l.muted)
    }
    fn chars(&self, size: f32, bold: bool, value: Rgb, font: &str) -> CharProps {
        CharProps { font: Some(font.into()), size: Some(size), bold: Some(bold), color: color(value), ..Default::default() }
    }
    fn body_chars(&self) -> CharProps {
        self.chars(self.l.size, false, self.ink(), &self.l.body_font)
    }
    fn company_chars(&self) -> CharProps {
        CharProps { italic: Some(self.l.company_italic), ..self.chars(self.l.size, false, self.current, &self.l.body_font) }
    }
    fn space(&self, points: f32) -> f32 {
        points * self.l.gap
    }
    /// A paragraph made of runs, each with its own formatting.
    fn para(&self, runs: &[(&str, CharProps)], after: f32) -> Paragraph {
        let mut p = Paragraph::new();
        for (text, props) in runs {
            let at = p.len();
            let _ = p.insert_text(at, text, props);
        }
        p.props.space_before = Some(0.0);
        p.props.space_after = Some(after);
        p.props.line_spacing = Some(LineSpacing::Multiple(1.1 * self.l.gap.min(1.0) + 0.05));
        p
    }
    /// Left text with a detail (dates, place): right-aligned on the same line, or on the line
    /// below, as the design says.
    fn two_column(&mut self, left: &str, right: &str, left_props: CharProps, after: f32) {
        let muted = self.chars(self.l.size - 1.5, false, self.muted(), &self.l.body_font);
        // In a right-to-left CV a range like «2015 – 2018» reads from the right: start date first.
        // Right-to-left marks around the dash make it so, after a tab and on a line of its own.
        let rtl_range = self.rtl.then(|| right.replace(" – ", " \u{200f}–\u{200f} "));
        let right = rtl_range.as_deref().unwrap_or(right);
        if right.is_empty() || self.l.date_style == DateStyle::Right {
            let mut p = if right.is_empty() { self.para(&[(left, left_props)], after) } else { self.para(&[(left, left_props), (&format!("\t{right}"), muted)], after) };
            p.props.tabs = Some(vec![TabStop { pos: self.width, align: TabAlign::Right, leader: TabLeader::None }]);
            p.props.keep_next = Some(true);
            p.props.keep_lines = Some(true);
            self.body.push(Block::Para(p));
        } else {
            let mut p = self.para(&[(left, left_props)], 0.0);
            p.props.keep_next = Some(true);
            self.body.push(Block::Para(p));
            let mut d = self.para(&[(right, muted)], after);
            d.props.keep_next = Some(true);
            self.body.push(Block::Para(d));
        }
    }
    fn heading(&mut self, text: &str, key: &str) {
        let l = self.l;
        self.current = rgb(l.section_accent(key));
        let props = CharProps {
            small_caps: Some(l.heading_small_caps),
            spacing: (l.heading_spacing > 0.0).then_some(l.heading_spacing),
            ..self.chars(l.heading_size, true, self.current, &l.head_font)
        };
        let mut p = self.para(&[(&l.heading(text), props)], self.space(6.0)).styled("Heading1");
        p.props.space_before = Some(self.space(11.0));
        p.props.keep_next = Some(true);
        // Under the name (level 0): screen readers and the PDF's bookmarks see the name first and
        // the sections inside it.
        p.props.outline_level = Some(1);
        // A section with its own colour gets its line in that colour too.
        let rule = if l.section_colors.contains_key(key) { self.current } else { rgb(&l.rule) };
        let line = |width: f32, space: f32| Some(Border { style: BorderStyle::Single, width, color: Some(rule), space });
        match l.heading_style {
            HeadingStyle::Rule => p.props.borders = Some(Borders { bottom: line(0.6, 3.0), ..Default::default() }),
            HeadingStyle::RuleAbove => p.props.borders = Some(Borders { top: line(0.6, 3.0), ..Default::default() }),
            HeadingStyle::Double => p.props.borders = Some(Borders { top: line(0.6, 2.0), bottom: line(0.6, 2.0), ..Default::default() }),
            HeadingStyle::Bar => {
                // The bar stands at the start of the line: the right side in a right-to-left CV.
                p.props.borders = Some(if self.rtl { Borders { right: line(2.4, 5.0), ..Default::default() } } else { Borders { left: line(2.4, 5.0), ..Default::default() } });
                p.props.indent_left = Some(7.0);
            }
            HeadingStyle::Band => {
                p.props.shading = l.heading_fill.as_deref().map(rgb);
                p.props.indent_left = Some(4.0);
            }
            HeadingStyle::Plain => {}
        }
        self.body.push(Block::Para(p));
    }
    fn bullet(&mut self, text: &str, last: bool) {
        let mut p = self.para(&[(text, self.body_chars())], if last { self.space(8.0) } else { self.space(2.5) }).styled("ListParagraph");
        p.props.numbering = Some(NumRef { num: self.bullets, level: 0 });
        p.props.indent_left = Some(17.0);
        p.props.indent_first = Some(-11.0);
        p.props.keep_lines = Some(true);
        self.body.push(Block::Para(p));
    }
}

/// Decodes the project's portrait (a `data:image/jpeg;base64,` URL) to JPEG bytes.
pub fn photo_bytes(project: &Project) -> Option<Vec<u8>> {
    if !project.options.photo {
        return None;
    }
    let encoded = project.candidate.photo.strip_prefix("data:image/jpeg;base64,")?;
    base64::engine::general_purpose::STANDARD.decode(encoded).ok()
}

/// Pixel size (width, height) of a JPEG, read from its start-of-frame marker.
pub fn jpeg_size(b: &[u8]) -> Option<(u32, u32)> {
    if b.get(..2)? != [0xFF, 0xD8] {
        return None;
    }
    let mut i = 2;
    while i + 4 <= b.len() {
        if b[i] != 0xFF {
            i += 1;
            continue;
        }
        let m = b[i + 1];
        if m == 0xFF {
            i += 1;
            continue;
        }
        if m == 0x01 || (0xD0..=0xD8).contains(&m) {
            i += 2;
            continue;
        }
        let len = u16::from_be_bytes([b[i + 2], b[i + 3]]) as usize;
        if (0xC0..=0xCF).contains(&m) && !matches!(m, 0xC4 | 0xC8 | 0xCC) {
            let f = b.get(i + 5..i + 9)?;
            let (h, w) = (u32::from(u16::from_be_bytes([f[0], f[1]])), u32::from(u16::from_be_bytes([f[2], f[3]])));
            return (w > 0 && h > 0).then_some((w, h));
        }
        i += 2 + len;
    }
    None
}

/// Centred "cover" crop (left, top, right, bottom fractions) that fits a `w` x `h` picture to the
/// 25:32 portrait box without stretching; all zero when it already has that shape.
pub fn cover_crop(w: u32, h: u32) -> [f32; 4] {
    if w == 0 || h == 0 {
        return [0.0; 4];
    }
    let box_ratio = PHOTO_W / PHOTO_H;
    let ratio = w as f32 / h as f32;
    if (ratio / box_ratio - 1.0).abs() < 0.01 {
        [0.0; 4]
    } else if ratio > box_ratio {
        let side = (1.0 - box_ratio / ratio) / 2.0;
        [side, 0.0, side, 0.0]
    } else {
        let edge = (1.0 - ratio / box_ratio) / 2.0;
        [0.0, edge, 0.0, edge]
    }
}

/// The exported files' title, author, subject and keywords: «Name – CV», the name, and the
/// target role and the ad's keywords only where the CV's own text has them.
pub fn properties(project: &Project) -> (String, String, String, String) {
    let name = project.candidate.name.trim();
    let title = if name.is_empty() { "CV".to_string() } else { format!("{name} – CV") };
    let shown = crate::checks::plain_text(project).to_lowercase();
    let on_cv = |s: &&str| !s.trim().is_empty() && shown.contains(&s.trim().to_lowercase());
    let role = project.target.role.as_str();
    let subject = if on_cv(&role) { role.trim().to_string() } else { String::new() };
    let keywords = project.target.keywords.iter().map(String::as_str).filter(on_cv).map(str::trim).collect::<Vec<_>>().join(", ");
    (title, name.to_string(), subject, keywords)
}

/// The whole CV as a WordCraft document on A4: one column, or a sidebar when the design has one.
pub fn build(project: &Project) -> Document {
    // Hidden items are left out of this CV (see `ids`).
    let project = &*project.visible();
    let l = effective(project);
    let labels = text::labels(project);
    let mut doc = Document::new();
    let c = &project.candidate;
    // File properties hold only what the CV itself shows: a CV sent on to another employer must
    // not carry the company it was first written for, the ad's words it doesn't use, or anything
    // about this computer (WordCraft writes no user name, path or edit time).
    let (title, author, subject, keywords) = properties(project);
    doc.core.title = title;
    doc.core.creator = author;
    doc.core.subject = subject;
    doc.core.keywords = keywords;
    doc.core.description = c.headline.clone();
    let g = Geometry::of(project);
    let text_w = g.text_w();
    let sec = &mut doc.last_section;
    sec.page_w = g.page_w;
    sec.page_h = g.page_h;
    sec.margin_top = g.top;
    sec.margin_left = g.left;
    sec.margin_right = g.right;
    sec.margin_bottom = g.bottom;
    sec.footer = (g.bottom / 2.0).min(21.0);
    let mut numbering = (*doc.numbering).clone();
    let bullets = numbering.add_list(ListKind::Bullet);
    doc.numbering = Arc::new(numbering);
    let bytes = photo_bytes(project);
    let photo_crop = bytes.as_deref().and_then(jpeg_size).map_or([0.0; 4], |(w, h)| cover_crop(w, h));
    let photo = bytes.map(|bytes| doc.add_media(bytes, "jpeg"));
    let order = text::section_order(project);
    let rtl = project.is_right_to_left();
    // The agency's logo and «Presented by» block (format 2 designs; gone with «Use without the
    // agency»). The logo stays in the page body, never in the page header, so ATS read it as usual.
    let agency = l.agency.clone();
    let logo = agency.as_ref().and_then(|a| {
        let (bytes, kind, pw, ph) = l.logo_file()?;
        let scale = (LOGO_MAX_H / ph as f32).min(LOGO_MAX_W / pw as f32);
        Some(LogoPrint { media: doc.add_media(bytes, kind.ext()), w: pw as f32 * scale, h: ph as f32 * scale, place: a.logo_place, alt: a.name.trim().to_string() })
    });

    let body: Vec<Block> = match l.columns.clone() {
        None => {
            let mut b = Builder { l: &l, bullets, body: Vec::new(), current: rgb(&l.accent), width: text_w, rtl };
            write_logo(&mut b, logo.as_ref(), photo.is_some());
            write_header(&mut b, project, photo, photo_crop, true, true);
            if let Some(a) = &agency {
                write_agency(&mut b, project, a);
            }
            // A break "before" a section, or "after" one (the next section that has content).
            let mut pending = false;
            for key in &order {
                let at = b.body.len();
                write_section(&mut b, project, labels, key);
                if b.body.len() > at && at > 0 && (pending || project.options.page.page_breaks.contains(key)) {
                    if let Some(Block::Para(p)) = b.body.get_mut(at) {
                        p.props.page_break_before = Some(true);
                    }
                    pending = false;
                }
                if b.body.len() > at && project.options.page.page_breaks_after.contains(key) {
                    pending = true;
                }
            }
            b.body
        }
        Some(cols) => {
            // The sidebar's own colours: its text and headings on its fill, no bands inside it.
            let mut sd = l.clone();
            if let Some(t) = &cols.text {
                sd.ink = t.clone();
                sd.muted = t.clone();
            }
            if let Some(h) = &cols.heading {
                sd.accent = h.clone();
                sd.rule = h.clone();
                sd.section_colors.clear();
            }
            if sd.heading_style == HeadingStyle::Band {
                sd.heading_style = HeadingStyle::Rule;
            }
            if cols.header != HeaderPlace::Side {
                // The header band belongs to the header; in the sidebar only when the name is there.
                sd.header_fill = None;
                sd.header_text = None;
            }
            sd.header_align = HeaderAlign::Left;
            sd.date_style = DateStyle::Below;
            // A narrow column holds more when its spacing is a little tighter.
            sd.gap = (sd.gap * 0.9).max(0.75);
            const PAD: f32 = 9.0;
            const GAP: f32 = 16.0;
            let side_w = (text_w * cols.width).round();
            let main_w = text_w - side_w;
            let side_inner = side_w - 2.0 * PAD;
            let main_inner = main_w - GAP;
            if cols.header == HeaderPlace::Side {
                // The name on one line in the sidebar: smaller when it would not fit.
                let longest = c.name.split_whitespace().map(|w| w.chars().count()).max().unwrap_or(1).max(1) as f32;
                let whole = c.name.chars().count().max(1) as f32;
                let fit_line = side_inner / (whole * 0.56);
                let fit_word = side_inner / (longest * 0.62);
                sd.name_size = sd.name_size.min(if fit_line >= 16.0 { fit_line } else { fit_word }).max(14.0);
            }
            let mut side = Builder { l: &sd, bullets, body: Vec::new(), current: rgb(&sd.accent), width: side_inner, rtl };
            let mut main = Builder { l: &l, bullets, body: Vec::new(), current: rgb(&l.accent), width: main_inner, rtl };
            let contact_in_side = cols.sections.iter().any(|k| k == "contact");
            let mut top = Builder { l: &l, bullets, body: Vec::new(), current: rgb(&l.accent), width: text_w, rtl };
            match cols.header {
                HeaderPlace::Top => {
                    write_logo(&mut top, logo.as_ref(), photo.is_some());
                    write_header(&mut top, project, photo, photo_crop, !contact_in_side, true)
                }
                HeaderPlace::Main => {
                    write_logo(&mut main, logo.as_ref(), false);
                    write_header(&mut main, project, photo, photo_crop, !contact_in_side, false)
                }
                HeaderPlace::Side => {
                    write_logo(&mut side, logo.as_ref(), false);
                    write_header(&mut side, project, photo, photo_crop, !contact_in_side, false)
                }
            }
            // The «Presented by» block at the top of the sidebar (under the name when it is there).
            if let Some(a) = &agency {
                write_agency(&mut side, project, a);
            }
            if contact_in_side {
                let parts = text::contact_parts(project);
                if !parts.is_empty() {
                    side.heading(labels.contact, "contact");
                    for part in parts {
                        let p = side.para(&[(&part, side.chars(sd.size - 0.5, false, side.ink(), &sd.body_font))], 2.5);
                        side.body.push(Block::Para(p));
                    }
                }
            }
            // Where the main column starts a new page (index into main.body).
            let mut breaks: Vec<usize> = Vec::new();
            let mut pending = false;
            for key in &order {
                if cols.sections.iter().any(|k| k == key) {
                    write_section(&mut side, project, labels, key);
                } else {
                    let at = main.body.len();
                    write_section(&mut main, project, labels, key);
                    if main.body.len() > at && at > 0 && (pending || project.options.page.page_breaks.contains(key)) {
                        breaks.push(at);
                        pending = false;
                    }
                    if main.body.len() > at && project.options.page.page_breaks_after.contains(key) {
                        pending = true;
                    }
                }
            }
            let first = |blocks: &mut Vec<Block>| {
                // The first heading in a column starts at the top, not after a gap.
                if let Some(Block::Para(p)) = blocks.first_mut() {
                    p.props.space_before = Some(0.0);
                }
            };
            first(&mut side.body);
            first(&mut main.body);
            let ensure = |mut v: Vec<Block>| {
                if v.is_empty() {
                    v.push(Block::Para(Paragraph::new()));
                }
                v
            };
            // The main column in parts, one per page break; the sidebar fills the first part and
            // its colour continues beside the rest.
            let mut parts: Vec<Vec<Block>> = Vec::new();
            let mut rest = main.body;
            for at in breaks.iter().rev() {
                parts.push(rest.split_off(*at));
            }
            parts.push(rest);
            parts.reverse();
            let full_page = RowProps { height: Some(g.page_h - g.top - g.bottom - 40.0), height_rule: HeightRule::AtLeast, ..Default::default() };
            let mut side_blocks = Some(side.body);
            let mut out = top.body;
            for (i, mut part) in parts.into_iter().enumerate() {
                if i > 0 {
                    // A tiny paragraph that starts the next page; a table cannot start one itself.
                    let mut p = Paragraph::new();
                    let _ = p.insert_text(0, " ", &CharProps { size: Some(1.0), ..Default::default() });
                    p.props.page_break_before = Some(true);
                    p.props.space_after = Some(0.0);
                    p.props.line_spacing = Some(LineSpacing::Exactly(1.0));
                    out.push(Block::Para(p));
                    first(&mut part);
                }
                let side_cell = Cell {
                    props: CellProps { span: 1, width: Some(side_w), shading: cols.fill.as_deref().map(rgb), margins: Some([PAD, PAD, PAD, PAD]), ..Default::default() },
                    blocks: ensure(side_blocks.take().unwrap_or_default()).into_iter().map(Arc::new).collect(),
                    controls: Default::default(),
                };
                let (ml, mr) = if cols.side == ColumnSide::Left { (GAP, 0.0) } else { (0.0, GAP) };
                let main_cell = Cell {
                    props: CellProps { span: 1, width: Some(main_w), margins: Some([0.0, ml, 0.0, mr]), ..Default::default() },
                    blocks: ensure(part).into_iter().map(Arc::new).collect(),
                    controls: Default::default(),
                };
                let (cells, grid) = if cols.side == ColumnSide::Left { (vec![side_cell, main_cell], vec![side_w, main_w]) } else { (vec![main_cell, side_cell], vec![main_w, side_w]) };
                // With nothing above the columns, the sidebar runs to the foot of the page.
                let props = if i == 0 && cols.header == HeaderPlace::Top { RowProps::default() } else { full_page.clone() };
                out.push(Block::Table(Table {
                    props: TableProps { width: Some(text_w), fixed: true, cell_margins: Some([0.0; 4]), description: Some("CV i to spalter".into()), ..Default::default() },
                    grid,
                    rows: vec![Row { props, cells, controls: Default::default() }],
                    controls: Default::default(),
                }));
            }
            out
        }
    };

    // Footer: name on the left, "page / pages" on the right.
    let small = CharProps { font: Some(l.body_font.clone()), size: Some(8.0), color: color(rgb(&l.muted)), ..Default::default() };
    let mut footer = Paragraph::new();
    let _ = footer.insert_text(0, &format!("{}\t", c.name), &small);
    for (instr, sep) in [("PAGE", " / "), ("NUMPAGES", "")] {
        let at = footer.len();
        let _ = footer.insert_object(at, InlineObject::Field { instr: instr.into(), result: "1".into(), locked: false, dirty: true, code: false, form: String::new() }, &small);
        let at = footer.len();
        if !sep.is_empty() {
            let _ = footer.insert_text(at, sep, &small);
        }
    }
    footer.props.tabs = Some(vec![TabStop { pos: text_w, align: TabAlign::Right, leader: TabLeader::None }]);
    footer.props.align = Some(Align::Left);
    let footer_id = doc.add_part(PartKind::Footer, vec![para_block(footer)]);
    doc.last_section.footers.default = Some(footer_id);

    doc.body = body.into_iter().map(Arc::new).collect();
    // The CV's language on every run (the PDF's /Lang, spell checking in Word), and for a
    // right-to-left language every paragraph, the columns and the two-column table read from
    // the right: headings and bullets at the right edge, full stops where they belong.
    let lang = project.language_code();
    let styles = Arc::make_mut(&mut doc.styles);
    styles.default_chr.lang = Some(lang.to_string());
    if rtl {
        styles.default_chr.lang_bidi = Some(lang.to_string());
        styles.default_para.bidi = Some(true);
        doc.last_section.rtl = true;
        for block in doc.body.iter_mut() {
            if let Block::Table(t) = Arc::make_mut(block) {
                t.props.bidi_visual = true;
            }
        }
    }
    doc.ensure_nonempty();
    doc
}

/// The agency's logo on its own line at the top of the column, before the name. Its alt text is
/// the agency's name (a figure in the tagged PDF, an inline picture in Word).
fn write_logo(b: &mut Builder<'_>, logo: Option<&LogoPrint>, beside_photo: bool) {
    let Some(logo) = logo else { return };
    let scale = (b.width / logo.w).min(1.0);
    let image = InlineObject::Image { media: logo.media.clone(), w: logo.w * scale, h: logo.h * scale, alt: logo.alt.clone(), float: Float::default(), crop: [0.0; 4], fx: Default::default(), ole: None };
    let mut p = Paragraph::new();
    let _ = p.insert_object(0, image, &CharProps::default());
    p.props.space_before = Some(0.0);
    p.props.space_after = Some(b.space(8.0));
    p.props.keep_next = Some(true);
    p.props.align = Some(match logo.place {
        LogoPlace::TopLeft => Align::Left,
        LogoPlace::TopRight => Align::Right,
        LogoPlace::AboveName if b.l.header_align == HeaderAlign::Center => Align::Center,
        LogoPlace::AboveName => Align::Left,
    });
    if beside_photo {
        // The portrait floats in the top corner: the logo keeps clear of it.
        p.props.indent_right = Some(PHOTO_W + 22.0);
    }
    b.body.push(Block::Para(p));
}

/// «Presented by» with the agency's name and contact person: real text, so applicant-tracking
/// systems and screen readers read it. Under the header in one column; at the top of the sidebar.
fn write_agency(b: &mut Builder<'_>, project: &Project, a: &Agency) {
    let l = b.l;
    let c = &a.contact;
    let label = crate::layouts::presented_by(project, a);
    let small = |bold: bool, value: Rgb| b.chars(l.size - 1.5, bold, value, &l.body_font);
    let mut lines: Vec<Paragraph> = Vec::new();
    lines.push(b.para(&[(&label, small(true, b.muted()))], 1.0));
    let person = [c.person.trim(), c.title.trim()].iter().filter(|s| !s.is_empty()).copied().collect::<Vec<_>>().join(", ");
    let name = a.name.trim();
    if person.is_empty() {
        lines.push(b.para(&[(name, b.chars(l.size, true, b.ink(), &l.body_font))], 1.0));
    } else {
        lines.push(b.para(&[(name, b.chars(l.size, true, b.ink(), &l.body_font)), (&format!("  ·  {person}"), b.chars(l.size, false, b.ink(), &l.body_font))], 1.0));
    }
    let reach = [c.phone.trim(), c.email.trim(), c.web.trim()].iter().filter(|s| !s.is_empty()).map(|s| if b.rtl { format!("\u{200E}{s}\u{200E}") } else { s.to_string() }).collect::<Vec<_>>();
    if !reach.is_empty() {
        lines.push(b.para(&[(&reach.join("  ·  "), b.chars(l.size - 1.0, false, b.muted(), &l.body_font))], 1.0));
    }
    let bar = Some(Border { style: BorderStyle::Single, width: 1.8, color: Some(b.accent()), space: 5.0 });
    let count = lines.len();
    for (i, mut p) in lines.into_iter().enumerate() {
        p.props.borders = Some(if b.rtl { Borders { right: bar, ..Default::default() } } else { Borders { left: bar, ..Default::default() } });
        p.props.indent_left = Some(7.0);
        p.props.keep_next = Some(i + 1 < count);
        p.props.keep_lines = Some(true);
        if i + 1 == count {
            p.props.space_after = Some(b.space(10.0));
        }
        b.body.push(Block::Para(p));
    }
}

/// Name, headline and contact line (or no contact line when the sidebar lists it). A floating
/// portrait goes in the top-right corner; in a column it stands above the name.
fn write_header(b: &mut Builder<'_>, project: &Project, photo: Option<String>, photo_crop: [f32; 4], contact_line: bool, float_photo: bool) {
    let l = b.l;
    let c = &project.candidate;
    let band = l.header_fill.as_deref().map(rgb);
    let on_band = |normal: Rgb| l.header_text.as_deref().map(rgb).unwrap_or(normal);
    let center = l.header_align == HeaderAlign::Center;
    let header_indent = if photo.is_some() && float_photo { PHOTO_W + 22.0 } else { 0.0 };
    // Padding around the band, drawn in the band's own colour, the same on every line so the
    // band's edges line up.
    let pad = |space: f32| Some(Border { style: BorderStyle::Single, width: 6.0, color: band, space });
    let dress = |p: &mut Paragraph| {
        p.props.indent_right = Some(header_indent);
        if center {
            p.props.align = Some(Align::Center);
            p.props.indent_left = Some(header_indent);
        }
        if band.is_some() {
            // One unbroken band: no spacing between the lines (it would show as white gaps).
            p.props.shading = band;
            p.props.space_after = Some(0.0);
            p.props.indent_left = Some(p.props.indent_left.unwrap_or(0.0) + 8.0);
            p.props.indent_right = Some(header_indent + 8.0);
            p.props.borders = Some(Borders { left: pad(0.0), right: pad(0.0), ..Default::default() });
        }
    };

    let name_text = if l.name_upper { c.name.to_uppercase() } else { c.name.clone() };
    let name_props = CharProps { spacing: (l.name_spacing > 0.0).then_some(l.name_spacing), ..b.chars(l.name_size, l.name_bold, on_band(b.ink()), &l.head_font) };
    let mut name = b.para(&[(&name_text, name_props)], 4.0).styled("Title");
    // The CV's top heading (H1 in the tagged PDF); the sections are level 1 under it.
    name.props.outline_level = Some(0);
    dress(&mut name);
    if band.is_some() {
        name.props.borders = Some(Borders { top: pad(2.0), left: pad(0.0), right: pad(0.0), ..Default::default() });
    }
    if let Some(media) = photo.clone() {
        if float_photo {
            let float = Float { wrap: Wrap::InFrontOfText, h_rel: Anchor::Margin, v_rel: Anchor::Margin, h_align: Some(FloatAlign::End), v_align: Some(FloatAlign::Start), ..Default::default() };
            let image = InlineObject::Image { media, w: PHOTO_W, h: PHOTO_H, alt: c.name.clone(), float, crop: photo_crop, fx: Default::default(), ole: None };
            let _ = name.insert_object(0, image, &CharProps::default());
        } else {
            // In a column the portrait stands on its own line above the name.
            let w = PHOTO_W.min(b.width);
            let image = InlineObject::Image { media, w, h: w * PHOTO_H / PHOTO_W, alt: c.name.clone(), float: Float::default(), crop: photo_crop, fx: Default::default(), ole: None };
            let mut p = Paragraph::new();
            let _ = p.insert_object(0, image, &CharProps::default());
            p.props.space_after = Some(8.0);
            b.body.push(Block::Para(p));
        }
    }
    b.body.push(Block::Para(name));
    let mut headline = b.para(&[(&c.headline, b.chars(l.size + 1.5, true, on_band(b.accent()), &l.body_font))], 4.0);
    dress(&mut headline);
    b.body.push(Block::Para(headline));
    if !contact_line {
        if let Some(Block::Para(last)) = b.body.last_mut() {
            last.props.space_after = Some(if band.is_some() { 14.0 } else { 8.0 });
        }
        return;
    }
    let mut contact = b.para(&[(&text::contact_parts(project).join("  ·  "), b.chars(l.size - 1.0, false, on_band(b.muted()), &l.body_font))], 6.0);
    dress(&mut contact);
    if band.is_some() {
        contact.props.borders = Some(Borders { bottom: pad(2.0), left: pad(0.0), right: pad(0.0), ..Default::default() });
        contact.props.space_after = Some(14.0);
    }
    if photo.is_some() && float_photo {
        // Keep the first heading below the portrait.
        contact.props.space_after = Some(20.0);
    }
    b.body.push(Block::Para(contact));
}

/// One section of the CV, written by the builder of the column it belongs in.
fn write_section(b: &mut Builder<'_>, project: &Project, labels: &text::Labels, key: &str) {
    let l = b.l;
    let c = &project.candidate;
    match key {
        "profile" => {
            if c.summary.trim().is_empty() {
                return;
            }
            b.heading(labels.profile, "profile");
            let p = b.para(&[(&c.summary, b.body_chars())], b.space(4.0));
            b.body.push(Block::Para(p));
        }
        "skills" => {
            let groups = text::group_skills(&project.skills);
            if groups.is_empty() {
                return;
            }
            b.heading(labels.skills, "skills");
            for (group, names) in groups {
                let bold = b.chars(l.size, true, b.ink(), &l.body_font);
                let label = if group.is_empty() { String::new() } else { format!("{group}: ") };
                let p = b.para(&[(&label, bold), (&names.join(", "), b.body_chars())], b.space(2.5));
                b.body.push(Block::Para(p));
            }
        }
        "experience" => {
            let jobs = text::sort_jobs(&project.experience);
            if jobs.is_empty() {
                return;
            }
            b.heading(labels.experience, "experience");
            for job in jobs {
                let title_props = b.chars(l.size, true, b.ink(), &l.body_font);
                b.two_column(&job.title, &text::period(job, labels), title_props, 1.0);
                let company_props = b.company_chars();
                b.two_column(&job.company, &job.location, company_props, 3.0);
                for (i, bullet) in job.bullets.iter().enumerate() {
                    b.bullet(bullet, i + 1 == job.bullets.len());
                }
            }
        }
        "education" => {
            let education = text::sort_education(&project.education);
            if education.is_empty() {
                return;
            }
            b.heading(labels.education, "education");
            for item in education {
                let props = b.chars(l.size, true, b.ink(), &l.body_font);
                b.two_column(&item.qualification, &text::year_range(&item.start, &item.end), props, 1.0);
                let place = b.para(&[(&item.institution, b.company_chars())], b.space(6.0));
                b.body.push(Block::Para(place));
            }
        }
        "certifications" => {
            let certs = text::sort_certifications(&project.certifications);
            if certs.is_empty() {
                return;
            }
            b.heading(labels.certifications, "certifications");
            for cert in certs {
                let rest: Vec<&str> = [cert.issuer.as_str(), cert.year.as_str()].into_iter().filter(|s| !s.is_empty()).collect();
                let detail = if rest.is_empty() { String::new() } else { format!(" · {}", rest.join(" · ")) };
                let p = b.para(&[(&cert.name, b.chars(l.size, true, b.ink(), &l.body_font)), (&detail, b.chars(l.size, false, b.muted(), &l.body_font))], b.space(2.5));
                b.body.push(Block::Para(p));
            }
        }
        "languages" => {
            if project.languages.is_empty() {
                return;
            }
            b.heading(labels.languages, "languages");
            let line = project.languages.iter().map(|x| format!("{}: {}", x.name, x.level)).collect::<Vec<_>>().join(" · ");
            let p = b.para(&[(&line, b.body_chars())], b.space(4.0));
            b.body.push(Block::Para(p));
        }
        "interests" => {
            let interests = text::selected_interests(project);
            if interests.is_empty() {
                return;
            }
            b.heading(labels.interests, "interests");
            let p = b.para(&[(&interests.join(" · "), b.body_chars())], b.space(4.0));
            b.body.push(Block::Para(p));
        }
        id => {
            let Some(section) = project.custom_sections.iter().find(|s| s.id == id) else { return };
            let items: Vec<_> = section.items.iter().filter(|i| !i.title.trim().is_empty() || !i.bullets.is_empty()).collect();
            if section.title.trim().is_empty() || items.is_empty() {
                return;
            }
            b.heading(&section.title, id);
            for item in items {
                let props = b.chars(l.size, true, b.ink(), &l.body_font);
                let lone = item.subtitle.is_empty() && item.bullets.is_empty();
                b.two_column(&item.title, &item.date, props, if lone { b.space(4.0) } else { 1.0 });
                if !item.subtitle.is_empty() {
                    let p = b.para(&[(&item.subtitle, b.company_chars())], if item.bullets.is_empty() { b.space(6.0) } else { 3.0 });
                    b.body.push(Block::Para(p));
                }
                for (i, bullet) in item.bullets.iter().enumerate() {
                    b.bullet(bullet, i + 1 == item.bullets.len());
                }
            }
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ExportError {
    #[error("Word export failed: {0}")]
    Docx(#[from] wordcraft_docx::DocxError),
    #[error("PDF export failed: {0}")]
    Pdf(#[from] wordcraft_pdf::PdfError),
}

/// Number of A4 pages the CV fills with this layout.
pub fn page_count(doc: &Document) -> usize {
    wordcraft_layout::layout(doc, &mut wordcraft_layout::LayoutCache::new(), &Default::default()).pages.len()
}

pub fn to_docx(doc: &Document) -> Result<Vec<u8>, ExportError> {
    Ok(wordcraft_docx::write(doc)?)
}

/// Tagged PDF with embedded font subsets and selectable text, in the CV's language. Written as
/// PDF/UA-1 when it passes krilla's PDF/UA-1 checks (see [`pdf_ua_problems`]), else as a plain
/// tagged PDF.
pub fn to_pdf(doc: &Document) -> Result<Vec<u8>, ExportError> {
    Ok(wordcraft_pdf::export(doc, &pdf_options())?)
}

fn pdf_options() -> wordcraft_pdf::PdfOptions {
    wordcraft_pdf::PdfOptions { tagged: true, pdf_ua: true, links: true, ..Default::default() }
}

/// What keeps the CV's PDF from passing krilla's PDF/UA-1 checks, one line each (empty: it
/// passes). For tests and diagnostics; not a full PDF/UA validator.
pub fn pdf_ua_problems(doc: &Document) -> Result<Vec<String>, ExportError> {
    Ok(wordcraft_pdf::pdf_ua_problems(doc, &pdf_options())?)
}