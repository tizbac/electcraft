//! Minimal vector PDF writer for ElectCraft sheets.
//!
//! Produces a valid PDF 1.4 with one page per project sheet, using the
//! built-in Helvetica / Helvetica-Bold Type1 fonts (WinAnsi encoding) and the
//! same rendered vector primitives as SVG. Units are converted from
//! millimetres to PostScript points (1 mm = 72/25.4 pt).

use crate::model::Project;
use crate::render::{DrawPrim, RenderOptions, RenderedPage, Role, Shape, render_page};
use crate::symbols::{TextAlign, arc_points};

const PT_PER_MM: f32 = 72.0 / 25.4;

fn role_rgb(role: Role) -> (f32, f32, f32) {
    let hex = crate::svg::role_hex(role);
    let r = u8::from_str_radix(&hex[1..3], 16).unwrap_or(0) as f32 / 255.0;
    let g = u8::from_str_radix(&hex[3..5], 16).unwrap_or(0) as f32 / 255.0;
    let b = u8::from_str_radix(&hex[5..7], 16).unwrap_or(0) as f32 / 255.0;
    (r, g, b)
}

/// Encode text for a PDF string literal using WinAnsi bytes written as
/// ASCII octal escapes (`\267`, `\260`, ...), so the content stream stays
/// valid UTF-8/ASCII while the built-in Type1 fonts receive the right bytes.
fn encode_pdf_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 2);
    let push_byte = |out: &mut String, b: u8| {
        if b < 0x80 && b != b'(' && b != b')' && b != b'\\' {
            out.push(b as char);
        } else if b == b'(' {
            out.push_str("\\(");
        } else if b == b')' {
            out.push_str("\\)");
        } else if b == b'\\' {
            out.push_str("\\\\");
        } else {
            out.push('\\');
            out.push_str(&format!("{:03o}", b));
        }
    };
    for ch in text.chars() {
        let ascii: Option<&str> = match ch {
            '(' => {
                out.push_str("\\(");
                continue;
            }
            ')' => {
                out.push_str("\\)");
                continue;
            }
            '\\' => {
                out.push_str("\\\\");
                continue;
            }
            '\n' | '\r' | '\t' => Some(" "),
            '−' | '–' | '—' => Some("-"),
            '…' => Some("..."),
            '·' => {
                push_byte(&mut out, 0xB7);
                continue;
            }
            '×' => Some("x"),
            '→' => Some("->"),
            '≤' => Some("<="),
            '≥' => Some(">="),
            'φ' => Some("phi"),
            'Δ' | 'δ' => Some("Delta"),
            '°' => {
                push_byte(&mut out, 0xB0);
                continue;
            }
            '²' => {
                push_byte(&mut out, 0xB2);
                continue;
            }
            '³' => {
                push_byte(&mut out, 0xB3);
                continue;
            }
            '€' => {
                push_byte(&mut out, 0x80);
                continue;
            }
            c if (c as u32) <= 0xFF => {
                push_byte(&mut out, c as u32 as u8);
                continue;
            }
            _ => Some("?"),
        };
        if let Some(a) = ascii {
            out.push_str(a);
        }
    }
    out
}

fn text_width_approx(text: &str, font_pt: f32, bold: bool) -> f32 {
    let factor = if bold { 0.58 } else { 0.53 };
    text.chars().count() as f32 * font_pt * factor
}

