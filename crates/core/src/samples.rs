//! Built-in example projects shipped with ElectCraft and written to
//! `examples/` as `.ecsch` files by `electcraft-cli examples`.
//!
//! Every example is generated programmatically from the same model used by
//! the editor, so it also serves as an integration test for symbols, pins,
//! wires, multi-page projects and the generated legend/component-list sheets.

use crate::model::{
    Element, Endpoint, PageKind, PaperSize, Project, Pt, TextNote, Wire, WireKind,
};
use crate::symbols::{self, Category};

pub struct Sample {
    pub id: &'static str,
    pub file_name: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub project: Project,
}

fn add(
    p: &mut Project,
    pi: usize,
    symbol: &str,
    tag: &str,
    label: &str,
    x: f32,
    y: f32,
) -> u64 {
    let el = Element::new(0, symbol, x, y)
        .with_tag(tag)
        .with_label(label);
    p.add_element(pi, el).unwrap_or(0)
}

fn add_rot(
    p: &mut Project,
    pi: usize,
    symbol: &str,
    tag: &str,
    label: &str,
    x: f32,
    y: f32,
    rotation: f32,
) -> u64 {
    let el = Element::new(0, symbol, x, y)
        .with_tag(tag)
        .with_label(label)
        .with_rotation(rotation);
    p.add_element(pi, el).unwrap_or(0)
}

fn add_scaled(
    p: &mut Project,
    pi: usize,
    symbol: &str,
    tag: &str,
    label: &str,
    x: f32,
    y: f32,
    sx: f32,
    sy: f32,
) -> u64 {
    let el = Element::new(0, symbol, x, y)
        .with_tag(tag)
        .with_label(label)
        .with_scale(sx, sy);
    p.add_element(pi, el).unwrap_or(0)
}

fn ep_pin(id: u64, pin: usize) -> Endpoint {
    Endpoint::pin(id, pin)
}

fn ep_pt(x: f32, y: f32) -> Endpoint {
    Endpoint::point(x, y)
}

#[allow(clippy::too_many_arguments)]
fn wire(
    p: &mut Project,
    pi: usize,
    from: Endpoint,
    to: Endpoint,
    kind: WireKind,
    conductors: u8,
    sections: &str,
    label: &str,
    waypoints: Vec<Pt>,
) -> u64 {
    let w = Wire::new(0, from, to)
        .with_kind(kind)
        .with_conductors(conductors)
        .with_sections(sections)
        .with_label(label)
        .with_waypoints(waypoints.clone());
    p.add_wire(pi, w).unwrap_or(0)
}

fn txt(p: &mut Project, pi: usize, x: f32, y: f32, text: &str, size: f32, bold: bool) -> u64 {
    p.add_text(
        pi,
        TextNote {
            id: 0,
            x,
            y,
            text: text.to_string(),
            size,
            bold,
        },
    )
    .unwrap_or(0)
}

fn set_fields(p: &mut Project, pi: usize, tag: &str, fields: &[(&str, &str)]) {
    if let Some(page) = p.page_mut(pi) {
        if let Some(el) = page.elements.iter_mut().find(|e| e.tag == tag) {
            for (k, v) in fields {
                if v.trim().is_empty() {
                    el.fields.remove(*k);
                } else {
                    el.fields.insert((*k).to_string(), (*v).to_string());
                }
            }
        }
    }
}

fn legend_page(p: &mut Project, title: &str, paper: PaperSize) {
    let idx = p.add_page(title, PageKind::Legenda);
    let page = p.page_mut(idx).unwrap();
    page.paper = paper;
    page.description = "Legenda generata automaticamente dai simboli utilizzati nelle tavole del progetto".to_string();
}

fn bilancia_page(p: &mut Project, title: &str, paper: PaperSize) {
    let idx = p.add_page(title, PageKind::Distinta);
    let page = p.page_mut(idx).unwrap();
    page.paper = paper;
    page.description = "Distinta componenti generata automaticamente dalle tavole del progetto".to_string();
}

// ---------------------------------------------------------------------------
// 1. Civile: appartamento con 4 tavole
// ---------------------------------------------------------------------------

fn progetto_civile() -> Project {
    let mut p = Project::new_empty("Impianto elettrico appartamento");
    p.client = "Famiglia Rossi (esempio)".to_string();
    p.designer = "Studio Tecnico ElectCraft (esempio)".to_string();
    p.location = "Via Roma 12, Milano".to_string();
    p.date = "2026-12-23".to_string();
    p.revision = "A".to_string();
    p.description = "Esempio didattico di impianto civile: schema unifilare, multifilare, legenda e distinta.".to_string();

    // ---- Pagina 1: unifilare appartamento (A2, 10 partenze ben spaziate) ----
    let pi = p.add_page("Unifilare appartamento", PageKind::Unifilare);
    p.page_mut(pi).unwrap().paper = PaperSize::A2;
    p.page_mut(pi).unwrap().description =
        "Distribuzione da contatore M1 (230 V): DG MTD 2P 32 A 30 mA tipo A, sbarra, 10 linee, SPD tipo 2 e dispersore di terra."
            .to_string();

    let g1 = add(&mut p, pi, "rete_bt", "G1", "Rete BT 230 V · 50 Hz", 75.0, 35.0);
    let m1 = add(&mut p, pi, "contatore", "M1", "Contatore di scambio", 75.0, 85.0);
    let q0 = add(&mut p, pi, "mtd_2p", "Q0", "DG C32 2P 30mA A", 75.0, 140.0);
    // Busbar width 540 mm (scale x 9): taps at 75 + 45*n, all on the 5 mm grid.
    let sb = add_scaled(&mut p, pi, "sbarra_bt", "SB", "", 300.0, 195.0, 9.0, 1.0);
    wire(&mut p, pi, ep_pin(g1, 0), ep_pin(m1, 0), WireKind::Ac, 2, "", "", vec![]);
    wire(&mut p, pi, ep_pin(m1, 1), ep_pin(q0, 0), WireKind::Ac, 2, "", "", vec![]);
    wire(&mut p, pi, ep_pin(q0, 1), ep_pin(sb, 2), WireKind::Ac, 2, "", "", vec![]);

    // SPD tipo 2 + dispersore di terra
    let spd = add(&mut p, pi, "spd_tipo2", "F0", "SPD T2 275 V", 35.0, 250.0);
    let disp = add(
        &mut p, pi, "dispersore_terra", "PE0", "Dispersore di terra", 35.0, 305.0,
    );
    wire(
        &mut p, pi, ep_pin(sb, 0), ep_pin(spd, 0), WireKind::Pe, 1, "", "",
        vec![[30.0, 234.0]],
    );
    wire(&mut p, pi, ep_pin(spd, 1), ep_pin(disp, 0), WireKind::Pe, 1, "", "", vec![]);

    let branch_x = [
        120.0f32, 165.0, 210.0, 255.0, 300.0, 345.0, 390.0, 435.0, 480.0, 525.0,
    ];
    let branches: [(u64, u64); 10] = [
        (
            add(&mut p, pi, "magnetotermico_2p", "Q1", "C16 2P · Luci", branch_x[0], 255.0),
            add(&mut p, pi, "lampada", "L1", "6 punti luce LED", branch_x[0], 315.0),
        ),
        (
            add(&mut p, pi, "mtd_2p", "Q2", "C16 2P 30mA · Prese", branch_x[1], 255.0),
            add(&mut p, pi, "presa_16a", "P1", "Prese 2P+T 16 A", branch_x[1], 315.0),
        ),
        (
            add(&mut p, pi, "mtd_2p", "Q3", "C10 2P 30mA · Bagno", branch_x[2], 255.0),
            add(&mut p, pi, "lampada_parete", "L2", "Applique bagno IP44", branch_x[2], 315.0),
        ),
        (
            add(&mut p, pi, "mtd_2p", "Q4", "C16 2P 30mA · Lavatrice", branch_x[3], 255.0),
            add(&mut p, pi, "lavatrice", "LV1", "Lavatrice 2 kW", branch_x[3], 315.0),
        ),
        (
            add(&mut p, pi, "mtd_2p", "Q5", "C16 2P 30mA · Clima", branch_x[4], 255.0),
            add(&mut p, pi, "condizionatore", "AC1", "Split 3.5 kW", branch_x[4], 315.0),
        ),
        (
            add(&mut p, pi, "mtd_2p", "Q6", "C20 2P 30mA · Piano cottura", branch_x[5], 255.0),
            add(&mut p, pi, "piano_cottura", "PC1", "Piano induzione 3.5 kW", branch_x[5], 315.0),
        ),
        (
            add(&mut p, pi, "mtd_2p", "Q7", "C16 2P 30mA · Boiler", branch_x[6], 255.0),
            add(&mut p, pi, "caldaia", "B1", "Scaldabagno 1.5 kW", branch_x[6], 315.0),
        ),
        (
            add(&mut p, pi, "mtd_2p", "Q8", "C16 2P 30mA · Prese cucina", branch_x[7], 255.0),
            add(&mut p, pi, "presa_bipasso", "P2", "Prese cucina 10/16 A", branch_x[7], 315.0),
        ),
        (
            add(&mut p, pi, "magnetotermico_2p", "Q9", "C10 2P · Luce cucina", branch_x[8], 255.0),
            add(&mut p, pi, "plafoniera", "L3", "Plafoniera LED cucina", branch_x[8], 315.0),
        ),
        (
            add(&mut p, pi, "mtd_2p", "Q10", "C16 2P 30mA · Camera", branch_x[9], 255.0),
            add(&mut p, pi, "presa_16a", "P3", "Prese camera letto", branch_x[9], 315.0),
        ),
    ];
    for (i, (brk, load)) in branches.iter().enumerate() {
        wire(
            &mut p, pi, ep_pin(sb, 3 + i), ep_pin(*brk, 0), WireKind::Ac, 3, "", "",
            vec![],
        );
        wire(
            &mut p, pi, ep_pin(*brk, 1), ep_pin(*load, 0), WireKind::Ac, 3, "", "",
            vec![],
        );
    }

    txt(&mut p, pi, 18.0, 352.0, "Note di progetto (esempio didattico)", 2.6, true);
    txt(
        &mut p, pi, 18.0, 357.5,
        "Sezioni minime CEI 64-8: luce 1.5 mm², prese 2.5 mm²; ogni circuito protetto da MTD 30 mA tipo A.",
        2.05, false,
    );
    txt(
        &mut p, pi, 18.0, 362.0,
        "Verificare portata, caduta di tensione (3% luce / 5% altri) e coordinamento con Icc presunta.",
        2.05, false,
    );
    txt(
        &mut p, pi, 18.0, 366.5,
        "SPD tipo 2 nel quadro (CEI 64-8 sez. 443); impianto di terra TN-S con equipotenzialità.",
        2.05, false,
    );
    txt(
        &mut p, pi, 18.0, 371.0,
        "Le descrizioni (es. C16 2P · Luci) sono etichette indipendenti: trascinale sulla tavola per spostarle.",
        2.05, false,
    );

    // ---- Pagina 2: multifilare luce commutata + presa ----
    let pi = p.add_page("Multifilare · luce commutata e presa", PageKind::Multifilare);
    p.page_mut(pi).unwrap().paper = PaperSize::A3;
    p.page_mut(pi).unwrap().description =
        "Schema multifilare didattico: comando luce da 3 punti (interruttore, deviatore, invertitore, deviatore) e presa 2P+T con conduttori L, N e PE separati."
            .to_string();

    let xl = add(&mut p, pi, "morsetto", "XL", "", 40.0, 30.0);
    let xn = add(&mut p, pi, "morsetto", "XN", "", 390.0, 30.0);
    let s21 = add(&mut p, pi, "interruttore_unipolare", "S21", "Interruttore 1 via", 40.0, 80.0);
    let s22 = add(&mut p, pi, "deviatore", "S22", "Deviatore", 110.0, 110.0);
    let s23 = add(&mut p, pi, "invertitore", "S23", "Invertitore", 205.0, 110.0);
    let s24 = add(&mut p, pi, "deviatore", "S24", "Deviatore", 300.0, 110.0);
    let l21 = add(&mut p, pi, "lampada", "L21", "Punto luce", 390.0, 110.0);

    wire(&mut p, pi, ep_pin(xl, 1), ep_pin(s21, 0), WireKind::Ac, 1, "", "L", vec![]);
    wire(
        &mut p, pi, ep_pin(s21, 1), ep_pin(s22, 0), WireKind::Ac, 1, "", "",
        vec![[40.0, 97.0]],
    );
    // deviatore 1 -> invertitore
    wire(
        &mut p, pi, ep_pin(s22, 1), ep_pin(s23, 0), WireKind::Ac, 1, "", "",
        vec![[104.72, 140.0], [188.0, 140.0], [188.0, 97.0]],
    );
    wire(
        &mut p, pi, ep_pin(s22, 2), ep_pin(s23, 1), WireKind::Ac, 1, "", "",
        vec![[115.28, 148.0], [184.0, 148.0], [184.0, 88.0], [210.52, 88.0]],
    );
    // invertitore -> deviatore 2
    wire(
        &mut p, pi, ep_pin(s23, 2), ep_pin(s24, 2), WireKind::Ac, 1, "", "",
        vec![[199.48, 136.0], [305.28, 136.0]],
    );
    wire(
        &mut p, pi, ep_pin(s23, 3), ep_pin(s24, 1), WireKind::Ac, 1, "", "",
        vec![[210.52, 144.0], [294.72, 144.0]],
    );
    wire(
        &mut p, pi, ep_pin(s24, 0), ep_pin(l21, 0), WireKind::Ac, 1, "", "",
        vec![[300.0, 86.0], [390.0, 86.0]],
    );
    wire(
        &mut p, pi, ep_pin(l21, 1), ep_pin(xn, 1), WireKind::Neutral, 1, "", "N",
        vec![[390.0, 150.0], [402.0, 150.0], [402.0, 44.0]],
    );

    // Presa con conduttori separati
    let xl2 = add(&mut p, pi, "morsetto", "XL2", "", 40.0, 190.0);
    let xn2 = add(&mut p, pi, "morsetto", "XN2", "", 120.0, 190.0);
    let xpe2 = add(&mut p, pi, "morsetto", "XPE2", "", 80.0, 190.0);
    let p21 = add(&mut p, pi, "presa_16a", "P21", "Presa 2P+T 16 A", 80.0, 250.0);
    wire(
        &mut p, pi, ep_pin(xl2, 1), ep_pin(p21, 0), WireKind::Ac, 1, "", "L",
        vec![[40.0, 237.0]],
    );
    wire(
        &mut p, pi, ep_pin(xn2, 1), ep_pin(p21, 1), WireKind::Neutral, 1, "", "N",
        vec![[120.0, 270.0], [80.0, 270.0]],
    );
    wire(
        &mut p, pi, ep_pin(xpe2, 1), ep_pin(p21, 2), WireKind::Pe, 1, "", "PE",
        vec![[80.0, 225.0], [108.0, 225.0], [108.0, 250.0]],
    );
    txt(
        &mut p, pi, 18.0, 278.0,
        "Schema multifilare: ogni conduttore è disegnato separatamente; nel collegamento a 3 punti l'invertitore riceve e scambia le due vie.",
        2.05, false,
    );

    legend_page(&mut p, "Legenda simboli", PaperSize::A3);
    bilancia_page(&mut p, "Distinta componenti", PaperSize::A3);
    p
}

