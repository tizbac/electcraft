//! WYSIWYG page renderer shared by the editor canvas and by SVG/PDF/DXF export.
//!
//! `render_page` returns vector primitives in sheet millimetres with semantic
//! colour roles, so the editor and every export draw exactly the same page.

use std::collections::{BTreeMap, BTreeSet};

use crate::model::{
    DrawMode, Element, Endpoint, Id, Page, PageKind, Project, Pt, Wire, WireKind, element_bounds,
    transform_point,
};
use crate::symbols::{
    self, Category, DrawCtx, Prim, SymbolDef, TextAlign, arc_points, symbols,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Ink,
    Muted,
    Grid,
    Frame,
    Paper,
    Neutral,
    Pe,
    DcPos,
    DcNeg,
    Control,
    Data,
    Accent,
}

#[derive(Clone, Debug)]
pub enum Shape {
    Path {
        pts: Vec<Pt>,
        closed: bool,
        fill: bool,
        dash: bool,
    },
    Circle {
        c: Pt,
        r: f32,
        fill: bool,
        dash: bool,
    },
    Arc {
        c: Pt,
        r: f32,
        from: f32,
        to: f32,
        dash: bool,
    },
    Text {
        at: Pt,
        text: String,
        size: f32,
        align: TextAlign,
        bold: bool,
    },
}

#[derive(Clone, Debug)]
pub struct DrawPrim {
    pub shape: Shape,
    pub role: Role,
    /// Stroke width in millimetres (0 = no stroke, filled shapes only).
    pub width: f32,
}

#[derive(Clone, Debug)]
pub struct RenderedPage {
    pub width: f32,
    pub height: f32,
    pub prims: Vec<DrawPrim>,
}

#[derive(Clone, Debug)]
pub struct RenderOptions {
    pub show_grid: bool,
    pub grid_mm: f32,
    pub show_title_block: bool,
    pub show_labels: bool,
    pub show_notes: bool,
    pub show_zones: bool,
    pub conductor_gap_mm: f32,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            show_grid: false,
            grid_mm: 10.0,
            show_title_block: true,
            show_labels: true,
            show_notes: false,
            show_zones: true,
            conductor_gap_mm: 2.3,
        }
    }
}

fn push_path(
    out: &mut Vec<DrawPrim>,
    pts: Vec<Pt>,
    closed: bool,
    fill: bool,
    dash: bool,
    role: Role,
    width: f32,
) {
    if pts.len() < 2 {
        return;
    }
    out.push(DrawPrim {
        shape: Shape::Path {
            pts,
            closed,
            fill,
            dash,
        },
        role,
        width,
    });
}

fn push_circle(
    out: &mut Vec<DrawPrim>,
    c: Pt,
    r: f32,
    fill: bool,
    dash: bool,
    role: Role,
    width: f32,
) {
    out.push(DrawPrim {
        shape: Shape::Circle { c, r, fill, dash },
        role,
        width,
    });
}

fn push_text(
    out: &mut Vec<DrawPrim>,
    at: Pt,
    text: impl Into<String>,
    size: f32,
    align: TextAlign,
    bold: bool,
    role: Role,
) {
    let text = text.into();
    if text.is_empty() {
        return;
    }
    out.push(DrawPrim {
        shape: Shape::Text {
            at,
            text,
            size,
            align,
            bold,
        },
        role,
        width: 0.0,
    });
}

fn line_prims(out: &mut Vec<DrawPrim>, a: Pt, b: Pt, width: f32, role: Role) {
    push_path(out, vec![a, b], false, false, false, role, width);
}

fn rect_prims(out: &mut Vec<DrawPrim>, x0: f32, y0: f32, x1: f32, y1: f32, width: f32, role: Role) {
    push_path(
        out,
        vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]],
        true,
        false,
        false,
        role,
        width,
    );
}

/// World position of a wire endpoint. Returns `None` for a dangling pin.
pub fn resolve_endpoint(page: &Page, ep: &Endpoint) -> Option<Pt> {
    match ep {
        Endpoint::Point { x, y } => Some([*x, *y]),
        Endpoint::Pin { element, pin } => {
            let el = page.elements.iter().find(|e| e.id == *element)?;
            let def = symbols::symbol(&el.symbol)?;
            let p = def.pins(page.mode()).get(*pin)?;
            Some(transform_point(el, [p.x, p.y]))
        }
    }
}

/// All pins of an element in sheet coordinates for the page drawing mode.
pub fn element_pins_world(page: &Page, el: &Element) -> Vec<Pt> {
    let Some(def) = symbols::symbol(&el.symbol) else {
        return Vec::new();
    };
    def.pins(page.mode())
        .iter()
        .map(|p| transform_point(el, [p.x, p.y]))
        .collect()
}

/// Full polyline of a wire: start, waypoints, end.
pub fn wire_path(page: &Page, wire: &Wire) -> Vec<Pt> {
    let mut pts = Vec::new();
    if let Some(a) = resolve_endpoint(page, &wire.from) {
        pts.push(a);
    }
    for w in &wire.waypoints {
        pts.push(*w);
    }
    if let Some(b) = resolve_endpoint(page, &wire.to) {
        pts.push(b);
    }
    pts
}

fn role_for_kind(kind: WireKind) -> Role {
    match kind {
        WireKind::Ac | WireKind::Control | WireKind::Signal => Role::Ink,
        WireKind::Neutral => Role::Neutral,
        WireKind::Pe | WireKind::Earth => Role::Pe,
        WireKind::DcPlus => Role::DcPos,
        WireKind::DcMinus => Role::DcNeg,
        WireKind::Data => Role::Data,
    }
}

