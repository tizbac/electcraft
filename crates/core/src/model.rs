//! Document model for ElectCraft projects (`.ecsch`).
//!
//! Coordinates are millimetres on the sheet, with the origin in the top-left
//! corner and `y` growing downwards. Symbols are drawn around their centre;
//! pins are local coordinates that follow the element when it moves or rotates.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

pub type Id = u64;
pub type Pt = [f32; 2];

/// Format identifier written into every `.ecsch` file.
pub const ECSCH_FORMAT: &str = "ecsch";
/// Current version of the `.ecsch` document format.
pub const ECSCH_VERSION: u32 = 1;

/// Kind of drawing carried by a sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PageKind {
    /// Schema unifilare: one line for the whole circuit.
    #[default]
    Unifilare,
    /// Schema multifilare: every conductor is drawn separately.
    Multifilare,
    /// Schema funzionale / di comando e controllo.
    Funzionale,
    /// Planimetria / disposizione dei componenti.
    Planimetria,
    /// Cabina MT/BT e distribuzione in media tensione.
    CabinaMtBt,
    /// Impianto fotovoltaico e accumulo.
    Fotovoltaico,
    /// Tavola di legenda generata automaticamente.
    Legenda,
    /// Distinta componenti generata automaticamente.
    Distinta,
}

impl PageKind {
    pub const ALL: [PageKind; 8] = [
        PageKind::Unifilare,
        PageKind::Multifilare,
        PageKind::Funzionale,
        PageKind::Planimetria,
        PageKind::CabinaMtBt,
        PageKind::Fotovoltaico,
        PageKind::Legenda,
        PageKind::Distinta,
    ];

    pub fn label_it(self) -> &'static str {
        match self {
            PageKind::Unifilare => "Schema unifilare",
            PageKind::Multifilare => "Schema multifilare",
            PageKind::Funzionale => "Schema funzionale",
            PageKind::Planimetria => "Planimetria",
            PageKind::CabinaMtBt => "Cabina MT/BT",
            PageKind::Fotovoltaico => "Fotovoltaico",
            PageKind::Legenda => "Legenda simboli",
            PageKind::Distinta => "Distinta componenti",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            PageKind::Unifilare => "Unifilare",
            PageKind::Multifilare => "Multifilare",
            PageKind::Funzionale => "Funzionale",
            PageKind::Planimetria => "Planimetria",
            PageKind::CabinaMtBt => "Cabina MT/BT",
            PageKind::Fotovoltaico => "Fotovoltaico",
            PageKind::Legenda => "Legenda",
            PageKind::Distinta => "Distinta",
        }
    }

    pub fn draw_mode(self) -> DrawMode {
        match self {
            PageKind::Multifilare => DrawMode::MultiLine,
            _ => DrawMode::SingleLine,
        }
    }

    pub fn is_generated(self) -> bool {
        matches!(self, PageKind::Legenda | PageKind::Distinta)
    }

    pub fn cei_ref(self) -> &'static str {
        match self {
            PageKind::Unifilare => "CEI 3-23 · CEI 3-33 · CEI 64-8",
            PageKind::Multifilare => "CEI 3-33 · CEI 3-39 · CEI 64-8",
            PageKind::Funzionale => "CEI 3-35 · CEI 3-38",
            PageKind::Planimetria => "CEI 3-23 · CEI 3-42",
            PageKind::CabinaMtBt => "CEI 0-16 · CEI 3-18 · CEI 3-19",
            PageKind::Fotovoltaico => "CEI 0-21 · CEI 82-25 · IEC 60364-7-712",
            PageKind::Legenda => "CEI 3-14 · CEI 3-23",
            PageKind::Distinta => "CEI 3-36 · CEI 3-39",
        }
    }
}

/// How wires and multipole devices are represented on a page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum DrawMode {
    #[default]
    SingleLine,
    MultiLine,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PaperSize {
    A4,
    #[default]
    A3,
    A2,
    A1,
    A0,
}

impl PaperSize {
    pub const ALL: [PaperSize; 5] = [
        PaperSize::A4,
        PaperSize::A3,
        PaperSize::A2,
        PaperSize::A1,
        PaperSize::A0,
    ];

