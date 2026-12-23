//! Small vector icons drawn with egui primitives, used in menus, toolbar and
//! sheet tabs. Every icon-only control has a textual tooltip.

use eframe::egui::{self, Color32, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

use crate::theme::Palette;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    New,
    Open,
    Save,
    SaveAs,
    Select,
    Wire,
    Text,
    Undo,
    Redo,
    ZoomIn,
    ZoomOut,
    Fit,
    Snap,
    Ortho,
    Grid,
    Validate,
    Calc,
    Pdf,
    Dxf,
    Svg,
    Print,
    Page,
    Duplicate,
    Delete,
    Left,
    Right,
    Labels,
    Notes,
    TitleBlock,
    Theme,
    Settings,
    About,
    Help,
    Guide,
    Library,
    Copy,
    Paste,
    Rotate,
    Quit,
    Project,
    Check,
    Warning,
    Error,
    Info,
    Symbol,
}

fn p(r: Rect, x: f32, y: f32) -> Pos2 {
    pos2(r.min.x + r.width() * x, r.min.y + r.height() * y)
}

fn seg(painter: &egui::Painter, r: Rect, a: (f32, f32), b: (f32, f32), st: Stroke) {
    painter.line_segment([p(r, a.0, a.1), p(r, b.0, b.1)], st);
}

fn path(painter: &egui::Painter, r: Rect, pts: &[(f32, f32)], st: Stroke) {
    let pts: Vec<Pos2> = pts.iter().map(|(x, y)| p(r, *x, *y)).collect();
    if pts.len() >= 2 {
        painter.add(egui::Shape::line(pts, st));
    }
}

fn outline(painter: &egui::Painter, r: Rect, pts: &[(f32, f32)], st: Stroke) {
    let pts: Vec<Pos2> = pts.iter().map(|(x, y)| p(r, *x, *y)).collect();
    if pts.len() >= 2 {
        painter.add(egui::Shape::closed_line(pts, st));
    }
}

fn circle(painter: &egui::Painter, r: Rect, x: f32, y: f32, radius: f32, st: Stroke) {
    painter.circle_stroke(p(r, x, y), r.width() * radius, st);
}

fn dot(painter: &egui::Painter, r: Rect, x: f32, y: f32, radius: f32, color: Color32) {
    painter.circle_filled(p(r, x, y), r.width() * radius, color);
}

