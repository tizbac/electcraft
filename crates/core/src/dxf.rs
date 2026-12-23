//! ASCII DXF (R12 / AC1009) export in millimetres.
//!
//! Each semantic colour role becomes a DXF layer with an AutoCAD colour index,
//! so the drawing opens cleanly in LibreCAD, QCAD, AutoCAD and similar tools.

use std::fmt::Write as _;

use crate::model::Project;
use crate::render::{RenderOptions, RenderedPage, Role, Shape, render_page};
use crate::symbols::{TextAlign, arc_points};

fn role_layer(role: Role) -> (&'static str, u8) {
    match role {
        Role::Ink => ("INK", 7),
        Role::Muted => ("MUTED", 8),
        Role::Grid => ("GRID", 254),
        Role::Frame => ("FRAME", 7),
        Role::Paper => ("PAPER", 7),
        Role::Neutral => ("NEUTRAL", 5),
        Role::Pe => ("PE", 3),
        Role::DcPos => ("DCPOS", 1),
        Role::DcNeg => ("DCNEG", 5),
        Role::Control => ("CONTROL", 6),
        Role::Data => ("DATA", 4),
        Role::Accent => ("ACCENT", 5),
    }
}

fn dxf_text_escape(text: &str) -> String {
    let mut out = String::new();
    for ch in text.chars() {
        match ch {
            '\n' | '\r' => out.push(' '),
            '°' => out.push_str("%%d"),
            '±' => out.push_str("%%p"),
            '²' => out.push_str("^2"),
            '·' => out.push('-'),
            '−' | '–' | '—' => out.push('-'),
            '…' => out.push_str("..."),
            '×' => out.push('x'),
            'φ' => out.push_str("phi"),
            'Δ' => out.push_str("Delta"),
            'à' | 'á' => out.push('a'),
            'è' | 'é' => out.push('e'),
            'ì' | 'í' => out.push('i'),
            'ò' | 'ó' => out.push('o'),
            'ù' | 'ú' => out.push('u'),
            'À' => out.push('A'),
            'È' => out.push('E'),
            'É' => out.push('E'),
            c if (c as u32) < 128 => out.push(c),
            _ => out.push('?'),
        }
    }
    out
}

fn entity_line(out: &mut String, layer: &str, a: (f32, f32), b: (f32, f32)) {
    let _ = writeln!(
        out,
        "0\nLINE\n8\n{layer}\n10\n{:.3}\n20\n{:.3}\n30\n0.0\n11\n{:.3}\n21\n{:.3}\n31\n0.0",
        a.0, a.1, b.0, b.1
    );
}

fn entity_circle(out: &mut String, layer: &str, c: (f32, f32), r: f32) {
    let _ = writeln!(
        out,
        "0\nCIRCLE\n8\n{layer}\n10\n{:.3}\n20\n{:.3}\n30\n0.0\n40\n{:.3}",
        c.0, c.1, r
    );
}

fn entity_solid(out: &mut String, layer: &str, pts: &[(f32, f32)]) {
    // DXF SOLID expects vertices 1,2,4,3 for a quad and 1,2,3,3 for a triangle.
    let p = match pts.len() {
        3 => [pts[0], pts[1], pts[2], pts[2]],
        4 => [pts[0], pts[1], pts[3], pts[2]],
        _ => return,
    };
    let _ = writeln!(
        out,
        "0\nSOLID\n8\n{layer}\n10\n{:.3}\n20\n{:.3}\n30\n0.0\n11\n{:.3}\n21\n{:.3}\n31\n0.0\n12\n{:.3}\n22\n{:.3}\n32\n0.0\n13\n{:.3}\n23\n{:.3}\n33\n0.0",
        p[0].0, p[0].1, p[1].0, p[1].1, p[2].0, p[2].1, p[3].0, p[3].1
    );
}

