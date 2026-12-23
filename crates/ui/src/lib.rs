//! ElectCraft editor UI shared by the desktop app and the WebAssembly build.
//!
//! The editor works on a [`Project`] made of one or more sheets (`Page`),
//! stores projects in the `.ecsch` format, draws CEI symbols from the core
//! library and exports SVG, vector PDF and DXF.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use eframe::egui::{self, Color32, FontId, Key, RichText, pos2, vec2};
use electcraft_core::calc::{CircuitInput, CircuitResult, calculate_circuit};
use electcraft_core::model::{
    DrawMode, Element, Endpoint, Id, Page, PageKind, PaperSize, Project, Pt, TextNote, Wire,
    WireKind,
};
use electcraft_core::render::{
    CharField, RenderOptions, TABLE_ROWS, element_pins_world, resolve_endpoint,
};
use electcraft_core::samples::{empty_project, sample_project, sample_projects};
use electcraft_core::symbols::{self, Category};
use electcraft_core::validate::{Severity, ValidationReport, validate_project};
use electcraft_core::{dxf, pdf, svg};

pub mod canvas;
pub mod dialogs;
pub mod icons;
pub mod paint;
pub mod theme;

use icons::Icon;
use paint::role_color;
use theme::Palette;

/// File kinds the platform layer can save.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveKind {
    Ecsch,
    Svg,
    Pdf,
    Dxf,
}

impl SaveKind {
    pub fn extension(self) -> &'static str {
        match self {
            SaveKind::Ecsch => "ecsch",
            SaveKind::Svg => "svg",
            SaveKind::Pdf => "pdf",
            SaveKind::Dxf => "dxf",
        }
    }
    pub fn filter_name(self) -> &'static str {
        match self {
            SaveKind::Ecsch => "Progetto ElectCraft (*.ecsch)",
            SaveKind::Svg => "Disegno vettoriale SVG (*.svg)",
            SaveKind::Pdf => "Documento PDF (*.pdf)",
            SaveKind::Dxf => "Disegno DXF R12 (*.dxf)",
        }
    }
    pub fn mime(self) -> &'static str {
        match self {
            SaveKind::Ecsch => "application/x-electcraft-ecsch+json;charset=utf-8",
            SaveKind::Svg => "image/svg+xml;charset=utf-8",
            SaveKind::Pdf => "application/pdf",
            SaveKind::Dxf => "image/vnd.dxf;charset=utf-8",
        }
    }
}

#[derive(Clone, Debug)]
pub struct OpenedFile {
    pub name: String,
    pub bytes: Vec<u8>,
    pub path: Option<PathBuf>,
}