pub fn paint_icon(painter: &egui::Painter, rect: Rect, icon: Icon, color: Color32) {
    let st = Stroke::new(1.45, color);
    let thin = Stroke::new(1.1, color);
    match icon {
        Icon::New => {
            outline(painter, rect, &[(0.25, 0.12), (0.62, 0.12), (0.78, 0.28), (0.78, 0.88), (0.25, 0.88)], st);
            path(painter, rect, &[(0.62, 0.12), (0.62, 0.30), (0.78, 0.30)], thin);
            seg(painter, rect, (0.42, 0.52), (0.64, 0.52), st);
            seg(painter, rect, (0.53, 0.41), (0.53, 0.63), st);
        }
        Icon::Open => {
            outline(painter, rect, &[(0.12, 0.30), (0.42, 0.30), (0.50, 0.38), (0.88, 0.38), (0.88, 0.80), (0.12, 0.80)], st);
            path(painter, rect, &[(0.12, 0.30), (0.20, 0.72), (0.96, 0.72)], thin);
        }
        Icon::Save => {
            outline(painter, rect, &[(0.18, 0.14), (0.76, 0.14), (0.86, 0.26), (0.86, 0.86), (0.18, 0.86)], st);
            path(painter, rect, &[(0.32, 0.14), (0.32, 0.38), (0.68, 0.38), (0.68, 0.14)], thin);
            path(painter, rect, &[(0.32, 0.86), (0.32, 0.62), (0.70, 0.62), (0.70, 0.86)], thin);
        }
        Icon::SaveAs => {
            outline(painter, rect, &[(0.12, 0.16), (0.62, 0.16), (0.72, 0.28), (0.72, 0.84), (0.12, 0.84)], st);
            seg(painter, rect, (0.46, 0.54), (0.90, 0.54), st);
            seg(painter, rect, (0.78, 0.40), (0.92, 0.54), st);
            seg(painter, rect, (0.78, 0.68), (0.92, 0.54), st);
        }
        Icon::Select => {
            outline(painter, rect, &[(0.28, 0.12), (0.28, 0.82), (0.46, 0.66), (0.60, 0.90), (0.72, 0.84), (0.58, 0.60), (0.80, 0.58)], st);
        }
        Icon::Wire => {
            path(painter, rect, &[(0.14, 0.80), (0.14, 0.48), (0.58, 0.48), (0.58, 0.20), (0.86, 0.20)], st);
            dot(painter, rect, 0.14, 0.80, 0.09, color);
            dot(painter, rect, 0.86, 0.20, 0.09, color);
            seg(painter, rect, (0.36, 0.36), (0.42, 0.44), thin);
            seg(painter, rect, (0.44, 0.36), (0.50, 0.44), thin);
        }
        Icon::Text => {
            seg(painter, rect, (0.20, 0.22), (0.80, 0.22), st);
            seg(painter, rect, (0.50, 0.22), (0.50, 0.82), st);
            seg(painter, rect, (0.32, 0.82), (0.68, 0.82), st);
        }
        Icon::Undo => {
            path(painter, rect, &[(0.22, 0.50), (0.48, 0.24), (0.74, 0.36), (0.80, 0.62), (0.62, 0.82), (0.34, 0.78)], st);
            path(painter, rect, &[(0.22, 0.50), (0.28, 0.32)], st);
            path(painter, rect, &[(0.22, 0.50), (0.40, 0.56)], st);
        }
        Icon::Redo => {
            path(painter, rect, &[(0.78, 0.50), (0.52, 0.24), (0.26, 0.36), (0.20, 0.62), (0.38, 0.82), (0.66, 0.78)], st);
            path(painter, rect, &[(0.78, 0.50), (0.72, 0.32)], st);
            path(painter, rect, &[(0.78, 0.50), (0.60, 0.56)], st);
        }
        Icon::ZoomIn => {
            circle(painter, rect, 0.42, 0.42, 0.26, st);
            seg(painter, rect, (0.62, 0.62), (0.86, 0.86), st);
            seg(painter, rect, (0.30, 0.42), (0.54, 0.42), st);
            seg(painter, rect, (0.42, 0.30), (0.42, 0.54), st);
        }
        Icon::ZoomOut => {
            circle(painter, rect, 0.42, 0.42, 0.26, st);
            seg(painter, rect, (0.62, 0.62), (0.86, 0.86), st);
            seg(painter, rect, (0.30, 0.42), (0.54, 0.42), st);
        }
        Icon::Fit => {
            outline(painter, rect, &[(0.22, 0.30), (0.70, 0.30), (0.70, 0.70), (0.22, 0.70)], thin);
            path(painter, rect, &[(0.10, 0.24), (0.10, 0.10), (0.24, 0.10)], st);
            path(painter, rect, &[(0.76, 0.10), (0.90, 0.10), (0.90, 0.24)], st);
            path(painter, rect, &[(0.90, 0.76), (0.90, 0.90), (0.76, 0.90)], st);
            path(painter, rect, &[(0.24, 0.90), (0.10, 0.90), (0.10, 0.76)], st);
        }
        Icon::Snap => {
            circle(painter, rect, 0.50, 0.50, 0.10, st);
            seg(painter, rect, (0.50, 0.10), (0.50, 0.34), st);
            seg(painter, rect, (0.50, 0.66), (0.50, 0.90), st);
            seg(painter, rect, (0.10, 0.50), (0.34, 0.50), st);
            seg(painter, rect, (0.66, 0.50), (0.90, 0.50), st);
        }
        Icon::Ortho => {
            path(painter, rect, &[(0.18, 0.82), (0.18, 0.36), (0.74, 0.36)], st);
            dot(painter, rect, 0.18, 0.82, 0.09, color);
            dot(painter, rect, 0.74, 0.36, 0.09, color);
            path(painter, rect, &[(0.18, 0.58), (0.32, 0.58), (0.32, 0.72)], thin);
        }
        Icon::Grid => {
            for t in [0.20, 0.50, 0.80] {
                seg(painter, rect, (t, 0.12), (t, 0.88), thin);
                seg(painter, rect, (0.12, t), (0.88, t), thin);
            }
        }
        Icon::Validate => {
            circle(painter, rect, 0.50, 0.50, 0.36, st);
            path(painter, rect, &[(0.30, 0.52), (0.44, 0.66), (0.72, 0.36)], st);
        }
        Icon::Calc => {
            outline(painter, rect, &[(0.20, 0.12), (0.80, 0.12), (0.80, 0.88), (0.20, 0.88)], st);
            seg(painter, rect, (0.28, 0.28), (0.72, 0.28), thin);
            for (x, y) in [(0.34, 0.46), (0.50, 0.46), (0.66, 0.46), (0.34, 0.62), (0.50, 0.62), (0.66, 0.62), (0.34, 0.78), (0.50, 0.78), (0.66, 0.78)] {
                dot(painter, rect, x, y, 0.045, color);
            }
        }
        Icon::Pdf | Icon::Dxf | Icon::Svg => {
            let label = match icon {
                Icon::Pdf => "PDF",
                Icon::Dxf => "DXF",
                _ => "SVG",
            };
            outline(painter, rect, &[(0.08, 0.22), (0.92, 0.22), (0.92, 0.78), (0.08, 0.78)], st);
            painter.text(
                p(rect, 0.50, 0.50),
                egui::Align2::CENTER_CENTER,
                label,
                FontId::proportional((rect.width() * 0.34).max(5.0)),
                color,
            );
        }
        Icon::Print => {
            outline(painter, rect, &[(0.24, 0.14), (0.76, 0.14), (0.76, 0.38), (0.24, 0.38)], thin);
            outline(painter, rect, &[(0.12, 0.38), (0.88, 0.38), (0.88, 0.72), (0.12, 0.72)], st);
            outline(painter, rect, &[(0.24, 0.58), (0.76, 0.58), (0.76, 0.90), (0.24, 0.90)], st);
            dot(painter, rect, 0.76, 0.48, 0.045, color);
        }
        Icon::Page => {
            outline(painter, rect, &[(0.24, 0.12), (0.60, 0.12), (0.76, 0.28), (0.76, 0.88), (0.24, 0.88)], st);
            path(painter, rect, &[(0.60, 0.12), (0.60, 0.28), (0.76, 0.28)], thin);
            seg(painter, rect, (0.50, 0.46), (0.50, 0.72), st);
            seg(painter, rect, (0.37, 0.59), (0.63, 0.59), st);
        }
        Icon::Duplicate => {
            outline(painter, rect, &[(0.14, 0.24), (0.64, 0.24), (0.64, 0.84), (0.14, 0.84)], st);
            outline(painter, rect, &[(0.34, 0.12), (0.84, 0.12), (0.84, 0.70)], thin);
        }
        Icon::Delete => {
            seg(painter, rect, (0.18, 0.26), (0.82, 0.26), st);
            seg(painter, rect, (0.38, 0.16), (0.62, 0.16), st);
            path(painter, rect, &[(0.26, 0.26), (0.32, 0.86), (0.68, 0.86), (0.74, 0.26)], st);
            seg(painter, rect, (0.42, 0.38), (0.42, 0.74), thin);
            seg(painter, rect, (0.58, 0.38), (0.58, 0.74), thin);
        }
        Icon::Left => {
            path(painter, rect, &[(0.62, 0.22), (0.32, 0.50), (0.62, 0.78)], st);
        }
        Icon::Right => {
            path(painter, rect, &[(0.38, 0.22), (0.68, 0.50), (0.38, 0.78)], st);
        }
        Icon::Labels => {
            outline(painter, rect, &[(0.14, 0.34), (0.54, 0.14), (0.86, 0.46), (0.46, 0.76)], st);
            dot(painter, rect, 0.60, 0.34, 0.06, color);
        }
        Icon::Notes => {
            outline(painter, rect, &[(0.18, 0.14), (0.82, 0.14), (0.82, 0.66), (0.64, 0.86), (0.18, 0.86)], st);
            path(painter, rect, &[(0.64, 0.86), (0.64, 0.66), (0.82, 0.66)], thin);
            seg(painter, rect, (0.30, 0.36), (0.70, 0.36), thin);
            seg(painter, rect, (0.30, 0.50), (0.62, 0.50), thin);
        }
        Icon::TitleBlock => {
            outline(painter, rect, &[(0.12, 0.14), (0.88, 0.14), (0.88, 0.86), (0.12, 0.86)], st);
            path(painter, rect, &[(0.46, 0.86), (0.46, 0.62), (0.88, 0.62)], thin);
        }
        Icon::Theme => {
            circle(painter, rect, 0.50, 0.50, 0.34, st);
            let pts: Vec<Pos2> = (0..=12).map(|i| {
                let a = std::f32::consts::PI * (0.5 + i as f32 / 12.0);
                p(rect, 0.50 + 0.34 * a.cos(), 0.50 + 0.34 * a.sin())
            }).collect();
            painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        Icon::Settings => {
            circle(painter, rect, 0.50, 0.50, 0.18, st);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.0;
                let (s, c) = a.sin_cos();
                seg(painter, rect, (0.50 + 0.24 * c, 0.50 + 0.24 * s), (0.50 + 0.38 * c, 0.50 + 0.38 * s), st);
            }
        }
        Icon::About | Icon::Info => {
            circle(painter, rect, 0.50, 0.50, 0.36, st);
            dot(painter, rect, 0.50, 0.32, 0.055, color);
            seg(painter, rect, (0.50, 0.46), (0.50, 0.70), st);
        }
        Icon::Help => {
            circle(painter, rect, 0.50, 0.50, 0.36, st);
            path(painter, rect, &[(0.36, 0.40), (0.42, 0.28), (0.58, 0.28), (0.64, 0.40), (0.50, 0.52), (0.50, 0.62)], st);
            dot(painter, rect, 0.50, 0.74, 0.055, color);
        }
        Icon::Guide => {
            path(painter, rect, &[(0.12, 0.24), (0.48, 0.32), (0.48, 0.84), (0.12, 0.76), (0.12, 0.24)], st);
            path(painter, rect, &[(0.88, 0.24), (0.52, 0.32), (0.52, 0.84), (0.88, 0.76), (0.88, 0.24)], st);
        }
        Icon::Library => {
            for (x, y) in [(0.16, 0.16), (0.54, 0.16), (0.16, 0.54), (0.54, 0.54)] {
                outline(painter, rect, &[(x, y), (x + 0.28, y), (x + 0.28, y + 0.28), (x, y + 0.28)], thin);
            }
        }
        Icon::Copy => {
            outline(painter, rect, &[(0.30, 0.12), (0.80, 0.12), (0.80, 0.68), (0.30, 0.68)], st);
            outline(painter, rect, &[(0.18, 0.32), (0.66, 0.32), (0.66, 0.88), (0.18, 0.88)], thin);
        }
        Icon::Paste => {
            outline(painter, rect, &[(0.20, 0.20), (0.80, 0.20), (0.80, 0.88), (0.20, 0.88)], st);
            outline(painter, rect, &[(0.36, 0.12), (0.64, 0.12), (0.64, 0.28), (0.36, 0.28)], st);
        }
        Icon::Rotate => {
            circle(painter, rect, 0.50, 0.52, 0.28, st);
            path(painter, rect, &[(0.50, 0.24), (0.36, 0.24), (0.36, 0.38)], st);
            seg(painter, rect, (0.50, 0.24), (0.64, 0.24), st);
        }
        Icon::Quit => {
            outline(painter, rect, &[(0.16, 0.14), (0.56, 0.14), (0.56, 0.86), (0.16, 0.86)], st);
            seg(painter, rect, (0.48, 0.50), (0.88, 0.50), st);
            path(painter, rect, &[(0.74, 0.36), (0.88, 0.50), (0.74, 0.64)], st);
        }
        Icon::Project => {
            outline(painter, rect, &[(0.12, 0.28), (0.42, 0.28), (0.50, 0.36), (0.88, 0.36), (0.88, 0.82), (0.12, 0.82)], st);
            seg(painter, rect, (0.34, 0.52), (0.66, 0.52), thin);
            seg(painter, rect, (0.34, 0.66), (0.58, 0.66), thin);
        }
        Icon::Check => {
            path(painter, rect, &[(0.16, 0.52), (0.40, 0.76), (0.84, 0.24)], st);
        }
        Icon::Warning => {
            outline(painter, rect, &[(0.50, 0.12), (0.90, 0.84), (0.10, 0.84)], st);
            seg(painter, rect, (0.50, 0.36), (0.50, 0.62), st);
            dot(painter, rect, 0.50, 0.74, 0.055, color);
        }
        Icon::Error => {
            circle(painter, rect, 0.50, 0.50, 0.36, st);
            seg(painter, rect, (0.36, 0.36), (0.64, 0.64), st);
            seg(painter, rect, (0.64, 0.36), (0.36, 0.64), st);
        }
        Icon::Symbol => {
            circle(painter, rect, 0.50, 0.50, 0.30, st);
            seg(painter, rect, (0.18, 0.50), (0.82, 0.50), st);
        }
    }
}