fn entity_text(
    out: &mut String,
    layer: &str,
    text: &str,
    pos: (f32, f32),
    height: f32,
    align: TextAlign,
    bold: bool,
) {
    let escaped = dxf_text_escape(text);
    if escaped.trim().is_empty() {
        return;
    }
    let (halign, style) = match align {
        TextAlign::Start => (0, if bold { "BOLD" } else { "STANDARD" }),
        TextAlign::Center => (1, if bold { "BOLD" } else { "STANDARD" }),
        TextAlign::End => (2, if bold { "BOLD" } else { "STANDARD" }),
    };
    if halign == 0 {
        let _ = writeln!(
            out,
            "0\nTEXT\n8\n{layer}\n7\n{style}\n10\n{:.3}\n20\n{:.3}\n30\n0.0\n40\n{:.3}\n1\n{escaped}",
            pos.0, pos.1, height.max(0.2)
        );
    } else {
        let _ = writeln!(
            out,
            "0\nTEXT\n8\n{layer}\n7\n{style}\n10\n{:.3}\n20\n{:.3}\n30\n0.0\n40\n{:.3}\n1\n{escaped}\n72\n{halign}\n11\n{:.3}\n21\n{:.3}\n31\n0.0",
            pos.0, pos.1, height.max(0.2), pos.0, pos.1
        );
    }
}

fn write_page_entities(page: &RenderedPage, x_offset: f32, base_height: f32, out: &mut String) {
    // Convert sheet mm (y down, top-left origin) to DXF mm (y up).
    let conv = |p: [f32; 2]| -> (f32, f32) {
        (x_offset + p[0], base_height - p[1])
    };
    for prim in &page.prims {
        let (layer, _) = role_layer(prim.role);
        // The white paper background is the CAD background, not geometry.
        if prim.role == Role::Paper {
            continue;
        }
        match &prim.shape {
            Shape::Path {
                pts,
                closed,
                fill,
                dash: _,
            } => {
                if *fill {
                    let converted: Vec<(f32, f32)> = pts.iter().map(|p| conv(*p)).collect();
                    if converted.len() == 3 || converted.len() == 4 {
                        entity_solid(out, layer, &converted);
                    } else if converted.len() > 4 {
                        // Fan triangulation for larger filled polygons.
                        for i in 1..converted.len() - 1 {
                            let tri = [converted[0], converted[i], converted[i + 1]];
                            entity_solid(out, layer, &tri);
                        }
                    }
                } else {
                    let mut prev: Option<(f32, f32)> = None;
                    for p in pts {
                        let c = conv(*p);
                        if let Some(pr) = prev {
                            if (pr.0 - c.0).abs() > 1e-4 || (pr.1 - c.1).abs() > 1e-4 {
                                entity_line(out, layer, pr, c);
                            }
                        }
                        prev = Some(c);
                    }
                    if *closed && pts.len() > 2 {
                        let first = conv(pts[0]);
                        if let Some(last) = prev {
                            if (first.0 - last.0).abs() > 1e-4 || (first.1 - last.1).abs() > 1e-4 {
                                entity_line(out, layer, last, first);
                            }
                        }
                    }
                }
            }
            Shape::Circle { c, r, fill, dash: _ } => {
                let cc = conv(*c);
                if *fill {
                    // A filled dot as a small SOLID square looks clean on plotters.
                    let s = *r * 0.9;
                    entity_solid(
                        out,
                        layer,
                        &[(cc.0 - s, cc.1 - s), (cc.0 + s, cc.1 - s), (cc.0 + s, cc.1 + s), (cc.0 - s, cc.1 + s)],
                    );
                } else {
                    entity_circle(out, layer, cc, *r);
                }
            }
            Shape::Arc {
                c,
                r,
                from,
                to,
                dash: _,
            } => {
                let pts = arc_points(*c, *r, *from, *to, 20);
                let mut prev: Option<(f32, f32)> = None;
                for p in pts {
                    let cc = conv(p);
                    if let Some(pr) = prev {
                        entity_line(out, layer, pr, cc);
                    }
                    prev = Some(cc);
                }
            }
            Shape::Text {
                at,
                text,
                size,
                align,
                bold,
            } => {
                // Our text y is the visual centre; DXF insertion is the baseline.
                let baseline_mm = [at[0], at[1] + size * 0.36];
                let pos = conv(baseline_mm);
                entity_text(out, layer, text, pos, *size, *align, *bold);
            }
        }
    }
}