// ---------------------------------------------------------------------------
// 2. Industriale: cabina MT/BT, avvio motore, inversione, PLC
// ---------------------------------------------------------------------------

fn progetto_industriale() -> Project {
    let mut p = Project::new_empty("Cabina MT/BT e quadro generale industriale");
    p.client = "Industria Esempio S.r.l.".to_string();
    p.designer = "Ingegneria Elettrica ElectCraft (esempio)".to_string();
    p.location = "Zona Industriale Nord".to_string();
    p.date = "2026-12-23".to_string();
    p.revision = "B".to_string();
    p.description = "Esempio industriale multi-tavola: cabina 20/0.4 kV, quadro generale, avvio diretto e inversione di marcia, schema funzionale PLC, legenda e distinta.".to_string();

    // ---- Pagina 1: cabina MT/BT e quadro generale (A1) ----
    let pi = p.add_page("Unifilare cabina MT/BT e quadro generale", PageKind::CabinaMtBt);
    {
        let page = p.page_mut(pi).unwrap();
        page.paper = PaperSize::A1;
        page.description = "Cabina MT 20 kV / BT 400 V con trasformatore 630 kVA uk 6%, ACB 2000 A, sbarra principale e 10 partenze. Esempio didattico (CEI 0-16, CEI 64-8).".to_string();
    }
    let g1 = add(&mut p, pi, "rete_mt", "G1", "Rete MT 20 kV · 50 Hz", 120.0, 35.0);
    let qs1 = add(&mut p, pi, "sezionatore_mt", "QS1", "Sezionatore MT 20 kV 630 A", 120.0, 85.0);
    let q1 = add(&mut p, pi, "interruttore_mt", "Q1", "Interruttore MT 20 kV 630 A · 25 kA", 120.0, 130.0);
    let ta1 = add(&mut p, pi, "trasformatore_ta", "TA1", "TA 100/5 A · misura", 120.0, 175.0);
    let tv1 = add(&mut p, pi, "trasformatore_tv", "TV1", "TV 20/0.1 kV", 120.0, 215.0);
    let t1 = add(&mut p, pi, "trasformatore", "T1", "630 kVA · 20/0.4 kV · uk 6% · DYn11", 120.0, 260.0);
    let q0 = add(&mut p, pi, "acb_3p", "Q0", "ACB 2000 A · Icu 50 kA · relettronico LSI", 120.0, 320.0);
    let sb = add_scaled(&mut p, pi, "sbarra_bt", "SB1", "", 420.0, 410.0, 12.0, 1.0);

    wire(&mut p, pi, ep_pin(g1, 0), ep_pin(qs1, 0), WireKind::Ac, 3, "3x(1x240)", "MT 20 kV", vec![]);
    wire(&mut p, pi, ep_pin(qs1, 1), ep_pin(q1, 0), WireKind::Ac, 3, "", "", vec![]);
    wire(&mut p, pi, ep_pin(q1, 1), ep_pin(ta1, 0), WireKind::Ac, 3, "", "", vec![]);
    wire(&mut p, pi, ep_pin(ta1, 1), ep_pin(tv1, 0), WireKind::Ac, 3, "", "", vec![]);
    wire(&mut p, pi, ep_pin(tv1, 1), ep_pin(t1, 0), WireKind::Ac, 3, "", "", vec![]);
    wire(&mut p, pi, ep_pin(t1, 1), ep_pin(q0, 0), WireKind::Ac, 3, "3x(4x185)", "BT 400 V", vec![]);
    wire(&mut p, pi, ep_pin(q0, 1), ep_pin(sb, 2), WireKind::Ac, 3, "", "", vec![]);

    // SPD tipo 1+2 + barra di terra + dispersore
    let spd = add(&mut p, pi, "spd_tipo12", "F0", "SPD T1+2 · 25 kA", 50.0, 460.0);
    let pe1 = add(&mut p, pi, "barra_terra", "PE1", "Barra equipotenziale", 50.0, 510.0);
    let pe2 = add(&mut p, pi, "dispersore_terra", "PE2", "Dispersore di terra", 50.0, 555.0);
    wire(
        &mut p, pi, ep_pin(sb, 0), ep_pin(spd, 0), WireKind::Pe, 1, "", "",
        vec![[50.0, 410.0], [50.0, 444.0]],
    );
    wire(&mut p, pi, ep_pin(spd, 1), ep_pin(pe1, 0), WireKind::Pe, 1, "", "", vec![]);
    wire(&mut p, pi, ep_pin(pe1, 1), ep_pin(pe2, 0), WireKind::Pe, 1, "", "", vec![]);

    // 10 partenze dai tap 1..10 (x = 180, 240, ... 720)
    let q11 = add(&mut p, pi, "mccb_3p", "Q11", "MCCB 3P 250 A · 36 kA", 180.0, 455.0);
    let qp1 = add(&mut p, pi, "quadro_elettrico", "QP1", "Sottoquadro produzione", 180.0, 510.0);
    wire(&mut p, pi, ep_pin(sb, 3), ep_pin(q11, 0), WireKind::Ac, 3, "", "", vec![]);
    wire(&mut p, pi, ep_pin(q11, 1), ep_pin(qp1, 0), WireKind::Ac, 3, "3x(3x95)+95", "Linea QP1", vec![]);

    let q12 = add(&mut p, pi, "mccb_3p", "Q12", "MCCB 3P 160 A · 36 kA", 240.0, 445.0);
    let qm1 = add(&mut p, pi, "avviatore_motore", "QM1", "Avviatore diretto 90 kW", 240.0, 495.0);
    let m1 = add(&mut p, pi, "motore_trifase", "M1", "Motore 90 kW · 400 V", 240.0, 550.0);
    wire(&mut p, pi, ep_pin(sb, 4), ep_pin(q12, 0), WireKind::Ac, 3, "", "", vec![]);
    wire(&mut p, pi, ep_pin(q12, 1), ep_pin(qm1, 0), WireKind::Ac, 3, "", "", vec![]);
    wire(&mut p, pi, ep_pin(qm1, 1), ep_pin(m1, 0), WireKind::Ac, 3, "3x50", "M1", vec![]);

    let q13 = add(&mut p, pi, "mccb_3p", "Q13", "MCCB 3P 125 A · 36 kA", 300.0, 445.0);
    let u1 = add(&mut p, pi, "vfd", "U1", "VFD 45 kW · 400 V", 300.0, 495.0);
    let m2 = add(&mut p, pi, "motore_trifase", "M2", "Motore 45 kW · 400 V", 300.0, 550.0);
    wire(&mut p, pi, ep_pin(sb, 5), ep_pin(q13, 0), WireKind::Ac, 3, "", "", vec![]);
    wire(&mut p, pi, ep_pin(q13, 1), ep_pin(u1, 0), WireKind::Ac, 3, "", "", vec![]);
    wire(&mut p, pi, ep_pin(u1, 1), ep_pin(m2, 0), WireKind::Ac, 3, "3x35", "M2", vec![]);

    let q14 = add(&mut p, pi, "mccb_4p", "Q14", "MCCB 4P 100 A · 36 kA", 360.0, 455.0);
    let ql1 = add(&mut p, pi, "quadro_elettrico", "QL1", "Quadro luci e ausiliari", 360.0, 510.0);
    wire(&mut p, pi, ep_pin(sb, 6), ep_pin(q14, 0), WireKind::Ac, 3, "", "", vec![]);
    wire(&mut p, pi, ep_pin(q14, 1), ep_pin(ql1, 0), WireKind::Ac, 3, "5G35", "Linea QL1", vec![]);

    let q15 = add(&mut p, pi, "mtd_4p", "Q15", "MTD 4P 63 A 300 mA tipo A", 420.0, 455.0);
    let p1 = add(&mut p, pi, "presa_interbloccata", "P1", "Presa interbloccata 3P+N+T 63 A", 420.0, 515.0);
    wire(&mut p, pi, ep_pin(sb, 7), ep_pin(q15, 0), WireKind::Ac, 3, "", "", vec![]);
    wire(&mut p, pi, ep_pin(q15, 1), ep_pin(p1, 0), WireKind::Ac, 3, "5G16", "Presa P1", vec![]);

    let q16 = add(&mut p, pi, "mccb_4p", "Q16", "MCCB 4P 125 A · 36 kA", 480.0, 445.0);
    let ups1 = add(&mut p, pi, "ups", "UPS1", "UPS 20 kVA · 15 min", 480.0, 495.0);
    let qb1 = add(&mut p, pi, "carico_backup", "QB1", "Carichi critici", 480.0, 550.0);
    wire(&mut p, pi, ep_pin(sb, 8), ep_pin(q16, 0), WireKind::Ac, 3, "", "", vec![]);
    wire(&mut p, pi, ep_pin(q16, 1), ep_pin(ups1, 0), WireKind::Ac, 3, "5G25", "UPS1", vec![]);
    wire(&mut p, pi, ep_pin(ups1, 1), ep_pin(qb1, 0), WireKind::Ac, 3, "", "Carichi critici", vec![]);

    let q17 = add(&mut p, pi, "mccb_3p", "Q17", "MCCB 3P 160 A · 36 kA", 540.0, 455.0);
    let c1 = add(&mut p, pi, "gruppo_rifasamento", "C1", "Rifasamento 75 kvar", 540.0, 510.0);
    wire(&mut p, pi, ep_pin(sb, 9), ep_pin(q17, 0), WireKind::Ac, 3, "", "", vec![]);
    wire(&mut p, pi, ep_pin(q17, 1), ep_pin(c1, 0), WireKind::Ac, 3, "3x95", "Rifasamento", vec![]);

    let q18 = add(&mut p, pi, "mccb_3p", "Q18", "MCCB 3P 160 A · 36 kA", 600.0, 455.0);
    let qm2 = add(&mut p, pi, "quadro_macchina", "QM2", "Quadro macchina linea 3", 600.0, 510.0);
    wire(&mut p, pi, ep_pin(sb, 10), ep_pin(q18, 0), WireKind::Ac, 3, "", "", vec![]);
    wire(&mut p, pi, ep_pin(q18, 1), ep_pin(qm2, 0), WireKind::Ac, 3, "3x70", "Linea QM2", vec![]);

    let q19 = add(&mut p, pi, "mccb_3p", "Q19", "MCCB 3P 100 A · 36 kA", 660.0, 455.0);
    let p2 = add(&mut p, pi, "presa_cee63", "P2", "Presa CEE 63 A", 660.0, 510.0);
    wire(&mut p, pi, ep_pin(sb, 11), ep_pin(q19, 0), WireKind::Ac, 3, "", "", vec![]);
    wire(&mut p, pi, ep_pin(q19, 1), ep_pin(p2, 0), WireKind::Ac, 3, "5G16", "Presa P2", vec![]);

    let q20 = add(&mut p, pi, "mccb_3p", "Q20", "MCCB 3P 50 A · 36 kA", 720.0, 455.0);
    let qs2 = add(&mut p, pi, "quadro_elettrico", "QS2", "Servizi ausiliari", 720.0, 510.0);
    wire(&mut p, pi, ep_pin(sb, 12), ep_pin(q20, 0), WireKind::Ac, 3, "", "", vec![]);
    wire(&mut p, pi, ep_pin(q20, 1), ep_pin(qs2, 0), WireKind::Ac, 3, "5G10", "Servizi ausiliari", vec![]);

    txt(&mut p, pi, 190.0, 35.0, "Cabina di trasformazione MT/BT 20/0.4 kV — esempio didattico", 3.4, true);
    txt(
        &mut p, pi, 190.0, 43.0,
        "Trasformatore 630 kVA uk 6% pcu 1.2% -> Icc presunta ai morsetti BT ~ 15.2 kA (nominale); verificare Icu e coordinamento selettivo.",
        2.25, false,
    );
    txt(
        &mut p, pi, 190.0, 49.0,
        "Protezioni: Sezionatore + interruttore MT con TA/TV e relè 50/51-51N-67; ACB 2000 A LSI; MCCB/MTD per partenza; SPD tipo 1+2.",
        2.25, false,
    );
    txt(
        &mut p, pi, 190.0, 55.0,
        "Riferimenti: CEI 0-16 (connessione MT), CEI 64-8 (impianti BT), CEI 3-19/3-23 (simboli). Esempio da adattare al progetto reale.",
        2.25, false,
    );

    // ---- Pagina 2: multifilare avvio diretto motore (A3) ----
    let pi = p.add_page("Multifilare · avvio diretto motore", PageKind::Multifilare);
    p.page_mut(pi).unwrap().description = "Circuito di potenza trifase (L1-L2-L3) e circuito di comando 230 V con arresto, marcia, autoritenuta e consenso termico.".to_string();
    let l1 = add(&mut p, pi, "morsetto", "L1", "", 70.0, 30.0);
    let l2 = add(&mut p, pi, "morsetto", "L2", "", 100.0, 30.0);
    let l3 = add(&mut p, pi, "morsetto", "L3", "", 130.0, 30.0);
    let q101 = add(&mut p, pi, "magnetotermico_3p", "Q101", "C40 3P · 10 kA", 100.0, 95.0);
    let km101 = add(&mut p, pi, "contattore_3p", "KM101", "Contattore 3P 40 A", 100.0, 155.0);
    let f101 = add(&mut p, pi, "rele_termico", "F101", "Relè termico 40 A · taratura 32 A", 100.0, 215.0);
    let m101 = add(&mut p, pi, "motore_trifase", "M101", "Motore 18.5 kW · 400 V", 100.0, 260.0);
    let pe101 = add(&mut p, pi, "collegamento_terra", "PE101", "", 170.0, 260.0);

    // L1/L2/L3 -> Q101 top pins (0,1,2 at x=92,100,108, y=80)
    wire(&mut p, pi, ep_pin(l1, 1), ep_pin(q101, 0), WireKind::Ac, 1, "", "L1", vec![[70.0, 64.0], [92.0, 64.0]]);
    wire(&mut p, pi, ep_pin(l2, 1), ep_pin(q101, 1), WireKind::Ac, 1, "", "L2", vec![]);
    wire(&mut p, pi, ep_pin(l3, 1), ep_pin(q101, 2), WireKind::Ac, 1, "", "L3", vec![[130.0, 70.0], [108.0, 70.0]]);
    for i in 0..3 {
        wire(&mut p, pi, ep_pin(q101, 3 + i), ep_pin(km101, i), WireKind::Ac, 1, "", "", vec![]);
        wire(&mut p, pi, ep_pin(km101, 3 + i), ep_pin(f101, i), WireKind::Ac, 1, "", "", vec![]);
    }
    // F101 bottom (3,4,5 at x=92,100,108, y=230) -> motor U,V,W (0,1,2 at x=95,100,105, y=265)
    wire(&mut p, pi, ep_pin(f101, 3), ep_pin(m101, 0), WireKind::Ac, 1, "", "", vec![[92.0, 240.0], [95.0, 240.0]]);
    wire(&mut p, pi, ep_pin(f101, 4), ep_pin(m101, 1), WireKind::Ac, 1, "", "", vec![]);
    wire(&mut p, pi, ep_pin(f101, 5), ep_pin(m101, 2), WireKind::Ac, 1, "", "", vec![[108.0, 240.0], [105.0, 240.0]]);
    wire(
        &mut p, pi, ep_pin(m101, 3), ep_pin(pe101, 0), WireKind::Pe, 1, "", "PE",
        vec![[170.0, 275.0], [170.0, 247.0]],
    );

    // Control circuit (right side above title block)
    let xl = add(&mut p, pi, "morsetto", "XL101", "", 240.0, 30.0);
    let xn = add(&mut p, pi, "morsetto", "XN101", "", 380.0, 30.0);
    let f102 = add(&mut p, pi, "fusibile_1p", "F102", "6 A gG", 240.0, 70.0);
    let sb101 = add(&mut p, pi, "pulsante_nc", "SB101", "Arresto NC", 240.0, 110.0);
    let sb102 = add(&mut p, pi, "pulsante_na", "SB102", "Marcia NA", 240.0, 150.0);
    let f103 = add(&mut p, pi, "contatto_nc", "F101", "95-96 · Consenso termico", 240.0, 185.0);
    let kmcoil = add(&mut p, pi, "bobina_contattore", "KM101", "Bobina 230 V AC", 240.0, 220.0);
    let kmaux = add(&mut p, pi, "contatto_na", "KM101", "13-14 · Autoritenuta", 320.0, 150.0);

    wire(&mut p, pi, ep_pin(xl, 1), ep_pin(f102, 0), WireKind::Control, 1, "", "L", vec![]);
    wire(&mut p, pi, ep_pin(f102, 1), ep_pin(sb101, 0), WireKind::Control, 1, "", "", vec![]);
    wire(&mut p, pi, ep_pin(sb101, 1), ep_pin(sb102, 0), WireKind::Control, 1, "", "", vec![]);
    wire(&mut p, pi, ep_pin(sb102, 1), ep_pin(f103, 0), WireKind::Control, 1, "", "", vec![]);
    wire(&mut p, pi, ep_pin(f103, 1), ep_pin(kmcoil, 0), WireKind::Control, 1, "", "", vec![]);
    wire(
        &mut p, pi, ep_pin(kmcoil, 1), ep_pin(xn, 1), WireKind::Neutral, 1, "", "N",
        vec![[240.0, 237.0], [380.0, 237.0], [380.0, 42.0]],
    );
    wire(
        &mut p, pi, ep_pin(kmaux, 0), ep_pin(sb102, 0), WireKind::Control, 1, "", "",
        vec![[320.0, 128.0], [240.0, 128.0], [240.0, 137.0]],
    );
    wire(
        &mut p, pi, ep_pin(kmaux, 1), ep_pin(sb102, 1), WireKind::Control, 1, "", "",
        vec![[320.0, 166.0], [240.0, 166.0], [240.0, 163.0]],
    );
    txt(&mut p, pi, 178.0, 62.0, "Comando 230 V AC:", 1.95, true);
    txt(&mut p, pi, 178.0, 67.0, "SB101 arresto NC in serie,", 1.75, false);
    txt(&mut p, pi, 178.0, 71.5, "SB102 marcia con autoritenuta", 1.75, false);
    txt(&mut p, pi, 178.0, 76.0, "KM101 13-14 e consenso F101 95-96.", 1.75, false);

    // ---- Pagina 3: multifilare inversione di marcia (A3) ----
    let pi = p.add_page("Multifilare · inversione di marcia", PageKind::Multifilare);
    p.page_mut(pi).unwrap().description = "Potenza con due contattori KM201/KM202 (scambio fasi L1-L3) e comando con interblocco elettrico reciproco.".to_string();
    let l1 = add(&mut p, pi, "morsetto", "L1", "", 85.0, 25.0);
    let l2 = add(&mut p, pi, "morsetto", "L2", "", 120.0, 25.0);
    let l3 = add(&mut p, pi, "morsetto", "L3", "", 155.0, 25.0);
    let q201 = add(&mut p, pi, "magnetotermico_3p", "Q201", "C40 3P · 10 kA", 120.0, 80.0);
    let km201 = add(&mut p, pi, "contattore_3p", "KM201", "Marcia avanti", 80.0, 145.0);
    let km202 = add(&mut p, pi, "contattore_3p", "KM202", "Marcia indietro", 170.0, 145.0);
    let f201 = add(&mut p, pi, "rele_termico", "F201", "Relè termico 32 A", 125.0, 210.0);
    let m201 = add(&mut p, pi, "motore_trifase", "M201", "Motore 15 kW · 400 V", 125.0, 265.0);
    let pe201 = add(&mut p, pi, "collegamento_terra", "PE201", "", 185.0, 265.0);

    wire(&mut p, pi, ep_pin(l1, 1), ep_pin(q201, 0), WireKind::Ac, 1, "", "L1", vec![[85.0, 58.0], [112.0, 58.0]]);
    wire(&mut p, pi, ep_pin(l2, 1), ep_pin(q201, 1), WireKind::Ac, 1, "", "L2", vec![[120.0, 58.0]]);
    wire(&mut p, pi, ep_pin(l3, 1), ep_pin(q201, 2), WireKind::Ac, 1, "", "L3", vec![[155.0, 64.0], [128.0, 64.0]]);
    // Q201 bottom pins x=112,120,128 y=93
    // to KM201 top (width 26 => x 71.33,80,88.67 y=129)
    wire(&mut p, pi, ep_pin(q201, 3), ep_pin(km201, 0), WireKind::Ac, 1, "", "", vec![[112.0, 104.0], [71.33, 104.0]]);
    wire(&mut p, pi, ep_pin(q201, 4), ep_pin(km201, 1), WireKind::Ac, 1, "", "", vec![[120.0, 108.0], [80.0, 108.0]]);
    wire(&mut p, pi, ep_pin(q201, 5), ep_pin(km201, 2), WireKind::Ac, 1, "", "", vec![[128.0, 112.0], [88.67, 112.0]]);
    // to KM202 with swapped phases L1->W (T3 idx2), L2->V (idx1), L3->U (idx0)
    wire(&mut p, pi, ep_pin(q201, 3), ep_pin(km202, 2), WireKind::Ac, 1, "", "", vec![[112.0, 98.0], [178.67, 98.0]]);
    wire(&mut p, pi, ep_pin(q201, 4), ep_pin(km202, 1), WireKind::Ac, 1, "", "", vec![[120.0, 101.0], [170.0, 101.0]]);
    wire(&mut p, pi, ep_pin(q201, 5), ep_pin(km202, 0), WireKind::Ac, 1, "", "", vec![[128.0, 105.0], [161.33, 105.0]]);
    // KM201 bottom (x 71.33,80,88.67 y=161) -> F201 top (x 117,125,133 y=195)
    wire(&mut p, pi, ep_pin(km201, 3), ep_pin(f201, 0), WireKind::Ac, 1, "", "", vec![[71.33, 176.0], [117.0, 176.0]]);
    wire(&mut p, pi, ep_pin(km201, 4), ep_pin(f201, 1), WireKind::Ac, 1, "", "", vec![[80.0, 180.0], [125.0, 180.0]]);
    wire(&mut p, pi, ep_pin(km201, 5), ep_pin(f201, 2), WireKind::Ac, 1, "", "", vec![[88.67, 184.0], [133.0, 184.0]]);
    // KM202 outputs swapped to same F201 inputs (U from KM202 B3 -> F T1, W from KM202 B1 -> F T3)
    wire(&mut p, pi, ep_pin(km202, 5), ep_pin(f201, 0), WireKind::Ac, 1, "", "", vec![[178.67, 188.0], [117.0, 188.0]]);
    wire(&mut p, pi, ep_pin(km202, 4), ep_pin(f201, 1), WireKind::Ac, 1, "", "", vec![[170.0, 191.0], [125.0, 191.0]]);
    wire(&mut p, pi, ep_pin(km202, 3), ep_pin(f201, 2), WireKind::Ac, 1, "", "", vec![[161.33, 194.0], [133.0, 194.0]]);
    // F201 bottom x=117,125,133 y=225 -> motor U,V,W x=120,125,130 y=250
    wire(&mut p, pi, ep_pin(f201, 3), ep_pin(m201, 0), WireKind::Ac, 1, "", "", vec![[117.0, 236.0], [120.0, 236.0]]);
    wire(&mut p, pi, ep_pin(f201, 4), ep_pin(m201, 1), WireKind::Ac, 1, "", "", vec![]);
    wire(&mut p, pi, ep_pin(f201, 5), ep_pin(m201, 2), WireKind::Ac, 1, "", "", vec![[133.0, 236.0], [130.0, 236.0]]);
    wire(
        &mut p, pi, ep_pin(m201, 3), ep_pin(pe201, 0), WireKind::Pe, 1, "", "PE",
        vec![[185.0, 280.0], [185.0, 252.0]],
    );

    // Controllo inversione: due rami con mutuo consenso NC
    let xl = add(&mut p, pi, "morsetto", "XL201", "", 260.0, 30.0);
    let xn = add(&mut p, pi, "morsetto", "XN201", "", 380.0, 30.0);
    let f202 = add(&mut p, pi, "fusibile_1p", "F202", "6 A gG", 260.0, 70.0);
    let sb201 = add(&mut p, pi, "pulsante_nc", "SB201", "Arresto NC", 260.0, 110.0);
    let sb202 = add(&mut p, pi, "pulsante_na", "SB202", "Avanti NA", 260.0, 145.0);
    let sb203 = add(&mut p, pi, "pulsante_na", "SB203", "Indietro NA", 340.0, 145.0);
    let k202nc = add(&mut p, pi, "contatto_nc", "KM202", "21-22 · Interblocco", 260.0, 180.0);
    let k201nc = add(&mut p, pi, "contatto_nc", "KM201", "21-22 · Interblocco", 340.0, 180.0);
    let km201c = add(&mut p, pi, "bobina_contattore", "KM201", "Bobina avanti", 260.0, 220.0);
    let km202c = add(&mut p, pi, "bobina_contattore", "KM202", "Bobina indietro", 340.0, 220.0);
    wire(&mut p, pi, ep_pin(xl, 1), ep_pin(f202, 0), WireKind::Control, 1, "", "L", vec![]);
    wire(&mut p, pi, ep_pin(f202, 1), ep_pin(sb201, 0), WireKind::Control, 1, "", "", vec![]);
    wire(&mut p, pi, ep_pin(sb201, 1), ep_pin(sb202, 0), WireKind::Control, 1, "", "", vec![]);
    wire(
        &mut p, pi, ep_pin(sb201, 1), ep_pin(sb203, 0), WireKind::Control, 1, "", "",
        vec![[260.0, 132.0], [340.0, 132.0]],
    );
    wire(&mut p, pi, ep_pin(sb202, 1), ep_pin(k202nc, 0), WireKind::Control, 1, "", "", vec![]);
    wire(&mut p, pi, ep_pin(k202nc, 1), ep_pin(km201c, 0), WireKind::Control, 1, "", "", vec![]);
    wire(&mut p, pi, ep_pin(sb203, 1), ep_pin(k201nc, 0), WireKind::Control, 1, "", "", vec![]);
    wire(&mut p, pi, ep_pin(k201nc, 1), ep_pin(km202c, 0), WireKind::Control, 1, "", "", vec![]);
    wire(
        &mut p, pi, ep_pin(km201c, 1), ep_pin(km202c, 1), WireKind::Neutral, 1, "", "",
        vec![[260.0, 234.0], [340.0, 234.0]],
    );
    wire(
        &mut p, pi, ep_pin(km202c, 1), ep_pin(xn, 1), WireKind::Neutral, 1, "", "N",
        vec![[340.0, 236.0], [390.0, 236.0], [390.0, 42.0]],
    );

    // ---- Pagina 4: schema funzionale PLC e campo (A3) ----
    let pi = p.add_page("Schema funzionale · PLC e campo", PageKind::Funzionale);
    p.page_mut(pi).unwrap().description = "Alimentazione 24 V DC, PLC, HMI, modulo I/O remoto e strumentazione di campo su bus.".to_string();
    let ps1 = add(&mut p, pi, "alimentatore_dc", "PS1", "24 V DC 10 A", 60.0, 80.0);
    let hmi1 = add(&mut p, pi, "hmi", "HMI1", "Pannello operatore", 200.0, 40.0);
    let plc1 = add(&mut p, pi, "plc", "PLC1", "CPU + I/O 24 V DC", 200.0, 90.0);
    let io1 = add(&mut p, pi, "modulo_io", "IO1", "Modulo I/O remoto", 330.0, 90.0);
    let bus1 = add_scaled(&mut p, pi, "bus_campo", "BUS1", "Fieldbus / I/O", 250.0, 150.0, 7.0, 1.0);
    wire(
        &mut p, pi, ep_pin(ps1, 1), ep_pin(plc1, 1), WireKind::DcPlus, 2, "", "24 V DC",
        vec![[60.0, 116.0], [200.0, 116.0]],
    );
    wire(&mut p, pi, ep_pin(hmi1, 1), ep_pin(plc1, 0), WireKind::Data, 1, "", "Ethernet", vec![]);
    wire(
        &mut p, pi, ep_pin(plc1, 1), ep_pin(bus1, 0), WireKind::Data, 1, "", "BUS",
        vec![[200.0, 130.0], [250.0, 130.0]],
    );
    wire(
        &mut p, pi, ep_pin(io1, 1), ep_pin(bus1, 0), WireKind::Data, 1, "", "",
        vec![[330.0, 130.0], [250.0, 130.0]],
    );
    let field: [(&str, &str, &str, f32, &str); 8] = [
        ("sensore_pt100", "TT1", "Temperatura mandata", 110.0, "temp"),
        ("pressostato", "SP1", "Pressione impianto", 150.0, "press"),
        ("fine_corsa", "SQ1", "Fine corsa portone", 190.0, "fine"),
        ("encoder", "B1", "Encoder motore", 230.0, "enc"),
        ("trasduttore_pressione", "PT1", "Pressione 4-20 mA", 270.0, "pt"),
        ("elettrovalvola", "YV1", "Elettrovalvola", 310.0, "yv"),
        ("serranda_motorizzata", "M3", "Serranda motorizzata", 350.0, "ser"),
        ("trasduttore_portata", "FT1", "Portata 4-20 mA", 390.0, "ft"),
    ];
    for (sym, tag, label, x, _kind) in field {
        let id = add(&mut p, pi, sym, tag, label, x, 215.0);
        wire(
            &mut p, pi, ep_pin(id, 0), ep_pt(x, 150.0), WireKind::Signal, 1, "", "",
            vec![],
        );
    }
    txt(
        &mut p, pi, 250.0, 176.0,
        "Bus di campo / I/O 24 V DC — gli strumenti di campo sono collegati al bus (schema funzionale, non cablaggio di potenza).",
        2.05, false,
    );

    legend_page(&mut p, "Legenda simboli", PaperSize::A2);
    bilancia_page(&mut p, "Distinta componenti", PaperSize::A2);
    p
}

