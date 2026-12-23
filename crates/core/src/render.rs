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

fn field_ci<'a>(el: &'a Element, keys: &[&str]) -> Option<&'a str> {
    for (k, v) in &el.fields {
        let kl = k.to_lowercase();
        if keys.iter().any(|want| kl == want.to_lowercase()) && !v.trim().is_empty() {
            return Some(v.trim());
        }
    }
    None
}

const DASH: &str = "---";

fn strip_unit(v: &str, unit: &str) -> String {
    let t = v.trim();
    if unit == "%" {
        if let Some(base) = t.strip_suffix('%') {
            return base.trim().to_string();
        }
    }
    let low = t.to_lowercase();
    let ul = unit.to_lowercase();
    if low.ends_with(&ul) && t.len() > unit.len() {
        let base = t[..t.len() - unit.len()].trim_end();
        if base
            .chars()
            .last()
            .map(|c| c.is_ascii_digit() || c == ')' || c == '²')
            .unwrap_or(false)
        {
            return base.to_string();
        }
    }
    t.to_string()
}

fn clean_value(v: &str) -> String {
    let t = v.trim();
    if t.is_empty() {
        DASH.to_string()
    } else {
        t.to_string()
    }
}

fn parse_number(s: &str) -> Option<f32> {
    let cleaned: String = s
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .replace(',', ".");
    let mut num = String::new();
    let mut started = false;
    let mut seen_dot = false;
    for ch in cleaned.chars() {
        if ch.is_ascii_digit() {
            started = true;
            num.push(ch);
        } else if ch == '.' && started && !seen_dot {
            seen_dot = true;
            num.push(ch);
        } else if started {
            break;
        }
    }
    num.parse().ok()
}

fn format_it_number(v: f32) -> String {
    if (v - v.round()).abs() < 0.005 {
        format!("{:.0}", v)
    } else {
        let s = format!("{:.2}", v);
        let s = s.trim_end_matches('0').trim_end_matches('.');
        s.replace('.', ",")
    }
}

fn ma_to_a(v: &str) -> String {
    let t = v.trim();
    if t.to_lowercase().ends_with("ma") && t.len() > 2 {
        let base = t[..t.len() - 2].trim();
        if let Some(n) = parse_number(base) {
            return format_it_number(n / 1000.0);
        }
    }
    t.to_string()
}

fn scan_unit_number(text: &str, unit: &str) -> Option<String> {
    let lower = text.to_lowercase();
    let unit_lower = unit.to_lowercase();
    let mut search_from = 0usize;
    while let Some(pos) = lower[search_from..].find(&unit_lower) {
        let abs = search_from + pos;
        let before = &text[..abs];
        let trimmed = before.trim_end();
        let mut num_start = trimmed.len();
        let mut seen_digit = false;
        for (i, ch) in trimmed.char_indices().rev() {
            if ch.is_ascii_digit() || ch == '.' || ch == ',' {
                seen_digit = true;
                num_start = i;
            } else if ch == ' ' || ch == '·' || ch == '-' {
                if seen_digit {
                    break;
                }
            } else {
                break;
            }
        }
        if seen_digit {
            let num = trimmed[num_start..].trim().replace(',', ".");
            return Some(format!("{num} {}", unit.trim()));
        }
        search_from = abs + unit_lower.len();
    }
    None
}

/// Editable fields of the characteristic table (per circuit / device), in the
/// order and with the Italian captions used by the reference single-line
/// diagrams.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CharField {
    Tag,
    Label,
    Potenza,
    Ib,
    CosFi,
    Coeff,
    Schema,
    Marca,
    Modello,
    Esecuzione,
    Tipologia,
    In,
    Im,
    PdiCurva,
    IdClasse,
    Polarita,
    Caduta,
    Misure,
    Cavo,
    Lunghezza,
    Posa,
    K,
    Sezione,
    Portata,
}