    pub fn label(self) -> &'static str {
        match self {
            PaperSize::A4 => "A4",
            PaperSize::A3 => "A3",
            PaperSize::A2 => "A2",
            PaperSize::A1 => "A1",
            PaperSize::A0 => "A0",
        }
    }

    /// Width and height in millimetres for landscape orientation.
    pub fn landscape_mm(self) -> (f32, f32) {
        match self {
            PaperSize::A4 => (297.0, 210.0),
            PaperSize::A3 => (420.0, 297.0),
            PaperSize::A2 => (594.0, 420.0),
            PaperSize::A1 => (841.0, 594.0),
            PaperSize::A0 => (1189.0, 841.0),
        }
    }

    pub fn dimensions_mm(self, landscape: bool) -> (f32, f32) {
        let (w, h) = self.landscape_mm();
        if landscape { (w, h) } else { (h, w) }
    }
}

/// A sheet of the project. A project can contain any number of pages.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Page {
    pub id: Id,
    pub title: String,
    pub kind: PageKind,
    pub paper: PaperSize,
    pub landscape: bool,
    pub revision: String,
    pub description: String,
    /// Optional characteristic table (circuit schedule) drawn in the title
    /// block area of this sheet.
    pub show_characteristics: bool,
    pub elements: Vec<Element>,
    pub wires: Vec<Wire>,
    pub texts: Vec<TextNote>,
}

impl Default for Page {
    fn default() -> Self {
        Self {
            id: 0,
            title: "Nuova tavola".to_string(),
            kind: PageKind::Unifilare,
            paper: PaperSize::A3,
            landscape: true,
            revision: "A".to_string(),
            description: String::new(),
            show_characteristics: false,
            elements: Vec::new(),
            wires: Vec::new(),
            texts: Vec::new(),
        }
    }
}

impl Page {
    pub fn new(id: Id, title: impl Into<String>, kind: PageKind) -> Self {
        Self {
            id,
            title: title.into(),
            kind,
            paper: match kind {
                PageKind::CabinaMtBt | PageKind::Fotovoltaico => PaperSize::A3,
                PageKind::Legenda | PageKind::Distinta => PaperSize::A3,
                _ => PaperSize::A3,
            },
            landscape: true,
            revision: "A".to_string(),
            description: String::new(),
            show_characteristics: false,
            elements: Vec::new(),
            wires: Vec::new(),
            texts: Vec::new(),
        }
    }

    pub fn dimensions_mm(&self) -> (f32, f32) {
        self.paper.dimensions_mm(self.landscape)
    }

    pub fn mode(&self) -> DrawMode {
        self.kind.draw_mode()
    }
}

/// One symbol instance placed on a sheet.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Element {
    pub id: Id,
    /// Symbol identifier from [`crate::symbols`].
    pub symbol: String,
    pub x: f32,
    pub y: f32,
    /// Clockwise rotation in degrees (0, 90, 180, 270 are the usual values).
    pub rotation: f32,
    pub scale_x: f32,
    pub scale_y: f32,
    /// Component tag, e.g. `Q1`, `KM1`, `M1`.
    pub tag: String,
    /// Rating or description shown beside the symbol, e.g. `C16 2P 30 mA tipo A`.
    /// Multiple lines may be separated with `\n`.
    pub label: String,
    pub notes: String,
    /// Manual label offset from the element centre (mm). `None` means the
    /// renderer places the description automatically beside the symbol.
    pub label_offset: Option<Pt>,
    /// Extra technical fields (In, Icu, curva, sensibilità, potenza, sezione, ...).
    pub fields: BTreeMap<String, String>,
}

impl Default for Element {
    fn default() -> Self {
        Self {
            id: 0,
            symbol: String::new(),
            x: 0.0,
            y: 0.0,
            rotation: 0.0,
            scale_x: 1.0,
            scale_y: 1.0,
            tag: String::new(),
            label: String::new(),
            notes: String::new(),
            label_offset: None,
            fields: BTreeMap::new(),
        }
    }
}

impl Element {
    pub fn new(id: Id, symbol: impl Into<String>, x: f32, y: f32) -> Self {
        Self {
            id,
            symbol: symbol.into(),
            x,
            y,
            ..Self::default()
        }
    }

    pub fn with_tag(mut self, tag: impl Into<String>) -> Self {
        self.tag = tag.into();
        self
    }

    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn with_rotation(mut self, rotation: f32) -> Self {
        self.rotation = rotation;
        self
    }

    pub fn with_scale(mut self, sx: f32, sy: f32) -> Self {
        self.scale_x = sx;
        self.scale_y = sy;
        self
    }

    pub fn with_label_offset(mut self, dx: f32, dy: f32) -> Self {
        self.label_offset = Some([dx, dy]);
        self
    }

