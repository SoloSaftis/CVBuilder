//! Designs. Same strict rules as the HTML builder: one text column, the same section names, real
//! text only (no tables, text boxes, icons or skill bars), contact details in the body, standard
//! fonts. A design only changes typography, colour and spacing, so the machine-read text is the
//! same in every design.
//!
//! Built-in designs are CVBuilder's own four plus remakes of open-source templates
//! (`designs.json`, each with its credit). People can import their own as `.cvdesign.json`
//! files; the format is in `DESIGN-FORMAT.md` and checked by [`parse`].
use std::collections::BTreeMap;
use std::sync::{LazyLock, RwLock};

use serde::{Deserialize, Serialize};
use wordcraft_doc::Rgb;

use crate::model::{ColumnsChoice, Palette, Project};

/// The first format: typography, colours, spacing and an optional sidebar.
pub const FORMAT: &str = "cvbuilder-design/1";
/// Version 2 (CVBuilder 1.5) adds an agency's logo and contact block ([`Agency`]), a house
/// section order and default sections. It is defined whole in 1.5: the reader refuses unknown
/// fields, so later versions add nothing to it.
pub const FORMAT_V2: &str = "cvbuilder-design/2";
/// The largest design file CVBuilder reads (a 200 KB logo is about 270 KB as base64).
pub const MAX_FILE: usize = 1024 * 1024;
/// Text fields of the agency: name, label and each contact field, at most this many characters.
pub const MAX_AGENCY_TEXT: usize = 120;
pub const MAX_SECTION_ORDER: usize = 30;
pub const MAX_DEFAULT_SECTIONS: usize = 12;

/// Where the agency's logo stands, at the top of the page body (never in the page header, so
/// applicant-tracking systems read the CV as usual).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum LogoPlace {
    #[default]
    TopLeft,
    TopRight,
    /// Directly above the candidate's name, aligned like the header.
    AboveName,
}

/// The agency's contact person in the «Presented by» block. Every field may be empty.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub struct AgencyContact {
    pub person: String,
    pub title: String,
    pub phone: String,
    pub email: String,
    pub web: String,
}

/// What a CV in the agency's design keeps as the agency set it. The text and the section order
/// stay editable. It keeps the style consistent; it is not protection (anyone can edit the file).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub struct Lock {
    /// The design's fonts and text size.
    pub fonts: bool,
    /// The palette and the section colours.
    pub colours: bool,
    /// Columns (one column or a sidebar).
    pub layout: bool,
}

impl Lock {
    pub fn any(&self) -> bool {
        self.fonts || self.colours || self.layout
    }
}

/// A recruitment or staffing agency's branding on the CVs it sends out (format 2).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Agency {
    /// Always also written as real text on the CV, so ATS and screen readers read it.
    pub name: String,
    /// A PNG or JPEG as base64 (see [`crate::logo`]); empty for none. Cleaned when imported.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub logo: String,
    #[serde(default)]
    pub logo_place: LogoPlace,
    #[serde(default)]
    pub contact: AgencyContact,
    /// The line above the block, as the agency wrote it; empty uses the CV language's own
    /// «Presented by».
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub lock: Lock,
}

/// An empty section the agency asks for (format 2). Empty sections never print.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DefaultSection {
    pub id: String,
    pub title: String,
}

