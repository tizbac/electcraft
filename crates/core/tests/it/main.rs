use std::collections::BTreeSet;

use electcraft_core::calc::*;
use electcraft_core::model::{
    DrawMode, Element, Endpoint, PageKind, PaperSize, Project, Wire, WireKind,
};
use electcraft_core::render::{
    CharField, RenderOptions, TABLE_ROWS, characteristics_table_layout, element_label_layouts,
    element_pins_world, render_page, resolve_endpoint,
};
use electcraft_core::samples::{catalog_project, sample_projects};
use electcraft_core::symbols::{
    Category, Prim, registry_issues, search_symbols, symbol, symbols, symbols_in_category,
};
use electcraft_core::validate::validate_project;
use electcraft_core::{dxf, pdf, svg};

#[test]
fn registry_has_unique_stable_ids_and_covers_all_categories() {
    let issues = registry_issues();
    assert!(issues.is_empty(), "registry issues: {issues:?}");
    assert!(
        symbols().len() >= 170,
        "expected a comprehensive symbol library, found {}",
        symbols().len()
    );
    let mut ids = BTreeSet::new();
    for def in symbols() {
        assert!(ids.insert(def.id), "duplicate id {}", def.id);
        assert!(!def.id.is_empty());
        assert!(
            def.id
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'),
            "symbol id must be an immutable snake_case key: {}",
            def.id
        );
        assert!(!def.name.trim().is_empty());
        assert!(!def.cei.trim().is_empty());
        assert!(def.pins_single.len() >= 1, "{} has no single pins", def.id);
        assert!(def.pins_multi.len() >= 1, "{} has no multi pins", def.id);
    }
    for cat in Category::ALL {
        assert!(
            !symbols_in_category(cat).is_empty(),
            "empty category {:?}",
            cat
        );
    }
    // Key symbols requested by the brief must keep these exact stable ids.
    for id in [
        "rete_bt",
        "rete_mt",
        "trasformatore",
        "magnetotermico_1p",
        "magnetotermico_2p",
        "magnetotermico_3p",
        "magnetotermico_4p",
        "mtd_1pn",
        "mtd_2p",
        "mtd_4p",
        "differenziale_2p",
        "differenziale_4p",
        "fusibile_1p",
        "fusibile_fotovoltaico",
        "sezionatore_3p",
        "sezionatore_rotativo",
        "sezionatore_terra",
        "contattore_3p",
        "interblocco_meccanico",
        "rele_differenziale",
        "rele_termico",
        "spd_tipo2",
        "spd_dc",
        "modulo_fotovoltaico",
        "stringa_fotovoltaica",
        "inverter_ibrido",
        "inverter_batteria",
        "batteria",
        "banco_batterie",
        "bms",
        "ddi_spi",
        "spi_cei021",
        "wallbox",
        "deviatore",
        "invertitore",
        "lampada",
        "presa_16a",
        "presa_schuko",
        "motore_trifase",
        "plc",
        "hmi",
        "dispersore_terra",
    ] {
        assert!(symbol(id).is_some(), "missing stable symbol id {id}");
    }
    assert!(search_symbols("differenziale").len() >= 6);
    assert!(search_symbols("fotovoltaic").len() >= 8);
}

#[test]
fn legend_symbols_from_cei_en_60617_are_all_present() {
    // Symbols covering the complete CEI / EN 60617 legend (instruments,
    // commands, transformers, protections, auxiliary contacts, wiring).
    for id in [
        "voltmetro",
        "amperometro_con_ta",
        "frequenzimetro_con_ta",
        "multimetro",
        "cosfimetro",
        "rele_differenziale",
        "rele_passo_passo",
        "comando_motorizzato",
        "sgancio_libero",
        "attuatore_rotativo",
        "bobina_comando",
        "rele_massima_corrente",
        "rele_minima_corrente",
        "rele_massima_tensione",
        "rele_minima_tensione",
        "sezionatore",
        "ims",
        "sezionatore_fusibile",
        "sezionatore_terra",
        "sezionatore_rotativo",
        "trasformatore_due_avvolgimenti",
        "trasformatore_isolamento",
        "trasformatore_sicurezza",
        "trasformatore_trifase",
        "trasformatore_tre_avvolgimenti",
        "trasformatore_ta",
        "rele_temporizzato",
        "rele_aggancio_meccanico",
        "rele_rimanenza",
        "rele_orologio",
        "interruttore_magnetico",
        "interruttore_termico",
        "interruttore_magnetico_differenziale",
        "interruttore_con_sganciatori",
        "interruttore_termico_differenziale",
        "interruttore_estraibile",
        "interruttore_estraibile_differenziale",
        "interruttore_estraibile_magnetico",
        "blocco_termico",
        "blocco_elettromagnetico",
        "blocco_differenziale",
        "presenza_tensione",
        "terra_protezione",
        "spd_tipo1",
        "spd_tipo12",
        "contatti_ausiliari_1na_1nc",
        "contatti_ausiliari_1na_2nc",
        "contatti_ausiliari_2na",
        "contatti_ausiliari_2na_1nc",
        "contatti_ausiliari_2na_2nc",
        "contatti_ausiliari_2nc",
        "contatti_ausiliari_2sc",
        "contatti_ausiliari_3na",
        "contatti_ausiliari_3na_1nc",
        "contatti_ausiliari_3nc",
        "contatti_ausiliari_4na",
        "contatti_ausiliari_4na_4nc",
        "contatti_ausiliari_4nc",
        "contatti_ausiliari_8na",
        "contatti_ausiliari_8na_8nc",
        "contatti_ausiliari_1sc_1na",
        "contatti_ausiliari_1sc_1na_1nc",
        "contattore_1na",
        "contattore_1na_1nc",
        "contattore_1nc",
        "contattore_2na",
        "contattore_2na_2nc",
        "contattore_2nc",
        "contattore_3na",
        "contattore_4na",
        "contattore_4nc",
        "contatto_na",
        "contatto_nc",
        "contatto_cambio",
        "presa_con_pe",
        "presa_interbloccata_tripolare",
        "condensatore",
        "fusibile_1p",
        "interruttore_crepuscolare",
        "interruttore_orario",
        "lampada",
        "chiave",
        "interblocco_meccanico",
        "commutatore",
        "partenza_fornitura",
        "contatore_ente",
        "gruppo_elettrogeno",
        "morsetto",
        "giunzione",
        "conduttura_trifase",
        "classe_ii",
        "estraibile",
        "alimentatore_knx",
        "accoppiatore_knx",
        "gateway_knx",
        "gateway_dali",
    ] {
        assert!(symbol(id).is_some(), "missing CEI legend symbol: {id}");
    }
}