// ---------------------------------------------------------------------------
// 3. Fotovoltaico e accumulo
// ---------------------------------------------------------------------------

fn progetto_fotovoltaico() -> Project {
    let mut p = Project::new_empty("Impianto fotovoltaico con accumulo");
    p.client = "Utente Esempio".to_string();
    p.designer = "Studio Tecnico ElectCraft (esempio)".to_string();
    p.location = "Tetto residenziale, Italia".to_string();
    p.date = "2026-12-23".to_string();
    p.revision = "A".to_string();
    p.description = "Esempi CEI 0-21 / CEI 82-25: FV residenziale con inverter ibrido e batteria, retrofit AC-coupled, impianto trifase con cabina MT/BT, legenda e distinta.".to_string();

    // ---- Pagina 1: FV residenziale ibrido (A2) ----
    let pi = p.add_page("Unifilare FV residenziale con accumulo", PageKind::Fotovoltaico);
    {
        let page = p.page_mut(pi).unwrap();
        page.paper = PaperSize::A2;
        page.description = "Stringa PV 4 kWp -> quadro DC/sezionatore -> inverter ibrido 6 kW -> accumulo LFP 10 kWh; lato AC: MTD tipo B, SPD tipo 2, SPI/DDI CEI 0-21, M2 produzione, M1 scambio, rete e quadro generale utenza.".to_string();
    }
    let pv1 = add(&mut p, pi, "stringa_fotovoltaica", "PV1", "10 moduli 400 W · 4 kWp", 80.0, 45.0);
    let qs1 = add(&mut p, pi, "sezionatore_dc", "QS1", "Sezionatore DC 1000 V 32 A", 80.0, 110.0);
    let spd1 = add(&mut p, pi, "spd_dc", "SPD1", "SPD DC T2 1000 V", 35.0, 110.0);
    let pe1 = add(&mut p, pi, "collegamento_terra", "PE1", "", 35.0, 160.0);
    let inv1 = add(&mut p, pi, "inverter_ibrido", "INV1", "Inverter ibrido 6 kW 1~ · 2 MPPT", 80.0, 200.0);
    let bat1 = add(&mut p, pi, "banco_batterie", "BAT1", "Accumulo LFP 10 kWh · 48 V", 200.0, 240.0);
    wire(&mut p, pi, ep_pin(pv1, 0), ep_pin(qs1, 0), WireKind::DcPlus, 2, "2x6", "DC", vec![[78.0, 96.0]]);
    wire(
        &mut p, pi, ep_pin(spd1, 0), ep_pin(pv1, 0), WireKind::DcPlus, 1, "", "",
        vec![[35.0, 78.0], [78.0, 78.0], [78.0, 61.0]],
    );
    wire(&mut p, pi, ep_pin(spd1, 1), ep_pin(pe1, 0), WireKind::Pe, 1, "", "PE", vec![]);
    wire(
        &mut p, pi, ep_pin(qs1, 1), ep_pin(inv1, 0), WireKind::DcPlus, 2, "2x6", "",
        vec![[80.0, 150.0], [74.0, 150.0]],
    );
    wire(
        &mut p, pi, ep_pin(inv1, 3), ep_pin(bat1, 0), WireKind::DcPlus, 2, "2x35", "Batteria",
        vec![[98.0, 221.0], [200.0, 221.0]],
    );
    // AC chain at y=290, left to right: INV -> Q401 -> SPI -> M2 -> M1 -> Rete
    let q401 = add_rot(&mut p, pi, "mtd_2p", "Q401", "MTD 2P C32 30 mA tipo B", 140.0, 290.0, 90.0);
    let spi = add_rot(&mut p, pi, "spi_cei021", "SPI401", "SPI/DDI CEI 0-21", 190.0, 290.0, 90.0);
    let m2 = add_rot(&mut p, pi, "contatore_produzione", "M401", "M2 · Produzione", 245.0, 290.0, 90.0);
    let m1 = add_rot(&mut p, pi, "contatore_scambio", "M402", "M1 · Scambio", 320.0, 290.0, 90.0);
    let g1 = add_rot(&mut p, pi, "rete_bt", "G401", "Rete BT 230 V", 400.0, 290.0, 90.0);
    wire(
        &mut p, pi, ep_pin(inv1, 2), ep_pin(q401, 1), WireKind::Ac, 3, "3G6", "AC 230 V",
        vec![[80.0, 290.0], [123.0, 290.0]],
    );
    wire(&mut p, pi, ep_pin(q401, 0), ep_pin(spi, 1), WireKind::Ac, 3, "", "", vec![]);
    wire(&mut p, pi, ep_pin(spi, 0), ep_pin(m2, 1), WireKind::Ac, 3, "", "", vec![]);
    wire(&mut p, pi, ep_pin(m2, 0), ep_pin(m1, 1), WireKind::Ac, 3, "", "", vec![]);
    wire(&mut p, pi, ep_pin(m1, 0), ep_pin(g1, 0), WireKind::Ac, 3, "", "", vec![]);

    // SPD AC in parallelo (sul lato inverter, a monte di SPI)
    let spd2 = add(&mut p, pi, "spd_tipo2", "SPD2", "SPD AC T2 275 V", 165.0, 340.0);
    let pe2 = add(&mut p, pi, "collegamento_terra", "PE2", "", 165.0, 375.0);
    wire(&mut p, pi, ep_pin(spd2, 0), ep_pt(165.0, 290.0), WireKind::Ac, 1, "", "", vec![]);
    wire(&mut p, pi, ep_pin(spd2, 1), ep_pin(pe2, 0), WireKind::Pe, 1, "", "PE", vec![]);

    // DG utenza dal nodo tra M1 e M2 (punto 320? nodo a x=282, y=290)
    let q402 = add(&mut p, pi, "mtd_2p", "Q402", "DG · MTD 2P C32 30 mA tipo A", 280.0, 330.0);
    let qg = add(&mut p, pi, "quadro_principale", "QG401", "Quadro generale utenza", 280.0, 385.0);
    wire(
        &mut p, pi, ep_pt(280.0, 290.0), ep_pin(q402, 0), WireKind::Ac, 3, "", "Utenza",
        vec![],
    );
    wire(&mut p, pi, ep_pin(q402, 1), ep_pin(qg, 0), WireKind::Ac, 3, "", "", vec![]);

    txt(&mut p, pi, 30.0, 395.0, "Note CEI 0-21 / CEI 82-25", 2.6, true);
    txt(
        &mut p, pi, 30.0, 400.5,
        "SPI e DDI possono essere integrate nell'inverter fino a 11,08 kW complessivi (accumulo incluso) e non oltre 3 inverter; sopra vanno esterne. Sopra 20 kW il DDI ha dispositivo di backup.",
        2.0, false,
    );
    txt(
        &mut p, pi, 30.0, 405.0,
        "Differenziale lato AC: tipo B se l'inverter transformerless non dichiara compatibilità tipo A; SPD DC e AC sempre previsti. Sezionatore DC (anche integrato).",
        2.0, false,
    );

    // ---- Pagina 2: retrofit AC-coupled (A2) ----
    let pi = p.add_page("Unifilare FV AC-coupled e batteria", PageKind::Fotovoltaico);
    {
        let page = p.page_mut(pi).unwrap();
        page.paper = PaperSize::A2;
        page.description = "Inverter FV esistente + inverter batteria separato (AC coupled): due sorgenti in parallelo sul quadro utenza, contatori M2/M1 e protezioni dedicate.".to_string();
    }
    let pv2 = add(&mut p, pi, "stringa_fotovoltaica", "PV2", "Stringa esistente 4 kWp", 60.0, 45.0);
    let inv2 = add(&mut p, pi, "inverter_fv_monofase", "INV2", "Inverter FV esistente 4 kW 1~", 60.0, 110.0);
    wire(&mut p, pi, ep_pin(pv2, 0), ep_pin(inv2, 0), WireKind::DcPlus, 2, "2x6", "DC", vec![]);
    let q501 = add_rot(&mut p, pi, "mtd_2p", "Q501", "MTD 2P C20 30 mA tipo A", 100.0, 170.0, 90.0);
    wire(
        &mut p, pi, ep_pin(inv2, 2), ep_pin(q501, 1), WireKind::Ac, 3, "3G4", "",
        vec![[60.0, 170.0], [83.0, 170.0]],
    );
    // Battery inverter below
    let inv3 = add(&mut p, pi, "inverter_batteria", "INV3", "Inverter batteria 3 kW", 150.0, 225.0);
    let bat2 = add(&mut p, pi, "banco_batterie", "BAT2", "Accumulo 5 kWh", 150.0, 275.0);
    wire(&mut p, pi, ep_pin(inv3, 1), ep_pin(bat2, 0), WireKind::DcPlus, 2, "2x25", "DC batteria", vec![]);
    wire(
        &mut p, pi, ep_pin(inv3, 0), ep_pt(150.0, 170.0), WireKind::Ac, 3, "3G4", "AC batteria",
        vec![],
    );
    let q503 = add_rot(&mut p, pi, "mtd_2p", "Q503", "MTD 2P C20 30 mA tipo A", 185.0, 170.0, 90.0);
    wire(&mut p, pi, ep_pin(q501, 0), ep_pin(q503, 1), WireKind::Ac, 3, "", "", vec![]);
    let spd3 = add(&mut p, pi, "spd_tipo2", "SPD501", "SPD AC T2", 210.0, 225.0);
    let pe501 = add(&mut p, pi, "collegamento_terra", "PE501", "", 210.0, 260.0);
    wire(&mut p, pi, ep_pin(spd3, 0), ep_pt(210.0, 170.0), WireKind::Ac, 1, "", "", vec![]);
    wire(&mut p, pi, ep_pin(spd3, 1), ep_pin(pe501, 0), WireKind::Pe, 1, "", "PE", vec![]);
    let m2 = add_rot(&mut p, pi, "contatore_produzione", "M501", "M2 · Produzione", 245.0, 170.0, 90.0);
    let m1 = add_rot(&mut p, pi, "contatore_scambio", "M502", "M1 · Scambio", 300.0, 170.0, 90.0);
    let g1 = add_rot(&mut p, pi, "rete_bt", "G501", "Rete BT 230 V", 365.0, 170.0, 90.0);
    wire(&mut p, pi, ep_pin(q503, 0), ep_pin(m2, 1), WireKind::Ac, 3, "", "", vec![]);
    wire(&mut p, pi, ep_pin(m2, 0), ep_pin(m1, 1), WireKind::Ac, 3, "", "", vec![]);
    wire(&mut p, pi, ep_pin(m1, 0), ep_pin(g1, 0), WireKind::Ac, 3, "", "", vec![]);
    let q504 = add(&mut p, pi, "mtd_2p", "Q504", "DG · MTD 2P C32 30 mA tipo A", 270.0, 225.0);
    let qg = add(&mut p, pi, "quadro_principale", "QG501", "Quadro generale utenza", 270.0, 275.0);
    wire(&mut p, pi, ep_pt(270.0, 170.0), ep_pin(q504, 0), WireKind::Ac, 3, "", "Utenza", vec![]);
    wire(&mut p, pi, ep_pin(q504, 1), ep_pin(qg, 0), WireKind::Ac, 3, "", "", vec![]);
    txt(
        &mut p, pi, 30.0, 320.0,
        "Retrofit AC-coupled: l'inverter batteria è una seconda sorgente AC; servono protezioni dedicate, sezionamenti e contatori secondo CEI 0-21.",
        2.05, false,
    );

    // ---- Pagina 3: FV trifase con cabina MT/BT (A2) ----
    let pi = p.add_page("Unifilare FV trifase con cabina MT/BT", PageKind::Fotovoltaico);
    {
        let page = p.page_mut(pi).unwrap();
        page.paper = PaperSize::A2;
        page.description = "Campo FV 100 kWp con due stringhe da 50 kWp, quadro DC, inverter trifase 100 kW, MTD, SPI/DDI, M2/M1, trasformatore 0.4/20 kV 125 kVA e cabina MT.".to_string();
    }
    let pv3 = add(&mut p, pi, "stringa_fotovoltaica", "PV3", "Stringa Ovest 50 kWp", 55.0, 45.0);
    let pv4 = add(&mut p, pi, "stringa_fotovoltaica", "PV4", "Stringa Est 50 kWp", 105.0, 45.0);
    let qdc = add(&mut p, pi, "quadro_dc", "QDC3", "Quadro DC · 2 stringhe", 80.0, 110.0);
    let spd3 = add(&mut p, pi, "spd_dc", "SPD3", "SPD DC", 35.0, 110.0);
    let pe3 = add(&mut p, pi, "collegamento_terra", "PE3", "", 35.0, 160.0);
    let inv4 = add(&mut p, pi, "inverter_fv_trifase", "INV4", "Inverter 100 kW · 400 V 3~", 80.0, 180.0);
    wire(&mut p, pi, ep_pin(pv3, 0), ep_pin(qdc, 0), WireKind::DcPlus, 2, "2x10", "", vec![[52.0, 95.0], [70.0, 95.0]]);
    wire(&mut p, pi, ep_pin(pv4, 0), ep_pin(qdc, 0), WireKind::DcPlus, 2, "2x10", "", vec![[102.0, 95.0], [90.0, 95.0]]);
    wire(&mut p, pi, ep_pin(spd3, 0), ep_pt(35.0, 95.0), WireKind::DcPlus, 1, "", "", vec![]);
    wire(&mut p, pi, ep_pin(spd3, 1), ep_pin(pe3, 0), WireKind::Pe, 1, "", "PE", vec![]);
    wire(
        &mut p, pi, ep_pin(qdc, 1), ep_pin(inv4, 0), WireKind::DcPlus, 2, "2x16", "DC",
        vec![[80.0, 145.0], [74.2, 145.0]],
    );
    // AC chain at y=260: INV -> Q601 -> SPI -> M2 -> M1 -> T601 -> Q602 -> Rete MT
    let q601 = add_rot(&mut p, pi, "mccb_4p", "Q601", "MCCB 4P 200 A · 36 kA", 150.0, 260.0, 90.0);
    let spi = add_rot(&mut p, pi, "spi_cei021", "SPI601", "SPI/DDI CEI 0-21", 205.0, 260.0, 90.0);
    let m2 = add_rot(&mut p, pi, "contatore_produzione", "M601", "M2 · Produzione", 260.0, 260.0, 90.0);
    let m1 = add_rot(&mut p, pi, "contatore_scambio", "M602", "M1 · Scambio", 320.0, 260.0, 90.0);
    let tr = add_rot(&mut p, pi, "trasformatore", "T601", "Trafo 0.4/20 kV · 125 kVA · uk 6%", 405.0, 260.0, 90.0);
    let q602 = add_rot(&mut p, pi, "interruttore_mt", "Q602", "Interruttore MT 20 kV", 485.0, 260.0, 90.0);
    let g1 = add_rot(&mut p, pi, "rete_mt", "G601", "Rete MT 20 kV", 555.0, 260.0, 90.0);
    wire(&mut p, pi, ep_pin(inv4, 2), ep_pin(q601, 1), WireKind::Ac, 3, "4x50", "AC 400 V", vec![[80.0, 260.0], [133.0, 260.0]]);
    wire(&mut p, pi, ep_pin(q601, 0), ep_pin(spi, 1), WireKind::Ac, 3, "", "", vec![]);
    wire(&mut p, pi, ep_pin(spi, 0), ep_pin(m2, 1), WireKind::Ac, 3, "", "", vec![]);
    wire(&mut p, pi, ep_pin(m2, 0), ep_pin(m1, 1), WireKind::Ac, 3, "", "", vec![]);
    wire(&mut p, pi, ep_pin(m1, 0), ep_pin(tr, 1), WireKind::Ac, 3, "", "", vec![]);
    wire(&mut p, pi, ep_pin(tr, 0), ep_pin(q602, 1), WireKind::Ac, 3, "MT 20 kV", "", vec![]);
    wire(&mut p, pi, ep_pin(q602, 0), ep_pin(g1, 0), WireKind::Ac, 3, "", "", vec![]);
    let spd6 = add(&mut p, pi, "spd_tipo2", "SPD601", "SPD AC T2 440 V", 180.0, 315.0);
    let pe6 = add(&mut p, pi, "collegamento_terra", "PE601", "", 180.0, 350.0);
    wire(&mut p, pi, ep_pin(spd6, 0), ep_pt(180.0, 260.0), WireKind::Ac, 1, "", "", vec![]);
    wire(&mut p, pi, ep_pin(spd6, 1), ep_pin(pe6, 0), WireKind::Pe, 1, "", "PE", vec![]);
    txt(
        &mut p, pi, 30.0, 385.0,
        "Impianto trifase in MT (CEI 0-16): cabina di trasformazione 0.4/20 kV, protezioni MT e SPI/DDI secondo CEI 0-21; Icc a monte del trafo da verificare.",
        2.05, false,
    );

    legend_page(&mut p, "Legenda simboli", PaperSize::A2);
    bilancia_page(&mut p, "Distinta componenti", PaperSize::A2);
    p
}

