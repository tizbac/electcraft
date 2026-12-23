//! SVG export of rendered pages (millimetre user units, print colours).

use std::fmt::Write as _;

use crate::model::{DrawMode, Element, Project};
use crate::render::{DrawPrim, RenderOptions, RenderedPage, Role, Shape, render_page};
use crate::symbols::{TextAlign, arc_points};

pub fn role_hex(role: Role) -> &'static str {
    match role {
        Role::Ink => "#111111",
        Role::Muted => "#555b66",
        Role::Grid => "#d7dce2",
        Role::Frame => "#111111",
        Role::Paper => "#ffffff",
        Role::Neutral => "#1f5fbf",
        Role::Pe => "#1b8a3a",
        Role::DcPos => "#b3261e",
        Role::DcNeg => "#1f5fbf",
        Role::Control => "#6b3fa0",
        Role::Data => "#0e7490",
        Role::Accent => "#0b5cad",
    }
}

pub fn xml_escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

fn fmt_pts(pts: &[[f32; 2]]) -> String {
    let mut s = String::new();
    for (i, p) in pts.iter().enumerate() {
        if i == 0 {
            let _ = write!(s, "M{:.2} {:.2}", p[0], p[1]);
        } else {
            let _ = write!(s, "L{:.2} {:.2}", p[0], p[1]);
        }
    }
    s
}

fn prim_to_svg(prim: &DrawPrim) -> String {
    let color = role_hex(prim.role);
    let stroke_w = prim.width.max(0.0);
    match &prim.shape {
        Shape::Path {
            pts,
            closed,
            fill,
            dash,
        } => {
            if pts.len() < 2 {
                return String::new();
            }
            let mut d = fmt_pts(pts);
            if *closed {
                d.push('Z');
            }
            let mut attrs = String::new();
            if *fill {
                let _ = write!(attrs, " fill=\"{color}\" stroke=\"none\"");
            } else {
                let _ = write!(
                    attrs,
                    " fill=\"none\" stroke=\"{color}\" stroke-width=\"{stroke_w:.2}\""
                );
                if *dash {
                    attrs.push_str(" stroke-dasharray=\"2.2 1.5\"");
                }
            }
            format!(
                "<path d=\"{d}\"{attrs} stroke-linecap=\"round\" stroke-linejoin=\"round\"/>"
            )
        }
        Shape::Circle { c, r, fill, dash } => {
            if *fill {
                format!(
                    "<circle cx=\"{:.2}\" cy=\"{:.2}\" r=\"{:.2}\" fill=\"{color}\" stroke=\"none\"/>",
                    c[0], c[1], r
                )
            } else {
                let dash_attr = if *dash {
                    " stroke-dasharray=\"2.2 1.5\""
                } else {
                    ""
                };
                format!(
                    "<circle cx=\"{:.2}\" cy=\"{:.2}\" r=\"{:.2}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"{stroke_w:.2}\"{dash_attr}/>",
                    c[0], c[1], r
                )
            }
        }
        Shape::Arc {
            c,
            r,
            from,
            to,
            dash,
        } => {
            let pts = arc_points(*c, *r, *from, *to, 24);
            let d = fmt_pts(&pts);
            let dash_attr = if *dash {
                " stroke-dasharray=\"2.2 1.5\""
            } else {
                ""
            };
            format!(
                "<path d=\"{d}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"{stroke_w:.2}\"{dash_attr} stroke-linecap=\"round\"/>"
            )
        }
        Shape::Text {
            at,
            text,
            size,
            align,
            bold,
        } => {
            let anchor = match align {
                TextAlign::Start => "start",
                TextAlign::Center => "middle",
                TextAlign::End => "end",
            };
            let weight = if *bold { "bold" } else { "normal" };
            format!(
                "<text x=\"{:.2}\" y=\"{:.2}\" font-family=\"DejaVu Sans, Arial, Helvetica, sans-serif\" font-size=\"{:.2}\" font-weight=\"{weight}\" fill=\"{color}\" text-anchor=\"{anchor}\" dominant-baseline=\"central\">{}</text>",
                at[0],
                at[1],
                size,
                xml_escape(text)
            )
        }
    }
}