/// Platform-specific file I/O and window integration.
pub trait Platform {
    fn request_open(&mut self, ctx: &egui::Context);
    fn poll_open(&mut self) -> Option<OpenedFile>;
    fn save_as(
        &mut self,
        kind: SaveKind,
        suggested_name: &str,
        bytes: &[u8],
    ) -> Result<Option<PathBuf>, String>;
    fn save_path(&mut self, kind: SaveKind, path: &Path, bytes: &[u8]) -> Result<(), String>;
    /// Send a vector PDF to the system print service (default printer) or
    /// hand it to the browser download manager on the web.
    fn print_pdf(&mut self, job_name: &str, pdf: &[u8], copies: u32) -> Result<String, String>;
    fn set_window_title(&mut self, title: &str);
    fn is_web(&self) -> bool;
    /// Notify the platform whether the document has unsaved changes (used by
    /// the browser `beforeunload` guard; desktop handles window close via
    /// egui viewport close requests).
    fn set_unsaved(&mut self, _unsaved: bool) {}
    /// Whether the hosting page asked for a save since the last frame.
    fn take_save_request(&mut self) -> bool {
        false
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Tool {
    Select,
    Place(String),
    Wire,
    Text,
}

impl Tool {
    pub(crate) fn label(&self) -> String {
        match self {
            Tool::Select => "Seleziona".to_string(),
            Tool::Place(id) => symbols::symbol(id)
                .map(|d| format!("Posiziona: {}", d.name))
                .unwrap_or_else(|| format!("Posiziona: {id}")),
            Tool::Wire => "Disegna cavo".to_string(),
            Tool::Text => "Aggiungi testo".to_string(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Selection {
    None,
    Elements(Vec<Id>),
    Wire(Id),
    Text(Id),
}

impl Selection {
    pub(crate) fn from_element(id: Id) -> Self {
        Selection::Elements(vec![id])
    }

    pub(crate) fn element_ids(&self) -> &[Id] {
        match self {
            Selection::Elements(ids) => ids.as_slice(),
            _ => &[],
        }
    }

    pub(crate) fn contains_element(&self, id: Id) -> bool {
        self.element_ids().contains(&id)
    }

    pub(crate) fn is_none(&self) -> bool {
        match self {
            Selection::None => true,
            Selection::Elements(ids) => ids.is_empty(),
            _ => false,
        }
    }
}

#[derive(Clone)]
pub(crate) struct Snapshot {
    pub project: Project,
    pub page: usize,
    pub selection: Selection,
    pub description: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DialogKind {
    About,
    Shortcuts,
    Guide,
    Validate,
    PageSettings,
    ProjectSettings,
    Calc,
    Print,
    ConfirmClose,
}

#[derive(Clone)]
pub(crate) struct CalcState {
    pub input: CircuitInput,
    pub result: Option<CircuitResult>,
}

#[derive(Clone)]
pub(crate) struct PrintState {
    pub all_pages: bool,
    pub copies: u32,
    pub grid: bool,
    pub title_block: bool,
    pub labels: bool,
    pub message: Option<String>,
}

impl Default for PrintState {
    fn default() -> Self {
        Self {
            all_pages: true,
            copies: 1,
            grid: false,
            title_block: true,
            labels: true,
            message: None,
        }
    }
}

#[derive(Clone)]
pub(crate) struct CellEditState {
    pub element_id: Id,
    pub field: CharField,
    pub buffer: String,
    pub cell_rect_mm: [f32; 4],
    pub row_label: String,
    pub tag: String,
    pub focused: bool,
}

#[derive(Clone)]
pub(crate) struct WireDraft {
    pub from: Endpoint,
    pub points: Vec<Pt>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DragKind {
    Element,
    Label,
}

pub(crate) struct DragState {
    pub element_id: Id,
    pub kind: DragKind,
    pub pointer_start: egui::Pos2,
    pub world_start: Pt,
    pub orig_x: f32,
    pub orig_y: f32,
    /// All dragged elements with their starting positions (multi-selection drag).
    pub elements: Vec<(Id, f32, f32)>,
    pub orig_label_center: Option<Pt>,
    pub description: &'static str,
    pub before: Project,
    pub page: usize,
    pub selection: Selection,
    pub moved: bool,
}

#[derive(Clone)]
pub(crate) struct MarqueeState {
    pub start_screen: egui::Pos2,
    pub start_world: Pt,
    pub current_screen: egui::Pos2,
    pub current_world: Pt,
    pub base: Vec<Id>,
    pub moved: bool,
    pub page: usize,
}

#[derive(Clone, Debug)]
pub(crate) enum SnapKind {
    Pin {
        element: Id,
        pin: usize,
        tag: String,
        name: String,
    },
    Endpoint,
    Wire,
    Grid,
    Free,
}

#[derive(Clone, Debug)]
pub(crate) struct Snap {
    pub point: Pt,
    pub kind: SnapKind,
}

pub(crate) struct View {
    pub scale: f32,
    pub offset: egui::Vec2,
    pub needs_fit: bool,
    pub last_rect: Option<egui::Rect>,
}

impl Default for View {
    fn default() -> Self {
        Self {
            scale: 2.5,
            offset: egui::Vec2::ZERO,
            needs_fit: true,
            last_rect: None,
        }
    }
}

pub(crate) enum Action {
    NewProject,
    Open,
    Save,
    SaveAs,
    LoadSample(&'static str),
    ExportSvgPage,
    ExportPdfPage,
    ExportPdfProject,
    ExportDxfPage,
    ExportDxfProject,
    ExportLibrary,
    Undo,
    Redo,
    Copy,
    Paste,
    Duplicate,
    Delete,
    Rotate,
    AddPage(PageKind),
    DuplicatePage,
    DeletePage,
    MovePage(isize),
    GotoPage(usize),
    OpenPageSettings,
    OpenProjectSettings,
    GenerateLegend,
    GenerateList,
    Validate,
    OpenCalc,
    OpenPrint,
    OpenShortcuts,
    OpenGuide,
    OpenAbout,
    ToggleSymbols,
    ToggleProperties,
    ToggleGrid,
    ToggleLabels,
    ToggleNotes,
    ToggleTitleBlock,
    ToggleCharacteristics,
    ToggleSnap,
    ToggleOrtho,
    ToggleDark,
    ZoomIn,
    ZoomOut,
    ZoomFit,
    SetTool(Tool),
    Quit,
}

pub struct ElectApp {
    pub(crate) project: Project,
    pub(crate) path: Option<PathBuf>,
    pub(crate) file_name: String,
    pub(crate) dirty: bool,
    /// Set just before a confirmed Close command so the close request is not
    /// intercepted again by the unsaved-changes guard.
    pub(crate) allow_close: bool,
    pub(crate) current_page: usize,
    pub(crate) backend: Box<dyn Platform>,
    pub(crate) host: Arc<craft_host::Host>,
    pub(crate) host_installed: bool,
    pub(crate) palette: Palette,
    pub(crate) dark: bool,
    pub(crate) status: String,
    pub(crate) undo: Vec<Snapshot>,
    pub(crate) redo: Vec<Snapshot>,
    pub(crate) tool: Tool,
    pub(crate) selection: Selection,
    pub(crate) view: View,
    pub(crate) show_grid: bool,
    pub(crate) show_title_block: bool,
    pub(crate) show_labels: bool,
    pub(crate) show_notes: bool,
    pub(crate) show_symbols: bool,
    pub(crate) show_properties: bool,
    pub(crate) snap_enabled: bool,
    pub(crate) ortho_enabled: bool,
    pub(crate) palette_search: String,
    pub(crate) palette_category: Option<Category>,
    pub(crate) place_rotation: f32,
    pub(crate) wire_draft: Option<WireDraft>,
    pub(crate) drag: Option<DragState>,
    pub(crate) marquee: Option<MarqueeState>,
    pub(crate) hover_snap: Option<Snap>,
    pub(crate) last_pointer_world: Option<Pt>,
    pub(crate) drag_guide_x: Option<f32>,
    pub(crate) drag_guide_y: Option<f32>,
    pub(crate) cell_edit: Option<CellEditState>,
    pub(crate) clipboard: Vec<Element>,
    pub(crate) dialog: Option<DialogKind>,
    pub(crate) calc: CalcState,
    pub(crate) print_state: PrintState,
    pub(crate) validation: ValidationReport,
    pub(crate) error_message: Option<String>,
    pub(crate) new_field_key: String,
    pub(crate) new_field_value: String,
    pub(crate) last_edit_coalesce: Option<(String, f64)>,
    pub(crate) last_title: String,
    pub(crate) page_dialog_title: String,
    pub(crate) page_dialog_kind: PageKind,
    pub(crate) page_dialog_paper: PaperSize,
    pub(crate) page_dialog_landscape: bool,
    pub(crate) page_dialog_revision: String,
    pub(crate) page_dialog_description: String,
    pub(crate) page_dialog_show_characteristics: bool,
}

impl ElectApp {
    pub fn new(backend: Box<dyn Platform>) -> Self {
        let host = Arc::new(
            craft_host::Host::builder(craft_host::AppInfo {
                id: "electcraft",
                name: "ElectCraft",
                version: env!("CARGO_PKG_VERSION"),
            })
            .build(),
        );
        let project = sample_project("civile").unwrap_or_else(empty_project);
        let file_name = "civile_appartamento.ecsch".to_string();
        let palette = Palette::for_mode(false);
        let mut calc = CalcState {
            input: CircuitInput::default(),
            result: None,
        };
        calc.result = Some(calculate_circuit(&calc.input));
        let app = Self {
            project,
            path: None,
            file_name,
            dirty: false,
            allow_close: false,
            current_page: 0,
            backend,
            host,
            host_installed: false,
            palette,
            dark: false,
            status: "Esempio pronto: seleziona un simbolo dalla palette, disegna un cavo con W o trascina l'etichetta di un componente (es. C16 2P) per spostarla da sola.".to_string(),
            undo: Vec::new(),
            redo: Vec::new(),
            tool: Tool::Select,
            selection: Selection::None,
            view: View::default(),
            show_grid: true,
            show_title_block: true,
            show_labels: true,
            show_notes: false,
            show_symbols: true,
            show_properties: true,
            snap_enabled: true,
            ortho_enabled: true,
            palette_search: String::new(),
            palette_category: None,
            place_rotation: 0.0,
            wire_draft: None,
            drag: None,
            marquee: None,
            hover_snap: None,
            last_pointer_world: None,
            drag_guide_x: None,
            drag_guide_y: None,
            cell_edit: None,
            clipboard: Vec::new(),
            dialog: None,
            calc,
            print_state: PrintState::default(),
            validation: ValidationReport::default(),
            error_message: None,
            new_field_key: String::new(),
            new_field_value: String::new(),
            last_edit_coalesce: None,
            last_title: String::new(),
            page_dialog_title: String::new(),
            page_dialog_kind: PageKind::Unifilare,
            page_dialog_paper: PaperSize::A3,
            page_dialog_landscape: true,
            page_dialog_revision: "A".to_string(),
            page_dialog_description: String::new(),
            page_dialog_show_characteristics: false,
        };
        app
    }

    pub fn open_file_at_start(&mut self, path: PathBuf) {
        match std::fs::read(&path) {
            Ok(bytes) => {
                let name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("progetto.ecsch")
                    .to_string();
                self.load_opened(OpenedFile {
                    name,
                    bytes,
                    path: Some(path),
                });
            }
            Err(e) => {
                self.error_message = Some(format!("Impossibile leggere {}: {e}", path.display()));
            }
        }
    }

    pub(crate) fn render_options(&self) -> RenderOptions {
        RenderOptions {
            show_grid: self.show_grid,
            show_title_block: self.show_title_block,
            show_labels: self.show_labels,
            show_notes: self.show_notes,
            ..RenderOptions::default()
        }
    }

    pub(crate) fn page(&self) -> Option<&Page> {
        self.project.pages.get(self.current_page)
    }



    pub(crate) fn page_mode(&self) -> DrawMode {
        self.page().map(|p| p.mode()).unwrap_or(DrawMode::SingleLine)
    }

    pub(crate) fn goto_page(&mut self, index: usize) {
        if index < self.project.pages.len() {
            self.current_page = index;
            self.selection = Selection::None;
            self.wire_draft = None;
            self.drag = None;
            self.marquee = None;
            self.view.needs_fit = true;
            self.last_edit_coalesce = None;
            if let Some(page) = self.page() {
                self.status = format!(
                    "Tavola {} · {} ({})",
                    index + 1,
                    page.title,
                    page.kind.label_it()
                );
            }
        }
    }

    pub(crate) fn snapshot(&self, description: &'static str) -> Snapshot {
        Snapshot {
            project: self.project.clone(),
            page: self.current_page,
            selection: self.selection.clone(),
            description,
        }
    }

    pub(crate) fn begin_undo(&mut self, description: &'static str) {
        self.undo.push(self.snapshot(description));
        if self.undo.len() > 80 {
            self.undo.remove(0);
        }
        self.redo.clear();
        self.last_edit_coalesce = None;
    }

    pub(crate) fn coalesce_undo(&mut self, key: &str, time: f64) {
        let same = self
            .last_edit_coalesce
            .as_ref()
            .map(|(k, t)| k == key && (time - *t).abs() < 1.5)
            .unwrap_or(false);
        if !same {
            self.begin_undo("Modifica proprietà");
            self.last_edit_coalesce = Some((key.to_string(), time));
        } else if let Some((_, t)) = self.last_edit_coalesce.as_mut() {
            *t = time;
        }
    }

    pub(crate) fn undo(&mut self) {
        if let Some(snap) = self.undo.pop() {
            let current = self.snapshot("Ripeti");
            self.redo.push(current);
            self.project = snap.project;
            self.current_page = snap.page.min(self.project.pages.len().saturating_sub(1));
            self.selection = snap.selection;
            self.validate_selection();
            self.dirty = true;
            self.status = format!("Annullato: {}", snap.description);
            self.last_edit_coalesce = None;
        }
    }

    pub(crate) fn redo(&mut self) {
        if let Some(snap) = self.redo.pop() {
            let current = self.snapshot("Annulla");
            self.undo.push(current);
            self.project = snap.project;
            self.current_page = snap.page.min(self.project.pages.len().saturating_sub(1));
            self.selection = snap.selection;
            self.validate_selection();
            self.dirty = true;
            self.status = "Ripetuto".to_string();
            self.last_edit_coalesce = None;
        }
    }

    pub(crate) fn validate_selection(&mut self) {
        let page = self.page();
        self.selection = match &self.selection {
            Selection::None => Selection::None,
            Selection::Elements(ids) => {
                let valid: Vec<Id> = page
                    .map(|p| {
                        ids.iter()
                            .copied()
                            .filter(|id| p.elements.iter().any(|e| e.id == *id))
                            .collect()
                    })
                    .unwrap_or_default();
                if valid.is_empty() {
                    Selection::None
                } else {
                    Selection::Elements(valid)
                }
            }
            Selection::Wire(id) => {
                if page.map(|p| p.wires.iter().any(|w| w.id == *id)).unwrap_or(false) {
                    Selection::Wire(*id)
                } else {
                    Selection::None
                }
            }
            Selection::Text(id) => {
                if page.map(|p| p.texts.iter().any(|t| t.id == *id)).unwrap_or(false) {
                    Selection::Text(*id)
                } else {
                    Selection::None
                }
            }
        };
    }

    pub(crate) fn load_opened(&mut self, file: OpenedFile) {
        let text = match String::from_utf8(file.bytes) {
            Ok(t) => t,
            Err(_) => {
                self.error_message = Some(format!("{}: il file non è UTF-8", file.name));
                return;
            }
        };
        match Project::from_ecsch(&text) {
            Ok(project) => {
                self.project = project;
                self.path = file.path;
                self.file_name = file.name;
                self.current_page = 0;
                self.selection = Selection::None;
                self.undo.clear();
                self.redo.clear();
                self.wire_draft = None;
                self.drag = None;
                self.marquee = None;
                self.tool = Tool::Select;
                self.dirty = false;
                self.view.needs_fit = true;
                self.status = format!(
                    "Aperto {} · {} tavole · {} elementi",
                    self.file_name,
                    self.project.pages.len(),
                    self.project.stats().elements
                );
            }
            Err(e) => {
                self.error_message = Some(format!("{}: {e}", file.name));
            }
        }
    }

    pub fn open_sample(&mut self, id: &str) {
        self.load_sample(id);
    }

    pub(crate) fn load_sample(&mut self, id: &str) {
        let Some(sample) = sample_projects().into_iter().find(|s| s.id == id) else {
            self.status = format!("Esempio sconosciuto: {id}");
            return;
        };
        self.project = sample.project;
        self.path = None;
        self.file_name = sample.file_name.to_string();
        self.current_page = 0;
        self.selection = Selection::None;
        self.undo.clear();
        self.redo.clear();
        self.wire_draft = None;
        self.drag = None;
        self.marquee = None;
        self.tool = Tool::Select;
        self.dirty = false;
        self.view.needs_fit = true;
        self.status = format!("Caricato esempio: {} ({} tavole)", sample.title, self.project.pages.len());
    }

    pub(crate) fn project_stem(&self) -> String {
        if let Some(p) = &self.path {
            if let Some(stem) = p.file_stem().and_then(|s| s.to_str()) {
                if !stem.is_empty() {
                    return stem.to_string();
                }
            }
        }
        let mut out = String::new();
        for ch in self.project.title.chars() {
            if ch.is_ascii_alphanumeric() {
                out.push(ch.to_ascii_lowercase());
            } else if ch == ' ' || ch == '-' || ch == '_' {
                out.push('_');
            }
        }
        while out.contains("__") {
            out = out.replace("__", "_");
        }
        let out = out.trim_matches('_').to_string();
        if out.is_empty() {
            "electcraft".to_string()
        } else {
            out
        }
    }

    pub(crate) fn save(&mut self, save_as: bool) -> bool {
        let data = match self.project.to_ecsch() {
            Ok(s) => s,
            Err(e) => {
                self.error_message = Some(format!("Salvataggio .ecsch non riuscito: {e}"));
                return false;
            }
        };
        let bytes = data.as_bytes();
        let result = if !save_as {
            if let Some(path) = self.path.clone() {
                self.backend
                    .save_path(SaveKind::Ecsch, &path, bytes)
                    .map(|_| Some(path))
            } else {
                let name = format!("{}.ecsch", self.project_stem());
                self.backend.save_as(SaveKind::Ecsch, &name, bytes)
            }
        } else {
            let name = format!("{}.ecsch", self.project_stem());
            self.backend.save_as(SaveKind::Ecsch, &name, bytes)
        };
        match result {
            Ok(Some(path)) => {
                self.file_name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or(&self.file_name)
                    .to_string();
                self.path = Some(path.clone());
                self.dirty = false;
                self.status = format!("Salvato {}", path.display());
                true
            }
            Ok(None) if self.backend.is_web() => {
                self.dirty = false;
                self.status = format!("Salvato {} (download)", self.file_name);
                true
            }
            Ok(None) => {
                // Native save dialog cancelled: keep the document unsaved.
                self.status = "Salvataggio annullato".to_string();
                false
            }
            Err(e) => {
                self.error_message = Some(format!("Salvataggio non riuscito: {e}"));
                false
            }
        }
    }

    /// Route a quit request through the unsaved-changes guard.
    pub(crate) fn request_quit(&mut self, ctx: &egui::Context) {
        if self.dirty && !self.allow_close {
            self.dialog = Some(DialogKind::ConfirmClose);
            self.status = "Modifiche non salvate: salvare prima di chiudere?".to_string();
        } else {
            self.allow_close = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    fn export_bytes(&mut self, kind: SaveKind, suggested: String, bytes: &[u8]) {
        match self.backend.save_as(kind, &suggested, bytes) {
            Ok(Some(path)) => {
                self.status = format!("Esportato {}", path.display());
            }
            Ok(None) => {
                self.status = format!("Esportato {suggested}");
            }
            Err(e) => {
                self.error_message = Some(format!("Esportazione non riuscita: {e}"));
            }
        }
    }

    pub(crate) fn print(&mut self, scope_all: bool, copies: u32, opts: &RenderOptions) {
        let bytes = if scope_all {
            pdf::project_to_pdf(&self.project, opts)
        } else {
            pdf::page_to_pdf(&self.project, self.current_page, opts)
        };
        let pages = if scope_all { self.project.pages.len() } else { 1 };
        let job = if self.project.title.trim().is_empty() {
            self.project_stem()
        } else {
            self.project.title.clone()
        };
        match self.backend.print_pdf(&job, &bytes, copies.max(1)) {
            Ok(msg) => {
                self.status = format!("Stampa: {msg} ({pages} tavole, {copies} copie)");
                self.print_state.message = Some(format!("{msg} — {pages} tavole, {copies} copie"));
            }
            Err(e) => {
                self.print_state.message = Some(format!("Stampa non riuscita: {e}"));
                self.error_message = Some(format!("Stampa non riuscita: {e}"));
            }
        }
    }

    pub(crate) fn zoom_by(&mut self, factor: f32, anchor: Option<egui::Pos2>) {
        let old = self.view.scale;
        let new = (old * factor).clamp(0.15, 30.0);
        if let Some(rect) = self.view.last_rect {
            let anchor = anchor.unwrap_or_else(|| rect.center());
            let local = anchor - rect.min;
            let world = (local - self.view.offset) / old;
            self.view.offset = local - world * new;
        }
        self.view.scale = new;
    }

    pub(crate) fn fit_page(&mut self) {
        self.view.needs_fit = true;
    }

    pub(crate) fn add_page_of_kind(&mut self, kind: PageKind) {
        self.begin_undo("Nuova tavola");
        let title = match kind {
            PageKind::Unifilare => "Nuova tavola unifilare",
            PageKind::Multifilare => "Nuova tavola multifilare",
            PageKind::Funzionale => "Schema funzionale",
            PageKind::Planimetria => "Planimetria",
            PageKind::CabinaMtBt => "Cabina MT/BT",
            PageKind::Fotovoltaico => "Impianto fotovoltaico",
            PageKind::Legenda => "Legenda simboli",
            PageKind::Distinta => "Distinta componenti",
        };
        let idx = self.project.add_page(title, kind);
        let paper = self
            .page()
            .map(|p| p.paper)
            .unwrap_or(PaperSize::A3);
        if let Some(p) = self.project.page_mut(idx) {
            p.paper = match kind {
                PageKind::CabinaMtBt | PageKind::Legenda | PageKind::Distinta => PaperSize::A2,
                _ => paper,
            };
            p.description = match kind {
                PageKind::Legenda => "Legenda generata automaticamente dai simboli usati".to_string(),
                PageKind::Distinta => "Distinta generata automaticamente dal progetto".to_string(),
                _ => String::new(),
            };
        }
        self.current_page = idx;
        self.selection = Selection::None;
        self.wire_draft = None;
        self.view.needs_fit = true;
        self.dirty = true;
        self.status = format!("Aggiunta tavola {}", idx + 1);
    }

    pub(crate) fn add_calc_sheet(&mut self, input: &CircuitInput, result: &CircuitResult) {
        self.begin_undo("Tavola calcolo circuito");
        let idx = self.project.add_page("Calcolo sezione e corto circuito", PageKind::Funzionale);
        if let Some(page) = self.project.page_mut(idx) {
            page.paper = PaperSize::A4;
            page.description = "Calcolo preliminare conduttori e corrente di corto presunta (CEI 64-8 / IEC 60364-5-52 / IEC 60909)".to_string();
        }
        let report = electcraft_core::calc::format_result_it(input, result);
        let lines: Vec<&str> = report.lines().collect();
        let mut y = 24.0f32;
        for (i, line) in lines.iter().enumerate() {
            let _ = self.project.add_text(
                idx,
                TextNote {
                    id: 0,
                    x: 15.0,
                    y,
                    text: line.to_string(),
                    size: if i == 0 { 3.4 } else { 2.35 },
                    bold: i == 0 || line.starts_with("Avvertenze"),
                },
            );
            y += if i == 0 { 7.0 } else { 4.6 };
            if y > 198.0 {
                break;
            }
        }
        self.current_page = idx;
        self.selection = Selection::None;
        self.wire_draft = None;
        self.view.needs_fit = true;
        self.dirty = true;
        self.status = "Creata tavola con il calcolo del circuito".to_string();
    }

    pub(crate) fn delete_selection(&mut self) {
        let selection = self.selection.clone();
        if selection.is_none() {
            return;
        }
        self.begin_undo("Elimina selezione");
        let pi = self.current_page;
        let mut removed = 0usize;
        if let Some(page) = self.project.page_mut(pi) {
            match selection {
                Selection::Elements(ids) => {
                    removed = ids.len();
                    page.elements.retain(|e| !ids.contains(&e.id));
                    page.wires.retain(|w| {
                        let from = w.from.pin_element();
                        let to = w.to.pin_element();
                        !from.map(|id| ids.contains(&id)).unwrap_or(false)
                            && !to.map(|id| ids.contains(&id)).unwrap_or(false)
                    });
                }
                Selection::Wire(id) => {
                    removed = 1;
                    page.wires.retain(|w| w.id != id);
                }
                Selection::Text(id) => {
                    removed = 1;
                    page.texts.retain(|t| t.id != id);
                }
                Selection::None => {}
            }
        }
        self.selection = Selection::None;
        self.dirty = true;
        self.status = if removed > 1 {
            format!("{removed} elementi eliminati")
        } else {
            "Elemento eliminato".to_string()
        };
    }

    pub(crate) fn duplicate_selection(&mut self) {
        let ids = self.selection.element_ids().to_vec();
        if ids.is_empty() {
            return;
        }
        let Some(page) = self.page() else { return };
        let mut selected: Vec<Element> = page
            .elements
            .iter()
            .filter(|e| ids.contains(&e.id))
            .cloned()
            .collect();
        if selected.is_empty() {
            return;
        }
        self.begin_undo("Duplica elemento");
        let pi = self.current_page;
        let mut new_ids = Vec::new();
        for el in selected.iter_mut() {
            el.x += 20.0;
            el.y += 20.0;
            el.id = 0;
            el.tag = self.project.next_tag(&el.symbol);
            if let Some(new_id) = self.project.add_element(pi, el.clone()) {
                new_ids.push(new_id);
            }
        }
        if !new_ids.is_empty() {
            let n = new_ids.len();
            self.selection = Selection::Elements(new_ids);
            self.dirty = true;
            self.status = if n > 1 {
                format!("{n} elementi duplicati")
            } else {
                "Elemento duplicato".to_string()
            };
        }
    }

    pub(crate) fn copy_selection(&mut self) {
        let ids = self.selection.element_ids().to_vec();
        if ids.is_empty() {
            self.status = "Seleziona un elemento da copiare".to_string();
            return;
        }
        let Some(page) = self.page() else { return };
        let selected: Vec<Element> = page
            .elements
            .iter()
            .filter(|e| ids.contains(&e.id))
            .cloned()
            .collect();
        if selected.is_empty() {
            self.status = "Seleziona un elemento da copiare".to_string();
            return;
        }
        let n = selected.len();
        self.clipboard = selected;
        self.status = if n > 1 {
            format!("{n} elementi copiati negli appunti")
        } else {
            "Elemento copiato negli appunti".to_string()
        };
    }

    pub(crate) fn paste_clipboard(&mut self) {
        if self.clipboard.is_empty() {
            self.status = "Appunti vuoti".to_string();
            return;
        }
        self.begin_undo("Incolla elemento");
        let pi = self.current_page;
        let mut new_ids = Vec::new();
        for original in self.clipboard.clone() {
            let mut el = original;
            el.x += 25.0;
            el.y += 25.0;
            el.id = 0;
            el.tag = self.project.next_tag(&el.symbol);
            if let Some(new_id) = self.project.add_element(pi, el) {
                new_ids.push(new_id);
            }
        }
        if !new_ids.is_empty() {
            let n = new_ids.len();
            self.selection = Selection::Elements(new_ids);
            self.dirty = true;
            self.status = if n > 1 {
                format!("{n} elementi incollati")
            } else {
                "Elemento incollato".to_string()
            };
        }
    }

    pub(crate) fn rotate_selection(&mut self) {
        let ids = self.selection.element_ids().to_vec();
        if ids.is_empty() {
            return;
        }
        self.begin_undo("Ruota elemento");
        let mut count = 0usize;
        let mut first_tag = String::new();
        if let Some(page) = self.project.page_mut(self.current_page) {
            for el in page.elements.iter_mut() {
                if ids.contains(&el.id) {
                    el.rotation = (el.rotation + 90.0) % 360.0;
                    if first_tag.is_empty() {
                        first_tag = el.tag.clone();
                    }
                    count += 1;
                }
            }
        }
        if count > 0 {
            self.dirty = true;
            self.status = if count > 1 {
                format!("{count} elementi ruotati di 90°")
            } else {
                format!("{first_tag} ruotato di 90°")
            };
        }
    }

    pub(crate) fn handle_actions(&mut self, ctx: &egui::Context, actions: Vec<Action>) {
        for action in actions {
            match action {
                Action::NewProject => {
                    self.project = empty_project();
                    self.path = None;
                    self.file_name = "nuovo_progetto.ecsch".to_string();
                    self.current_page = 0;
                    self.selection = Selection::None;
                    self.undo.clear();
                    self.redo.clear();
                    self.wire_draft = None;
                    self.drag = None;
                    self.marquee = None;
                    self.tool = Tool::Select;
                    self.dirty = false;
                    self.view.needs_fit = true;
                    self.status = "Nuovo progetto: aggiungi tavole e simboli".to_string();
                }
                Action::Open => self.backend.request_open(ctx),
                Action::Save => {
                    let _ = self.save(false);
                }
                Action::SaveAs => {
                    let _ = self.save(true);
                }
                Action::LoadSample(id) => self.load_sample(id),
                Action::ExportSvgPage => {
                    if self.current_page < self.project.pages.len() {
                        let text = svg::page_to_svg(&self.project, self.current_page, &self.render_options());
                        let name = format!("{}_tavola{}.svg", self.project_stem(), self.current_page + 1);
                        self.export_bytes(SaveKind::Svg, name, text.as_bytes());
                    }
                }
                Action::ExportPdfPage => {
                    if self.current_page < self.project.pages.len() {
                        let bytes = pdf::page_to_pdf(&self.project, self.current_page, &self.render_options());
                        let name = format!("{}_tavola{}.pdf", self.project_stem(), self.current_page + 1);
                        self.export_bytes(SaveKind::Pdf, name, &bytes);
                    }
                }
                Action::ExportPdfProject => {
                    let bytes = pdf::project_to_pdf(&self.project, &self.render_options());
                    let name = format!("{}.pdf", self.project_stem());
                    self.export_bytes(SaveKind::Pdf, name, &bytes);
                }
                Action::ExportDxfPage => {
                    if self.current_page < self.project.pages.len() {
                        let text = dxf::page_to_dxf(&self.project, self.current_page, &self.render_options());
                        let name = format!("{}_tavola{}.dxf", self.project_stem(), self.current_page + 1);
                        self.export_bytes(SaveKind::Dxf, name, text.as_bytes());
                    }
                }
                Action::ExportDxfProject => {
                    let text = dxf::project_to_dxf(&self.project, &self.render_options());
                    let name = format!("{}.dxf", self.project_stem());
                    self.export_bytes(SaveKind::Dxf, name, text.as_bytes());
                }
                Action::ExportLibrary => {
                    let text = svg::library_catalog_svg();
                    self.export_bytes(
                        SaveKind::Svg,
                        "electcraft_catalogo_simboli.svg".to_string(),
                        text.as_bytes(),
                    );
                }
                Action::Undo => self.undo(),
                Action::Redo => self.redo(),
                Action::Copy => self.copy_selection(),
                Action::Paste => self.paste_clipboard(),
                Action::Duplicate => self.duplicate_selection(),
                Action::Delete => self.delete_selection(),
                Action::Rotate => {
                    if let Tool::Place(_) = self.tool {
                        self.place_rotation = (self.place_rotation + 90.0) % 360.0;
                        self.status = format!("Rotazione inserimento: {:.0}°", self.place_rotation);
                    } else {
                        self.rotate_selection();
                    }
                }
                Action::AddPage(kind) => self.add_page_of_kind(kind),
                Action::DuplicatePage => {
                    self.begin_undo("Duplica tavola");
                    if let Some(idx) = self.project.duplicate_page(self.current_page) {
                        self.current_page = idx;
                        self.selection = Selection::None;
                        self.wire_draft = None;
                        self.view.needs_fit = true;
                        self.dirty = true;
                        self.status = format!("Tavola duplicata: ora è la tavola {}", idx + 1);
                    }
                }
                Action::DeletePage => {
                    if self.project.pages.len() > 1 {
                        self.begin_undo("Elimina tavola");
                        if self.project.remove_page(self.current_page) {
                            self.current_page = self.current_page.min(self.project.pages.len() - 1);
                            self.selection = Selection::None;
                            self.wire_draft = None;
                            self.view.needs_fit = true;
                            self.dirty = true;
                            self.status = "Tavola eliminata".to_string();
                        }
                    } else {
                        self.status = "Il progetto deve avere almeno una tavola".to_string();
                    }
                }
                Action::MovePage(delta) => {
                    self.begin_undo("Sposta tavola");
                    if let Some(idx) = self.project.move_page(self.current_page, delta) {
                        self.current_page = idx;
                        self.view.needs_fit = true;
                        self.dirty = true;
                        self.status = format!("Tavola spostata in posizione {}", idx + 1);
                    } else {
                        self.undo.pop();
                    }
                }
                Action::GotoPage(idx) => self.goto_page(idx),
                Action::OpenPageSettings => {
                    if let Some(p) = self.page().cloned() {
                        self.page_dialog_title = p.title.clone();
                        self.page_dialog_kind = p.kind;
                        self.page_dialog_paper = p.paper;
                        self.page_dialog_landscape = p.landscape;
                        self.page_dialog_revision = p.revision.clone();
                        self.page_dialog_description = p.description.clone();
                        self.page_dialog_show_characteristics = p.show_characteristics;
                    }
                    self.dialog = Some(DialogKind::PageSettings);
                }
                Action::OpenProjectSettings => self.dialog = Some(DialogKind::ProjectSettings),
                Action::GenerateLegend => self.add_page_of_kind(PageKind::Legenda),
                Action::GenerateList => self.add_page_of_kind(PageKind::Distinta),
                Action::Validate => {
                    self.validation = validate_project(&self.project);
                    self.dialog = Some(DialogKind::Validate);
                    self.status = format!(
                        "Verifica: {} errori, {} avvisi, {} note",
                        self.validation.errors(),
                        self.validation.warnings(),
                        self.validation.infos()
                    );
                }
                Action::OpenCalc => {
                    if self.calc.result.is_none() {
                        self.calc.result = Some(calculate_circuit(&self.calc.input));
                    }
                    self.dialog = Some(DialogKind::Calc);
                }
                Action::OpenPrint => {
                    self.print_state.message = None;
                    self.dialog = Some(DialogKind::Print);
                }
                Action::OpenShortcuts => self.dialog = Some(DialogKind::Shortcuts),
                Action::OpenGuide => self.dialog = Some(DialogKind::Guide),
                Action::OpenAbout => self.dialog = Some(DialogKind::About),
                Action::ToggleSymbols => self.show_symbols = !self.show_symbols,
                Action::ToggleProperties => self.show_properties = !self.show_properties,
                Action::ToggleGrid => self.show_grid = !self.show_grid,
                Action::ToggleLabels => self.show_labels = !self.show_labels,
                Action::ToggleNotes => self.show_notes = !self.show_notes,
                Action::ToggleTitleBlock => self.show_title_block = !self.show_title_block,
                Action::ToggleCharacteristics => {
                    if let Some(page) = self.page() {
                        let new_value = !page.show_characteristics;
                        let time = ctx.input(|i| i.time);
                        self.coalesce_undo("page-characteristics", time);
                        if let Some(page) = self.project.page_mut(self.current_page) {
                            page.show_characteristics = new_value;
                            self.dirty = true;
                            self.status = format!(
                                "Tabella caratteristiche nel cartiglio {}",
                                if new_value { "attivata" } else { "disattivata" }
                            );
                        }
                    }
                }
                Action::ToggleSnap => {
                    self.snap_enabled = !self.snap_enabled;
                    self.status = format!("Snap {}", if self.snap_enabled { "attivo" } else { "disattivato" });
                }
                Action::ToggleOrtho => {
                    self.ortho_enabled = !self.ortho_enabled;
                    self.status = format!(
                        "Instradamento ortogonale {}",
                        if self.ortho_enabled { "attivo" } else { "disattivato" }
                    );
                }
                Action::ToggleDark => {
                    self.dark = !self.dark;
                    self.palette = Palette::for_mode(self.dark);
                }
                Action::ZoomIn => self.zoom_by(1.2, None),
                Action::ZoomOut => self.zoom_by(1.0 / 1.2, None),
                Action::ZoomFit => self.fit_page(),
                Action::SetTool(tool) => {
                    if !matches!(tool, Tool::Wire) {
                        self.wire_draft = None;
                    }
                    self.tool = tool;
                    self.hover_snap = None;
                    self.status = match &self.tool {
                        Tool::Select => "Seleziona: clicca un elemento, trascinalo per spostarlo; Ctrl+rotella per zoom".to_string(),
                        Tool::Place(id) => format!(
                            "Posiziona {}: clicca sulla tavola (R ruota, Esc annulla)",
                            symbols::symbol(id).map(|d| d.name).unwrap_or(id.as_str())
                        ),
                        Tool::Wire => "Cavo: clicca il primo estremo (pin o punto), poi il secondo; Shift+clic aggiunge un waypoint, Enter termina, Esc annulla".to_string(),
                        Tool::Text => "Testo: clicca sulla tavola per inserire una nota".to_string(),
                    };
                }
                Action::Quit => self.request_quit(ctx),
            }
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) -> Vec<Action> {
        let mut actions = Vec::new();
        if self.dialog.is_some() || self.error_message.is_some() {
            return actions;
        }
        if ctx.text_edit_focused() {
            return actions;
        }
        let (ctrl, shift) = ctx.input(|i| (i.modifiers.command, i.modifiers.shift));
        let pressed = |key: Key| ctx.input(|i| i.key_pressed(key));
        let consume = |ctx: &egui::Context, modifiers: egui::Modifiers, key: Key| {
            ctx.input_mut(|i| i.consume_key(modifiers, key))
        };

        if consume(ctx, egui::Modifiers::COMMAND, Key::S) {
            actions.push(if shift { Action::SaveAs } else { Action::Save });
        }
        if consume(ctx, egui::Modifiers::COMMAND, Key::O) {
            actions.push(Action::Open);
        }
        if consume(ctx, egui::Modifiers::COMMAND, Key::N) {
            actions.push(Action::NewProject);
        }
        if consume(ctx, egui::Modifiers::COMMAND, Key::Z) {
            if shift {
                actions.push(Action::Redo);
            } else {
                actions.push(Action::Undo);
            }
        }
        if consume(ctx, egui::Modifiers::COMMAND, Key::Y) {
            actions.push(Action::Redo);
        }
        if consume(ctx, egui::Modifiers::COMMAND, Key::C) {
            actions.push(Action::Copy);
        }
        if consume(ctx, egui::Modifiers::COMMAND, Key::V) {
            actions.push(Action::Paste);
        }
        if consume(ctx, egui::Modifiers::COMMAND, Key::D) {
            actions.push(Action::Duplicate);
        }
        if consume(ctx, egui::Modifiers::COMMAND, Key::Num0) {
            actions.push(Action::ZoomFit);
        }
        if consume(ctx, egui::Modifiers::COMMAND, Key::P) {
            actions.push(Action::OpenPrint);
        }
        if !ctrl {
            if pressed(Key::V) {
                actions.push(Action::SetTool(Tool::Select));
            }
            if pressed(Key::W) {
                actions.push(Action::SetTool(Tool::Wire));
            }
            if pressed(Key::T) {
                actions.push(Action::SetTool(Tool::Text));
            }
            if pressed(Key::R) {
                actions.push(Action::Rotate);
            }
            if pressed(Key::Delete) || pressed(Key::Backspace) {
                actions.push(Action::Delete);
            }
            if pressed(Key::G) {
                actions.push(Action::ToggleGrid);
            }
            if pressed(Key::S) {
                actions.push(Action::ToggleSnap);
            }
            if pressed(Key::O) {
                actions.push(Action::ToggleOrtho);
            }
            if pressed(Key::F) || pressed(Key::Home) {
                actions.push(Action::ZoomFit);
            }
            if pressed(Key::Plus) || pressed(Key::Equals) {
                actions.push(Action::ZoomIn);
            }
            if pressed(Key::Minus) {
                actions.push(Action::ZoomOut);
            }
            if pressed(Key::F1) {
                actions.push(Action::OpenShortcuts);
            }
            if pressed(Key::Escape) {
                if self.wire_draft.is_some() {
                    self.wire_draft = None;
                    self.status = "Disegno cavo annullato".to_string();
                } else if self.tool != Tool::Select {
                    actions.push(Action::SetTool(Tool::Select));
                } else {
                    self.selection = Selection::None;
                    self.marquee = None;
                    self.status = "Nessun elemento selezionato".to_string();
                }
            }
            if pressed(Key::PageDown) {
                let next = (self.current_page + 1).min(self.project.pages.len().saturating_sub(1));
                actions.push(Action::GotoPage(next));
            }
            if pressed(Key::PageUp) {
                let prev = self.current_page.saturating_sub(1);
                actions.push(Action::GotoPage(prev));
            }
            let nudge = if shift { 5.0 } else { 1.0 };
            let mut dx = 0.0;
            let mut dy = 0.0;
            if pressed(Key::ArrowLeft) {
                dx -= nudge;
            }
            if pressed(Key::ArrowRight) {
                dx += nudge;
            }
            if pressed(Key::ArrowUp) {
                dy -= nudge;
            }
            if pressed(Key::ArrowDown) {
                dy += nudge;
            }
            if dx != 0.0 || dy != 0.0 {
                let ids = self.selection.element_ids().to_vec();
                if !ids.is_empty() {
                    let time = ctx.input(|i| i.time);
                    self.coalesce_undo(&format!("nudge-{}", ids[0]), time);
                    let mut count = 0usize;
                    if let Some(page) = self.project.page_mut(self.current_page) {
                        for el in page.elements.iter_mut() {
                            if ids.contains(&el.id) {
                                el.x += dx;
                                el.y += dy;
                                count += 1;
                            }
                        }
                    }
                    if count > 0 {
                        self.dirty = true;
                        self.status = if count > 1 {
                            format!("{count} elementi spostati di ({dx:+.0}, {dy:+.0}) mm")
                        } else if let Some(page) = self.page() {
                            if let Some(el) = page.elements.iter().find(|e| e.id == ids[0]) {
                                format!("{} spostato a ({:.1}, {:.1}) mm", el.tag, el.x, el.y)
                            } else {
                                "Elemento spostato".to_string()
                            }
                        } else {
                            "Elemento spostato".to_string()
                        };
                    }
                }
            }
            if pressed(Key::Enter) {
                if let Some(draft) = self.wire_draft.clone() {
                    if let Some(last) = draft.points.last().copied() {
                        let mut points = draft.points.clone();
                        points.pop();
                        self.finish_wire(draft.from, Endpoint::point(last[0], last[1]), points);
                    }
                }
            }
        }
        actions
    }

    pub(crate) fn finish_wire(&mut self, from: Endpoint, to: Endpoint, mut waypoints: Vec<Pt>) {
        if from == to {
            self.status = "Il cavo deve avere due estremi distinti".to_string();
            return;
        }
        let Some(page) = self.page() else { return };
        let from_pt = resolve_endpoint(page, &from);
        let to_pt = resolve_endpoint(page, &to);
        if self.ortho_enabled && waypoints.is_empty() {
            if let (Some(a), Some(b)) = (from_pt, to_pt) {
                let dx = (b[0] - a[0]).abs();
                let dy = (b[1] - a[1]).abs();
                if dx > 0.8 && dy > 0.8 {
                    let elbow = if dy >= dx {
                        [a[0], b[1]]
                    } else {
                        [b[0], a[1]]
                    };
                    waypoints.push(elbow);
                }
            }
        }
        self.begin_undo("Nuovo cavo");
        let mut wire = Wire::new(0, from.clone(), to.clone()).with_waypoints(waypoints);
        if let Some(page) = self.page() {
            // sensible defaults based on pin and page kind
            let inferred = match (&from, &to) {
                (Endpoint::Pin { element, pin }, _) | (_, Endpoint::Pin { element, pin }) => {
                    page.elements
                        .iter()
                        .find(|e| e.id == *element)
                        .and_then(|e| symbols::symbol(&e.symbol).map(|d| (d.name.to_string(), *pin)))
                }
                _ => None,
            };
            if inferred.is_some() && page.kind == PageKind::Fotovoltaico {
                wire.kind = WireKind::DcPlus;
            }
            if page.mode() == DrawMode::MultiLine {
                wire.conductors = 1;
            } else if matches!(
                page.kind,
                PageKind::Unifilare | PageKind::CabinaMtBt
            ) {
                wire.conductors = 3;
            }
        }
        let pi = self.current_page;
        if let Some(id) = self.project.add_wire(pi, wire) {
            self.selection = Selection::Wire(id);
            self.wire_draft = None;
            self.dirty = true;
            self.status = "Cavo creato · modifica sezione, conduttori e tipo nel pannello Proprietà".to_string();
        }
    }

    pub(crate) fn apply_element_edit(&mut self, new_el: Element, ctx: &egui::Context) {
        let key = format!("element-{}-{}", new_el.id, new_el.tag);
        let time = ctx.input(|i| i.time);
        self.coalesce_undo(&key, time);
        if let Some(page) = self.project.page_mut(self.current_page) {
            if let Some(slot) = page.elements.iter_mut().find(|e| e.id == new_el.id) {
                *slot = new_el;
                self.dirty = true;
            }
        }
    }

    pub(crate) fn apply_wire_edit(&mut self, new_wire: Wire, ctx: &egui::Context) {
        let key = format!("wire-{}", new_wire.id);
        let time = ctx.input(|i| i.time);
        self.coalesce_undo(&key, time);
        if let Some(page) = self.project.page_mut(self.current_page) {
            if let Some(slot) = page.wires.iter_mut().find(|w| w.id == new_wire.id) {
                *slot = new_wire;
                self.dirty = true;
            }
        }
    }

    pub(crate) fn apply_text_edit(&mut self, new_note: TextNote, ctx: &egui::Context) {
        let key = format!("text-{}", new_note.id);
        let time = ctx.input(|i| i.time);
        self.coalesce_undo(&key, time);
        if let Some(page) = self.project.page_mut(self.current_page) {
            if let Some(slot) = page.texts.iter_mut().find(|t| t.id == new_note.id) {
                *slot = new_note;
                self.dirty = true;
            }
        }
    }

    pub(crate) fn apply_cell_edit(&mut self, element_id: Id, field: CharField, value: String) {
        self.begin_undo("Modifica caratteristica circuito");
        let value = value.trim().to_string();
        if let Some(page) = self.project.page_mut(self.current_page) {
            if let Some(el) = page.elements.iter_mut().find(|e| e.id == element_id) {
                let label = field.label_it().to_string();
                match field {
                    CharField::Tag => el.tag = value,
                    CharField::Label => {
                        // Keep the symbol description label separate from the
                        // per-circuit description shown in the table.
                        set_field_value(&mut el.fields, "Descrizione", &value);
                    }
                    CharField::PdiCurva => {
                        if value.is_empty() {
                            set_field_value(&mut el.fields, "P.d.I.", "");
                            set_field_value(&mut el.fields, "Curva", "");
                        } else if let Some((pdi, curva)) = value.split_once('/') {
                            set_field_value(&mut el.fields, "P.d.I.", pdi);
                            set_field_value(&mut el.fields, "Curva", curva);
                        } else {
                            set_field_value(&mut el.fields, "P.d.I.", &value);
                        }
                    }
                    _ => {
                        if let Some(key) = field.field_key() {
                            set_field_value(&mut el.fields, key, &value);
                        }
                    }
                }
                self.dirty = true;
                self.status = format!("{} · {} aggiornato nella tabella caratteristiche", el.tag, label);
            }
        }
    }

    pub(crate) fn apply_page_edit(&mut self, new_page: Page, ctx: &egui::Context) {
        let Some(cur) = self.project.pages.get(self.current_page) else {
            return;
        };
        let changed = cur.title != new_page.title
            || cur.kind != new_page.kind
            || cur.paper != new_page.paper
            || cur.landscape != new_page.landscape
            || cur.revision != new_page.revision
            || cur.description != new_page.description
            || cur.show_characteristics != new_page.show_characteristics;
        if !changed {
            return;
        }
        let time = ctx.input(|i| i.time);
        self.coalesce_undo(&format!("page-{}", self.current_page), time);
        if let Some(page) = self.project.page_mut(self.current_page) {
            page.title = new_page.title;
            page.kind = new_page.kind;
            page.paper = new_page.paper;
            page.landscape = new_page.landscape;
            page.revision = new_page.revision;
            page.description = new_page.description;
            page.show_characteristics = new_page.show_characteristics;
            self.dirty = true;
            // When the page changes between unifilare and multifilare the number
            // of pins of multipole symbols changes: clamp wire references so the
            // project always stays valid for .ecsch.
            let mode = page.mode();
            let symbols_by_id: BTreeMap<Id, String> = page
                .elements
                .iter()
                .map(|e| (e.id, e.symbol.clone()))
                .collect();
            for wire in &mut page.wires {
                for ep in [&mut wire.from, &mut wire.to] {
                    if let Endpoint::Pin { element, pin } = ep {
                        if let Some(sym) = symbols_by_id.get(element) {
                            if let Some(def) = symbols::symbol(sym) {
                                let count = def.pins(mode).len();
                                if count > 0 && *pin >= count {
                                    *pin = count - 1;
                                }
                            }
                        }
                    }
                }
            }
        }
        self.validate_selection();
    }

    pub(crate) fn apply_project_edit(&mut self, new: Project, ctx: &egui::Context) {
        let cur = &self.project;
        let changed = cur.title != new.title
            || cur.client != new.client
            || cur.designer != new.designer
            || cur.location != new.location
            || cur.date != new.date
            || cur.revision != new.revision
            || cur.description != new.description
            || cur.notes != new.notes;
        if !changed {
            return;
        }
        let time = ctx.input(|i| i.time);
        self.coalesce_undo("project", time);
        let p = &mut self.project;
        p.title = new.title;
        p.client = new.client;
        p.designer = new.designer;
        p.location = new.location;
        p.date = new.date;
        p.revision = new.revision;
        p.description = new.description;
        p.notes = new.notes;
        self.dirty = true;
    }

    fn refresh_title(&mut self, ctx: &egui::Context) {
        let total = self.project.pages.len();
        let title = format!(
            "ElectCraft — {}{} — Tavola {}/{} · {}",
            self.file_name,
            if self.dirty { " *" } else { "" },
            self.current_page + 1,
            total,
            self.page().map(|p| p.title.as_str()).unwrap_or("")
        );
        if title != self.last_title {
            self.last_title = title.clone();
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.backend.set_window_title(&title);
            self.backend.set_unsaved(self.dirty);
        }
    }

    // -----------------------------------------------------------------------
    // Menus, toolbar, sheets, palette, properties, status
    // -----------------------------------------------------------------------

    fn menu_bar(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        let p = self.palette.clone();
        let show_symbols = self.show_symbols;
        let show_properties = self.show_properties;
        let show_grid = self.show_grid;
        let show_labels = self.show_labels;
        let show_notes = self.show_notes;
        let show_title_block = self.show_title_block;
        let snap_enabled = self.snap_enabled;
        let ortho_enabled = self.ortho_enabled;
        let dark = self.dark;
        let show_characteristics = self
            .page()
            .map(|pg| pg.show_characteristics)
            .unwrap_or(false);
        egui::Panel::top("menu_bar")
            .frame(
                egui::Frame::new()
                    .fill(p.chrome)
                    .inner_margin(egui::Margin::symmetric(6, 2)),
            )
            .show(ui, |ui| {
                egui::MenuBar::new().ui(ui, |ui| {
                    ui.menu_button("File", |ui| {
                        if icons::menu_action(ui, Icon::New, "Nuovo progetto", "Ctrl+N", "Crea un nuovo progetto vuoto con una tavola", &p) {
                            actions.push(Action::NewProject);
                            ui.close();
                        }
                        if icons::menu_action(ui, Icon::Open, "Apri progetto .ecsch…", "Ctrl+O", "Apre un file di progetto ElectCraft (.ecsch)", &p) {
                            actions.push(Action::Open);
                            ui.close();
                        }
                        if icons::menu_action(ui, Icon::Save, "Salva", "Ctrl+S", "Salva il progetto nel file .ecsch corrente", &p) {
                            actions.push(Action::Save);
                            ui.close();
                        }
                        if icons::menu_action(ui, Icon::SaveAs, "Salva con nome…", "Ctrl+Shift+S", "Salva il progetto in un nuovo file .ecsch", &p) {
                            actions.push(Action::SaveAs);
                            ui.close();
                        }
                        ui.separator();
                        ui.menu_button("Carica esempio", |ui| {
                            for sample in sample_projects() {
                                if icons::menu_action(ui, Icon::Page, sample.title, "", sample.description, &p) {
                                    actions.push(Action::LoadSample(sample.id));
                                    ui.close();
                                }
                            }
                        });
                        ui.separator();
                        ui.menu_button("Esporta SVG", |ui| {
                            if icons::menu_action(ui, Icon::Svg, "Tavola corrente in SVG…", "", "Esporta la tavola corrente come disegno vettoriale SVG in millimetri", &p) {
                                actions.push(Action::ExportSvgPage);
                                ui.close();
                            }
                            if icons::menu_action(ui, Icon::Library, "Catalogo simboli in SVG…", "", "Esporta il catalogo completo di tutti i simboli in SVG", &p) {
                                actions.push(Action::ExportLibrary);
                                ui.close();
                            }
                        });
                        ui.menu_button("Esporta PDF", |ui| {
                            if icons::menu_action(ui, Icon::Pdf, "Tavola corrente in PDF…", "", "Esporta la tavola corrente in PDF vettoriale", &p) {
                                actions.push(Action::ExportPdfPage);
                                ui.close();
                            }
                            if icons::menu_action(ui, Icon::Pdf, "Tutto il progetto in PDF (multi-pagina)…", "", "Esporta tutte le tavole in un unico PDF vettoriale multi-pagina", &p) {
                                actions.push(Action::ExportPdfProject);
                                ui.close();
                            }
                        });
                        ui.menu_button("Esporta DXF", |ui| {
                            if icons::menu_action(ui, Icon::Dxf, "Tavola corrente in DXF…", "", "Esporta la tavola corrente in DXF R12 (millimetri, layer per ruolo)", &p) {
                                actions.push(Action::ExportDxfPage);
                                ui.close();
                            }
                            if icons::menu_action(ui, Icon::Dxf, "Tutto il progetto in DXF…", "", "Esporta tutte le tavole affiancate in un unico DXF R12", &p) {
                                actions.push(Action::ExportDxfProject);
                                ui.close();
                            }
                        });
                        ui.separator();
                        if icons::menu_action(ui, Icon::Print, "Stampa…", "Ctrl+P", "Stampa il progetto o la tavola corrente tramite PDF vettoriale", &p) {
                            actions.push(Action::OpenPrint);
                            ui.close();
                        }
                        ui.separator();
                        if icons::menu_action(ui, Icon::Quit, "Esci", "Ctrl+Q", "Chiude ElectCraft", &p) {
                            actions.push(Action::Quit);
                            ui.close();
                        }
                    });
                    ui.menu_button("Modifica", |ui| {
                        if icons::menu_action(ui, Icon::Undo, "Annulla", "Ctrl+Z", "Annulla l'ultima modifica", &p) {
                            actions.push(Action::Undo);
                            ui.close();
                        }
                        if icons::menu_action(ui, Icon::Redo, "Ripeti", "Ctrl+Y", "Ripete l'ultima modifica annullata", &p) {
                            actions.push(Action::Redo);
                            ui.close();
                        }
                        ui.separator();
                        if icons::menu_action(ui, Icon::Copy, "Copia elemento", "Ctrl+C", "Copia l'elemento selezionato negli appunti interni", &p) {
                            actions.push(Action::Copy);
                            ui.close();
                        }
                        if icons::menu_action(ui, Icon::Paste, "Incolla elemento", "Ctrl+V", "Incolla l'elemento copiato con una nuova sigla", &p) {
                            actions.push(Action::Paste);
                            ui.close();
                        }
                        if icons::menu_action(ui, Icon::Duplicate, "Duplica elemento", "Ctrl+D", "Duplica l'elemento selezionato", &p) {
                            actions.push(Action::Duplicate);
                            ui.close();
                        }
                        if icons::menu_action(ui, Icon::Rotate, "Ruota 90°", "R", "Ruota l'elemento o il simbolo in inserimento di 90 gradi", &p) {
                            actions.push(Action::Rotate);
                            ui.close();
                        }
                        if icons::menu_action(ui, Icon::Delete, "Elimina", "Canc", "Elimina l'elemento, il cavo o il testo selezionato", &p) {
                            actions.push(Action::Delete);
                            ui.close();
                        }
                    });
                    ui.menu_button("Tavola", |ui| {
                        ui.menu_button("Nuova tavola", |ui| {
                            for kind in PageKind::ALL {
                                if icons::menu_action(ui, Icon::Page, &format!("{} - {}", kind.short_label(), kind.label_it()), "", "Aggiunge una nuova tavola di questo tipo al progetto", &p) {
                                    actions.push(Action::AddPage(kind));
                                    ui.close();
                                }
                            }
                        });
                        if icons::menu_action(ui, Icon::Duplicate, "Duplica tavola", "", "Duplica la tavola corrente con elementi e cavi", &p) {
                            actions.push(Action::DuplicatePage);
                            ui.close();
                        }
                        if icons::menu_action(ui, Icon::Delete, "Elimina tavola", "", "Elimina la tavola corrente", &p) {
                            actions.push(Action::DeletePage);
                            ui.close();
                        }
                        if icons::menu_action(ui, Icon::Left, "Sposta a sinistra", "", "Sposta la tavola corrente a sinistra", &p) {
                            actions.push(Action::MovePage(-1));
                            ui.close();
                        }
                        if icons::menu_action(ui, Icon::Right, "Sposta a destra", "", "Sposta la tavola corrente a destra", &p) {
                            actions.push(Action::MovePage(1));
                            ui.close();
                        }
                        ui.separator();
                        if icons::menu_action(ui, Icon::Settings, "Impostazioni tavola…", "", "Titolo, tipo di schema, formato, orientamento e revisione della tavola", &p) {
                            actions.push(Action::OpenPageSettings);
                            ui.close();
                        }
                        if icons::menu_action(ui, Icon::Project, "Impostazioni progetto…", "", "Dati del progetto e del cartiglio: committente, progettista, data, revisione", &p) {
                            actions.push(Action::OpenProjectSettings);
                            ui.close();
                        }
                        ui.separator();
                        if icons::menu_action(ui, Icon::Labels, "Genera legenda simboli", "", "Aggiunge una tavola con la legenda automatica dei simboli usati", &p) {
                            actions.push(Action::GenerateLegend);
                            ui.close();
                        }
                        if icons::menu_action(ui, Icon::Notes, "Genera distinta componenti", "", "Aggiunge una tavola con la distinta automatica dei componenti", &p) {
                            actions.push(Action::GenerateList);
                            ui.close();
                        }
                        ui.separator();
                        if icons::menu_action(ui, Icon::Validate, "Verifica progetto", "", "Controlla struttura, sigle duplicate, pin, SPD e buone pratiche CEI", &p) {
                            actions.push(Action::Validate);
                            ui.close();
                        }
                    });
                    ui.menu_button("Visualizza", |ui| {
                        let icon = if show_symbols { Icon::Check } else { Icon::Library };
                        if icons::menu_action(ui, icon, "Palette simboli", "", if show_symbols { "Nasconde la palette dei simboli CEI" } else { "Mostra la palette dei simboli CEI" }, &p) {
                            actions.push(Action::ToggleSymbols);
                            ui.close();
                        }
                        let icon = if show_properties { Icon::Check } else { Icon::Settings };
                        if icons::menu_action(ui, icon, "Pannello proprietà", "", if show_properties { "Nasconde il pannello delle proprietà" } else { "Mostra il pannello delle proprietà" }, &p) {
                            actions.push(Action::ToggleProperties);
                            ui.close();
                        }
                        ui.separator();
                        let icon = if show_grid { Icon::Check } else { Icon::Grid };
                        if icons::menu_action(ui, icon, "Griglia", "G", if show_grid { "Nasconde la griglia 10 mm" } else { "Mostra la griglia 10 mm" }, &p) {
                            actions.push(Action::ToggleGrid);
                            ui.close();
                        }
                        let icon = if show_labels { Icon::Check } else { Icon::Labels };
                        if icons::menu_action(ui, icon, "Etichette componenti", "", if show_labels { "Nasconde sigle e descrizioni dei componenti" } else { "Mostra sigle e descrizioni dei componenti" }, &p) {
                            actions.push(Action::ToggleLabels);
                            ui.close();
                        }
                        let icon = if show_notes { Icon::Check } else { Icon::Notes };
                        if icons::menu_action(ui, icon, "Note elementi", "", if show_notes { "Nasconde le note sotto i simboli" } else { "Mostra le note sotto i simboli" }, &p) {
                            actions.push(Action::ToggleNotes);
                            ui.close();
                        }
                        let icon = if show_title_block { Icon::Check } else { Icon::TitleBlock };
                        if icons::menu_action(ui, icon, "Cartiglio", "", if show_title_block { "Nasconde il cartiglio della tavola" } else { "Mostra il cartiglio della tavola" }, &p) {
                            actions.push(Action::ToggleTitleBlock);
                            ui.close();
                        }
                        let icon = if show_characteristics { Icon::Check } else { Icon::Notes };
                        if icons::menu_action(ui, icon, "Tabella caratteristiche nel cartiglio", "", if show_characteristics { "Nasconde la tabella caratteristiche della tavola" } else { "Mostra la tabella caratteristiche della tavola (modificabile cliccando le celle)" }, &p) {
                            actions.push(Action::ToggleCharacteristics);
                            ui.close();
                        }
                        let icon = if snap_enabled { Icon::Check } else { Icon::Snap };
                        if icons::menu_action(ui, icon, "Snap", "S", if snap_enabled { "Disattiva lo snap a pin, estremità cavi e griglia" } else { "Attiva lo snap a pin, estremità cavi e griglia 5 mm" }, &p) {
                            actions.push(Action::ToggleSnap);
                            ui.close();
                        }
                        let icon = if ortho_enabled { Icon::Check } else { Icon::Ortho };
                        if icons::menu_action(ui, icon, "Instradamento ortogonale", "O", if ortho_enabled { "Disattiva l'instradamento ortogonale dei cavi" } else { "Attiva l'instradamento ortogonale dei cavi" }, &p) {
                            actions.push(Action::ToggleOrtho);
                            ui.close();
                        }
                        ui.separator();
                        if icons::menu_action(ui, Icon::ZoomIn, "Zoom avanti", "+", "Aumenta lo zoom della tavola", &p) {
                            actions.push(Action::ZoomIn);
                            ui.close();
                        }
                        if icons::menu_action(ui, Icon::ZoomOut, "Zoom indietro", "-", "Diminuisce lo zoom della tavola", &p) {
                            actions.push(Action::ZoomOut);
                            ui.close();
                        }
                        if icons::menu_action(ui, Icon::Fit, "Adatta alla finestra", "F", "Adatta la tavola corrente alla finestra", &p) {
                            actions.push(Action::ZoomFit);
                            ui.close();
                        }
                        ui.separator();
                        if icons::menu_action(ui, Icon::Theme, if dark { "Tema chiaro" } else { "Tema scuro" }, "", "Cambia tra tema chiaro e scuro dell'interfaccia", &p) {
                            actions.push(Action::ToggleDark);
                            ui.close();
                        }
                    });
                    ui.menu_button("Strumenti", |ui| {
                        if icons::menu_action(ui, Icon::Calc, "Calcolo sezioni e corto circuito…", "", "Calcola Ib, sezione e PE, caduta di tensione, Icc presunta e verifiche CEI 64-8 / IEC 60909", &p) {
                            actions.push(Action::OpenCalc);
                            ui.close();
                        }
                        ui.separator();
                        if icons::menu_action(ui, Icon::Library, "Esporta catalogo simboli SVG…", "", "Esporta il catalogo completo di tutti i simboli in SVG", &p) {
                            actions.push(Action::ExportLibrary);
                            ui.close();
                        }
                        if icons::menu_action(ui, Icon::Validate, "Verifica progetto", "", "Controlla struttura, sigle duplicate, pin, SPD e buone pratiche CEI", &p) {
                            actions.push(Action::Validate);
                            ui.close();
                        }
                    });
                    ui.menu_button("Aiuto", |ui| {
                        if icons::menu_action(ui, Icon::Help, "Scorciatoie da tastiera", "F1", "Elenco completo delle scorciatoie e dei comandi", &p) {
                            actions.push(Action::OpenShortcuts);
                            ui.close();
                        }
                        if icons::menu_action(ui, Icon::Guide, "Guida CEI: schemi e simboli", "", "Come si costruiscono schemi unifilari e multifilari, norme e simboli", &p) {
                            actions.push(Action::OpenGuide);
                            ui.close();
                        }
                        if icons::menu_action(ui, Icon::About, "Informazioni su ElectCraft", "", "Versione, librerie craft e riferimenti normativi", &p) {
                            actions.push(Action::OpenAbout);
                            ui.close();
                        }
                    });
                });
            });
    }

    fn toolbar(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        let p = self.palette.clone();
        let select_active = matches!(self.tool, Tool::Select);
        let wire_active = matches!(self.tool, Tool::Wire);
        let text_active = matches!(self.tool, Tool::Text);
        let can_undo = !self.undo.is_empty();
        let can_redo = !self.redo.is_empty();
        egui::Panel::top("toolbar")
            .frame(
                egui::Frame::new()
                    .fill(p.chrome)
                    .inner_margin(egui::Margin::symmetric(6, 3)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if icons::icon_button(ui, Icon::New, "Nuovo", "Nuovo progetto (Ctrl+N) - crea un progetto vuoto", false, true, &p) {
                        actions.push(Action::NewProject);
                    }
                    if icons::icon_button(ui, Icon::Open, "Apri", "Apri progetto .ecsch (Ctrl+O)", false, true, &p) {
                        actions.push(Action::Open);
                    }
                    if icons::icon_button(ui, Icon::Save, "Salva", "Salva progetto .ecsch (Ctrl+S)", false, true, &p) {
                        actions.push(Action::Save);
                    }
                    if icons::icon_button(ui, Icon::SaveAs, "Salva con nome", "Salva con nome in un nuovo .ecsch (Ctrl+Shift+S)", false, true, &p) {
                        actions.push(Action::SaveAs);
                    }
                    ui.separator();
                    if icons::icon_button(ui, Icon::Select, "Seleziona", "Seleziona (V) - seleziona, sposta elementi e trascina le etichette", select_active, true, &p) {
                        actions.push(Action::SetTool(Tool::Select));
                    }
                    if icons::icon_button(ui, Icon::Wire, "Cavo", "Disegna cavo (W) - snap a pin, estremità e griglia; Shift+clic aggiunge waypoint", wire_active, true, &p) {
                        actions.push(Action::SetTool(Tool::Wire));
                    }
                    if icons::icon_button(ui, Icon::Text, "Testo", "Aggiungi testo (T) - clicca sulla tavola per inserire una nota", text_active, true, &p) {
                        actions.push(Action::SetTool(Tool::Text));
                    }
                    ui.separator();
                    if icons::icon_button(ui, Icon::Undo, "Annulla", "Annulla (Ctrl+Z)", false, can_undo, &p) {
                        actions.push(Action::Undo);
                    }
                    if icons::icon_button(ui, Icon::Redo, "Ripeti", "Ripeti (Ctrl+Y)", false, can_redo, &p) {
                        actions.push(Action::Redo);
                    }
                    if icons::icon_button(ui, Icon::Rotate, "Ruota", "Ruota di 90° l'elemento selezionato o il simbolo in inserimento (R)", false, match self.tool { Tool::Place(_) => true, _ => !self.selection.element_ids().is_empty() }, &p) {
                        actions.push(Action::Rotate);
                    }
                    if icons::icon_button(ui, Icon::Delete, "Elimina", "Elimina la selezione (Canc)", false, !self.selection.is_none(), &p) {
                        actions.push(Action::Delete);
                    }
                    ui.separator();
                    if icons::icon_button(ui, Icon::ZoomOut, "Zoom indietro", "Zoom indietro (-)", false, true, &p) {
                        actions.push(Action::ZoomOut);
                    }
                    ui.label(format!("{:.0}%", self.view.scale / 2.5 * 100.0));
                    if icons::icon_button(ui, Icon::ZoomIn, "Zoom avanti", "Zoom avanti (+)", false, true, &p) {
                        actions.push(Action::ZoomIn);
                    }
                    if icons::icon_button(ui, Icon::Fit, "Adatta", "Adatta la tavola alla finestra (F / Ctrl+0)", false, true, &p) {
                        actions.push(Action::ZoomFit);
                    }
                    ui.separator();
                    if icons::icon_button(ui, Icon::Snap, "Snap", "Snap (S) - aggancio a pin, estremità cavi e griglia 5 mm", self.snap_enabled, true, &p) {
                        actions.push(Action::ToggleSnap);
                    }
                    if icons::icon_button(ui, Icon::Ortho, "Ortho", "Instradamento ortogonale (O) - cavi a 90°", self.ortho_enabled, true, &p) {
                        actions.push(Action::ToggleOrtho);
                    }
                    if icons::icon_button(ui, Icon::Grid, "Griglia", "Mostra/nascondi griglia 10 mm (G)", self.show_grid, true, &p) {
                        actions.push(Action::ToggleGrid);
                    }
                    if icons::icon_button(ui, Icon::Labels, "Etichette", "Mostra/nascondi sigle e descrizioni dei componenti", self.show_labels, true, &p) {
                        actions.push(Action::ToggleLabels);
                    }
                    ui.separator();
                    if icons::icon_button(ui, Icon::Library, "Simboli", "Mostra/nascondi la palette dei simboli CEI", self.show_symbols, true, &p) {
                        actions.push(Action::ToggleSymbols);
                    }
                    if icons::icon_button(ui, Icon::Settings, "Proprietà", "Mostra/nascondi il pannello Proprietà", self.show_properties, true, &p) {
                        actions.push(Action::ToggleProperties);
                    }
                    ui.separator();
                    if icons::icon_button(ui, Icon::Validate, "Verifica", "Verifica progetto - struttura, sigle, pin, SPD e buone pratiche CEI", false, true, &p) {
                        actions.push(Action::Validate);
                    }
                    if icons::icon_button(ui, Icon::Calc, "Calcolo", "Calcolo sezioni e corrente di corto presunta (CEI 64-8 / IEC 60909)", false, true, &p) {
                        actions.push(Action::OpenCalc);
                    }
                    if icons::icon_button(ui, Icon::Svg, "SVG", "Esporta la tavola corrente in SVG", false, true, &p) {
                        actions.push(Action::ExportSvgPage);
                    }
                    if icons::icon_button(ui, Icon::Pdf, "PDF", "Esporta tutto il progetto in PDF vettoriale multi-pagina", false, true, &p) {
                        actions.push(Action::ExportPdfProject);
                    }
                    if icons::icon_button(ui, Icon::Dxf, "DXF", "Esporta tutto il progetto in DXF R12", false, true, &p) {
                        actions.push(Action::ExportDxfProject);
                    }
                    if icons::icon_button(ui, Icon::Print, "Stampa", "Stampa il progetto o la tavola corrente (Ctrl+P)", false, true, &p) {
                        actions.push(Action::OpenPrint);
                    }
                });
            });
    }

    fn sheet_tabs(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        let p = self.palette.clone();
        egui::Panel::top("sheet_tabs")
            .frame(
                egui::Frame::new()
                    .fill(p.panel)
                    .inner_margin(egui::Margin::symmetric(6, 3)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Tavole:").strong());
                    egui::ScrollArea::horizontal()
                        .id_salt("sheet_tabs_scroll")
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                for i in 0..self.project.pages.len() {
                                    let page = &self.project.pages[i];
                                    let title = if page.title.chars().count() > 26 {
                                        let mut s: String = page.title.chars().take(25).collect();
                                        s.push('…');
                                        s
                                    } else {
                                        page.title.clone()
                                    };
                                    let label = format!("{} · {}", i + 1, title);
                                    let resp = ui
                                        .selectable_label(i == self.current_page, label)
                                        .on_hover_text(format!(
                                            "{} — {} · {} · {}×{} mm",
                                            page.kind.label_it(),
                                            page.description,
                                            page.paper.label(),
                                            page.dimensions_mm().0,
                                            page.dimensions_mm().1
                                        ));
                                    if resp.clicked() && i != self.current_page {
                                        actions.push(Action::GotoPage(i));
                                    }
                                }
                            });
                        });
                    ui.separator();
                    if icons::icon_button(ui, Icon::Page, "Nuova tavola", "Aggiungi una nuova tavola unifilare al progetto", false, true, &p) {
                        actions.push(Action::AddPage(PageKind::Unifilare));
                    }
                    if icons::icon_button(ui, Icon::Duplicate, "Duplica tavola", "Duplica la tavola corrente con elementi e cavi", false, true, &p) {
                        actions.push(Action::DuplicatePage);
                    }
                    let can_delete = self.project.pages.len() > 1;
                    if icons::icon_button(ui, Icon::Delete, "Elimina tavola", "Elimina la tavola corrente (il progetto deve mantenere almeno una tavola)", false, can_delete, &p) {
                        actions.push(Action::DeletePage);
                    }
                    if icons::icon_button(ui, Icon::Left, "Sposta a sinistra", "Sposta la tavola corrente a sinistra", false, self.current_page > 0, &p) {
                        actions.push(Action::MovePage(-1));
                    }
                    if icons::icon_button(ui, Icon::Right, "Sposta a destra", "Sposta la tavola corrente a destra", false, self.current_page + 1 < self.project.pages.len(), &p) {
                        actions.push(Action::MovePage(1));
                    }
                });
            });
    }

    fn status_bar(&mut self, ui: &mut egui::Ui) {
        let p = self.palette.clone();
        egui::Panel::bottom("status_bar")
            .frame(
                egui::Frame::new()
                    .fill(p.chrome)
                    .inner_margin(egui::Margin::symmetric(8, 3)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(self.status.clone()).size(12.0));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let page_info = if let Some(page) = self.page() {
                            let (w, h) = page.dimensions_mm();
                            format!(
                                "Tav. {}/{} · {} · {:.0}×{:.0} mm{}",
                                self.current_page + 1,
                                self.project.pages.len(),
                                page.paper.label(),
                                w,
                                h,
                                if self.dirty { " · * non salvato" } else { "" }
                            )
                        } else {
                            String::new()
                        };
                        ui.label(RichText::new(page_info).size(11.0).color(p.muted));
                        if let Some(pt) = self.last_pointer_world {
                            ui.separator();
                            ui.label(
                                RichText::new(format!("x {:.1} · y {:.1} mm", pt[0], pt[1]))
                                    .size(11.0)
                                    .color(p.muted),
                            );
                        }
                        if let Some(snap) = &self.hover_snap {
                            ui.separator();
                            let text = match &snap.kind {
                                SnapKind::Pin { tag, name, .. } => format!("Snap pin {tag}·{name}"),
                                SnapKind::Endpoint => "Snap estremità cavo".to_string(),
                                SnapKind::Wire => "Snap cavo (griglia)".to_string(),
                                SnapKind::Grid => "Snap griglia".to_string(),
                                SnapKind::Free => String::new(),
                            };
                            if !text.is_empty() {
                                ui.label(RichText::new(text).size(11.0).color(p.accent));
                            }
                        }
                        ui.separator();
                        ui.label(
                            RichText::new(format!("Zoom {:.0}%", self.view.scale / 2.5 * 100.0))
                                .size(11.0)
                                .color(p.muted),
                        );
                        ui.separator();
                        ui.label(RichText::new(self.tool.label()).size(11.0).color(p.muted));
                    });
                });
            });
    }

    fn palette_panel(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        let p = self.palette.clone();
        let mut clicked: Option<String> = None;
        egui::Panel::left("symbol_palette")
            .resizable(true)
            .default_size(292.0)
            .min_size(220.0)
            .frame(
                egui::Frame::new()
                    .fill(p.panel)
                    .inner_margin(egui::Margin::symmetric(8, 6)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.heading("Simboli CEI");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(format!("{} simboli", symbols::symbols().len())).small().color(p.muted));
                    });
                });
                ui.add(
                    egui::TextEdit::singleline(&mut self.palette_search)
                        .hint_text("Cerca (es. magnetotermico, PV, batteria…)")
                        .desired_width(f32::INFINITY),
                );
                ui.horizontal(|ui| {
                    ui.label("Categoria:");
                    egui::ComboBox::from_id_salt("palette_category")
                        .selected_text(
                            self.palette_category
                                .map(|c| c.label_it())
                                .unwrap_or("Tutte le categorie"),
                        )
                        .width(190.0)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.palette_category, None, "Tutte le categorie");
                            for cat in Category::ALL {
                                ui.selectable_value(&mut self.palette_category, Some(cat), cat.label_it());
                            }
                        });
                });
                ui.separator();
                let query = self.palette_search.trim().to_lowercase();
                let mut any = false;
                egui::ScrollArea::vertical()
                    .id_salt("palette_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for cat in Category::ALL {
                            if let Some(filter) = self.palette_category {
                                if filter != cat {
                                    continue;
                                }
                            }
                            let defs: Vec<_> = symbols::symbols_in_category(cat)
                                .into_iter()
                                .filter(|d| {
                                    query.is_empty()
                                        || d.id.to_lowercase().contains(&query)
                                        || d.name.to_lowercase().contains(&query)
                                        || d.keywords.to_lowercase().contains(&query)
                                        || d.cei.to_lowercase().contains(&query)
                                })
                                .collect();
                            if defs.is_empty() {
                                continue;
                            }
                            any = true;
                            let header = format!("{} ({})", cat.label_it(), defs.len());
                            egui::CollapsingHeader::new(RichText::new(header).strong())
                                .id_salt(format!("cat-{}", cat.label_it()))
                                .default_open(true)
                                .show(ui, |ui| {
                                    let width = ((ui.available_width() - 14.0) / 2.0).max(112.0);
                                    let mut iter = defs.iter().peekable();
                                    while iter.peek().is_some() {
                                        ui.horizontal(|ui| {
                                            for _ in 0..2 {
                                                if let Some(def) = iter.next() {
                                                    let active = matches!(&self.tool, Tool::Place(id) if id == def.id);
                                                    let resp = palette_card(ui, def, width, active, &p, self.page_mode());
                                                    if resp.clicked() {
                                                        clicked = Some(def.id.to_string());
                                                    }
                                                }
                                            }
                                        });
                                    }
                                });
                        }
                        if !any {
                            ui.add_space(12.0);
                            ui.label(RichText::new("Nessun simbolo trovato con questo filtro.").color(p.muted));
                        }
                    });
            });
        if let Some(id) = clicked {
            actions.push(Action::SetTool(Tool::Place(id)));
        }
    }

    fn properties_panel(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        let p = self.palette.clone();
        let ctx = ui.ctx().clone();
        egui::Panel::right("properties_panel")
            .resizable(true)
            .default_size(320.0)
            .min_size(250.0)
            .frame(
                egui::Frame::new()
                    .fill(p.panel)
                    .inner_margin(egui::Margin::symmetric(8, 6)),
            )
            .show(ui, |ui| {
                ui.heading("Proprietà");
                egui::ScrollArea::vertical()
                    .id_salt("properties_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        // Project metadata
                        let mut proj = self.project.clone();
                        let mut proj_changed = false;
                        egui::CollapsingHeader::new("Progetto e cartiglio")
                            .default_open(false)
                            .show(ui, |ui| {
                                egui::Grid::new("proj_grid")
                                    .num_columns(2)
                                    .spacing([8.0, 4.0])
                                    .show(ui, |ui| {
                                        ui.label("Titolo");
                                        if ui.text_edit_singleline(&mut proj.title).changed() {
                                            proj_changed = true;
                                        }
                                        ui.end_row();
                                        ui.label("Committente");
                                        if ui.text_edit_singleline(&mut proj.client).changed() {
                                            proj_changed = true;
                                        }
                                        ui.end_row();
                                        ui.label("Progettista");
                                        if ui.text_edit_singleline(&mut proj.designer).changed() {
                                            proj_changed = true;
                                        }
                                        ui.end_row();
                                        ui.label("Luogo");
                                        if ui.text_edit_singleline(&mut proj.location).changed() {
                                            proj_changed = true;
                                        }
                                        ui.end_row();
                                        ui.label("Data");
                                        if ui.text_edit_singleline(&mut proj.date).changed() {
                                            proj_changed = true;
                                        }
                                        ui.end_row();
                                        ui.label("Revisione");
                                        if ui.text_edit_singleline(&mut proj.revision).changed() {
                                            proj_changed = true;
                                        }
                                        ui.end_row();
                                        ui.label("Descrizione");
                                        if ui
                                            .add(egui::TextEdit::multiline(&mut proj.description).desired_rows(2))
                                            .changed()
                                        {
                                            proj_changed = true;
                                        }
                                        ui.end_row();
                                    });
                                if ui.button("Impostazioni progetto…").clicked() {
                                    actions.push(Action::OpenProjectSettings);
                                }
                            });
                        if proj_changed {
                            self.apply_project_edit(proj, &ctx);
                        }

                        // Current page
                        if let Some(page) = self.page().cloned() {
                            let mut new_page = page.clone();
                            let mut page_changed = false;
                            let header = format!(
                                "Tavola {} · {}",
                                self.current_page + 1,
                                page.kind.short_label()
                            );
                            egui::CollapsingHeader::new(header)
                                .default_open(true)
                                .show(ui, |ui| {
                                    egui::Grid::new("page_grid")
                                        .num_columns(2)
                                        .spacing([8.0, 4.0])
                                        .show(ui, |ui| {
                                            ui.label("Titolo");
                                            if ui.text_edit_singleline(&mut new_page.title).changed() {
                                                page_changed = true;
                                            }
                                            ui.end_row();
                                            ui.label("Tipo");
                                            egui::ComboBox::from_id_salt("page_kind_combo")
                                                .selected_text(new_page.kind.label_it())
                                                .show_ui(ui, |ui| {
                                                    for kind in PageKind::ALL {
                                                        if ui
                                                            .selectable_value(&mut new_page.kind, kind, kind.label_it())
                                                            .changed()
                                                        {
                                                            page_changed = true;
                                                        }
                                                    }
                                                });
                                            ui.end_row();
                                            ui.label("Formato");
                                            egui::ComboBox::from_id_salt("page_paper_combo")
                                                .selected_text(new_page.paper.label())
                                                .show_ui(ui, |ui| {
                                                    for paper in PaperSize::ALL {
                                                        if ui
                                                            .selectable_value(&mut new_page.paper, paper, paper.label())
                                                            .changed()
                                                        {
                                                            page_changed = true;
                                                        }
                                                    }
                                                });
                                            ui.end_row();
                                            ui.label("Orientamento");
                                            ui.horizontal(|ui| {
                                                if ui
                                                    .selectable_label(new_page.landscape, "Orizzontale")
                                                    .clicked()
                                                    && !new_page.landscape
                                                {
                                                    new_page.landscape = true;
                                                    page_changed = true;
                                                }
                                                if ui
                                                    .selectable_label(!new_page.landscape, "Verticale")
                                                    .clicked()
                                                    && new_page.landscape
                                                {
                                                    new_page.landscape = false;
                                                    page_changed = true;
                                                }
                                            });
                                            ui.end_row();
                                            ui.label("Revisione");
                                            if ui.text_edit_singleline(&mut new_page.revision).changed() {
                                                page_changed = true;
                                            }
                                            ui.end_row();
                                            ui.label("Descrizione");
                                            if ui
                                                .add(
                                                    egui::TextEdit::multiline(&mut new_page.description)
                                                        .desired_rows(2),
                                                )
                                                .changed()
                                            {
                                                page_changed = true;
                                            }
                                            ui.end_row();
                                        });
                                    if ui
                                        .checkbox(
                                            &mut new_page.show_characteristics,
                                            "Tabella caratteristiche nel cartiglio (opzionale)",
                                        )
                                        .on_hover_text("Tabella per circuito con caratteristiche in italiano; clicca una cella sulla tavola per modificarla direttamente")
                                        .changed()
                                    {
                                        page_changed = true;
                                    }
                                    let (w, h) = new_page.dimensions_mm();
                                    ui.label(
                                        RichText::new(format!(
                                            "Dimensioni: {:.0} × {:.0} mm · {}",
                                            w,
                                            h,
                                            new_page.kind.cei_ref()
                                        ))
                                        .small()
                                        .color(p.muted),
                                    );
                                    ui.label(
                                        RichText::new(if new_page.mode() == DrawMode::MultiLine {
                                            "Disegno multifilare: conduttori e poli separati"
                                        } else {
                                            "Disegno unifilare: una linea per circuito"
                                        })
                                        .small()
                                        .color(p.muted),
                                    );
                                    if new_page.kind.is_generated() {
                                        ui.label(
                                            RichText::new("Tavola generata automaticamente (legenda o distinta): il contenuto viene calcolato dal progetto.")
                                                .small()
                                                .color(p.accent),
                                        );
                                    }
                                });
                            if page_changed {
                                self.apply_page_edit(new_page, &ctx);
                            }
                        }
                        ui.separator();

                        // Selection
                        ui.label(RichText::new("Selezione").strong());
                        match self.selection.clone() {
                            Selection::Elements(ids) if ids.len() == 1 => {
                                let id = ids[0];
                                if let Some(el) = self
                                    .page()
                                    .and_then(|page| page.elements.iter().find(|e| e.id == id))
                                    .cloned()
                                {
                                    let mut new_el = el.clone();
                                    let mut changed = false;
                                    let def = symbols::symbol(&el.symbol);
                                    let title = format!(
                                        "{} · {}",
                                        if el.tag.trim().is_empty() { "senza sigla" } else { el.tag.trim() },
                                        def.map(|d| d.name).unwrap_or(el.symbol.as_str())
                                    );
                                    ui.label(RichText::new(title).strong());
                                    if let Some(d) = def {
                                        ui.label(
                                            RichText::new(format!("id: {} · {} · {}", d.id, d.cei, d.category.label_it()))
                                                .small()
                                                .color(p.muted),
                                        );
                                    }
                                    if !el.notes.trim().is_empty() {
                                        ui.label(RichText::new(&el.notes).small().color(p.muted));
                                    }
                                    egui::Grid::new("element_grid")
                                        .num_columns(2)
                                        .spacing([8.0, 4.0])
                                        .show(ui, |ui| {
                                            ui.label("Sigla");
                                            if ui.text_edit_singleline(&mut new_el.tag).changed() {
                                                changed = true;
                                            }
                                            ui.end_row();
                                            ui.label("Descrizione");
                                            if ui
                                                .add(
                                                    egui::TextEdit::multiline(&mut new_el.label)
                                                        .desired_rows(2)
                                                        .desired_width(190.0),
                                                )
                                                .on_hover_text("Caratteristiche visibili accanto al simbolo, es. C16 2P 30 mA tipo A. Trascinala sulla tavola per spostarla indipendentemente.")
                                                .changed()
                                            {
                                                changed = true;
                                            }
                                            ui.end_row();
                                            ui.label("Etichetta");
                                            ui.horizontal(|ui| {
                                                if new_el.label_offset.is_some() {
                                                    ui.label(RichText::new("posizione manuale").small().color(p.accent));
                                                    if ui
                                                        .small_button("Ripristina auto")
                                                        .on_hover_text("Riporta la descrizione sul lato del simbolo (posizione automatica)")
                                                        .clicked()
                                                    {
                                                        new_el.label_offset = None;
                                                        changed = true;
                                                    }
                                                } else {
                                                    ui.label(RichText::new("automatica (di lato al simbolo)").small().color(p.muted));
                                                }
                                            });
                                            ui.end_row();
                                            ui.label("Note");
                                            if ui
                                                .add(egui::TextEdit::multiline(&mut new_el.notes).desired_rows(2))
                                                .changed()
                                            {
                                                changed = true;
                                            }
                                            ui.end_row();
                                            ui.label("Rotazione");
                                            ui.horizontal(|ui| {
                                                egui::ComboBox::from_id_salt(("rot", id))
                                                    .selected_text(format!("{:.0}°", new_el.rotation))
                                                    .show_ui(ui, |ui| {
                                                        for r in [0.0f32, 90.0, 180.0, 270.0] {
                                                            if ui
                                                                .selectable_value(&mut new_el.rotation, r, format!("{r:.0}°"))
                                                                .changed()
                                                            {
                                                                changed = true;
                                                            }
                                                        }
                                                    });
                                                if ui.button("Ruota 90°").clicked() {
                                                    new_el.rotation = (new_el.rotation + 90.0) % 360.0;
                                                    changed = true;
                                                }
                                            });
                                            ui.end_row();
                                            ui.label("Posizione X/Y");
                                            ui.horizontal(|ui| {
                                                if ui.add(egui::DragValue::new(&mut new_el.x).speed(0.5).suffix(" mm")).changed() {
                                                    changed = true;
                                                }
                                                if ui.add(egui::DragValue::new(&mut new_el.y).speed(0.5).suffix(" mm")).changed() {
                                                    changed = true;
                                                }
                                            });
                                            ui.end_row();
                                            ui.label("Scala X/Y");
                                            ui.horizontal(|ui| {
                                                if ui
                                                    .add(egui::DragValue::new(&mut new_el.scale_x).speed(0.02).range(0.2..=20.0))
                                                    .changed()
                                                {
                                                    changed = true;
                                                }
                                                if ui
                                                    .add(egui::DragValue::new(&mut new_el.scale_y).speed(0.02).range(0.2..=20.0))
                                                    .changed()
                                                {
                                                    changed = true;
                                                }
                                            });
                                            ui.end_row();
                                        });
                                    // Extra technical fields
                                    ui.add_space(4.0);
                                    ui.label(RichText::new("Dati tecnici").strong());
                                    let keys: Vec<String> = new_el.fields.keys().cloned().collect();
                                    let mut remove_keys = Vec::new();
                                    egui::Grid::new("fields_grid")
                                        .num_columns(3)
                                        .spacing([4.0, 3.0])
                                        .show(ui, |ui| {
                                            for key in keys {
                                                let Some(value) = new_el.fields.get_mut(&key) else { continue };
                                                ui.label(RichText::new(&key).small());
                                                if ui
                                                    .add(egui::TextEdit::singleline(value).desired_width(120.0))
                                                    .changed()
                                                {
                                                    changed = true;
                                                }
                                                if ui.small_button("x").on_hover_text("Rimuovi dato").clicked() {
                                                    remove_keys.push(key.clone());
                                                }
                                                ui.end_row();
                                            }
                                        });
                                    for key in remove_keys {
                                        new_el.fields.remove(&key);
                                        changed = true;
                                    }
                                    ui.horizontal(|ui| {
                                        ui.add(
                                            egui::TextEdit::singleline(&mut self.new_field_key)
                                                .hint_text("campo (es. In)")
                                                .desired_width(90.0),
                                        );
                                        ui.add(
                                            egui::TextEdit::singleline(&mut self.new_field_value)
                                                .hint_text("valore (es. 32 A)")
                                                .desired_width(105.0),
                                        );
                                        if ui.button("+").on_hover_text("Aggiungi dato tecnico").clicked()
                                            && !self.new_field_key.trim().is_empty()
                                        {
                                            new_el.fields.insert(
                                                self.new_field_key.trim().to_string(),
                                                self.new_field_value.trim().to_string(),
                                            );
                                            self.new_field_key.clear();
                                            self.new_field_value.clear();
                                            changed = true;
                                        }
                                    });
                                    ui.add_space(4.0);
                                    egui::CollapsingHeader::new("Caratteristiche circuito (cartiglio)")
                                        .default_open(false)
                                        .show(ui, |ui| {
                                            egui::Grid::new("circuit_props_grid")
                                                .num_columns(2)
                                                .spacing([6.0, 3.0])
                                                .show(ui, |ui| {
                                                    for row in TABLE_ROWS.iter() {
                                                        if row.field == CharField::Tag {
                                                            continue;
                                                        }
                                                        if row.field == CharField::PdiCurva {
                                                            let mut pdi = new_el
                                                                .fields
                                                                .iter()
                                                                .find(|(k, _)| k.eq_ignore_ascii_case("P.d.I."))
                                                                .map(|(_, v)| v.clone())
                                                                .unwrap_or_default();
                                                            let mut curva = new_el
                                                                .fields
                                                                .iter()
                                                                .find(|(k, _)| k.eq_ignore_ascii_case("Curva"))
                                                                .map(|(_, v)| v.clone())
                                                                .unwrap_or_default();
                                                            ui.label(RichText::new(row.field.label_it()).small());
                                                            ui.horizontal(|ui| {
                                                                if ui
                                                                    .add(
                                                                        egui::TextEdit::singleline(&mut pdi)
                                                                            .hint_text("P.d.I. [kA]")
                                                                            .desired_width(78.0),
                                                                    )
                                                                    .changed()
                                                                {
                                                                    set_field_value(&mut new_el.fields, "P.d.I.", &pdi);
                                                                    changed = true;
                                                                }
                                                                ui.label("/");
                                                                if ui
                                                                    .add(
                                                                        egui::TextEdit::singleline(&mut curva)
                                                                            .hint_text("es. C")
                                                                            .desired_width(78.0),
                                                                    )
                                                                    .changed()
                                                                {
                                                                    set_field_value(&mut new_el.fields, "Curva", &curva);
                                                                    changed = true;
                                                                }
                                                            });
                                                            ui.end_row();
                                                            continue;
                                                        }
                                                        let key_opt = match row.field {
                                                            CharField::Label => Some("Descrizione"),
                                                            _ => row.field.field_key(),
                                                        };
                                                        let Some(key) = key_opt else { continue };
                                                        let mut val = new_el
                                                            .fields
                                                            .iter()
                                                            .find(|(k, _)| k.eq_ignore_ascii_case(key))
                                                            .map(|(_, v)| v.clone())
                                                            .unwrap_or_default();
                                                        ui.label(RichText::new(row.field.label_it()).small());
                                                        if ui
                                                            .add(egui::TextEdit::singleline(&mut val).desired_width(170.0))
                                                            .on_hover_text("Valore mostrato nella tabella caratteristiche del cartiglio; lascia vuoto per il valore automatico")
                                                            .changed()
                                                        {
                                                            set_field_value(&mut new_el.fields, key, &val);
                                                            changed = true;
                                                        }
                                                        ui.end_row();
                                                    }
                                                });
                                        });
                                    let element_differs = new_el.tag != el.tag
                                        || new_el.label != el.label
                                        || new_el.notes != el.notes
                                        || new_el.rotation != el.rotation
                                        || new_el.x != el.x
                                        || new_el.y != el.y
                                        || new_el.scale_x != el.scale_x
                                        || new_el.scale_y != el.scale_y
                                        || new_el.label_offset != el.label_offset
                                        || new_el.fields != el.fields;
                                    if changed && element_differs {
                                        self.apply_element_edit(new_el, &ctx);
                                    }
                                    ui.add_space(4.0);
                                    ui.horizontal(|ui| {
                                        if ui.button("Duplica").clicked() {
                                            actions.push(Action::Duplicate);
                                        }
                                        if ui.button("Elimina").clicked() {
                                            actions.push(Action::Delete);
                                        }
                                    });
                                }
                            }
                            Selection::Elements(ids) => {
                                let selected: Vec<&Element> = self
                                    .page()
                                    .map(|page| {
                                        page.elements
                                            .iter()
                                            .filter(|e| ids.contains(&e.id))
                                            .collect()
                                    })
                                    .unwrap_or_default();
                                ui.label(RichText::new(format!("{} elementi selezionati", selected.len())).strong());
                                ui.label(
                                    RichText::new("Trascina uno degli elementi selezionati per spostarli insieme mantenendo le distanze; Ctrl+clic aggiunge o toglie elementi; trascina sul vuoto per una selezione rettangolare.")
                                        .small()
                                        .color(p.muted),
                                );
                                egui::ScrollArea::vertical()
                                    .max_height(160.0)
                                    .id_salt("multi_selection_list")
                                    .show(ui, |ui| {
                                        for el in &selected {
                                            let name = symbols::symbol(&el.symbol)
                                                .map(|d| d.name)
                                                .unwrap_or(el.symbol.as_str());
                                            ui.label(
                                                RichText::new(format!(
                                                    "{} · {}",
                                                    if el.tag.trim().is_empty() { "senza sigla" } else { el.tag.trim() },
                                                    name
                                                ))
                                                .small(),
                                            );
                                        }
                                    });
                                ui.add_space(4.0);
                                ui.horizontal(|ui| {
                                    if ui.button("Duplica").on_hover_text("Duplica gli elementi selezionati").clicked() {
                                        actions.push(Action::Duplicate);
                                    }
                                    if ui.button("Ruota 90°").on_hover_text("Ruota gli elementi selezionati").clicked() {
                                        actions.push(Action::Rotate);
                                    }
                                    if ui.button("Elimina").on_hover_text("Elimina gli elementi selezionati").clicked() {
                                        actions.push(Action::Delete);
                                    }
                                });
                            }
                            Selection::Wire(id) => {
                                if let Some(wire) = self
                                    .page()
                                    .and_then(|page| page.wires.iter().find(|w| w.id == id))
                                    .cloned()
                                {
                                    let mut new_wire = wire.clone();
                                    let mut changed = false;
                                    ui.label(RichText::new(format!("Cavo #{}", wire.id)).strong());
                                    let from_desc = describe_endpoint(self.page(), &wire.from);
                                    let to_desc = describe_endpoint(self.page(), &wire.to);
                                    ui.label(
                                        RichText::new(format!("{from_desc} -> {to_desc}"))
                                            .small()
                                            .color(p.muted),
                                    );
                                    egui::Grid::new("wire_grid")
                                        .num_columns(2)
                                        .spacing([8.0, 4.0])
                                        .show(ui, |ui| {
                                            ui.label("Tipo");
                                            egui::ComboBox::from_id_salt("wire_kind_combo")
                                                .selected_text(new_wire.kind.label_it())
                                                .show_ui(ui, |ui| {
                                                    for kind in WireKind::ALL {
                                                        if ui
                                                            .selectable_value(&mut new_wire.kind, kind, kind.label_it())
                                                            .changed()
                                                        {
                                                            changed = true;
                                                        }
                                                    }
                                                });
                                            ui.end_row();
                                            ui.label("Conduttori");
                                            if ui
                                                .add(
                                                    egui::DragValue::new(&mut new_wire.conductors)
                                                        .range(1..=16),
                                                )
                                                .changed()
                                            {
                                                changed = true;
                                            }
                                            ui.end_row();
                                            ui.label("Sezione / cavo");
                                            if ui
                                                .add(
                                                    egui::TextEdit::singleline(&mut new_wire.sections)
                                                        .hint_text("es. 3G2.5 o 2x6 mm2")
                                                        .desired_width(170.0),
                                                )
                                                .changed()
                                            {
                                                changed = true;
                                            }
                                            ui.end_row();
                                            ui.label("Circuito");
                                            if ui
                                                .add(
                                                    egui::TextEdit::singleline(&mut new_wire.label)
                                                        .hint_text("es. Luci camere")
                                                        .desired_width(170.0),
                                                )
                                                .changed()
                                            {
                                                changed = true;
                                            }
                                            ui.end_row();
                                            ui.label("Fasi / conduttori");
                                            let mut phases_text = new_wire.phases.join(", ");
                                            if ui
                                                .add(
                                                    egui::TextEdit::singleline(&mut phases_text)
                                                        .hint_text("L1, L2, L3, N, PE")
                                                        .desired_width(170.0),
                                                )
                                                .changed()
                                            {
                                                new_wire.phases = phases_text
                                                    .split(',')
                                                    .map(|s| s.trim().to_string())
                                                    .filter(|s| !s.is_empty())
                                                    .collect();
                                                changed = true;
                                            }
                                            ui.end_row();
                                        });
                                    ui.label(
                                        RichText::new(format!(
                                            "Waypoint: {} · il cavo segue automaticamente gli elementi quando li sposti",
                                            wire.waypoints.len()
                                        ))
                                        .small()
                                        .color(p.muted),
                                    );
                                    if ui.button("Svuota waypoint (instradamento diretto)").clicked() {
                                        new_wire.waypoints.clear();
                                        changed = true;
                                    }
                                    if changed {
                                        self.apply_wire_edit(new_wire, &ctx);
                                    }
                                    ui.add_space(4.0);
                                    if ui.button("Elimina cavo").clicked() {
                                        actions.push(Action::Delete);
                                    }
                                }
                            }
                            Selection::Text(id) => {
                                if let Some(note) = self
                                    .page()
                                    .and_then(|page| page.texts.iter().find(|t| t.id == id))
                                    .cloned()
                                {
                                    let mut new_note = note.clone();
                                    let mut changed = false;
                                    ui.label(RichText::new(format!("Testo #{}", note.id)).strong());
                                    if ui
                                        .add(
                                            egui::TextEdit::multiline(&mut new_note.text)
                                                .desired_rows(3)
                                                .desired_width(240.0),
                                        )
                                        .changed()
                                    {
                                        changed = true;
                                    }
                                    egui::Grid::new("text_grid")
                                        .num_columns(2)
                                        .spacing([8.0, 4.0])
                                        .show(ui, |ui| {
                                            ui.label("Dimensione");
                                            if ui
                                                .add(egui::DragValue::new(&mut new_note.size).range(1.2..=14.0).speed(0.1).suffix(" mm"))
                                                .changed()
                                            {
                                                changed = true;
                                            }
                                            ui.end_row();
                                            ui.label("Grassetto");
                                            if ui.checkbox(&mut new_note.bold, "").changed() {
                                                changed = true;
                                            }
                                            ui.end_row();
                                            ui.label("Posizione X/Y");
                                            ui.horizontal(|ui| {
                                                if ui.add(egui::DragValue::new(&mut new_note.x).speed(0.5)).changed() {
                                                    changed = true;
                                                }
                                                if ui.add(egui::DragValue::new(&mut new_note.y).speed(0.5)).changed() {
                                                    changed = true;
                                                }
                                            });
                                            ui.end_row();
                                        });
                                    if changed {
                                        self.apply_text_edit(new_note, &ctx);
                                    }
                                    ui.add_space(4.0);
                                    if ui.button("Elimina testo").clicked() {
                                        actions.push(Action::Delete);
                                    }
                                }
                            }
                            Selection::None => {
                                ui.label(
                                    RichText::new(
                                        "Nessun elemento selezionato.\n\n• Clicca un simbolo nella palette e poi sulla tavola per inserirlo.\n• Trascina sul vuoto per selezionare con un rettangolo; Ctrl+clic aggiunge o toglie elementi dalla selezione.\n• Trascina un elemento (o uno dei selezionati) per spostare l'intero gruppo: i cavi collegati ai pin seguono automaticamente.\n• Trascina l'etichetta di un componente (es. C16 2P) per spostarla da sola; in Proprietà puoi ripristinare la posizione automatica di lato.\n• Con lo strumento Cavo clicca un pin o un punto: lo snap aggancia pin, estremità e griglia; Shift+clic aggiunge un waypoint.",
                                    )
                                    .small()
                                    .color(p.muted),
                                );
                                ui.add_space(6.0);
                                ui.label(RichText::new(format!("Tavole del progetto: {}", self.project.pages.len())).small());
                                ui.label(
                                    RichText::new("Usa le schede in alto per cambiare tavola, aggiungerne o riordinarle.")
                                        .small()
                                        .color(p.muted),
                                );
                            }
                        }
                    });
            });
    }
}