fn role_for_conductor(kind: WireKind, label: &str) -> Role {
    let l = label.to_uppercase();
    if l.contains("PE") || l.contains("TERRA") {
        return Role::Pe;
    }
    if l == "N" || l == "PEN" || l.ends_with("+N") || l.contains("NEUTRO") {
        return Role::Neutral;
    }
    if l.contains("DC+") || l == "+" || l.starts_with("B+") {
        return Role::DcPos;
    }
    if l.contains("DC-") || l.contains("DC−") || l == "−" || l == "-" || l.starts_with("B-") {
        return Role::DcNeg;
    }
    role_for_kind(kind)
}

/// Automatic conductor names for a wire with `n` conductors.
pub fn phase_labels(wire: &Wire, n: usize) -> Vec<String> {
    if !wire.phases.is_empty() {
        let mut out = wire.phases.clone();
        while out.len() < n {
            out.push(format!("{}", out.len() + 1));
        }
        out.truncate(n);
        return out;
    }
    match wire.kind {
        WireKind::DcPlus | WireKind::DcMinus => {
            if n <= 2 {
                vec!["DC+".to_string(), "DC−".to_string()]
                    .into_iter()
                    .take(n)
                    .collect()
            } else {
                (0..n).map(|i| format!("DC{}", i + 1)).collect()
            }
        }
        WireKind::Control | WireKind::Signal | WireKind::Data => {
            (0..n).map(|i| format!("{}", i + 1)).collect()
        }
        _ => match n {
            1 => vec!["L".to_string()],
            2 => vec!["L".to_string(), "N".to_string()],
            3 => vec!["L1".to_string(), "L2".to_string(), "L3".to_string()],
            4 => vec![
                "L1".to_string(),
                "L2".to_string(),
                "L3".to_string(),
                "N".to_string(),
            ],
            5 => vec![
                "L1".to_string(),
                "L2".to_string(),
                "L3".to_string(),
                "N".to_string(),
                "PE".to_string(),
            ],
            _ => (0..n).map(|i| format!("{}", i + 1)).collect(),
        },
    }
}

fn polyline_length(pts: &[Pt]) -> f32 {
    pts.windows(2)
        .map(|w| ((w[1][0] - w[0][0]).powi(2) + (w[1][1] - w[0][1]).powi(2)).sqrt())
        .sum()
}

fn point_along_polyline(pts: &[Pt], target: f32) -> Option<(Pt, Pt)> {
    // Returns (point, unit direction of the segment).
    let mut remaining = target.max(0.0);
    for seg in pts.windows(2) {
        let dx = seg[1][0] - seg[0][0];
        let dy = seg[1][1] - seg[0][1];
        let len = (dx * dx + dy * dy).sqrt();
        if len < 1e-4 {
            continue;
        }
        if remaining <= len {
            let t = remaining / len;
            return Some((
                [seg[0][0] + dx * t, seg[0][1] + dy * t],
                [dx / len, dy / len],
            ));
        }
        remaining -= len;
    }
    let last = pts.last().copied()?;
    Some((last, [1.0, 0.0]))
}

fn offset_polyline(pts: &[Pt], distance: f32) -> Vec<Pt> {
    if pts.len() < 2 || distance == 0.0 {
        return pts.to_vec();
    }
    let mut normals: Vec<Pt> = Vec::with_capacity(pts.len() - 1);
    for seg in pts.windows(2) {
        let dx = seg[1][0] - seg[0][0];
        let dy = seg[1][1] - seg[0][1];
        let len = (dx * dx + dy * dy).sqrt();
        if len < 1e-4 {
            normals.push([0.0, 0.0]);
        } else {
            normals.push([-dy / len, dx / len]);
        }
    }
    let mut out = Vec::with_capacity(pts.len());
    for i in 0..pts.len() {
        let n = if i == 0 {
            normals[0]
        } else if i == pts.len() - 1 {
            normals[normals.len() - 1]
        } else {
            let a = normals[i - 1];
            let b = normals[i];
            let mut nx = a[0] + b[0];
            let mut ny = a[1] + b[1];
            let l = (nx * nx + ny * ny).sqrt();
            if l < 1e-4 {
                a
            } else {
                nx /= l;
                ny /= l;
                let cos_half = ((a[0] * nx + a[1] * ny).abs()).max(0.35);
                let scale = 1.0 / cos_half;
                [nx * scale, ny * scale]
            }
        };
        out.push([pts[i][0] + n[0] * distance, pts[i][1] + n[1] * distance]);
    }
    out
}

/// Transform local symbol primitives into page coordinates.
pub fn transform_prim(el: &Element, prim: &Prim, out: &mut Vec<(Prim, f32)>) {
    let scale_text = el.scale_x.abs().min(el.scale_y.abs()).max(0.2);
    match prim {
        Prim::Path {
            pts,
            closed,
            fill,
            dash,
        } => {
            out.push((
                Prim::Path {
                    pts: pts.iter().map(|p| transform_point(el, *p)).collect(),
                    closed: *closed,
                    fill: *fill,
                    dash: *dash,
                },
                0.35,
            ));
        }
        Prim::Circle { c, r, fill, dash } => {
            if (el.scale_x - el.scale_y).abs() < 1e-4 {
                out.push((
                    Prim::Circle {
                        c: transform_point(el, *c),
                        r: r * el.scale_x.abs(),
                        fill: *fill,
                        dash: *dash,
                    },
                    0.35,
                ));
            } else {
                let mut pts = Vec::with_capacity(32);
                for i in 0..32 {
                    let a = (i as f32 / 32.0) * std::f32::consts::TAU;
                    pts.push(transform_point(
                        el,
                        [c[0] + r * a.cos(), c[1] + r * a.sin()],
                    ));
                }
                out.push((
                    Prim::Path {
                        pts,
                        closed: true,
                        fill: *fill,
                        dash: *dash,
                    },
                    0.35,
                ));
            }
        }
        Prim::Arc {
            c,
            r,
            from,
            to,
            dash,
        } => {
            let pts = arc_points(*c, *r, *from, *to, 20)
                .into_iter()
                .map(|p| transform_point(el, p))
                .collect();
            out.push((
                Prim::Path {
                    pts,
                    closed: false,
                    fill: false,
                    dash: *dash,
                },
                0.35,
            ));
        }
        Prim::Text {
            at,
            text,
            size,
            align,
        } => {
            out.push((
                Prim::Text {
                    at: transform_point(el, *at),
                    text: text.clone(),
                    size: size * scale_text,
                    align: *align,
                },
                0.0,
            ));
        }
    }
}

