//! ElectCraft core: document model, CEI symbol library, page renderer and
//! `.ecsch`, SVG, PDF and DXF export/import.
//!
//! Coordinates are millimetres with the origin at the top-left corner of the
//! sheet and `y` growing downwards.

pub mod calc;
pub mod dxf;
pub mod ecsch;
pub mod model;
pub mod pdf;
pub mod render;
pub mod samples;
pub mod svg;
pub mod symbols;
pub mod validate;

pub use ecsch::{ECSCH_EXTENSION, EcschError};
pub use model::{
    DrawMode, ECSCH_FORMAT, ECSCH_VERSION, EcschFile, Element, Endpoint, Id, Page, PageKind,
    PaperSize, Project, Pt, TextNote, Wire, WireKind,
};
pub use render::{RenderOptions, render_page, render_page_svg};
pub use symbols::{Category, Prim, SymbolDef, TextAlign};