impl CharField {
    /// Canonical Italian key stored in `Element.fields` (None for tag/label
    /// and for the combined P.d.I. / Curva cell handled explicitly).
    pub fn field_key(self) -> Option<&'static str> {
        match self {
            CharField::Tag | CharField::Label | CharField::PdiCurva => None,
            CharField::Potenza => Some("Potenza"),
            CharField::Ib => Some("Ib"),
            CharField::CosFi => Some("CosFi"),
            CharField::Coeff => Some("Coeff. contemporaneità"),
            CharField::Schema => Some("Schema funzionale"),
            CharField::Marca => Some("Marca"),
            CharField::Modello => Some("Modello"),
            CharField::Esecuzione => Some("Esecuzione"),
            CharField::Tipologia => Some("Tipologia"),
            CharField::In => Some("In"),
            CharField::Im => Some("Im"),
            CharField::IdClasse => Some("Id / Classe"),
            CharField::Polarita => Some("Polarità"),
            CharField::Caduta => Some("Caduta di tensione"),
            CharField::Misure => Some("Voltmetro/Amperometro"),
            CharField::Cavo => Some("Cavo"),
            CharField::Lunghezza => Some("Lunghezza"),
            CharField::Posa => Some("Posa"),
            CharField::K => Some("K correttivi"),
            CharField::Sezione => Some("Sezione"),
            CharField::Portata => Some("Portata (Iz)"),
        }
    }

    pub fn label_it(self) -> &'static str {
        match self {
            CharField::Tag => "Sigla utenza",
            CharField::Label => "Descrizione",
            CharField::Potenza => "Potenza contemporanea [kW]",
            CharField::Ib => "Corrente (Ib) [A]",
            CharField::CosFi => "CosFi",
            CharField::Coeff => "Coeff. di contemporaneità [%]",
            CharField::Schema => "Schema funzionale",
            CharField::Marca => "Marca",
            CharField::Modello => "Modello",
            CharField::Esecuzione => "Esecuzione",
            CharField::Tipologia => "Tipologia",
            CharField::In => "In max/min/Reg. [A]",
            CharField::Im => "Im max/min/Reg. [A]",
            CharField::PdiCurva => "P.d.I. / Curva [kA]",
            CharField::IdClasse => "Id max/min/Reg./Classe [A]",
            CharField::Polarita => "Polarità",
            CharField::Caduta => "Caduta di tensione percentuale [%]",
            CharField::Misure => "Voltmetro / Amperometro",
            CharField::Cavo => "Sigla cavo",
            CharField::Lunghezza => "Lunghezza [m]",
            CharField::Posa => "Posa",
            CharField::K => "K correttivi (K1,K2,K3,K4)",
            CharField::Sezione => "Sezione [mm²]",
            CharField::Portata => "Portata (Iz) [A]",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct TableRowDef {
    pub group: &'static str,
    pub field: CharField,
    pub label: &'static str,
    pub unit: &'static str,
}

pub const TABLE_ROWS: [TableRowDef; 24] = [
    TableRowDef { group: "", field: CharField::Tag, label: "Sigla utenza", unit: "" },
    TableRowDef { group: "", field: CharField::Label, label: "Descrizione", unit: "" },
    TableRowDef { group: "", field: CharField::Potenza, label: "POTENZA CONTEMPORANEA", unit: "[kW]" },
    TableRowDef { group: "", field: CharField::Ib, label: "CORRENTE (Ib)", unit: "[A]" },
    TableRowDef { group: "", field: CharField::CosFi, label: "CosFi", unit: "" },
    TableRowDef { group: "", field: CharField::Coeff, label: "COEFF. DI CONTEMPORANEITA'", unit: "[%]" },
    TableRowDef { group: "", field: CharField::Schema, label: "SCHEMA FUNZIONALE", unit: "" },
    TableRowDef { group: "PROTEZIONE", field: CharField::Marca, label: "MARCA", unit: "" },
    TableRowDef { group: "PROTEZIONE", field: CharField::Modello, label: "MODELLO", unit: "" },
    TableRowDef { group: "PROTEZIONE", field: CharField::Esecuzione, label: "ESECUZIONE", unit: "" },
    TableRowDef { group: "PROTEZIONE", field: CharField::Tipologia, label: "TIPOLOGIA", unit: "" },
    TableRowDef { group: "PROTEZIONE", field: CharField::In, label: "In max/min/Reg.", unit: "[A]" },
    TableRowDef { group: "PROTEZIONE", field: CharField::Im, label: "Im max/min/Reg.", unit: "[A]" },
    TableRowDef { group: "PROTEZIONE", field: CharField::PdiCurva, label: "P.d.I. / Curva", unit: "[kA]" },
    TableRowDef { group: "PROTEZIONE", field: CharField::IdClasse, label: "Id max/min/Reg./Classe", unit: "[A]" },
    TableRowDef { group: "DISTRIBUZIONE", field: CharField::Polarita, label: "", unit: "" },
    TableRowDef { group: "DISTRIBUZIONE", field: CharField::Caduta, label: "CADUTA DI TENSIONE PERCENTUALE", unit: "[%]" },
    TableRowDef { group: "DISTRIBUZIONE", field: CharField::Misure, label: "VOLTMETRO / AMPEROMETRO", unit: "" },
    TableRowDef { group: "LINEA", field: CharField::Cavo, label: "SIGLA", unit: "" },
    TableRowDef { group: "LINEA", field: CharField::Lunghezza, label: "LUNGHEZZA", unit: "[m]" },
    TableRowDef { group: "LINEA", field: CharField::Posa, label: "POSA", unit: "" },
    TableRowDef { group: "LINEA", field: CharField::K, label: "K CORRETTIVI (K1,K2,K3,K4)", unit: "" },
    TableRowDef { group: "LINEA", field: CharField::Sezione, label: "Sezione", unit: "[mmq]" },
    TableRowDef { group: "LINEA", field: CharField::Portata, label: "Portata (Iz)", unit: "[A]" },
];

fn table_device_selected(el: &Element) -> bool {
    if !el.fields.is_empty() {
        return true;
    }
    let Some(def) = symbols::symbol(&el.symbol) else {
        return false;
    };
    if def.category != Category::Protection {
        return false;
    }
    let id = el.symbol.as_str();
    !(id.starts_with("bobina_")
        || id.starts_with("pulsante_")
        || id.starts_with("contatto_")
        || id.starts_with("segnale_")
        || id.starts_with("rele_")
        || id.starts_with("blocco_")
        || id.starts_with("contattore")
        || id.starts_with("interblocco"))
}

fn token_curve_rating(text: &str) -> Option<(String, String)> {
    for tok in text.split(|c: char| c.is_whitespace() || c == '·' || c == ',' || c == ';' || c == '|') {
        let t = tok.trim().trim_matches(|c: char| c == '(' || c == ')' || c == '/');
        if (2..=4).contains(&t.len()) {
            let mut chars = t.chars();
            if let Some(first) = chars.next() {
                if matches!(first, 'B' | 'C' | 'D' | 'K' | 'Z' | 'b' | 'c' | 'd' | 'k' | 'z') {
                    let rest = chars.as_str();
                    if !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit()) {
                        return Some((rest.to_string(), first.to_ascii_uppercase().to_string()));
                    }
                }
            }
        }
    }
    None
}