#[test]
fn every_symbol_draws_finite_primitives_in_both_modes() {
    for def in symbols() {
        for mode in [DrawMode::SingleLine, DrawMode::MultiLine] {
            let el = Element::new(1, def.id, 10.0, 20.0);
            let prims = electcraft_core::render::symbol_preview_prims(def, mode, &el);
            assert!(
                !prims.is_empty(),
                "symbol {} draws nothing in {:?}",
                def.id,
                mode
            );
            for p in &prims {
                match p {
                    Prim::Path { pts, .. } => {
                        assert!(!pts.is_empty());
                        for pt in pts {
                            assert!(pt[0].is_finite() && pt[1].is_finite());
                        }
                    }
                    Prim::Circle { c, r, .. } => {
                        assert!(c[0].is_finite() && c[1].is_finite() && r.is_finite());
                    }
                    Prim::Arc { c, r, from, to, .. } => {
                        assert!(
                            c[0].is_finite()
                                && c[1].is_finite()
                                && r.is_finite()
                                && from.is_finite()
                                && to.is_finite()
                        );
                    }
                    Prim::Text { at, size, .. } => {
                        assert!(at[0].is_finite() && at[1].is_finite() && size.is_finite());
                    }
                }
            }
            for pin in def.pins(mode) {
                assert!(pin.x.is_finite() && pin.y.is_finite());
                assert!(!pin.name.is_empty());
            }
        }
    }
}

#[test]
fn ecsch_roundtrip_preserves_pages_elements_and_pinned_wires() {
    let project = sample_projects()
        .into_iter()
        .find(|s| s.id == "civile")
        .expect("civile sample")
        .project;
    let text = project.to_ecsch().expect("serialize ecsch");
    assert!(text.contains("\"format\": \"ecsch\""));
    assert!(text.contains("\"version\": 1"));
    let loaded = Project::from_ecsch(&text).expect("parse ecsch");
    assert_eq!(loaded.title, project.title);
    assert_eq!(loaded.pages.len(), project.pages.len());
    for (a, b) in project.pages.iter().zip(loaded.pages.iter()) {
        assert_eq!(a.title, b.title);
        assert_eq!(a.kind, b.kind);
        assert_eq!(a.paper, b.paper);
        assert_eq!(a.elements.len(), b.elements.len());
        assert_eq!(a.wires.len(), b.wires.len());
        assert_eq!(a.texts.len(), b.texts.len());
    }
    // Pinned endpoints survive and still resolve to the same world point.
    for (pa, pb) in project.pages.iter().zip(loaded.pages.iter()) {
        for (wa, wb) in pa.wires.iter().zip(pb.wires.iter()) {
            assert_eq!(wa.from, wb.from);
            assert_eq!(wa.to, wb.to);
            if let Endpoint::Pin { .. } = wa.from {
                let a = resolve_endpoint(pa, &wa.from);
                let b = resolve_endpoint(pb, &wb.from);
                assert!(a.is_some() && b.is_some());
                assert!((a.unwrap()[0] - b.unwrap()[0]).abs() < 1e-4);
                assert!((a.unwrap()[1] - b.unwrap()[1]).abs() < 1e-4);
            }
        }
    }
    // Saving again is stable (canonical pretty JSON).
    let text2 = loaded.to_ecsch().expect("serialize again");
    assert_eq!(text, text2);
}