    pub fn with_field(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.fields.insert(key.into(), value.into());
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum WireKind {
    #[default]
    Ac,
    DcPlus,
    DcMinus,
    Neutral,
    Pe,
    Control,
    Data,
    Earth,
    Signal,
}

impl WireKind {
    pub const ALL: [WireKind; 9] = [
        WireKind::Ac,
        WireKind::DcPlus,
        WireKind::DcMinus,
        WireKind::Neutral,
        WireKind::Pe,
        WireKind::Control,
        WireKind::Data,
        WireKind::Earth,
        WireKind::Signal,
    ];

    pub fn label_it(self) -> &'static str {
        match self {
            WireKind::Ac => "Potenza AC",
            WireKind::DcPlus => "DC +",
            WireKind::DcMinus => "DC −",
            WireKind::Neutral => "Neutro (N)",
            WireKind::Pe => "Protezione (PE)",
            WireKind::Control => "Comando",
            WireKind::Data => "Dati / bus",
            WireKind::Earth => "Terra",
            WireKind::Signal => "Segnale",
        }
    }

    pub fn default_conductors(self) -> u8 {
        match self {
            WireKind::Neutral | WireKind::Pe | WireKind::Earth => 1,
            _ => 1,
        }
    }
}

/// End of a wire: either a floating point on the sheet or a pin of an element.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Endpoint {
    Point { x: f32, y: f32 },
    Pin { element: Id, pin: usize },
}

impl Endpoint {
    pub fn point(x: f32, y: f32) -> Self {
        Endpoint::Point { x, y }
    }

    pub fn pin(element: Id, pin: usize) -> Self {
        Endpoint::Pin { element, pin }
    }

    pub fn pin_element(&self) -> Option<Id> {
        match self {
            Endpoint::Pin { element, .. } => Some(*element),
            Endpoint::Point { .. } => None,
        }
    }
}

impl Default for Endpoint {
    fn default() -> Self {
        Endpoint::Point { x: 0.0, y: 0.0 }
    }
}

/// A connection between two endpoints, optionally routed through waypoints.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Wire {
    pub id: Id,
    pub from: Endpoint,
    pub to: Endpoint,
    pub waypoints: Vec<Pt>,
    pub kind: WireKind,
    /// Number of conductors represented by the wire (1 for a unifilare line,
    /// 2..5 for a multifilare cable).
    pub conductors: u8,
    /// Cable designation, e.g. `3G2.5` or `2x6 mm²`.
    pub sections: String,
    /// Circuit description, e.g. `Luci camere`.
    pub label: String,
    /// Conductor names for multifilare rendering; empty = automatic.
    pub phases: Vec<String>,
}

impl Default for Wire {
    fn default() -> Self {
        Self {
            id: 0,
            from: Endpoint::default(),
            to: Endpoint::default(),
            waypoints: Vec::new(),
            kind: WireKind::Ac,
            conductors: 1,
            sections: String::new(),
            label: String::new(),
            phases: Vec::new(),
        }
    }
}

impl Wire {
    pub fn new(id: Id, from: Endpoint, to: Endpoint) -> Self {
        Self {
            id,
            from,
            to,
            ..Self::default()
        }
    }

    pub fn with_kind(mut self, kind: WireKind) -> Self {
        self.kind = kind;
        self
    }

    pub fn with_conductors(mut self, conductors: u8) -> Self {
        self.conductors = conductors.max(1);
        self
    }

    pub fn with_sections(mut self, sections: impl Into<String>) -> Self {
        self.sections = sections.into();
        self
    }

    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn with_phases<I, S>(mut self, phases: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.phases = phases.into_iter().map(Into::into).collect();
        self
    }

    pub fn with_waypoints(mut self, waypoints: Vec<Pt>) -> Self {
        self.waypoints = waypoints;
        self
    }
}

/// Free text note on a sheet.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct TextNote {
    pub id: Id,
    pub x: f32,
    pub y: f32,
    pub text: String,
    /// Font size in millimetres.
    pub size: f32,
    pub bold: bool,
}

impl Default for TextNote {
    fn default() -> Self {
        Self {
            id: 0,
            x: 0.0,
            y: 0.0,
            text: String::new(),
            size: 2.6,
            bold: false,
        }
    }
}

/// Whole electrical project: metadata plus one or more sheets.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Project {
    pub title: String,
    pub client: String,
    pub designer: String,
    pub location: String,
    pub date: String,
    pub revision: String,
    pub description: String,
    pub pages: Vec<Page>,
    pub next_id: Id,
    pub notes: String,
}