fn curve_from_text(text: &str) -> Option<String> {
    if let Some((_, curve)) = token_curve_rating(text) {
        return Some(curve);
    }
    for tok in text.split(|c: char| c.is_whitespace() || c == '·' || c == ',' || c == ';' || c == '|' || c == '(' || c == ')') {
        let t = tok.trim();
        let lower = t.to_ascii_lowercase();
        if matches!(lower.as_str(), "gg" | "gl" | "am" | "ar" | "gr") {
            return Some(format!("{}{}", &t[..1], &t[1..].to_ascii_lowercase()));
        }
    }
    if text.to_ascii_uppercase().contains("N.C.") {
        return Some("N.C.".to_string());
    }
    None
}

fn curve_multiplier(curve: &str) -> Option<f32> {
    match curve.trim().to_ascii_uppercase().chars().next()? {
        'B' => Some(5.0),
        'C' => Some(10.0),
        'D' => Some(20.0),
        'K' => Some(14.0),
        'Z' => Some(3.0),
        _ => None,
    }
}

fn parse_poles(el: &Element) -> String {
    if let Some(v) = field_ci(el, &["Poli", "Poli [n]", "Poli dispositivo"]) {
        return v.to_string();
    }
    let label = el.label.to_uppercase();
    for pat in ["1P+N", "3P+N", "4P", "3P", "2P", "1P"] {
        if label.contains(pat) {
            return pat.to_string();
        }
    }
    let id = el.symbol.as_str();
    for (suffix, value) in [
        ("_1pn", "1P+N"),
        ("_3pn", "3P+N"),
        ("_1p", "1P"),
        ("_2p", "2P"),
        ("_3p", "3P"),
        ("_4p", "4P"),
    ] {
        if id.ends_with(suffix) {
            return value.to_string();
        }
    }
    "---".to_string()
}

fn derive_device_type(el: &Element) -> String {
    if let Some(v) = field_ci(el, &["Tipologia", "Tipo dispositivo", "Tipo"]) {
        return v.to_string();
    }
    let id = el.symbol.as_str();
    if id.starts_with("mtd_") || id.starts_with("interruttore_termico_differenziale") {
        "MagnetoTermicoDiff.".to_string()
    } else if id.starts_with("differenziale_")
        || id.starts_with("interruttore_differenziale")
        || id.starts_with("rele_differenziale")
    {
        "Differenziale".to_string()
    } else if id.starts_with("spd_") {
        "Limitatore SPD".to_string()
    } else if id.starts_with("fusibile_") {
        "Fusibile".to_string()
    } else if id.starts_with("sezionatore") || id == "ims" {
        "Sezionatore".to_string()
    } else if id.starts_with("contattore") {
        "Contattore".to_string()
    } else if id.starts_with("interruttore_mt") {
        "Interruttore MT".to_string()
    } else if id.starts_with("magnetotermico")
        || id.starts_with("mccb_")
        || id.starts_with("acb_")
        || id.starts_with("interruttore_")
        || id.starts_with("protezione_motore")
        || id.starts_with("interruttore_automatico")
    {
        "MagnetoTermico".to_string()
    } else if let Some(def) = symbols::symbol(id) {
        def.name.to_string()
    } else {
        id.to_string()
    }
}