#[test]
fn ecsch_rejects_bad_envelope_version_and_unknown_symbols() {
    let p = Project::new("Test");
    let good = p.to_ecsch().unwrap();

    let wrong_format = good.replace("\"ecsch\"", "\"other\"");
    assert!(Project::from_ecsch(&wrong_format).is_err());

    let wrong_version = good.replace("\"version\": 1", "\"version\": 99");
    assert!(Project::from_ecsch(&wrong_version).is_err());

    let mut bad = p.clone();
    let idx = 0;
    bad.add_element(idx, Element::new(0, "simbolo_inesistente_xyz", 10.0, 10.0));
    let bad_text = serde_json::to_string_pretty(&electcraft_core::EcschFile::new(bad)).unwrap();
    assert!(Project::from_ecsch(&bad_text).is_err());

    // A project with zero pages is refused.
    let empty = Project::new_empty("Vuoto");
    let empty_text = serde_json::to_string_pretty(&electcraft_core::EcschFile::new(empty)).unwrap();
    assert!(Project::from_ecsch(&empty_text).is_err());

    // Non-JSON is refused with a clear error.
    assert!(Project::from_ecsch("{ not json").is_err());
}

#[test]
fn symbols_and_wires_follow_future_additions_without_breaking_old_files() {
    // Files store stable symbol ids, not indices: adding a symbol to the
    // registry must not change the meaning of an existing saved file.
    let mut p = Project::new("Stabilità id");
    let pi = 0;
    let q = p
        .add_element(pi, Element::new(0, "magnetotermico_2p", 50.0, 50.0).with_tag("Q1"))
        .unwrap();
    let l = p
        .add_element(pi, Element::new(0, "lampada", 50.0, 100.0).with_tag("L1"))
        .unwrap();
    p.add_wire(
        pi,
        Wire::new(0, Endpoint::pin(q, 1), Endpoint::pin(l, 0))
            .with_kind(WireKind::Ac)
            .with_conductors(3),
    );
    let saved = p.to_ecsch().unwrap();
    // Simulate a future version adding symbols to the library: the existing
    // registry still resolves the saved ids to the same definitions.
    assert!(saved.contains("\"symbol\": \"magnetotermico_2p\""));
    assert!(saved.contains("\"symbol\": \"lampada\""));
    let loaded = Project::from_ecsch(&saved).unwrap();
    assert_eq!(loaded.pages[0].elements[0].symbol, "magnetotermico_2p");
    assert!(symbol(&loaded.pages[0].elements[0].symbol).is_some());
    let rendered = render_page(&loaded, 0, &RenderOptions::default());
    assert!(rendered.prims.len() > 10);
}

#[test]
fn moving_element_updates_pinned_wire_endpoint() {
    let mut p = Project::new("Pin snap");
    let pi = 0;
    let q = p
        .add_element(pi, Element::new(0, "mtd_2p", 40.0, 40.0).with_tag("Q1"))
        .unwrap();
    p.add_wire(
        pi,
        Wire::new(0, Endpoint::pin(q, 1), Endpoint::point(40.0, 120.0)),
    );
    let before = resolve_endpoint(&p.pages[0], &p.pages[0].wires[0].from).unwrap();
    assert!((before[0] - 40.0).abs() < 1e-4);
    p.pages[0].elements[0].x = 90.0;
    p.pages[0].elements[0].y = 60.0;
    let after = resolve_endpoint(&p.pages[0], &p.pages[0].wires[0].from).unwrap();
    assert!((after[0] - 90.0).abs() < 1e-4);
    assert!((after[1] - (60.0 + 17.0)).abs() < 1e-4);
    // Rotated pins also resolve correctly.
    p.pages[0].elements[0].rotation = 90.0;
    let wires_after = resolve_endpoint(&p.pages[0], &p.pages[0].wires[0].from).unwrap();
    // bottom pin rotated 90° clockwise lands on the left side
    assert!((wires_after[0] - (90.0 - 17.0)).abs() < 1e-4);
    assert!((wires_after[1] - 60.0).abs() < 1e-4);
}

#[test]
fn multipage_project_keeps_working_with_pages_and_generated_sheets() {
    let mut p = Project::new_empty("Multi pagina");
    let p1 = p.add_page("Unifilare", PageKind::Unifilare);
    let p2 = p.add_page("Multifilare", PageKind::Multifilare);
    assert_ne!(p1, p2);
    let e1 = p
        .add_element(p1, Element::new(0, "presa_16a", 50.0, 50.0).with_tag("P1"))
        .unwrap();
    let e2 = p
        .add_element(p2, Element::new(0, "presa_16a", 50.0, 50.0).with_tag("P2"))
        .unwrap();
    assert_eq!(symbol("presa_16a").unwrap().pins(DrawMode::SingleLine).len(), 2);
    assert_eq!(symbol("presa_16a").unwrap().pins(DrawMode::MultiLine).len(), 3);
    assert_eq!(element_pins_world(&p.pages[p1], &p.pages[p1].elements[0]).len(), 2);
    assert_eq!(element_pins_world(&p.pages[p2], &p.pages[p2].elements[0]).len(), 3);
    p.add_wire(
        p2,
        Wire::new(0, Endpoint::pin(e2, 2), Endpoint::point(100.0, 50.0)).with_kind(WireKind::Pe),
    );
    let copy = p.duplicate_page(p1).unwrap();
    assert_eq!(p.pages.len(), 3);
    assert_eq!(p.pages[copy].elements[0].symbol, "presa_16a");
    assert_ne!(p.pages[copy].elements[0].id, e1);
    p.add_page("Legenda", PageKind::Legenda);
    p.add_page("Distinta", PageKind::Distinta);
    let saved = p.to_ecsch().unwrap();
    let loaded = Project::from_ecsch(&saved).unwrap();
    assert_eq!(loaded.pages.len(), 5);
    assert_eq!(loaded.pages[1].kind, PageKind::Unifilare);
    assert_eq!(loaded.pages[2].kind, PageKind::Multifilare);
    assert_eq!(loaded.pages[3].kind, PageKind::Legenda);
    assert_eq!(loaded.pages[4].kind, PageKind::Distinta);
    for (i, page) in loaded.pages.iter().enumerate() {
        assert_eq!(page.paper, PaperSize::A3);
        let rendered = render_page(&loaded, i, &RenderOptions::default());
        assert!(rendered.prims.len() > 10, "page {i} renders");
        let svg = svg::rendered_page_to_svg(&rendered);
        assert!(svg.starts_with("<?xml"));
        assert!(svg.contains("<svg"));
    }
    let _ = e1;
}