impl Default for Project {
    fn default() -> Self {
        Self {
            title: "Nuovo progetto elettrico".to_string(),
            client: String::new(),
            designer: String::new(),
            location: String::new(),
            date: String::new(),
            revision: "A".to_string(),
            description: String::new(),
            pages: vec![Page {
                id: 1,
                title: "Schema unifilare".to_string(),
                ..Page::default()
            }],
            next_id: 2,
            notes: String::new(),
        }
    }
}

impl Project {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            ..Self::default()
        }
    }

    pub fn new_empty(title: impl Into<String>) -> Self {
        let mut p = Self::new(title);
        p.pages.clear();
        p.next_id = 1;
        p
    }

    pub fn with_pages(mut self, pages: Vec<Page>) -> Self {
        self.pages = pages;
        self.reindex_ids();
        self
    }

    pub fn alloc_id(&mut self) -> Id {
        let id = self.next_id.max(1);
        self.next_id = id + 1;
        id
    }

    /// Recompute `next_id` from the identifiers actually present so loaded
    /// files can never allocate a duplicate id.
    pub fn reindex_ids(&mut self) {
        let mut max_id = self.next_id.saturating_sub(1);
        for page in &self.pages {
            max_id = max_id.max(page.id);
            for e in &page.elements {
                max_id = max_id.max(e.id);
            }
            for w in &page.wires {
                max_id = max_id.max(w.id);
            }
            for t in &page.texts {
                max_id = max_id.max(t.id);
            }
        }
        self.next_id = max_id + 1;
    }

    pub fn page(&self, index: usize) -> Option<&Page> {
        self.pages.get(index)
    }

    pub fn page_mut(&mut self, index: usize) -> Option<&mut Page> {
        self.pages.get_mut(index)
    }

    pub fn page_index_by_id(&self, id: Id) -> Option<usize> {
        self.pages.iter().position(|p| p.id == id)
    }

    pub fn add_page(&mut self, title: impl Into<String>, kind: PageKind) -> usize {
        let id = self.alloc_id();
        let mut page = Page::new(id, title, kind);
        if kind == PageKind::Multifilare {
            page.paper = PaperSize::A3;
        }
        self.pages.push(page);
        self.pages.len() - 1
    }

    pub fn duplicate_page(&mut self, index: usize) -> Option<usize> {
        let original = self.pages.get(index)?.clone();
        let mut copy = original.clone();
        copy.id = self.alloc_id();
        copy.title = format!("{} (copia)", original.title);
        let mut id_map = BTreeMap::new();
        for e in &mut copy.elements {
            let old = e.id;
            e.id = self.alloc_id();
            id_map.insert(old, e.id);
        }
        for w in &mut copy.wires {
            w.id = self.alloc_id();
            for ep in [&mut w.from, &mut w.to] {
                if let Endpoint::Pin { element, .. } = ep {
                    if let Some(new_id) = id_map.get(element) {
                        *element = *new_id;
                    }
                }
            }
        }
        for t in &mut copy.texts {
            t.id = self.alloc_id();
        }
        self.pages.insert(index + 1, copy);
        Some(index + 1)
    }

    pub fn remove_page(&mut self, index: usize) -> bool {
        if self.pages.len() <= 1 || index >= self.pages.len() {
            return false;
        }
        self.pages.remove(index);
        true
    }

    pub fn move_page(&mut self, index: usize, delta: isize) -> Option<usize> {
        if index >= self.pages.len() {
            return None;
        }
        let target = index as isize + delta;
        if target < 0 || target >= self.pages.len() as isize {
            return None;
        }
        let target = target as usize;
        self.pages.swap(index, target);
        Some(target)
    }

    /// All tags currently used in the project.
    pub fn tags(&self) -> BTreeSet<String> {
        self.pages
            .iter()
            .flat_map(|p| p.elements.iter())
            .filter(|e| !e.tag.trim().is_empty())
            .map(|e| e.tag.trim().to_string())
            .collect()
    }

    /// Propose the next free tag for a symbol (e.g. `Q1`, `KM2`).
    pub fn next_tag(&self, symbol_id: &str) -> String {
        let prefix = crate::symbols::symbol(symbol_id)
            .map(|d| d.tag_prefix)
            .unwrap_or("X");
        let used = self.tags();
        for n in 1..=9999 {
            let candidate = format!("{prefix}{n}");
            if !used.contains(&candidate) {
                return candidate;
            }
        }
        format!("{prefix}9999")
    }

    pub fn element_by_id(&self, id: Id) -> Option<(&Page, &Element)> {
        for page in &self.pages {
            if let Some(e) = page.elements.iter().find(|e| e.id == id) {
                return Some((page, e));
            }
        }
        None
    }

    pub fn add_element(&mut self, page_index: usize, mut el: Element) -> Option<Id> {
        if page_index >= self.pages.len() {
            return None;
        }
        let id = self.alloc_id();
        el.id = id;
        if el.tag.trim().is_empty() {
            el.tag = self.next_tag(&el.symbol);
        }
        self.pages.get_mut(page_index)?.elements.push(el);
        Some(id)
    }

    pub fn add_wire(&mut self, page_index: usize, mut wire: Wire) -> Option<Id> {
        if page_index >= self.pages.len() {
            return None;
        }
        let id = self.alloc_id();
        wire.id = id;
        self.pages.get_mut(page_index)?.wires.push(wire);
        Some(id)
    }

    pub fn add_text(&mut self, page_index: usize, mut note: TextNote) -> Option<Id> {
        if page_index >= self.pages.len() {
            return None;
        }
        let id = self.alloc_id();
        note.id = id;
        self.pages.get_mut(page_index)?.texts.push(note);
        Some(id)
    }

    /// Symbols used by the drawn pages, in order of first appearance.
    pub fn used_symbols(&self) -> Vec<String> {
        let mut seen = BTreeSet::new();
        let mut out = Vec::new();
        for page in &self.pages {
            if page.kind.is_generated() {
                continue;
            }
            for e in &page.elements {
                if seen.insert(e.symbol.clone()) {
                    out.push(e.symbol.clone());
                }
            }
        }
        out
    }

    pub fn stats(&self) -> ProjectStats {
        let mut stats = ProjectStats::default();
        stats.pages = self.pages.len();
        for page in &self.pages {
            stats.elements += page.elements.len();
            stats.wires += page.wires.len();
            stats.texts += page.texts.len();
            for e in &page.elements {
                *stats.by_symbol.entry(e.symbol.clone()).or_insert(0) += 1;
            }
        }
        stats
    }
}