fn derive_in_single(el: &Element) -> Option<String> {
    if let Some(v) = field_ci(el, &["In", "In max/min/Reg.", "In max/min/Reg", "In [A]", "Corrente nominale", "In max"]) {
        let raw = strip_unit(v, "A");
        if raw.contains('/') {
            return raw.split('/').last().map(|s| s.trim().to_string());
        }
        if !raw.is_empty() && raw != DASH {
            return Some(raw);
        }
    }
    if let Some((num, _)) = token_curve_rating(&el.label) {
        return Some(num);
    }
    scan_unit_number(&el.label, "A").map(|v| strip_unit(&v, "A"))
}

fn derive_in_value(el: &Element) -> String {
    if let Some(v) = field_ci(el, &["In", "In max/min/Reg.", "In max/min/Reg", "In [A]", "Corrente nominale", "In max"]) {
        let raw = strip_unit(v, "A");
        if raw == DASH || raw.is_empty() {
            return DASH.to_string();
        }
        if raw.contains('/') {
            return raw;
        }
        return format!("{DASH}/{DASH}/{}", raw);
    }
    if let Some(v) = derive_in_single(el) {
        if !v.is_empty() && v != DASH {
            return format!("{DASH}/{DASH}/{}", v);
        }
    }
    DASH.to_string()
}

fn derive_curve_value(el: &Element) -> String {
    if let Some(v) = field_ci(el, &["Curva", "Curva magnetica", "Tipo curva"]) {
        let t = v.trim();
        if t.len() == 1 && t.chars().all(|c| c.is_ascii_alphabetic()) {
            return t.to_ascii_uppercase();
        }
        return t.to_string();
    }
    curve_from_text(&el.label).unwrap_or_else(|| DASH.to_string())
}

fn derive_im_value(el: &Element) -> String {
    if let Some(v) = field_ci(el, &["Im", "Im max/min/Reg.", "Im max/min/Reg", "Im [A]", "Soglia magnetica"]) {
        let raw = strip_unit(v, "A");
        if raw == DASH || raw.is_empty() {
            return DASH.to_string();
        }
        if raw.contains('/') {
            return raw;
        }
        return format!("{DASH}/{DASH}/{}", raw);
    }
    let curve = derive_curve_value(el);
    if let (Some(in_single), Some(mult)) = (derive_in_single(el), curve_multiplier(&curve)) {
        if let Some(n) = parse_number(&in_single) {
            let val = n * mult;
            return format!("{DASH}/{DASH}/{}", format_it_number(val));
        }
    }
    DASH.to_string()
}

fn derive_pdi(el: &Element) -> String {
    if let Some(v) = field_ci(el, &["P.d.I.", "P.d.I. [kA]", "Icu", "Potere di interruzione", "Potere di interruzione [kA]"]) {
        let raw = strip_unit(v, "kA");
        if !raw.is_empty() {
            return raw;
        }
    }
    if let Some(v) = scan_unit_number(&el.label, "kA") {
        return strip_unit(&v, "kA");
    }
    DASH.to_string()
}

fn derive_id_classe(el: &Element) -> String {
    let id_raw = field_ci(el, &["Id / Classe", "Id max/min/Reg./Classe", "Id", "Idn", "IΔn", "Id [mA]", "Sensibilità"])
        .map(|v| v.to_string())
        .or_else(|| {
            scan_unit_number(&el.label, "mA").map(|v| ma_to_a(&v))
        });
    let Some(id_raw) = id_raw else {
        return DASH.to_string();
    };
    let id_norm = if id_raw.ends_with("mA") || id_raw.ends_with("ma") {
        ma_to_a(&id_raw)
    } else if id_raw.to_lowercase().ends_with('a') && !id_raw.contains('/') && !id_raw.eq_ignore_ascii_case("classe a") {
        strip_unit(&id_raw, "A")
    } else {
        id_raw.clone()
    };
    if id_norm == DASH || id_norm.is_empty() {
        return DASH.to_string();
    }
    let has_class = id_norm.to_lowercase().contains("cl.");
    let id_display = if id_norm.contains('/') {
        id_norm
    } else {
        format!("{DASH}/{DASH}/{}", id_norm)
    };
    if has_class {
        return id_display;
    }
    let class = field_ci(el, &["Classe", "Tipo differenziale", "Tipo diff.", "Tipo"])
        .map(|v| {
            let s = v.trim();
            let s = s.strip_prefix("Classe").or_else(|| s.strip_prefix("classe")).unwrap_or(s).trim();
            s.to_string()
        })
        .or_else(|| {
            let lower = el.label.to_lowercase();
            let pos = lower.find("tipo ")?;
            let rest = el.label[pos + 5..].trim_start();
            let word = rest.split_whitespace().next()?;
            let w = word.trim_matches(|c: char| !c.is_ascii_alphanumeric()).to_ascii_uppercase();
            if matches!(w.as_str(), "A" | "AC" | "B" | "F") {
                Some(w)
            } else {
                None
            }
        });
    match class {
        Some(c) if !c.is_empty() => format!("{id_display} - Cl. {c}"),
        _ => id_display,
    }
}

