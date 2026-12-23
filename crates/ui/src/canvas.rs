//! Interactive drawing canvas: page rendering, selection, dragging, snapping
//! and wire drawing with pin/endpoint/grid snapping and orthogonal preview.

use eframe::egui::{self, Color32, CursorIcon, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, pos2, vec2};

use electcraft_core::model::{
    DrawMode, Element, Endpoint, Id, Pt, TextNote, element_bounds, transform_point,
};
use electcraft_core::render::{
    Shape as RShape, characteristics_table_layout, characteristic_edit_value, element_label_layouts,
    element_pins_world, render_page, resolve_endpoint, wire_path,
};
use electcraft_core::symbols;

use crate::paint;
use crate::{
    Action, CellEditState, DragKind, DragState, ElectApp, MarqueeState, Selection, Snap, SnapKind,
    Tool, WireDraft,
};

/// Nearest point on segment a-b to p, clamped to the segment.
fn nearest_on_segment(p: Pt, a: Pt, b: Pt) -> (Pt, f32) {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let len2 = dx * dx + dy * dy;
    if len2 < 1e-6 {
        return (a, dist(p, a));
    }
    let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / len2).clamp(0.0, 1.0);
    let q = [a[0] + dx * t, a[1] + dy * t];
    (q, dist(p, q))
}

/// Snap point onto a wire segment. For horizontal/vertical wires the free
/// coordinate is rounded to the grid (5 mm) while the fixed coordinate is
/// kept on the wire, so taps on a riser stay on the grid and on the wire.
fn snap_on_segment(p: Pt, a: Pt, b: Pt, step: f32, snap_grid: bool) -> Option<Pt> {
    let (proj, d) = nearest_on_segment(p, a, b);
    if d > 1e9 {
        return None;
    }
    if !snap_grid {
        return Some(proj);
    }
    let dx = (b[0] - a[0]).abs();
    let dy = (b[1] - a[1]).abs();
    if dy < 0.05 {
        let minx = a[0].min(b[0]);
        let maxx = a[0].max(b[0]);
        if maxx - minx < 0.05 {
            return Some([proj[0], proj[1]]);
        }
        let x = ((proj[0] / step).round() * step).clamp(minx, maxx);
        Some([x, a[1]])
    } else if dx < 0.05 {
        let miny = a[1].min(b[1]);
        let maxy = a[1].max(b[1]);
        if maxy - miny < 0.05 {
            return Some([proj[0], proj[1]]);
        }
        let y = ((proj[1] / step).round() * step).clamp(miny, maxy);
        Some([a[0], y])
    } else {
        // Diagonal wire: keep the projection on the wire, rounded to grid only
        // if that does not move it off the wire.
        let rx = (proj[0] / step).round() * step;
        let ry = (proj[1] / step).round() * step;
        let (q, qd) = nearest_on_segment([rx, ry], a, b);
        if qd < 0.35 {
            Some(q)
        } else {
            Some(proj)
        }
    }
}

fn snap_grid(pt: Pt, step: f32) -> Pt {
    [
        (pt[0] / step).round() * step,
        (pt[1] / step).round() * step,
    ]
}

fn dist(a: Pt, b: Pt) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
}

fn dist_point_segment(p: Pt, a: Pt, b: Pt) -> f32 {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let len2 = dx * dx + dy * dy;
    if len2 < 1e-6 {
        return dist(p, a);
    }
    let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / len2).clamp(0.0, 1.0);
    dist(p, [a[0] + dx * t, a[1] + dy * t])
}

fn to_screen(origin: Pos2, scale: f32, p: Pt) -> Pos2 {
    pos2(origin.x + p[0] * scale, origin.y + p[1] * scale)
}

fn rect_to_screen(origin: Pos2, scale: f32, r: [f32; 4]) -> Rect {
    Rect::from_min_max(
        to_screen(origin, scale, [r[0], r[1]]),
        to_screen(origin, scale, [r[2], r[3]]),
    )
}

