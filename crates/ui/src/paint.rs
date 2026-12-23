//! Painting rendered pages, symbol previews and primitives on an egui canvas.

use eframe::egui;
use egui::{Align2, Color32, FontFamily, FontId, Painter, Pos2, Rect, Shape, Stroke, pos2, vec2};

use electcraft_core::model::{DrawMode, Element, Pt};
use electcraft_core::render::{RenderedPage, Role, Shape as RShape, symbol_preview_prims, transform_prim};
use electcraft_core::symbols::{Prim, SymbolDef, TextAlign, arc_points};

pub fn role_color(role: Role) -> Color32 {
    let hex = electcraft_core::svg::role_hex(role);
    let r = u8::from_str_radix(&hex[1..3], 16).unwrap_or(0);
    let g = u8::from_str_radix(&hex[3..5], 16).unwrap_or(0);
    let b = u8::from_str_radix(&hex[5..7], 16).unwrap_or(0);
    Color32::from_rgb(r, g, b)
}

fn align2(align: TextAlign) -> Align2 {
    match align {
        TextAlign::Start => Align2::LEFT_CENTER,
        TextAlign::Center => Align2::CENTER_CENTER,
        TextAlign::End => Align2::RIGHT_CENTER,
    }
}

fn dashed_segment(painter: &Painter, a: Pos2, b: Pos2, stroke: Stroke, dash: f32, gap: f32) {
    let delta = b - a;
    let len = delta.length();
    if len < 0.5 {
        return;
    }
    let dir = delta / len;
    let mut pos = 0.0;
    while pos < len {
        let end = (pos + dash).min(len);
        painter.line_segment([a + dir * pos, a + dir * end], stroke);
        pos += dash + gap;
    }
}

fn paint_polyline(
    painter: &Painter,
    pts: &[Pos2],
    closed: bool,
    fill: bool,
    dash: bool,
    stroke: Stroke,
    dash_len: f32,
    gap_len: f32,
) {
    if pts.is_empty() {
        return;
    }
    if fill && pts.len() >= 3 {
        painter.add(Shape::convex_polygon(pts.to_vec(), stroke.color, Stroke::NONE));
        return;
    }
    if pts.len() < 2 {
        return;
    }
    if dash {
        for w in pts.windows(2) {
            dashed_segment(painter, w[0], w[1], stroke, dash_len, gap_len);
        }
        if closed && pts.len() > 2 {
            dashed_segment(painter, pts[pts.len() - 1], pts[0], stroke, dash_len, gap_len);
        }
    } else if closed {
        painter.add(Shape::closed_line(pts.to_vec(), stroke));
    } else {
        painter.add(Shape::line(pts.to_vec(), stroke));
    }
}

/// Convert a sheet text size (millimetres) to screen pixels. Exports use the
/// same millimetre size (SVG `font-size` in mm, PDF `size * PT_PER_MM`), so the
/// conversion must be strictly linear in the zoom scale.
fn sheet_text_px(size_mm: f32, scale: f32) -> f32 {
    (size_mm * scale).max(0.1)
}

fn paint_text(
    painter: &Painter,
    pos: Pos2,
    text: &str,
    size_px: f32,
    align: TextAlign,
    bold: bool,
    color: Color32,
) {
    if text.is_empty() {
        return;
    }
    // Text must scale linearly with the sheet zoom, exactly like the vector
    // geometry. Any minimum-pixel clamp would make labels stay oversized when
    // zooming out and then jump when zooming back in.
    let size = size_px.max(0.1);
    let font = FontId::new(size, FontFamily::Proportional);
    let align = align2(align);
    painter.text(pos, align, text, font.clone(), color);
    if bold {
        // Slight double-strike gives a readable bold weight with default fonts;
        // the offset scales with the glyph size so the weight stays consistent.
        painter.text(pos + vec2(size * 0.022, 0.0), align, text, font, color);
    }
}