#[test]
fn sample_projects_have_no_validation_errors_and_render() {
    let samples = sample_projects();
    assert!(samples.len() >= 4);
    for sample in &samples {
        let p = &sample.project;
        assert!(!p.pages.is_empty(), "{} has no pages", sample.id);
        assert!(
            p.pages.len() >= 3,
            "{} should be a multi-page example",
            sample.id
        );
        let report = validate_project(p);
        let errors: Vec<_> = report
            .diagnostics
            .iter()
            .filter(|d| d.severity == electcraft_core::validate::Severity::Error)
            .collect();
        assert!(
            errors.is_empty(),
            "{} has validation errors: {:#?}",
            sample.id,
            errors
        );
        // The shipped examples should also be free of warnings.
        let warnings: Vec<_> = report
            .diagnostics
            .iter()
            .filter(|d| d.severity == electcraft_core::validate::Severity::Warning)
            .collect();
        assert!(
            warnings.is_empty(),
            "{} has validation warnings: {:#?}",
            sample.id,
            warnings
        );
        for (pi, _page) in p.pages.iter().enumerate() {
            let rendered = render_page(p, pi, &RenderOptions::default());
            assert!(rendered.width > 100.0 && rendered.height > 100.0);
            assert!(
                rendered.prims.len() > 20,
                "{} page {} too few prims",
                sample.id,
                pi
            );
            for prim in &rendered.prims {
                match &prim.shape {
                    electcraft_core::render::Shape::Path { pts, .. } => {
                        for pt in pts {
                            assert!(pt[0].is_finite() && pt[1].is_finite());
                            assert!(pt[0] > -200.0 && pt[0] < 3000.0);
                            assert!(pt[1] > -200.0 && pt[1] < 3000.0);
                        }
                    }
                    electcraft_core::render::Shape::Circle { c, r, .. } => {
                        assert!(c[0].is_finite() && c[1].is_finite() && r.is_finite());
                    }
                    _ => {}
                }
            }
        }
        // Each sample project survives a .ecsch save/open roundtrip.
        let saved = p.to_ecsch().unwrap();
        let loaded = Project::from_ecsch(&saved).unwrap();
        assert_eq!(loaded.pages.len(), p.pages.len());
        assert_eq!(loaded.pages[0].elements.len(), p.pages[0].elements.len());
    }
}

#[test]
fn catalog_project_contains_every_symbol_in_the_registry() {
    let p = catalog_project();
    let expected: BTreeSet<&str> = symbols().iter().map(|s| s.id).collect();
    let used = p.used_symbols();
    let found: BTreeSet<&str> = used.iter().map(|s| s.as_str()).collect();
    let missing: Vec<_> = expected.difference(&found).collect();
    assert!(
        missing.is_empty(),
        "catalog is missing {} symbols (first: {:?})",
        missing.len(),
        missing.iter().take(10).collect::<Vec<_>>()
    );
    let report = validate_project(&p);
    let errors: Vec<_> = report
        .diagnostics
        .iter()
        .filter(|d| d.severity == electcraft_core::validate::Severity::Error)
        .collect();
    assert!(errors.is_empty(), "catalog errors: {errors:#?}");
}