fn dashed_line(painter: &egui::Painter, a: Pos2, b: Pos2, stroke: Stroke, dash: f32, gap: f32) {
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

fn element_contains(el: &Element, pt: Pt) -> bool {
    let Some(def) = symbols::symbol(&el.symbol) else {
        return false;
    };
    let [x0, y0, x1, y1] = element_bounds(el, def.width, def.height);
    let margin = 1.6;
    pt[0] >= x0 - margin && pt[0] <= x1 + margin && pt[1] >= y0 - margin && pt[1] <= y1 + margin
}

fn element_intersects_rect(el: &Element, rect: [f32; 4]) -> bool {
    let Some(def) = symbols::symbol(&el.symbol) else {
        return false;
    };
    let b = element_bounds(el, def.width, def.height);
    b[2] >= rect[0] && b[0] <= rect[2] && b[3] >= rect[1] && b[1] <= rect[3]
}

fn text_contains(note: &TextNote, pt: Pt) -> bool {
    let lines: Vec<&str> = note.text.lines().collect();
    let max_chars = lines.iter().map(|l| l.chars().count()).max().unwrap_or(1) as f32;
    let width = max_chars * note.size * 0.56;
    let line_count = lines.len().max(1) as f32;
    let height = line_count * note.size * 1.25;
    pt[0] >= note.x - 1.0
        && pt[0] <= note.x + width + 1.0
        && pt[1] >= note.y - note.size * 0.7
        && pt[1] <= note.y - note.size * 0.7 + height
}

impl ElectApp {
    pub(crate) fn hit_test(&self, world: Pt) -> Selection {
        let Some(page) = self.page() else {
            return Selection::None;
        };
        for el in page.elements.iter().rev() {
            if element_contains(el, world) {
                return Selection::from_element(el.id);
            }
        }
        let wire_threshold = 5.0 / self.view.scale;
        for wire in page.wires.iter().rev() {
            let pts = wire_path(page, wire);
            for seg in pts.windows(2) {
                if dist_point_segment(world, seg[0], seg[1]) <= wire_threshold {
                    return Selection::Wire(wire.id);
                }
            }
        }
        for note in page.texts.iter().rev() {
            if text_contains(note, world) {
                return Selection::Text(note.id);
            }
        }
        Selection::None
    }

    fn compute_snap(&self, world: Pt, last_path: Option<Pt>) -> Snap {
        let Some(page) = self.page() else {
            return Snap {
                point: world,
                kind: SnapKind::Free,
            };
        };
        let scale = self.view.scale.max(0.01);
        let pin_threshold = 13.0 / scale;
        if self.snap_enabled {
            let mut best: Option<(f32, Id, usize, String, String, Pt)> = None;
            for el in &page.elements {
                let Some(def) = symbols::symbol(&el.symbol) else {
                    continue;
                };
                for (i, p) in element_pins_world(page, el).into_iter().enumerate() {
                    let d = dist(world, p);
                    if d <= pin_threshold && best.as_ref().map(|b| d < b.0).unwrap_or(true) {
                        let name = def
                            .pins(page.mode())
                            .get(i)
                            .map(|pd| pd.name.to_string())
                            .unwrap_or_else(|| format!("{i}"));
                        best = Some((d, el.id, i, el.tag.clone(), name, p));
                    }
                }
            }
            if let Some((_, element, pin, tag, name, p)) = best {
                return Snap {
                    point: p,
                    kind: SnapKind::Pin {
                        element,
                        pin,
                        tag,
                        name,
                    },
                };
            }
            let endpoint_threshold = 9.0 / scale;
            let mut best_ep: Option<(f32, Pt)> = None;
            for wire in &page.wires {
                let mut candidates: Vec<Pt> = Vec::new();
                if let Some(p) = resolve_endpoint(page, &wire.from) {
                    candidates.push(p);
                }
                if let Some(p) = resolve_endpoint(page, &wire.to) {
                    candidates.push(p);
                }
                candidates.extend(wire.waypoints.iter().copied());
                for p in candidates {
                    let d = dist(world, p);
                    if d <= endpoint_threshold && best_ep.as_ref().map(|b| d < b.0).unwrap_or(true) {
                        best_ep = Some((d, p));
                    }
                }
            }
            if let Some((_, p)) = best_ep {
                return Snap {
                    point: p,
                    kind: SnapKind::Endpoint,
                };
            }
            // Snap to a point on an existing wire (e.g. a tap on the riser),
            // rounded to the grid along the wire.
            let segment_threshold = 11.0 / scale;
            let mut best_seg: Option<(f32, Pt)> = None;
            for wire in &page.wires {
                let pts = wire_path(page, wire);
                for seg in pts.windows(2) {
                    let (_, d) = nearest_on_segment(world, seg[0], seg[1]);
                    if d <= segment_threshold
                        && best_seg.as_ref().map(|b| d < b.0).unwrap_or(true)
                    {
                        if let Some(sp) = snap_on_segment(world, seg[0], seg[1], 5.0, true) {
                            best_seg = Some((d, sp));
                        }
                    }
                }
            }
            if let Some((_, p)) = best_seg {
                return Snap {
                    point: p,
                    kind: SnapKind::Wire,
                };
            }
            // Orthogonal constraint relative to the previous wire point.
            if self.ortho_enabled {
                if let Some(last) = last_path {
                    let snapped = snap_grid(world, 5.0);
                    let dx = (snapped[0] - last[0]).abs();
                    let dy = (snapped[1] - last[1]).abs();
                    let p = if dx >= dy {
                        [snapped[0], last[1]]
                    } else {
                        [last[0], snapped[1]]
                    };
                    return Snap {
                        point: p,
                        kind: SnapKind::Grid,
                    };
                }
            }
            return Snap {
                point: snap_grid(world, 5.0),
                kind: SnapKind::Grid,
            };
        }
        Snap {
            point: world,
            kind: SnapKind::Free,
        }
    }

    fn place_at(&mut self, world: Pt, shift: bool) {
        let Tool::Place(symbol_id) = self.tool.clone() else {
            return;
        };
        let Some(def) = symbols::symbol(&symbol_id) else {
            return;
        };
        let point = if self.snap_enabled {
            snap_grid(world, 5.0)
        } else {
            world
        };
        self.begin_undo("Posiziona simbolo");
        let mut el = Element::new(0, def.id, point[0], point[1]).with_rotation(self.place_rotation);
        let pi = self.current_page;
        let tag = self.project.next_tag(def.id);
        el.tag = tag.clone();
        if let Some(id) = self.project.add_element(pi, el) {
            self.selection = Selection::from_element(id);
            self.dirty = true;
            self.status = format!(
                "Posizionato {} · {} — modifica descrizione e dati tecnici nel pannello Proprietà",
                tag, def.name
            );
            if !shift {
                self.tool = Tool::Select;
            }
        }
    }

    fn handle_wire_click(&mut self, world: Pt, shift: bool, double: bool) {
        let Some(page) = self.page() else { return };
        let last_path = self.wire_draft.as_ref().and_then(|d| {
            d.points
                .last()
                .copied()
                .or_else(|| resolve_endpoint(page, &d.from))
        });
        let snap = self.compute_snap(world, last_path);
        self.hover_snap = Some(snap.clone());
        match self.wire_draft.clone() {
            None => {
                let from = match &snap.kind {
                    SnapKind::Pin { element, pin, .. } => Endpoint::pin(*element, *pin),
                    _ => Endpoint::point(snap.point[0], snap.point[1]),
                };
                self.wire_draft = Some(WireDraft {
                    from,
                    points: Vec::new(),
                });
                self.status = "Cavo: scegli il secondo estremo (pin o punto); Shift+clic aggiunge un waypoint, Enter termina".to_string();
            }
            Some(mut draft) => {
                let is_pin = matches!(snap.kind, SnapKind::Pin { .. });
                if shift && !is_pin {
                    // Add an intermediate waypoint, respecting ortho relative to last point.
                    let mut pt = snap.point;
                    if self.ortho_enabled {
                        if let Some(page) = self.page() {
                            if let Some(last) = draft
                                .points
                                .last()
                                .copied()
                                .or_else(|| resolve_endpoint(page, &draft.from))
                            {
                                let dx = (pt[0] - last[0]).abs();
                                let dy = (pt[1] - last[1]).abs();
                                pt = if dx >= dy {
                                    [pt[0], last[1]]
                                } else {
                                    [last[0], pt[1]]
                                };
                            }
                        }
                    }
                    draft.points.push(pt);
                    let n_points = draft.points.len();
                    self.wire_draft = Some(draft);
                    self.status = format!("Cavo: waypoint {n_points} aggiunto — continua o premi Enter per terminare");
                    return;
                }
                let to = match &snap.kind {
                    SnapKind::Pin { element, pin, .. } => Endpoint::pin(*element, *pin),
                    _ => Endpoint::point(snap.point[0], snap.point[1]),
                };
                if to == draft.from {
                    self.wire_draft = None;
                    self.status = "Cavo annullato: estremi coincidenti".to_string();
                    return;
                }
                if double && draft.points.is_empty() {
                    // Double click on a free point: finish there.
                }
                let points = draft.points.clone();
                self.finish_wire(draft.from, to, points);
            }
        }
    }

    fn toggle_element_selection(&mut self, id: Id) {
        let mut ids = match &self.selection {
            Selection::Elements(ids) => ids.clone(),
            _ => Vec::new(),
        };
        if let Some(pos) = ids.iter().position(|x| *x == id) {
            ids.remove(pos);
        } else {
            ids.push(id);
        }
        self.drag = None;
        if ids.is_empty() {
            self.selection = Selection::None;
            self.status = "Nessun elemento selezionato".to_string();
        } else {
            let n = ids.len();
            self.selection = Selection::Elements(ids);
            self.status = if n == 1 {
                "1 elemento selezionato".to_string()
            } else {
                format!("{n} elementi selezionati")
            };
        }
    }

    pub(crate) fn canvas_ui(&mut self, ui: &mut egui::Ui, _actions: &mut Vec<Action>) {
        let (response, painter) = ui.allocate_painter(ui.available_size(), Sense::click_and_drag());
        let rect = response.rect;
        self.view.last_rect = Some(rect);
        painter.rect_filled(rect, 0.0, self.palette.canvas);

        let Some(page) = self.page().cloned() else {
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "Nessuna tavola",
                FontId::proportional(18.0),
                self.palette.muted,
            );
            return;
        };
        let (pw, ph) = page.dimensions_mm();
        let render_options = self.render_options();
        let table_layout = characteristics_table_layout(&page, &render_options);
        let editing_now = self.cell_edit.is_some();
        if self.view.needs_fit {
            let margin = 34.0f32;
            let scale = ((rect.width() - margin) / pw.max(1.0))
                .min((rect.height() - margin) / ph.max(1.0))
                .clamp(0.15, 30.0);
            self.view.scale = scale;
            self.view.offset = vec2(
                ((rect.width() - pw * scale) * 0.5).max(8.0),
                ((rect.height() - ph * scale) * 0.5).max(8.0),
            );
            self.view.needs_fit = false;
        }

        // Wheel zoom anchored at the pointer.
        if response.hovered() {
            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
            if scroll.abs() > 0.01 {
                let pointer = ui
                    .input(|i| i.pointer.hover_pos())
                    .unwrap_or(rect.center());
                let factor = (scroll * 0.0018).exp().clamp(0.7, 1.4);
                self.zoom_by(factor, Some(pointer));
            }
        }

        // Pan with middle mouse or Space + primary drag.
        let panning = ui.input(|i| {
            let middle = i.pointer.button_down(egui::PointerButton::Middle);
            let space = i.key_down(egui::Key::Space);
            let primary = i.pointer.button_down(egui::PointerButton::Primary);
            (middle || (space && primary)) && response.hovered()
        });
        if panning {
            let delta = ui.input(|i| i.pointer.delta());
            self.view.offset += delta;
        }
        let scale = self.view.scale.max(0.01);
        let origin = rect.min + self.view.offset;

        // Render page (WYSIWYG with exports).
        let rendered = render_page(&self.project, self.current_page, &render_options);
        paint::paint_rendered(&painter, origin, scale, &rendered);

        let label_layouts = element_label_layouts(&page);

        // Pointer in sheet coordinates.
        let hover_pos = ui
            .input(|i| i.pointer.hover_pos())
            .filter(|p| rect.contains(*p));
        let pointer_world = hover_pos.map(|p| [(p.x - origin.x) / scale, (p.y - origin.y) / scale]);
        self.last_pointer_world = pointer_world;
        let hover_cell = if matches!(self.tool, Tool::Select) && !editing_now {
            pointer_world.and_then(|w| {
                table_layout
                    .as_ref()
                    .and_then(|l| l.cell_at(w))
                    .cloned()
            })
        } else {
            None
        };

        // Snap for the current tool.
        let last_path = self.wire_draft.as_ref().and_then(|d| {
            d.points
                .last()
                .copied()
                .or_else(|| resolve_endpoint(&page, &d.from))
        });
        let snap = if let Some(w) = pointer_world {
            match self.tool {
                Tool::Place(_) => Some(if self.snap_enabled {
                    Snap {
                        point: snap_grid(w, 5.0),
                        kind: SnapKind::Grid,
                    }
                } else {
                    Snap {
                        point: w,
                        kind: SnapKind::Free,
                    }
                }),
                Tool::Wire => Some(self.compute_snap(w, last_path)),
                Tool::Select => None,
                Tool::Text => Some(if self.snap_enabled {
                    Snap {
                        point: snap_grid(w, 5.0),
                        kind: SnapKind::Grid,
                    }
                } else {
                    Snap {
                        point: w,
                        kind: SnapKind::Free,
                    }
                }),
            }
        } else {
            None
        };
        self.hover_snap = snap.clone();

        // Draw pins overlay: all pins in wire/place tools or near cursor; selected element always.
        let show_all_pins = matches!(self.tool, Tool::Wire | Tool::Place(_));
        let accent = self.palette.accent;
        let pin_fill = Color32::from_rgb(248, 251, 255);
        let selected_ids: Vec<Id> = self.selection.element_ids().to_vec();
        if show_all_pins || !selected_ids.is_empty() {
            for el in &page.elements {
                if !show_all_pins && !selected_ids.contains(&el.id) {
                    continue;
                }
                for (i, p) in element_pins_world(&page, el).into_iter().enumerate() {
                    let sp = to_screen(origin, scale, p);
                    let is_snap = matches!(
                        &snap,
                        Some(Snap { kind: SnapKind::Pin { element, pin, .. }, .. })
                            if *element == el.id && *pin == i
                    );
                    let r = if is_snap { 5.8 } else { 3.0 };
                    painter.circle_filled(sp, r, if is_snap { accent } else { pin_fill });
                    painter.circle_stroke(sp, r, Stroke::new(if is_snap { 1.8 } else { 1.1 }, accent));
                }
            }
        }

        // Placement ghost.
        if let (Tool::Place(symbol_id), Some(snap)) = (&self.tool, &snap) {
            if let Some(def) = symbols::symbol(symbol_id) {
                let ghost_color = Color32::from_rgba_unmultiplied(11, 92, 173, 170);
                paint::paint_symbol_ghost(
                    &painter,
                    def,
                    page.mode(),
                    snap.point,
                    self.place_rotation,
                    origin,
                    scale,
                    ghost_color,
                );
                let dummy = Element::new(0, def.id, snap.point[0], snap.point[1])
                    .with_rotation(self.place_rotation);
                let b = element_bounds(&dummy, def.width, def.height);
                let sr = rect_to_screen(origin, scale, b);
                let stroke = Stroke::new(1.2, accent);
                // dashed bounding box
                let corners = [
                    sr.left_top(),
                    sr.right_top(),
                    sr.right_bottom(),
                    sr.left_bottom(),
                ];
                for i in 0..4 {
                    dashed_line(&painter, corners[i], corners[(i + 1) % 4], stroke, 5.0, 3.0);
                }
                if let Some(hp) = hover_pos {
                    let label = format!(
                        "{} · {}° · x {:.1} y {:.1} mm",
                        def.name, self.place_rotation, snap.point[0], snap.point[1]
                    );
                    paint_chip(&painter, hp + vec2(14.0, -14.0), &label, &self.palette);
                }
            }
        }

        // Wire draft preview.
        if let Some(draft) = &self.wire_draft {
            if let Some(from_pt) = resolve_endpoint(&page, &draft.from) {
                let mut preview = vec![from_pt];
                preview.extend(draft.points.iter().copied());
                let target = snap.as_ref().map(|s| s.point).unwrap_or(from_pt);
                let last = preview.last().copied().unwrap_or(from_pt);
                if self.ortho_enabled && draft.points.is_empty() {
                    let dx = (target[0] - last[0]).abs();
                    let dy = (target[1] - last[1]).abs();
                    if dx > 0.8 && dy > 0.8 {
                        let elbow = if dy >= dx {
                            [last[0], target[1]]
                        } else {
                            [target[0], last[1]]
                        };
                        preview.push(elbow);
                    }
                }
                preview.push(target);
                let screen: Vec<Pos2> = preview.iter().map(|p| to_screen(origin, scale, *p)).collect();
                for w in screen.windows(2) {
                    dashed_line(&painter, w[0], w[1], Stroke::new(2.0, accent), 7.0, 4.0);
                }
                for p in &screen[1..screen.len().saturating_sub(1)] {
                    painter.circle_filled(*p, 4.0, accent);
                }
                painter.circle_stroke(screen[0], 5.5, Stroke::new(1.8, accent));
                if let Some(lastp) = screen.last() {
                    painter.circle_filled(*lastp, 4.0, accent);
                }
                let length: f32 = preview
                    .windows(2)
                    .map(|w| dist(w[0], w[1]))
                    .sum();
                if let Some(hp) = hover_pos {
                    let text = format!("Cavo · {:.1} mm", length);
                    paint_chip(&painter, hp + vec2(14.0, -14.0), &text, &self.palette);
                }
            }
        }

        // Snap chip for wire tool.
        if matches!(self.tool, Tool::Wire) {
            if let (Some(snap), Some(hp)) = (&snap, hover_pos) {
                let text = match &snap.kind {
                    SnapKind::Pin { tag, name, .. } => {
                        format!("Aggancio pin {tag} · {name}")
                    }
                    SnapKind::Endpoint => "Aggancio estremità cavo".to_string(),
                    SnapKind::Wire => "Aggancio sul cavo (griglia)".to_string(),
                    SnapKind::Grid => "Griglia 5 mm".to_string(),
                    SnapKind::Free => String::new(),
                };
                if !text.is_empty() && self.wire_draft.is_none() {
                    paint_chip(&painter, hp + vec2(14.0, -14.0), &text, &self.palette);
                }
            }
        }

        // Pointer press handling.
        let primary_pressed = ui.input(|i| i.pointer.primary_pressed());
        let shift = ui.input(|i| i.modifiers.shift);
        let double_clicked = response.double_clicked();
        let clicked = response.clicked();

        if response.hovered() {
            match self.tool {
                Tool::Select => {
                    ui.ctx().set_cursor_icon(if panning {
                        CursorIcon::Grabbing
                    } else {
                        CursorIcon::Default
                    });
                }
                _ => {
                    ui.ctx().set_cursor_icon(if panning {
                        CursorIcon::Grabbing
                    } else {
                        CursorIcon::Crosshair
                    });
                }
            }
        }

        if primary_pressed && !panning && !editing_now {
            self.drag_guide_x = None;
            self.drag_guide_y = None;
            if let Some(world) = pointer_world {
                let mut table_consumed = false;
                if matches!(self.tool, Tool::Select) {
                    if let Some(cell) = table_layout.as_ref().and_then(|l| l.cell_at(world)).cloned() {
                        if let Some(el) = page.elements.iter().find(|e| e.id == cell.element_id).cloned() {
                            self.selection = Selection::from_element(el.id);
                            self.drag = None;
                            self.cell_edit = Some(CellEditState {
                                element_id: el.id,
                                field: cell.field,
                                buffer: characteristic_edit_value(&page, &el, cell.field),
                                cell_rect_mm: cell.rect_mm,
                                row_label: cell.field.label_it().to_string(),
                                tag: el.tag.clone(),
                                focused: false,
                            });
                            self.status = format!(
                                "Modifica {} di {} — Invio conferma, Esc annulla",
                                cell.field.label_it(),
                                if el.tag.is_empty() { "elemento" } else { el.tag.as_str() }
                            );
                            table_consumed = true;
                        }
                    }
                }
                if !table_consumed {
                    match self.tool.clone() {
                        Tool::Select => {
                            let ctrl = ui.input(|i| i.modifiers.ctrl || i.modifiers.command);
                            // Description labels are independently draggable and take
                            // priority over the symbol body they belong to.
                            let mut label_hit: Option<(Id, Pt)> = None;
                            for el in page.elements.iter().rev() {
                                if let Some(layout) = label_layouts.get(&el.id) {
                                    let r = layout.rect;
                                    if world[0] >= r[0] - 0.8
                                        && world[0] <= r[2] + 0.8
                                        && world[1] >= r[1] - 0.8
                                        && world[1] <= r[3] + 0.8
                                    {
                                        label_hit = Some((el.id, layout.center));
                                        break;
                                    }
                                }
                            }
                            if let Some((id, center)) = label_hit {
                                if ctrl {
                                    self.toggle_element_selection(id);
                                } else {
                                    if !self.selection.contains_element(id) {
                                        self.selection = Selection::from_element(id);
                                    }
                                    if let Some(el) = page.elements.iter().find(|e| e.id == id) {
                                        let selection = self.selection.clone();
                                        self.drag = Some(DragState {
                                            element_id: id,
                                            kind: DragKind::Label,
                                            pointer_start: hover_pos.unwrap_or(rect.center()),
                                            world_start: world,
                                            orig_x: el.x,
                                            orig_y: el.y,
                                            elements: Vec::new(),
                                            orig_label_center: Some(center),
                                            description: "Sposta etichetta",
                                            before: self.project.clone(),
                                            page: self.current_page,
                                            selection,
                                            moved: false,
                                        });
                                    }
                                }
                            } else {
                                let hit = self.hit_test(world);
                                match hit {
                                    Selection::Elements(ids) if !ids.is_empty() => {
                                        let id = ids[0];
                                        if ctrl {
                                            self.toggle_element_selection(id);
                                        } else {
                                            if !self.selection.contains_element(id) {
                                                self.selection = Selection::from_element(id);
                                            }
                                            let selected_ids: Vec<Id> =
                                                self.selection.element_ids().to_vec();
                                            let origins: Vec<(Id, f32, f32)> = page
                                                .elements
                                                .iter()
                                                .filter(|e| selected_ids.contains(&e.id))
                                                .map(|e| (e.id, e.x, e.y))
                                                .collect();
                                            if let Some(el) =
                                                page.elements.iter().find(|e| e.id == id)
                                            {
                                                let n = origins.len();
                                                let selection = self.selection.clone();
                                                self.drag = Some(DragState {
                                                    element_id: id,
                                                    kind: DragKind::Element,
                                                    pointer_start: hover_pos
                                                        .unwrap_or(rect.center()),
                                                    world_start: world,
                                                    orig_x: el.x,
                                                    orig_y: el.y,
                                                    elements: origins,
                                                    orig_label_center: None,
                                                    description: if n > 1 {
                                                        "Sposta elementi"
                                                    } else {
                                                        "Sposta elemento"
                                                    },
                                                    before: self.project.clone(),
                                                    page: self.current_page,
                                                    selection,
                                                    moved: false,
                                                });
                                            }
                                        }
                                    }
                                    Selection::Wire(id) => {
                                        if !ctrl {
                                            self.selection = Selection::Wire(id);
                                        }
                                        self.drag = None;
                                    }
                                    Selection::Text(id) => {
                                        if !ctrl {
                                            self.selection = Selection::Text(id);
                                        }
                                        self.drag = None;
                                    }
                                    _ => {
                                        // Press on empty sheet: start a rectangular
                                        // selection marquee (Ctrl+drag adds to the
                                        // current selection).
                                        let base = if ctrl {
                                            self.selection.element_ids().to_vec()
                                        } else {
                                            Vec::new()
                                        };
                                        if !ctrl {
                                            self.selection = Selection::None;
                                        }
                                        let sp = hover_pos.unwrap_or(rect.center());
                                        self.marquee = Some(MarqueeState {
                                            start_screen: sp,
                                            start_world: world,
                                            current_screen: sp,
                                            current_world: world,
                                            base,
                                            moved: false,
                                            page: self.current_page,
                                        });
                                        self.drag = None;
                                        self.status = if ctrl {
                                            "Selezione rettangolare: aggiunge gli elementi alla selezione".to_string()
                                        } else {
                                            "Selezione rettangolare: trascina per selezionare più elementi".to_string()
                                        };
                                    }
                                }
                            }
                        }
                        Tool::Place(_) => self.place_at(world, shift),
                        Tool::Wire => {
                            self.handle_wire_click(world, shift, double_clicked || clicked && false)
                        }
                        Tool::Text => {
                            let point = if self.snap_enabled {
                                snap_grid(world, 5.0)
                            } else {
                                world
                            };
                            self.begin_undo("Aggiungi testo");
                            let note = TextNote {
                                id: 0,
                                x: point[0],
                                y: point[1],
                                text: "Nota".to_string(),
                                size: 2.6,
                                bold: false,
                            };
                            let pi = self.current_page;
                            if let Some(id) = self.project.add_text(pi, note) {
                                self.selection = Selection::Text(id);
                                self.dirty = true;
                                self.tool = Tool::Select;
                                self.status =
                                    "Testo inserito: modifica il contenuto nel pannello Proprietà"
                                        .to_string();
                            }
                        }
                    }
                }
            }
        }

        let primary_down = ui.input(|i| i.pointer.button_down(egui::PointerButton::Primary));

        // Rectangular selection marquee: update while dragging, apply on release.
        if let Some(mut mq) = self.marquee.take() {
            if panning {
                // Cancelled by panning.
            } else if primary_down {
                if let (Some(hp), Some(world)) = (hover_pos, pointer_world) {
                    mq.current_screen = hp;
                    mq.current_world = world;
                    if (hp - mq.start_screen).length() > 3.0 {
                        mq.moved = true;
                    }
                }
                self.marquee = Some(mq);
            } else {
                if mq.moved && mq.page == self.current_page {
                    let rx0 = mq.start_world[0].min(mq.current_world[0]);
                    let rx1 = mq.start_world[0].max(mq.current_world[0]);
                    let ry0 = mq.start_world[1].min(mq.current_world[1]);
                    let ry1 = mq.start_world[1].max(mq.current_world[1]);
                    let mut ids = mq.base.clone();
                    if let Some(page) = self.page() {
                        let rect = [rx0, ry0, rx1, ry1];
                        for el in &page.elements {
                            // Crossing selection: an element is selected when
                            // its bounding box intersects the drawn rectangle.
                            if element_intersects_rect(el, rect) && !ids.contains(&el.id) {
                                ids.push(el.id);
                            }
                        }
                    }
                    if ids.is_empty() {
                        self.selection = Selection::None;
                        self.status = "Nessun elemento nella selezione rettangolare".to_string();
                    } else {
                        let n = ids.len();
                        self.selection = Selection::Elements(ids);
                        self.status = if n == 1 {
                            "1 elemento selezionato".to_string()
                        } else {
                            format!("{n} elementi selezionati")
                        };
                    }
                }
            }
        }

        // Dragging selected elements (live move with grid snap, undo snapshot on release).
        if let Some(mut drag) = self.drag.take() {
            if primary_down && !panning {
                if let Some(world) = pointer_world {
                    let screen_now = hover_pos.unwrap_or(drag.pointer_start);
                    let moved_px = (screen_now - drag.pointer_start).length();
                    if moved_px > 2.5 || drag.moved {
                        drag.moved = true;
                        match drag.kind {
                            DragKind::Label => {
                                if let Some(start_center) = drag.orig_label_center {
                                    let mut cx = start_center[0] + (world[0] - drag.world_start[0]);
                                    let mut cy = start_center[1] + (world[1] - drag.world_start[1]);
                                    // Labels move independently from the grid; light 0.5 mm snap.
                                    cx = (cx / 0.5).round() * 0.5;
                                    cy = (cy / 0.5).round() * 0.5;
                                    if let Some(page) = self.project.page_mut(drag.page) {
                                        if let Some(el) = page
                                            .elements
                                            .iter_mut()
                                            .find(|e| e.id == drag.element_id)
                                        {
                                            el.label_offset = Some([cx - el.x, cy - el.y]);
                                            self.dirty = true;
                                            self.status = format!(
                                                "Etichetta di {} spostata a x {:.1}, y {:.1} mm (trascinabile; ripristino da Proprietà)",
                                                el.tag, cx, cy
                                            );
                                        }
                                    }
                                }
                            }
                            DragKind::Element => {
                                if drag.elements.is_empty() {
                                    drag.elements.push((drag.element_id, drag.orig_x, drag.orig_y));
                                }
                                let dragged_ids: Vec<Id> =
                                    drag.elements.iter().map(|(id, _, _)| *id).collect();
                                let mut nx = drag.orig_x + (world[0] - drag.world_start[0]);
                                let mut ny = drag.orig_y + (world[1] - drag.world_start[1]);
                                let mut guide_x = None;
                                let mut guide_y = None;
                                if self.snap_enabled {
                                    nx = (nx / 5.0).round() * 5.0;
                                    ny = (ny / 5.0).round() * 5.0;
                                    // Alignment snap to non-dragged symbols: keeps
                                    // rows and columns straight even when moving a
                                    // whole group of elements.
                                    let mut best_dx: Option<(f32, f32)> = None;
                                    let mut best_dy: Option<(f32, f32)> = None;
                                    if let Some(page) = self.page() {
                                        for other in &page.elements {
                                            if dragged_ids.contains(&other.id) {
                                                continue;
                                            }
                                            let dx = (nx - other.x).abs();
                                            if dx <= 2.0
                                                && best_dx.map(|b| dx < b.0).unwrap_or(true)
                                            {
                                                best_dx = Some((dx, other.x));
                                            }
                                            let dy = (ny - other.y).abs();
                                            if dy <= 2.0
                                                && best_dy.map(|b| dy < b.0).unwrap_or(true)
                                            {
                                                best_dy = Some((dy, other.y));
                                            }
                                        }
                                    }
                                    if let Some((_, x)) = best_dx {
                                        nx = x;
                                        guide_x = Some(x);
                                    }
                                    if let Some((_, y)) = best_dy {
                                        ny = y;
                                        guide_y = Some(y);
                                    }
                                }
                                self.drag_guide_x = guide_x;
                                self.drag_guide_y = guide_y;
                                let dx = nx - drag.orig_x;
                                let dy = ny - drag.orig_y;
                                if let Some(page) = self.project.page_mut(drag.page) {
                                    let mut moved_count = 0usize;
                                    for (id, ox, oy) in &drag.elements {
                                        if let Some(el) = page.elements.iter_mut().find(|e| e.id == *id) {
                                            el.x = ox + dx;
                                            el.y = oy + dy;
                                            moved_count += 1;
                                        }
                                    }
                                    if moved_count > 0 {
                                        self.dirty = true;
                                        let align = if guide_x.is_some() || guide_y.is_some() {
                                            " · allineato"
                                        } else {
                                            ""
                                        };
                                        if moved_count > 1 {
                                            self.status = format!(
                                                "{} elementi spostati · Δx {:.1}, Δy {:.1} mm · griglia 5 mm{}",
                                                moved_count, dx, dy, align
                                            );
                                        } else if let Some(el) =
                                            page.elements.iter().find(|e| e.id == drag.element_id)
                                        {
                                            self.status = format!(
                                                "{} spostato a x {:.1}, y {:.1} mm{}",
                                                el.tag, el.x, el.y, align
                                            );
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                self.drag = Some(drag);
            } else {
                if drag.moved {
                    self.undo.push(crate::Snapshot {
                        project: drag.before,
                        page: drag.page,
                        selection: drag.selection,
                        description: drag.description,
                    });
                    if self.undo.len() > 80 {
                        self.undo.remove(0);
                    }
                    self.redo.clear();
                    self.last_edit_coalesce = None;
                    self.dirty = true;
                }
                self.drag_guide_x = None;
                self.drag_guide_y = None;
            }
        }
        if panning && self.drag.is_some() {
            self.drag = None;
        }

        // Characteristic table: hover highlight and cell edit highlight.
        if let Some(cell) = &hover_cell {
            let sr = rect_to_screen(origin, scale, cell.rect_mm);
            painter.rect_stroke(sr, 1.0, Stroke::new(1.3, accent), StrokeKind::Inside);
            if let Some(hp) = hover_pos {
                let text = format!("{} · clic per modificare", cell.field.label_it());
                paint_chip(&painter, hp + vec2(14.0, -14.0), &text, &self.palette);
            }
        }
        if let Some(edit) = &self.cell_edit {
            let sr = rect_to_screen(origin, scale, edit.cell_rect_mm);
            painter.rect_stroke(sr.expand(1.5), 1.0, Stroke::new(2.0, accent), StrokeKind::Outside);
        }

        // Alignment guides while dragging a symbol.
        if let Some(gx) = self.drag_guide_x {
            let x = origin.x + gx * scale;
            let stroke = Stroke::new(1.0, accent.gamma_multiply(0.75));
            dashed_line(
                &painter,
                pos2(x, origin.y),
                pos2(x, origin.y + ph * scale),
                stroke,
                6.0,
                4.0,
            );
        }
        if let Some(gy) = self.drag_guide_y {
            let y = origin.y + gy * scale;
            let stroke = Stroke::new(1.0, accent.gamma_multiply(0.75));
            dashed_line(
                &painter,
                pos2(origin.x, y),
                pos2(origin.x + pw * scale, y),
                stroke,
                6.0,
                4.0,
            );
        }
        // Non-pin snap marker (wire segment / endpoint / grid) in wire mode.
        if matches!(self.tool, Tool::Wire) {
            if let Some(snap) = &snap {
                match &snap.kind {
                    SnapKind::Wire | SnapKind::Endpoint => {
                        let sp = to_screen(origin, scale, snap.point);
                        painter.circle_stroke(sp, 6.5, Stroke::new(2.0, accent));
                        painter.circle_filled(sp, 2.4, accent);
                    }
                    SnapKind::Grid => {
                        let sp = to_screen(origin, scale, snap.point);
                        painter.rect_stroke(
                            Rect::from_center_size(sp, vec2(7.0, 7.0)),
                            1.0,
                            Stroke::new(1.2, accent),
                            StrokeKind::Inside,
                        );
                    }
                    _ => {}
                }
            }
        }

        // Rectangular selection marquee.
        if let Some(mq) = &self.marquee {
            let minx = mq.start_screen.x.min(mq.current_screen.x);
            let maxx = mq.start_screen.x.max(mq.current_screen.x);
            let miny = mq.start_screen.y.min(mq.current_screen.y);
            let maxy = mq.start_screen.y.max(mq.current_screen.y);
            let r = Rect::from_min_max(pos2(minx, miny), pos2(maxx, maxy));
            painter.rect_filled(r, 0.0, accent.gamma_multiply(0.12));
            painter.rect_stroke(r, 0.0, Stroke::new(1.3, accent), StrokeKind::Inside);
        }

        // Selection overlay.
        match self.selection.clone() {
            Selection::Elements(ids) => {
                let multiple = ids.len() > 1;
                for id in &ids {
                    if let Some(el) = page.elements.iter().find(|e| e.id == *id) {
                        if let Some(def) = symbols::symbol(&el.symbol) {
                            let b = element_bounds(el, def.width, def.height);
                            let sr = rect_to_screen(origin, scale, b).expand(3.0);
                            let stroke_width = if multiple { 1.3 } else { 1.6 };
                            painter.rect_stroke(
                                sr,
                                2.0,
                                Stroke::new(stroke_width, accent),
                                StrokeKind::Outside,
                            );
                            if !multiple {
                                for corner in [
                                    sr.left_top(),
                                    sr.right_top(),
                                    sr.right_bottom(),
                                    sr.left_bottom(),
                                ] {
                                    painter.rect_filled(
                                        Rect::from_center_size(corner, vec2(6.0, 6.0)),
                                        1.0,
                                        accent,
                                    );
                                }
                                if let Some(layout) = label_layouts.get(&el.id) {
                                    let lr = rect_to_screen(origin, scale, layout.rect);
                                    let stroke = Stroke::new(1.1, accent.gamma_multiply(0.75));
                                    let c = [
                                        lr.left_top(),
                                        lr.right_top(),
                                        lr.right_bottom(),
                                        lr.left_bottom(),
                                    ];
                                    for i in 0..4 {
                                        dashed_line(&painter, c[i], c[(i + 1) % 4], stroke, 4.0, 3.0);
                                    }
                                }
                            }
                        }
                    }
                }
            }
            Selection::Wire(id) => {
                if let Some(wire) = page.wires.iter().find(|w| w.id == id) {
                    let pts = wire_path(&page, wire);
                    let screen: Vec<Pos2> =
                        pts.iter().map(|p| to_screen(origin, scale, *p)).collect();
                    if screen.len() >= 2 {
                        painter.add(egui::Shape::line(screen.clone(), Stroke::new(2.2, accent)));
                        for p in screen {
                            painter.circle_filled(p, 4.0, accent);
                        }
                    }
                }
            }
            Selection::Text(id) => {
                if let Some(note) = page.texts.iter().find(|t| t.id == id) {
                    let lines: Vec<&str> = note.text.lines().collect();
                    let max_chars =
                        lines.iter().map(|l| l.chars().count()).max().unwrap_or(1) as f32;
                    let width = (max_chars * note.size * 0.58).max(note.size * 2.0);
                    let height = (lines.len().max(1) as f32 * note.size * 1.25).max(note.size * 1.2);
                    let r = Rect::from_min_size(
                        to_screen(origin, scale, [note.x, note.y - note.size * 0.7]),
                        vec2(width * scale, height * scale),
                    )
                    .expand(2.0);
                    painter.rect_stroke(r, 2.0, Stroke::new(1.5, accent), StrokeKind::Outside);
                }
            }
            Selection::None => {}
        }

        // Page edge hint (small page label at bottom-left of sheet, outside frame).
        let _ = RShape::Path {
            pts: vec![],
            closed: false,
            fill: false,
            dash: false,
        };
        let _ = draw_mode_helper(page.mode());
        let _ = transform_point;

        // Inline cell editor over the characteristic table (in the canvas).
        if let Some(mut edit) = self.cell_edit.take() {
            let sr = rect_to_screen(origin, scale, edit.cell_rect_mm);
            let width = sr.width().max(150.0);
            let mut pos = sr.left_top();
            if let Some(r) = self.view.last_rect {
                if pos.x + width + 8.0 > r.max.x {
                    pos.x = (r.max.x - width - 8.0).max(r.min.x + 4.0);
                }
                if pos.y < r.min.y + 4.0 {
                    pos.y = r.min.y + 4.0;
                }
            }
            let mut commit = false;
            let mut cancel = false;
            let ctx = ui.ctx().clone();
            egui::Area::new(egui::Id::new("electcraft_cell_editor"))
                .order(egui::Order::Foreground)
                .fixed_pos(pos)
                .show(&ctx, |ui| {
                    egui::Frame::new()
                        .fill(self.palette.raised)
                        .stroke(Stroke::new(1.5, accent))
                        .inner_margin(egui::Margin::same(3))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(format!("{} · {}", edit.tag, edit.row_label))
                                        .small()
                                        .color(self.palette.muted),
                                );
                            });
                            let resp = ui.add(
                                egui::TextEdit::singleline(&mut edit.buffer)
                                    .desired_width(width)
                                    .hint_text("valore (vuoto = automatico)"),
                            );
                            if !edit.focused {
                                resp.request_focus();
                                edit.focused = true;
                            }
                            let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
                            let esc = ui.input(|i| i.key_pressed(egui::Key::Escape));
                            if esc {
                                cancel = true;
                            } else if enter {
                                commit = true;
                            } else if edit.focused && resp.lost_focus() {
                                commit = true;
                            }
                        });
                });
            if cancel {
                self.cell_edit = None;
                self.status = "Modifica caratteristica annullata".to_string();
            } else if commit {
                let eid = edit.element_id;
                let field = edit.field;
                let buf = edit.buffer.clone();
                self.apply_cell_edit(eid, field, buf);
            } else {
                self.cell_edit = Some(edit);
            }
        }
    }
}

fn draw_mode_helper(mode: DrawMode) -> &'static str {
    match mode {
        DrawMode::SingleLine => "unifilare",
        DrawMode::MultiLine => "multifilare",
    }
}

fn paint_chip(painter: &egui::Painter, pos: Pos2, text: &str, palette: &crate::theme::Palette) {
    let font = FontId::proportional(11.5);
    let galley = painter.layout_no_wrap(text.to_string(), font, palette.text);
    let pad = vec2(6.0, 3.0);
    let mut rect = Rect::from_min_size(pos, galley.size() + pad * 2.0);
    if let Some(clip) = painter.clip_rect().into() {
        if rect.right() > clip.right() - 4.0 {
            rect = rect.translate(vec2(clip.right() - 4.0 - rect.right(), 0.0));
        }
        if rect.bottom() > clip.bottom() - 4.0 {
            rect = rect.translate(vec2(0.0, clip.bottom() - 4.0 - rect.bottom()));
        }
    }
    painter.rect_filled(rect, 3.0, palette.raised);
    painter.rect_stroke(
        rect,
        3.0,
        Stroke::new(1.0, palette.border),
        StrokeKind::Inside,
    );
    painter.galley(rect.min + pad, galley, palette.text);
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapping_on_vertical_riser_keeps_wire_x_and_snaps_y_to_grid() {
        let a = [117.0, 10.0];
        let b = [117.0, 200.0];
        let p = snap_on_segment([120.0, 67.3], a, b, 5.0, true).unwrap();
        assert!((p[0] - 117.0).abs() < 1e-4);
        assert!((p[1] - 65.0).abs() < 1e-4);
    }

    #[test]
    fn snapping_on_horizontal_bus_keeps_y_and_snaps_x_to_grid() {
        let a = [20.0, 150.0];
        let b = [300.0, 150.0];
        let p = snap_on_segment([123.4, 153.0], a, b, 5.0, true).unwrap();
        assert!((p[0] - 125.0).abs() < 1e-4);
        assert!((p[1] - 150.0).abs() < 1e-4);
        // Clamping at the end of the segment.
        let q = snap_on_segment([315.0, 151.0], a, b, 5.0, true).unwrap();
        assert!((q[0] - 300.0).abs() < 1e-4);
    }

    #[test]
    fn marquee_rectangle_selects_only_intersecting_elements() {
        let q1 = Element::new(0, "mtd_2p", 100.0, 100.0);
        let q2 = Element::new(0, "mtd_2p", 160.0, 100.0);
        let q3 = Element::new(0, "mtd_2p", 300.0, 300.0);
        // Rectangle around q1 and q2, well away from q3.
        let rect = [70.0, 80.0, 190.0, 120.0];
        assert!(element_intersects_rect(&q1, rect));
        assert!(element_intersects_rect(&q2, rect));
        assert!(!element_intersects_rect(&q3, rect));
        // A rectangle that only grazes the edge of q1 still crosses it.
        let edge = [88.0, 100.0, 90.0, 101.0];
        assert!(element_intersects_rect(&q1, edge));
    }
}