fn dxf_header_and_layers(min_x: f32, min_y: f32, max_x: f32, max_y: f32) -> String {
    let mut out = String::new();
    out.push_str("0\nSECTION\n2\nHEADER\n");
    out.push_str("9\n$ACADVER\n1\nAC1009\n");
    out.push_str("9\n$INSUNITS\n70\n4\n");
    let _ = writeln!(out, "9\n$EXTMIN\n10\n{min_x:.3}\n20\n{min_y:.3}\n30\n0.0");
    let _ = writeln!(out, "9\n$EXTMAX\n10\n{max_x:.3}\n20\n{max_y:.3}\n30\n0.0");
    out.push_str("0\nENDSEC\n");
    out.push_str("0\nSECTION\n2\nTABLES\n");
    // Linetypes
    out.push_str("0\nTABLE\n2\nLTYPE\n70\n1\n0\nLTYPE\n2\nCONTINUOUS\n70\n64\n3\nSolid line\n72\n65\n73\n0\n40\n0.0\n0\nENDTAB\n");
    // Text styles
    out.push_str("0\nTABLE\n2\nSTYLE\n70\n2\n");
    out.push_str("0\nSTYLE\n2\nSTANDARD\n70\n0\n40\n0.0\n41\n1.0\n50\n0.0\n71\n0\n42\n2.5\n3\ntxt\n4\n\n");
    out.push_str("0\nSTYLE\n2\nBOLD\n70\n0\n40\n0.0\n41\n1.0\n50\n0.0\n71\n0\n42\n2.5\n3\ntxt\n4\n\n");
    out.push_str("0\nENDTAB\n");
    // Layers
    let layers: [(&str, u8); 12] = [
        ("0", 7),
        ("PAPER", 7),
        ("INK", 7),
        ("MUTED", 8),
        ("GRID", 254),
        ("FRAME", 7),
        ("NEUTRAL", 5),
        ("PE", 3),
        ("DCPOS", 1),
        ("DCNEG", 5),
        ("CONTROL", 6),
        ("DATA", 4),
    ];
    let _ = writeln!(out, "0\nTABLE\n2\nLAYER\n70\n{}", layers.len() + 1);
    for (name, color) in layers {
        let _ = writeln!(
            out,
            "0\nLAYER\n2\n{name}\n70\n0\n62\n{color}\n6\nCONTINUOUS"
        );
    }
    out.push_str("0\nLAYER\n2\nACCENT\n70\n0\n62\n5\n6\nCONTINUOUS\n");
    out.push_str("0\nENDTAB\n0\nENDSEC\n");
    out
}

fn wrap_dxf(entities: &str, min_x: f32, min_y: f32, max_x: f32, max_y: f32) -> String {
    let mut out = dxf_header_and_layers(min_x, min_y, max_x, max_y);
    out.push_str("0\nSECTION\n2\nENTITIES\n");
    out.push_str(entities);
    out.push_str("0\nENDSEC\n0\nEOF\n");
    out
}

pub fn page_to_dxf(project: &Project, page_index: usize, options: &RenderOptions) -> String {
    let page = render_page(project, page_index, options);
    let mut entities = String::new();
    write_page_entities(&page, 0.0, page.height, &mut entities);
    wrap_dxf(&entities, 0.0, 0.0, page.width, page.height)
}

/// All pages in one DXF model space, laid out side by side with a 30 mm gap.
pub fn project_to_dxf(project: &Project, options: &RenderOptions) -> String {
    let rendered: Vec<RenderedPage> = (0..project.pages.len())
        .map(|i| render_page(project, i, options))
        .collect();
    let max_h = rendered.iter().map(|p| p.height).fold(0.0f32, f32::max);
    let mut entities = String::new();
    let mut x = 0.0f32;
    let mut total_w = 0.0f32;
    for page in &rendered {
        write_page_entities(page, x, max_h, &mut entities);
        total_w = x + page.width;
        x += page.width + 30.0;
    }
    wrap_dxf(&entities, 0.0, 0.0, total_w, max_h)
}