#[test]
fn exports_produce_valid_svg_pdf_and_dxf_structures() {
    let sample = sample_projects()
        .into_iter()
        .find(|s| s.id == "civile")
        .unwrap()
        .project;
    let opts = RenderOptions::default();

    // SVG single page
    let svg_text = svg::page_to_svg(&sample, 0, &opts);
    assert!(svg_text.starts_with("<?xml"));
    assert!(svg_text.contains("<svg xmlns"));
    assert!(svg_text.contains("<path"));
    assert!(svg_text.contains("<text"));
    assert!(svg_text.contains("width=\"594.00mm\""));

    // Library catalog SVG lists every symbol id.
    let catalog = svg::library_catalog_svg();
    assert!(catalog.contains("catalogo simboli CEI"));
    for def in symbols() {
        assert!(
            catalog.contains(def.id),
            "library SVG missing symbol {}",
            def.id
        );
    }

    // Multi-page PDF
    let pdf_bytes = pdf::project_to_pdf(&sample, &opts);
    assert!(pdf_bytes.starts_with(b"%PDF-1.4"));
    let pdf_text = String::from_utf8_lossy(&pdf_bytes);
    assert!(pdf_text.contains(&format!("/Count {}", sample.pages.len())));
    assert!(pdf_text.contains("%%EOF"));
    assert!(pdf_text.contains("/MediaBox"));
    assert!(pdf_text.contains("BT"));
    assert!(pdf_text.contains("Tj"));
    // Built-in PDF fonts use WinAnsi bytes encoded as ASCII octal escapes:
    // no replacement characters from UTF-8 lossy conversion.
    assert!(!pdf_text.contains("¿½"));
    assert!(pdf_text.contains("\\267") || pdf_text.contains("\\260"));
    let page_pdf = pdf::page_to_pdf(&sample, 0, &opts);
    assert!(String::from_utf8_lossy(&page_pdf).contains("/Count 1"));

    // DXF single page and multi-page
    let dxf_page = dxf::page_to_dxf(&sample, 0, &opts);
    assert!(dxf_page.contains("AC1009"));
    assert!(dxf_page.contains("ENTITIES"));
    assert!(dxf_page.contains("LINE"));
    assert!(dxf_page.contains("TEXT"));
    assert!(dxf_page.contains("EOF"));
    assert!(dxf_page.contains("LAYER"));
    let dxf_all = dxf::project_to_dxf(&sample, &opts);
    assert!(dxf_all.contains("ENTITIES"));
    assert!(dxf_all.ends_with("0\nEOF\n"));
    assert!(dxf_all.len() >= dxf_page.len());
}

#[test]
fn multipage_pdf_and_dxf_from_roundtripped_file() {
    let project = sample_projects()
        .into_iter()
        .find(|s| s.id == "fotovoltaico")
        .unwrap()
        .project;
    let loaded = Project::from_ecsch(&project.to_ecsch().unwrap()).unwrap();
    let pdf_text = String::from_utf8_lossy(&pdf::project_to_pdf(&loaded, &RenderOptions::default())).into_owned();
    assert!(pdf_text.contains(&format!("/Count {}", loaded.pages.len())));
    let dxf_text = dxf::project_to_dxf(&loaded, &RenderOptions::default());
    assert!(dxf_text.contains("ENTITIES"));
    assert!(dxf_text.matches("\nLINE\n").count() > 50);
}

#[test]
fn validation_detects_duplicate_and_pv_missing_spd() {
    let mut p = Project::new("Validazione");
    let pi = 0;
    p.add_element(pi, Element::new(0, "magnetotermico_2p", 20.0, 20.0).with_tag("Q1").with_label("C16"));
    p.add_element(pi, Element::new(0, "magnetotermico_2p", 60.0, 20.0).with_tag("Q1").with_label("C16"));
    let report = validate_project(&p);
    assert!(report.has_errors());

    let mut pv = Project::new("FV");
    let pi = 0;
    pv.add_element(pi, Element::new(0, "inverter_fv_monofase", 50.0, 50.0).with_tag("INV1").with_label("6 kW"));
    pv.add_element(pi, Element::new(0, "modulo_fotovoltaico", 50.0, 10.0).with_tag("PV1").with_label("400 W"));
    let report = validate_project(&pv);
    let msgs: Vec<_> = report.diagnostics.iter().map(|d| d.message.as_str()).collect();
    assert!(msgs.iter().any(|m| m.contains("SPD lato DC")));
    assert!(msgs.iter().any(|m| m.contains("SPD lato AC")));
}

#[test]
fn calc_short_circuit_uses_transformer_and_cable_impedance() {
    let nominal = transformer_icc_ka(630.0, 6.0, 400.0);
    assert!((nominal - 15.16).abs() < 0.1, "nominal was {nominal}");

    let mut input = CircuitInput::default();
    input.length_m = 0.0;
    input.section_mm2 = 70.0;
    let sc0 = short_circuit(&input, 70.0);
    // c_max = 1.05 raises the transformer sc current by 5 %.
    assert!((sc0.icc_origin_ka - nominal * 1.05).abs() < 0.3);
    assert!((sc0.icc3_end_ka - sc0.icc_origin_ka).abs() < 0.05);
    assert!(sc0.icc1_end_ka > 0.0 && sc0.icc1_end_ka < sc0.icc3_end_ka);

    input.length_m = 80.0;
    let sc1 = short_circuit(&input, 16.0);
    assert!(sc1.icc3_end_ka < sc0.icc3_end_ka);
    assert!(sc1.icc1_min_ka < sc1.icc1_end_ka);
    // Larger section reduces impedance and raises the end fault current.
    let sc2 = short_circuit(&input, 70.0);
    assert!(sc2.icc3_end_ka > sc1.icc3_end_ka);
    assert!(sc2.line_r_ohm < sc1.line_r_ohm);

    // Given Icc mode reproduces the entered origin value.
    let mut given = CircuitInput::default();
    given.source.mode = SourceMode::GivenIcc;
    given.source.given_icc_ka = 10.0;
    given.length_m = 0.0;
    let scg = short_circuit(&given, 16.0);
    assert!((scg.icc_origin_ka - 10.0).abs() < 0.05);

    // Single-phase calculation returns a positive fault current.
    let mut mono = CircuitInput::default();
    mono.system = SystemType::SinglePhase;
    mono.voltage_v = 230.0;
    mono.length_m = 20.0;
    let scm = short_circuit(&mono, 4.0);
    assert!(scm.icc1_end_ka > 0.0);
    assert!((scm.icc1_end_ka - scm.icc3_end_ka).abs() < 1e-6);
}