// ---------------------------------------------------------------------------
// 4. Catalogo completo dei simboli, una tavola per categoria
// ---------------------------------------------------------------------------

pub fn catalog_project() -> Project {
    let mut p = Project::new_empty("Catalogo simboli ElectCraft");
    p.client = "ElectCraft".to_string();
    p.designer = "Libreria simboli interna".to_string();
    p.date = "2026-12-23".to_string();
    p.revision = "A".to_string();
    p.description = "Catalogo completo di tutti i simboli disponibili, ordinati per categoria. Ogni simbolo riporta id stabile e nome.".to_string();

    for cat in Category::ALL {
        let defs: Vec<&symbols::SymbolDef> = symbols::symbols_in_category(cat);
        if defs.is_empty() {
            continue;
        }
        let cols = 8usize;
        const ROWS_PER_PAGE: usize = 6;
        let per_page = cols * ROWS_PER_PAGE;
        let chunks: Vec<&[&symbols::SymbolDef]> = defs.chunks(per_page).collect();
        for (chunk_i, chunk) in chunks.iter().enumerate() {
            let suffix = if chunks.len() > 1 {
                format!(" ({}/{})", chunk_i + 1, chunks.len())
            } else {
                String::new()
            };
            let pi = p.add_page(
                format!("Catalogo · {}{}", cat.label_it(), suffix),
                PageKind::Funzionale,
            );
            {
                let page = p.page_mut(pi).unwrap();
                page.paper = PaperSize::A2;
                page.description = format!(
                    "Catalogo simboli: {} ({} simboli) · riferimenti CEI 3-14/3-15/3-19/3-20/3-23",
                    cat.label_it(),
                    defs.len()
                );
            }
            let x0 = 32.0f32;
            let x1 = 562.0f32;
            let cell_w = (x1 - x0) / cols as f32;
            let y0 = 38.0f32;
            let cell_h = 49.0f32;
            for (i, def) in chunk.iter().enumerate() {
                let col = i % cols;
                let row = i / cols;
                let x = x0 + cell_w * (col as f32 + 0.5);
                let y = y0 + cell_h * (row as f32 + 0.5) - 6.0;
                let el = Element::new(0, def.id, x, y)
                    .with_tag(def.id)
                    .with_label(def.name);
                p.add_element(pi, el);
            }
            txt(
                &mut p, pi, x0, 354.0,
                &format!(
                    "{} · {} simboli · id stabili e univoci (usati nei file .ecsch)",
                    cat.label_it().to_uppercase(),
                    defs.len()
                ),
                2.4, true,
            );
        }
    }
    p
}