/// Fonts a design may use: on every Windows and Mac with Office, and read correctly by ATS.
pub const FONTS: [&str; 14] =
    ["Arial", "Calibri", "Cambria", "Georgia", "Garamond", "Times New Roman", "Verdana", "Trebuchet MS", "Tahoma", "Palatino Linotype", "Book Antiqua", "Century Gothic", "Segoe UI", "Aptos"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HeadingStyle {
    /// A thin rule under the heading.
    Rule,
    /// A thin rule over the heading.
    RuleAbove,
    /// Rules over and under.
    Double,
    /// A short bar to the left of the heading.
    Bar,
    /// A shaded band behind the heading.
    Band,
    /// No line.
    Plain,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Align {
    Left,
    Center,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DateStyle {
    /// On the title's line, right-aligned.
    Right,
    /// On its own line under the title.
    Below,
}

/// What kind of job a design suits: (id, label). The design list is grouped by these.
pub const CATEGORIES: [(&str, &str); 7] = [
    ("formell", "Formell · jus, finans, offentlig sektor, ledelse"),
    ("teknisk", "Teknisk · IT, ingeniør, industri"),
    ("naeringsliv", "Næringsliv · salg, konsulent, prosjekt"),
    ("kreativ", "Kreativ · design, media, markedsføring"),
    ("akademisk", "Akademisk · forskning, undervisning, helse"),
    ("kompakt", "Kompakt · lang erfaring, mye innhold"),
    ("forstejobb", "Første jobb · studenter og nyutdannede"),
];

pub fn category_label(id: &str) -> &'static str {
    CATEGORIES.iter().find(|(c, _)| *c == id).map(|(_, l)| *l).unwrap_or("Andre")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HeaderPlace {
    /// Name and headline across the full width, above both columns.
    Top,
    /// At the top of the main column.
    Main,
    /// At the top of the sidebar.
    Side,
}

/// A sidebar: a second column for short sections (contact, skills, languages …). Two columns
/// look good but are read less reliably by older applicant-tracking systems, so CVBuilder warns.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Columns {
    pub side: Side,
    /// The sidebar's share of the text width, 0.25–0.42.
    pub width: f32,
    #[serde(default)]
    pub fill: Option<String>,
    /// Text colour in the sidebar (with `fill`).
    #[serde(default)]
    pub text: Option<String>,
    /// Heading colour in the sidebar.
    #[serde(default)]
    pub heading: Option<String>,
    /// Section keys in the sidebar; `contact` lists the contact details there.
    pub sections: Vec<String>,
    pub header: HeaderPlace,
}

/// One design, exactly as stored in a `.cvdesign.json` file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Design {
    pub format: String,
    pub id: String,
    pub name: String,
    pub description: String,
    #[serde(default)]
    pub credit: String,
    pub body_font: String,
    pub head_font: String,
    /// Body size in points.
    pub size: f32,
    pub name_size: f32,
    pub name_bold: bool,
    #[serde(default)]
    pub name_upper: bool,
    #[serde(default)]
    pub name_spacing: f32,
    pub accent: String,
    pub ink: String,
    pub muted: String,
    pub rule: String,
    pub header_align: Align,
    #[serde(default)]
    pub header_fill: Option<String>,
    #[serde(default)]
    pub header_text: Option<String>,
    pub heading_style: HeadingStyle,
    #[serde(default)]
    pub heading_fill: Option<String>,
    pub heading_upper: bool,
    #[serde(default)]
    pub heading_small_caps: bool,
    #[serde(default)]
    pub heading_spacing: f32,
    pub heading_size: f32,
    pub date_style: DateStyle,
    #[serde(default)]
    pub company_italic: bool,
    /// Spacing multiplier.
    pub gap: f32,
    /// A colour per section (`experience`, `skills` …) for its heading, line and organisation
    /// names. Sections not listed use `accent`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub section_colors: BTreeMap<String, String>,
    /// What kind of job the design suits (see [`CATEGORIES`]).
    #[serde(default)]
    pub category: String,
    /// Two columns, or `None` for the single column ATS read best.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub columns: Option<Columns>,
    /// Format 2: the agency whose logo and contact block the CV carries.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agency: Option<Agency>,
    /// Format 2: the house order of sections, set when the design is chosen. Sections it does not
    /// name keep their place after the named ones; the person can still move them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub section_order: Vec<String>,
    /// Format 2: empty sections added when the design is chosen.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub default_sections: Vec<DefaultSection>,
    /// Set by CVBuilder, not in files: true for designs the person imported.
    #[serde(skip)]
    pub imported: bool,
}

/// `#RRGGBB` → colour (black when unreadable; [`parse`] refuses such files).
pub fn rgb(hex: &str) -> Rgb {
    let h = hex.trim_start_matches('#');
    let byte = |i: usize| h.get(i..i + 2).and_then(|s| u8::from_str_radix(s, 16).ok()).unwrap_or(0);
    Rgb(byte(0), byte(2), byte(4))
}

fn is_hex(s: &str) -> bool {
    s.len() == 7 && s.starts_with('#') && s[1..].chars().all(|c| c.is_ascii_hexdigit())
}

/// WCAG contrast ratio between two colours.
pub fn contrast(a: Rgb, b: Rgb) -> f32 {
    let lum = |c: Rgb| {
        let ch = |v: u8| {
            let v = f32::from(v) / 255.0;
            if v <= 0.039_28 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * ch(c.0) + 0.7152 * ch(c.1) + 0.0722 * ch(c.2)
    };
    let (x, y) = (lum(a), lum(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

const WHITE: Rgb = Rgb(255, 255, 255);

impl Design {
    pub fn heading(&self, text: &str) -> String {
        if self.heading_upper { text.to_uppercase() } else { text.to_string() }
    }

    /// Everything wrong with the design, in plain Norwegian. Empty when it can be used.
    pub fn problems(&self) -> Vec<String> {
        let mut out = Vec::new();
        if self.format != FORMAT && self.format != FORMAT_V2 {
            out.push(format!("«format» må være «{FORMAT_V2}»."));
        } else if self.format == FORMAT && self.uses_v2() {
            out.push(V2_NEEDED.into());
        }
        self.v2_problems(&mut out);
        if !(2..=40).contains(&self.id.len()) || !self.id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
            out.push("«id» må ha 2–40 tegn: små bokstaver a–z, tall og bindestrek.".into());
        }
        if self.name.trim().is_empty() {
            out.push("«name» mangler.".into());
        }
        for (field, font) in [("body_font", &self.body_font), ("head_font", &self.head_font)] {
            if !FONTS.contains(&font.as_str()) {
                out.push(format!("«{field}»: «{font}» er ikke en av de tillatte skriftene ({}).", FONTS.join(", ")));
            }
        }
        let range = |out: &mut Vec<String>, field: &str, v: f32, lo: f32, hi: f32| {
            if !(lo..=hi).contains(&v) {
                out.push(format!("«{field}» må være mellom {lo} og {hi}."));
            }
        };
        range(&mut out, "size", self.size, 9.5, 12.0);
        range(&mut out, "name_size", self.name_size, 16.0, 34.0);
        range(&mut out, "name_spacing", self.name_spacing, 0.0, 3.0);
        range(&mut out, "heading_spacing", self.heading_spacing, 0.0, 3.0);
        range(&mut out, "heading_size", self.heading_size, 9.0, 16.0);
        range(&mut out, "gap", self.gap, 0.75, 1.3);
        let mut colors: Vec<(&str, &str)> = vec![("accent", &self.accent), ("ink", &self.ink), ("muted", &self.muted), ("rule", &self.rule)];
        for (field, value) in [("header_fill", &self.header_fill), ("header_text", &self.header_text), ("heading_fill", &self.heading_fill)] {
            if let Some(v) = value {
                colors.push((field, v));
            }
        }
        for (key, value) in &self.section_colors {
            colors.push(("section_colors", value));
            if !crate::text::SECTION_KEYS.contains(&key.as_str()) {
                out.push(format!("«section_colors»: «{key}» er ikke en seksjon ({}).", crate::text::SECTION_KEYS.join(", ")));
            }
        }
        if !self.category.is_empty() && !CATEGORIES.iter().any(|(c, _)| *c == self.category) {
            out.push(format!("«category» må være en av: {}.", CATEGORIES.iter().map(|(c, _)| *c).collect::<Vec<_>>().join(", ")));
        }
        if let Some(cols) = &self.columns {
            range(&mut out, "columns.width", cols.width, 0.25, 0.42);
            for k in &cols.sections {
                if k != "contact" && !crate::text::SECTION_KEYS.contains(&k.as_str()) {
                    out.push(format!("«columns.sections»: «{k}» er ikke en seksjon."));
                }
            }
            for (field, value) in [("columns.fill", &cols.fill), ("columns.text", &cols.text), ("columns.heading", &cols.heading)] {
                if let Some(v) = value {
                    colors.push((field, v));
                }
            }
            if let (Some(fill), true) = (&cols.fill, cols.fill.as_deref().is_some_and(is_hex)) {
                let text = cols.text.as_deref().unwrap_or(&self.ink);
                if is_hex(text) && contrast(rgb(fill), rgb(text)) < 4.5 {
                    out.push("«columns.text» er for svak mot «columns.fill» (kontrast under 4,5:1).".into());
                }
                let heading = cols.heading.as_deref().unwrap_or(&self.accent);
                if is_hex(heading) && contrast(rgb(fill), rgb(heading)) < 3.0 {
                    out.push("«columns.heading» er for svak mot «columns.fill» (kontrast under 3:1).".into());
                }
            }
        }
        let mut colors_ok = true;
        for (field, value) in colors {
            if !is_hex(value) {
                out.push(format!("«{field}» må være en farge som «#2F4A66»."));
                colors_ok = false;
            }
        }
        if self.header_fill.is_some() != self.header_text.is_some() {
            out.push("«header_fill» og «header_text» må settes sammen (eller begge være null).".into());
        }
        if self.heading_style == HeadingStyle::Band && self.heading_fill.is_none() {
            out.push("«heading_style» «band» trenger «heading_fill».".into());
        }
        if colors_ok {
            if contrast(rgb(&self.ink), WHITE) < 4.5 {
                out.push("«ink» er for lys til brødtekst (kontrast under 4,5:1 mot hvitt).".into());
            }
            if contrast(rgb(&self.muted), WHITE) < 3.0 {
                out.push("«muted» er for lys (kontrast under 3:1 mot hvitt).".into());
            }
            if let (Some(fill), Some(text)) = (&self.header_fill, &self.header_text) {
                if contrast(rgb(fill), rgb(text)) < 4.5 {
                    out.push("«header_text» er for svak mot «header_fill» (kontrast under 4,5:1).".into());
                }
            }
            let heading_bg = self.heading_fill.as_deref().filter(|_| self.heading_style == HeadingStyle::Band).map(rgb).unwrap_or(WHITE);
            if contrast(rgb(&self.accent), heading_bg) < 3.0 {
                out.push("«accent» er for svak for overskrifter (kontrast under 3:1).".into());
            }
            for (key, value) in &self.section_colors {
                if contrast(rgb(value), heading_bg) < 3.0 {
                    out.push(format!("«section_colors» «{key}» er for svak for overskrifter (kontrast under 3:1)."));
                }
            }
        }
        out
    }
}

/// A format 1 file with format 2 fields.
pub const V2_NEEDED: &str = "«format» må være «cvbuilder-design/2» når filen har «agency», «section_order» eller «default_sections».";
pub const AGENCY_NAME_MISSING: &str = "«agency.name» mangler.";
pub const DEFAULT_SECTION_TWICE: &str = "«default_sections» har to deler med samme id.";

fn length_ok(s: &str, max: usize) -> bool {
    s.chars().count() <= max && !s.chars().any(|c| c.is_control())
}

impl Design {
    /// The design has fields only format 2 knows.
    pub fn uses_v2(&self) -> bool {
        self.agency.is_some() || !self.section_order.is_empty() || !self.default_sections.is_empty()
    }

    /// The agency, house order and default sections: every value in its limits. The logo itself
    /// is checked (decoded) by [`parse`].
    fn v2_problems(&self, out: &mut Vec<String>) {
        let too_long = |out: &mut Vec<String>, field: &str, max: usize| out.push(format!("«{field}» må ha høyst {max} tegn, uten linjeskift."));
        if let Some(a) = &self.agency {
            if a.name.trim().is_empty() {
                out.push(AGENCY_NAME_MISSING.into());
            }
            let c = &a.contact;
            for (field, value) in [("agency.name", &a.name), ("agency.label", &a.label), ("agency.contact.person", &c.person), ("agency.contact.title", &c.title), ("agency.contact.phone", &c.phone), ("agency.contact.email", &c.email), ("agency.contact.web", &c.web)] {
                if !length_ok(value, MAX_AGENCY_TEXT) {
                    too_long(out, field, MAX_AGENCY_TEXT);
                }
            }
        }
        if self.section_order.len() > MAX_SECTION_ORDER {
            out.push(format!("«section_order» kan ha høyst {MAX_SECTION_ORDER} deler."));
        }
        if self.default_sections.len() > MAX_DEFAULT_SECTIONS {
            out.push(format!("«default_sections» kan ha høyst {MAX_DEFAULT_SECTIONS} deler."));
        }
        let mut seen = std::collections::HashSet::new();
        for s in self.default_sections.iter().take(MAX_DEFAULT_SECTIONS) {
            let id_ok = (2..=40).contains(&s.id.len()) && s.id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') && !crate::text::SECTION_KEYS.contains(&s.id.as_str()) && s.id != "contact";
            if !id_ok {
                out.push(format!("«default_sections»: «{}» må ha 2–40 tegn (a–z, 0–9 og bindestrek) og ikke være navnet på en innebygd seksjon.", s.id.chars().take(40).collect::<String>()));
            }
            if s.title.trim().is_empty() || !length_ok(&s.title, 60) {
                too_long(out, "default_sections.title", 60);
            }
            if !seen.insert(s.id.as_str()) {
                out.push(DEFAULT_SECTION_TWICE.into());
            }
        }
        for k in self.section_order.iter().take(MAX_SECTION_ORDER) {
            if !crate::text::SECTION_KEYS.contains(&k.as_str()) && !self.default_sections.iter().any(|s| &s.id == k) {
                out.push(format!("«section_order»: «{}» er ikke en seksjon.", k.chars().take(40).collect::<String>()));
            }
        }
    }

    /// The agency's logo as a clean picture, when the design has one that can be read.
    pub fn logo(&self) -> Option<crate::logo::Logo> {
        let a = self.agency.as_ref()?;
        if a.logo.is_empty() {
            return None;
        }
        crate::logo::clean_base64(&a.logo).ok()
    }

    /// The logo file for the CV (already cleaned by [`parse`]): its bytes, kind and pixel size,
    /// checked again from its header, without decoding the pixels.
    pub fn logo_file(&self) -> Option<(Vec<u8>, crate::logo::Kind, u32, u32)> {
        let a = self.agency.as_ref()?;
        if a.logo.is_empty() {
            return None;
        }
        let bytes = crate::logo::from_base64(&a.logo).ok()?;
        let (kind, w, h) = crate::logo::header(&bytes)?;
        Some((bytes, kind, w, h))
    }
}

fn own(id: &str, name: &str, description: &str, body: &str, head: &str) -> Design {
    Design {
        format: FORMAT.into(),
        id: id.into(),
        name: name.into(),
        description: description.into(),
        credit: String::new(),
        body_font: body.into(),
        head_font: head.into(),
        size: 10.5,
        name_size: 24.0,
        name_bold: true,
        name_upper: false,
        name_spacing: 0.0,
        accent: "#2F4A66".into(),
        ink: "#1F2C3A".into(),
        muted: "#5B6B7D".into(),
        rule: "#BECAD7".into(),
        header_align: Align::Left,
        header_fill: None,
        header_text: None,
        heading_style: HeadingStyle::Rule,
        heading_fill: None,
        heading_upper: true,
        heading_small_caps: false,
        heading_spacing: 0.0,
        heading_size: 11.0,
        date_style: DateStyle::Right,
        company_italic: false,
        gap: 1.0,
        section_colors: BTreeMap::new(),
        category: String::new(),
        columns: None,
        agency: None,
        section_order: Vec::new(),
        default_sections: Vec::new(),
        imported: false,
    }
}

/// CVBuilder's own four, unchanged from the HTML builder.
fn originals() -> Vec<Design> {
    let classic = own("classic", "Klassisk", "Rolig og tidløs. Passer de fleste bransjer.", "Arial", "Arial");
    let modern = Design {
        size: 10.5,
        name_size: 25.0,
        accent: "#1D6670".into(),
        ink: "#18262B".into(),
        muted: "#566A70".into(),
        rule: "#1D6670".into(),
        heading_style: HeadingStyle::Bar,
        gap: 1.02,
        ..own("modern", "Moderne", "Moderne skrift og tydelig fargeaksent. Teknologi og konsulent.", "Calibri", "Calibri")
    };
    let nordic = Design {
        name_size: 26.0,
        name_bold: false,
        accent: "#3E5C55".into(),
        ink: "#1D2826".into(),
        muted: "#5F6F6B".into(),
        rule: "#C9D3CF".into(),
        heading_upper: false,
        heading_size: 12.0,
        gap: 1.04,
        ..own("nordic", "Nordisk", "Serif i navn og overskrifter, dempede farger. Rådgivning, offentlig sektor, ledelse.", "Arial", "Georgia")
    };
    let compact = Design {
        size: 10.0,
        name_size: 21.0,
        accent: "#222222".into(),
        ink: "#1A1A1A".into(),
        muted: "#555555".into(),
        rule: "#9A9A9A".into(),
        heading_style: HeadingStyle::Plain,
        heading_size: 10.5,
        gap: 0.82,
        ..own("compact", "Kompakt", "Tettere og nøktern. Når lang erfaring må få plass på to sider.", "Arial", "Arial")
    };
    let set = |mut d: Design, c: &str| {
        d.category = c.into();
        d
    };
    vec![set(classic, "naeringsliv"), set(modern, "teknisk"), set(nordic, "formell"), set(compact, "kompakt")]
}

/// Every built-in design: the four originals first, then the open-source remakes.
pub static BUILT_IN: LazyLock<Vec<Design>> = LazyLock::new(|| {
    let mut all = originals();
    let remakes: Vec<Design> = serde_json::from_str(include_str!("designs.json")).unwrap_or_default();
    for d in remakes {
        if d.problems().is_empty() && !all.iter().any(|x| x.id == d.id) {
            all.push(d);
        }
    }
    all
});

static IMPORTED: RwLock<Vec<Design>> = RwLock::new(Vec::new());

/// Built-in and imported designs, in list order.
pub fn all() -> Vec<Design> {
    let mut out = BUILT_IN.clone();
    if let Ok(imported) = IMPORTED.read() {
        out.extend(imported.iter().cloned());
    }
    out
}

/// The design with this id; the classic one when it is unknown (e.g. an imported design that is
/// not on this computer).
pub fn design(id: &str) -> Design {
    all().into_iter().find(|d| d.id == id).unwrap_or_else(|| BUILT_IN[0].clone())
}

pub fn exists(id: &str) -> bool {
    all().iter().any(|d| d.id == id)
}

/// Replaces the list of imported designs (the app loads them from its data folder).
pub fn set_imported(designs: Vec<Design>) {
    if let Ok(mut list) = IMPORTED.write() {
        *list = designs.into_iter().filter(|d| !BUILT_IN.iter().any(|b| b.id == d.id)).map(|d| Design { imported: true, ..d }).collect();
    }
}

/// Reads a `.cvdesign.json` file. The error lists everything to fix, in plain Norwegian.
pub fn parse(text: &str) -> Result<Design, String> {
    if text.len() > MAX_FILE {
        return Err(FILE_TOO_LARGE.into());
    }
    let mut design: Design = serde_json::from_str(text).map_err(|e| crate::plain::with_details("Filen er ikke en CVBuilder-design, eller den har en feil. Sammenlign den med mal-filen.", &e.to_string()))?;
    let mut problems = design.problems();
    if BUILT_IN.iter().any(|b| b.id == design.id) {
        problems.push(format!("«id» «{}» brukes allerede av et innebygd design. Velg en annen id.", design.id));
    }
    // The logo is decoded with every limit on and written out again (see `logo`).
    if let Some(agency) = design.agency.as_mut().filter(|a| !a.logo.trim().is_empty()) {
        match crate::logo::clean_base64(&agency.logo) {
            Ok(logo) => agency.logo = logo.to_base64(),
            Err(e) => problems.push(e.into()),
        }
    } else if let Some(agency) = design.agency.as_mut() {
        agency.logo.clear();
    }
    if problems.is_empty() { Ok(Design { imported: true, ..design }) } else { Err(problems.join("\n")) }
}

pub const FILE_TOO_LARGE: &str = "Designfilen er for stor (over 1 MB). Bruk en logo på høyst 200 KB.";

/// Reads a design file from disk, never more than [`MAX_FILE`] bytes of it.
pub fn read_file(path: &std::path::Path) -> Result<String, String> {
    use std::io::Read as _;
    let file = std::fs::File::open(path).map_err(|e| crate::import::unreadable(&e))?;
    let mut bytes = Vec::new();
    file.take(MAX_FILE as u64 + 1).read_to_end(&mut bytes).map_err(|e| crate::import::unreadable(&e))?;
    if bytes.len() > MAX_FILE {
        return Err(FILE_TOO_LARGE.into());
    }
    String::from_utf8(bytes).map_err(|_| crate::plain::with_details("Filen er ikke en CVBuilder-design, eller den har en feil. Sammenlign den med mal-filen.", "not UTF-8"))
}

/// A design as a file people can edit and import again.
pub fn to_file(design: &Design) -> String {
    serde_json::to_string_pretty(design).unwrap_or_default()
}

impl Design {
    /// The colour of a section's heading, line and organisation names.
    pub fn section_accent(&self, key: &str) -> &str {
        self.section_colors.get(key).map(String::as_str).unwrap_or(&self.accent)
    }

    /// What a two-column design costs in applicant-tracking systems.
    pub fn ats_warning(&self) -> Option<&'static str> {
        self.columns.as_ref().map(|_| "Designet har to spalter. Det ser bra ut, men eldre søknadssystemer (ATS) kan lese spaltene i feil rekkefølge. Bruk et design med én spalte når du søker gjennom store portaler.")
    }

    /// Readability problems with the colours in use, in plain Norwegian (warnings, not errors:
    /// the person decides their colours, and ATS reads the text whatever its colour).
    pub fn color_warnings(&self) -> Vec<String> {
        let mut out = Vec::new();
        if contrast(rgb(&self.ink), WHITE) < 4.5 {
            out.push("Brødteksten har for svak farge til å leses godt. Velg en mørkere tekstfarge.".into());
        }
        if contrast(rgb(&self.muted), WHITE) < 3.0 {
            out.push("Datoer og kontaktlinjen har for svak farge. Velg en mørkere farge for detaljer.".into());
        }
        let heading_bg = self.heading_fill.as_deref().filter(|_| self.heading_style == HeadingStyle::Band).map(rgb).unwrap_or(WHITE);
        let weak: Vec<&str> = std::iter::once(("", self.accent.as_str())).chain(self.section_colors.iter().map(|(k, v)| (k.as_str(), v.as_str()))).filter(|(_, c)| contrast(rgb(c), heading_bg) < 3.0).map(|(k, _)| k).collect();
        if !weak.is_empty() {
            out.push("En eller flere overskriftsfarger er for lyse. Velg mørkere farger, så overskriftene leses godt.".into());
        }
        if let (Some(fill), Some(text)) = (&self.header_fill, &self.header_text) {
            if contrast(rgb(fill), rgb(text)) < 4.5 {
                out.push("Teksten i fargefeltet øverst leses dårlig mot bakgrunnen.".into());
            }
        }
        out
    }
}

fn hex_or_none(v: &str) -> bool {
    v == "none" || is_hex(v)
}

/// The design the CV uses, with the person's palette, section colours and page setup on top.
pub fn effective(project: &Project) -> Design {
    let mut d = design(&project.options.layout);
    if project.options.agency_off {
        // «Use without the agency»: the same design without the logo, the block and the lock.
        d.agency = None;
    }
    let lock = d.agency.as_ref().map(|a| a.lock).unwrap_or_default();
    if !lock.colours {
        apply_palette(&mut d, &project.options.palette);
    }
    let page = &project.options.page;
    let delta = if lock.fonts { 0.0 } else { page.text_delta.clamp(-1.5, 2.0) };
    if delta != 0.0 {
        d.size += delta;
        d.heading_size += delta;
        d.name_size += delta * 2.0;
    }
    d.gap = (d.gap * page.spacing.clamp(0.8, 1.3)).clamp(0.6, 1.6);
    let columns = if lock.layout { None } else { page.columns };
    match columns {
        Some(ColumnsChoice::One) => d.columns = None,
        Some(choice) => {
            let side = if choice == ColumnsChoice::Left { Side::Left } else { Side::Right };
            match &mut d.columns {
                Some(c) => c.side = side,
                None => {
                    // A light tint of the main colour behind the sidebar.
                    let a = rgb(&d.accent);
                    let mix = |v: u8| (f32::from(v) * 0.1 + 255.0 * 0.9).round() as u8;
                    d.columns = Some(Columns {
                        side,
                        width: 0.32,
                        fill: Some(format!("#{:02X}{:02X}{:02X}", mix(a.0), mix(a.1), mix(a.2))),
                        text: None,
                        heading: None,
                        sections: ["contact", "skills", "languages", "certifications", "interests"].iter().map(|s| s.to_string()).collect(),
                        header: HeaderPlace::Main,
                    });
                }
            }
        }
        None => {}
    }
    if !lock.colours {
        for (key, value) in &project.options.section_colors {
            if is_hex(value) {
                d.section_colors.insert(key.clone(), value.clone());
            }
        }
    }
    d
}

/// The agency whose design the CV uses, unless the person chose «Use without the agency».
pub fn agency_of(project: &Project) -> Option<Agency> {
    if project.options.agency_off {
        return None;
    }
    design(&project.options.layout).agency
}

/// What the agency's design locks in this CV (nothing without an agency).
pub fn lock_of(project: &Project) -> Lock {
    agency_of(project).map(|a| a.lock).unwrap_or_default()
}

/// The words for «Presented by» in every CV language (BCP 47 code → text).
static PRESENTED_BY: LazyLock<BTreeMap<String, String>> = LazyLock::new(|| serde_json::from_str(include_str!("presented_by.json")).unwrap_or_default());

/// The label over the agency's block: the agency's own words, or «Presented by» in the CV's
/// language (English when the language is not known).
pub fn presented_by(project: &Project, agency: &Agency) -> String {
    let own = agency.label.trim();
    if !own.is_empty() {
        return own.to_string();
    }
    let code = project.language_code();
    PRESENTED_BY.get(code).or_else(|| PRESENTED_BY.get(code.split('-').next().unwrap_or(code))).or_else(|| PRESENTED_BY.get("en")).cloned().unwrap_or_else(|| "Presented by".into())
}

/// Every language code [`presented_by`] knows (for tests).
pub fn presented_by_codes() -> Vec<String> {
    PRESENTED_BY.keys().cloned().collect()
}

/// Puts a design's house style into the CV when the person chooses it: the default sections
/// it asks for (empty, so they never print until filled) and its section order. Nothing the
/// person wrote is dropped: a section with the same title is used instead of adding another, and
/// sections the order does not name keep their place after the named ones. Choosing a design
/// also turns its agency back on. Returns the titles of the sections added.
pub fn apply_house_style(project: &mut Project, d: &Design) -> Vec<String> {
    project.options.agency_off = false;
    let mut added = Vec::new();
    // The agency's section id → the id it has in this CV.
    let mut ids: BTreeMap<String, String> = BTreeMap::new();
    for s in &d.default_sections {
        let same_title = |t: &str| t.trim().to_lowercase() == s.title.trim().to_lowercase();
        let existing = project.custom_sections.iter().find(|c| c.id == s.id).or_else(|| project.custom_sections.iter().find(|c| same_title(&c.title)));
        match existing {
            Some(c) => {
                ids.insert(s.id.clone(), c.id.clone());
            }
            None => {
                project.custom_sections.push(crate::model::CustomSection { id: s.id.clone(), title: s.title.trim().to_string(), items: Vec::new() });
                ids.insert(s.id.clone(), s.id.clone());
                added.push(s.title.trim().to_string());
            }
        }
    }
    if !d.section_order.is_empty() {
        let before = crate::text::section_order(project);
        let mut order: Vec<String> = Vec::new();
        for k in &d.section_order {
            let k = ids.get(k).cloned().unwrap_or_else(|| k.clone());
            if before.contains(&k) && !order.contains(&k) {
                order.push(k);
            }
        }
        for k in before {
            if !order.contains(&k) {
                order.push(k);
            }
        }
        project.options.section_order = order;
    }
    added
}

/// Puts a palette over a design. Unreadable colour values are ignored.
pub fn apply_palette(d: &mut Design, p: &Palette) {
    let set = |field: &mut String, v: &Option<String>| {
        if let Some(v) = v.as_deref().filter(|v| is_hex(v)) {
            *field = v.to_string();
        }
    };
    set(&mut d.accent, &p.accent);
    set(&mut d.ink, &p.ink);
    set(&mut d.muted, &p.muted);
    set(&mut d.rule, &p.rule);
    if p.accent.as_deref().is_some_and(is_hex) {
        // A new main colour replaces the design's own section colours too.
        d.section_colors.clear();
    }
    match p.header_fill.as_deref() {
        Some("none") => {
            d.header_fill = None;
            d.header_text = None;
        }
        Some(v) if is_hex(v) => {
            d.header_fill = Some(v.to_string());
            d.header_text = Some(p.header_text.clone().filter(|t| is_hex(t)).unwrap_or_else(|| if contrast(rgb(v), WHITE) >= 4.5 { "#FFFFFF".into() } else { "#1A1A1A".into() }));
        }
        _ => {
            if let (Some(t), Some(_)) = (p.header_text.as_deref().filter(|t| is_hex(t)), &d.header_fill) {
                d.header_text = Some(t.to_string());
            }
        }
    }
    match p.heading_fill.as_deref() {
        Some("none") => {
            if d.heading_style == HeadingStyle::Band {
                d.heading_style = HeadingStyle::Plain;
            }
            d.heading_fill = None;
        }
        Some(v) if is_hex(v) => {
            d.heading_fill = Some(v.to_string());
            d.heading_style = HeadingStyle::Band;
        }
        _ => {}
    }
}

/// Whether a palette value can be used: a colour, or `none` for the bands.
pub fn palette_value_ok(v: &str) -> bool {
    hex_or_none(v)
}

/// Ready-made palettes, each readable on white. «Designets egne» (empty) keeps the design's colours.
pub fn palettes() -> Vec<(&'static str, Palette)> {
    let p = |accent: &str, ink: &str, muted: &str, rule: &str| Palette { accent: Some(accent.into()), ink: Some(ink.into()), muted: Some(muted.into()), rule: Some(rule.into()), ..Default::default() };
    vec![
        ("Designets egne", Palette::default()),
        ("Marine", p("#1F3A5F", "#1B2430", "#55606E", "#B9C4D2")),
        ("Petrol", p("#0F5E66", "#162629", "#4F6467", "#A9C8CB")),
        ("Skog", p("#2E5E3E", "#1C2620", "#56645B", "#B7CBBD")),
        ("Vin", p("#7A2638", "#2A1C20", "#6A5458", "#D9B9C1")),
        ("Plomme", p("#5B3270", "#231B29", "#62566A", "#CDBBD8")),
        ("Terrakotta", p("#9A4A26", "#2A201B", "#6B5A52", "#E1C3B4")),
        ("Kobolt", p("#2346B8", "#1A1F2E", "#525B73", "#BCC8EE")),
        ("Grafitt", p("#333333", "#1A1A1A", "#5C5C5C", "#BDBDBD")),
        ("Sort og hvitt", p("#000000", "#000000", "#444444", "#000000")),
    ]
}