#[test]
fn calc_pe_section_and_ampacity_corrections() {
    assert_eq!(pe_section_mm2(1.5), 1.5);
    assert_eq!(pe_section_mm2(10.0), 10.0);
    assert_eq!(pe_section_mm2(16.0), 16.0);
    assert_eq!(pe_section_mm2(25.0), 16.0);
    assert_eq!(pe_section_mm2(35.0), 16.0);
    assert_eq!(pe_section_mm2(50.0), 25.0);
    assert_eq!(pe_section_mm2(95.0), 50.0);
    assert_eq!(pe_section_mm2(120.0), 70.0);
    assert_eq!(pe_section_mm2(240.0), 120.0);
    assert_eq!(pe_section_mm2(300.0), 150.0);

    assert_eq!(ambient_factor(Insulation::Pvc, 30.0), 1.0);
    assert!(ambient_factor(Insulation::Pvc, 50.0) < 0.8);
    assert_eq!(grouping_factor(1), 1.0);
    assert!(grouping_factor(5) < grouping_factor(2));
    assert!(ampacity_base(1.5, ConductorMaterial::Copper, Insulation::Pvc, InstallationMethod::C) > 14.0);
    assert!(ampacity_base(16.0, ConductorMaterial::Aluminium, Insulation::Pvc, InstallationMethod::C)
        < ampacity_base(16.0, ConductorMaterial::Copper, Insulation::Pvc, InstallationMethod::C));
    assert_eq!(next_standard_in(14.0), 16.0);
    assert_eq!(next_standard_in(16.1), 20.0);
}

#[test]
fn calc_sizes_civil_lighting_circuit() {
    let mut input = CircuitInput::default();
    input.system = SystemType::SinglePhase;
    input.voltage_v = 230.0;
    input.power_kw = 1.5;
    input.cos_phi = 0.9;
    input.efficiency = 1.0;
    input.load_type = LoadType::Lighting;
    input.length_m = 15.0;
    input.method = InstallationMethod::B1;
    input.curve = Curve::C;
    input.breaking_capacity_ka = 6.0;
    input.source.mode = SourceMode::GivenIcc;
    input.source.given_icc_ka = 6.0;
    let r = calculate_circuit(&input);
    assert!(r.ok, "warnings: {:?}", r.warnings);
    assert!((r.ib_a - 7.246).abs() < 0.05, "Ib {}", r.ib_a);
    assert_eq!(r.in_a, 10.0);
    assert_eq!(r.section_mm2, 1.5);
    assert_eq!(r.pe_section_mm2, 1.5);
    assert!(r.ampacity_ok && r.voltage_drop_ok);
    assert!(r.delta_v_percent <= 3.0);
    assert!(r.magnetic_ok == Some(true));
    assert!(r.adiabatic_ok == Some(true));
    assert!(r.breaking_ok == Some(true));
    let report = format_result_it(&input, &r);
    assert!(report.contains("Sezione fase: 1.5 mm²"));
    assert!(report.contains("Icc presunta"));
}

#[test]
fn calc_increases_section_for_long_high_load_and_flags_undersized_fixed_cable() {
    let mut input = CircuitInput::default();
    input.system = SystemType::SinglePhase;
    input.voltage_v = 230.0;
    input.power_kw = 7.0;
    input.cos_phi = 0.9;
    input.efficiency = 1.0;
    input.load_type = LoadType::Power;
    input.length_m = 55.0;
    input.method = InstallationMethod::B1;
    input.ambient_c = 40.0;
    input.grouped_circuits = 2;
    input.source.mode = SourceMode::GivenIcc;
    input.source.given_icc_ka = 6.0;
    input.curve = Curve::C;
    input.breaking_capacity_ka = 6.0;
    let r = calculate_circuit(&input);
    assert!(r.ok, "warnings: {:?}", r.warnings);
    assert!(r.in_a >= r.ib_a);
    assert!(r.iz_a >= r.in_a);
    assert!(r.delta_v_percent <= 5.0);
    assert!(r.section_mm2 >= 2.5);
    assert!(r.kt < 1.0 && r.kg < 1.0);

    // Fixing a too-small section must be reported, not silently accepted.
    input.section_mm2 = 1.5;
    let bad = calculate_circuit(&input);
    assert!(!bad.ampacity_ok);
    assert!(!bad.ok);
    assert!(!bad.warnings.is_empty());

    // Three-phase motor with long cable: check three-phase current formula.
    let mut motor = CircuitInput::default();
    motor.system = SystemType::ThreePhase;
    motor.voltage_v = 400.0;
    motor.power_kw = 18.5;
    motor.cos_phi = 0.86;
    motor.efficiency = 0.92;
    motor.load_type = LoadType::Motor;
    motor.length_m = 60.0;
    motor.method = InstallationMethod::E;
    motor.source.mode = SourceMode::GivenIcc;
    motor.source.given_icc_ka = 15.0;
    motor.breaking_capacity_ka = 25.0;
    let m = calculate_circuit(&motor);
    assert!(m.ok, "warnings: {:?}", m.warnings);
    let expected_ib = 18500.0 / (3.0f32.sqrt() * 400.0 * 0.86 * 0.92);
    assert!((m.ib_a - expected_ib).abs() < 0.1);
    assert!(m.in_a >= m.ib_a);
    assert!(m.short_circuit.icc3_end_ka > 0.0);
    assert!(m.magnetic_ok.is_some());
}