fn progetto_universita() -> Project {
    let mut p = Project::new_empty("Quadro elettrico edificio universitario");
    p.client = "Università (esempio didattico)".to_string();
    p.designer = "Studio Tecnico ElectCraft (esempio)".to_string();
    p.location = "Edificio didattico - distribuzione BT".to_string();
    p.date = "2026-12-23".to_string();
    p.revision = "A".to_string();
    p.description = "Esempio ispirato agli schemi unifilari di un edificio universitario: quadro generale con misure, SPD, sgancio di emergenza, gruppo elettrogeno e interblocco; quadro illuminazione KNX/DALI; legenda e distinta.".to_string();

    // ---- Pagina 1: quadro generale QG (A2) ----
    let pi = p.add_page("Unifilare quadro generale QG", PageKind::Unifilare);
    {
        let page = p.page_mut(pi).unwrap();
        page.paper = PaperSize::A2;
        page.show_characteristics = true;
        page.description = "Distribuzione BT 400/230 V da partenza fornitura: contatore ente, QG0, sbarra, partenze illuminazione/FM/UTA/ascensore/presa/UPS, sgancio di emergenza, SPD, terra, gruppo elettrogeno con interblocco meccanico, misure e tabella caratteristiche per circuito nel cartiglio.".to_string();
    }
    let p0 = add(&mut p, pi, "partenza_fornitura", "P0", "Partenza fornitura distributore", 75.0, 35.0);
    let m0 = add(&mut p, pi, "contatore_ente", "M0", "Contatore ente distributore", 75.0, 75.0);
    let qg0 = add(&mut p, pi, "mccb_4p", "QG0", "MCCB 4P 320 A · 36 kA", 75.0, 110.0);
    let sb = add_scaled(&mut p, pi, "sbarra_bt", "SB1", "", 300.0, 160.0, 9.0, 1.0);
    wire(&mut p, pi, ep_pin(p0, 1), ep_pin(m0, 0), WireKind::Ac, 3, "", "Fornitura", vec![]);
    wire(&mut p, pi, ep_pin(m0, 1), ep_pin(qg0, 0), WireKind::Ac, 4, "4x185", "", vec![]);
    wire(&mut p, pi, ep_pin(qg0, 1), ep_pin(sb, 2), WireKind::Ac, 4, "", "QG0", vec![]);

    let spd = add(&mut p, pi, "spd_tipo12", "F0", "SPD T1+2 · 25 kA", 35.0, 200.0);
    let pe1 = add(&mut p, pi, "barra_terra", "PE1", "Barra equipotenziale", 35.0, 230.0);
    let pe2 = add(&mut p, pi, "dispersore_terra", "PE2", "Dispersore di terra", 35.0, 260.0);
    wire(
        &mut p, pi, ep_pin(sb, 0), ep_pin(spd, 0), WireKind::Pe, 1, "", "",
        vec![[30.0, 185.0]],
    );
    wire(&mut p, pi, ep_pin(spd, 1), ep_pin(pe1, 0), WireKind::Pe, 1, "", "", vec![]);
    wire(&mut p, pi, ep_pin(pe1, 1), ep_pin(pe2, 0), WireKind::Pe, 1, "", "", vec![]);

    // strumenti di misura (blocco misure in alto a destra)
    let v1 = add(&mut p, pi, "voltmetro", "V1", "Voltmetro 400 V", 500.0, 50.0);
    let a1 = add(&mut p, pi, "amperometro_con_ta", "A1", "Amperometro con TA", 500.0, 95.0);
    let hz1 = add(&mut p, pi, "frequenzimetro_con_ta", "HZ1", "Frequenzimetro con TA", 500.0, 140.0);
    let mult = add(&mut p, pi, "multimetro", "MULT1", "Multimetro di quadro", 500.0, 185.0);
    let _ = (v1, a1, hz1, mult);
    txt(&mut p, pi, 410.0, 28.0, "Misure di quadro: V, A, Hz, multimetro", 2.2, true);

    // Partenze dai tap 1..8 (x = 120, 165, 210, 255, 300, 345, 390, 435)
    let q1 = add(&mut p, pi, "mtd_2p", "Q1", "C16 2P 30mA tipo A", 120.0, 205.0);
    let ql1 = add(&mut p, pi, "quadro_elettrico", "QL1", "Quadro illuminazione", 120.0, 250.0);
    wire(&mut p, pi, ep_pin(sb, 3), ep_pin(q1, 0), WireKind::Ac, 3, "", "", vec![]);
    wire(&mut p, pi, ep_pin(q1, 1), ep_pin(ql1, 0), WireKind::Ac, 3, "3G6", "Illuminazione", vec![]);

    let q2 = add(&mut p, pi, "mtd_2p", "Q2", "C16 2P 30mA tipo A", 165.0, 205.0);
    let qp1 = add(&mut p, pi, "quadro_elettrico", "QP1", "Quadro FM e prese", 165.0, 250.0);
    wire(&mut p, pi, ep_pin(sb, 4), ep_pin(q2, 0), WireKind::Ac, 3, "", "", vec![]);
    wire(&mut p, pi, ep_pin(q2, 1), ep_pin(qp1, 0), WireKind::Ac, 3, "3G4", "FM e prese", vec![]);

    let q3 = add(&mut p, pi, "mccb_3p", "Q3", "MCCB 3P 100 A · 25 kA", 210.0, 205.0);
    let quta = add(&mut p, pi, "quadro_elettrico", "QUTA", "Quadro UTA e fan coil", 210.0, 250.0);
    wire(&mut p, pi, ep_pin(sb, 5), ep_pin(q3, 0), WireKind::Ac, 3, "", "", vec![]);
    wire(&mut p, pi, ep_pin(q3, 1), ep_pin(quta, 0), WireKind::Ac, 3, "3x35", "UTA", vec![]);

    let q4 = add(&mut p, pi, "mccb_3p", "Q4", "MCCB 3P 63 A · 25 kA", 255.0, 205.0);
    let mot = add(&mut p, pi, "motore_trifase", "M1", "Ascensore 15 kW · 400 V", 255.0, 250.0);
    wire(&mut p, pi, ep_pin(sb, 6), ep_pin(q4, 0), WireKind::Ac, 3, "", "", vec![]);
    wire(&mut p, pi, ep_pin(q4, 1), ep_pin(mot, 0), WireKind::Ac, 3, "3x16", "Ascensore", vec![]);

    let q5 = add(&mut p, pi, "mtd_4p", "Q5", "MTD 4P 63 A 300 mA tipo A", 300.0, 205.0);
    let presa = add(&mut p, pi, "presa_interbloccata", "P1", "Presa interbloccata 3P+N+T 63 A", 300.0, 250.0);
    wire(&mut p, pi, ep_pin(sb, 7), ep_pin(q5, 0), WireKind::Ac, 3, "", "", vec![]);
    wire(&mut p, pi, ep_pin(q5, 1), ep_pin(presa, 0), WireKind::Ac, 3, "5G16", "Presa P1", vec![]);

    let q6 = add(&mut p, pi, "mccb_3p", "Q6", "MCCB 3P 125 A · 25 kA", 345.0, 205.0);
    let ups = add(&mut p, pi, "ups", "UPS1", "UPS ausiliari 20 kVA", 345.0, 250.0);
    wire(&mut p, pi, ep_pin(sb, 8), ep_pin(q6, 0), WireKind::Ac, 3, "", "", vec![]);
    wire(&mut p, pi, ep_pin(q6, 1), ep_pin(ups, 0), WireKind::Ac, 3, "3x25", "UPS ausiliari", vec![]);

    let f1 = add(&mut p, pi, "fusibile_1p", "F1", "Fusibile 4 A · sgancio", 390.0, 200.0);
    let y1 = add(&mut p, pi, "bobina_sgancio", "Y1", "Sgancio di emergenza", 390.0, 245.0);
    let sb1 = add(&mut p, pi, "pulsante_emergenza", "SB1", "Pulsante fungo NC", 430.0, 245.0);
    wire(&mut p, pi, ep_pin(sb, 9), ep_pin(f1, 0), WireKind::Ac, 1, "", "Sgancio", vec![]);
    wire(&mut p, pi, ep_pin(f1, 1), ep_pin(y1, 0), WireKind::Ac, 1, "", "", vec![]);
    wire(&mut p, pi, ep_pin(sb1, 1), ep_pin(y1, 0), WireKind::Ac, 1, "", "", vec![[430.0, 235.0], [390.0, 235.0]]);

    // Gruppo elettrogeno con interblocco meccanico
    let inter = add(&mut p, pi, "interblocco_meccanico", "Q7", "Interblocco meccanico rete/GE", 480.0, 210.0);
    let ge = add(&mut p, pi, "gruppo_elettrogeno", "GE1", "Gruppo elettrogeno 250 kVA", 480.0, 250.0);
    let chiave = add(&mut p, pi, "chiave", "S1", "Chiave rete/GE", 540.0, 210.0);
    wire(
        &mut p, pi, ep_pin(sb, 11), ep_pin(inter, 0), WireKind::Ac, 3, "", "Rete/GE",
        vec![[480.0, 185.0], [471.2, 185.0]],
    );
    wire(
        &mut p, pi, ep_pin(inter, 2), ep_pin(ge, 0), WireKind::Ac, 3, "", "",
        vec![[471.2, 230.0], [480.0, 230.0]],
    );
    let _ = chiave;

    // Technical fields for the optional characteristic table (Italian
    // captions and per-circuit values, like the university single-line
    // diagrams).
    set_fields(&mut p, pi, "QG0", &[
        ("Descrizione", "GENERALE DI QUADRO"),
        ("Potenza", "136"), ("Ib", "222"), ("CosFi", "0,9"), ("Coeff. contemporaneità", "80"),
        ("Schema funzionale", "QD"), ("Marca", "BTicino"), ("Modello", "T744F320"),
        ("Esecuzione", "Esecuzione Fissa"), ("Tipologia", "MagnetoTermico"),
        ("In", "320/256/320"), ("Im", "3200/1600/3200"), ("P.d.I.", "36"), ("Curva", "N.C."),
        ("Id / Classe", "---"), ("Polarità", "Quadripolare"), ("Caduta di tensione", "0,01"),
        ("Voltmetro/Amperometro", "V1 · A1"), ("Cavo", "---"), ("Lunghezza", "---"),
        ("Posa", "---"), ("K correttivi", "---"), ("Sezione", "---"), ("Portata (Iz)", "---"),
    ]);
    set_fields(&mut p, pi, "F0", &[
        ("Descrizione", "SCARICATORE"),
        ("Potenza", "0"), ("Ib", "0"), ("CosFi", "---"), ("Coeff. contemporaneità", "100"),
        ("Marca", "DEHN"), ("Modello", "Classe II - DG M TNS CI 275 Up 1.5 kV"),
        ("Esecuzione", "Esecuzione Fissa"), ("Tipologia", "Limitatore SPD"),
        ("In", "---"), ("Im", "---"), ("P.d.I.", "25"), ("Curva", "---"),
        ("Id / Classe", "---"), ("Polarità", "Quadripolare"), ("Caduta di tensione", "0,01"),
        ("Cavo", "---"), ("Lunghezza", "---"), ("Posa", "---"), ("K correttivi", "---"),
        ("Sezione", "---"), ("Portata (Iz)", "---"),
    ]);
    set_fields(&mut p, pi, "Q1", &[
        ("Descrizione", "ALIMENTAZIONE QUADRO ILLUMINAZIONE"),
        ("Potenza", "3"), ("Ib", "14,5"), ("CosFi", "0,9"), ("Coeff. contemporaneità", "100"),
        ("Marca", "BTicino"), ("Modello", "Btdin 2P C16 30mA A"), ("Esecuzione", "Esecuzione Fissa"),
        ("Tipologia", "MagnetoTermicoDiff."), ("In", "---/---/16"), ("Im", "---/---/160"),
        ("P.d.I.", "6"), ("Curva", "C"), ("Id / Classe", "0,03 - Cl. A"), ("Polarità", "Monofase"),
        ("Caduta di tensione", "0,63"), ("Cavo", "FG16OM16"), ("Lunghezza", "20"),
        ("Posa", "143/3M13_/30/0,8"), ("K correttivi", "0,800"), ("Sezione", "3G2,5"), ("Portata (Iz)", "24"),
    ]);
    set_fields(&mut p, pi, "Q2", &[
        ("Descrizione", "FM E PRESE"),
        ("Potenza", "3"), ("Ib", "14,5"), ("CosFi", "0,9"), ("Coeff. contemporaneità", "100"),
        ("Marca", "BTicino"), ("Modello", "Btdin 2P C16 30mA A"), ("Esecuzione", "Esecuzione Fissa"),
        ("Tipologia", "MagnetoTermicoDiff."), ("In", "---/---/16"), ("Im", "---/---/160"),
        ("P.d.I.", "6"), ("Curva", "C"), ("Id / Classe", "0,03 - Cl. A"), ("Polarità", "Monofase"),
        ("Caduta di tensione", "0,71"), ("Cavo", "FG16OM16"), ("Lunghezza", "23"),
        ("Posa", "143/3M13_/30/0,8"), ("K correttivi", "0,800"), ("Sezione", "3G2,5"), ("Portata (Iz)", "24"),
    ]);
    set_fields(&mut p, pi, "Q3", &[
        ("Descrizione", "QUADRO UTA E FAN COIL"),
        ("Potenza", "32"), ("Ib", "53"), ("CosFi", "0,9"), ("Coeff. contemporaneità", "100"),
        ("Marca", "BTicino"), ("Modello", "T714E100"), ("Esecuzione", "Esecuzione Fissa"),
        ("Tipologia", "MagnetoTermico"), ("In", "100/---/100"), ("Im", "1000/---/1000"),
        ("P.d.I.", "25"), ("Curva", "N.C."), ("Id / Classe", "---"), ("Polarità", "Trifase"),
        ("Caduta di tensione", "0,80"), ("Cavo", "FG16OM16"), ("Lunghezza", "26"),
        ("Posa", "143/3M13_/30/0,8"), ("K correttivi", "0,800"), ("Sezione", "3x35"), ("Portata (Iz)", "80"),
    ]);
    set_fields(&mut p, pi, "Q4", &[
        ("Descrizione", "ASCENSORE"),
        ("Potenza", "15"), ("Ib", "28"), ("CosFi", "0,85"), ("Coeff. contemporaneità", "100"),
        ("Marca", "BTicino"), ("Modello", "T714E63"), ("Esecuzione", "Esecuzione Fissa"),
        ("Tipologia", "MagnetoTermico"), ("In", "63/---/63"), ("Im", "630/---/630"),
        ("P.d.I.", "25"), ("Curva", "N.C."), ("Id / Classe", "---"), ("Polarità", "Trifase"),
        ("Caduta di tensione", "0,85"), ("Cavo", "FG16OM16"), ("Lunghezza", "29"),
        ("Posa", "143/3M13_/30/0,8"), ("K correttivi", "0,800"), ("Sezione", "3x16"), ("Portata (Iz)", "80"),
    ]);
    set_fields(&mut p, pi, "Q5", &[
        ("Descrizione", "PRESA INTERBLOCCATA"),
        ("Potenza", "20"), ("Ib", "32"), ("CosFi", "0,9"), ("Coeff. contemporaneità", "100"),
        ("Marca", "BTicino"), ("Modello", "Btdin 4P 63A 300mA A"), ("Esecuzione", "Esecuzione Fissa"),
        ("Tipologia", "MagnetoTermicoDiff."), ("In", "---/---/63"), ("Im", "---/---/630"),
        ("P.d.I.", "6"), ("Curva", "C"), ("Id / Classe", "0,3 - Cl. A"), ("Polarità", "Quadripolare"),
        ("Caduta di tensione", "1,08"), ("Cavo", "FG16OM16"), ("Lunghezza", "35"),
        ("Posa", "143/3M13_/30/1"), ("K correttivi", "0,800"), ("Sezione", "5G16"), ("Portata (Iz)", "80"),
    ]);
    set_fields(&mut p, pi, "Q6", &[
        ("Descrizione", "UPS AUSILIARI"),
        ("Potenza", "20"), ("Ib", "32"), ("CosFi", "0,9"), ("Coeff. contemporaneità", "100"),
        ("Marca", "BTicino"), ("Modello", "T714E125"), ("Esecuzione", "Esecuzione Fissa"),
        ("Tipologia", "MagnetoTermico"), ("In", "125/---/125"), ("Im", "1250/---/1250"),
        ("P.d.I.", "25"), ("Curva", "N.C."), ("Id / Classe", "---"), ("Polarità", "Trifase"),
        ("Caduta di tensione", "1,12"), ("Cavo", "FG16OM16"), ("Lunghezza", "40"),
        ("Posa", "143/3M13_/30/1"), ("K correttivi", "0,800"), ("Sezione", "3x25"), ("Portata (Iz)", "80"),
    ]);
    set_fields(&mut p, pi, "F1", &[
        ("Descrizione", "SGANCIO DI EMERGENZA"),
        ("Potenza", "0"), ("Ib", "0"), ("CosFi", "---"), ("Coeff. contemporaneità", "100"),
        ("Marca", "BTicino"), ("Modello", "Fusibile 4 A gG 10x38"), ("Esecuzione", "Esecuzione Fissa"),
        ("Tipologia", "Fusibile"), ("In", "---/---/4"), ("Im", "---"), ("P.d.I.", "50"),
        ("Curva", "gG"), ("Id / Classe", "---"), ("Polarità", "Monofase"),
        ("Caduta di tensione", "0,02"), ("Cavo", "---"), ("Lunghezza", "---"),
        ("Posa", "---"), ("K correttivi", "---"), ("Sezione", "---"), ("Portata (Iz)", "---"),
    ]);

    txt(&mut p, pi, 18.0, 275.5, "Note: QG 400/230 V · SPD T1+2 · sgancio di emergenza · interblocco rete/GE · verificare Icc, sezioni e caduta di tensione (CEI 64-8).", 1.9, false);

    // ---- Pagina 2: quadro illuminazione KNX/DALI (A3) ----
    let pi = p.add_page("Unifilare illuminazione KNX/DALI", PageKind::Unifilare);
    {
        let page = p.page_mut(pi).unwrap();
        page.paper = PaperSize::A3;
        page.description = "Quadro illuminazione con alimentatore KNX, accoppiatore, gateway KNX e DALI, attuatori, interruttore orario e crepuscolare, luci e proiettori.".to_string();
    }
    let ql = add(&mut p, pi, "quadro_elettrico", "QL2", "Quadro illuminazione", 70.0, 55.0);
    let sb2 = add_scaled(&mut p, pi, "sbarra_bt", "SB2", "", 220.0, 120.0, 6.0, 1.0);
    wire(&mut p, pi, ep_pin(ql, 1), ep_pin(sb2, 2), WireKind::Ac, 3, "", "QL2", vec![]);

    let al = add(&mut p, pi, "alimentatore_knx", "AL1", "Alimentatore KNX 30 V DC", 100.0, 175.0);
    let acc = add(&mut p, pi, "accoppiatore_knx", "ACC1", "Accoppiatore KNX", 130.0, 175.0);
    let gw = add(&mut p, pi, "gateway_knx", "GW1", "Gateway KNX", 160.0, 175.0);
    let dali = add(&mut p, pi, "gateway_dali", "GW2", "Gateway DALI", 190.0, 175.0);
    for (i, id) in [al, acc, gw, dali].iter().enumerate() {
        wire(&mut p, pi, ep_pin(sb2, 3 + i), ep_pin(*id, 0), WireKind::Control, 2, "BUS", "KNX/DALI", vec![]);
    }
    let io = add(&mut p, pi, "modulo_io", "IO1", "Attuatore luci KNX 4 canali", 220.0, 175.0);
    let l1 = add(&mut p, pi, "lampada", "D1", "Luci uffici 1", 220.0, 250.0);
    wire(&mut p, pi, ep_pin(sb2, 7), ep_pin(io, 0), WireKind::Control, 2, "", "Attuatore", vec![]);
    wire(&mut p, pi, ep_pin(io, 1), ep_pin(l1, 0), WireKind::Ac, 2, "", "Luci uffici", vec![]);
    let s1 = add(&mut p, pi, "interruttore_orario", "S2", "Interruttore orario", 250.0, 175.0);
    let le = add(&mut p, pi, "lampada_emergenza", "LE1", "Luci emergenza", 250.0, 250.0);
    wire(&mut p, pi, ep_pin(sb2, 8), ep_pin(s1, 0), WireKind::Ac, 2, "", "", vec![]);
    wire(&mut p, pi, ep_pin(s1, 1), ep_pin(le, 0), WireKind::Ac, 2, "", "Emergenza", vec![]);
    let s2 = add(&mut p, pi, "interruttore_crepuscolare", "S3", "Interruttore crepuscolare", 280.0, 175.0);
    let faro = add(&mut p, pi, "faro", "D2", "Proiettore esterno", 280.0, 250.0);
    wire(&mut p, pi, ep_pin(sb2, 9), ep_pin(s2, 0), WireKind::Ac, 2, "", "", vec![]);
    wire(&mut p, pi, ep_pin(s2, 1), ep_pin(faro, 0), WireKind::Ac, 2, "", "Esterno", vec![]);
    let rel_diff = add(&mut p, pi, "rele_differenziale", "KD1", "Relè differenziale con toroide", 320.0, 175.0);
    let _ = rel_diff;

    txt(&mut p, pi, 18.0, 270.0, "Schema illuminazione: bus KNX/DALI, attuatori, comandi orario e crepuscolare, luci di emergenza.", 2.1, false);
    txt(&mut p, pi, 18.0, 274.5, "Gli apparecchi di classe II e i simboli di estraibile sono nella legenda e nella palette.", 2.0, false);

    legend_page(&mut p, "Legenda simboli", PaperSize::A2);
    bilancia_page(&mut p, "Distinta componenti", PaperSize::A2);
    p
}