#[derive(Clone, Debug, Default)]
pub struct ProjectStats {
    pub pages: usize,
    pub elements: usize,
    pub wires: usize,
    pub texts: usize,
    pub by_symbol: BTreeMap<String, usize>,
}

/// Top-level `.ecsch` envelope. The project itself is under `project`, so the
/// format can evolve (checksum, thumbnails, editor state) without touching it.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EcschFile {
    pub format: String,
    pub version: u32,
    #[serde(default)]
    pub generator: String,
    pub project: Project,
}

impl EcschFile {
    pub fn new(project: Project) -> Self {
        Self {
            format: ECSCH_FORMAT.to_string(),
            version: ECSCH_VERSION,
            generator: format!("ElectCraft {}", env!("CARGO_PKG_VERSION")),
            project,
        }
    }
}

/// Transform a local symbol point into sheet coordinates.
pub fn transform_point(el: &Element, p: Pt) -> Pt {
    let x = p[0] * el.scale_x;
    let y = p[1] * el.scale_y;
    let (s, c) = el.rotation.to_radians().sin_cos();
    [el.x + x * c - y * s, el.y + x * s + y * c]
}

/// Inverse of [`transform_point`] (unscaled, unrotated local coordinates).
pub fn inverse_transform_point(el: &Element, p: Pt) -> Pt {
    let dx = p[0] - el.x;
    let dy = p[1] - el.y;
    let (s, c) = (-el.rotation.to_radians()).sin_cos();
    let rx = dx * c - dy * s;
    let ry = dx * s + dy * c;
    let sx = if el.scale_x.abs() > 1e-6 { el.scale_x } else { 1.0 };
    let sy = if el.scale_y.abs() > 1e-6 { el.scale_y } else { 1.0 };
    [rx / sx, ry / sy]
}

/// Axis-aligned bounding box on the sheet: `[min_x, min_y, max_x, max_y]`.
pub fn element_bounds(el: &Element, width: f32, height: f32) -> [f32; 4] {
    let hw = width * 0.5;
    let hh = height * 0.5;
    let corners = [
        transform_point(el, [-hw, -hh]),
        transform_point(el, [hw, -hh]),
        transform_point(el, [hw, hh]),
        transform_point(el, [-hw, hh]),
    ];
    let mut min_x = f32::INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut max_y = f32::NEG_INFINITY;
    for c in corners {
        min_x = min_x.min(c[0]);
        min_y = min_y.min(c[1]);
        max_x = max_x.max(c[0]);
        max_y = max_y.max(c[1]);
    }
    [min_x, min_y, max_x, max_y]
}