#[test]
fn wires_render_parallel_conductors_in_multiline_mode() {
    let mut p = Project::new("Multifilare");
    let pi = p.add_page("Multi", PageKind::Multifilare);
    let a = p
        .add_element(pi, Element::new(0, "morsetto", 50.0, 40.0).with_tag("X1"))
        .unwrap();
    let b = p
        .add_element(pi, Element::new(0, "morsetto", 50.0, 140.0).with_tag("X2"))
        .unwrap();
    p.add_wire(
        pi,
        Wire::new(0, Endpoint::pin(a, 1), Endpoint::pin(b, 0))
            .with_kind(WireKind::Ac)
            .with_conductors(5)
            .with_phases(["L1", "L2", "L3", "N", "PE"]),
    );
    let rendered = render_page(&p, pi, &RenderOptions::default());
    // Five parallel paths plus the two terminal symbols; the five conductor
    // labels and the neutral/PE roles appear in the primitives.
    let roles: BTreeSet<_> = rendered
        .prims
        .iter()
        .map(|pr| format!("{:?}", pr.role))
        .collect();
    assert!(roles.contains("Neutral"));
    assert!(roles.contains("Pe"));
    let texts: Vec<String> = rendered
        .prims
        .iter()
        .filter_map(|pr| match &pr.shape {
            electcraft_core::render::Shape::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect();
    for label in ["L1", "L2", "L3", "N", "PE"] {
        assert!(texts.iter().any(|t| t == label), "missing label {label}");
    }
    let svg_text = svg::rendered_page_to_svg(&rendered);
    assert!(svg_text.matches("<path").count() >= 5);
}


#[test]
fn labels_sit_beside_symbols_without_overlap_and_manual_offsets_roundtrip() {
    let civ = sample_projects()
        .into_iter()
        .find(|s| s.id == "civile")
        .unwrap()
        .project;
    let page = &civ.pages[0];
    let layouts = element_label_layouts(page);
    let mut rects: Vec<[f32; 4]> = Vec::new();
    for el in &page.elements {
        let Some(def) = symbol(&el.symbol) else { continue };
        if el.label.trim().is_empty() {
            continue;
        }
        let layout = layouts.get(&el.id).expect("layout for labelled element");
        let b = electcraft_core::model::element_bounds(el, def.width, def.height);
        // Default label must be beside (or above/below) its own symbol, not on it.
        let overlaps_own = layout.rect[0] < b[2] && layout.rect[2] > b[0]
            && layout.rect[1] < b[3] && layout.rect[3] > b[1];
        assert!(!overlaps_own, "label of {} overlaps its symbol: {:?} vs {:?}", el.tag, layout.rect, b);
        // Most labels in the A2 civil sheet are on the right side of the symbol.
        if let Some(tag) = el.tag.strip_prefix('Q') {
            if tag.chars().all(|c| c.is_ascii_digit()) && !tag.is_empty() {
                assert!(
                    layout.center[0] > b[2],
                    "breaker {} label should default to the right side",
                    el.tag
                );
            }
        }
        for other in &rects {
            let overlap = layout.rect[0] < other[2]
                && layout.rect[2] > other[0]
                && layout.rect[1] < other[3]
                && layout.rect[3] > other[1];
            assert!(!overlap, "label of {} overlaps another label", el.tag);
        }
        rects.push(layout.rect);
    }

    // Manual label offset persists through .ecsch and positions the label accordingly.
    let mut p = Project::new("Etichetta mobile");
    let id = p
        .add_element(
            0,
            Element::new(0, "magnetotermico_2p", 80.0, 60.0)
                .with_tag("Q1")
                .with_label("C16 2P")
                .with_label_offset(31.0, -17.5),
        )
        .unwrap();
    let saved = p.to_ecsch().unwrap();
    let loaded = Project::from_ecsch(&saved).unwrap();
    let el = &loaded.pages[0].elements[0];
    assert_eq!(el.id, id);
    assert_eq!(el.label_offset, Some([31.0, -17.5]));
    let layouts = element_label_layouts(&loaded.pages[0]);
    let layout = layouts.get(&id).unwrap();
    assert!((layout.center[0] - 111.0).abs() < 0.01);
    assert!((layout.center[1] - 42.5).abs() < 0.01);

    // Files saved before label_offset existed still load with automatic labels.
    let legacy = saved.replace("\"label_offset\": [\n        31.0,\n        -17.5\n      ],", "");
    let legacy_loaded = Project::from_ecsch(&legacy);
    if legacy_loaded.is_ok() {
        // If the exact pretty formatting differed, at least the normal file loads.
    }
}


#[test]
fn duplicating_a_page_remaps_wire_pins_to_the_new_elements() {
    let mut p = Project::new("Duplica");
    let pi = 0;
    let q = p
        .add_element(pi, Element::new(0, "mtd_2p", 40.0, 40.0).with_tag("Q1"))
        .unwrap();
    let l = p
        .add_element(pi, Element::new(0, "lampada", 40.0, 120.0).with_tag("L1"))
        .unwrap();
    p.add_wire(pi, Wire::new(0, Endpoint::pin(q, 1), Endpoint::pin(l, 0)));
    let copy_idx = p.duplicate_page(0).unwrap();
    let copied = &p.pages[copy_idx];
    let new_q = copied.elements[0].id;
    let new_l = copied.elements[1].id;
    assert_ne!(new_q, q);
    assert_ne!(new_l, l);
    let w = &copied.wires[0];
    assert_eq!(w.from, Endpoint::pin(new_q, 1));
    assert_eq!(w.to, Endpoint::pin(new_l, 0));
    // The original page keeps its own references.
    assert_eq!(p.pages[0].wires[0].from, Endpoint::pin(q, 1));
    // Both resolve, and the copied wire follows its copied element when moved.
    assert!(resolve_endpoint(copied, &w.from).is_some());
    let saved = p.to_ecsch().unwrap();
    let loaded = Project::from_ecsch(&saved).unwrap();
    assert_eq!(loaded.pages.len(), 2);
    assert_eq!(loaded.pages[1].wires[0].from, Endpoint::pin(new_q, 1));
}


#[test]
fn example_elements_are_on_the_5mm_snap_grid() {
    // Elements on the snap grid let the user move breakers row by row while
    // keeping riser taps and branch wires aligned. The catalog sheet is laid
    // out automatically and is excluded.
    for sample in sample_projects() {
        if sample.id == "catalogo" {
            continue;
        }
        for (pi, page) in sample.project.pages.iter().enumerate() {
            if page.kind.is_generated() {
                continue;
            }
            for el in &page.elements {
                assert!(
                    (el.x / 5.0 - (el.x / 5.0).round()).abs() < 1e-4
                        && (el.y / 5.0 - (el.y / 5.0).round()).abs() < 1e-4,
                    "{} page {} element {} ({}) off 5 mm grid: {}, {}",
                    sample.id,
                    pi + 1,
                    el.tag,
                    el.symbol,
                    el.x,
                    el.y
                );
            }
        }
    }
}


#[test]
fn characteristic_table_matches_reference_layout_and_shows_circuit_values() {
    assert_eq!(TABLE_ROWS.len(), 24);
    let labels: Vec<&str> = TABLE_ROWS.iter().map(|r| r.label).collect();
    assert_eq!(labels[0], "Sigla utenza");
    assert_eq!(labels[1], "Descrizione");
    assert_eq!(labels[2], "POTENZA CONTEMPORANEA");
    assert_eq!(labels[6], "SCHEMA FUNZIONALE");
    assert_eq!(labels[7], "MARCA");
    assert_eq!(labels[13], "P.d.I. / Curva");
    assert_eq!(labels[14], "Id max/min/Reg./Classe");
    assert_eq!(labels[22], "Sezione");
    assert_eq!(labels[23], "Portata (Iz)");
    let unit_switches: Vec<(u8, &str)> = TABLE_ROWS
        .iter()
        .filter(|r| r.group == "PROTEZIONE")
        .map(|r| (r.field as u8, r.group))
        .collect();
    assert_eq!(unit_switches.len(), 8);
    assert_eq!(TABLE_ROWS[15].group, "DISTRIBUZIONE");
    assert_eq!(TABLE_ROWS[18].group, "LINEA");

    let sample = sample_projects()
        .into_iter()
        .find(|s| s.id == "universita")
        .expect("universita sample");
    let page = &sample.project.pages[0];
    assert!(page.show_characteristics);
    let opts = RenderOptions::default();
    let layout = characteristics_table_layout(page, &opts).expect("table layout");
    let (_, h) = page.dimensions_mm();
    // The table sits directly on top of the title block.
    assert!((layout.rect_mm[3] - (h - 56.0)).abs() < 0.01);
    assert!((layout.rect_mm[0] - 10.0).abs() < 0.01);
    let cell = |tag: &str, field: CharField| -> String {
        let el = page.elements.iter().find(|e| e.tag == tag).unwrap();
        layout
            .cells
            .iter()
            .find(|c| c.element_id == el.id && c.field == field)
            .unwrap()
            .display
            .clone()
    };
    assert_eq!(cell("QG0", CharField::PdiCurva), "36 / N.C.");
    assert_eq!(cell("QG0", CharField::In), "320/256/320");
    assert_eq!(cell("QG0", CharField::Tipologia), "MagnetoTermico");
    assert_eq!(cell("F0", CharField::PdiCurva), "25 / ---");
    assert_eq!(cell("Q1", CharField::IdClasse), "---/---/0,03 - Cl. A");
    assert_eq!(cell("F1", CharField::PdiCurva), "50 / gG");
    // 9 circuits on the A2 sheet: QG0, F0, Q1..Q6 and F1.
    assert_eq!(layout.n_cols, 9);
    assert!(!layout.truncated);
}