fn describe_endpoint(page: Option<&Page>, ep: &Endpoint) -> String {
    match ep {
        Endpoint::Point { x, y } => format!("punto ({x:.1}, {y:.1})"),
        Endpoint::Pin { element, pin } => {
            if let Some(page) = page {
                if let Some(el) = page.elements.iter().find(|e| e.id == *element) {
                    let def = symbols::symbol(&el.symbol);
                    let name = def
                        .and_then(|d| d.pins(page.mode()).get(*pin))
                        .map(|p| p.name)
                        .unwrap_or("?");
                    return format!("{} · pin {}", if el.tag.is_empty() { &el.symbol } else { &el.tag }, name);
                }
            }
            format!("elemento {element} · pin {pin}")
        }
    }
}

fn palette_card(
    ui: &mut egui::Ui,
    def: &symbols::SymbolDef,
    width: f32,
    active: bool,
    palette: &Palette,
    mode: DrawMode,
) -> egui::Response {
    let height = 96.0;
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), egui::Sense::click());
    let response = response.on_hover_text(format!(
        "{}\nid: {}\n{}\nRiferimento: {}\nParole chiave: {}",
        def.name, def.id, def.cei, def.cei, def.keywords
    ));
    let hovered = response.hovered();
    let painter = ui.painter();
    let bg = if active {
        palette.accent_soft
    } else if hovered {
        palette.hover
    } else {
        palette.raised
    };
    painter.rect_filled(rect, 5.0, bg);
    painter.rect_stroke(
        rect,
        5.0,
        egui::Stroke::new(
            if active { 1.6 } else { 1.0 },
            if active { palette.accent } else { palette.border },
        ),
        egui::StrokeKind::Inside,
    );
    let preview_rect = egui::Rect::from_min_max(
        rect.min + vec2(3.0, 3.0),
        egui::pos2(rect.max.x - 3.0, rect.min.y + 52.0),
    );
    paint::paint_symbol_preview(
        painter,
        def,
        preview_rect,
        if active { palette.accent } else { Color32::from_rgb(20, 20, 24) },
    );
    let mode_hint = if mode == DrawMode::MultiLine { "multi" } else { "uni" };
    let _ = mode_hint;
    // Name wrapped to two lines
    let text_color = if active { palette.accent } else { palette.text };
    let max_chars = ((width - 6.0) / 5.6).floor().max(10.0) as usize;
    let mut lines: Vec<String> = Vec::new();
    for word in def.name.split_whitespace() {
        if let Some(last) = lines.last_mut() {
            if last.chars().count() + 1 + word.chars().count() <= max_chars {
                last.push(' ');
                last.push_str(word);
                continue;
            }
        }
        if lines.len() < 3 {
            lines.push(word.to_string());
        }
    }
    if lines.len() == 3 {
        // final line: truncate long remainder
        if let Some(last) = lines.last_mut() {
            if last.chars().count() > max_chars {
                let mut t: String = last.chars().take(max_chars.saturating_sub(1)).collect();
                t.push('…');
                *last = t;
            }
        }
    }
    for (i, line) in lines.iter().enumerate() {
        painter.text(
            pos2(rect.center().x, rect.min.y + 63.0 + i as f32 * 10.5),
            egui::Align2::CENTER_CENTER,
            line,
            FontId::proportional(10.5),
            text_color,
        );
    }
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, active, def.name));
    response
}