fn pdf_ops(prim: &DrawPrim, height_mm: f32, out: &mut String) {
    let (r, g, b) = role_rgb(prim.role);
    let conv = |p: [f32; 2]| -> (f32, f32) {
        (p[0] * PT_PER_MM, (height_mm - p[1]) * PT_PER_MM)
    };
    match &prim.shape {
        Shape::Path {
            pts,
            closed,
            fill,
            dash,
        } => {
            if pts.len() < 2 {
                return;
            }
            let pts_mm: Vec<[f32; 2]>;
            let use_pts: &[[f32; 2]] = if pts.len() == 2 {
                pts
            } else {
                pts_mm = pts.clone();
                &pts_mm
            };
            let mut s = String::new();
            if *fill {
                s.push_str(&format!("{r:.4} {g:.4} {b:.4} rg\n"));
            } else {
                s.push_str(&format!(
                    "{r:.4} {g:.4} {b:.4} RG\n{:.3} w\n",
                    prim.width.max(0.05) * PT_PER_MM
                ));
                if *dash {
                    s.push_str(&format!("[{:.2} {:.2}] 0 d\n", 2.2 * PT_PER_MM, 1.5 * PT_PER_MM));
                }
            }
            for (i, p) in use_pts.iter().enumerate() {
                let (x, y) = conv(*p);
                if i == 0 {
                    s.push_str(&format!("{x:.2} {y:.2} m\n"));
                } else {
                    s.push_str(&format!("{x:.2} {y:.2} l\n"));
                }
            }
            if *closed {
                s.push_str("h\n");
            }
            if *fill {
                s.push_str("f\n");
            } else {
                s.push_str("S\n");
                if *dash {
                    s.push_str("[] 0 d\n");
                }
            }
            out.push_str(&s);
        }
        Shape::Circle { c, r, fill, dash } => {
            let mut pts = Vec::with_capacity(32);
            for i in 0..32 {
                let a = (i as f32 / 32.0) * std::f32::consts::TAU;
                pts.push([c[0] + r * a.cos(), c[1] + r * a.sin()]);
            }
            let fake = DrawPrim {
                shape: Shape::Path {
                    pts,
                    closed: true,
                    fill: *fill,
                    dash: *dash,
                },
                role: prim.role,
                width: prim.width,
            };
            pdf_ops(&fake, height_mm, out);
        }
        Shape::Arc {
            c,
            r,
            from,
            to,
            dash,
        } => {
            let pts = arc_points(*c, *r, *from, *to, 24);
            let fake = DrawPrim {
                shape: Shape::Path {
                    pts,
                    closed: false,
                    fill: false,
                    dash: *dash,
                },
                role: prim.role,
                width: prim.width,
            };
            pdf_ops(&fake, height_mm, out);
        }
        Shape::Text {
            at,
            text,
            size,
            align,
            bold,
        } => {
            let font_pt = size * PT_PER_MM;
            let (mut x, y) = conv(*at);
            let width = text_width_approx(text, font_pt, *bold);
            match align {
                TextAlign::Start => {}
                TextAlign::Center => x -= width * 0.5,
                TextAlign::End => x -= width,
            }
            // vertical centre: baseline sits ~0.35 em below the centre
            let baseline = y - font_pt * 0.35;
            let font = if *bold { "/F2" } else { "/F1" };
            let encoded = encode_pdf_text(text);
            out.push_str(&format!(
                "{r:.4} {g:.4} {b:.4} rg\nBT\n{font} {font_pt:.2} Tf\n1 0 0 1 {x:.2} {baseline:.2} Tm\n({encoded}) Tj\nET\n"
            ));
        }
    }
}

fn page_content(page: &RenderedPage) -> String {
    let mut out = String::new();
    for prim in &page.prims {
        pdf_ops(prim, page.height, &mut out);
    }
    out
}

fn build_pdf(pages: &[RenderedPage]) -> Vec<u8> {
    // Objects: 1 catalog, 2 pages, 3 F1 Helvetica, 4 F2 Helvetica-Bold,
    // then per page: page object and content stream.
    let mut objects: Vec<Vec<u8>> = Vec::new();
    let page_count = pages.len();
    let kids: Vec<String> = (0..page_count)
        .map(|i| format!("{} 0 R", 5 + i * 2))
        .collect();
    objects.push(
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
    );
    objects.push(
        format!(
            "<< /Type /Pages /Kids [{}] /Count {} >>",
            kids.join(" "),
            page_count
        )
        .into_bytes(),
    );
    objects.push(
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"
            .to_vec(),
    );
    objects.push(
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>"
            .to_vec(),
    );
    for page in pages {
        let w_pt = page.width * PT_PER_MM;
        let h_pt = page.height * PT_PER_MM;
        let page_id = 5 + objects.len() - 3; // not used; ids assigned below
        let _ = page_id;
        let content = page_content(page);
        let content_id = objects.len() + 2; // current page object will be at len+2
        let page_obj = format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {w_pt:.2} {h_pt:.2}] /Resources << /Font << /F1 3 0 R /F2 4 0 R >> >> /Contents {content_id} 0 R >>"
        );
        objects.push(page_obj.into_bytes());
        let stream = format!(
            "<< /Length {} >>\nstream\n{}\nendstream",
            content.len(),
            content
        );
        objects.push(stream.into_bytes());
    }

    let mut pdf: Vec<u8> = Vec::new();
    pdf.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");
    let mut offsets: Vec<usize> = Vec::with_capacity(objects.len());
    for (i, obj) in objects.iter().enumerate() {
        offsets.push(pdf.len());
        pdf.extend_from_slice(format!("{} 0 obj\n", i + 1).as_bytes());
        pdf.extend_from_slice(obj);
        pdf.extend_from_slice(b"\nendobj\n");
    }
    let xref_pos = pdf.len();
    pdf.extend_from_slice(format!("xref\n0 {}\n", objects.len() + 1).as_bytes());
    pdf.extend_from_slice(b"0000000000 65535 f \n");
    for off in &offsets {
        pdf.extend_from_slice(format!("{off:010} 00000 n \n").as_bytes());
    }
    pdf.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref_pos}\n%%EOF\n",
            objects.len() + 1
        )
        .as_bytes(),
    );
    pdf
}

pub fn page_to_pdf(project: &Project, page_index: usize, options: &RenderOptions) -> Vec<u8> {
    let rendered = render_page(project, page_index, options);
    build_pdf(&[rendered])
}

pub fn project_to_pdf(project: &Project, options: &RenderOptions) -> Vec<u8> {
    let pages: Vec<RenderedPage> = (0..project.pages.len())
        .map(|i| render_page(project, i, options))
        .collect();
    build_pdf(&pages)
}