/// Local primitives of a symbol for previews in the palette.
pub fn symbol_preview_prims(def: &SymbolDef, mode: DrawMode, element: &Element) -> Vec<Prim> {
    let ctx = DrawCtx {
        w: def.width,
        h: def.height,
        mode,
        element,
    };
    (def.draw)(&ctx)
}

fn wrap_text(text: &str, max_chars: usize) -> Vec<String> {
    let mut out = Vec::new();
    for raw in text.lines() {
        let line = raw.trim_end();
        if line.is_empty() {
            out.push(String::new());
            continue;
        }
        if line.chars().count() <= max_chars {
            out.push(line.to_string());
            continue;
        }
        let mut current = String::new();
        for word in line.split_whitespace() {
            if current.is_empty() {
                current.push_str(word);
            } else if current.chars().count() + 1 + word.chars().count() <= max_chars {
                current.push(' ');
                current.push_str(word);
            } else {
                out.push(std::mem::take(&mut current));
                current.push_str(word);
            }
        }
        if !current.is_empty() {
            out.push(current);
        }
    }
    out
}

fn truncate_chars(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

/// Position and wrapping of an element description label on the sheet.
#[derive(Clone, Debug)]
pub struct LabelLayout {
    pub lines: Vec<String>,
    /// Centre of the label text block in sheet millimetres.
    pub center: Pt,
    pub width: f32,
    pub height: f32,
    pub line_h: f32,
    /// Bounding box `[min_x, min_y, max_x, max_y]` used for hit testing.
    pub rect: [f32; 4],
}

fn rects_intersect(a: [f32; 4], b: [f32; 4]) -> bool {
    a[0] <= b[2] && a[2] >= b[0] && a[1] <= b[3] && a[3] >= b[1]
}

fn expand_rect(r: [f32; 4], m: f32) -> [f32; 4] {
    [r[0] - m, r[1] - m, r[2] + m, r[3] + m]
}

/// Compute the positions of all element description labels on a page.
///
/// Labels with `label_offset = Some([dx, dy])` are placed exactly at that
/// offset from the element centre. Automatic labels are placed on the side
/// (right, then left, then top, then bottom) avoiding other symbols, other
/// labels, the frame and the title block.
pub fn element_label_layouts(page: &Page) -> BTreeMap<Id, LabelLayout> {
    let mut out = BTreeMap::new();
    let (w, h) = page.dimensions_mm();
    let frame = [10.5, 10.5, w - 10.5, h - 10.5];
    let title_block = [w - 10.0 - 175.0 - 1.0, h - 10.0 - 46.0 - 1.0, w - 10.0 + 1.0, h - 10.0 + 1.0];

    let bounds: Vec<Option<[f32; 4]>> = page
        .elements
        .iter()
        .map(|el| {
            symbols::symbol(&el.symbol).map(|def| element_bounds(el, def.width, def.height))
        })
        .collect();
    let mut placed: Vec<[f32; 4]> = Vec::new();

    for (idx, el) in page.elements.iter().enumerate() {
        let label = el.label.trim();
        if label.is_empty() {
            continue;
        }
        let Some(b) = bounds[idx] else { continue };
        let lines = wrap_text(label, 14);
        let max_chars = lines.iter().map(|l| l.chars().count()).max().unwrap_or(1) as f32;
        let width = max_chars * 1.95 * 0.58 + 1.4;
        let line_h = 2.45;
        let height = lines.len().max(1) as f32 * line_h + 0.5;
        let cx = (b[0] + b[2]) * 0.5;
        let cy = (b[1] + b[3]) * 0.5;

        let make = |center: Pt| -> ([f32; 4], LabelLayout) {
            let rect = [
                center[0] - width * 0.5 - 0.5,
                center[1] - height * 0.5 - 0.3,
                center[0] + width * 0.5 + 0.5,
                center[1] + height * 0.5 + 0.3,
            ];
            (
                rect,
                LabelLayout {
                    lines: lines.clone(),
                    center,
                    width,
                    height,
                    line_h,
                    rect,
                },
            )
        };

        let chosen = if let Some(off) = el.label_offset {
            let (rect, layout) = make([el.x + off[0], el.y + off[1]]);
            placed.push(rect);
            layout
        } else {
            let candidates: [Pt; 4] = [
                [b[2] + 3.0 + width * 0.5, cy],
                [b[0] - 3.0 - width * 0.5, cy],
                [cx, b[1] - 2.8 - height * 0.5],
                [cx, b[3] + 2.8 + height * 0.5],
            ];
            let mut chosen_layout: Option<LabelLayout> = None;
            for center in candidates {
                let (rect, layout) = make(center);
                let inside = rect[0] >= frame[0]
                    && rect[1] >= frame[1]
                    && rect[2] <= frame[2]
                    && rect[3] <= frame[3];
                if !inside {
                    continue;
                }
                if rects_intersect(rect, title_block) {
                    continue;
                }
                let blocks_element = bounds.iter().enumerate().any(|(j, ob)| {
                    if j == idx {
                        return false;
                    }
                    ob.map(|other| rects_intersect(rect, expand_rect(other, 0.8)))
                        .unwrap_or(false)
                });
                if blocks_element {
                    continue;
                }
                let blocks_label = placed
                    .iter()
                    .any(|other| rects_intersect(rect, expand_rect(*other, 0.8)));
                if blocks_label {
                    continue;
                }
                chosen_layout = Some(layout);
                break;
            }
            match chosen_layout {
                Some(l) => {
                    placed.push(l.rect);
                    l
                }
                None => {
                    // Fallback: right side even if crowded (paper mask keeps it legible).
                    let (rect, layout) = make(candidates[0]);
                    placed.push(rect);
                    layout
                }
            }
        };
        out.insert(el.id, chosen);
    }
    out
}

fn render_wires(project: &Project, page: &Page, options: &RenderOptions, out: &mut Vec<DrawPrim>) {
    let _ = project;
    let multiline = page.mode() == DrawMode::MultiLine;
    let mut point_users: BTreeMap<(i64, i64), BTreeSet<u64>> = BTreeMap::new();

    for wire in &page.wires {
        let pts = wire_path(page, wire);
        if pts.len() < 2 {
            continue;
        }
        for pt in [pts.first().copied(), pts.last().copied()].into_iter().flatten() {
            let key = ((pt[0] * 20.0).round() as i64, (pt[1] * 20.0).round() as i64);
            point_users.entry(key).or_default().insert(wire.id);
        }
        let n = (wire.conductors as usize).clamp(1, 32);
        let total_len = polyline_length(&pts);
        if total_len < 0.2 {
            continue;
        }
        let label_text = match (wire.sections.trim(), wire.label.trim()) {
            ("", "") => String::new(),
            ("", l) => l.to_string(),
            (s, "") => s.to_string(),
            (s, l) => format!("{s} · {l}"),
        };

        if multiline {
            let gap = options.conductor_gap_mm.max(1.2);
            let labels = phase_labels(wire, n);
            let half = (n.saturating_sub(1) as f32) * gap * 0.5;
            for i in 0..n {
                let off = half - i as f32 * gap;
                let path = offset_polyline(&pts, off);
                let role = role_for_conductor(wire.kind, &labels[i]);
                push_path(out, path.clone(), false, false, false, role, 0.35);
                if let Some((p, dir)) = point_along_polyline(&path, total_len * 0.5) {
                    let norm = [-dir[1], dir[0]];
                    let lx = p[0] + norm[0] * 2.6;
                    let ly = p[1] + norm[1] * 2.6 + 0.7;
                    push_text(
                        out,
                        [lx, ly],
                        labels[i].clone(),
                        1.75,
                        TextAlign::Center,
                        false,
                        role,
                    );
                }
            }
            if !label_text.is_empty() {
                if let Some((p, dir)) = point_along_polyline(&pts, total_len * 0.5) {
                    let norm = [-dir[1], dir[0]];
                    let dist = half + 4.4;
                    push_text(
                        out,
                        [p[0] + norm[0] * dist, p[1] + norm[1] * dist],
                        label_text,
                        1.95,
                        TextAlign::Center,
                        false,
                        Role::Muted,
                    );
                }
            }
        } else {
            let role = role_for_kind(wire.kind);
            push_path(out, pts.clone(), false, false, false, role, 0.42);
            if n > 1 {
                if let Some((p, dir)) = point_along_polyline(&pts, total_len * 0.5) {
                    let norm = [-dir[1], dir[0]];
                    let ticks = n.min(4) as f32;
                    let spacing = 1.25;
                    let start = -(ticks - 1.0) * 0.5 * spacing;
                    for i in 0..n.min(4) {
                        let along = start + i as f32 * spacing;
                        let cx = p[0] + dir[0] * along;
                        let cy = p[1] + dir[1] * along;
                        let a = [cx - norm[0] * 1.7 - dir[0] * 0.8, cy - norm[1] * 1.7 - dir[1] * 0.8];
                        let b = [cx + norm[0] * 1.7 + dir[0] * 0.8, cy + norm[1] * 1.7 + dir[1] * 0.8];
                        line_prims(out, a, b, 0.35, role);
                    }
                }
            }
            if !label_text.is_empty() {
                if let Some((p, dir)) = point_along_polyline(&pts, total_len * 0.5) {
                    let norm = [-dir[1], dir[0]];
                    // Keep the label on the upper/left side of the wire.
                    let mut offset = 3.8;
                    if norm[1] > 0.2 || (norm[1].abs() <= 0.2 && norm[0] < 0.0) {
                        offset = -3.8;
                    }
                    push_text(
                        out,
                        [p[0] + norm[0] * offset, p[1] + norm[1] * offset],
                        label_text,
                        1.95,
                        TextAlign::Center,
                        false,
                        Role::Muted,
                    );
                }
            }
        }
    }

    // Junction dots wherever three or more wires meet.
    for ((kx, ky), users) in point_users {
        if users.len() >= 3 {
            let p = [kx as f32 / 20.0, ky as f32 / 20.0];
            push_circle(out, p, 1.25, true, false, Role::Ink, 0.0);
        }
    }
}

fn render_elements(page: &Page, options: &RenderOptions, out: &mut Vec<DrawPrim>) {
    for el in &page.elements {
        let Some(def) = symbols::symbol(&el.symbol) else {
            let [x0, y0, x1, y1] = element_bounds(el, 20.0, 20.0);
            rect_prims(out, x0, y0, x1, y1, 0.4, Role::Accent);
            push_text(
                out,
                [(x0 + x1) * 0.5, (y0 + y1) * 0.5],
                format!("? {}", el.symbol),
                2.0,
                TextAlign::Center,
                true,
                Role::Accent,
            );
            continue;
        };
        let local = symbol_preview_prims(def, page.mode(), el);
        let mut transformed = Vec::new();
        for prim in &local {
            transform_prim(el, prim, &mut transformed);
        }
        for (prim, width) in transformed {
            match prim {
                Prim::Path {
                    pts,
                    closed,
                    fill,
                    dash,
                } => {
                    if fill {
                        push_path(out, pts, closed, true, dash, Role::Ink, 0.0);
                    } else {
                        push_path(out, pts, closed, false, dash, Role::Ink, width);
                    }
                }
                Prim::Circle {
                    c,
                    r,
                    fill,
                    dash,
                } => push_circle(
                    out,
                    c,
                    r,
                    fill,
                    dash,
                    Role::Ink,
                    if fill { 0.0 } else { width },
                ),
                Prim::Arc {
                    c,
                    r,
                    from,
                    to,
                    dash,
                } => push_path(
                    out,
                    arc_points(c, r, from, to, 20),
                    false,
                    false,
                    dash,
                    Role::Ink,
                    width,
                ),
                Prim::Text {
                    at,
                    text,
                    size,
                    align,
                } => push_text(out, at, text, size, align, false, Role::Ink),
            }
        }
    }

    if !options.show_labels {
        return;
    }
    let layouts = element_label_layouts(page);
    for el in &page.elements {
        let Some(def) = symbols::symbol(&el.symbol) else {
            continue;
        };
        let [x0, y0, x1, y1] = element_bounds(el, def.width, def.height);
        let cx = (x0 + x1) * 0.5;
        if !el.tag.trim().is_empty() {
            let tag = el.tag.trim();
            let tw = tag.chars().count() as f32 * 2.55 * 0.58 + 1.4;
            push_path(
                out,
                vec![
                    [x0 - 0.5, y0 - 2.85],
                    [x0 - 0.5 + tw, y0 - 2.85],
                    [x0 - 0.5 + tw, y0 + 0.25],
                    [x0 - 0.5, y0 + 0.25],
                ],
                true,
                true,
                false,
                Role::Paper,
                0.0,
            );
            push_text(
                out,
                [x0, y0 - 1.3],
                tag,
                2.55,
                TextAlign::Start,
                true,
                Role::Ink,
            );
        }
        // Description label: auto side placement or manually dragged offset.
        if let Some(layout) = layouts.get(&el.id) {
            let n = layout.lines.len().max(1) as f32;
            let first_y = layout.center[1] - (n - 1.0) * layout.line_h * 0.5;
            for (i, line) in layout.lines.iter().enumerate() {
                if line.is_empty() {
                    continue;
                }
                let y = first_y + i as f32 * layout.line_h;
                let lw = line.chars().count() as f32 * 1.95 * 0.58 + 1.2;
                push_path(
                    out,
                    vec![
                        [layout.center[0] - lw * 0.5, y - 1.25],
                        [layout.center[0] + lw * 0.5, y - 1.25],
                        [layout.center[0] + lw * 0.5, y + 1.25],
                        [layout.center[0] - lw * 0.5, y + 1.25],
                    ],
                    true,
                    true,
                    false,
                    Role::Paper,
                    0.0,
                );
                push_text(
                    out,
                    [layout.center[0], y],
                    line.clone(),
                    1.95,
                    TextAlign::Center,
                    false,
                    Role::Muted,
                );
            }
        }
        let mut y = y1 + 3.1;
        if options.show_notes && !el.notes.trim().is_empty() {
            for line in wrap_text(el.notes.trim(), 24) {
                if !line.is_empty() {
                    let lw = line.chars().count() as f32 * 1.7 * 0.58 + 1.2;
                    push_path(
                        out,
                        vec![
                            [cx - lw * 0.5, y - 1.1],
                            [cx + lw * 0.5, y - 1.1],
                            [cx + lw * 0.5, y + 1.1],
                            [cx - lw * 0.5, y + 1.1],
                        ],
                        true,
                        true,
                        false,
                        Role::Paper,
                        0.0,
                    );
                    push_text(out, [cx, y], line, 1.7, TextAlign::Center, false, Role::Muted);
                }
                y += 2.1;
            }
        }
    }
}

fn render_title_block(project: &Project, page: &Page, page_index: usize, out: &mut Vec<DrawPrim>) {
    let (w, h) = page.dimensions_mm();
    let tb_w = 175.0;
    let tb_h = 46.0;
    let x0 = w - 10.0 - tb_w;
    let y0 = h - 10.0 - tb_h;
    let x1 = w - 10.0;
    let y1 = h - 10.0;
    rect_prims(out, x0, y0, x1, y1, 0.5, Role::Frame);
    let split = x0 + 112.0;
    line_prims(out, [split, y0], [split, y1], 0.45, Role::Frame);
    line_prims(out, [x0, y0 + 15.0], [split, y0 + 15.0], 0.25, Role::Frame);
    line_prims(out, [x0, y0 + 30.0], [split, y0 + 30.0], 0.25, Role::Frame);
    line_prims(out, [x0, y0 + 38.0], [split, y0 + 38.0], 0.25, Role::Frame);

    // Right column: 3 columns × 3 rows
    let rx0 = split;
    let rw = (x1 - rx0) / 3.0;
    for i in 1..3 {
        let x = rx0 + rw * i as f32;
        line_prims(out, [x, y0], [x, y1], 0.25, Role::Frame);
    }
    for y in [y0 + 16.0, y0 + 30.0] {
        line_prims(out, [rx0, y], [x1, y], 0.25, Role::Frame);
    }

    let project_title = truncate_chars(project.title.trim(), 48);
    push_text(
        out,
        [x0 + 3.0, y0 + 5.2],
        project_title,
        3.1,
        TextAlign::Start,
        true,
        Role::Ink,
    );
    let mut sub = String::new();
    if !project.location.trim().is_empty() {
        sub.push_str(project.location.trim());
    }
    if !project.client.trim().is_empty() {
        if !sub.is_empty() {
            sub.push_str(" · ");
        }
        sub.push_str(project.client.trim());
    }
    push_text(
        out,
        [x0 + 3.0, y0 + 10.8],
        truncate_chars(&sub, 70),
        2.0,
        TextAlign::Start,
        false,
        Role::Muted,
    );
    push_text(
        out,
        [x0 + 3.0, y0 + 19.8],
        truncate_chars(page.title.trim(), 44),
        3.8,
        TextAlign::Start,
        true,
        Role::Ink,
    );
    push_text(
        out,
        [x0 + 3.0, y0 + 26.2],
        truncate_chars(page.description.trim(), 72),
        1.95,
        TextAlign::Start,
        false,
        Role::Muted,
    );
    push_text(
        out,
        [x0 + 3.0, y0 + 34.0],
        format!(
            "Committente: {}",
            truncate_chars(
                if project.client.trim().is_empty() { "—" } else { project.client.trim() },
                28
            )
        ),
        1.95,
        TextAlign::Start,
        false,
        Role::Ink,
    );
    push_text(
        out,
        [x0 + 58.0, y0 + 34.0],
        format!(
            "Progettista: {}",
            truncate_chars(
                if project.designer.trim().is_empty() { "—" } else { project.designer.trim() },
                24
            )
        ),
        1.95,
        TextAlign::Start,
        false,
        Role::Ink,
    );
    push_text(
        out,
        [x0 + 3.0, y0 + 42.0],
        truncate_chars(
            &format!("ElectCraft · {} · {}", page.kind.label_it(), page.kind.cei_ref()),
            60,
        ),
        1.75,
        TextAlign::Start,
        false,
        Role::Muted,
    );

    let total = project.pages.len().max(1);
    let cells: [(&str, String); 9] = [
        ("TAVOLA", format!("{} / {}", page_index + 1, total)),
        ("REVISIONE", {
            let r = page.revision.trim();
            if r.is_empty() {
                project.revision.trim().to_string()
            } else {
                r.to_string()
            }
        }),
        ("SCALA", "NTS".to_string()),
        ("FORMATO", page.paper.label().to_string()),
        (
            "DATA",
            if project.date.trim().is_empty() {
                "—".to_string()
            } else {
                project.date.trim().to_string()
            },
        ),
        ("TIPO", page.kind.short_label().to_string()),
        ("TAVOLE", format!("{total}")),
        ("REV. PROGETTO", project.revision.trim().to_string()),
        ("PAGINA", format!("{}/{}", page_index + 1, total)),
    ];
    for (i, (label, value)) in cells.iter().enumerate() {
        let col = i % 3;
        let row = i / 3;
        let cx = rx0 + rw * (col as f32 + 0.5);
        let ty = y0 + 16.0 * row as f32;
        push_text(
            out,
            [cx, ty + 3.0],
            *label,
            1.45,
            TextAlign::Center,
            false,
            Role::Muted,
        );
        push_text(
            out,
            [cx, ty + 9.4],
            value.clone(),
            if i == 0 { 3.0 } else { 2.25 },
            TextAlign::Center,
            i == 0,
            Role::Ink,
        );
    }
}

fn render_grid(page: &Page, options: &RenderOptions, out: &mut Vec<DrawPrim>) {
    let (w, h) = page.dimensions_mm();
    let step = options.grid_mm.max(2.0);
    let margin = 10.0;
    let mut x = margin + step;
    while x < w - margin {
        line_prims(out, [x, margin], [x, h - margin], 0.12, Role::Grid);
        x += step;
    }
    let mut y = margin + step;
    while y < h - margin {
        line_prims(out, [margin, y], [w - margin, y], 0.12, Role::Grid);
        y += step;
    }
}

fn render_frame(page: &Page, options: &RenderOptions, out: &mut Vec<DrawPrim>) {
    let (w, h) = page.dimensions_mm();
    rect_prims(out, 8.0, 8.0, w - 8.0, h - 8.0, 0.25, Role::Frame);
    rect_prims(out, 10.0, 10.0, w - 10.0, h - 10.0, 0.55, Role::Frame);
    if !options.show_zones {
        return;
    }
    // Zone references along the frame (1..8, A..F).
    let cols = 8;
    let rows = 6;
    for i in 0..cols {
        let x0 = 10.0 + (w - 20.0) * i as f32 / cols as f32;
        let x1 = 10.0 + (w - 20.0) * (i + 1) as f32 / cols as f32;
        let cx = (x0 + x1) * 0.5;
        let s = format!("{}", i + 1);
        push_text(out, [cx, 9.0], s.clone(), 1.7, TextAlign::Center, false, Role::Muted);
        push_text(out, [cx, h - 9.0], s, 1.7, TextAlign::Center, false, Role::Muted);
        if i > 0 {
            line_prims(out, [x0, 8.0], [x0, 10.0], 0.25, Role::Frame);
            line_prims(out, [x0, h - 10.0], [x0, h - 8.0], 0.25, Role::Frame);
        }
    }
    for i in 0..rows {
        let y0 = 10.0 + (h - 20.0) * i as f32 / rows as f32;
        let y1 = 10.0 + (h - 20.0) * (i + 1) as f32 / rows as f32;
        let cy = (y0 + y1) * 0.5;
        let s = (b'A' + i as u8) as char;
        push_text(out, [9.0, cy], s.to_string(), 1.7, TextAlign::Center, false, Role::Muted);
        push_text(out, [w - 9.0, cy], s.to_string(), 1.7, TextAlign::Center, false, Role::Muted);
        if i > 0 {
            line_prims(out, [8.0, y0], [10.0, y0], 0.25, Role::Frame);
            line_prims(out, [w - 10.0, y0], [w - 8.0, y0], 0.25, Role::Frame);
        }
    }
}

fn render_legend(project: &Project, page: &Page, out: &mut Vec<DrawPrim>) {
    let (w, h) = page.dimensions_mm();
    let area_x0 = 16.0;
    let area_x1 = w - 16.0;
    let area_y0 = 16.0;
    let area_y1 = h - 60.0;

    push_text(
        out,
        [(area_x0 + area_x1) * 0.5, area_y0 + 4.0],
        "LEGENDA SIMBOLI CEI",
        4.2,
        TextAlign::Center,
        true,
        Role::Ink,
    );
    push_text(
        out,
        [(area_x0 + area_x1) * 0.5, area_y0 + 9.8],
        "Simboli impiegati nelle tavole del progetto · riferimenti CEI 3-14 / 3-15 / 3-19 / 3-20 / 3-23",
        2.0,
        TextAlign::Center,
        false,
        Role::Muted,
    );

    let used = project.used_symbols();
    let mut defs: Vec<&SymbolDef> = if used.is_empty() {
        symbols().iter().collect()
    } else {
        used.iter()
            .filter_map(|id| symbols::symbol(id))
            .collect()
    };
    defs.sort_by_key(|d| (d.category, d.name));

    let mut grouped: Vec<(Category, Vec<&SymbolDef>)> = Vec::new();
    for def in defs {
        if let Some((_, list)) = grouped.iter_mut().find(|(c, _)| *c == def.category) {
            list.push(def);
        } else {
            grouped.push((def.category, vec![def]));
        }
    }
    grouped.sort_by_key(|(c, _)| *c);

    let cols = 2usize;
    let col_gap = 8.0;
    let col_w = (area_x1 - area_x0 - col_gap) / cols as f32;
    let top = area_y0 + 16.0;
    let avail_h = (area_y1 - top).max(20.0);
    let total_items: usize = grouped.iter().map(|(_, l)| l.len() + 1).sum();
    let per_col = (total_items + cols - 1) / cols;
    let row_h = (avail_h / per_col.max(1) as f32).clamp(8.0, 14.0);
    let preview_h = (row_h - 2.0).clamp(5.0, 12.0);
    let preview_w = preview_h * 1.55;

    // Build sequential cells with category headers.
    let mut cells: Vec<(Option<Category>, Option<&SymbolDef>)> = Vec::new();
    for (cat, list) in &grouped {
        cells.push((Some(*cat), None));
        for def in list {
            cells.push((None, Some(*def)));
        }
    }

    let mut cursor_y = top;
    let mut cursor_col = 0usize;
    for (header, def) in cells {
        if cursor_y + row_h > area_y1 + 1.0 {
            cursor_col += 1;
            cursor_y = top;
            if cursor_col >= cols {
                break;
            }
        }
        let x = area_x0 + col_w * cursor_col as f32 + if cursor_col > 0 { col_gap } else { 0.0 };
        if let Some(cat) = header {
            push_text(
                out,
                [x, cursor_y + row_h * 0.55],
                cat.label_it().to_uppercase(),
                2.35,
                TextAlign::Start,
                true,
                Role::Accent,
            );
            line_prims(
                out,
                [x, cursor_y + row_h * 0.92],
                [x + col_w, cursor_y + row_h * 0.92],
                0.25,
                Role::Frame,
            );
            cursor_y += row_h;
            continue;
        }
        let Some(def) = def else { continue };
        let py0 = cursor_y + (row_h - preview_h) * 0.5;
        let px0 = x;
        let px1 = x + preview_w;
        let py1 = py0 + preview_h;
        rect_prims(out, px0, py0, px1, py1, 0.15, Role::Grid);
        let dummy = Element::new(0, def.id, 0.0, 0.0);
        let locals = symbol_preview_prims(def, DrawMode::SingleLine, &dummy);
        let sx = (preview_w - 3.0) / def.width.max(1.0);
        let sy = (preview_h - 2.2) / def.height.max(1.0);
        let s = sx.min(sy).max(0.15);
        let cx = (px0 + px1) * 0.5;
        let cy = (py0 + py1) * 0.5;
        let mut tmp = Vec::new();
        for prim in &locals {
            transform_prim(&dummy, prim, &mut tmp);
        }
        for (prim, width) in tmp {
            match prim {
                Prim::Path {
                    pts,
                    closed,
                    fill,
                    dash,
                } => {
                    let pts = pts
                        .into_iter()
                        .map(|p| [cx + p[0] * s, cy + p[1] * s])
                        .collect();
                    push_path(
                        out,
                        pts,
                        closed,
                        fill,
                        dash,
                        Role::Ink,
                        if fill { 0.0 } else { width * 0.8 },
                    );
                }
                Prim::Circle {
                    c,
                    r,
                    fill,
                    dash,
                } => push_circle(
                    out,
                    [cx + c[0] * s, cy + c[1] * s],
                    r * s,
                    fill,
                    dash,
                    Role::Ink,
                    if fill { 0.0 } else { width * 0.8 },
                ),
                Prim::Arc {
                    c,
                    r,
                    from,
                    to,
                    dash,
                } => push_path(
                    out,
                    arc_points(c, r, from, to, 16)
                        .into_iter()
                        .map(|p| [cx + p[0] * s, cy + p[1] * s])
                        .collect(),
                    false,
                    false,
                    dash,
                    Role::Ink,
                    width * 0.8,
                ),
                Prim::Text {
                    at,
                    text,
                    size,
                    align,
                } => push_text(
                    out,
                    [cx + at[0] * s, cy + at[1] * s],
                    text,
                    (size * s).max(0.8),
                    align,
                    false,
                    Role::Ink,
                ),
            }
        }
        let tx = px1 + 2.5;
        push_text(
            out,
            [tx, py0 + preview_h * 0.30],
            def.name,
            2.2,
            TextAlign::Start,
            true,
            Role::Ink,
        );
        push_text(
            out,
            [tx, py0 + preview_h * 0.62],
            format!("{} · {}", def.id, def.cei),
            1.55,
            TextAlign::Start,
            false,
            Role::Muted,
        );
        push_text(
            out,
            [tx, py0 + preview_h * 0.86],
            format!("Prefisso: {} · {}", def.tag_prefix, def.category.label_it()),
            1.5,
            TextAlign::Start,
            false,
            Role::Muted,
        );
        cursor_y += row_h;
    }
}

fn render_component_list(project: &Project, page: &Page, out: &mut Vec<DrawPrim>) {
    let (w, h) = page.dimensions_mm();
    let area_x0 = 16.0;
    let area_x1 = w - 16.0;
    let area_y0 = 16.0;
    let area_y1 = h - 60.0;

    push_text(
        out,
        [(area_x0 + area_x1) * 0.5, area_y0 + 4.0],
        "DISTINTA COMPONENTI",
        4.2,
        TextAlign::Center,
        true,
        Role::Ink,
    );
    push_text(
        out,
        [(area_x0 + area_x1) * 0.5, area_y0 + 9.8],
        "Componenti installati nelle tavole del progetto · posizione, simbolo, descrizione e note",
        2.0,
        TextAlign::Center,
        false,
        Role::Muted,
    );

    let mut rows: Vec<(String, String, String, String, String)> = Vec::new();
    for (pi, p) in project.pages.iter().enumerate() {
        if p.kind.is_generated() {
            continue;
        }
        for e in &p.elements {
            let name = symbols::symbol(&e.symbol)
                .map(|d| d.name.to_string())
                .unwrap_or_else(|| e.symbol.clone());
            rows.push((
                e.tag.clone(),
                name,
                e.label.replace('\n', " · "),
                e.notes.replace('\n', " · "),
                format!("{}", pi + 1),
            ));
        }
    }
    rows.sort_by(|a, b| a.0.cmp(&b.0));
    if rows.is_empty() {
        push_text(
            out,
            [(area_x0 + area_x1) * 0.5, area_y0 + 30.0],
            "Nessun componente: aggiungi simboli alle tavole del progetto.",
            2.6,
            TextAlign::Center,
            false,
            Role::Muted,
        );
        return;
    }

    let top = area_y0 + 16.0;
    let cols = [
        (area_x0, area_x0 + 28.0, "POS."),
        (area_x0 + 28.0, area_x0 + 114.0, "SIMBOLO"),
        (area_x0 + 114.0, area_x0 + 245.0, "DESCRIZIONE"),
        (area_x0 + 245.0, area_x1 - 30.0, "NOTE"),
        (area_x1 - 30.0, area_x1, "PAG."),
    ];
    for (x0, x1, title) in cols {
        push_text(
            out,
            [x0 + 2.0, top + 2.4],
            title,
            1.9,
            TextAlign::Start,
            true,
            Role::Muted,
        );
        let _ = x1;
    }
    line_prims(out, [area_x0, top + 5.0], [area_x1, top + 5.0], 0.35, Role::Frame);

    let avail = (area_y1 - (top + 6.0)).max(10.0);
    let row_h = (avail / rows.len() as f32).clamp(3.6, 6.2);
    let font = (row_h * 0.40).clamp(1.45, 2.15);
    let mut y = top + 6.5;
    for (i, (tag, name, desc, notes, page)) in rows.iter().enumerate() {
        if y > area_y1 + 0.5 {
            break;
        }
        if i % 2 == 0 {
            push_path(
                out,
                vec![
                    [area_x0, y - row_h * 0.42],
                    [area_x1, y - row_h * 0.42],
                    [area_x1, y + row_h * 0.58],
                    [area_x0, y + row_h * 0.58],
                ],
                true,
                false,
                false,
                Role::Grid,
                0.05,
            );
        }
        let vals = [tag, name, desc, notes, page];
        for ((x0, x1, _), val) in cols.iter().zip(vals) {
            let max_chars = (((x1 - x0) / (font * 0.5)).floor() as usize).max(4);
            push_text(
                out,
                [x0 + 2.0, y],
                truncate_chars(val, max_chars),
                font,
                TextAlign::Start,
                false,
                Role::Ink,
            );
        }
        y += row_h;
    }
    let _ = page;
}

/// Render one sheet of the project.
pub fn render_page(project: &Project, page_index: usize, options: &RenderOptions) -> RenderedPage {
    let Some(page) = project.pages.get(page_index) else {
        return RenderedPage {
            width: 297.0,
            height: 210.0,
            prims: Vec::new(),
        };
    };
    let (w, h) = page.dimensions_mm();
    let mut prims = Vec::new();
    // Paper background.
    push_path(
        &mut prims,
        vec![[0.0, 0.0], [w, 0.0], [w, h], [0.0, h]],
        true,
        true,
        false,
        Role::Paper,
        0.0,
    );
    if options.show_grid {
        render_grid(page, options, &mut prims);
    }
    render_frame(page, options, &mut prims);

    match page.kind {
        PageKind::Legenda => render_legend(project, page, &mut prims),
        PageKind::Distinta => render_component_list(project, page, &mut prims),
        _ => {
            render_wires(project, page, options, &mut prims);
            render_elements(page, options, &mut prims);
            for note in &page.texts {
                push_text(
                    &mut prims,
                    [note.x, note.y],
                    note.text.clone(),
                    note.size,
                    TextAlign::Start,
                    note.bold,
                    Role::Ink,
                );
            }
        }
    }

    if options.show_title_block {
        render_title_block(project, page, page_index, &mut prims);
    }
    RenderedPage {
        width: w,
        height: h,
        prims,
    }
}

/// Convenience wrapper used by the CLI and tests.
pub fn render_page_svg(
    project: &Project,
    page_index: usize,
    options: &RenderOptions,
) -> Result<String, String> {
    if page_index >= project.pages.len() {
        return Err(format!(
            "pagina {} inesistente (il progetto ha {} pagine)",
            page_index + 1,
            project.pages.len()
        ));
    }
    let rendered = render_page(project, page_index, options);
    Ok(crate::svg::rendered_page_to_svg(&rendered))
}

/// Show every used symbol name (for tests and validation).
pub fn used_symbol_defs(project: &Project) -> Vec<&'static SymbolDef> {
    project
        .used_symbols()
        .into_iter()
        .filter_map(|id| symbols::symbol(&id))
        .collect()
}
