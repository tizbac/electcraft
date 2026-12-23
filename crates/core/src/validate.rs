//! Project checks: structural errors plus practical CEI design reminders.

use serde::{Deserialize, Serialize};

use crate::model::{Endpoint, Project};
use crate::symbols;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Error,
    Warning,
    Info,
}

impl Severity {
    pub fn label_it(self) -> &'static str {
        match self {
            Severity::Error => "Errore",
            Severity::Warning => "Attenzione",
            Severity::Info => "Nota",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Diagnostic {
    pub severity: Severity,
    /// 1-based page number, if the finding belongs to a sheet.
    pub page: Option<usize>,
    pub target: String,
    pub message: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ValidationReport {
    pub diagnostics: Vec<Diagnostic>,
}

impl ValidationReport {
    pub fn errors(&self) -> usize {
        self.diagnostics
            .iter()
            .filter(|d| d.severity == Severity::Error)
            .count()
    }
    pub fn warnings(&self) -> usize {
        self.diagnostics
            .iter()
            .filter(|d| d.severity == Severity::Warning)
            .count()
    }
    pub fn infos(&self) -> usize {
        self.diagnostics
            .iter()
            .filter(|d| d.severity == Severity::Info)
            .count()
    }
    pub fn has_errors(&self) -> bool {
        self.errors() > 0
    }
    fn push(&mut self, severity: Severity, page: Option<usize>, target: impl Into<String>, message: impl Into<String>) {
        self.diagnostics.push(Diagnostic {
            severity,
            page,
            target: target.into(),
            message: message.into(),
        });
    }
}

fn is_protective(symbol: &str) -> bool {
    matches!(
        symbol,
        "magnetotermico_1p"
            | "magnetotermico_1pn"
            | "magnetotermico_2p"
            | "magnetotermico_3p"
            | "magnetotermico_3pn"
            | "magnetotermico_4p"
            | "mtd_1pn"
            | "mtd_2p"
            | "mtd_3pn"
            | "mtd_4p"
            | "differenziale_2p"
            | "differenziale_4p"
            | "mccb_3p"
            | "mccb_4p"
            | "acb_3p"
            | "acb_4p"
            | "interruttore_mt"
    )
}

fn is_inverter(symbol: &str) -> bool {
    matches!(
        symbol,
        "inverter_fv_monofase"
            | "inverter_fv_trifase"
            | "inverter_ibrido"
            | "inverter_batteria"
    )
}

fn is_spd_ac(symbol: &str) -> bool {
    matches!(
        symbol,
        "spd_tipo1" | "spd_tipo2" | "spd_tipo12" | "spd_tipo3" | "spd_con_fusibile"
    )
}

pub fn validate_project(project: &Project) -> ValidationReport {
    let mut r = ValidationReport::default();

    for issue in symbols::registry_issues() {
        r.push(Severity::Error, None, "libreria simboli", issue);
    }
    if project.pages.is_empty() {
        r.push(
            Severity::Error,
            None,
            "progetto",
            "Il progetto non contiene alcune tavole.",
        );
        return r;
    }
    if project.title.trim().is_empty() {
        r.push(Severity::Warning, None, "progetto", "Titolo del progetto mancante.");
    }
    if project.designer.trim().is_empty() {
        r.push(
            Severity::Info,
            None,
            "progetto",
            "Progettista non indicato nel cartiglio.",
        );
    }

    // Tags may legitimately repeat across sheets and across symbols of the
    // same device (e.g. contactor KM1 main contacts, coil and aux contact).
    // A hard error is the same tag on the same symbol twice on one sheet.
    let mut tags_in_project: std::collections::BTreeMap<String, (usize, String)> =
        std::collections::BTreeMap::new();
    let mut all_symbols: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    let mut all_labels = String::new();

    for (pi, page) in project.pages.iter().enumerate() {
        let pno = pi + 1;
        if page.title.trim().is_empty() {
            r.push(Severity::Warning, Some(pno), "tavola", "Titolo della tavola mancante.");
        }
        if page.kind.is_generated() {
            continue;
        }
        if page.elements.is_empty() && page.wires.is_empty() && page.texts.is_empty() {
            r.push(
                Severity::Info,
                Some(pno),
                "tavola",
                "Tavola vuota: aggiungi simboli e collegamenti.",
            );
        }
        let mut element_ids = std::collections::BTreeSet::new();
        for el in &page.elements {
            all_symbols.insert(el.symbol.clone());
            all_labels.push_str(&el.label.to_lowercase());
            all_labels.push(' ');
            if let Some(v) = el.fields.get("tipo") {
                all_labels.push_str(&v.to_lowercase());
                all_labels.push(' ');
            }
            if !element_ids.insert(el.id) {
                r.push(
                    Severity::Error,
                    Some(pno),
                    &el.tag,
                    format!("Id elemento duplicato: {}", el.id),
                );
            }
            let Some(def) = symbols::symbol(&el.symbol) else {
                r.push(
                    Severity::Error,
                    Some(pno),
                    &el.tag,
                    format!("Simbolo sconosciuto \"{}\".", el.symbol),
                );
                continue;
            };
            let tag = el.tag.trim();
            if tag.is_empty() {
                if matches!(
                    def.category,
                    symbols::Category::Protection
                        | symbols::Category::Distribution
                        | symbols::Category::Photovoltaic
                        | symbols::Category::Loads
                ) {
                    r.push(
                        Severity::Warning,
                        Some(pno),
                        def.name,
                        format!("Componente senza sigla (es. Q1, KM1) su {}", def.name),
                    );
                }
            } else {
                let key = format!("{tag}\u{1f}{}", el.symbol);
                if let Some((prev_page, _)) = tags_in_project.get(&key) {
                    if *prev_page == pno {
                        r.push(
                            Severity::Error,
                            Some(pno),
                            tag,
                            format!(
                                "Sigla \"{tag}\" duplicata sullo stesso simbolo ({}).",
                                def.name
                            ),
                        );
                    }
                } else {
                    tags_in_project.insert(key, (pno, el.symbol.clone()));
                }
            }
            if is_protective(&el.symbol) && el.label.trim().is_empty() {
                r.push(
                    Severity::Warning,
                    Some(pno),
                    tag,
                    "Protezione senza caratteristiche: indicare In, curva, poli, potere di interruzione (es. C16 2P 4.5kA).",
                );
            }
        }
        for wire in &page.wires {
            if wire.from == wire.to {
                r.push(
                    Severity::Warning,
                    Some(pno),
                    format!("filo {}", wire.id),
                    "Il filo inizia e termina nello stesso punto.",
                );
            }
            for (end, ep) in [("partenza", &wire.from), ("arrivo", &wire.to)] {
                match ep {
                    Endpoint::Pin { element, pin } => {
                        let Some(el) = page.elements.iter().find(|e| e.id == *element) else {
                            r.push(
                                Severity::Error,
                                Some(pno),
                                format!("filo {}", wire.id),
                                format!("{end}: elemento {element} inesistente."),
                            );
                            continue;
                        };
                        if let Some(def) = symbols::symbol(&el.symbol) {
                            let count = def.pins(page.mode()).len();
                            if *pin >= count {
                                r.push(
                                    Severity::Error,
                                    Some(pno),
                                    format!("filo {}", wire.id),
                                    format!(
                                        "{end}: pin {pin} fuori intervallo per {} (0..{count}).",
                                        el.tag
                                    ),
                                );
                            }
                        }
                    }
                    Endpoint::Point { x, y } => {
                        if !x.is_finite() || !y.is_finite() {
                            r.push(
                                Severity::Error,
                                Some(pno),
                                format!("filo {}", wire.id),
                                format!("{end}: coordinata non valida."),
                            );
                        }
                    }
                }
            }
        }
        for text in &page.texts {
            if text.text.trim().is_empty() {
                r.push(
                    Severity::Info,
                    Some(pno),
                    format!("testo {}", text.id),
                    "Nota di testo vuota.",
                );
            }
        }
    }

    // Practical design reminders based on the symbols actually used.
    let has = |s: &str| all_symbols.contains(s);
    let any = |f: &dyn Fn(&str) -> bool| all_symbols.iter().any(|s| f(s));
    if any(&is_inverter) {
        if !has("spd_dc") {
            r.push(
                Severity::Warning,
                None,
                "fotovoltaico",
                "Inverter presente senza SPD lato DC: prevedere scaricatore DC (CEI 82-25 / IEC TS 62548).",
            );
        }
        if !any(&is_spd_ac) {
            r.push(
                Severity::Warning,
                None,
                "fotovoltaico",
                "Inverter presente senza SPD lato AC (CEI 64-8 sez. 443): prevedere SPD tipo 2 (o 1+2).",
            );
        }
        if !any(&|s| {
            s.starts_with("differenziale_") || s.starts_with("mtd_")
        }) {
            r.push(
                Severity::Info,
                None,
                "fotovoltaico",
                "Nessun differenziale lato AC inverter: verificare tipo A o B secondo la scheda dell'inverter (CEI 0-21 / IEC 60364-7-712).",
            );
        }
        if !all_labels.contains("tipo b") && !all_labels.contains("tipo a") && !all_labels.contains("tipo f") {
            r.push(
                Severity::Info,
                None,
                "fotovoltaico",
                "Indicare il tipo di differenziale (A, F o B) nella descrizione dell'elemento.",
            );
        }
        if !has("sezionatore_dc") && !has("interruttore_dc") && !has("quadro_dc") {
            r.push(
                Severity::Info,
                None,
                "fotovoltaico",
                "Lato DC: ricordare sezionatore DC (anche integrato nell'inverter) e protezioni di stringa.",
            );
        }
        if !has("ddi_spi") && !has("spi_cei021") {
            r.push(
                Severity::Info,
                None,
                "fotovoltaico",
                "Nessun blocco SPI/DDI CEI 0-21: per impianti fino a 6 kW può essere integrato nell'inverter; oltre va previsto esterno.",
            );
        }
    }
    if has("inverter_ibrido") || has("batteria") || has("banco_batterie") {
        if !has("sezionatore_batteria") && !has("sezionatore_dc") && !has("fusibile_1p") {
            r.push(
                Severity::Info,
                None,
                "accumulo",
                "Accumulo presente: prevedere sezionamento e protezione dedicate sul lato batteria.",
            );
        }
    }
    if any(&|s| matches!(symbols::symbol(s).map(|d| d.category), Some(symbols::Category::Loads)))
        && !has("dispersore_terra")
        && !has("barra_terra")
        && !has("collegamento_terra")
        && !has("nodo_equipotenziale")
    {
        r.push(
            Severity::Info,
            None,
            "terra",
            "Nessun simbolo di terra/equipotenziale: verificare impianto di terra (CEI 64-8 sez. 411 e 542).",
        );
    }
    if !any(&|s| s.starts_with("spd_")) && any(&is_protective) {
        r.push(
            Severity::Info,
            None,
            "sovratensioni",
            "Valutare la protezione contro le sovratensioni (SPD) — CEI 64-8 sez. 443.",
        );
    }
    if any(&|s| matches!(s, "quadro_elettrico" | "quadro_principale" | "sottoquadro"))
        && !any(&|s| matches!(s, "quadro_principale" | "sbarra_bt"))
    {
        r.push(
            Severity::Info,
            None,
            "quadri",
            "Quadri presenti senza quadro generale/sbarra principale: verificare la struttura di distribuzione.",
        );
    }

    r
}