/// Compact icon-only button with a textual tooltip (label + description).
pub fn icon_button(
    ui: &mut Ui,
    icon: Icon,
    label: &str,
    tip: &str,
    active: bool,
    enabled: bool,
    palette: &Palette,
) -> bool {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(vec2(28.0, 26.0), sense);
    let response = response.on_hover_text(tip);
    if enabled && (response.hovered() || response.is_pointer_button_down_on()) {
        let fill = if response.is_pointer_button_down_on() {
            palette.pressed
        } else if active {
            palette.accent_soft
        } else {
            palette.hover
        };
        ui.painter().rect_filled(rect, 4.0, fill);
    } else if active {
        ui.painter().rect_filled(rect, 4.0, palette.accent_soft);
    }
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.shrink(1.0),
            4.0,
            Stroke::new(1.0, palette.accent),
            StrokeKind::Inside,
        );
    }
    let ink = if !enabled {
        palette.faint
    } else if active {
        palette.accent
    } else {
        palette.text
    };
    let ir = Rect::from_center_size(rect.center(), vec2(18.0, 18.0));
    paint_icon(&ui.painter().with_clip_rect(rect), ir, icon, ink);
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, enabled, active, label));
    response.clicked() && enabled
}

/// A menu row with an icon, label, right-aligned shortcut and a tooltip with
/// the full description. Returns true when clicked.
pub fn menu_action(
    ui: &mut Ui,
    icon: Icon,
    label: &str,
    shortcut: &str,
    tip: &str,
    palette: &Palette,
) -> bool {
    let width = 286.0f32;
    let (rect, response) = ui.allocate_exact_size(vec2(width, 24.0), Sense::click());
    let response = response.on_hover_text(if shortcut.is_empty() {
        tip.to_string()
    } else {
        format!("{tip} ({shortcut})")
    });
    let hovered = response.hovered();
    if hovered {
        ui.painter().rect_filled(rect, 3.0, palette.hover);
    }
    let ink = if hovered { palette.accent } else { palette.text };
    let ir = Rect::from_center_size(pos2(rect.min.x + 15.0, rect.center().y), vec2(16.0, 16.0));
    paint_icon(&ui.painter().with_clip_rect(rect), ir, icon, ink);
    ui.painter().text(
        pos2(rect.min.x + 30.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        FontId::proportional(12.5),
        palette.text,
    );
    if !shortcut.is_empty() {
        ui.painter().text(
            pos2(rect.max.x - 8.0, rect.center().y),
            egui::Align2::RIGHT_CENTER,
            shortcut,
            FontId::proportional(11.0),
            palette.muted,
        );
    }
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    response.clicked()
}