/// Paint a rendered page in screen space. `origin` is the screen position of
/// sheet (0, 0) and `scale` is screen pixels per millimetre.
pub fn paint_rendered(painter: &Painter, origin: Pos2, scale: f32, rendered: &RenderedPage) {
    let to_screen = |p: &[f32; 2]| -> Pos2 {
        pos2(origin.x + p[0] * scale, origin.y + p[1] * scale)
    };
    for dp in &rendered.prims {
        let color = role_color(dp.role);
        match &dp.shape {
            RShape::Path {
                pts,
                closed,
                fill,
                dash,
            } => {
                let screen: Vec<Pos2> = pts.iter().map(to_screen).collect();
                let width = (dp.width * scale).clamp(0.7, 8.0);
                let stroke = Stroke::new(width, color);
                if *fill {
                    paint_polyline(painter, &screen, true, true, *dash, stroke, 0.0, 0.0);
                } else {
                    paint_polyline(
                        painter,
                        &screen,
                        *closed,
                        false,
                        *dash,
                        stroke,
                        (2.2 * scale).max(2.0),
                        (1.5 * scale).max(1.5),
                    );
                }
            }
            RShape::Circle { c, r, fill, dash } => {
                let center = to_screen(c);
                let radius = (r * scale).max(0.6);
                if *fill {
                    painter.circle_filled(center, radius, color);
                } else if *dash {
                    let mut pts = Vec::with_capacity(33);
                    for i in 0..=32 {
                        let a = i as f32 / 32.0 * std::f32::consts::TAU;
                        pts.push(pos2(
                            center.x + radius * a.cos(),
                            center.y + radius * a.sin(),
                        ));
                    }
                    let stroke = Stroke::new((dp.width * scale).clamp(0.7, 8.0), color);
                    paint_polyline(
                        painter,
                        &pts,
                        true,
                        false,
                        true,
                        stroke,
                        (2.2 * scale).max(2.0),
                        (1.5 * scale).max(1.5),
                    );
                } else {
                    painter.circle_stroke(
                        center,
                        radius,
                        Stroke::new((dp.width * scale).clamp(0.7, 8.0), color),
                    );
                }
            }
            RShape::Arc {
                c,
                r,
                from,
                to,
                dash,
            } => {
                let pts: Vec<Pos2> = arc_points(*c, *r, *from, *to, 24)
                    .into_iter()
                    .map(|p| to_screen(&p))
                    .collect();
                let width = (dp.width * scale).clamp(0.7, 8.0);
                paint_polyline(
                    painter,
                    &pts,
                    false,
                    false,
                    *dash,
                    Stroke::new(width, color),
                    (2.2 * scale).max(2.0),
                    (1.5 * scale).max(1.5),
                );
            }
            RShape::Text {
                at,
                text,
                size,
                align,
                bold,
            } => {
                // Sheet text size is in millimetres, the same unit used by
                // SVG (`font-size`) and PDF (`size * PT_PER_MM`): multiply by
                // the zoom scale only so the canvas matches print/export.
                let px = sheet_text_px(*size, scale);
                paint_text(painter, to_screen(at), text, px, *align, *bold, color);
            }
        }
    }
}

/// Paint a symbol preview fitted inside `rect`.
pub fn paint_symbol_preview(painter: &Painter, def: &SymbolDef, rect: Rect, color: Color32) {
    let dummy = Element::new(0, def.id, 0.0, 0.0);
    let locals = symbol_preview_prims(def, DrawMode::SingleLine, &dummy);
    let mut world = Vec::new();
    for p in &locals {
        transform_prim(&dummy, p, &mut world);
    }
    let s = ((rect.width() - 8.0) / def.width.max(1.0))
        .min((rect.height() - 5.0) / def.height.max(1.0))
        .max(0.12);
    let cx = rect.center().x;
    let cy = rect.center().y;
    let map = |p: [f32; 2]| -> Pos2 { pos2(cx + p[0] * s, cy + p[1] * s) };
    for (prim, width) in world {
        paint_local_prim(painter, &prim, &map, color, s, width);
    }
}