// ---------------------------------------------------------------------------
// eframe::App
// ---------------------------------------------------------------------------

impl eframe::App for ElectApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if !self.host_installed {
            self.host.as_ref().clone().install(ctx);
            self.host_installed = true;
        }
        if let Some(file) = self.backend.poll_open() {
            self.load_opened(file);
        }
        if self.backend.take_save_request() {
            let _ = self.save(false);
        }
        let actions = self.handle_shortcuts(ctx);
        if !actions.is_empty() {
            self.handle_actions(ctx, actions);
        }
        self.refresh_title(ctx);
        theme::apply(ctx, &self.palette);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        // Closing the window (X button / Alt+F4 / window manager): intercept
        // when the document has unsaved changes unless the user already
        // confirmed (or saved) the close. This check must run in the UI pass,
        // where egui delivers the viewport close request.
        if ctx.input(|i| i.viewport().close_requested()) {
            if self.allow_close {
                // Consume the programmatic/confirmed close so a later edit
                // cannot bypass the guard.
                self.allow_close = false;
            } else if self.dirty {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                if self.dialog != Some(DialogKind::ConfirmClose) {
                    self.dialog = Some(DialogKind::ConfirmClose);
                    self.status = "Modifiche non salvate: salvare prima di chiudere?".to_string();
                }
            }
        }
        let mut actions: Vec<Action> = Vec::new();
        self.menu_bar(ui, &mut actions);
        self.toolbar(ui, &mut actions);
        self.sheet_tabs(ui, &mut actions);
        self.status_bar(ui);
        if self.show_symbols {
            self.palette_panel(ui, &mut actions);
        }
        if self.show_properties {
            self.properties_panel(ui, &mut actions);
        }
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(self.palette.canvas)
                    .inner_margin(egui::Margin::same(0)),
            )
            .show(ui, |ui| {
                self.canvas_ui(ui, &mut actions);
            });
        self.dialogs(&ctx, &mut actions);
        self.handle_actions(&ctx, actions);
    }
}

pub use theme::Palette as UiPalette;

// Re-exported for convenience in tests/tools.
pub fn all_page_kinds() -> &'static [PageKind] {
    &PageKind::ALL
}

pub fn severity_color(p: &Palette, s: Severity) -> Color32 {
    match s {
        Severity::Error => p.bad,
        Severity::Warning => p.warn,
        Severity::Info => p.accent,
    }
}

pub fn role_color_public(role: electcraft_core::render::Role) -> Color32 {
    role_color(role)
}

pub fn pin_world(page: &Page, el: &Element, pin: usize) -> Option<Pt> {
    element_pins_world(page, el).get(pin).copied()
}


/// Insert, update (case-insensitive key match) or remove a technical field.
pub(crate) fn set_field_value(
    fields: &mut std::collections::BTreeMap<String, String>,
    key: &str,
    value: &str,
) {
    let lower = key.to_lowercase();
    let existing = fields
        .keys()
        .find(|k| k.to_lowercase() == lower)
        .cloned();
    let trimmed = value.trim();
    if trimmed.is_empty() {
        if let Some(k) = existing {
            fields.remove(&k);
        }
    } else {
        fields.insert(existing.unwrap_or_else(|| key.to_string()), trimmed.to_string());
    }
}