pub fn rendered_page_to_svg(page: &RenderedPage) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{:.2}mm\" height=\"{:.2}mm\" viewBox=\"0 0 {:.2} {:.2}\">",
        page.width, page.height, page.width, page.height
    );
    let _ = writeln!(
        out,
        "  <title>ElectCraft · tavola {:.0}×{:.0} mm</title>",
        page.width, page.height
    );
    let _ = writeln!(out, "  <rect x=\"0\" y=\"0\" width=\"{:.2}\" height=\"{:.2}\" fill=\"#ffffff\"/>", page.width, page.height);
    for prim in &page.prims {
        let s = prim_to_svg(prim);
        if !s.is_empty() {
            out.push_str("  ");
            out.push_str(&s);
            out.push('\n');
        }
    }
    out.push_str("</svg>\n");
    out
}

pub fn page_to_svg(project: &Project, page_index: usize, options: &RenderOptions) -> String {
    rendered_page_to_svg(&render_page(project, page_index, options))
}

/// Complete symbol-library catalogue as a single tal SVG sheet, grouped by
/// category. Used by `electcraft-cli export-library`.
pub fn library_catalog_svg() -> String {
    use crate::symbols::{Category, Prim, TextAlign as TA, arc_points, symbols};

    let page_w = 420.0f32;
    let margin = 14.0f32;
    let cols = 3usize;
    let cell_w = (page_w - 2.0 * margin) / cols as f32;
    let cell_h = 34.0f32;
    let mut rows = 0usize;
    for cat in Category::ALL {
        rows += 1;
        let n = symbols().iter().filter(|s| s.category == cat).count();
        rows += (n + cols - 1) / cols;
    }
    let page_h = margin * 2.0 + 14.0 + rows as f32 * cell_h;
    let mut out = String::new();
    let _ = writeln!(
        out,
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{page_w:.2}mm\" height=\"{page_h:.2}mm\" viewBox=\"0 0 {page_w:.2} {page_h:.2}\">"
    );
    let _ = writeln!(out, "<rect x=\"0\" y=\"0\" width=\"{page_w:.2}\" height=\"{page_h:.2}\" fill=\"#ffffff\"/>");
    let mut y = margin + 4.0;
    let _ = writeln!(
        out,
        "<text x=\"{:.2}\" y=\"{:.2}\" font-family=\"DejaVu Sans, Arial, sans-serif\" font-size=\"5\" font-weight=\"bold\" fill=\"#111111\">ElectCraft · catalogo simboli CEI ({})</text>",
        margin,
        y,
        symbols().len()
    );
    y += 12.0;
    let mut col = 0usize;
    for cat in Category::ALL {
        if col != 0 {
            y += cell_h;
            col = 0;
        }
        let _ = writeln!(
            out,
            "<text x=\"{margin:.2}\" y=\"{:.2}\" font-family=\"DejaVu Sans, Arial, sans-serif\" font-size=\"4\" font-weight=\"bold\" fill=\"#0b5cad\">{}</text>",
            y + 4.0,
            xml_escape(cat.label_it())
        );
        y += cell_h * 0.7;
        for def in symbols().iter().filter(|s| s.category == cat) {
            if col == cols {
                col = 0;
                y += cell_h;
            }
            let x = margin + col as f32 * cell_w;
            let _ = writeln!(
                out,
                "<rect x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" fill=\"none\" stroke=\"#d7dce2\" stroke-width=\"0.2\"/>",
                x + 1.0,
                y + 1.0,
                cell_w - 2.0,
                cell_h - 2.0
            );
            // preview
            let dummy = Element::new(0, def.id, 0.0, 0.0);
            let ctx = crate::symbols::DrawCtx {
                w: def.width,
                h: def.height,
                mode: DrawMode::SingleLine,
                element: &dummy,
            };
            let locals = (def.draw)(&ctx);
            let box_x = x + 6.0;
            let box_w = 42.0;
            let box_h = cell_h - 8.0;
            let s = (box_w / def.width.max(1.0))
                .min(box_h / def.height.max(1.0))
                .min(1.6);
            let cx = box_x + box_w * 0.5;
            let cy = y + cell_h * 0.5;
            let map = |p: [f32; 2]| [cx + p[0] * s, cy + p[1] * s];
            for prim in locals {
                match prim {
                    Prim::Path {
                        pts,
                        closed,
                        fill,
                        dash,
                    } => {
                        let pts: Vec<[f32; 2]> = pts.into_iter().map(map).collect();
                        let mut d = fmt_pts(&pts);
                        if closed {
                            d.push('Z');
                        }
                        let style = if fill {
                            "fill=\"#111111\" stroke=\"none\"".to_string()
                        } else {
                            let mut s = "fill=\"none\" stroke=\"#111111\" stroke-width=\"0.35\"".to_string();
                            if dash {
                                s.push_str(" stroke-dasharray=\"1.5 1\"");
                            }
                            s
                        };
                        let _ = writeln!(out, "<path d=\"{d}\" {style} stroke-linejoin=\"round\"/>");
                    }
                    Prim::Circle { c, r, fill, dash } => {
                        let c = map(c);
                        if fill {
                            let _ = writeln!(out, "<circle cx=\"{:.2}\" cy=\"{:.2}\" r=\"{:.2}\" fill=\"#111111\"/>", c[0], c[1], r * s);
                        } else {
                            let d = if dash { " stroke-dasharray=\"1.5 1\"" } else { "" };
                            let _ = writeln!(out, "<circle cx=\"{:.2}\" cy=\"{:.2}\" r=\"{:.2}\" fill=\"none\" stroke=\"#111111\" stroke-width=\"0.35\"{d}/>", c[0], c[1], r * s);
                        }
                    }
                    Prim::Arc { c, r, from, to, dash } => {
                        let pts: Vec<[f32; 2]> = arc_points(c, r, from, to, 20).into_iter().map(map).collect();
                        let d = fmt_pts(&pts);
                        let da = if dash { " stroke-dasharray=\"1.5 1\"" } else { "" };
                        let _ = writeln!(out, "<path d=\"{d}\" fill=\"none\" stroke=\"#111111\" stroke-width=\"0.35\"{da}/>");
                    }
                    Prim::Text { at, text, size, align } => {
                        let at = map(at);
                        let anchor = match align {
                            TA::Start => "start",
                            TA::Center => "middle",
                            TA::End => "end",
                        };
                        let _ = writeln!(
                            out,
                            "<text x=\"{:.2}\" y=\"{:.2}\" font-family=\"DejaVu Sans, Arial, sans-serif\" font-size=\"{:.2}\" fill=\"#111111\" text-anchor=\"{anchor}\" dominant-baseline=\"central\">{}</text>",
                            at[0],
                            at[1],
                            size * s,
                            xml_escape(&text)
                        );
                    }
                }
            }
            let tx = x + 54.0;
            let _ = writeln!(
                out,
                "<text x=\"{tx:.2}\" y=\"{:.2}\" font-family=\"DejaVu Sans, Arial, sans-serif\" font-size=\"3.1\" font-weight=\"bold\" fill=\"#111111\">{}</text>",
                y + 9.0,
                xml_escape(def.name)
            );
            let _ = writeln!(
                out,
                "<text x=\"{tx:.2}\" y=\"{:.2}\" font-family=\"DejaVu Sans, Arial, sans-serif\" font-size=\"2.3\" fill=\"#555b66\">{}</text>",
                y + 15.0,
                xml_escape(&format!("{} · {}", def.id, def.cei))
            );
            let _ = writeln!(
                out,
                "<text x=\"{tx:.2}\" y=\"{:.2}\" font-family=\"DejaVu Sans, Arial, sans-serif\" font-size=\"2.2\" fill=\"#555b66\">{}</text>",
                y + 20.5,
                xml_escape(def.keywords)
            );
            col += 1;
        }
        if col != 0 {
            y += cell_h;
            col = 0;
        }
    }
    let _ = writeln!(out, "</svg>\n");
    out
}