/// Display value (raw, without the unit shown in the row caption) of a
/// characteristic cell, from the element fields or derived from its label,
/// symbol and connected wires.
pub fn characteristic_value(page: &Page, el: &Element, field: CharField) -> String {
    match field {
        CharField::Tag => {
            if el.tag.trim().is_empty() { DASH.to_string() } else { el.tag.trim().to_string() }
        }
        CharField::Label => {
            if let Some(v) = field_ci(el, &["Descrizione", "Descrizione utenza"]) {
                return v.replace('\n', " · ");
            }
            let s = el.label.replace('\n', " · ");
            if s.trim().is_empty() { DASH.to_string() } else { s.trim().to_string() }
        }
        CharField::Potenza => {
            if let Some(v) = field_ci(el, &["Potenza", "Potenza contemporanea", "Potenza [kW]", "P"]) {
                clean_value(&strip_unit(v, "kW"))
            } else if let Some(v) = scan_unit_number(&el.label, "kW") {
                clean_value(&strip_unit(&v, "kW"))
            } else {
                DASH.to_string()
            }
        }
        CharField::Ib => {
            if let Some(v) = field_ci(el, &["Ib", "Corrente (Ib)", "Ib [A]", "Corrente", "Corrente (Ib) [A]"]) {
                clean_value(&strip_unit(v, "A"))
            } else {
                DASH.to_string()
            }
        }
        CharField::CosFi => {
            field_ci(el, &["CosFi", "cosφ", "cos fi", "cosphi", "Cos fi"]).map(|v| v.trim().to_string()).unwrap_or_else(|| DASH.to_string())
        }
        CharField::Coeff => {
            field_ci(el, &["Coeff. contemporaneità", "Coeff. di contemporaneità", "Coeff. contemporaneita", "COEFF. DI CONTEMPORANEITA'", "Coefficiente contemporaneità", "Contemporaneità"])
                .map(|v| strip_unit(v, "%"))
                .map(|v| clean_value(&v))
                .unwrap_or_else(|| DASH.to_string())
        }
        CharField::Schema => {
            field_ci(el, &["Schema funzionale"]).map(|v| v.to_string()).unwrap_or_default()
        }
        CharField::Marca => field_ci(el, &["Marca", "Costruttore"]).map(|v| v.to_string()).unwrap_or_else(|| DASH.to_string()),
        CharField::Modello => field_ci(el, &["Modello", "Codice"]).map(|v| v.to_string()).unwrap_or_else(|| DASH.to_string()),
        CharField::Esecuzione => field_ci(el, &["Esecuzione", "Montaggio"]).map(|v| v.to_string()).unwrap_or_else(|| DASH.to_string()),
        CharField::Tipologia => derive_device_type(el),
        CharField::In => derive_in_value(el),
        CharField::Im => derive_im_value(el),
        CharField::PdiCurva => format!("{} / {}", derive_pdi(el), derive_curve_value(el)),
        CharField::IdClasse => derive_id_classe(el),
        CharField::Polarita => {
            if let Some(v) = field_ci(el, &["Polarità", "Polarita", "Tipo linea", "Alimentazione"]) {
                v.to_string()
            } else {
                match parse_poles(el).as_str() {
                    "1P+N" => "Monofase L1+N".to_string(),
                    "1P" | "2P" => "Monofase".to_string(),
                    "3P" => "Trifase".to_string(),
                    "3P+N" | "4P" => "Quadripolare".to_string(),
                    _ => DASH.to_string(),
                }
            }
        }
        CharField::Caduta => field_ci(el, &["Caduta di tensione percentuale", "Caduta di tensione", "Caduta di tensione [%]", "Caduta", "Caduta [%]", "ΔV", "dV"])
            .map(|v| strip_unit(v, "%"))
            .map(|v| clean_value(&v))
            .unwrap_or_else(|| DASH.to_string()),
        CharField::Misure => field_ci(el, &["Voltmetro/Amperometro", "Voltmetro / Amperometro", "Misure", "Strumenti"]).map(|v| v.to_string()).unwrap_or_default(),
        CharField::Cavo => {
            if let Some(v) = field_ci(el, &["Cavo", "Sigla cavo", "Sigla linea"]) {
                v.to_string()
            } else {
                let mut sections = Vec::new();
                for w in &page.wires {
                    if (w.from.pin_element() == Some(el.id) || w.to.pin_element() == Some(el.id))
                        && !w.sections.trim().is_empty()
                        && !sections.contains(&w.sections)
                    {
                        sections.push(w.sections.clone());
                    }
                }
                if sections.is_empty() { DASH.to_string() } else { sections.join(" · ") }
            }
        }
        CharField::Lunghezza => {
            if let Some(v) = field_ci(el, &["Lunghezza", "Lunghezza [m]", "Lunghezza linea"]) {
                clean_value(&strip_unit(v, "m"))
            } else {
                DASH.to_string()
            }
        }
        CharField::Posa => field_ci(el, &["Posa", "Tipo posa", "Metodo di posa"]).map(|v| v.to_string()).unwrap_or_else(|| DASH.to_string()),
        CharField::K => field_ci(el, &["K correttivi", "K", "Coefficienti correttivi", "K correttivi (K1,K2,K3,K4)"]).map(|v| v.to_string()).unwrap_or_else(|| DASH.to_string()),
        CharField::Sezione => {
            if let Some(v) = field_ci(el, &["Sezione", "Sezione [mm²]", "Sezione [mmq]", "Sezione cavo"]) {
                let s = strip_unit(v, "mm²");
                clean_value(&strip_unit(&s, "mmq"))
            } else {
                DASH.to_string()
            }
        }
        CharField::Portata => {
            if let Some(v) = field_ci(el, &["Portata (Iz)", "Portata", "Iz", "Portata [A]", "Portata (Iz) [A]"]) {
                clean_value(&strip_unit(v, "A"))
            } else {
                DASH.to_string()
            }
        }
    }
}