pub fn sample_projects() -> Vec<Sample> {
    vec![
        Sample {
            id: "civile",
            file_name: "civile_appartamento.ecsch",
            title: "Impianto elettrico appartamento",
            description: "Schema unifilare, multifilare (luce commutata e presa), legenda e distinta",
            project: progetto_civile(),
        },
        Sample {
            id: "industriale",
            file_name: "industriale_quadro.ecsch",
            title: "Cabina MT/BT e quadro generale industriale",
            description: "Cabina 20/0.4 kV, quadro generale, avvio diretto, inversione di marcia, PLC, legenda e distinta",
            project: progetto_industriale(),
        },
        Sample {
            id: "fotovoltaico",
            file_name: "fotovoltaico_accumulo.ecsch",
            title: "Impianto fotovoltaico con accumulo",
            description: "FV residenziale ibrido con batteria, retrofit AC-coupled, FV trifase con cabina MT/BT, legenda e distinta",
            project: progetto_fotovoltaico(),
        },
        Sample {
            id: "universita",
            file_name: "universita_quadro.ecsch",
            title: "Quadro elettrico edificio universitario",
            description: "Quadro generale con misure, SPD, sgancio emergenza, GE/interblocco; illuminazione KNX/DALI; legenda e distinta",
            project: progetto_universita(),
        },
        Sample {
            id: "catalogo",
            file_name: "catalogo_simboli.ecsch",
            title: "Catalogo simboli ElectCraft",
            description: "Tutti i simboli della libreria ordinati per categoria, con id stabile e nome",
            project: catalog_project(),
        },
    ]
}

pub fn sample_project(id: &str) -> Option<Project> {
    sample_projects()
        .into_iter()
        .find(|s| s.id == id)
        .map(|s| s.project)
}

/// Empty project template used by `File -> Nuovo`.
pub fn empty_project() -> Project {
    let mut p = Project::new_empty("Nuovo progetto elettrico");
    p.date = "2026-12-23".to_string();
    let pi = p.add_page("Schema unifilare", PageKind::Unifilare);
    p.page_mut(pi).unwrap().paper = PaperSize::A3;
    p
}
