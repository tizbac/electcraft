//! Reader and writer for the ElectCraft schematic format `.ecsch`.
//!
//! The file is UTF-8 JSON with a small envelope:
//!
//! ```json
//! {
//!   "format": "ecsch",
//!   "version": 1,
//!   "generator": "ElectCraft 0.1.0",
//!   "project": { "title": "...", "pages": [ ... ] }
//! }
//! ```
//!
//! The document format is deliberately independent of the editor UI and of
//! the symbol registry: symbols are referenced by stable string ids, so a file
//! keeps opening when more symbols are added later.

use serde_json::Value;
use thiserror::Error;

use crate::model::{
    ECSCH_FORMAT, ECSCH_VERSION, EcschFile, Endpoint, Project,
};
use crate::symbols;

pub const ECSCH_EXTENSION: &str = "ecsch";
pub const ECSCH_MIME: &str = "application/x-electcraft-ecsch+json";

#[derive(Debug, Error)]
pub enum EcschError {
    #[error("file .ecsch non valido: {0}")]
    Json(String),
    #[error("formato non riconosciuto: atteso \"ecsch\", trovato \"{0}\"")]
    Format(String),
    #[error("versione .ecsch non supportata: {0} (supportata: {ECSCH_VERSION})")]
    Version(u32),
    #[error("progetto non valido: {0}")]
    Invalid(String),
    #[error("pagina {page}: simbolo sconosciuto \"{symbol}\" nell'elemento {element}")]
    UnknownSymbol {
        page: usize,
        element: u64,
        symbol: String,
    },
    #[error("pagina {page}: filo {wire} con estremità non valida: {reason}")]
    BadWire {
        page: usize,
        wire: u64,
        reason: String,
    },
}

impl Project {
    /// Serialize the project into a pretty-printed `.ecsch` document.
    pub fn to_ecsch(&self) -> Result<String, EcschError> {
        let file = EcschFile::new(self.clone());
        serde_json::to_string_pretty(&file).map_err(|e| EcschError::Json(e.to_string()))
    }

    /// Parse and validate a `.ecsch` document.
    pub fn from_ecsch(text: &str) -> Result<Self, EcschError> {
        let value: Value =
            serde_json::from_str(text).map_err(|e| EcschError::Json(e.to_string()))?;

        // Read the envelope first so error messages are precise.
        let format = value
            .get("format")
            .and_then(Value::as_str)
            .unwrap_or("");
        if format != ECSCH_FORMAT {
            return Err(EcschError::Format(format.to_string()));
        }
        let version = value.get("version").and_then(Value::as_u64).unwrap_or(0) as u32;
        if version == 0 || version > ECSCH_VERSION {
            return Err(EcschError::Version(version));
        }
        if !value.get("project").map(Value::is_object).unwrap_or(false) {
            return Err(EcschError::Invalid(
                "campo \"project\" mancante o non oggetto".to_string(),
            ));
        }

        let file: EcschFile =
            serde_json::from_value(value).map_err(|e| EcschError::Json(e.to_string()))?;
        let mut project = file.project;
        project.normalize_for_load()?;
        Ok(project)
    }

    fn normalize_for_load(&mut self) -> Result<(), EcschError> {
        if self.pages.is_empty() {
            return Err(EcschError::Invalid(
                "il progetto non contiene alcuna pagina".to_string(),
            ));
        }
        let mut known_page_ids = std::collections::BTreeSet::new();
        for (pi, page) in self.pages.iter_mut().enumerate() {
            if page.id == 0 {
                page.id = (pi as u64) + 1;
            }
            if !known_page_ids.insert(page.id) {
                return Err(EcschError::Invalid(format!(
                    "pagina {pi}: id pagina duplicato {}",
                    page.id
                )));
            }
            if page.title.trim().is_empty() {
                page.title = format!("Tavola {}", pi + 1);
            }
            if page.revision.trim().is_empty() {
                page.revision = "A".to_string();
            }
            // Element ids must be unique within a page.
            let mut element_ids = std::collections::BTreeSet::new();
            for el in &mut page.elements {
                if el.id == 0 {
                    return Err(EcschError::Invalid(format!(
                        "pagina {pi}: elemento con id 0"
                    )));
                }
                if !element_ids.insert(el.id) {
                    return Err(EcschError::Invalid(format!(
                        "pagina {pi}: id elemento duplicato {}",
                        el.id
                    )));
                }
                if symbols::symbol(&el.symbol).is_none() {
                    return Err(EcschError::UnknownSymbol {
                        page: pi + 1,
                        element: el.id,
                        symbol: el.symbol.clone(),
                    });
                }
                if !el.x.is_finite() || !el.y.is_finite() || !el.rotation.is_finite() {
                    return Err(EcschError::Invalid(format!(
                        "pagina {pi}: posizione non valida per l'elemento {}",
                        el.id
                    )));
                }
                if !el.scale_x.is_finite() || el.scale_x.abs() < 1e-4 {
                    el.scale_x = 1.0;
                }
                if !el.scale_y.is_finite() || el.scale_y.abs() < 1e-4 {
                    el.scale_y = 1.0;
                }
                let tag = el.tag.trim().to_string();
                el.tag = tag;
            }

            let page_mode = page.mode();
            let elements_snapshot = &page.elements;
            for wire in &mut page.wires {
                if wire.conductors == 0 {
                    wire.conductors = 1;
                }
                if wire.conductors > 32 {
                    return Err(EcschError::BadWire {
                        page: pi + 1,
                        wire: wire.id,
                        reason: "più di 32 conduttori".to_string(),
                    });
                }
                for pt in &wire.waypoints {
                    if !pt[0].is_finite() || !pt[1].is_finite() {
                        return Err(EcschError::BadWire {
                            page: pi + 1,
                            wire: wire.id,
                            reason: "waypoint non valido".to_string(),
                        });
                    }
                }
                for ep in [&wire.from, &wire.to] {
                    match ep {
                        Endpoint::Point { x, y } => {
                            if !x.is_finite() || !y.is_finite() {
                                return Err(EcschError::BadWire {
                                    page: pi + 1,
                                    wire: wire.id,
                                    reason: "coordinata non valida".to_string(),
                                });
                            }
                        }
                        Endpoint::Pin { element, pin } => {
                            let Some(el) = elements_snapshot.iter().find(|e| e.id == *element) else {
                                return Err(EcschError::BadWire {
                                    page: pi + 1,
                                    wire: wire.id,
                                    reason: format!("elemento {element} inesistente"),
                                });
                            };
                            let Some(def) = symbols::symbol(&el.symbol) else {
                                return Err(EcschError::UnknownSymbol {
                                    page: pi + 1,
                                    element: el.id,
                                    symbol: el.symbol.clone(),
                                });
                            };
                            let count = def.pins(page_mode).len();
                            if *pin >= count {
                                return Err(EcschError::BadWire {
                                    page: pi + 1,
                                    wire: wire.id,
                                    reason: format!(
                                        "pin {pin} fuori intervallo (0..{count}) su {}",
                                        el.tag
                                    ),
                                });
                            }
                        }
                    }
                }
            }
        }
        self.reindex_ids();
        Ok(())
    }
}