fn paint_local_prim(
    painter: &Painter,
    prim: &Prim,
    map: &dyn Fn([f32; 2]) -> Pos2,
    color: Color32,
    scale: f32,
    width_mm: f32,
) {
    let width_px = (width_mm * scale).max(1.0);
    match prim {
        Prim::Path {
            pts,
            closed,
            fill,
            dash,
        } => {
            let screen: Vec<Pos2> = pts.iter().map(|p| map(*p)).collect();
            let stroke = Stroke::new(width_px, color);
            if *fill {
                paint_polyline(painter, &screen, true, true, false, stroke, 0.0, 0.0);
            } else {
                paint_polyline(
                    painter,
                    &screen,
                    *closed,
                    false,
                    *dash,
                    stroke,
                    (2.2 * scale).max(2.0),
                    (1.5 * scale).max(1.5),
                );
            }
        }
        Prim::Circle { c, r, fill, dash } => {
            let center = map(*c);
            let radius = (r * scale).max(0.5);
            if *fill {
                painter.circle_filled(center, radius, color);
            } else {
                painter.circle_stroke(center, radius, Stroke::new(width_px, color));
                let _ = dash;
            }
        }
        Prim::Arc {
            c,
            r,
            from,
            to,
            dash,
        } => {
            let pts: Vec<Pos2> = arc_points(*c, *r, *from, *to, 20)
                .into_iter()
                .map(|p| map(p))
                .collect();
            paint_polyline(
                painter,
                &pts,
                false,
                false,
                *dash,
                Stroke::new(width_px, color),
                (2.0 * scale).max(2.0),
                (1.5 * scale).max(1.5),
            );
        }
        Prim::Text {
            at,
            text,
            size,
            align,
        } => {
            // Keep symbol previews/ghosts consistent with sheet text: the
            // primitive size is already in millimetres scaled by `scale`.
            let px = sheet_text_px(*size, scale);
            paint_text(painter, map(*at), text, px, *align, false, color);
        }
    }
}

/// Paint a translucent placement ghost of a symbol at sheet coordinates.
#[allow(clippy::too_many_arguments)]
pub fn paint_symbol_ghost(
    painter: &Painter,
    def: &SymbolDef,
    mode: DrawMode,
    world: Pt,
    rotation: f32,
    origin: Pos2,
    scale: f32,
    color: Color32,
) {
    let dummy = Element::new(0, def.id, world[0], world[1]).with_rotation(rotation);
    let locals = symbol_preview_prims(def, mode, &dummy);
    let mut world_prims = Vec::new();
    for p in &locals {
        transform_prim(&dummy, p, &mut world_prims);
    }
    let map = |p: [f32; 2]| -> Pos2 { pos2(origin.x + p[0] * scale, origin.y + p[1] * scale) };
    for (prim, width) in world_prims {
        paint_local_prim(painter, &prim, &map, color, scale, width);
    }
}


#[cfg(test)]
mod tests {
    use super::sheet_text_px;

    #[test]
    fn canvas_text_size_scales_linearly_with_zoom_and_matches_sheet_mm() {
        // At 1 px/mm, a 2 mm text is 2 px; doubling the zoom doubles the font.
        assert!((sheet_text_px(2.0, 1.0) - 2.0).abs() < 1e-6);
        assert!((sheet_text_px(2.0, 2.0) - 4.0).abs() < 1e-6);
        assert!((sheet_text_px(2.0, 5.0) - 10.0).abs() < 1e-6);
        // Ratio between zoom levels is independent of text size (no clamping
        // in the normal zoom range).
        for size in [1.2f32, 2.2, 3.8, 10.0] {
            let a = sheet_text_px(size, 0.5);
            let b = sheet_text_px(size, 1.5);
            assert!((b / a - 3.0).abs() < 1e-5, "non linear scaling for size {size}");
        }
    }
}