/// Starting text for inline editing a table cell on the canvas.
pub fn characteristic_edit_value(page: &Page, el: &Element, field: CharField) -> String {
    match field {
        CharField::Tag => el.tag.clone(),
        CharField::Label => field_ci(el, &["Descrizione", "Descrizione utenza"]).map(|v| v.to_string()).unwrap_or_else(|| el.label.clone()),
        CharField::PdiCurva => {
            let pdi = field_ci(el, &["P.d.I.", "P.d.I. [kA]", "Icu"]).map(|v| strip_unit(v, "kA")).unwrap_or_else(|| {
                let d = derive_pdi(el);
                if d == DASH { String::new() } else { d }
            });
            let curva = field_ci(el, &["Curva", "Curva magnetica"]).map(|v| v.to_string()).unwrap_or_else(|| {
                let d = derive_curve_value(el);
                if d == DASH { String::new() } else { d }
            });
            if pdi.is_empty() && curva.is_empty() {
                String::new()
            } else if curva.is_empty() {
                pdi
            } else {
                format!("{} / {}", pdi, curva)
            }
        }
        _ => {
            if let Some(key) = field.field_key() {
                for (k, v) in &el.fields {
                    if k.eq_ignore_ascii_case(key) {
                        return v.clone();
                    }
                }
            }
            let v = characteristic_value(page, el, field);
            if v == DASH {
                String::new()
            } else {
                let trimmed = v
                    .trim_start_matches(&format!("{DASH}/{DASH}/"))
                    .trim_start_matches(&format!("{DASH}/"))
                    .to_string();
                trimmed
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct TableCell {
    pub element_id: Id,
    pub field: CharField,
    pub rect_mm: [f32; 4],
    pub display: String,
}

#[derive(Clone, Debug)]
pub struct TableLayout {
    pub rect_mm: [f32; 4],
    pub title: String,
    pub group_col_w: f32,
    pub label_col_w: f32,
    pub row_h: f32,
    pub n_cols: usize,
    pub total_devices: usize,
    pub truncated: bool,
    pub cells: Vec<TableCell>,
    pub groups: Vec<(String, [f32; 4])>,
}

impl TableLayout {
    pub fn cell_at(&self, p: Pt) -> Option<&TableCell> {
        self.cells.iter().find(|c| {
            p[0] >= c.rect_mm[0] && p[0] <= c.rect_mm[2] && p[1] >= c.rect_mm[1] && p[1] <= c.rect_mm[3]
        })
    }
}

/// Compute the layout of the optional characteristic table of a sheet.
pub fn characteristics_table_layout(page: &Page, options: &RenderOptions) -> Option<TableLayout> {
    if !page.show_characteristics || page.kind.is_generated() {
        return None;
    }
    let (w, h) = page.dimensions_mm();
    let x0 = 10.0f32;
    let x1 = w - 10.0f32;
    let y1 = if options.show_title_block {
        h - 10.0 - 46.0
    } else {
        h - 10.0
    };
    let group_col_w = 22.0f32;
    let label_col_w = 50.0f32;
    let rows = TABLE_ROWS.len();
    let row_h = 3.35f32;
    let height = row_h * rows as f32;
    let y0 = y1 - height;
    let grid_top = y0;
    let label_x0 = x0 + group_col_w;
    let value_x0 = label_x0 + label_col_w;
    let avail_w = (x1 - value_x0).max(20.0);
    let min_col_w = 38.0f32;
    let max_cols = ((avail_w / min_col_w).floor() as usize).max(1);
    let mut devices_all: Vec<&Element> = page
        .elements
        .iter()
        .filter(|el| table_device_selected(el))
        .collect();
    devices_all.sort_by(|a, b| {
        let ra = (a.y / 20.0).round() as i32;
        let rb = (b.y / 20.0).round() as i32;
        ra.cmp(&rb)
            .then_with(|| a.x.partial_cmp(&b.x).unwrap_or(std::cmp::Ordering::Equal))
            .then_with(|| a.tag.cmp(&b.tag))
    });
    let total_devices = devices_all.len();
    let truncated = total_devices > max_cols;
    let devices: Vec<&Element> = devices_all.into_iter().take(max_cols).collect();
    let n_cols = devices.len();
    let col_w = if n_cols > 0 { avail_w / n_cols as f32 } else { 0.0 };
    let title = if n_cols == 0 {
        format!("Tabella caratteristiche — {}", page.title)
    } else if truncated {
        format!("Tabella caratteristiche — {} (prime {n_cols} di {total_devices} utenze)", page.title)
    } else {
        format!("Tabella caratteristiche — {}", page.title)
    };
    let mut cells = Vec::new();
    for (c, el) in devices.iter().enumerate() {
        let cx0 = value_x0 + col_w * c as f32;
        let cx1 = cx0 + col_w;
        for (r, row) in TABLE_ROWS.iter().enumerate() {
            let cy0 = grid_top + row_h * r as f32;
            let cy1 = cy0 + row_h;
            cells.push(TableCell {
                element_id: el.id,
                field: row.field,
                rect_mm: [cx0, cy0, cx1, cy1],
                display: characteristic_value(page, el, row.field),
            });
        }
    }
    let mut groups: Vec<(String, [f32; 4])> = Vec::new();
    let mut start = 0usize;
    while start < rows {
        let g = TABLE_ROWS[start].group;
        let mut end = start + 1;
        while end < rows && TABLE_ROWS[end].group == g {
            end += 1;
        }
        if !g.is_empty() {
            let gy0 = grid_top + row_h * start as f32;
            let gy1 = grid_top + row_h * end as f32;
            groups.push((g.to_string(), [x0, gy0, x0 + group_col_w, gy1]));
        }
        start = end;
    }
    Some(TableLayout {
        rect_mm: [x0, y0, x1, y1],
        title,
        group_col_w,
        label_col_w,
        row_h,
        n_cols,
        total_devices,
        truncated,
        cells,
        groups,
    })
}

fn render_characteristics_table(page: &Page, options: &RenderOptions, out: &mut Vec<DrawPrim>) {
    let Some(layout) = characteristics_table_layout(page, options) else {
        return;
    };
    let [x0, y0, x1, y1] = layout.rect_mm;
    let rows = TABLE_ROWS.len();
    let row_h = layout.row_h;
    let grid_top = y0;
    let label_x0 = x0 + layout.group_col_w;
    let value_x0 = label_x0 + layout.label_col_w;
    rect_prims(out, x0, y0, x1, y1, 0.45, Role::Frame);
    if layout.truncated {
        let note = format!(
            "Prime {} di {} utenze: continuare in un'altra tavola con la tabella caratteristiche.",
            layout.n_cols, layout.total_devices
        );
        push_text(
            out,
            [x1 - 1.0, y0 - 1.5],
            note,
            1.35,
            TextAlign::End,
            false,
            Role::Muted,
        );
    }
    // Horizontal row separators; inside a merged group cell (e.g.
    // PROTEZIONE) the separator starts at the row-caption column so the
    // group label is not crossed by a line.
    for r in 1..rows {
        let y = grid_top + row_h * r as f32;
        let start_x = if !TABLE_ROWS[r].group.is_empty()
            && TABLE_ROWS[r].group == TABLE_ROWS[r - 1].group
        {
            label_x0
        } else {
            x0
        };
        line_prims(out, [start_x, y], [x1, y], 0.18, Role::Frame);
    }
    // The group column only exists for PROTECZIONE / DISTRIBUZIONE / LINEA.
    let first_group_row = TABLE_ROWS.iter().position(|r| !r.group.is_empty()).unwrap_or(0);
    let group_top = grid_top + row_h * first_group_row as f32;
    line_prims(out, [label_x0, group_top], [label_x0, y1], 0.22, Role::Frame);
    line_prims(out, [value_x0, grid_top], [value_x0, y1], 0.30, Role::Frame);
    let col_w = if layout.n_cols > 0 {
        (x1 - value_x0) / layout.n_cols as f32
    } else {
        0.0
    };
    for c in 1..layout.n_cols {
        let x = value_x0 + col_w * c as f32;
        line_prims(out, [x, grid_top], [x, y1], 0.18, Role::Frame);
    }
    if layout.n_cols == 0 {
        push_text(
            out,
            [x0 + 3.0, grid_top + row_h * 1.5],
            "Nessun dispositivo con caratteristiche in questa tavola (vedi Dati tecnici degli elementi).",
            1.7,
            TextAlign::Start,
            false,
            Role::Muted,
        );
    }
    // Group labels, centred horizontally in their merged cells.
    for (name, rect) in &layout.groups {
        let cx = (rect[0] + rect[2]) * 0.5;
        let cy = (rect[1] + rect[3]) * 0.5;
        push_text(out, [cx, cy], name.clone(), 1.45, TextAlign::Center, false, Role::Muted);
    }
    // Row captions: caption on the left, unit right-aligned in the cell.
    let label_font = 1.62f32;
    for (r, row) in TABLE_ROWS.iter().enumerate() {
        let ry = grid_top + row_h * r as f32;
        let cy = ry + row_h * 0.5;
        if !row.label.is_empty() {
            let lx = if row.group.is_empty() { x0 + 1.5 } else { label_x0 + 1.5 };
            let avail = if row.group.is_empty() {
                value_x0 - x0 - 3.0
            } else {
                layout.label_col_w - 3.0
            };
            let max_chars = ((avail - if row.unit.is_empty() { 0.0 } else { 11.0 }) / (label_font * 0.55)).floor().max(6.0) as usize;
            push_text(
                out,
                [lx, cy],
                truncate_chars(row.label, max_chars),
                label_font,
                TextAlign::Start,
                row.field == CharField::Tag,
                Role::Ink,
            );
        }
        if !row.unit.is_empty() {
            let right = if row.group.is_empty() {
                value_x0 - 1.5
            } else {
                label_x0 + layout.label_col_w - 1.5
            };
            push_text(out, [right, cy], row.unit, 1.5, TextAlign::End, false, Role::Muted);
        }
    }
    // Values.
    if layout.n_cols > 0 {
        let base_font = (col_w / 24.0).clamp(1.45, 1.95).min(row_h * 0.51);
        for cell in &layout.cells {
            if cell.display.trim().is_empty() {
                continue;
            }
            let r = TABLE_ROWS
                .iter()
                .position(|row| row.field == cell.field)
                .unwrap_or(0);
            let cy = grid_top + row_h * r as f32 + row_h * 0.5;
            let max_chars = (((col_w - 1.6) / (base_font * 0.54)).floor() as usize).max(4);
            let wrapped = wrap_text(&cell.display, max_chars);
            let is_tag = cell.field == CharField::Tag;
            if wrapped.len() <= 1 {
                let txt = wrapped.first().cloned().unwrap_or_else(|| cell.display.clone());
                let shown = truncate_chars(&txt, max_chars);
                push_text(
                    out,
                    [cell.rect_mm[0] + 0.8, cy],
                    shown,
                    base_font,
                    TextAlign::Start,
                    is_tag,
                    if cell.display.trim() == DASH { Role::Muted } else { Role::Ink },
                );
            } else {
                let small_font = (base_font * 0.78).min(row_h * 0.29);
                let small_max = (((col_w - 1.6) / (small_font * 0.54)).floor() as usize).max(4);
                let mut lines = wrap_text(&cell.display, small_max);
                let exceeded = lines.len() > 2;
                lines.truncate(2);
                if exceeded {
                    if let Some(last) = lines.last_mut() {
                        *last = format!("{}…", truncate_chars(last, small_max.saturating_sub(1)));
                    }
                }
                let line_h = small_font * 1.06;
                let start_y = cy - (lines.len() as f32 - 1.0) * line_h * 0.5;
                for (i, line) in lines.iter().enumerate() {
                    push_text(
                        out,
                        [cell.rect_mm[0] + 0.8, start_y + i as f32 * line_h],
                        line.clone(),
                        small_font,
                        TextAlign::Start,
                        is_tag,
                        if cell.display.trim() == DASH { Role::Muted } else { Role::Ink },
                    );
                }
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

    if page.show_characteristics && !page.kind.is_generated() {
        render_characteristics_table(page, options, &mut prims);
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
