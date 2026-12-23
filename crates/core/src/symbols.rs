//! CEI-style symbol library for electrical schematics.
//!
//! Every symbol is drawn from a small set of vector primitives in local
//! millimetres (origin at the symbol centre, `y` down). The same primitives
//! feed the on-screen editor, SVG, PDF and DXF exports and the symbol palette.
//!
//! References: CEI 3-14, 3-15, 3-16, 3-18, 3-19, 3-20, 3-23 (segni grafici per
//! schemi e impianti), CEI 3-33 (schemi circuitali), CEI 64-8 (impianti
//! utilizzatori BT), CEI 0-21 (connessione attivi BT), CEI 0-16 (cabine MT/BT),
//! CEI 82-25 (fotovoltaico), IEC 60364-7-712 e IEC TS 62548.

use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

use crate::model::{DrawMode, Element, Pt};

// ---------------------------------------------------------------------------
// Vector primitives
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextAlign {
    Start,
    Center,
    End,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Prim {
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
    },
}

pub fn line(a: Pt, b: Pt) -> Prim {
    Prim::Path {
        pts: vec![a, b],
        closed: false,
        fill: false,
        dash: false,
    }
}

pub fn dashed(a: Pt, b: Pt) -> Prim {
    Prim::Path {
        pts: vec![a, b],
        closed: false,
        fill: false,
        dash: true,
    }
}

pub fn poly(pts: Vec<Pt>) -> Prim {
    Prim::Path {
        pts,
        closed: false,
        fill: false,
        dash: false,
    }
}

pub fn polygon(pts: Vec<Pt>) -> Prim {
    Prim::Path {
        pts,
        closed: true,
        fill: false,
        dash: false,
    }
}

pub fn filled_polygon(pts: Vec<Pt>) -> Prim {
    Prim::Path {
        pts,
        closed: true,
        fill: true,
        dash: false,
    }
}

pub fn rect(x0: f32, y0: f32, x1: f32, y1: f32) -> Prim {
    polygon(vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]])
}

pub fn fill_rect(x0: f32, y0: f32, x1: f32, y1: f32) -> Prim {
    filled_polygon(vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]])
}

pub fn circle(cx: f32, cy: f32, r: f32) -> Prim {
    Prim::Circle {
        c: [cx, cy],
        r,
        fill: false,
        dash: false,
    }
}

pub fn dot(cx: f32, cy: f32, r: f32) -> Prim {
    Prim::Circle {
        c: [cx, cy],
        r,
        fill: true,
        dash: false,
    }
}

pub fn arc(cx: f32, cy: f32, r: f32, from: f32, to: f32) -> Prim {
    Prim::Arc {
        c: [cx, cy],
        r,
        from,
        to,
        dash: false,
    }
}

pub fn text(x: f32, y: f32, s: &str, size: f32, align: TextAlign) -> Prim {
    Prim::Text {
        at: [x, y],
        text: s.to_string(),
        size,
        align,
    }
}

pub fn text_c(x: f32, y: f32, s: &str, size: f32) -> Prim {
    text(x, y, s, size, TextAlign::Center)
}

/// Sample an arc to points (degrees, y down, clockwise from +x).
pub fn arc_points(c: Pt, r: f32, from: f32, to: f32, steps: usize) -> Vec<Pt> {
    let steps = steps.max(2);
    let mut out = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let a = (from + (to - from) * t).to_radians();
        out.push([c[0] + r * a.cos(), c[1] + r * a.sin()]);
    }
    out
}

/// Approximate an ellipse as a closed polyline.
pub fn ellipse(cx: f32, cy: f32, rx: f32, ry: f32) -> Prim {
    let mut pts = Vec::with_capacity(32);
    for i in 0..32 {
        let a = (i as f32 / 32.0) * std::f32::consts::TAU;
        pts.push([cx + rx * a.cos(), cy + ry * a.sin()]);
    }
    Prim::Path {
        pts,
        closed: true,
        fill: false,
        dash: false,
    }
}

// ---------------------------------------------------------------------------
// Categories and symbol definitions
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Hash, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Category {
    Distribution,
    Protection,
    Photovoltaic,
    Loads,
    CivilControls,
    Installations,
    Safety,
    Automation,
    Connections,
}

impl Category {
    pub const ALL: [Category; 9] = [
        Category::Distribution,
        Category::Protection,
        Category::Photovoltaic,
        Category::Loads,
        Category::CivilControls,
        Category::Installations,
        Category::Safety,
        Category::Automation,
        Category::Connections,
    ];

    pub fn label_it(self) -> &'static str {
        match self {
            Category::Distribution => "Rete e distribuzione",
            Category::Protection => "Protezioni e interruttori",
            Category::Photovoltaic => "Fotovoltaico e accumulo",
            Category::Loads => "Utilizzatori e carichi",
            Category::CivilControls => "Comandi civili",
            Category::Installations => "Impianti e strutture",
            Category::Safety => "Rivelazione e sicurezza",
            Category::Automation => "Automazione industriale",
            Category::Connections => "Terra, connessioni e schema",
        }
    }
}

#[derive(Clone, Debug)]
pub struct PinDef {
    pub x: f32,
    pub y: f32,
    pub name: &'static str,
}

pub struct DrawCtx<'a> {
    pub w: f32,
    pub h: f32,
    pub mode: DrawMode,
    pub element: &'a Element,
}

pub type DrawFn = fn(&DrawCtx) -> Vec<Prim>;

pub struct SymbolDef {
    pub id: &'static str,
    pub name: &'static str,
    pub category: Category,
    pub cei: &'static str,
    pub keywords: &'static str,
    pub tag_prefix: &'static str,
    pub width: f32,
    pub height: f32,
    pub pins_single: Vec<PinDef>,
    pub pins_multi: Vec<PinDef>,
    pub draw: DrawFn,
}

impl SymbolDef {
    pub fn pins(&self, mode: DrawMode) -> &[PinDef] {
        match mode {
            DrawMode::SingleLine => &self.pins_single,
            DrawMode::MultiLine => &self.pins_multi,
        }
    }

    pub fn pin_index(&self, mode: DrawMode, name: &str) -> Option<usize> {
        self.pins(mode).iter().position(|p| p.name == name)
    }

    pub fn with_pins(mut self, single: Vec<PinDef>, multi: Vec<PinDef>) -> Self {
        self.pins_single = single;
        self.pins_multi = multi;
        self
    }

    pub fn with_custom_pins(self, p: Vec<PinDef>) -> Self {
        self.with_pins(p.clone(), p)
    }

    pub fn multi_poles(mut self, w: f32, h: f32, n: usize) -> Self {
        self.pins_multi = pole_top_bottom_pins(w, h, n);
        self
    }
}

fn pins(list: &[(&'static str, f32, f32)]) -> Vec<PinDef> {
    list.iter()
        .map(|(name, x, y)| PinDef {
            x: *x,
            y: *y,
            name,
        })
        .collect()
}

fn two_pins(h: f32) -> Vec<PinDef> {
    pins(&[("top", 0.0, -h * 0.5), ("bottom", 0.0, h * 0.5)])
}

const TOP_NAMES: [&str; 4] = ["T1", "T2", "T3", "T4"];
const BOT_NAMES: [&str; 4] = ["B1", "B2", "B3", "B4"];

fn pole_top_bottom_pins(w: f32, h: f32, n: usize) -> Vec<PinDef> {
    let mut out = Vec::new();
    for i in 0..n.min(4) {
        let x = -w * 0.5 + w * (i as f32 + 0.5) / n as f32;
        out.push(PinDef {
            x,
            y: -h * 0.5,
            name: TOP_NAMES[i],
        });
    }
    for i in 0..n.min(4) {
        let x = -w * 0.5 + w * (i as f32 + 0.5) / n as f32;
        out.push(PinDef {
            x,
            y: h * 0.5,
            name: BOT_NAMES[i],
        });
    }
    out
}

fn std(
    id: &'static str,
    name: &'static str,
    category: Category,
    cei: &'static str,
    keywords: &'static str,
    prefix: &'static str,
    w: f32,
    h: f32,
    draw: DrawFn,
) -> SymbolDef {
    SymbolDef {
        id,
        name,
        category,
        cei,
        keywords,
        tag_prefix: prefix,
        width: w,
        height: h,
        pins_single: two_pins(h),
        pins_multi: two_pins(h),
        draw,
    }
}

// ---------------------------------------------------------------------------
// Drawing helpers
// ---------------------------------------------------------------------------

fn lead_top(x: f32, h: f32, to_y: f32) -> Prim {
    line([x, -h * 0.5], [x, to_y])
}

fn lead_bottom(x: f32, h: f32, from_y: f32) -> Prim {
    line([x, from_y], [x, h * 0.5])
}

fn device_box(ctx: &DrawCtx, title: &str, subtitle: Option<&str>) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let x0 = -w * 0.5 + 2.0;
    let x1 = w * 0.5 - 2.0;
    let y0 = -h * 0.5 + 6.0;
    let y1 = h * 0.5 - 6.0;
    let mut out = vec![
        lead_top(0.0, h, y0),
        lead_bottom(0.0, h, y1),
        rect(x0, y0, x1, y1),
        text_c(0.0, if subtitle.is_some() { -1.6 } else { 0.0 }, title, (h * 0.16).clamp(1.9, 3.0)),
    ];
    if let Some(sub) = subtitle {
        out.push(text_c(0.0, 2.4, sub, (h * 0.11).clamp(1.5, 2.1)));
    }
    out
}

fn draw_source(ctx: &DrawCtx, label: &str, sub: Option<&str>) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let r = (w.min(h) * 0.30).clamp(5.5, 10.0);
    let cy = -2.0;
    let mut out = vec![
        circle(0.0, cy, r),
        lead_bottom(0.0, h, cy + r),
    ];
    // sine wave
    let mut sine = Vec::new();
    for i in 0..=16 {
        let t = i as f32 / 16.0;
        let x = -r * 0.55 + r * 1.1 * t;
        let y = cy - (t * std::f32::consts::TAU).sin() * r * 0.24;
        sine.push([x, y]);
    }
    out.push(poly(sine));
    if !label.is_empty() {
        out.push(text_c(0.0, cy + r * 0.48, label, 2.0));
    }
    if let Some(s) = sub {
        out.push(text_c(0.0, cy - r * 0.45, s, 1.7));
    }
    out
}

#[derive(Clone, Copy)]
struct BreakerCfg {
    auto: bool,
    rcd: bool,
    mccb: bool,
    acb: bool,
    dc: bool,
    contactor: bool,
    thermal: bool,
    magnetic: bool,
}

impl BreakerCfg {
    const MCB: Self = Self {
        auto: true,
        rcd: false,
        mccb: false,
        acb: false,
        dc: false,
        contactor: false,
        thermal: true,
        magnetic: true,
    };
    const RCBO: Self = Self {
        rcd: true,
        ..Self::MCB
    };
    const RCD: Self = Self {
        auto: false,
        rcd: true,
        thermal: false,
        magnetic: false,
        ..Self::MCB
    };
    const MCCB: Self = Self {
        mccb: true,
        ..Self::MCB
    };
    const ACB: Self = Self {
        acb: true,
        ..Self::MCB
    };
    const DC: Self = Self {
        dc: true,
        ..Self::MCB
    };
    const MOTOR: Self = Self {
        mccb: true,
        ..Self::MCB
    };
    const CONTACTOR: Self = Self {
        auto: false,
        contactor: true,
        thermal: false,
        magnetic: false,
        ..Self::MCB
    };
    const MAGNETIC: Self = Self {
        auto: false,
        thermal: false,
        magnetic: true,
        ..Self::MCB
    };
    const THERMAL: Self = Self {
        auto: false,
        thermal: true,
        magnetic: false,
        ..Self::MCB
    };
    const MAGNETIC_RCD: Self = Self {
        auto: false,
        rcd: true,
        thermal: false,
        magnetic: true,
        ..Self::MCB
    };
}

fn draw_black_diamond(out: &mut Vec<Prim>, cx: f32, cy: f32, half: f32) {
    out.push(filled_polygon(vec![
        [cx, cy - half],
        [cx + half, cy],
        [cx, cy + half],
        [cx - half, cy],
    ]));
}

fn draw_pole_ticks(out: &mut Vec<Prim>, poles: usize, h: f32) {
    for i in 0..poles.min(4) {
        let y = -h * 0.5 + 1.6 + i as f32 * 1.55;
        out.push(line([-1.8, y + 1.0], [1.8, y - 1.0]));
    }
}

fn draw_thermal_path(out: &mut Vec<Prim>, x: f32, top: f32, bottom: f32, step_w: f32) {
    let hh = (bottom - top).max(1.0);
    let y1 = top + hh * 0.22;
    let y2 = top + hh * 0.72;
    out.push(line([x, top], [x, y1]));
    out.push(line([x, y1], [x + step_w, y1]));
    out.push(line([x + step_w, y1], [x + step_w, y2]));
    out.push(line([x + step_w, y2], [x, y2]));
    out.push(line([x, y2], [x, bottom]));
}

fn draw_magnetic_path(out: &mut Vec<Prim>, x: f32, top: f32, bottom: f32) {
    let mid = (top + bottom) * 0.5;
    let r = ((bottom - top) * 0.42).clamp(1.4, 2.6);
    out.push(line([x, top], [x, mid - r]));
    out.push(arc(x, mid, r, -90.0, 90.0));
    out.push(line([x, mid + r], [x, bottom]));
}

/// Circuit breakers, residual current devices, contactors and motor starters.
///
/// In unifilare a single device is drawn with the standard CEI / EN 60617
/// arrangement: switch contact with the cross on the fixed contact, the
/// oblique blade with the filled actuator square, and the release block
/// (thermal bimetallic step, magnetic coil bump, `IΔ` for residual current).
/// In multifilare every pole is drawn separately and shares the same boxed
/// release block.
fn draw_breaker(ctx: &DrawCtx, poles: usize, cfg: BreakerCfg) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let multi = ctx.mode == DrawMode::MultiLine;
    let xs: Vec<f32> = if multi {
        (0..poles)
            .map(|i| -w * 0.5 + w * (i as f32 + 0.5) / poles as f32)
            .collect()
    } else {
        vec![0.0]
    };
    let mut out = Vec::new();

    if cfg.contactor {
        // Contactor: contact with the open actuator arc, no trip marks.
        let top_y = -h * 0.5;
        let top_c = top_y + 8.0;
        let bot_c = h * 0.5 - 8.5;
        let blade_dx = (w * 0.30).clamp(3.4, 4.8);
        for &x in &xs {
            out.push(lead_top(x, h, top_c));
            out.push(dot(x, top_c, 0.8));
            out.push(line([x, top_c], [x + blade_dx, bot_c - 0.6]));
            out.push(dot(x, bot_c, 0.8));
            out.push(lead_bottom(x, h, bot_c));
            out.push(arc(x, top_c, 2.3, 20.0, 160.0));
        }
        if !multi && poles > 1 {
            draw_pole_ticks(&mut out, poles, h);
        }
        if multi {
            let y = top_c + (bot_c - top_c) * 0.55;
            out.push(dashed([xs[0], y], [xs[xs.len() - 1], y]));
        }
        return out;
    }

    let top_y = -h * 0.5;
    let contact_y = top_y + 6.6;
    let blade_end_y = contact_y + 9.0;
    let box_top = blade_end_y + 0.7;
    let box_bottom = h * 0.5 - 1.1;
    let cells: usize = if cfg.rcd && !cfg.auto {
        2
    } else {
        ((cfg.thermal as usize) + (cfg.magnetic as usize) + (cfg.rcd as usize)).max(1)
    };
    let box_left = if multi {
        (xs[0] - 4.2).max(-w * 0.5 + 1.2)
    } else {
        -4.4
    };
    let box_right = if multi {
        (xs[xs.len() - 1] + 4.2).min(w * 0.5 - 1.2)
    } else {
        4.4
    };
    let cell_h = (box_bottom - box_top) / cells as f32;

    // Switch contact, X mark and blade with filled square, one per pole.
    for &x in &xs {
        out.push(lead_top(x, h, contact_y));
        let s = 1.8;
        out.push(line([x - s, contact_y - s], [x + s, contact_y + s]));
        out.push(line([x - s, contact_y + s], [x + s, contact_y - s]));
        out.push(line([x - 3.6, contact_y + 4.8], [x, blade_end_y]));
        draw_black_diamond(&mut out, x - 3.1, contact_y + 4.1, 2.35);
        out.push(line([x, blade_end_y], [x, box_top]));
    }

    // Box of the release block.
    out.push(rect(box_left, box_top, box_right, box_bottom));
    if cfg.mccb || cfg.acb {
        out.push(rect(
            box_left - 0.9,
            box_top - 0.9,
            box_right + 0.9,
            box_bottom + 0.9,
        ));
    }
    for i in 1..cells {
        let y = box_top + cell_h * i as f32;
        out.push(line([box_left, y], [box_right, y]));
    }

    if cfg.rcd && !cfg.auto {
        // Residual current device only: toroidal transformer cell + Id cell.
        let mid_top = box_top + cell_h * 0.5;
        let rx = ((box_right - box_left) * 0.36).max(3.2);
        let ry = (cell_h * 0.34).max(1.8);
        out.push(ellipse(0.0, mid_top, rx, ry));
        for &x in &xs {
            out.push(line([x, box_top], [x, mid_top - ry]));
            out.push(line([x, mid_top + ry], [x, box_top + cell_h]));
        }
        out.push(line([xs[0], box_top + cell_h], [xs[0], box_top + cell_h * 1.25]));
        out.push(line([xs[xs.len() - 1], box_top + cell_h], [xs[xs.len() - 1], box_top + cell_h * 1.25]));
        out.push(text_c(
            0.0,
            box_top + cell_h * 1.58,
            "Id",
            (cell_h * 0.50).clamp(1.7, 2.5),
        ));
    } else {
        let mut cell = 0usize;
        if cfg.thermal {
            let y0 = box_top + cell_h * cell as f32;
            for &x in &xs {
                draw_thermal_path(&mut out, x, y0, y0 + cell_h, 2.3);
            }
            cell += 1;
        }
        if cfg.magnetic {
            let y0 = box_top + cell_h * cell as f32;
            for &x in &xs {
                draw_magnetic_path(&mut out, x, y0, y0 + cell_h);
            }
            cell += 1;
        }
        if cfg.rcd {
            let y0 = box_top + cell_h * cell as f32;
            out.push(line([xs[0], y0], [xs[0], y0 + cell_h * 0.30]));
            out.push(line(
                [xs[xs.len() - 1], y0],
                [xs[xs.len() - 1], y0 + cell_h * 0.30],
            ));
            out.push(text_c(
                0.0,
                y0 + cell_h * 0.60,
                "Id",
                (cell_h * 0.52).clamp(1.7, 2.5),
            ));
            cell += 1;
        }
        let _ = cell;
    }

    // Bottom leads from the release box to the bottom pins.
    for &x in &xs {
        out.push(line([x, box_bottom], [x, h * 0.5]));
    }

    if !multi && poles > 1 {
        draw_pole_ticks(&mut out, poles, h);
    }
    if cfg.dc {
        out.push(text(
            (box_right + 1.6).min(w * 0.5 - 0.6),
            contact_y + 3.0,
            "+",
            2.1,
            TextAlign::Start,
        ));
        out.push(text(
            (box_left - 1.6).max(-w * 0.5 + 0.6),
            box_bottom - 2.4,
            "−",
            2.1,
            TextAlign::End,
        ));
    }
    out
}

fn draw_fuse(ctx: &DrawCtx, poles: usize, nh: bool, pv: bool) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let multi = ctx.mode == DrawMode::MultiLine;
    let xs: Vec<f32> = if multi {
        (0..poles)
            .map(|i| -w * 0.5 + w * (i as f32 + 0.5) / poles as f32)
            .collect()
    } else {
        vec![0.0]
    };
    let mut out = Vec::new();
    let fw = if multi {
        (w / poles as f32 * 0.42).clamp(2.0, 4.5)
    } else {
        3.6
    };
    let fh = if nh { 8.5 } else { 7.5 };
    for &x in &xs {
        out.push(line([x, -h * 0.5], [x, -fh]));
        out.push(rect(x - fw, -fh, x + fw, fh));
        out.push(line([x, -fh], [x, fh]));
        out.push(line([x, fh], [x, h * 0.5]));
        if nh {
            out.push(rect(x - fw - 1.0, -fh - 0.8, x + fw + 1.0, fh + 0.8));
        }
    }
    if !multi && poles > 1 {
        for i in 0..poles.min(4) {
            let y = -h * 0.5 + 2.2 + i as f32 * 1.7;
            out.push(line([-1.8, y + 1.0], [1.8, y - 1.0]));
        }
    }
    if pv {
        out.push(text_c(0.0, -fh - 2.2, "gPV", 1.7));
    }
    out
}

fn draw_isolator(ctx: &DrawCtx, poles: usize, under_load: bool, emergency: bool) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let multi = ctx.mode == DrawMode::MultiLine;
    let xs: Vec<f32> = if multi {
        (0..poles)
            .map(|i| -w * 0.5 + w * (i as f32 + 0.5) / poles as f32)
            .collect()
    } else {
        vec![0.0]
    };
    let mut out = Vec::new();
    let bar_y = -h * 0.5 + 7.2;
    let blade_end = bar_y + 8.4;
    for &x in &xs {
        out.push(line([x, -h * 0.5], [x, bar_y]));
        // fixed contact bar (T)
        out.push(line([x - 3.0, bar_y], [x + 3.0, bar_y]));
        // oblique moving blade, open in the rest position
        out.push(line([x - 3.2, bar_y + 4.4], [x, blade_end]));
        out.push(line([x, blade_end], [x, h * 0.5]));
        if under_load {
            // arc interruption mark
            out.push(arc(x, bar_y + 0.8, 2.4, 20.0, 160.0));
        }
        if emergency {
            out.push(fill_rect(x - 3.0, -h * 0.5 + 1.4, x + 3.0, -h * 0.5 + 2.8));
        }
    }
    if !multi && poles > 1 {
        draw_pole_ticks(&mut out, poles, h);
    }
    out
}

fn draw_fused_switch(ctx: &DrawCtx, poles: usize) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let multi = ctx.mode == DrawMode::MultiLine;
    let xs: Vec<f32> = if multi {
        (0..poles)
            .map(|i| -w * 0.5 + w * (i as f32 + 0.5) / poles as f32)
            .collect()
    } else {
        vec![0.0]
    };
    let mut out = Vec::new();
    let bar_y = -h * 0.5 + 5.5;
    let blade_end = bar_y + 7.4;
    let fuse_top = blade_end + 0.6;
    let fuse_bot = (fuse_top + 9.0).min(h * 0.5 - 3.0);
    let fw = if multi {
        (w / poles as f32 * 0.34).clamp(1.8, 3.4)
    } else {
        3.0
    };
    for &x in &xs {
        out.push(line([x, -h * 0.5], [x, bar_y]));
        out.push(line([x - 2.8, bar_y], [x + 2.8, bar_y]));
        out.push(line([x - 3.0, bar_y + 4.0], [x, blade_end]));
        out.push(line([x, blade_end], [x, fuse_top]));
        out.push(rect(x - fw, fuse_top, x + fw, fuse_bot));
        out.push(line([x, fuse_top], [x, fuse_bot]));
        out.push(line([x, fuse_bot], [x, h * 0.5]));
    }
    if !multi && poles > 1 {
        draw_pole_ticks(&mut out, poles, h);
    }
    out
}

fn draw_thermal_relay(ctx: &DrawCtx, poles: usize) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let multi = ctx.mode == DrawMode::MultiLine;
    let xs: Vec<f32> = if multi {
        (0..poles)
            .map(|i| -w * 0.5 + w * (i as f32 + 0.5) / poles as f32)
            .collect()
    } else {
        vec![0.0]
    };
    let mut out = Vec::new();
    let box_top = -h * 0.5 + 4.2;
    let box_bottom = h * 0.5 - 4.2;
    let box_left = if multi {
        (xs[0] - 4.0).max(-w * 0.5 + 1.0)
    } else {
        -5.0
    };
    let box_right = if multi {
        (xs[xs.len() - 1] + 4.0).min(w * 0.5 - 1.0)
    } else {
        5.0
    };
    out.push(rect(box_left, box_top, box_right, box_bottom));
    let step = if multi { 2.2 } else { 2.4 };
    for &x in &xs {
        out.push(line([x, -h * 0.5], [x, box_top]));
        draw_thermal_path(&mut out, x, box_top, box_bottom, step);
        out.push(line([x, box_bottom], [x, h * 0.5]));
    }
    if !multi && poles > 1 {
        draw_pole_ticks(&mut out, poles, h);
    }
    out
}

fn draw_spd(ctx: &DrawCtx, label: &str) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    // CEI / EN 60617 surge protective device: rectangle with a downward
    // oblique arrow. The bottom terminal is the PE/earth connection.
    let bw = (w * 0.34).clamp(4.6, 7.2);
    let bh = (h * 0.44).clamp(11.0, 17.0);
    let cy = -0.4;
    let top = cy - bh * 0.5;
    let bot = cy + bh * 0.5;
    let mut out = vec![
        line([0.0, -h * 0.5], [0.0, top]),
        rect(-bw, top, bw, bot),
        line([0.0, bot], [0.0, h * 0.5]),
    ];
    // Oblique arrow pointing down-left inside the rectangle.
    let ax0 = bw * 0.52;
    let ay0 = top + bh * 0.18;
    let ax1 = -bw * 0.46;
    let ay1 = bot - bh * 0.18;
    out.push(line([ax0, ay0], [ax1, ay1]));
    let dx = ax1 - ax0;
    let dy = ay1 - ay0;
    let len = (dx * dx + dy * dy).sqrt().max(0.1);
    let ux = dx / len;
    let uy = dy / len;
    let head = (bw * 0.62).clamp(2.0, 3.0);
    // arrowhead barbs rotated from the direction
    let (nx, ny) = (-uy, ux);
    out.push(line(
        [ax1 - ux * head + nx * head * 0.55, ay1 - uy * head + ny * head * 0.55],
        [ax1, ay1],
    ));
    out.push(line(
        [ax1 - ux * head - nx * head * 0.55, ay1 - uy * head - ny * head * 0.55],
        [ax1, ay1],
    ));
    // second inner bar at the bottom (varistor / discharge path)
    out.push(line(
        [-bw * 0.35, bot - bh * 0.10],
        [bw * 0.35, bot - bh * 0.10],
    ));
    if !label.is_empty() {
        out.push(text_c(0.0, bot + 2.2, label, 1.55));
    }
    out
}

fn draw_spd_with_fuse(ctx: &DrawCtx, label: &str) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let bw = (w * 0.30).clamp(4.0, 6.2);
    let top = -h * 0.5;
    let fuse_top = top + 2.4;
    let fuse_bottom = fuse_top + 6.4;
    let box_top = fuse_bottom + 0.8;
    let box_bottom = (h * 0.5 - 12.0).max(box_top + 8.0);
    let mut out = vec![
        line([0.0, top], [0.0, fuse_top]),
        rect(-2.2, fuse_top, 2.2, fuse_bottom),
        line([0.0, fuse_top], [0.0, fuse_bottom]),
        line([0.0, fuse_bottom], [0.0, box_top]),
        rect(-bw, box_top, bw, box_bottom),
        line([0.0, box_bottom], [0.0, h * 0.5]),
    ];
    let ax0 = bw * 0.52;
    let ay0 = box_top + (box_bottom - box_top) * 0.18;
    let ax1 = -bw * 0.46;
    let ay1 = box_bottom - (box_bottom - box_top) * 0.18;
    out.push(line([ax0, ay0], [ax1, ay1]));
    let dx = ax1 - ax0;
    let dy = ay1 - ay0;
    let len = (dx * dx + dy * dy).sqrt().max(0.1);
    let (ux, uy) = (dx / len, dy / len);
    let (nx, ny) = (-uy, ux);
    let head = (bw * 0.62).clamp(1.8, 2.8);
    out.push(line(
        [ax1 - ux * head + nx * head * 0.55, ay1 - uy * head + ny * head * 0.55],
        [ax1, ay1],
    ));
    out.push(line(
        [ax1 - ux * head - nx * head * 0.55, ay1 - uy * head - ny * head * 0.55],
        [ax1, ay1],
    ));
    out.push(text_c(0.0, box_bottom + 2.2, "SPD", 1.55));
    let _ = label;
    out
}

fn draw_earth_symbol(ctx: &DrawCtx) -> Vec<Prim> {
    let h = ctx.h;
    vec![
        line([0.0, -h * 0.5], [0.0, 2.0]),
        line([-5.0, 2.0], [5.0, 2.0]),
        line([-3.4, 4.2], [3.4, 4.2]),
        line([-1.8, 6.4], [1.8, 6.4]),
        line([0.0, 6.4], [0.0, h * 0.5]),
    ]
}

fn draw_earth_bar(ctx: &DrawCtx, equipotential: bool) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let mut out = vec![
        fill_rect(-w * 0.42, -1.6, w * 0.42, 1.6),
        line([0.0, -h * 0.5], [0.0, -1.6]),
    ];
    for i in 0..5 {
        let x = -w * 0.32 + i as f32 * (w * 0.64 / 4.0);
        out.push(dot(x, -4.0, 1.0));
        out.push(line([x, -3.0], [x, -1.6]));
    }
    if equipotential {
        out.push(rect(-w * 0.48, -7.5, w * 0.48, 4.2));
        out.push(text_c(0.0, 3.0, "EQ", 1.7));
    }
    out.push(line([-4.0, 1.6], [-4.0, 5.0]));
    out.push(line([-6.0, 5.0], [-2.0, 5.0]));
    out.push(line([-5.3, 6.4], [-2.7, 6.4]));
    out.push(line([-4.6, 7.8], [-3.4, 7.8]));
    let _ = h;
    out
}

fn draw_transformer(ctx: &DrawCtx, kind: &str) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let r = (w.min(h) * 0.24).clamp(4.2, 7.2);
    let mut out = Vec::new();
    match kind {
        "tv_ta" => {
            out.push(line([0.0, -h * 0.5], [0.0, -r - 2.5]));
            out.push(circle(0.0, 0.0, r + 1.8));
            out.push(circle(0.0, 0.0, r));
            out.push(text_c(0.0, 0.0, kind, 1.8));
            out.push(line([0.0, r + 1.8], [0.0, h * 0.5]));
        }
        "ta" => {
            out.push(line([0.0, -h * 0.5], [0.0, h * 0.5]));
            out.push(ellipse(0.0, 0.0, w * 0.32, r + 1.6));
            out.push(text_c(w * 0.48, -3.0, "TA", 1.9));
        }
        "three" => {
            out.push(line([0.0, -h * 0.5], [0.0, -r * 1.2]));
            out.push(circle(-r * 0.45, -r * 0.25, r * 0.75));
            out.push(circle(r * 0.45, -r * 0.25, r * 0.75));
            out.push(circle(0.0, -r * 0.25, r * 0.75));
            out.push(line([0.0, r * 0.5], [0.0, h * 0.5]));
        }
        _ => {
            out.push(line([0.0, -h * 0.5], [0.0, -r * 0.9]));
            out.push(circle(0.0, -r * 0.9 + r * 0.55, r * 0.72));
            out.push(circle(0.0, r * 0.9 - r * 0.55, r * 0.72));
            out.push(line([0.0, r * 0.9], [0.0, h * 0.5]));
            // polarity dots
            out.push(dot(-r * 0.7, -r * 0.6, 0.9));
            out.push(dot(r * 0.7, r * 0.6, 0.9));
            if kind == "isolation" {
                out.push(dashed([-w * 0.36, 0.0], [w * 0.36, 0.0]));
            }
            if kind == "mt_bt" {
                out.push(text_c(w * 0.5, 0.0, "DYn11", 1.65));
            }
        }
    }
    out
}

fn draw_busbar(ctx: &DrawCtx, kind: &str) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let mut out = Vec::new();
    match kind {
        "mt" => {
            for i in 0..3 {
                let y = -2.4 + i as f32 * 2.4;
                out.push(line([-w * 0.5, y], [w * 0.5, y]));
            }
            out.push(text(-w * 0.5 + 1.0, 5.0, "MT", 1.8, TextAlign::Start));
        }
        "dc" => {
            out.push(fill_rect(-w * 0.5, -1.5, w * 0.5, 1.5));
            out.push(text(-w * 0.5 + 1.5, -4.0, "+", 2.4, TextAlign::Start));
            out.push(text(-w * 0.5 + 1.5, 5.5, "−", 2.4, TextAlign::Start));
        }
        _ => {
            out.push(fill_rect(-w * 0.5, -1.6, w * 0.5, 1.6));
            out.push(text(-w * 0.5 + 1.0, -4.2, "SB", 1.85, TextAlign::Start));
        }
    }
    let _ = h;
    out
}

fn draw_pole_switch(
    ctx: &DrawCtx,
    poles: usize,
    push: bool,
    nc: bool,
    contactor: bool,
) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let multi = ctx.mode == DrawMode::MultiLine;
    let xs: Vec<f32> = if multi {
        (0..poles)
            .map(|i| -w * 0.5 + w * (i as f32 + 0.5) / poles as f32)
            .collect()
    } else {
        vec![0.0]
    };
    let mut out = Vec::new();
    let top_c = -h * 0.5 + 7.0;
    let bot_c = h * 0.5 - 7.5;
    let blade_dx = (w * 0.30).clamp(3.4, 4.8);
    for &x in &xs {
        out.push(lead_top(x, h, top_c));
        out.push(dot(x, top_c, 0.85));
        if nc {
            out.push(line([x, top_c], [x, bot_c]));
        } else {
            out.push(line([x, top_c], [x + blade_dx, bot_c - 0.7]));
        }
        out.push(dot(x, bot_c, 0.85));
        out.push(lead_bottom(x, h, bot_c));
        if push {
            // push-button actuator
            let y = top_c - 2.8;
            out.push(line([x - 2.2, y], [x + 2.2, y]));
            out.push(dashed([x, y], [x, top_c - 0.5]));
        }
        if nc && push {
            out.push(line([x + 2.4, bot_c - 2.0], [x + 2.4, bot_c + 0.6]));
        }
        if contactor {
            out.push(arc(x, top_c, 2.2, 20.0, 160.0));
        }
    }
    if !multi && poles > 1 {
        for i in 0..poles.min(4) {
            let y = -h * 0.5 + 2.0 + i as f32 * 1.6;
            out.push(line([-1.7, y + 1.0], [1.7, y - 1.0]));
        }
    }
    if contactor && multi {
        let y = top_c + (bot_c - top_c) * 0.55;
        out.push(dashed([xs[0], y], [xs[xs.len() - 1], y]));
    }
    out
}

fn draw_deviatore(ctx: &DrawCtx) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let top_c = -h * 0.5 + 7.0;
    let bot_c = h * 0.5 - 5.0;
    let lx = -w * 0.24;
    let rx = w * 0.24;
    vec![
        lead_top(0.0, h, top_c),
        dot(0.0, top_c, 0.9),
        line([0.0, top_c], [rx, bot_c - 0.6]),
        dot(lx, bot_c, 0.85),
        dot(rx, bot_c, 0.85),
        line([lx, bot_c], [lx, h * 0.5]),
        line([rx, bot_c], [rx, h * 0.5]),
    ]
}

fn draw_invertitore(ctx: &DrawCtx) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let x = w * 0.23;
    let top_c = -h * 0.5 + 6.5;
    let bot_c = h * 0.5 - 6.0;
    vec![
        line([-x, -h * 0.5], [-x, top_c]),
        line([x, -h * 0.5], [x, top_c]),
        dot(-x, top_c, 0.85),
        dot(x, top_c, 0.85),
        line([-x, top_c], [x, bot_c - 0.6]),
        line([x, top_c], [-x, bot_c - 0.6]),
        dot(-x, bot_c, 0.85),
        dot(x, bot_c, 0.85),
        line([-x, bot_c], [-x, h * 0.5]),
        line([x, bot_c], [x, h * 0.5]),
        dashed([-x + 0.9, (top_c + bot_c) * 0.5], [x - 0.9, (top_c + bot_c) * 0.5]),
    ]
}

fn draw_contact(ctx: &DrawCtx, nc: bool) -> Vec<Prim> {
    let h = ctx.h;
    let top_c = -4.0;
    let bot_c = 4.0;
    let mut out = vec![
        lead_top(0.0, h, top_c),
        dot(0.0, top_c, 0.9),
        dot(0.0, bot_c, 0.9),
        lead_bottom(0.0, h, bot_c),
    ];
    if nc {
        out.push(line([0.0, top_c], [0.0, bot_c]));
        out.push(line([0.0, 0.0], [3.0, 0.0]));
        out.push(text(4.0, 0.0, "NC", 1.5, TextAlign::Start));
    } else {
        out.push(line([0.0, top_c], [4.4, bot_c - 0.7]));
        out.push(text(-4.2, 0.0, "NO", 1.5, TextAlign::End));
    }
    out
}

fn draw_changeover(ctx: &DrawCtx) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let top_c = -h * 0.5 + 7.0;
    let bot_c = h * 0.5 - 6.0;
    let lx = -w * 0.24;
    let rx = w * 0.24;
    vec![
        lead_top(0.0, h, top_c),
        dot(0.0, top_c, 0.9),
        line([0.0, top_c], [rx, bot_c - 0.6]),
        dot(lx, bot_c, 0.85),
        dot(rx, bot_c, 0.85),
        line([lx, bot_c], [lx, h * 0.5]),
        line([rx, bot_c], [rx, h * 0.5]),
    ]
}

fn draw_coil(ctx: &DrawCtx, label: &str) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let bw = (w * 0.32).clamp(4.8, 7.5);
    let bh = h * 0.24;
    let mut out = vec![
        line([0.0, -h * 0.5], [0.0, -bh]),
        rect(-bw, -bh, bw, bh),
        line([0.0, bh], [0.0, h * 0.5]),
    ];
    if !label.is_empty() {
        out.push(text_c(0.0, bh + 2.6, label, 1.8));
    }
    out
}

fn draw_socket(ctx: &DrawCtx, label: &str, industrial: bool) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let r = (w * 0.24).clamp(4.0, 6.0);
    let cy = -1.0;
    let mut out = vec![
        lead_top(0.0, h, cy - r),
        arc(0.0, cy, r, 180.0, 360.0),
        line([-r, cy], [-r, cy + 2.6]),
        line([r, cy], [r, cy + 2.6]),
        line([-r, cy + 2.6], [r, cy + 2.6]),
        line([0.0, cy + 2.6], [0.0, h * 0.5]),
        line([-r * 0.42, cy - r * 0.35], [-r * 0.42, cy + 0.4]),
        line([r * 0.42, cy - r * 0.35], [r * 0.42, cy + 0.4]),
    ];
    if industrial {
        out.push(line([-r * 0.8, cy + 4.2], [r * 0.8, cy + 4.2]));
        out.push(line([0.0, cy + 2.6], [0.0, cy + 4.2]));
    }
    out.push(text_c(0.0, h * 0.5 - 3.0, label, 1.8));
    out
}

fn draw_lamp(ctx: &DrawCtx, style: &str) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let r = (w.min(h) * 0.25).clamp(4.5, 7.0);
    let mut out = Vec::new();
    match style {
        "wall" => {
            out.push(line([0.0, -h * 0.5], [0.0, 0.0]));
            out.push(arc(0.0, 0.0, r, 0.0, 180.0));
            out.push(line([-r, 0.0], [r, 0.0]));
            out.push(line([-r * 0.7, -r * 0.7], [r * 0.7, r * 0.7]));
            out.push(line([-r * 0.7, r * 0.7], [r * 0.7, -r * 0.7]));
            out.push(line([0.0, 0.0], [0.0, h * 0.5]));
        }
        "panel" => {
            out.push(line([0.0, -h * 0.5], [0.0, -6.0]));
            out.push(rect(-w * 0.36, -6.0, w * 0.36, 3.0));
            for i in 0..3 {
                let x = -w * 0.2 + i as f32 * w * 0.2;
                out.push(line([x, -5.0], [x, 2.0]));
            }
            for i in 0..3 {
                out.push(line([-4.0 + i as f32 * 4.0, 4.2], [-5.2 + i as f32 * 4.0, 7.4]));
            }
            out.push(line([0.0, 3.0], [0.0, h * 0.5]));
        }
        "faro" => {
            out.push(line([0.0, -h * 0.5], [0.0, -5.0]));
            out.push(polygon(vec![[-5.5, -5.0], [5.5, -5.0], [3.5, 5.0], [-3.5, 5.0]]));
            out.push(line([-4.0, 7.0], [-7.0, 9.5]));
            out.push(line([0.0, 7.0], [0.0, 10.5]));
            out.push(line([4.0, 7.0], [7.0, 9.5]));
            out.push(line([0.0, 5.0], [0.0, h * 0.5]));
        }
        "strip" => {
            out.push(line([0.0, -h * 0.5], [0.0, -4.0]));
            out.push(rect(-w * 0.42, -4.0, w * 0.42, 4.0));
            for i in 0..4 {
                let x = -w * 0.34 + i as f32 * w * 0.22;
                out.push(line([x, -3.0], [x, 3.0]));
                out.push(line([x, -3.0], [x + 1.2, 3.0]));
            }
            out.push(line([0.0, 4.0], [0.0, h * 0.5]));
        }
        "emergency" => {
            out.push(line([0.0, -h * 0.5], [0.0, -r]));
            out.push(circle(0.0, 0.0, r));
            out.push(line([-r * 0.7, -r * 0.7], [r * 0.7, r * 0.7]));
            out.push(line([-r * 0.7, r * 0.7], [r * 0.7, -r * 0.7]));
            out.push(text_c(0.0, r + 2.6, "E", 2.0));
            out.push(line([0.0, r], [0.0, h * 0.5]));
        }
        "exit" => {
            out.push(line([0.0, -h * 0.5], [0.0, -5.5]));
            out.push(rect(-w * 0.44, -5.5, w * 0.44, 5.5));
            out.push(line([-4.8, 0.0], [4.8, 0.0]));
            out.push(line([2.2, -2.2], [4.8, 0.0]));
            out.push(line([2.2, 2.2], [4.8, 0.0]));
            out.push(text_c(0.0, 3.6, "EXIT", 1.5));
            out.push(line([0.0, 5.5], [0.0, h * 0.5]));
        }
        _ => {
            out.push(line([0.0, -h * 0.5], [0.0, -r]));
            out.push(circle(0.0, 0.0, r));
            out.push(line([-r * 0.72, -r * 0.72], [r * 0.72, r * 0.72]));
            out.push(line([-r * 0.72, r * 0.72], [r * 0.72, -r * 0.72]));
            out.push(line([0.0, r], [0.0, h * 0.5]));
        }
    }
    out
}

fn draw_motor(ctx: &DrawCtx, style: &str) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let r = (w.min(h) * 0.27).clamp(5.5, 8.0);
    let mut out = vec![
        line([0.0, -h * 0.5], [0.0, -r]),
        circle(0.0, 0.0, r),
        line([0.0, r], [0.0, h * 0.5]),
    ];
    match style {
        "pump" => {
            out.push(polygon(vec![[-r * 0.4, -r * 0.2], [r * 0.5, -r * 0.1], [r * 0.5, r * 0.3], [-r * 0.4, r * 0.4]]));
            out.push(circle(-r * 0.6, 0.0, 1.4));
        }
        "fan" => {
            for i in 0..3 {
                let a = (i as f32 * 120.0).to_radians();
                let (s, c) = a.sin_cos();
                out.push(line([0.0, 0.0], [r * 0.55 * c, r * 0.55 * s]));
                out.push(circle(r * 0.55 * c, r * 0.55 * s, r * 0.18));
            }
        }
        "compressor" => {
            out.push(text_c(0.0, 0.0, "C", 2.6));
            out.push(line([-r * 0.5, r * 0.5], [r * 0.5, r * 0.5]));
        }
        "fancoil" => {
            out.push(text_c(0.0, 0.0, "FC", 2.2));
        }
        "single" => {
            out.push(text_c(0.0, -1.5, "M", 2.5));
            out.push(text_c(0.0, 2.2, "1~", 2.0));
        }
        "brake" => {
            out.push(text_c(0.0, -1.0, "M", 2.4));
            out.push(text_c(0.0, 2.6, "3~", 1.9));
            out.push(line([-r * 1.1, -r * 0.7], [-r * 0.8, -r * 0.4]));
            out.push(line([-r * 1.1, r * 0.7], [-r * 0.8, r * 0.4]));
        }
        _ => {
            out.push(text_c(0.0, -1.4, "M", 2.5));
            out.push(text_c(0.0, 2.3, "3~", 2.0));
        }
    }
    out
}

fn draw_pv_panel(ctx: &DrawCtx, string: bool) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let x0 = -w * 0.4;
    let x1 = w * 0.4;
    let y0 = -h * 0.30;
    let y1 = h * 0.28;
    let mut out = vec![
        line([-3.0, y1], [-3.0, h * 0.5]),
        line([3.0, y1], [3.0, h * 0.5]),
        polygon(vec![[x0 + 1.5, y0], [x1, y0], [x1 - 1.5, y1], [x0, y1]]),
        // sun
        circle(x1 + 1.5, y0 - 2.0, 1.7),
    ];
    for i in 1..4 {
        let t = i as f32 / 4.0;
        let y = y0 + (y1 - y0) * t;
        let xa = x0 + 1.5 * (1.0 - t);
        let xb = x1 - 1.5 * t;
        out.push(line([xa, y], [xb, y]));
    }
    for i in 1..4 {
        let t = i as f32 / 4.0;
        let x = x0 + (x1 - x0) * t;
        out.push(line([x, y0], [x - 1.5 * t, y1]));
    }
    out.push(line([-x1 - 2.5, y0 - 4.0], [-x1 - 0.5, y0 - 2.6]));
    out.push(text_c(0.0, y1 + 3.4, if string { "STRINGA" } else { "PV" }, 1.8));
    out
}

fn draw_battery(ctx: &DrawCtx, rack: bool) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let mut out = Vec::new();
    if rack {
        out.push(line([0.0, -h * 0.5], [0.0, -h * 0.34]));
        out.push(rect(-w * 0.42, -h * 0.34, w * 0.42, h * 0.34));
        for i in 0..3 {
            let y = -h * 0.25 + i as f32 * h * 0.24;
            out.push(line([-w * 0.3, y], [w * 0.3, y]));
            out.push(line([-w * 0.3, y + 2.6], [w * 0.3, y + 2.6]));
            out.push(dot(-w * 0.32, y + 1.3, 0.8));
            out.push(text_c(w * 0.32, y + 1.4, "+", 1.7));
        }
        out.push(text_c(0.0, h * 0.26, "BMS", 1.7));
        out.push(line([0.0, h * 0.34], [0.0, h * 0.5]));
    } else {
        let pw = w * 0.36;
        out.push(line([0.0, -h * 0.5], [0.0, -h * 0.24]));
        out.push(line([-pw, -h * 0.24], [pw, -h * 0.24]));
        out.push(line([-pw * 0.5, -h * 0.08], [pw * 0.5, -h * 0.08]));
        out.push(line([-pw, h * 0.08], [pw, h * 0.08]));
        out.push(line([-pw * 0.5, h * 0.24], [pw * 0.5, h * 0.24]));
        out.push(line([0.0, h * 0.24], [0.0, h * 0.5]));
        out.push(text(-pw - 2.0, -h * 0.30, "+", 2.4, TextAlign::End));
        out.push(text(-pw - 2.0, h * 0.30, "−", 2.4, TextAlign::End));
        out.push(text(pw + 1.2, 0.0, "BAT", 1.8, TextAlign::Start));
    }
    out
}

fn draw_inverter(ctx: &DrawCtx, style: &str) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let x0 = -w * 0.5 + 2.5;
    let x1 = w * 0.5 - 2.5;
    let y0 = -h * 0.34;
    let y1 = h * 0.34;
    let mut out = vec![
        line([0.0, -h * 0.5], [-w * 0.18, y0]),
        line([0.0, -h * 0.5], [w * 0.18, y0]),
        line([0.0, y1], [0.0, h * 0.5]),
        rect(x0, y0, x1, y1),
        line([x0, y1], [x1, y0]),
        // DC mark
        line([x0 + 2.0, y0 + 2.4], [x0 + 5.2, y0 + 2.4]),
        line([x0 + 2.0, y0 + 3.8], [x0 + 5.2, y0 + 3.8]),
    ];
    // AC mark
    let mut sine = Vec::new();
    for i in 0..=10 {
        let t = i as f32 / 10.0;
        let x = x1 - 5.6 + 4.6 * t;
        let y = y1 - 3.0 - (t * std::f32::consts::TAU).sin() * 1.4;
        sine.push([x, y]);
    }
    out.push(poly(sine));
    let label = match style {
        "pv1" => "DC/AC 1~",
        "pv3" => "DC/AC 3~",
        "hybrid" => "IBRIDO",
        "battery" => "BAT/AC",
        "dc" => "DC/DC",
        "rect" => "AC/DC",
        _ => "CONV",
    };
    out.push(text_c(0.0, 0.2, label, 1.75));
    if style == "hybrid" {
        out.push(line([w * 0.5 - 2.5, 0.0], [w * 0.5, 0.0]));
        out.push(rect(w * 0.5 - 2.5, -2.6, w * 0.5, 2.6));
        out.push(text_c(w * 0.5 - 1.25, 0.0, "B", 1.4));
    }
    out
}

fn draw_board(ctx: &DrawCtx, label: &str) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let x0 = -w * 0.5 + 2.0;
    let x1 = w * 0.5 - 2.0;
    let y0 = -h * 0.30;
    let y1 = h * 0.30;
    let mut out = vec![
        line([0.0, -h * 0.5], [0.0, y0]),
        line([0.0, y1], [0.0, h * 0.5]),
        rect(x0, y0, x1, y1),
        rect(x0 + 1.2, y0 + 1.2, x1 - 1.2, y1 - 1.2),
    ];
    // diagonal hatch in the lower-left triangle (CEI board indication)
    let mut hatch = Vec::new();
    let steps = 5;
    for i in 1..steps {
        let t = i as f32 / steps as f32;
        let ax = x0 + 1.2 + (x1 - x0 - 2.4) * t;
        let ay = y1 - 1.2;
        let bx = x0 + 1.2;
        let by = y0 + 1.2 + (y1 - y0 - 2.4) * t;
        hatch.push(line([ax, ay], [bx, by]));
    }
    out.extend(hatch);
    out.push(line([x0 + 1.2, y0 + 1.2], [x0 + (x1 - x0) * 0.5, y1 - 1.2]));
    out.push(text_c(0.0, y0 - 2.4, label, 2.1));
    out
}

fn draw_appliance(ctx: &DrawCtx, title: &str, subtitle: Option<&str>, icon: &str) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let x0 = -w * 0.5 + 2.0;
    let x1 = w * 0.5 - 2.0;
    let y0 = -h * 0.32;
    let y1 = h * 0.32;
    let mut out = vec![
        line([0.0, -h * 0.5], [0.0, y0]),
        line([0.0, y1], [0.0, h * 0.5]),
        rect(x0, y0, x1, y1),
    ];
    match icon {
        "washer" => {
            out.push(circle(0.0, 1.2, (y1 - y0) * 0.26));
            out.push(circle(0.0, 1.2, (y1 - y0) * 0.13));
            out.push(line([x0 + 2.0, y0 + 2.2], [x0 + 5.0, y0 + 2.2]));
        }
        "hvac" => {
            out.push(text_c(0.0, 0.0, "AC", 2.6));
            out.push(text_c(0.0, y1 - 2.8, title, 1.7));
        }
        "boiler" => {
            out.push(circle(0.0, 0.0, 4.2));
            out.push(poly(vec![[-2.0, 2.0], [0.0, -2.0], [2.0, 2.0]]));
        }
        "cooker" => {
            for (i, j) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                out.push(circle(-3.0 + i as f32 * 6.0, -1.5 + j as f32 * 4.0, 1.8));
            }
        }
        "oven" => {
            out.push(rect(x0 + 2.0, y0 + 2.0, x1 - 2.0, y1 - 2.0));
            out.push(line([x0 + 2.0, y0 + 5.5], [x1 - 2.0, y0 + 5.5]));
        }
        "ev" => {
            out.push(rect(-5.0, -4.0, 5.0, 4.0));
            out.push(line([-2.4, 0.0], [2.4, 0.0]));
            out.push(line([0.0, -2.4], [0.0, 2.4]));
            out.push(line([4.0, 4.0], [4.0, 8.0]));
            out.push(arc(2.0, 8.0, 2.0, 0.0, 180.0));
        }
        "lift" => {
            out.push(rect(-5.0, -5.0, 5.0, 5.0));
            out.push(poly(vec![[-2.0, 1.5], [0.0, -2.0], [2.0, 1.5]]));
            out.push(poly(vec![[-2.0, -1.5], [0.0, 2.0], [2.0, -1.5]]));
        }
        "gate" => {
            out.push(line([-5.0, 2.0], [5.0, 2.0]));
            for i in 0..4 {
                out.push(line([-4.0 + i as f32 * 2.6, 2.0], [-4.0 + i as f32 * 2.6, -3.0]));
            }
            out.push(circle(0.0, 4.2, 1.6));
        }
        "heatpump" => {
            out.push(circle(0.0, 0.0, 4.6));
            out.push(text_c(0.0, 0.0, "~", 3.0));
            out.push(line([-4.6, 5.8], [4.6, 5.8]));
        }
        "generic" => {
            out.push(poly(vec![[-4.0, 0.0], [0.0, -2.6], [4.0, 0.0], [0.0, 2.6], [-4.0, 0.0]]));
        }
        _ => {}
    }
    if !title.is_empty() {
        out.push(text_c(0.0, y1 + 3.2, title, 2.0));
    }
    if let Some(s) = subtitle {
        out.push(text_c(0.0, y1 + 5.8, s, 1.6));
    }
    out
}

fn draw_sensor(ctx: &DrawCtx, abbr: &str, icon: &str) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let r = (w.min(h) * 0.26).clamp(5.0, 7.5);
    let mut out = vec![
        line([0.0, -h * 0.5], [0.0, -r]),
        circle(0.0, 0.0, r),
        line([0.0, r], [0.0, h * 0.5]),
    ];
    match icon {
        "smoke" => {
            for i in 0..3 {
                out.push(arc(-2.5 + i as f32 * 2.5, 1.5, 2.4, 200.0, 340.0));
            }
        }
        "heat" => {
            out.push(text_c(0.0, 0.0, "T", 2.6));
            out.push(arc(0.0, 2.0, 4.0, 190.0, 350.0));
        }
        "gas" => {
            out.push(text_c(0.0, 0.0, "GAS", 1.6));
        }
        "water" => {
            out.push(poly(vec![[0.0, -3.5], [2.5, 0.5], [0.0, 3.5], [-2.5, 0.5], [0.0, -3.5]]));
        }
        "motion" => {
            out.push(text_c(0.0, 0.0, "PIR", 1.6));
            out.push(arc(0.0, 2.8, 3.4, 210.0, 330.0));
        }
        "light" => {
            out.push(circle(0.0, 0.0, 2.0));
            for i in 0..6 {
                let a = (i as f32 * 60.0).to_radians();
                out.push(line([2.8 * a.cos(), 2.8 * a.sin()], [4.2 * a.cos(), 4.2 * a.sin()]));
            }
        }
        "temp" => {
            out.push(text_c(0.0, -0.8, "PT", 1.7));
            out.push(line([0.0, 1.4], [0.0, 3.6]));
        }
        "pressure" => {
            out.push(text_c(0.0, 0.0, "P", 2.4));
            out.push(arc(0.0, 1.5, 3.2, 200.0, 340.0));
        }
        "level" => {
            out.push(line([-3.2, 0.0], [3.2, 0.0]));
            out.push(text_c(0.0, 2.6, "L", 1.8));
        }
        "flow" => {
            out.push(text_c(0.0, 0.0, "F", 2.4));
            out.push(line([-3.6, 2.6], [3.6, 2.6]));
            out.push(line([1.8, 1.4], [3.6, 2.6]));
            out.push(line([1.8, 3.8], [3.6, 2.6]));
        }
        "alarm" => {
            out.push(text_c(0.0, 0.0, "S", 2.4));
        }
        _ => {
            out.push(text_c(0.0, 0.0, abbr, 1.8));
        }
    }
    out.push(text_c(0.0, r + 2.8, abbr, 1.75));
    out
}

fn draw_simple_box(ctx: &DrawCtx, title: &str, subtitle: Option<&str>) -> Vec<Prim> {
    device_box(ctx, title, subtitle)
}

fn draw_cabina(ctx: &DrawCtx) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let mut out = device_box(ctx, "CABINA", Some("MT/BT"));
    // busbar line inside
    out.push(line([-w * 0.28, 3.6], [w * 0.28, 3.6]));
    let _ = h;
    out
}

fn draw_mt_breaker(ctx: &DrawCtx) -> Vec<Prim> {
    // Medium-voltage circuit breaker: switch contact inside the interrupting
    // chamber box, no integrated thermal-magnetic release (external relays).
    let w = ctx.w;
    let h = ctx.h;
    let top_y = -h * 0.5;
    let contact_y = top_y + 8.6;
    let blade_end = contact_y + 8.8;
    let mut out = Vec::new();
    out.push(line([0.0, top_y], [0.0, contact_y]));
    let s = 1.9;
    out.push(line([-s, contact_y - s], [s, contact_y + s]));
    out.push(line([-s, contact_y + s], [s, contact_y - s]));
    out.push(line([-3.8, contact_y + 4.8], [0.0, blade_end]));
    draw_black_diamond(&mut out, -3.3, contact_y + 4.1, 2.4);
    out.push(rect(-5.4, top_y + 4.0, 5.4, blade_end + 3.4));
    out.push(line([0.0, blade_end], [0.0, h * 0.5]));
    out.push(text_c(0.0, blade_end + 6.2, "MT", 2.0));
    let _ = w;
    out
}

fn draw_mt_isolator(ctx: &DrawCtx) -> Vec<Prim> {
    let w = ctx.w;
    let mut out = draw_isolator(ctx, 3, false, false);
    out.push(text(w * 0.5 - 3.0, 0.0, "MT", 1.7, TextAlign::End));
    out
}

fn draw_ats(ctx: &DrawCtx) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let top_c = -h * 0.5 + 7.0;
    let bot_c = h * 0.5 - 6.5;
    let lx = -w * 0.26;
    let rx = w * 0.26;
    vec![
        line([lx, -h * 0.5], [lx, top_c]),
        line([rx, -h * 0.5], [rx, top_c]),
        dot(lx, top_c, 0.9),
        dot(rx, top_c, 0.9),
        line([lx, top_c], [rx, bot_c - 0.8]),
        line([rx, top_c], [lx, bot_c - 0.8]),
        dot(0.0, bot_c * 0.5 + top_c * 0.5, 0.9),
        line([0.0, h * 0.0], [0.0, h * 0.5]),
        dashed([lx, top_c - 2.5], [rx, top_c - 2.5]),
        text_c(0.0, h * 0.5 - 2.5, "ATS", 1.7),
    ]
}

fn draw_terminal(ctx: &DrawCtx) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let r = (w * 0.22).clamp(3.0, 5.0);
    vec![
        line([0.0, -h * 0.5], [0.0, -r]),
        circle(0.0, 0.0, r),
        line([-r * 0.45, 0.0], [r * 0.45, 0.0]),
        line([0.0, r], [0.0, h * 0.5]),
    ]
}

fn draw_terminal_block(ctx: &DrawCtx) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let mut out = vec![rect(-w * 0.42, -h * 0.24, w * 0.42, h * 0.24)];
    for i in 0..4 {
        let x = -w * 0.3 + i as f32 * w * 0.2;
        out.push(line([x, -h * 0.5], [x, -h * 0.24]));
        out.push(circle(x, -h * 0.14, 1.0));
        out.push(line([x, h * 0.24], [x, h * 0.5]));
    }
    out
}

fn draw_junction(ctx: &DrawCtx) -> Vec<Prim> {
    let r = (ctx.w * 0.16).clamp(1.6, 3.0);
    vec![
        line([0.0, -ctx.h * 0.5], [0.0, ctx.h * 0.5]),
        dot(0.0, 0.0, r),
    ]
}

fn draw_connector(ctx: &DrawCtx) -> Vec<Prim> {
    let w = ctx.w;
    let mut out = vec![line([0.0, -ctx.h * 0.5], [0.0, 0.0])];
    out.push(arc(0.0, 0.0, w * 0.28, 0.0, 180.0));
    for i in 0..3 {
        let x = -w * 0.16 + i as f32 * w * 0.16;
        out.push(dot(x, 1.2, 0.8));
    }
    out.push(line([0.0, 1.0], [0.0, ctx.h * 0.5]));
    out
}

fn draw_offpage(ctx: &DrawCtx) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let out = vec![
        line([0.0, -h * 0.5], [0.0, -4.0]),
        polygon(vec![[-w * 0.34, -4.0], [w * 0.34, -4.0], [0.0, 4.0]]),
        line([0.0, 4.0], [0.0, h * 0.5]),
    ];
    let _ = w;
    out
}

fn draw_test_point(ctx: &DrawCtx) -> Vec<Prim> {
    let r = (ctx.w * 0.2).clamp(2.6, 4.2);
    vec![
        line([0.0, -ctx.h * 0.5], [0.0, -r]),
        circle(0.0, 0.0, r),
        line([-r * 0.5, 0.0], [r * 0.5, 0.0]),
        line([0.0, -r * 0.5], [0.0, r * 0.5]),
        line([0.0, r], [0.0, ctx.h * 0.5]),
    ]
}

fn draw_diode(ctx: &DrawCtx) -> Vec<Prim> {
    let h = ctx.h;
    vec![
        line([0.0, -h * 0.5], [0.0, -4.0]),
        polygon(vec![[-4.0, -4.0], [4.0, -4.0], [0.0, 4.0]]),
        line([-4.0, 4.0], [4.0, 4.0]),
        line([0.0, 4.0], [0.0, h * 0.5]),
    ]
}

fn draw_resistor(ctx: &DrawCtx) -> Vec<Prim> {
    let h = ctx.h;
    let mut out = vec![line([0.0, -h * 0.5], [0.0, -6.0])];
    let mut pts = vec![[0.0, -6.0]];
    for i in 0..6 {
        let y = -6.0 + i as f32 * 2.0;
        let x = if i % 2 == 0 { 3.0 } else { -3.0 };
        pts.push([x, y]);
    }
    pts.push([0.0, 6.0]);
    pts.push([0.0, h * 0.5]);
    out.push(poly(pts));
    out
}

fn draw_capacitor(ctx: &DrawCtx) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    vec![
        line([0.0, -h * 0.5], [0.0, -1.6]),
        line([-w * 0.32, -1.6], [w * 0.32, -1.6]),
        line([-w * 0.32, 1.6], [w * 0.32, 1.6]),
        line([0.0, 1.6], [0.0, h * 0.5]),
    ]
}

fn draw_selector(ctx: &DrawCtx, positions: usize) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let r = (w.min(h) * 0.22).clamp(4.2, 6.0);
    let mut out = vec![
        line([0.0, -h * 0.5], [0.0, -r]),
        circle(0.0, 0.0, r),
        line([0.0, -r * 0.45], [0.0, r * 0.55]),
        circle(0.0, 0.0, 1.1),
        line([0.0, r], [0.0, h * 0.5]),
    ];
    for i in 0..positions {
        let angle = -60.0 + i as f32 * (120.0 / (positions.saturating_sub(1).max(1) as f32));
        let a = angle.to_radians();
        let x = (r + 2.4) * a.sin();
        let y = -(r + 2.4) * a.cos();
        out.push(text_c(x, y, &i.to_string(), 1.5));
    }
    out
}

fn draw_push_button(ctx: &DrawCtx, nc: bool) -> Vec<Prim> {
    let h = ctx.h;
    let w = ctx.w;
    let top_c = -4.0;
    let bot_c = 4.0;
    let mut out = vec![
        lead_top(0.0, h, top_c),
        dot(0.0, top_c, 0.9),
        dot(0.0, bot_c, 0.9),
        lead_bottom(0.0, h, bot_c),
    ];
    if nc {
        out.push(line([0.0, top_c], [0.0, bot_c]));
        out.push(line([2.6, -1.8], [2.6, 1.8]));
    } else {
        out.push(line([0.0, top_c], [4.2, bot_c - 0.7]));
    }
    let y = top_c - 3.0;
    out.push(line([-3.0, y], [3.0, y]));
    out.push(dashed([0.0, y], [0.0, top_c - 0.5]));
    out.push(arc(0.0, y - 0.2, 2.4, 200.0, 340.0));
    let _ = w;
    out
}

fn draw_emergency_button(ctx: &DrawCtx) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let top_c = -h * 0.5 + 8.0;
    let bot_c = h * 0.5 - 8.0;
    let mut out = vec![
        lead_top(0.0, h, top_c),
        dot(0.0, top_c, 0.9),
        line([0.0, top_c], [0.0, bot_c]),
        line([2.8, top_c + 2.0], [2.8, bot_c - 2.0]),
        dot(0.0, bot_c, 0.9),
        lead_bottom(0.0, h, bot_c),
        // mushroom head
        arc(0.0, top_c - 3.2, 4.2, 180.0, 360.0),
        line([-4.2, top_c - 3.2], [4.2, top_c - 3.2]),
        line([0.0, top_c - 3.2], [0.0, top_c - 0.5]),
    ];
    let _ = w;
    out.push(text_c(0.0, h * 0.5 - 3.0, "E-STOP", 1.5));
    out
}

fn draw_bell(ctx: &DrawCtx, buzzer: bool) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let r = (w.min(h) * 0.24).clamp(4.2, 6.0);
    if buzzer {
        vec![
            line([0.0, -h * 0.5], [0.0, -r]),
            arc(0.0, 0.0, r, 180.0, 360.0),
            line([-r, 0.0], [r, 0.0]),
            line([-r * 0.5, r * 0.5], [r * 0.5, r * 0.5]),
            line([0.0, r * 0.5], [0.0, h * 0.5]),
            text_c(0.0, r + 2.6, "HZ", 1.6),
        ]
    } else {
        vec![
            line([0.0, -h * 0.5], [0.0, -r]),
            arc(0.0, 0.0, r, 180.0, 360.0),
            line([-r, 0.0], [r, 0.0]),
            line([-r * 0.35, r], [r * 0.35, r]),
            line([-r * 0.35, r], [r * 0.35, r]),
            line([0.0, 0.0], [0.0, r * 0.5]),
            line([0.0, r], [0.0, h * 0.5]),
        ]
    }
}

fn draw_intercom(ctx: &DrawCtx, video: bool) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let mut out = device_box(ctx, if video { "VIDEO" } else { "CITOFONO" }, None);
    if video {
        out.push(rect(-w * 0.26, -4.0, w * 0.26, 0.0));
    } else {
        out.push(arc(0.0, 1.0, 3.2, 0.0, 180.0));
    }
    let _ = h;
    out
}

fn draw_camera(ctx: &DrawCtx) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let mut out = vec![
        line([0.0, h * 0.5], [0.0, 4.0]),
        line([0.0, 4.0], [0.0, 2.0]),
        rect(-w * 0.42, -4.0, w * 0.18, 2.0),
        polygon(vec![[w * 0.18, -3.2], [w * 0.44, -4.6], [w * 0.44, 2.6], [w * 0.18, 1.2]]),
        line([0.0, -4.0], [0.0, -h * 0.5]),
    ];
    out.push(text_c(0.0, 6.5, "TVCC", 1.6));
    out
}

fn draw_speaker(ctx: &DrawCtx, horn: bool) -> Vec<Prim> {
    let w = ctx.w;
    let _ = w;
    if horn {
        vec![
            line([0.0, -ctx.h * 0.5], [0.0, -4.0]),
            polygon(vec![[-4.5, -4.0], [-1.0, -4.0], [4.0, -7.0], [4.0, 7.0], [-1.0, 4.0], [-4.5, 4.0]]),
            line([0.0, 4.0], [0.0, ctx.h * 0.5]),
            text_c(-1.0, 0.0, "LS", 1.8),
        ]
    } else {
        vec![
            line([0.0, -ctx.h * 0.5], [0.0, -5.0]),
            rect(-3.8, -5.0, 3.8, 5.0),
            line([-2.4, 1.0], [2.4, 1.0]),
            line([-2.4, -1.0], [2.4, -1.0]),
            line([0.0, 5.0], [0.0, ctx.h * 0.5]),
        ]
    }
}

fn draw_plc(ctx: &DrawCtx, title: &str) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let x0 = -w * 0.5 + 1.5;
    let x1 = w * 0.5 - 1.5;
    let y0 = -h * 0.5 + 7.0;
    let y1 = h * 0.5 - 6.0;
    let mut out = vec![
        lead_top(0.0, h, y0),
        lead_bottom(0.0, h, y1),
        rect(x0, y0, x1, y1),
        line([x0, y0 + 6.5], [x1, y0 + 6.5]),
        text_c(0.0, y0 + 3.4, title, 2.1),
    ];
    // I/O dots
    for i in 0..3 {
        let y = y0 + 11.0 + i as f32 * 4.6;
        out.push(dot(x0 + 3.0, y, 1.1));
        out.push(line([x0 + 3.0, y], [x0 + 6.5, y]));
        out.push(dot(x1 - 3.0, y, 1.1));
        out.push(line([x1 - 6.5, y], [x1 - 3.0, y]));
    }
    out
}

fn draw_hmi(ctx: &DrawCtx) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let x0 = -w * 0.5 + 2.5;
    let x1 = w * 0.5 - 2.5;
    let y0 = -h * 0.5 + 7.0;
    let y1 = h * 0.5 - 6.0;
    vec![
        lead_top(0.0, h, y0),
        lead_bottom(0.0, h, y1),
        rect(x0, y0, x1, y1),
        rect(x0 + 2.2, y0 + 2.2, x1 - 2.2, y1 - 5.0),
        text_c(0.0, y0 + 4.6, "HMI", 2.0),
        line([x0 + 3.0, y1 - 2.4], [x1 - 3.0, y1 - 2.4]),
    ]
}

fn draw_valve(ctx: &DrawCtx) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    vec![
        line([0.0, -h * 0.5], [0.0, -5.0]),
        polygon(vec![[-w * 0.26, -5.0], [w * 0.26, -5.0], [0.0, 0.0]]),
        polygon(vec![[-w * 0.26, 5.0], [w * 0.26, 5.0], [0.0, 0.0]]),
        line([0.0, 5.0], [0.0, h * 0.5]),
        line([-w * 0.26, 0.0], [w * 0.26, 0.0]),
        text_c(w * 0.38, 0.0, "YV", 1.7),
    ]
}

fn draw_damper(ctx: &DrawCtx) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let mut out = device_box(ctx, "M", Some("SER."));
    out.push(line([-w * 0.2, -1.0], [w * 0.2, 1.0]));
    let _ = h;
    out
}

fn draw_transducer(ctx: &DrawCtx, abbr: &str, sub: &str) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let mut out = device_box(ctx, abbr, Some(sub));
    out.push(dot(-w * 0.26, -3.8, 1.0));
    out.push(dot(0.0, -3.8, 1.0));
    out.push(dot(w * 0.26, -3.8, 1.0));
    let _ = h;
    out
}

fn draw_sign(ctx: &DrawCtx, text_label: &str, kind: &str) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let mut out = device_box(ctx, text_label, None);
    match kind {
        "flame" => {
            out.push(poly(vec![[-2.0, 2.8], [0.0, -3.0], [2.0, 2.8], [0.0, 5.0], [-2.0, 2.8]]));
        }
        "keypad" => {
            for i in 0..3 {
                for j in 0..2 {
                    out.push(circle(-2.6 + i as f32 * 2.6, 0.0 + j as f32 * 2.6, 0.7));
                }
            }
        }
        "card" => {
            out.push(rect(-w * 0.24, -1.6, w * 0.24, 2.4));
            out.push(line([-w * 0.18, 0.4], [w * 0.02, 0.4]));
        }
        "speaker" => {
            out.push(polygon(vec![[-3.0, -1.5], [0.0, -1.5], [3.0, -4.0], [3.0, 4.0], [0.0, 1.5], [-3.0, 1.5]]));
        }
        "lock" => {
            out.push(rect(-2.6, -0.6, 2.6, 3.8));
            out.push(arc(0.0, -0.6, 2.0, 180.0, 360.0));
        }
        "bell" => {
            out.push(arc(0.0, -0.2, 3.2, 180.0, 360.0));
            out.push(line([-3.2, -0.2], [3.2, -0.2]));
        }
        _ => {
            out.push(circle(0.0, 0.0, 3.0));
        }
    }
    let _ = h;
    out
}

// ---------------------------------------------------------------------------
// Additional CEI / EN 60617 symbols (instruments, relays, transformers,
// auxiliary contacts, building automation, drawout and mechanical symbols)
// ---------------------------------------------------------------------------

fn draw_instrument(ctx: &DrawCtx, abbr: &str, with_ta: bool) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let r = (w.min(h) * 0.24).clamp(4.4, 6.6);
    let mut out = vec![
        line([0.0, -h * 0.5], [0.0, -r]),
        circle(0.0, 0.0, r),
        line([0.0, r], [0.0, h * 0.5]),
        text_c(0.0, 0.0, abbr, 2.0),
    ];
    if with_ta {
        out.push(ellipse(0.0, -h * 0.30, 2.9, 1.45));
    }
    out
}

fn draw_relay_box(ctx: &DrawCtx, label: &str) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let bw = (w * 0.36).clamp(5.2, 8.0);
    let bh = h * 0.25;
    vec![
        line([0.0, -h * 0.5], [0.0, -bh]),
        rect(-bw, -bh, bw, bh),
        line([0.0, bh], [0.0, h * 0.5]),
        text_c(0.0, 0.0, label, 1.9),
    ]
}

fn draw_clock_device(ctx: &DrawCtx) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let bw = (w * 0.34).clamp(5.2, 7.8);
    let bh = h * 0.25;
    let r = (bh * 0.72).max(2.2);
    vec![
        line([0.0, -h * 0.5], [0.0, -bh]),
        rect(-bw, -bh, bw, bh),
        circle(0.0, 0.0, r),
        line([0.0, 0.0], [0.0, -r * 0.65]),
        line([0.0, 0.0], [r * 0.55, r * 0.30]),
        line([0.0, bh], [0.0, h * 0.5]),
    ]
}

fn draw_relay_latch(ctx: &DrawCtx, kind: &str) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let bw = (w * 0.30).clamp(4.8, 6.6);
    let bh = h * 0.22;
    let mut out = vec![
        line([0.0, -h * 0.5], [0.0, -bh]),
        rect(-bw, -bh, bw, bh),
        line([0.0, bh], [0.0, h * 0.5]),
        text_c(0.0, 0.0, "K", 1.9),
    ];
    match kind {
        "aggancio" => {
            out.push(line([bw, -bh], [bw + 2.0, -bh - 2.0]));
            out.push(line([bw + 2.0, -bh - 2.0], [bw + 1.0, -bh - 3.2]));
            out.push(dashed([bw + 1.0, -bh - 3.2], [bw - 1.5, -bh - 1.0]));
        }
        "rimanenza" => {
            out.push(fill_rect(-bw - 3.0, -bh * 0.6, -bw - 1.4, bh * 0.6));
            out.push(line([-bw, 0.0], [-bw - 1.4, 0.0]));
        }
        "orologio" => {
            out.push(circle(0.0, 0.0, bh * 0.62));
            out.push(line([0.0, 0.0], [0.0, -bh * 0.42]));
            out.push(line([0.0, 0.0], [bh * 0.30, bh * 0.18]));
        }
        _ => {}
    }
    out
}

fn draw_sezionatore_terra(ctx: &DrawCtx) -> Vec<Prim> {
    let h = ctx.h;
    let bar_y = -h * 0.5 + 6.0;
    let blade_end = bar_y + 8.0;
    vec![
        line([0.0, -h * 0.5], [0.0, bar_y]),
        line([-3.0, bar_y], [3.0, bar_y]),
        line([-3.2, bar_y + 4.2], [0.0, blade_end]),
        line([0.0, blade_end], [0.0, h * 0.5 - 5.5]),
        line([-4.6, h * 0.5 - 5.5], [4.6, h * 0.5 - 5.5]),
        line([-3.1, h * 0.5 - 3.8], [3.1, h * 0.5 - 3.8]),
        line([-1.6, h * 0.5 - 2.1], [1.6, h * 0.5 - 2.1]),
    ]
}

fn draw_sezionatore_rotativo(ctx: &DrawCtx) -> Vec<Prim> {
    let h = ctx.h;
    let top_c = -h * 0.5 + 7.0;
    let bot_c = h * 0.5 - 7.0;
    let mut out = vec![
        line([0.0, -h * 0.5], [0.0, top_c]),
        dot(0.0, top_c, 0.85),
        line([0.0, top_c], [4.6, bot_c - 0.6]),
        dot(0.0, bot_c, 0.85),
        line([0.0, bot_c], [0.0, h * 0.5]),
        arc(0.0, 0.0, 7.4, 205.0, 335.0),
    ];
    // rotation arrow on the arc
    out.push(line([4.2, -6.2], [6.4, -6.6]));
    out.push(line([4.2, -6.2], [5.2, -4.3]));
    out
}

fn draw_actuator_switch(ctx: &DrawCtx, kind: &str) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let top_c = -h * 0.5 + 7.0;
    let bot_c = h * 0.5 - 7.0;
    let mut out = vec![
        line([0.0, -h * 0.5], [0.0, top_c]),
        dot(0.0, top_c, 0.85),
        line([0.0, top_c], [4.2, bot_c - 0.6]),
        dot(0.0, bot_c, 0.85),
        line([0.0, bot_c], [0.0, h * 0.5]),
    ];
    match kind {
        "motorizzato" => {
            out.push(dashed([0.0, top_c], [w * 0.26, 0.0]));
            out.push(circle(w * 0.26, 0.0, 2.8));
            out.push(text_c(w * 0.26, 0.0, "M", 1.9));
        }
        "sgancio_libero" => {
            out.push(line([-3.6, top_c + 3.6], [-1.4, top_c + 1.2]));
            out.push(line([-1.4, top_c + 1.2], [-2.4, top_c + 0.2]));
            out.push(line([-2.4, top_c + 0.2], [-4.2, top_c + 2.2]));
            out.push(line([-4.2, top_c + 2.2], [-2.8, top_c + 4.0]));
        }
        "rotativo" => {
            out.push(arc(0.0, 0.0, 7.2, 205.0, 335.0));
            out.push(line([4.0, -6.0], [6.2, -6.5]));
            out.push(line([4.0, -6.0], [5.0, -4.1]));
        }
        _ => {}
    }
    out
}

fn draw_transformer_safety(ctx: &DrawCtx) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let r = (w.min(h) * 0.22).clamp(3.8, 6.2);
    let mut out = vec![
        line([0.0, -h * 0.5], [0.0, -r * 0.95]),
        circle(0.0, -r * 0.45, r * 0.72),
        circle(0.0, r * 0.45, r * 0.72),
        line([0.0, r * 0.95], [0.0, h * 0.5]),
        dashed([-r * 1.1, 0.0], [r * 1.1, 0.0]),
        dashed([-r * 1.1, 1.5], [r * 1.1, 1.5]),
    ];
    // protective screen earth
    let ex = r + 3.0;
    out.push(line([r * 1.1, 0.75], [ex, 0.75]));
    out.push(line([ex, 0.75], [ex, 2.2]));
    out.push(line([ex - 1.8, 2.2], [ex + 1.8, 2.2]));
    out.push(line([ex - 1.1, 3.4], [ex + 1.1, 3.4]));
    out.push(line([ex - 0.5, 4.6], [ex + 0.5, 4.6]));
    out
}

fn draw_transformer_trifase(ctx: &DrawCtx) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let r = (w.min(h) * 0.23).clamp(4.0, 6.4);
    let cy_top = -r * 0.5;
    let cy_bot = r * 0.5;
    let mut out = vec![
        line([0.0, -h * 0.5], [0.0, cy_top - r * 0.75]),
        circle(0.0, cy_top, r * 0.72),
        circle(0.0, cy_bot, r * 0.72),
        line([0.0, cy_bot + r * 0.75], [0.0, h * 0.5]),
    ];
    // delta winding in the upper circle
    let k = r * 0.34;
    out.push(polygon(vec![
        [-k, cy_top + k * 0.55],
        [k, cy_top + k * 0.55],
        [0.0, cy_top - k * 0.65],
    ]));
    // star winding in the lower circle
    for i in 0..3 {
        let a = (i as f32 * 120.0 - 90.0).to_radians();
        out.push(line(
            [0.0, cy_bot],
            [k * 0.9 * a.cos(), cy_bot + k * 0.9 * a.sin()],
        ));
    }
    out.push(line([0.0, cy_bot], [0.0, cy_bot + k * 0.9]));
    out
}

fn draw_block_unit(ctx: &DrawCtx, kind: &str) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let bw = (w * 0.30).clamp(3.5, 5.0);
    let bh = h * 0.24;
    let mut out = vec![
        line([0.0, -h * 0.5], [0.0, -bh]),
        rect(-bw, -bh, bw, bh),
        line([0.0, bh], [0.0, h * 0.5]),
    ];
    match kind {
        "termico" => draw_thermal_path(&mut out, 0.0, -bh, bh, bw * 0.55),
        "elettromagnetico" => draw_magnetic_path(&mut out, 0.0, -bh, bh),
        "differenziale" => out.push(text_c(0.0, 0.0, "Id", 1.9)),
        _ => {}
    }
    out
}

fn draw_presenza_tensione(ctx: &DrawCtx) -> Vec<Prim> {
    let r = (ctx.w.min(ctx.h) * 0.23).clamp(4.4, 6.4);
    vec![
        line([0.0, -ctx.h * 0.5], [0.0, -r]),
        circle(0.0, 0.0, r),
        text_c(0.0, 0.0, "V", 2.1),
        line([0.0, r], [0.0, ctx.h * 0.5]),
    ]
}

fn draw_terra_protezione(ctx: &DrawCtx) -> Vec<Prim> {
    let r = (ctx.w.min(ctx.h) * 0.30).clamp(5.5, 7.5);
    vec![
        line([0.0, -ctx.h * 0.5], [0.0, -r]),
        circle(0.0, 0.0, r),
        line([0.0, -r * 0.55], [0.0, r * 0.15]),
        line([-r * 0.48, r * 0.15], [r * 0.48, r * 0.15]),
        line([-r * 0.30, r * 0.38], [r * 0.30, r * 0.38]),
        line([-r * 0.14, r * 0.60], [r * 0.14, r * 0.60]),
        line([0.0, r], [0.0, ctx.h * 0.5]),
    ]
}

fn draw_chiave(ctx: &DrawCtx) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let top_c = -h * 0.5 + 7.0;
    let bot_c = h * 0.5 - 7.0;
    let kx = w * 0.24;
    vec![
        line([0.0, -h * 0.5], [0.0, top_c]),
        dot(0.0, top_c, 0.85),
        line([0.0, top_c], [4.0, bot_c - 0.6]),
        dot(0.0, bot_c, 0.85),
        line([0.0, bot_c], [0.0, h * 0.5]),
        dashed([0.0, top_c], [kx, 0.0]),
        circle(kx, 0.0, 2.2),
        line([kx, 2.2], [kx, 5.2]),
        line([kx, 4.4], [kx + 1.6, 4.4]),
        line([kx, 5.2], [kx + 1.2, 5.2]),
    ]
}

fn draw_interblocco_meccanico(ctx: &DrawCtx) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let xs = [-w * 0.22, w * 0.22];
    let top_c = -h * 0.5 + 8.0;
    let bot_c = h * 0.5 - 8.0;
    let mut out = Vec::new();
    for &x in &xs {
        out.push(line([x, -h * 0.5], [x, top_c]));
        out.push(dot(x, top_c, 0.85));
        out.push(line([x, top_c], [x + 4.0, bot_c - 0.7]));
        out.push(dot(x, bot_c, 0.85));
        out.push(line([x, bot_c], [x, h * 0.5]));
    }
    out.push(dashed([xs[0], top_c + 2.0], [xs[1], top_c + 2.0]));
    // mechanical lock between the two switches
    out.push(rect(-2.0, top_c - 5.2, 2.0, top_c - 1.4));
    out.push(arc(0.0, top_c - 5.2, 1.4, 180.0, 360.0));
    out
}

fn draw_commutatore(ctx: &DrawCtx) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let top_c = -h * 0.5 + 8.0;
    let bot_c = h * 0.5 - 7.0;
    let lx = -w * 0.26;
    let rx = w * 0.26;
    vec![
        line([lx, -h * 0.5], [lx, top_c]),
        line([rx, -h * 0.5], [rx, top_c]),
        dot(lx, top_c, 0.9),
        dot(rx, top_c, 0.9),
        line([lx, top_c], [rx, bot_c - 0.8]),
        line([rx, top_c], [lx, bot_c - 0.8]),
        dot(0.0, (top_c + bot_c) * 0.5, 0.9),
        line([0.0, (top_c + bot_c) * 0.5], [0.0, h * 0.5]),
        dashed([lx, top_c - 2.6], [rx, top_c - 2.6]),
    ]
}

fn draw_partenza_fornitura(ctx: &DrawCtx) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let x0 = -w * 0.38;
    let x1 = w * 0.38;
    let y0 = -h * 0.28;
    let y1 = h * 0.28;
    vec![
        line([0.0, -h * 0.5], [0.0, y0]),
        rect(x0, y0, x1, y1),
        line([x0 + 2.0, 0.0], [x1 - 2.0, 0.0]),
        line([x1 - 6.0, -2.6], [x1 - 2.0, 0.0]),
        line([x1 - 6.0, 2.6], [x1 - 2.0, 0.0]),
        line([0.0, y1], [0.0, h * 0.5]),
    ]
}

fn draw_conduttura_trifase(ctx: &DrawCtx) -> Vec<Prim> {
    let h = ctx.h;
    let mut out = vec![line([0.0, -h * 0.5], [0.0, h * 0.5])];
    for i in 0..3 {
        let y = -3.0 + i as f32 * 2.0;
        out.push(line([-1.8, y + 1.2], [1.8, y - 1.2]));
    }
    out.push(line([0.0, 3.5], [4.2, 3.5]));
    out.push(circle(4.8, 3.5, 1.1));
    out.push(text(6.2, 3.5, "N", 1.6, TextAlign::Start));
    out
}

fn draw_classe_ii(ctx: &DrawCtx) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let s = (w.min(h) * 0.26).clamp(4.5, 7.0);
    vec![
        line([0.0, -h * 0.5], [0.0, -s]),
        rect(-s, -s, s, s),
        rect(-s * 0.68, -s * 0.68, s * 0.68, s * 0.68),
        line([0.0, s], [0.0, h * 0.5]),
    ]
}

fn draw_estraibile(ctx: &DrawCtx) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let mut out = vec![line([0.0, -h * 0.5], [0.0, h * 0.5])];
    let y1 = -h * 0.24;
    let y2 = h * 0.24;
    for y in [y1, y2] {
        out.push(line([-w * 0.26, y], [w * 0.26, y]));
        out.push(line([-4.0, y - 4.0], [0.0, y]));
        out.push(line([4.0, y - 4.0], [0.0, y]));
        out.push(line([-4.0, y + 4.0], [0.0, y]));
        out.push(line([4.0, y + 4.0], [0.0, y]));
    }
    out
}

fn draw_aux_contacts(ctx: &DrawCtx, na: usize, nc: usize, sc: usize) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let total = (na + nc + sc).max(1);
    let mut kinds: Vec<char> = Vec::new();
    kinds.extend(std::iter::repeat_n('a', na));
    kinds.extend(std::iter::repeat_n('c', nc));
    kinds.extend(std::iter::repeat_n('s', sc));
    let mut out = Vec::new();
    let x0 = -w * 0.38;
    let x1 = w * 0.38;
    let step = if total > 1 {
        (x1 - x0) / (total - 1) as f32
    } else {
        0.0
    };
    let top_c = -h * 0.5 + 10.0;
    let bot_c = h * 0.5 - 8.0;
    out.push(text_c(
        0.0,
        -h * 0.5 + 3.0,
        &format!("{total}X"),
        1.55,
    ));
    for (i, kind) in kinds.iter().enumerate() {
        let x = if total > 1 {
            x0 + i as f32 * step
        } else {
            0.0
        };
        out.push(line([x, -h * 0.5 + 5.0], [x, top_c]));
        out.push(dot(x, top_c, if total > 2 { 0.6 } else { 0.8 }));
        out.push(dot(x, bot_c, if total > 2 { 0.6 } else { 0.8 }));
        out.push(line([x, bot_c], [x, h * 0.5]));
        match kind {
            'a' => out.push(line([x, top_c], [x + 2.6, bot_c - 0.6])),
            'c' => {
                out.push(line([x, top_c], [x, bot_c]));
                out.push(line([x, (top_c + bot_c) * 0.5], [x + 2.2, (top_c + bot_c) * 0.5]));
            }
            _ => {
                out.push(line([x, top_c], [x + 2.6, bot_c - 0.6]));
                out.push(line([x, top_c], [x - 2.6, bot_c - 0.6]));
            }
        }
    }
    if total > 1 {
        out.push(dashed(
            [x0, (top_c + bot_c) * 0.5],
            [x0 + (total - 1) as f32 * step, (top_c + bot_c) * 0.5],
        ));
    }
    out
}

fn draw_contattore_aux(ctx: &DrawCtx, na: usize, nc: usize) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let top_c = -h * 0.5 + 8.0;
    let bot_c = h * 0.5 - 9.0;
    let mut out = vec![
        line([0.0, -h * 0.5], [0.0, top_c]),
        dot(0.0, top_c, 0.85),
        line([0.0, top_c], [4.2, bot_c - 0.6]),
        dot(0.0, bot_c, 0.85),
        line([0.0, bot_c], [0.0, h * 0.5]),
        arc(0.0, top_c, 2.2, 20.0, 160.0),
    ];
    let bx = w * 0.26;
    out.push(rect(bx - 4.0, -4.5, bx + 4.0, 4.5));
    out.push(text_c(bx, 0.0, "K", 1.9));
    out.push(dashed([0.0, top_c], [bx - 4.0, 0.0]));
    let label = match (na, nc) {
        (1, 0) => "1NA",
        (0, 1) => "1NC",
        (2, 0) => "2NA",
        (0, 2) => "2NC",
        _ => "1NA+1NC",
    };
    out.push(text_c(0.0, h * 0.5 - 2.6, label, 1.35));
    out
}

fn draw_withdrawable(ctx: &DrawCtx, poles: usize, cfg: BreakerCfg) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let mut out = draw_breaker(ctx, poles, cfg);
    // drawout chevrons above and below the breaker
    let cw = (w * 0.26).min(5.0);
    for (y, dir) in [(-h * 0.5 + 1.4, 1.0f32), (h * 0.5 - 1.4, -1.0f32)] {
        out.push(line([-cw, y - 1.6 * dir], [0.0, y]));
        out.push(line([cw, y - 1.6 * dir], [0.0, y]));
    }
    out
}

fn draw_mt_protezione(ctx: &DrawCtx) -> Vec<Prim> {
    let w = ctx.w;
    let h = ctx.h;
    let mut out = draw_mt_breaker(ctx);
    let bx = w * 0.26;
    for (i, label) in ["50", "51", "51N"].iter().enumerate() {
        let y = -h * 0.28 + i as f32 * (h * 0.28);
        out.push(rect(bx - 4.5, y - 3.6, bx + 4.5, y + 3.6));
        out.push(text_c(bx, y, label, 1.25));
    }
    out
}

// ---------------------------------------------------------------------------
// Registry
// ---------------------------------------------------------------------------

static SYMBOLS: LazyLock<Vec<SymbolDef>> = LazyLock::new(build_symbols);

pub fn symbols() -> &'static [SymbolDef] {
    &SYMBOLS
}

pub fn symbol(id: &str) -> Option<&'static SymbolDef> {
    SYMBOLS.iter().find(|s| s.id == id)
}

pub fn symbols_in_category(category: Category) -> Vec<&'static SymbolDef> {
    SYMBOLS
        .iter()
        .filter(|s| s.category == category)
        .collect()
}

pub fn search_symbols(query: &str) -> Vec<&'static SymbolDef> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return SYMBOLS.iter().collect();
    }
    SYMBOLS
        .iter()
        .filter(|s| {
            s.id.to_lowercase().contains(&q)
                || s.name.to_lowercase().contains(&q)
                || s.keywords.to_lowercase().contains(&q)
                || s.cei.to_lowercase().contains(&q)
                || s.tag_prefix.to_lowercase().contains(&q)
        })
        .collect()
}

fn build_symbols() -> Vec<SymbolDef> {
    use Category::*;
    let mut v: Vec<SymbolDef> = Vec::new();

    // ===================== Distribution =====================
    v.push(
        std(
            "rete_bt",
            "Rete pubblica BT",
            Distribution,
            "CEI 3-18",
            "rete enel distributore contatore bt 230 400v grid",
            "G",
            24.0,
            28.0,
            |c| draw_source(c, "~", Some("BT")),
        )
        .with_custom_pins(pins(&[("bottom", 0.0, 14.0)])),
    );
    v.push(
        std(
            "rete_mt",
            "Rete pubblica MT",
            Distribution,
            "CEI 3-18",
            "rete mt media tensione 20kv 15kv pylon",
            "G",
            28.0,
            30.0,
            |c| draw_source(c, "~~~", Some("MT")),
        )
        .with_custom_pins(pins(&[("bottom", 0.0, 15.0)])),
    );
    v.push(std(
        "cabina_consegna",
        "Cabina di consegna MT",
        Distribution,
        "CEI 0-16",
        "cabina consegna mt cabina utente",
        "QF",
        30.0,
        34.0,
        draw_cabina,
    ));
    v.push(std(
        "trasformatore",
        "Trasformatore MT/BT",
        Distribution,
        "CEI 3-18",
        "trasformatore trafo mt bt dyn11 20/0.4kv 15/0.4kv",
        "T",
        30.0,
        36.0,
        |c| draw_transformer(c, "mt_bt"),
    ));
    v.push(std(
        "trasformatore_isolamento",
        "Trasformatore di isolamento",
        Distribution,
        "CEI 3-18",
        "trasformatore isolamento separazione 1:1",
        "T",
        26.0,
        34.0,
        |c| draw_transformer(c, "isolation"),
    ));
    v.push(std(
        "trasformatore_tv",
        "Trasformatore di tensione (TV)",
        Distribution,
        "CEI 3-18",
        "tv ta tensione misura vt",
        "TV",
        24.0,
        30.0,
        |c| draw_transformer(c, "tv_ta"),
    ));
    v.push(std(
        "trasformatore_ta",
        "Trasformatore di corrente (TA)",
        Distribution,
        "CEI 3-18",
        "ta corrente amperometrico ct misura",
        "TA",
        24.0,
        30.0,
        |c| draw_transformer(c, "ta"),
    ));
    v.push(std(
        "generatore",
        "Generatore / alternatore",
        Distribution,
        "CEI 3-18",
        "generatore alternatore gruppo elettrogeno ge",
        "G",
        26.0,
        30.0,
        |c| draw_source(c, "G", Some("~")),
    ));
    v.push(std(
        "gruppo_elettrogeno",
        "Gruppo elettrogeno",
        Distribution,
        "CEI 3-18",
        "ge generatore emergenza diesel motore",
        "GE",
        34.0,
        34.0,
        |c| draw_simple_box(c, "GE", Some("MOTORE")),
    ));
    v.push(std(
        "ups",
        "UPS / gruppo di continuità",
        Distribution,
        "CEI 3-18",
        "ups continuita batteria no-break",
        "UPS",
        30.0,
        34.0,
        |c| draw_simple_box(c, "UPS", Some("AC/DC")),
    ));
    v.push(std(
        "alimentatore_dc",
        "Alimentatore DC 24 V",
        Distribution,
        "CEI 3-18",
        "alimentatore 24vdc power supply ps",
        "PS",
        28.0,
        32.0,
        |c| draw_simple_box(c, "24V DC", Some("AC/DC")),
    ));
    v.push(std(
        "raddrizzatore",
        "Raddrizzatore / caricabatteria",
        Distribution,
        "CEI 3-18",
        "raddrizzatore caricabatteria caricatore",
        "U",
        28.0,
        32.0,
        |c| draw_inverter(c, "rect"),
    ));
    v.push(std(
        "convertitore_dc_dc",
        "Convertitore DC/DC",
        Distribution,
        "CEI 3-18",
        "convertitore dc dc mppt",
        "U",
        28.0,
        32.0,
        |c| draw_inverter(c, "dc"),
    ));
    v.push(std(
        "contatore",
        "Contatore di energia",
        Distribution,
        "CEI 3-20",
        "contatore energia kwh m1 m2 meter",
        "M",
        28.0,
        32.0,
        |c| device_box(c, "kWh", Some("M1")),
    ));
    v.push(std(
        "punto_consegna",
        "Punto di consegna (POD)",
        Distribution,
        "CEI 0-21",
        "pod punto consegna prelievo immissione",
        "POD",
        28.0,
        32.0,
        |c| draw_simple_box(c, "POD", Some("RETE")),
    ));
    v.push(
        std(
            "sbarra_bt",
            "Sbarra principale BT",
            Distribution,
            "CEI 3-15",
            "sbarra busbar bt principale distribuzione",
            "SB",
            60.0,
            12.0,
            |c| draw_busbar(c, "bt"),
        )
        .with_custom_pins({
            let mut p = pins(&[("in", -30.0, 0.0), ("out", 30.0, 0.0)]);
            for i in 0..11 {
                p.push(PinDef {
                    x: -25.0 + i as f32 * 5.0,
                    y: 4.0,
                    name: "tap",
                });
            }
            p
        }),
    );
    v.push(
        std(
            "sbarra_mt",
            "Sbarra MT",
            Distribution,
            "CEI 3-15",
            "sbarra busbar mt media tensione",
            "SB",
            60.0,
            12.0,
            |c| draw_busbar(c, "mt"),
        )
        .with_custom_pins({
            let mut p = pins(&[("in", -30.0, 0.0), ("out", 30.0, 0.0)]);
            for i in 0..11 {
                p.push(PinDef {
                    x: -25.0 + i as f32 * 5.0,
                    y: 4.0,
                    name: "tap",
                });
            }
            p
        }),
    );
    v.push(
        std(
            "sbarra_dc",
            "Sbarra DC (+/−)",
            Distribution,
            "CEI 3-15",
            "sbarra dc busbar fotovoltaico batteria",
            "SB",
            60.0,
            12.0,
            |c| draw_busbar(c, "dc"),
        )
        .with_custom_pins({
            let mut p = pins(&[("in", -30.0, -3.0), ("out", 30.0, -3.0)]);
            for i in 0..9 {
                p.push(PinDef {
                    x: -24.0 + i as f32 * 6.0,
                    y: 4.0,
                    name: "tap",
                });
            }
            p
        }),
    );
    v.push(std(
        "ddi_spi",
        "Dispositivo di interfaccia CEI 0-21 (DDI/SPI)",
        Distribution,
        "CEI 0-21",
        "ddi spi interfaccia cei 0-21 protezione rete",
        "DDI",
        36.0,
        34.0,
        |c| draw_simple_box(c, "DDI / SPI", Some("CEI 0-21")),
    ));
    v.push(std(
        "dispositivo_generale",
        "Dispositivo generale (DG)",
        Distribution,
        "CEI 0-21",
        "dg dispositivo generale utenza",
        "DG",
        18.0,
        30.0,
        |c| draw_breaker(c, 2, BreakerCfg::MCB),
    ));
    v.push(std(
        "dispositivo_generatore",
        "Dispositivo di generatore (DDG)",
        Distribution,
        "CEI 0-21",
        "ddg dispositivo generatore produzione",
        "DDG",
        18.0,
        30.0,
        |c| draw_breaker(c, 2, BreakerCfg::MCB),
    ));
    v.push(std(
        "sezionatore_terra_mt",
        "Sezionatore di terra MT",
        Distribution,
        "CEI 3-19",
        "sezionatore terra mt messa a terra",
        "QS",
        28.0,
        32.0,
        |c| {
            let mut out = draw_isolator(c, 1, false, false);
            out.extend(draw_earth_symbol(&DrawCtx {
                w: c.w,
                h: c.h,
                mode: c.mode,
                element: c.element,
            }));
            out
        },
    ));
    v.push(std(
        "interruttore_mt",
        "Interruttore automatico MT",
        Distribution,
        "CEI 3-19",
        "interruttore automatico mt media tensione",
        "Q",
        28.0,
        32.0,
        draw_mt_breaker,
    ));
    v.push(std(
        "sezionatore_mt",
        "Sezionatore MT",
        Distribution,
        "CEI 3-19",
        "sezionatore mt media tensione",
        "QS",
        28.0,
        32.0,
        draw_mt_isolator,
    ));
    v.push(std(
        "sezionatore_sotto_carico_mt",
        "Sezionatore sotto carico MT",
        Distribution,
        "CEI 3-19",
        "sezionatore sotto carico mt",
        "QS",
        28.0,
        32.0,
        |c| draw_isolator(c, 3, true, false),
    ));
    v.push(std(
        "rele_protezione",
        "Relè di protezione (ANSI 50/51…)",
        Distribution,
        "CEI 0-16",
        "rele protezione 50 51 51n 67 27 59 81 ansi",
        "K",
        32.0,
        32.0,
        |c| draw_simple_box(c, "I> 27/59", Some("ANSI 50/51")),
    ));
    v.push(
        std(
            "commutatore_rete",
            "Commutatore di rete / ATS",
            Distribution,
            "CEI 3-19",
            "ats commutatore rete generatore cambio sorgente",
            "ATS",
            30.0,
            32.0,
            draw_ats,
        )
        .with_custom_pins(pins(&[
            ("in1", -7.8, -16.0),
            ("in2", 7.8, -16.0),
            ("out", 0.0, 16.0),
        ])),
    );
    v.push(std(
        "gruppo_rifasamento",
        "Batteria rifasamento",
        Distribution,
        "CEI 3-16",
        "rifasamento condensatori capacitor kvar cosphi",
        "C",
        28.0,
        32.0,
        draw_capacitor,
    ));
    v.push(std(
        "voltmetro",
        "Voltmetro",
        Distribution,
        "CEI 3-20",
        "voltmetro tensione v misura",
        "V",
        22.0,
        26.0,
        |c| draw_sensor(c, "V", "v"),
    ));
    v.push(std(
        "amperometro",
        "Amperometro",
        Distribution,
        "CEI 3-20",
        "amperometro corrente a misura",
        "A",
        22.0,
        26.0,
        |c| draw_sensor(c, "A", "a"),
    ));
    v.push(std(
        "cosfimetro",
        "Cosfimetro",
        Distribution,
        "CEI 3-20",
        "cosfimetro cosphi",
        "cosφ",
        22.0,
        26.0,
        |c| draw_sensor(c, "cos", "cos"),
    ));
    v.push(std(
        "analizzatore_rete",
        "Analizzatore di rete / multimetro",
        Distribution,
        "CEI 3-20",
        "analizzatore rete multimetro power quality pqm",
        "PQM",
        28.0,
        32.0,
        |c| draw_simple_box(c, "V/A/kW", Some("PQM")),
    ));
    v.push(std(
        "rilevatore_isolamento",
        "Rilevatore di isolamento (IMD)",
        Distribution,
        "IEC 61557-8",
        "imd rilevatore isolamento dc terra",
        "IMD",
        28.0,
        32.0,
        |c| draw_simple_box(c, "Riso", Some("IMD")),
    ));
    v.push(std(
        "spia_tensione",
        "Spia presenza tensione",
        Distribution,
        "CEI 3-20",
        "spia presenza tensione lampada segnalazione",
        "H",
        20.0,
        24.0,
        |c| draw_lamp(c, "normal"),
    ));

    // ===================== Protection =====================
    v.push(
        std(
            "magnetotermico_1p",
            "Magnetotermico 1P",
            Protection,
            "CEI 3-19",
            "magnetotermico automatico mcb 1p unipolare interruttore",
            "Q",
            14.0,
            30.0,
            |c| draw_breaker(c, 1, BreakerCfg::MCB),
        )
        .multi_poles(14.0, 30.0, 1),
    );
    v.push(
        std(
            "magnetotermico_1pn",
            "Magnetotermico 1P+N",
            Protection,
            "CEI 3-19",
            "magnetotermico 1p+n mcb bipolare fase neutro",
            "Q",
            16.0,
            30.0,
            |c| draw_breaker(c, 2, BreakerCfg::MCB),
        )
        .multi_poles(16.0, 30.0, 2),
    );
    v.push(
        std(
            "magnetotermico_2p",
            "Magnetotermico 2P",
            Protection,
            "CEI 3-19",
            "magnetotermico 2p mcb bipolare",
            "Q",
            20.0,
            30.0,
            |c| draw_breaker(c, 2, BreakerCfg::MCB),
        )
        .multi_poles(20.0, 30.0, 2),
    );
    v.push(
        std(
            "magnetotermico_3p",
            "Magnetotermico 3P",
            Protection,
            "CEI 3-19",
            "magnetotermico 3p mcb tripolare trifase",
            "Q",
            24.0,
            30.0,
            |c| draw_breaker(c, 3, BreakerCfg::MCB),
        )
        .multi_poles(24.0, 30.0, 3),
    );
    v.push(
        std(
            "magnetotermico_3pn",
            "Magnetotermico 3P+N",
            Protection,
            "CEI 3-19",
            "magnetotermico 3p+n mcb quadripolare trifase neutro",
            "Q",
            28.0,
            30.0,
            |c| draw_breaker(c, 4, BreakerCfg::MCB),
        )
        .multi_poles(28.0, 30.0, 4),
    );
    v.push(
        std(
            "magnetotermico_4p",
            "Magnetotermico 4P",
            Protection,
            "CEI 3-19",
            "magnetotermico 4p mcb tetrapolare",
            "Q",
            28.0,
            30.0,
            |c| draw_breaker(c, 4, BreakerCfg::MCB),
        )
        .multi_poles(28.0, 30.0, 4),
    );
    v.push(
        std(
            "mtd_1pn",
            "Magnetotermico differenziale 1P+N",
            Protection,
            "CEI 3-19 · CEI 64-8",
            "magnetotermico differenziale rcbo 1p+n 30ma tipo a ac",
            "Q",
            20.0,
            34.0,
            |c| draw_breaker(c, 2, BreakerCfg::RCBO),
        )
        .multi_poles(20.0, 34.0, 2),
    );
    v.push(
        std(
            "mtd_2p",
            "Magnetotermico differenziale 2P",
            Protection,
            "CEI 3-19 · CEI 64-8",
            "magnetotermico differenziale rcbo 2p 30ma tipo a b f",
            "Q",
            22.0,
            34.0,
            |c| draw_breaker(c, 2, BreakerCfg::RCBO),
        )
        .multi_poles(22.0, 34.0, 2),
    );
    v.push(
        std(
            "mtd_3pn",
            "Magnetotermico differenziale 3P+N",
            Protection,
            "CEI 3-19 · CEI 64-8",
            "magnetotermico differenziale rcbo 3p+n 30ma 300ma tipo a b",
            "Q",
            30.0,
            34.0,
            |c| draw_breaker(c, 4, BreakerCfg::RCBO),
        )
        .multi_poles(30.0, 34.0, 4),
    );
    v.push(
        std(
            "mtd_4p",
            "Magnetotermico differenziale 4P",
            Protection,
            "CEI 3-19 · CEI 64-8",
            "magnetotermico differenziale rcbo 4p 30ma 300ma tipo a b",
            "Q",
            32.0,
            34.0,
            |c| draw_breaker(c, 4, BreakerCfg::RCBO),
        )
        .multi_poles(32.0, 34.0, 4),
    );
    v.push(
        std(
            "differenziale_2p",
            "Differenziale puro 2P",
            Protection,
            "CEI 3-19 · CEI 64-8",
            "differenziale puro rcd rccb 2p 30ma tipo a ac b",
            "Q",
            22.0,
            34.0,
            |c| draw_breaker(c, 2, BreakerCfg::RCD),
        )
        .multi_poles(22.0, 34.0, 2),
    );
    v.push(
        std(
            "differenziale_4p",
            "Differenziale puro 4P",
            Protection,
            "CEI 3-19 · CEI 64-8",
            "differenziale puro rcd rccb 4p 30ma 300ma tipo a ac b",
            "Q",
            32.0,
            34.0,
            |c| draw_breaker(c, 4, BreakerCfg::RCD),
        )
        .multi_poles(32.0, 34.0, 4),
    );
    v.push(
        std(
            "mccb_3p",
            "Interruttore automatico scatolato 3P",
            Protection,
            "CEI 3-19 · CEI 60947-2",
            "mccb scatolato automatico 3p 160 250 400 630a",
            "Q",
            26.0,
            34.0,
            |c| draw_breaker(c, 3, BreakerCfg::MCCB),
        )
        .multi_poles(26.0, 34.0, 3),
    );
    v.push(
        std(
            "mccb_4p",
            "Interruttore automatico scatolato 4P",
            Protection,
            "CEI 3-19 · CEI 60947-2",
            "mccb scatolato automatico 4p 160 250 400 630a",
            "Q",
            32.0,
            34.0,
            |c| draw_breaker(c, 4, BreakerCfg::MCCB),
        )
        .multi_poles(32.0, 34.0, 4),
    );
    v.push(
        std(
            "acb_3p",
            "Interruttore automatico aperto 3P",
            Protection,
            "CEI 3-19 · CEI 60947-2",
            "acb interruttore aperto aria 3p 2000a",
            "Q",
            28.0,
            36.0,
            |c| draw_breaker(c, 3, BreakerCfg::ACB),
        )
        .multi_poles(28.0, 36.0, 3),
    );
    v.push(
        std(
            "acb_4p",
            "Interruttore automatico aperto 4P",
            Protection,
            "CEI 3-19 · CEI 60947-2",
            "acb interruttore aperto aria 4p 2000a",
            "Q",
            34.0,
            36.0,
            |c| draw_breaker(c, 4, BreakerCfg::ACB),
        )
        .multi_poles(34.0, 36.0, 4),
    );
    v.push(
        std(
            "fusibile_1p",
            "Fusibile 1P (gG/aM)",
            Protection,
            "CEI 3-19",
            "fusibile 1p gg am cartuccia protezione",
            "F",
            14.0,
            28.0,
            |c| draw_fuse(c, 1, false, false),
        )
        .multi_poles(14.0, 28.0, 1),
    );
    v.push(
        std(
            "fusibile_3p",
            "Fusibile 3P",
            Protection,
            "CEI 3-19",
            "fusibile 3p gg am trifase",
            "F",
            24.0,
            28.0,
            |c| draw_fuse(c, 3, false, false),
        )
        .multi_poles(24.0, 28.0, 3),
    );
    v.push(
        std(
            "fusibile_nh",
            "Fusibile NH / cartuccia",
            Protection,
            "CEI 3-19 · CEI 60269",
            "fusibile nh00 nh1 cartuccia 125a 250a 400a",
            "F",
            16.0,
            30.0,
            |c| draw_fuse(c, 1, true, false),
        )
        .multi_poles(16.0, 30.0, 1),
    );
    v.push(
        std(
            "fusibile_fotovoltaico",
            "Fusibile fotovoltaico (gPV)",
            Photovoltaic,
            "CEI 82-25 · IEC 60269-6",
            "fusibile gpv fotovoltaico stringa dc 1000v 1500v",
            "F",
            16.0,
            30.0,
            |c| draw_fuse(c, 1, false, true),
        )
        .multi_poles(16.0, 30.0, 1),
    );
    v.push(std(
        "sezionatore_1p",
        "Sezionatore 1P",
        Protection,
        "CEI 3-19",
        "sezionatore 1p interruttore blocco",
        "Q",
        14.0,
        28.0,
        |c| draw_isolator(c, 1, false, false),
    ));
    v.push(
        std(
            "sezionatore_2p",
            "Sezionatore 2P",
            Protection,
            "CEI 3-19",
            "sezionatore 2p bipolare",
            "Q",
            20.0,
            28.0,
            |c| draw_isolator(c, 2, false, false),
        )
        .multi_poles(20.0, 28.0, 2),
    );
    v.push(
        std(
            "sezionatore_3p",
            "Sezionatore 3P",
            Protection,
            "CEI 3-19",
            "sezionatore 3p tripolare",
            "Q",
            24.0,
            28.0,
            |c| draw_isolator(c, 3, false, false),
        )
        .multi_poles(24.0, 28.0, 3),
    );
    v.push(
        std(
            "sezionatore_4p",
            "Sezionatore 4P",
            Protection,
            "CEI 3-19",
            "sezionatore 4p tetrapolare",
            "Q",
            28.0,
            28.0,
            |c| draw_isolator(c, 4, false, false),
        )
        .multi_poles(28.0, 28.0, 4),
    );
    v.push(
        std(
            "sezionatore_sotto_carico",
            "Sezionatore sotto carico 3P",
            Protection,
            "CEI 3-19",
            "sezionatore sotto carico 3p interruttore manovra",
            "Q",
            24.0,
            30.0,
            |c| draw_isolator(c, 3, true, false),
        )
        .multi_poles(24.0, 30.0, 3),
    );
    v.push(
        std(
            "ims",
            "Interruttore di manovra sezionatore (IMS)",
            Protection,
            "CEI 3-19",
            "ims interruttore manovra sezionatore",
            "Q",
            24.0,
            30.0,
            |c| draw_isolator(c, 3, true, false),
        )
        .multi_poles(24.0, 30.0, 3),
    );
    v.push(
        std(
            "sezionatore_fusibile",
            "Sezionatore portafusibili 3P",
            Protection,
            "CEI 3-19",
            "sezionatore portafusibili fusibili 3p combinato",
            "Q",
            26.0,
            32.0,
            |c| draw_fused_switch(c, 3),
        )
        .multi_poles(26.0, 32.0, 3),
    );
    v.push(
        std(
            "sezionatore_emergenza",
            "Sezionatore di emergenza",
            Protection,
            "CEI 3-19",
            "sezionatore emergenza fungo rosso",
            "Q",
            24.0,
            30.0,
            |c| draw_isolator(c, 3, false, true),
        )
        .multi_poles(24.0, 30.0, 3),
    );
    v.push(
        std(
            "contattore_3p",
            "Contattore di potenza 3P",
            Protection,
            "CEI 3-19",
            "contattore teleruttore 3p km potenza",
            "KM",
            26.0,
            32.0,
            |c| draw_breaker(c, 3, BreakerCfg::CONTACTOR),
        )
        .multi_poles(26.0, 32.0, 3),
    );
    v.push(
        std(
            "contattore_4p",
            "Contattore 4P",
            Protection,
            "CEI 3-19",
            "contattore teleruttore 4p km",
            "KM",
            32.0,
            32.0,
            |c| draw_breaker(c, 4, BreakerCfg::CONTACTOR),
        )
        .multi_poles(32.0, 32.0, 4),
    );
    v.push(std(
        "contattore_ausiliario",
        "Contattore ausiliario",
        Protection,
        "CEI 3-19",
        "contattore ausiliario ka rele",
        "KA",
        18.0,
        28.0,
        |c| draw_pole_switch(c, 1, false, false, true),
    ));
    v.push(
        std(
            "rele_termico",
            "Relè termico (sovraccarico)",
            Protection,
            "CEI 3-19",
            "rele termico sovraccarico bimetallico f overload",
            "F",
            24.0,
            30.0,
            |c| draw_thermal_relay(c, 3),
        )
        .multi_poles(24.0, 30.0, 3),
    );
    v.push(
        std(
            "protezione_motore",
            "Interruttore di protezione motore (MPCB)",
            Protection,
            "CEI 3-19",
            "protezione motore mpcb magnetotermico motore",
            "Q",
            24.0,
            32.0,
            |c| draw_breaker(c, 3, BreakerCfg::MOTOR),
        )
        .multi_poles(24.0, 32.0, 3),
    );
    v.push(std(
        "avviatore_motore",
        "Avviatore diretto motore (KM+F)",
        Protection,
        "CEI 3-19",
        "avviatore diretto motore starter contattore termico",
        "QM",
        28.0,
        36.0,
        |c| {
            let mut out = draw_breaker(c, 3, BreakerCfg::CONTACTOR);
            out.push(rect(-c.w * 0.36, 2.0, c.w * 0.36, 8.0));
            out.push(text_c(0.0, 5.0, "KM+F", 1.7));
            out
        },
    ));
    v.push(std(
        "soft_starter",
        "Soft starter",
        Protection,
        "CEI 3-19",
        "soft starter avviatore progressivo",
        "U",
        28.0,
        32.0,
        |c| draw_simple_box(c, "SOFT", Some("START")),
    ));
    v.push(std(
        "vfd",
        "Variatore di velocità (VFD)",
        Protection,
        "CEI 3-19",
        "vfd inverter motore variatore frequenza drives",
        "U",
        30.0,
        34.0,
        |c| draw_simple_box(c, "VFD", Some("~=/~")),
    ));
    v.push(std(
        "spd_tipo1",
        "Scaricatore SPD Tipo 1",
        Protection,
        "CEI 64-8/443 · IEC 61643",
        "spd tipo 1 scaricatore sovratensione fulmini",
        "F",
        26.0,
        32.0,
        |c| draw_spd(c, "T1"),
    ));
    v.push(std(
        "spd_tipo2",
        "Scaricatore SPD Tipo 2",
        Protection,
        "CEI 64-8/443 · IEC 61643",
        "spd tipo 2 scaricatore sovratensione",
        "F",
        26.0,
        32.0,
        |c| draw_spd(c, "T2"),
    ));
    v.push(std(
        "spd_tipo12",
        "Scaricatore SPD Tipo 1+2",
        Protection,
        "CEI 64-8/443 · IEC 61643",
        "spd tipo 1+2 combinato scaricatore",
        "F",
        26.0,
        32.0,
        |c| draw_spd(c, "T1+2"),
    ));
    v.push(std(
        "spd_tipo3",
        "Scaricatore SPD Tipo 3",
        Protection,
        "CEI 64-8/443 · IEC 61643",
        "spd tipo 3 scaricatore",
        "F",
        26.0,
        32.0,
        |c| draw_spd(c, "T3"),
    ));
    v.push(std(
        "spd_dc",
        "Scaricatore SPD lato DC",
        Protection,
        "CEI 82-25 · CLC/TS 51643-32",
        "spd dc fotovoltaico scaricatore stringa",
        "SPD",
        26.0,
        32.0,
        |c| draw_spd(c, "DC"),
    ));
    v.push(std(
        "spd_con_fusibile",
        "Gruppo SPD con fusibile",
        Protection,
        "CEI 64-8/443",
        "spd fusibile gruppo scaricatore",
        "SPD",
        34.0,
        34.0,
        |c| draw_spd_with_fuse(c, "SPD"),
    ));
    v.push(std(
        "bobina_sgancio",
        "Bobina di sgancio / shunt trip",
        Protection,
        "CEI 3-19",
        "bobina sgancio shunt trip apertura",
        "Y",
        20.0,
        28.0,
        |c| draw_coil(c, "Y"),
    ));
    v.push(std(
        "bobina_chiusura",
        "Bobina di chiusura",
        Protection,
        "CEI 3-19",
        "bobina chiusura",
        "Y",
        20.0,
        28.0,
        |c| draw_coil(c, "Y"),
    ));
    v.push(std(
        "contatto_ausiliario",
        "Contatto ausiliario",
        Protection,
        "CEI 3-19",
        "contatto ausiliario 11-12 13-14 21-22",
        "Q",
        16.0,
        26.0,
        |c| draw_contact(c, false),
    ));
    v.push(std(
        "segnale_scatto",
        "Segnalatore di scatto",
        Protection,
        "CEI 3-19",
        "segnale scatto trip indicatore",
        "S",
        20.0,
        26.0,
        |c| draw_simple_box(c, "TRIP", None),
    ));
    v.push(std(
        "rele_tensione",
        "Relè di controllo tensione",
        Protection,
        "CEI 3-19",
        "rele tensione minima massima controllo",
        "KV",
        26.0,
        30.0,
        |c| draw_simple_box(c, "U<>", None),
    ));
    v.push(std(
        "rele_mancanza_fase",
        "Relè mancanza fase / sequenza",
        Protection,
        "CEI 3-19",
        "rele mancanza fase sequenza asimmetria",
        "KPF",
        28.0,
        30.0,
        |c| draw_simple_box(c, "3~ OK", None),
    ));
    v.push(std(
        "rele_priorita_carichi",
        "Relè di priorità carichi",
        Protection,
        "CEI 3-19",
        "rele priorita carichi load shedding",
        "KLC",
        28.0,
        30.0,
        |c| draw_simple_box(c, "PRIOR", None),
    ));
    v.push(std(
        "afdd",
        "Rilevatore di archi AFDD",
        Protection,
        "CEI 64-8",
        "afdd rilevatore archi serie",
        "Q",
        22.0,
        32.0,
        |c| {
            let mut out = draw_breaker(c, 1, BreakerCfg::MCB);
            out.push(poly(vec![[-3.0, 4.0], [0.0, -2.0], [3.0, 4.0]]));
            out
        },
    ));
    v.push(std(
        "pulsante_emergenza",
        "Pulsante di emergenza (fungo NC)",
        Protection,
        "CEI 3-19",
        "pulsante emergenza fungo e-stop nc",
        "SB",
        22.0,
        30.0,
        draw_emergency_button,
    ));
    v.push(std(
        "sezionatore_batteria",
        "Sezionatore batteria DC",
        Protection,
        "CEI 82-25",
        "sezionatore batteria dc accumulo",
        "Q",
        20.0,
        28.0,
        |c| draw_isolator(c, 2, false, false),
    ));

    // ===================== Photovoltaic =====================
    v.push(
        std(
            "modulo_fotovoltaico",
            "Modulo fotovoltaico",
            Photovoltaic,
            "CEI 82-25 · IEC 60364-7-712",
            "pannello modulo fotovoltaico pv solar",
            "PV",
            28.0,
            30.0,
            |c| draw_pv_panel(c, false),
        )
        .with_custom_pins(pins(&[
            ("+", -3.0, 15.0),
            ("−", 3.0, 15.0),
        ])),
    );
    v.push(
        std(
            "stringa_fotovoltaica",
            "Stringa / campo fotovoltaico",
            Photovoltaic,
            "CEI 82-25 · IEC TS 62548",
            "stringa campo fotovoltaico array pv",
            "PV",
            34.0,
            32.0,
            |c| draw_pv_panel(c, true),
        )
        .with_custom_pins(pins(&[
            ("+", -3.0, 16.0),
            ("−", 3.0, 16.0),
        ])),
    );
    v.push(std(
        "quadro_dc",
        "Quadro DC / string box",
        Photovoltaic,
        "CEI 82-25",
        "quadro dc string box combinatore fotovoltaico",
        "QDC",
        32.0,
        34.0,
        |c| draw_simple_box(c, "QUADRO DC", Some("+/−")),
    ));
    v.push(std(
        "sezionatore_dc",
        "Sezionatore DC",
        Photovoltaic,
        "CEI 82-25 · IEC 60947-3",
        "sezionatore dc fotovoltaico isolatore",
        "Q",
        22.0,
        28.0,
        |c| {
            let mut out = draw_isolator(c, 2, false, false);
            out.push(text_c(0.0, -c.h * 0.5 + 3.4, "+  −", 1.8));
            out
        },
    ));
    v.push(std(
        "interruttore_dc",
        "Interruttore automatico DC",
        Photovoltaic,
        "CEI 82-25 · IEC 60947-2",
        "interruttore automatico dc magnetotermico fotovoltaico",
        "Q",
        22.0,
        30.0,
        |c| draw_breaker(c, 2, BreakerCfg::DC),
    ));
    v.push(
        std(
            "inverter_fv_monofase",
            "Inverter fotovoltaico monofase",
            Photovoltaic,
            "CEI 0-21 · CEI 82-25",
            "inverter fotovoltaico monofase 1~ pv",
            "INV",
            32.0,
            36.0,
            |c| draw_inverter(c, "pv1"),
        )
        .with_custom_pins(pins(&[
            ("dc+", -5.8, -18.0),
            ("dc-", 5.8, -18.0),
            ("ac", 0.0, 18.0),
        ])),
    );
    v.push(
        std(
            "inverter_fv_trifase",
            "Inverter fotovoltaico trifase",
            Photovoltaic,
            "CEI 0-21 · CEI 82-25",
            "inverter fotovoltaico trifase 3~ pv",
            "INV",
            32.0,
            36.0,
            |c| draw_inverter(c, "pv3"),
        )
        .with_custom_pins(pins(&[
            ("dc+", -5.8, -18.0),
            ("dc-", 5.8, -18.0),
            ("ac", 0.0, 18.0),
        ])),
    );
    v.push(
        std(
            "inverter_ibrido",
            "Inverter ibrido (FV + batteria)",
            Photovoltaic,
            "CEI 0-21 · CEI 82-25",
            "inverter ibrido fotovoltaico batteria accumulo",
            "INV",
            36.0,
            38.0,
            |c| draw_inverter(c, "hybrid"),
        )
        .with_custom_pins(pins(&[
            ("pv+", -6.0, -19.0),
            ("pv-", -1.5, -19.0),
            ("ac", 0.0, 19.0),
            ("bat", 18.0, 0.0),
        ])),
    );
    v.push(
        std(
            "inverter_batteria",
            "Inverter batteria (AC coupled)",
            Photovoltaic,
            "CEI 0-21",
            "inverter batteria ac coupled retrofit accumulo",
            "INV",
            32.0,
            36.0,
            |c| draw_inverter(c, "battery"),
        )
        .with_custom_pins(pins(&[
            ("ac", 0.0, -18.0),
            ("bat", 0.0, 18.0),
        ])),
    );
    v.push(std(
        "batteria",
        "Batteria / accumulo",
        Photovoltaic,
        "CEI 82-25",
        "batteria accumulo litio bess storage",
        "BAT",
        28.0,
        32.0,
        |c| draw_battery(c, false),
    ));
    v.push(std(
        "banco_batterie",
        "Banco batterie / rack con BMS",
        Photovoltaic,
        "CEI 82-25",
        "banco batterie rack bms accumulo",
        "BAT",
        32.0,
        38.0,
        |c| draw_battery(c, true),
    ));
    v.push(std(
        "bms",
        "Battery management system (BMS)",
        Photovoltaic,
        "CEI 82-25",
        "bms battery management system",
        "BMS",
        28.0,
        30.0,
        |c| draw_simple_box(c, "BMS", None),
    ));
    v.push(std(
        "ottimizzatore",
        "Ottimizzatore di potenza / diodo",
        Photovoltaic,
        "CEI 82-25",
        "ottimizzatore potenza diodo bypass pv",
        "OPT",
        24.0,
        26.0,
        |c| draw_simple_box(c, "OPT", Some("DC/DC")),
    ));
    v.push(std(
        "carico_backup",
        "Carichi di emergenza / backup",
        Photovoltaic,
        "CEI 0-21",
        "carichi backup emergenza isola",
        "QB",
        28.0,
        30.0,
        |c| draw_simple_box(c, "BACKUP", Some("CARICHI")),
    ));
    v.push(std(
        "contatore_produzione",
        "Contatore di produzione (M2)",
        Photovoltaic,
        "CEI 0-21 · ARERA 361/2023",
        "contatore produzione m2 fotovoltaico",
        "M2",
        28.0,
        32.0,
        |c| device_box(c, "kWh", Some("M2")),
    ));
    v.push(std(
        "contatore_scambio",
        "Contatore di scambio (M1)",
        Photovoltaic,
        "CEI 0-21",
        "contatore scambio m1 rete enel",
        "M1",
        28.0,
        32.0,
        |c| device_box(c, "kWh", Some("M1")),
    ));
    v.push(std(
        "spi_cei021",
        "Protezione di interfaccia SPI (CEI 0-21)",
        Photovoltaic,
        "CEI 0-21",
        "spi protezione interfaccia 27 59 81 81u cei 0-21",
        "SPI",
        34.0,
        34.0,
        |c| draw_simple_box(c, "SPI", Some("27/59/81")),
    ));
    v.push(std(
        "combinatore_stringhe",
        "Combinatore di stringhe",
        Photovoltaic,
        "CEI 82-25",
        "combinatore stringhe string box",
        "QS",
        32.0,
        32.0,
        |c| draw_simple_box(c, "STRINGHE", Some("COMBINATORE")),
    ));
    v.push(std(
        "diodo",
        "Diodo",
        Photovoltaic,
        "CEI 3-16",
        "diodo blocco bypass",
        "V",
        20.0,
        26.0,
        draw_diode,
    ));

    // ===================== Loads =====================
    v.push(std(
        "lampada",
        "Lampada / punto luce",
        Loads,
        "CEI 3-20 · CEI 3-23",
        "lampada luce punto luce plafone",
        "L",
        22.0,
        26.0,
        |c| draw_lamp(c, "normal"),
    ));
    v.push(std(
        "lampada_parete",
        "Lampada a parete / applique",
        Loads,
        "CEI 3-20",
        "lampada parete applique",
        "L",
        22.0,
        26.0,
        |c| draw_lamp(c, "wall"),
    ));
    v.push(std(
        "plafoniera",
        "Plafoniera / pannello LED",
        Loads,
        "CEI 3-20",
        "plafoniera pannello led illuminazione",
        "L",
        26.0,
        28.0,
        |c| draw_lamp(c, "panel"),
    ));
    v.push(std(
        "faro",
        "Faro / proiettore",
        Loads,
        "CEI 3-20",
        "faro proiettore spot led",
        "L",
        22.0,
        28.0,
        |c| draw_lamp(c, "faro"),
    ));
    v.push(std(
        "striscia_led",
        "Striscia LED",
        Loads,
        "CEI 3-20",
        "striscia led led strip",
        "L",
        26.0,
        26.0,
        |c| draw_lamp(c, "strip"),
    ));
    v.push(std(
        "lampada_emergenza",
        "Lampada di emergenza",
        Loads,
        "CEI 3-20 · CEI 64-8",
        "lampada emergenza illuminazione sicurezza",
        "LE",
        24.0,
        28.0,
        |c| draw_lamp(c, "emergency"),
    ));
    v.push(std(
        "insegna_uscita",
        "Insegna di uscita / exit",
        Loads,
        "CEI 3-20",
        "insegna uscita exit segnale",
        "LE",
        26.0,
        28.0,
        |c| draw_lamp(c, "exit"),
    ));
    for (id, name, label, kw) in [
        ("presa_10a", "Presa 2P+T 10A", "10A", "presa 10a 2p+t civile"),
        ("presa_16a", "Presa 2P+T 16A", "16A", "presa 16a 2p+t civile"),
        ("presa_schuko", "Presa Schuko", "SCH", "presa schuko cee 7/4"),
        ("presa_bipasso", "Presa bipasso 10/16A", "BIP", "presa bipasso 10 16 civile"),
    ] {
        v.push(
            std(
                id,
                name,
                Loads,
                "CEI 3-23",
                kw,
                "P",
                24.0,
                26.0,
                match id {
                    "presa_10a" => (|c| draw_socket(c, "10A", false)) as DrawFn,
                    "presa_16a" => |c| draw_socket(c, "16A", false),
                    "presa_schuko" => |c| draw_socket(c, "SCH", false),
                    _ => |c| draw_socket(c, "BIP", false),
                },
            )
            .with_pins(
                two_pins(26.0),
                pins(&[("L", 0.0, -13.0), ("N", 0.0, 13.0), ("PE", 12.0, 0.0)]),
            ),
        );
        let _ = label;
    }
    for (id, name, label, kw) in [
        (
            "presa_3pt",
            "Presa industriale 3P+T 16/32A",
            "3P+T",
            "presa industriale cee 3p+t 16a 32a trifase",
        ),
        (
            "presa_3pnt",
            "Presa industriale 3P+N+T 16/32A",
            "3P+N+T",
            "presa industriale cee 3p+n+t 16a 32a trifase",
        ),
        (
            "presa_cee63",
            "Presa industriale CEE 63A",
            "63A",
            "presa cee 63a industriale",
        ),
        (
            "presa_interbloccata",
            "Presa interbloccata con sezionatore",
            "INT",
            "presa interbloccata sezionatore sicurezza",
        ),
        ("presa_usb", "Presa USB", "USB", "presa usb ricarica"),
        ("presa_tv", "Presa antenna TV", "TV", "presa antenna tv coassiale"),
        (
            "presa_telefono",
            "Presa telefonica",
            "TEL",
            "presa telefonica rj11",
        ),
        ("presa_dati", "Presa dati RJ45", "RJ45", "presa dati rete rj45 edp"),
    ] {
        v.push(
            std(
                id,
                name,
                Loads,
                "CEI 3-23",
                kw,
                "P",
                24.0,
                26.0,
                match id {
                    "presa_3pt" => (|c| draw_socket(c, "3P+T", true)) as DrawFn,
                    "presa_3pnt" => |c| draw_socket(c, "3P+N+T", true),
                    "presa_cee63" => |c| draw_socket(c, "63A", true),
                    "presa_interbloccata" => |c| {
                        let mut out = draw_socket(c, "INT", true);
                        out.push(rect(-9.0, -8.0, 9.0, 8.0));
                        out
                    },
                    "presa_usb" => |c| draw_socket(c, "USB", false),
                    "presa_tv" => |c| draw_socket(c, "TV", false),
                    "presa_telefono" => |c| draw_socket(c, "TEL", false),
                    _ => |c| draw_socket(c, "RJ45", false),
                },
            )
            .with_pins(
                two_pins(26.0),
                pins(&[
                    ("L", 0.0, -13.0),
                    ("N", 0.0, 13.0),
                    ("PE", 12.0, 0.0),
                ]),
            ),
        );
        let _ = label;
    }
    v.push(std(
        "motore_monofase",
        "Motore monofase",
        Loads,
        "CEI 3-18",
        "motore monofase 1~ m",
        "M",
        26.0,
        30.0,
        |c| draw_motor(c, "single"),
    ));
    v.push(
        std(
            "motore_trifase",
            "Motore trifase",
            Loads,
            "CEI 3-18",
            "motore trifase 3~ m asincrono",
            "M",
            26.0,
            30.0,
            |c| draw_motor(c, "three"),
        )
        .with_custom_pins(pins(&[
            ("U", -5.0, -15.0),
            ("V", 0.0, -15.0),
            ("W", 5.0, -15.0),
            ("PE", 0.0, 15.0),
        ])),
    );
    v.push(std(
        "motore_freno",
        "Motore con freno",
        Loads,
        "CEI 3-18",
        "motore freno brake",
        "M",
        28.0,
        30.0,
        |c| draw_motor(c, "brake"),
    ));
    v.push(std(
        "pompa",
        "Pompa",
        Loads,
        "CEI 3-18",
        "pompa circolatore",
        "M",
        26.0,
        30.0,
        |c| draw_motor(c, "pump"),
    ));
    v.push(std(
        "ventilatore",
        "Ventilatore",
        Loads,
        "CEI 3-18",
        "ventilatore fan estrazione",
        "M",
        26.0,
        30.0,
        |c| draw_motor(c, "fan"),
    ));
    v.push(std(
        "compressore",
        "Compressore",
        Loads,
        "CEI 3-18",
        "compressore aria",
        "M",
        26.0,
        30.0,
        |c| draw_motor(c, "compressor"),
    ));
    v.push(std(
        "condizionatore",
        "Condizionatore / split",
        Loads,
        "CEI 3-23",
        "condizionatore split aria condizionata clima",
        "AC",
        26.0,
        28.0,
        |c| draw_appliance(c, "CLIMA", None, "hvac"),
    ));
    v.push(std(
        "uta",
        "Unità trattamento aria (UTA)",
        Loads,
        "CEI 3-18",
        "uta unita trattamento aria ahU",
        "UTA",
        28.0,
        30.0,
        |c| draw_appliance(c, "UTA", None, "fan"),
    ));
    v.push(std(
        "caldaia",
        "Caldaia / scaldabagno",
        Loads,
        "CEI 3-23",
        "caldaia scaldabagno boiler",
        "B",
        26.0,
        28.0,
        |c| draw_appliance(c, "CALDAIA", None, "boiler"),
    ));
    v.push(std(
        "piano_cottura",
        "Piano cottura",
        Loads,
        "CEI 3-23",
        "piano cottura induzione cucina",
        "PC",
        26.0,
        28.0,
        |c| draw_appliance(c, "", None, "cooker"),
    ));
    v.push(std(
        "forno",
        "Forno",
        Loads,
        "CEI 3-23",
        "forno elettrico",
        "FN",
        26.0,
        28.0,
        |c| draw_appliance(c, "", None, "oven"),
    ));
    v.push(std(
        "lavatrice",
        "Lavatrice / lavastoviglie",
        Loads,
        "CEI 3-23",
        "lavatrice lavastoviglie lavaggio",
        "LV",
        26.0,
        28.0,
        |c| draw_appliance(c, "", None, "washer"),
    ));
    v.push(std(
        "wallbox",
        "Wallbox / colonnina ricarica EV",
        Loads,
        "CEI 64-8 · IEC 61851",
        "wallbox colonnina ricarica auto elettrica ev",
        "EV",
        28.0,
        32.0,
        |c| draw_appliance(c, "WALLBOX", None, "ev"),
    ));
    v.push(std(
        "ascensore",
        "Ascensore / montacarichi",
        Loads,
        "CEI 3-18",
        "ascensore montacarichi lift",
        "E",
        26.0,
        28.0,
        |c| draw_appliance(c, "", None, "lift"),
    ));
    v.push(std(
        "cancello",
        "Cancello automatico",
        Loads,
        "CEI 3-18",
        "cancello automatico gate motore",
        "M",
        26.0,
        28.0,
        |c| draw_appliance(c, "", None, "gate"),
    ));
    v.push(std(
        "carico_generico",
        "Carico generico",
        Loads,
        "CEI 3-15",
        "carico generico utilizzatore",
        "R",
        24.0,
        26.0,
        |c| draw_appliance(c, "", None, "generic"),
    ));
    v.push(std(
        "resistenza",
        "Resistenza / stufa",
        Loads,
        "CEI 3-16",
        "resistenza stufa riscaldamento",
        "E",
        22.0,
        28.0,
        draw_resistor,
    ));
    v.push(std(
        "fancoil",
        "Fancoil / ventilconvettore",
        Loads,
        "CEI 3-18",
        "fancoil ventilconvettore",
        "FC",
        26.0,
        28.0,
        |c| draw_motor(c, "fancoil"),
    ));
    v.push(std(
        "pompa_calore",
        "Pompa di calore",
        Loads,
        "CEI 3-18",
        "pompa calore pdc heat pump",
        "PDC",
        28.0,
        30.0,
        |c| draw_appliance(c, "PDC", None, "heatpump"),
    ));
    v.push(std(
        "segnapasso",
        "Lampada segnapasso",
        Loads,
        "CEI 3-23",
        "segnapasso lampada passo",
        "L",
        22.0,
        26.0,
        |c| draw_lamp(c, "emergency"),
    ));

    // ===================== Civil controls =====================
    v.push(std(
        "interruttore_unipolare",
        "Interruttore unipolare",
        CivilControls,
        "CEI 3-19 · CEI 3-23",
        "interruttore unipolare luce 1 via",
        "S",
        20.0,
        26.0,
        |c| draw_pole_switch(c, 1, false, false, false),
    ));
    v.push(
        std(
            "interruttore_bipolare",
            "Interruttore bipolare",
            CivilControls,
            "CEI 3-19 · CEI 3-23",
            "interruttore bipolare fase neutro",
            "S",
            20.0,
            26.0,
            |c| draw_pole_switch(c, 2, false, false, false),
        )
        .multi_poles(20.0, 26.0, 2),
    );
    v.push(
        std(
            "deviatore",
            "Deviatore",
            CivilControls,
            "CEI 3-19 · CEI 3-23",
            "deviatore due vie 2 punti luce",
            "S",
            22.0,
            26.0,
            draw_deviatore,
        )
        .with_custom_pins(pins(&[
            ("com", 0.0, -13.0),
            ("l", -5.28, 13.0),
            ("r", 5.28, 13.0),
        ])),
    );
    v.push(
        std(
            "invertitore",
            "Invertitore",
            CivilControls,
            "CEI 3-19 · CEI 3-23",
            "invertitore quattro vie 3 punti luce",
            "S",
            24.0,
            26.0,
            draw_invertitore,
        )
        .with_custom_pins(pins(&[
            ("a1", -5.52, -13.0),
            ("b1", 5.52, -13.0),
            ("a2", -5.52, 13.0),
            ("b2", 5.52, 13.0),
        ])),
    );
    v.push(std(
        "pulsante_na",
        "Pulsante NA",
        CivilControls,
        "CEI 3-19 · CEI 3-23",
        "pulsante na normalmente aperto campanello",
        "SB",
        20.0,
        26.0,
        |c| draw_push_button(c, false),
    ));
    v.push(std(
        "pulsante_nc",
        "Pulsante NC",
        CivilControls,
        "CEI 3-19",
        "pulsante nc normalmente chiuso",
        "SB",
        20.0,
        26.0,
        |c| draw_push_button(c, true),
    ));
    v.push(std(
        "pulsante_con_spia",
        "Pulsante con spia",
        CivilControls,
        "CEI 3-20",
        "pulsante spia luminoso",
        "SB",
        22.0,
        28.0,
        |c| {
            let mut out = draw_push_button(c, false);
            out.push(circle(6.0, -7.0, 1.8));
            out
        },
    ));
    v.push(std(
        "rele_passo_passo",
        "Relè passo-passo",
        CivilControls,
        "CEI 3-19",
        "rele passo passo step relay",
        "K",
        28.0,
        30.0,
        |c| draw_simple_box(c, "PASSO", None),
    ));
    v.push(std(
        "rele",
        "Relè / relè ausiliario",
        CivilControls,
        "CEI 3-19",
        "rele ausiliario k",
        "K",
        20.0,
        28.0,
        |c| draw_coil(c, "K"),
    ));
    v.push(std(
        "temporizzatore",
        "Temporizzatore",
        CivilControls,
        "CEI 3-19",
        "temporizzatore timer",
        "KT",
        24.0,
        30.0,
        |c| {
            let mut out = draw_coil(c, "KT");
            out.push(circle(0.0, 0.0, 3.2));
            out.push(line([0.0, 0.0], [1.8, -1.6]));
            out.push(line([0.0, 0.0], [0.0, -2.0]));
            out
        },
    ));
    v.push(std(
        "interruttore_crepuscolare",
        "Interruttore crepuscolare",
        CivilControls,
        "CEI 3-19",
        "crepuscolare fotocellula luce",
        "S",
        24.0,
        28.0,
        |c| draw_sensor(c, "CREP", "light"),
    ));
    v.push(std(
        "sensore_movimento",
        "Sensore di movimento (PIR)",
        CivilControls,
        "CEI 3-19",
        "sensore movimento pir presenza",
        "S",
        24.0,
        28.0,
        |c| draw_sensor(c, "PIR", "motion"),
    ));
    v.push(std(
        "fotocellula",
        "Fotocellula / sensore luminosità",
        CivilControls,
        "CEI 3-19",
        "fotocellula luminosita lux",
        "S",
        24.0,
        28.0,
        |c| draw_sensor(c, "LUX", "light"),
    ));
    v.push(std(
        "dimmer",
        "Dimmer / regolatore luce",
        CivilControls,
        "CEI 3-19",
        "dimmer regolatore luminosita",
        "S",
        24.0,
        28.0,
        |c| {
            let mut out = draw_pole_switch(c, 1, false, false, false);
            out.push(line([-4.0, 8.0], [4.0, 4.0]));
            out
        },
    ));
    v.push(std(
        "campanello",
        "Campanello",
        CivilControls,
        "CEI 3-20",
        "campanello bell",
        "H",
        22.0,
        26.0,
        |c| draw_bell(c, false),
    ));
    v.push(std(
        "ronzatore",
        "Ronzatore / cicalino",
        CivilControls,
        "CEI 3-20",
        "ronzatore cicalino buzzer",
        "H",
        22.0,
        26.0,
        |c| draw_bell(c, true),
    ));
    v.push(std(
        "citofono",
        "Citofono",
        CivilControls,
        "CEI 3-23",
        "citofono audio",
        "C",
        26.0,
        30.0,
        |c| draw_intercom(c, false),
    ));
    v.push(std(
        "videocitofono",
        "Videocitofono",
        CivilControls,
        "CEI 3-23",
        "videocitofono video",
        "C",
        26.0,
        32.0,
        |c| draw_intercom(c, true),
    ));
    v.push(std(
        "apriporta",
        "Apriporta elettrico",
        CivilControls,
        "CEI 3-23",
        "apriporta serratura elettrica",
        "Y",
        24.0,
        28.0,
        |c| draw_sign(c, "APRI", "lock"),
    ));
    v.push(std(
        "trasformatore_campanelli",
        "Trasformatore campanelli",
        CivilControls,
        "CEI 3-18",
        "trasformatore campanelli 230 12v",
        "T",
        26.0,
        34.0,
        |c| draw_transformer(c, "isolation"),
    ));
    v.push(std(
        "termostato",
        "Termostato ambiente",
        CivilControls,
        "CEI 3-19",
        "termostato ambiente temperatura",
        "T",
        24.0,
        28.0,
        |c| draw_sensor(c, "T", "heat"),
    ));
    v.push(std(
        "valvola_termostatica",
        "Valvola termostatica / zona",
        CivilControls,
        "CEI 3-19",
        "valvola termostatica zona riscaldamento",
        "Y",
        24.0,
        28.0,
        draw_valve,
    ));
    v.push(std(
        "pulsantiera",
        "Pulsantiera",
        CivilControls,
        "CEI 3-23",
        "pulsantiera pulsanti",
        "SB",
        30.0,
        28.0,
        |c| {
            let mut out = device_box(c, "", None);
            for i in 0..3 {
                out.push(circle(-7.0 + i as f32 * 7.0, 0.0, 2.2));
            }
            out
        },
    ));

    // ===================== Installations =====================
    v.push(std(
        "quadro_elettrico",
        "Quadro elettrico",
        Installations,
        "CEI 3-23",
        "quadro elettrico centralino distribuzione",
        "Q",
        30.0,
        34.0,
        |c| draw_board(c, "Q"),
    ));
    v.push(std(
        "quadro_principale",
        "Quadro principale / generale",
        Installations,
        "CEI 3-23",
        "quadro principale generale qg",
        "QG",
        34.0,
        38.0,
        |c| draw_board(c, "QG"),
    ));
    v.push(std(
        "sottoquadro",
        "Sottoquadro / quadro di piano",
        Installations,
        "CEI 3-23",
        "sottoquadro quadro piano distribuzione",
        "QS",
        30.0,
        34.0,
        |c| draw_board(c, "QS"),
    ));
    v.push(std(
        "quadro_macchina",
        "Quadro a bordo macchina",
        Installations,
        "CEI 3-23",
        "quadro macchina bordo qm",
        "QM",
        32.0,
        34.0,
        |c| draw_board(c, "QM"),
    ));
    v.push(std(
        "cassetta_derivazione",
        "Cassetta di derivazione",
        Installations,
        "CEI 3-23",
        "cassetta derivazione scatola giunzione",
        "X",
        24.0,
        24.0,
        |c| {
            let w = c.w;
            let h = c.h;
            vec![
                line([0.0, -h * 0.5], [0.0, -5.0]),
                rect(-w * 0.34, -5.0, w * 0.34, 5.0),
                dot(-3.0, 0.0, 1.3),
                dot(3.0, 0.0, 1.3),
                line([0.0, 5.0], [0.0, h * 0.5]),
            ]
        },
    ));
    v.push(std(
        "scatola_incasso",
        "Scatola da incasso",
        Installations,
        "CEI 3-23",
        "scatola incasso 503 504",
        "X",
        24.0,
        24.0,
        |c| {
            let w = c.w;
            let h = c.h;
            vec![
                line([0.0, -h * 0.5], [0.0, -6.0]),
                rect(-w * 0.30, -6.0, w * 0.30, 6.0),
                rect(-w * 0.22, -4.0, w * 0.22, 4.0),
                line([0.0, 6.0], [0.0, h * 0.5]),
            ]
        },
    ));
    v.push(std(
        "scatola_parete",
        "Scatola da parete",
        Installations,
        "CEI 3-23",
        "scatola parete",
        "X",
        24.0,
        24.0,
        |c| {
            let w = c.w;
            let h = c.h;
            vec![
                line([0.0, -h * 0.5], [0.0, -6.0]),
                rect(-w * 0.34, -6.0, w * 0.34, 6.0),
                line([-w * 0.34, -2.0], [w * 0.34, -2.0]),
                line([0.0, 6.0], [0.0, h * 0.5]),
            ]
        },
    ));
    v.push(std(
        "pozzetto",
        "Pozzetto / camera di ispezione",
        Installations,
        "CEI 3-23",
        "pozzetto ispezione terra",
        "PZ",
        24.0,
        24.0,
        |c| {
            let w = c.w;
            vec![
                line([0.0, -c.h * 0.5], [0.0, -6.0]),
                circle(0.0, 0.0, 6.0),
                rect(-w * 0.18, -4.2, w * 0.18, 4.2),
                line([0.0, 6.0], [0.0, c.h * 0.5]),
            ]
        },
    ));
    v.push(std(
        "canalina",
        "Canalina / tubo protettivo",
        Installations,
        "CEI 3-23",
        "canalina tubo corrugato passaggio cavi",
        "C",
        36.0,
        14.0,
        |c| {
            vec![
                line([-c.w * 0.5, -2.0], [c.w * 0.5, -2.0]),
                line([-c.w * 0.5, 2.0], [c.w * 0.5, 2.0]),
                line([0.0, -c.h * 0.5], [0.0, -2.0]),
                line([0.0, 2.0], [0.0, c.h * 0.5]),
            ]
        },
    ));
    v.push(std(
        "passerella",
        "Passerella portacavi",
        Installations,
        "CEI 3-23",
        "passerella portacavi cable tray",
        "CP",
        40.0,
        14.0,
        |c| {
            let w = c.w;
            let h = c.h;
            let mut out = vec![
                line([-w * 0.5, -3.0], [w * 0.5, -3.0]),
                line([-w * 0.5, 3.0], [w * 0.5, 3.0]),
                line([0.0, -h * 0.5], [0.0, -3.0]),
                line([0.0, 3.0], [0.0, h * 0.5]),
            ];
            for i in 0..8 {
                let x = -w * 0.5 + 3.0 + i as f32 * (w - 6.0) / 7.0;
                out.push(line([x, -3.0], [x, 3.0]));
            }
            out
        },
    ));
    v.push(std(
        "linea_aerea",
        "Linea elettrica aerea",
        Installations,
        "CEI 3-15",
        "linea aerea palo conduttore",
        "LA",
        40.0,
        24.0,
        |c| {
            let w = c.w;
            let mut out = vec![];
            for i in 0..2 {
                let x = -w * 0.28 + i as f32 * w * 0.56;
                out.push(line([x, -8.0], [x, 8.0]));
                out.push(line([x - 3.0, -4.0], [x + 3.0, -4.0]));
            }
            let mut pts = vec![];
            for i in 0..=12 {
                let t = i as f32 / 12.0;
                let x = -w * 0.5 + w * t;
                let y = 4.0 + (t * std::f32::consts::PI).sin() * 3.0;
                pts.push([x, y]);
            }
            out.push(poly(pts));
            out
        },
    ));
    v.push(std(
        "cavo_interrato",
        "Cavo interrato",
        Installations,
        "CEI 3-15",
        "cavo interrato scavo posa",
        "CI",
        40.0,
        20.0,
        |c| {
            let w = c.w;
            vec![
                line([-w * 0.5, 0.0], [w * 0.5, 0.0]),
                line([-w * 0.44, 4.0], [w * 0.44, 4.0]),
                line([-w * 0.40, 6.5], [-w * 0.44, 4.0]),
                line([-w * 0.36, 6.5], [-w * 0.42, 4.0]),
                line([w * 0.36, 6.5], [w * 0.42, 4.0]),
                line([w * 0.40, 6.5], [w * 0.44, 4.0]),
            ]
        },
    ));
    v.push(std(
        "barra_terra",
        "Barra di terra (collettore PE)",
        Installations,
        "CEI 3-15 · CEI 64-8",
        "barra terra collettore pe equipotenziale",
        "PE",
        44.0,
        20.0,
        |c| draw_earth_bar(c, false),
    ));
    v.push(std(
        "nodo_equipotenziale",
        "Nodo equipotenziale principale",
        Installations,
        "CEI 64-8",
        "nodo equipotenziale eq",
        "EQ",
        36.0,
        24.0,
        |c| draw_earth_bar(c, true),
    ));
    v.push(std(
        "dispersore_terra",
        "Dispersore di terra",
        Installations,
        "CEI 3-15 · CEI 64-8",
        "dispersore terra picchetto palina",
        "RT",
        26.0,
        30.0,
        |c| {
            let h = c.h;
            vec![
                line([0.0, -h * 0.5], [0.0, 0.0]),
                line([-5.5, 0.0], [5.5, 0.0]),
                line([-4.0, 2.2], [4.0, 2.2]),
                line([-2.4, 4.4], [2.4, 4.4]),
                line([0.0, 4.4], [0.0, h * 0.5]),
                polygon(vec![[-2.0, 8.0], [2.0, 8.0], [0.0, 13.0]]),
            ]
        },
    ));
    v.push(std(
        "collegamento_terra",
        "Collegamento di terra / PE",
        Installations,
        "CEI 3-15",
        "terra pe collegamento messa terra",
        "PE",
        24.0,
        26.0,
        |c| draw_earth_symbol(c),
    ));

    // ===================== Safety =====================
    v.push(std(
        "rilevatore_fumo",
        "Rilevatore di fumo",
        Safety,
        "CEI 3-23 · UNI 9795",
        "rilevatore fumo incendio smoke",
        "SD",
        24.0,
        28.0,
        |c| draw_sensor(c, "FUMO", "smoke"),
    ));
    v.push(std(
        "rilevatore_calore",
        "Rilevatore di calore",
        Safety,
        "CEI 3-23 · UNI 9795",
        "rilevatore calore incendio heat",
        "SD",
        24.0,
        28.0,
        |c| draw_sensor(c, "CALORE", "heat"),
    ));
    v.push(std(
        "rilevatore_gas",
        "Rilevatore di gas",
        Safety,
        "CEI 3-23",
        "rilevatore gas metano gpl",
        "GD",
        24.0,
        28.0,
        |c| draw_sensor(c, "GAS", "gas"),
    ));
    v.push(std(
        "rilevatore_allagamento",
        "Rilevatore allagamento",
        Safety,
        "CEI 3-23",
        "rilevatore allagamento acqua perdita",
        "WD",
        24.0,
        28.0,
        |c| draw_sensor(c, "ACQUA", "water"),
    ));
    v.push(std(
        "contatto_magnetico",
        "Contatto magnetico porta/finestra",
        Safety,
        "CEI 3-23",
        "contatto magnetico porta finestra antifurto",
        "B",
        24.0,
        24.0,
        |c| {
            let w = c.w;
            let h = c.h;
            vec![
                line([0.0, -h * 0.5], [0.0, -4.0]),
                rect(-w * 0.38, -4.0, -2.0, 4.0),
                rect(2.0, -4.0, w * 0.38, 4.0),
                line([0.0, 4.0], [0.0, h * 0.5]),
            ]
        },
    ));
    v.push(std(
        "sirena",
        "Sirena / segnalatore ottico-acustico",
        Safety,
        "CEI 3-20",
        "sirena segnalatore allarme",
        "HA",
        24.0,
        26.0,
        |c| draw_speaker(c, true),
    ));
    v.push(std(
        "centrale_antifurto",
        "Centrale antifurto",
        Safety,
        "CEI 3-23",
        "centrale antifurto allarme intrusione",
        "CE",
        30.0,
        32.0,
        |c| draw_sign(c, "ANTIFURTO", "keypad"),
    ));
    v.push(std(
        "centrale_antincendio",
        "Centrale antincendio",
        Safety,
        "CEI 3-23 · UNI 9795",
        "centrale antincendio rivelazione incendi",
        "CE",
        30.0,
        32.0,
        |c| draw_sign(c, "INCENDIO", "flame"),
    ));
    v.push(std(
        "pulsante_allarme",
        "Pulsante di allarme",
        Safety,
        "CEI 3-23",
        "pulsante allarme manuale incendio",
        "SB",
        24.0,
        26.0,
        |c| draw_push_button(c, false),
    ));
    v.push(std(
        "tastiera",
        "Tastiera / lettore",
        Safety,
        "CEI 3-23",
        "tastiera lettore codice",
        "KA",
        24.0,
        28.0,
        |c| draw_sign(c, "", "keypad"),
    ));
    v.push(std(
        "sensore_volumetrico",
        "Sensore volumetrico / perimetrale",
        Safety,
        "CEI 3-23",
        "sensore volumetrico perimetrale allarme",
        "B",
        24.0,
        28.0,
        |c| draw_sensor(c, "VOL", "motion"),
    ));
    v.push(std(
        "telecamera",
        "Telecamera TVCC",
        Safety,
        "CEI 3-23",
        "telecamera tvcc videosorveglianza",
        "TVCC",
        28.0,
        24.0,
        draw_camera,
    ));
    v.push(std(
        "controllo_accessi",
        "Controllo accessi / badge",
        Safety,
        "CEI 3-23",
        "controllo accessi badge lettore",
        "CA",
        26.0,
        28.0,
        |c| draw_sign(c, "ACCESSI", "card"),
    ));
    v.push(std(
        "altoparlante",
        "Altoparlante / diffusione sonora",
        Safety,
        "CEI 3-23",
        "altoparlante diffusione sonora speaker",
        "LS",
        24.0,
        28.0,
        |c| draw_speaker(c, false),
    ));
    v.push(std(
        "diffusore",
        "Diffusore sonoro / megafono",
        Safety,
        "CEI 3-23",
        "diffusore megafono evacuazione",
        "LS",
        26.0,
        26.0,
        |c| draw_speaker(c, true),
    ));
    v.push(std(
        "pulsante_evacuazione",
        "Pulsante evacuazione",
        Safety,
        "CEI 3-23",
        "pulsante evacuazione allarme",
        "SB",
        24.0,
        28.0,
        |c| draw_sign(c, "EVAC", "bell"),
    ));

    // ===================== Automation =====================
    v.push(std(
        "contatto_na",
        "Contatto NA",
        Automation,
        "CEI 3-19 · CEI 3-38",
        "contatto na normalmente aperto ausiliario",
        "KA",
        18.0,
        24.0,
        |c| draw_contact(c, false),
    ));
    v.push(std(
        "contatto_nc",
        "Contatto NC",
        Automation,
        "CEI 3-19 · CEI 3-38",
        "contatto nc normalmente chiuso ausiliario",
        "KA",
        18.0,
        24.0,
        |c| draw_contact(c, true),
    ));
    v.push(
        std(
            "contatto_cambio",
            "Contatto di commutazione (SPDT)",
            Automation,
            "CEI 3-19",
            "contatto cambio deviatore spdt",
            "KA",
            22.0,
            26.0,
            draw_changeover,
        )
        .with_custom_pins(pins(&[
            ("com", 0.0, -13.0),
            ("nc", -5.28, 13.0),
            ("no", 5.28, 13.0),
        ])),
    );
    v.push(
        std(
            "selettore_2pos",
            "Selettore 2 posizioni",
            Automation,
            "CEI 3-19",
            "selettore 2 posizioni 0 1",
            "SA",
            24.0,
            28.0,
            |c| draw_selector(c, 2),
        )
        .with_custom_pins(pins(&[
            ("com", 0.0, -14.0),
            ("pos1", 0.0, 14.0),
        ])),
    );
    v.push(
        std(
            "selettore_3pos",
            "Selettore 3 posizioni",
            Automation,
            "CEI 3-19",
            "selettore 3 posizioni 0 auto manuale",
            "SA",
            24.0,
            28.0,
            |c| draw_selector(c, 3),
        )
        .with_custom_pins(pins(&[
            ("com", 0.0, -14.0),
            ("pos1", 0.0, 14.0),
        ])),
    );
    v.push(std(
        "fine_corsa",
        "Fine corsa / interruttore di posizione",
        Automation,
        "CEI 3-19",
        "fine corsa posizione limit switch sq",
        "SQ",
        22.0,
        26.0,
        |c| {
            let mut out = draw_contact(c, false);
            out.push(line([-6.0, -4.0], [6.0, 4.0]));
            out
        },
    ));
    v.push(std(
        "pressostato",
        "Pressostato",
        Automation,
        "CEI 3-19",
        "pressostato pressione sp",
        "SP",
        24.0,
        28.0,
        |c| draw_sensor(c, "PS", "pressure"),
    ));
    v.push(std(
        "flussostato",
        "Flussostato",
        Automation,
        "CEI 3-19",
        "flussostato portata flusso sf",
        "SF",
        24.0,
        28.0,
        |c| draw_sensor(c, "FS", "flow"),
    ));
    v.push(std(
        "galleggiante",
        "Galleggiante / livello",
        Automation,
        "CEI 3-19",
        "galleggiante livello sl",
        "SL",
        24.0,
        28.0,
        |c| draw_sensor(c, "LS", "level"),
    ));
    v.push(std(
        "bobina_rele",
        "Bobina relè",
        Automation,
        "CEI 3-19",
        "bobina rele k",
        "K",
        20.0,
        28.0,
        |c| draw_coil(c, "K"),
    ));
    v.push(std(
        "bobina_contattore",
        "Bobina contattore",
        Automation,
        "CEI 3-19",
        "bobina contattore km",
        "KM",
        20.0,
        28.0,
        |c| draw_coil(c, "KM"),
    ));
    v.push(std(
        "rele_temporizzato",
        "Relè temporizzato (on/off delay)",
        Automation,
        "CEI 3-19",
        "rele temporizzato timer ritardo kt",
        "KT",
        24.0,
        30.0,
        |c| {
            let mut out = draw_coil(c, "KT");
            out.push(circle(0.0, 0.0, 3.0));
            out.push(line([0.0, 0.0], [1.6, -1.6]));
            out
        },
    ));
    v.push(std(
        "plc",
        "PLC / controllore",
        Automation,
        "CEI 3-38",
        "plc controllore programmabile automazione",
        "PLC",
        34.0,
        40.0,
        |c| draw_plc(c, "PLC"),
    ));
    v.push(std(
        "modulo_io",
        "Modulo I/O remoto",
        Automation,
        "CEI 3-38",
        "modulo io remoto ingressi uscite",
        "IO",
        30.0,
        36.0,
        |c| draw_plc(c, "I/O"),
    ));
    v.push(std(
        "hmi",
        "Pannello operatore HMI",
        Automation,
        "CEI 3-38",
        "hmi pannello operatore touch screen",
        "HMI",
        32.0,
        34.0,
        draw_hmi,
    ));
    v.push(std(
        "bus_campo",
        "Bus di campo / rete",
        Automation,
        "CEI 3-35",
        "bus campo profibus modbus ethernet rete",
        "BUS",
        40.0,
        14.0,
        |c| {
            let w = c.w;
            let mut out = vec![line([-w * 0.5, 0.0], [w * 0.5, 0.0])];
            for i in 0..5 {
                let x = -w * 0.4 + i as f32 * w * 0.2;
                out.push(dot(x, 0.0, 1.4));
                out.push(line([x, 0.0], [x, -c.h * 0.5]));
            }
            out
        },
    ));
    v.push(std(
        "sensore_pt100",
        "Sensore temperatura PT100",
        Automation,
        "CEI 3-20",
        "pt100 temperatura tt",
        "TT",
        24.0,
        28.0,
        |c| draw_sensor(c, "PT100", "temp"),
    ));
    v.push(std(
        "trasduttore_pressione",
        "Trasduttore di pressione",
        Automation,
        "CEI 3-20",
        "trasduttore pressione pt",
        "PT",
        26.0,
        30.0,
        |c| draw_transducer(c, "PT", "4-20mA"),
    ));
    v.push(std(
        "trasduttore_livello",
        "Trasduttore di livello",
        Automation,
        "CEI 3-20",
        "trasduttore livello lt",
        "LT",
        26.0,
        30.0,
        |c| draw_transducer(c, "LT", "4-20mA"),
    ));
    v.push(std(
        "trasduttore_portata",
        "Trasduttore di portata",
        Automation,
        "CEI 3-20",
        "trasduttore portata ft",
        "FT",
        26.0,
        30.0,
        |c| draw_transducer(c, "FT", "4-20mA"),
    ));
    v.push(std(
        "elettrovalvola",
        "Elettrovalvola",
        Automation,
        "CEI 3-19",
        "elettrovalvola solenoide yv",
        "YV",
        24.0,
        28.0,
        draw_valve,
    ));
    v.push(std(
        "serranda_motorizzata",
        "Serranda motorizzata",
        Automation,
        "CEI 3-19",
        "serranda motorizzata damper",
        "M",
        28.0,
        30.0,
        draw_damper,
    ));
    v.push(std(
        "servomotore",
        "Servomotore / azionamento",
        Automation,
        "CEI 3-18",
        "servomotore servo azionamento",
        "M",
        26.0,
        28.0,
        |c| draw_motor(c, "three"),
    ));
    v.push(std(
        "encoder",
        "Encoder",
        Automation,
        "CEI 3-20",
        "encoder trasduttore posizione",
        "B",
        24.0,
        28.0,
        |c| draw_sensor(c, "ENC", "temp"),
    ));
    v.push(std(
        "resistenza_riscaldante",
        "Resistenza riscaldante",
        Automation,
        "CEI 3-16",
        "resistenza riscaldante heater",
        "E",
        24.0,
        28.0,
        draw_resistor,
    ));

    // ===================== Connections =====================
    v.push(
        std(
            "giunzione",
            "Punto di connessione / nodo",
            Connections,
            "CEI 3-15",
            "giunzione nodo connessione dot",
            "J",
            12.0,
            12.0,
            draw_junction,
        )
        .with_pins(two_pins(12.0), two_pins(12.0)),
    );
    v.push(std(
        "morsetto",
        "Morsetto",
        Connections,
        "CEI 3-15",
        "morsetto terminal terminale",
        "X",
        18.0,
        24.0,
        draw_terminal,
    ));
    v.push(std(
        "morsettiera",
        "Morsettiera",
        Connections,
        "CEI 3-15",
        "morsettiera blocco terminal block",
        "X",
        34.0,
        26.0,
        |c| draw_terminal_block(c),
    ));
    v.push(std(
        "connettore",
        "Connettore / presa volante",
        Connections,
        "CEI 3-15",
        "connettore spina presa volante",
        "X",
        22.0,
        26.0,
        draw_connector,
    ));
    v.push(std(
        "riferimento_pagina",
        "Riferimento ad altra pagina",
        Connections,
        "CEI 3-15 · CEI 3-36",
        "riferimento pagina proseguimento off-page",
        "R",
        20.0,
        26.0,
        draw_offpage,
    ));
    v.push(std(
        "punto_misura",
        "Punto di misura / test",
        Connections,
        "CEI 3-15",
        "punto misura test point tp",
        "TP",
        20.0,
        24.0,
        draw_test_point,
    ));
    v.push(std(
        "etichetta_funzionale",
        "Blocco funzione / nota",
        Connections,
        "CEI 3-35",
        "blocco funzione nota",
        "F",
        28.0,
        24.0,
        |c| draw_simple_box(c, "F", None),
    ));

    // ===================== Extended CEI / EN 60617 symbols =====================
    // Instruments and measurement
    v.push(std(
        "frequenzimetro",
        "Frequenzimetro",
        Distribution,
        "CEI 3-20",
        "frequenzimetro hz frequenza misura",
        "Hz",
        22.0,
        26.0,
        |c| draw_instrument(c, "Hz", false),
    ));
    v.push(std(
        "frequenzimetro_con_ta",
        "Frequenzimetro con trasformatore amperometrico",
        Distribution,
        "CEI 3-20",
        "frequenzimetro hz trasformatore amperometrico ta",
        "Hz",
        24.0,
        28.0,
        |c| draw_instrument(c, "Hz", true),
    ));
    v.push(std(
        "amperometro_con_ta",
        "Amperometro con trasformatore amperometrico",
        Distribution,
        "CEI 3-20",
        "amperometro trasformatore amperometrico ta corrente",
        "A",
        24.0,
        28.0,
        |c| draw_instrument(c, "A", true),
    ));
    v.push(std(
        "multimetro",
        "Multimetro",
        Distribution,
        "CEI 3-20",
        "multimetro tester misura v a ohm",
        "Mult",
        26.0,
        26.0,
        |c| device_box(c, "Mult", None),
    ));
    v.push(std(
        "rele_differenziale",
        "Relè differenziale con toroide",
        Protection,
        "CEI 3-19",
        "rele differenziale toroide id rcd",
        "Id",
        28.0,
        30.0,
        |c| {
            let h = c.h;
            vec![
                line([0.0, -h * 0.5], [0.0, h * 0.5]),
                ellipse(0.0, 0.0, 3.4, 5.2),
                line([3.4, 0.0], [7.0, 0.0]),
                rect(7.0, -3.2, 13.2, 3.2),
                text_c(10.1, 0.0, "Id", 1.7),
            ]
        },
    ));
    v.push(std(
        "rele_massima_corrente",
        "Dispositivo di comando relè a massima corrente (I>)",
        Protection,
        "CEI 3-19",
        "rele massima corrente i> soglia",
        "K",
        22.0,
        28.0,
        |c| draw_relay_box(c, "I>"),
    ));
    v.push(std(
        "rele_minima_corrente",
        "Dispositivo di comando relè a minima corrente (I<)",
        Protection,
        "CEI 3-19",
        "rele minima corrente i< soglia",
        "K",
        22.0,
        28.0,
        |c| draw_relay_box(c, "I<"),
    ));
    v.push(std(
        "rele_massima_tensione",
        "Dispositivo di comando relè a massima tensione (U>)",
        Protection,
        "CEI 3-19",
        "rele massima tensione u> sovratensione",
        "KV",
        22.0,
        28.0,
        |c| draw_relay_box(c, "U>"),
    ));
    v.push(std(
        "rele_minima_tensione",
        "Dispositivo di comando relè a minima tensione (U<)",
        Protection,
        "CEI 3-19",
        "rele minima tensione u< mancanza tensione",
        "KV",
        22.0,
        28.0,
        |c| draw_relay_box(c, "U<"),
    ));
    v.push(std(
        "bobina_comando",
        "Bobina o dispositivo di comando",
        Automation,
        "CEI 3-19",
        "bobina comando dispositivo comando relay coil",
        "Y",
        20.0,
        28.0,
        |c| draw_coil(c, "Y"),
    ));
    v.push(std(
        "rele_aggancio_meccanico",
        "Bobina relè ad aggancio meccanico",
        Automation,
        "CEI 3-19",
        "bobina rele aggancio meccanico latch",
        "K",
        22.0,
        30.0,
        |c| draw_relay_latch(c, "aggancio"),
    ));
    v.push(std(
        "rele_rimanenza",
        "Bobina relè a rimanenza",
        Automation,
        "CEI 3-19",
        "bobina rele rimanenza memoria magnetic latch",
        "K",
        22.0,
        30.0,
        |c| draw_relay_latch(c, "rimanenza"),
    ));
    v.push(std(
        "rele_orologio",
        "Bobina relè ad orologio",
        Automation,
        "CEI 3-19",
        "bobina rele orologio clock timer",
        "KT",
        22.0,
        30.0,
        |c| draw_relay_latch(c, "orologio"),
    ));
    // Isolators and actuators
    v.push(std(
        "sezionatore_terra",
        "Sezionatore di terra",
        Protection,
        "CEI 3-19",
        "sezionatore terra messa a terra grounding switch",
        "QS",
        24.0,
        32.0,
        draw_sezionatore_terra,
    ));
    v.push(std(
        "sezionatore_rotativo",
        "Sezionatore rotativo",
        Protection,
        "CEI 3-19",
        "sezionatore rotativo rotante comando rotativo",
        "QS",
        24.0,
        30.0,
        draw_sezionatore_rotativo,
    ));
    v.push(std(
        "comando_motorizzato",
        "Comando motorizzato",
        Automation,
        "CEI 3-19",
        "comando motorizzato motore attuatore sezionatore",
        "M",
        28.0,
        28.0,
        |c| draw_actuator_switch(c, "motorizzato"),
    ));
    v.push(std(
        "sgancio_libero",
        "Meccanismo a sgancio libero",
        Protection,
        "CEI 3-19",
        "meccanismo sgancio libero trip free",
        "Q",
        24.0,
        28.0,
        |c| draw_actuator_switch(c, "sgancio_libero"),
    ));
    v.push(std(
        "attuatore_rotativo",
        "Attuatore che si aziona ruotando",
        Automation,
        "CEI 3-19",
        "attuatore rotativo rotazione comando",
        "S",
        24.0,
        28.0,
        |c| draw_actuator_switch(c, "rotativo"),
    ));
    v.push(std(
        "chiave",
        "Chiave (interruttore a chiave)",
        CivilControls,
        "CEI 3-19",
        "chiave interruttore a chiave key switch",
        "S",
        28.0,
        28.0,
        draw_chiave,
    ));
    v.push(std(
        "interruttore_orario",
        "Interruttore orario",
        Automation,
        "CEI 3-19",
        "interruttore orario timer clock programmatore",
        "S",
        22.0,
        28.0,
        draw_clock_device,
    ));
    v.push(
        std(
            "interblocco_meccanico",
            "Interblocco meccanico tra rete e GE",
            Distribution,
            "CEI 3-19",
            "interblocco meccanico rete generatore ge lockswitch",
            "Q",
            40.0,
            32.0,
            draw_interblocco_meccanico,
        )
        .with_custom_pins(pins(&[
            ("in1", -8.8, -16.0),
            ("in2", 8.8, -16.0),
            ("out1", -8.8, 16.0),
            ("out2", 8.8, 16.0),
        ])),
    );
    v.push(
        std(
            "commutatore",
            "Commutatore",
            Distribution,
            "CEI 3-19",
            "commutatore selettore cambio sorgente",
            "S",
            26.0,
            32.0,
            draw_commutatore,
        )
        .with_custom_pins(pins(&[
            ("in1", -6.76, -16.0),
            ("in2", 6.76, -16.0),
            ("out", 0.0, 16.0),
        ])),
    );
    // Transformers
    v.push(std(
        "trasformatore_due_avvolgimenti",
        "Trasformatore a due avvolgimenti",
        Distribution,
        "CEI 3-18",
        "trasformatore due avvolgimenti generico",
        "T",
        28.0,
        34.0,
        |c| draw_transformer(c, "generic"),
    ));
    v.push(std(
        "trasformatore_sicurezza",
        "Trasformatore di sicurezza",
        Distribution,
        "CEI 3-18 · CEI 61558",
        "trasformatore sicurezza isolamento schermo",
        "T",
        28.0,
        34.0,
        draw_transformer_safety,
    ));
    v.push(std(
        "trasformatore_trifase",
        "Trasformatore trifase (D/Y) con neutro",
        Distribution,
        "CEI 3-18",
        "trasformatore trifase triangolo stella dyn neutro",
        "T",
        30.0,
        36.0,
        draw_transformer_trifase,
    ));
    v.push(std(
        "trasformatore_tre_avvolgimenti",
        "Trasformatore a tre avvolgimenti",
        Distribution,
        "CEI 3-18",
        "trasformatore tre avvolgimenti terziario",
        "T",
        32.0,
        34.0,
        |c| draw_transformer(c, "three"),
    ));
    // Protection blocks and variants
    v.push(std(
        "interruttore_magnetico",
        "Interruttore automatico con relè magnetico",
        Protection,
        "CEI 3-19",
        "interruttore automatico magnetico solo relè magnetico",
        "Q",
        16.0,
        30.0,
        |c| draw_breaker(c, 1, BreakerCfg::MAGNETIC),
    ));
    v.push(std(
        "interruttore_termico",
        "Interruttore automatico con relè termico",
        Protection,
        "CEI 3-19",
        "interruttore automatico termico solo relè termico",
        "Q",
        16.0,
        30.0,
        |c| draw_breaker(c, 1, BreakerCfg::THERMAL),
    ));
    v.push(std(
        "interruttore_magnetico_differenziale",
        "Interruttore automatico magnetico differenziale",
        Protection,
        "CEI 3-19",
        "interruttore magnetico differenziale id",
        "Q",
        20.0,
        34.0,
        |c| draw_breaker(c, 2, BreakerCfg::MAGNETIC_RCD),
    ));
    v.push(std(
        "interruttore_estraibile",
        "Interruttore automatico magnetotermico estraibile",
        Protection,
        "CEI 3-19",
        "interruttore estraibile sganciabile carrello",
        "Q",
        22.0,
        38.0,
        |c| draw_withdrawable(c, 3, BreakerCfg::MCB),
    ));
    v.push(std(
        "interruttore_estraibile_differenziale",
        "Interruttore automatico magnetotermico differenziale estraibile",
        Protection,
        "CEI 3-19",
        "interruttore estraibile differenziale carrello id",
        "Q",
        24.0,
        40.0,
        |c| draw_withdrawable(c, 3, BreakerCfg::RCBO),
    ));
    v.push(std(
        "interruttore_mt_protezione",
        "Interruttore automatico MT con protezioni 50/51/51N",
        Distribution,
        "CEI 0-16",
        "interruttore mt protezione 50 51 51n rele",
        "Q",
        38.0,
        38.0,
        draw_mt_protezione,
    ));
    v.push(std(
        "blocco_termico",
        "Blocco termico",
        Protection,
        "CEI 3-19",
        "blocco termico sganciatore termico",
        "F",
        18.0,
        26.0,
        |c| draw_block_unit(c, "termico"),
    ));
    v.push(std(
        "blocco_elettromagnetico",
        "Blocco elettromagnetico",
        Protection,
        "CEI 3-19",
        "blocco elettromagnetico sganciatore magnetico",
        "F",
        18.0,
        26.0,
        |c| draw_block_unit(c, "elettromagnetico"),
    ));
    v.push(std(
        "blocco_differenziale",
        "Blocco differenziale",
        Protection,
        "CEI 3-19",
        "blocco differenziale id",
        "F",
        18.0,
        26.0,
        |c| draw_block_unit(c, "differenziale"),
    ));
    v.push(std(
        "presenza_tensione",
        "Presenza tensione",
        Distribution,
        "CEI 3-20",
        "presenza tensione voltmetro spia v",
        "V",
        22.0,
        26.0,
        draw_presenza_tensione,
    ));
    v.push(std(
        "terra_protezione",
        "Terra di protezione (PE)",
        Installations,
        "CEI 3-15 · CEI 64-8",
        "terra protezione pe massa circuito",
        "PE",
        22.0,
        28.0,
        draw_terra_protezione,
    ));
    // Auxiliary contacts and contactor combinations
    let aux_defs: [(&str, &str, usize, usize, usize, &str); 8] = [
        ("contatti_ausiliari_1na_1nc", "Contatti ausiliari 1NA e 1NC", 1, 1, 0, "contatti ausiliari 1na 1nc"),
        ("contatti_ausiliari_2na", "Contatti ausiliari 2NA", 2, 0, 0, "contatti ausiliari 2na"),
        ("contatti_ausiliari_2nc", "Contatti ausiliari 2NC", 0, 2, 0, "contatti ausiliari 2nc"),
        ("contatti_ausiliari_2sc", "Contatti ausiliari 2SC", 0, 0, 2, "contatti ausiliari 2sc scambio"),
        ("contatti_ausiliari_3na", "Contatti ausiliari 3NA", 3, 0, 0, "contatti ausiliari 3na"),
        ("contatti_ausiliari_3nc", "Contatti ausiliari 3NC", 0, 3, 0, "contatti ausiliari 3nc"),
        ("contatti_ausiliari_4na", "Contatti ausiliari 4NA", 4, 0, 0, "contatti ausiliari 4na"),
        ("contatti_ausiliari_4nc", "Contatti ausiliari 4NC", 0, 4, 0, "contatti ausiliari 4nc"),
    ];
    for (id, name, na, nc, sc, kw) in aux_defs {
        let width = 14.0 + (na + nc + sc) as f32 * 4.5;
        let draw: DrawFn = match (na, nc, sc) {
            (1, 1, 0) => |c| draw_aux_contacts(c, 1, 1, 0),
            (2, 0, 0) => |c| draw_aux_contacts(c, 2, 0, 0),
            (0, 2, 0) => |c| draw_aux_contacts(c, 0, 2, 0),
            (0, 0, 2) => |c| draw_aux_contacts(c, 0, 0, 2),
            (3, 0, 0) => |c| draw_aux_contacts(c, 3, 0, 0),
            (0, 3, 0) => |c| draw_aux_contacts(c, 0, 3, 0),
            (4, 0, 0) => |c| draw_aux_contacts(c, 4, 0, 0),
            _ => |c| draw_aux_contacts(c, 0, 4, 0),
        };
        v.push(std(
            id,
            name,
            Automation,
            "CEI 3-19 · CEI 3-39",
            kw,
            "KA",
            width.clamp(24.0, 76.0),
            28.0,
            draw,
        ));
    }
    v.push(std(
        "contattore_1na",
        "Contattore con contatti 1NA",
        Protection,
        "CEI 3-19",
        "contattore con contatti 1na ausiliari",
        "KM",
        30.0,
        30.0,
        |c| draw_contattore_aux(c, 1, 0),
    ));
    v.push(std(
        "contattore_1na_1nc",
        "Contattore con contatti 1NA e 1NC",
        Protection,
        "CEI 3-19",
        "contattore con contatti 1na 1nc ausiliari",
        "KM",
        30.0,
        30.0,
        |c| draw_contattore_aux(c, 1, 1),
    ));
    v.push(std(
        "contattore_1nc",
        "Contattore con contatti 1NC",
        Protection,
        "CEI 3-19",
        "contattore con contatti 1nc ausiliari",
        "KM",
        30.0,
        30.0,
        |c| draw_contattore_aux(c, 0, 1),
    ));
    v.push(std(
        "contattore_2na",
        "Contattore con contatti 2NA",
        Protection,
        "CEI 3-19",
        "contattore con contatti 2na ausiliari",
        "KM",
        30.0,
        30.0,
        |c| draw_contattore_aux(c, 2, 0),
    ));
    v.push(std(
        "contattore_2nc",
        "Contattore con contatti 2NC",
        Protection,
        "CEI 3-19",
        "contattore con contatti 2nc ausiliari",
        "KM",
        30.0,
        30.0,
        |c| draw_contattore_aux(c, 0, 2),
    ));
    // Wiring, supply and building automation symbols
    v.push(std(
        "partenza_fornitura",
        "Partenza fornitura distributore",
        Distribution,
        "CEI 0-21",
        "partenza fornitura distributore allaccio pod",
        "POD",
        28.0,
        24.0,
        draw_partenza_fornitura,
    ));
    v.push(std(
        "contatore_ente",
        "Contatore dell'ente distributore",
        Distribution,
        "CEI 0-21",
        "contatore ente distributore m1 kwh rete",
        "M1",
        28.0,
        32.0,
        |c| device_box(c, "kWh", Some("RETE")),
    ));
    v.push(std(
        "conduttura_trifase",
        "Conduttura trifase con conduttore di neutro",
        Connections,
        "CEI 3-15",
        "conduttura trifase neutro tre fasi n cavo",
        "W",
        26.0,
        22.0,
        draw_conduttura_trifase,
    ));
    v.push(std(
        "classe_ii",
        "Componente o apparecchio di classe II",
        Connections,
        "CEI 64-8",
        "classe ii doppio isolamento componente",
        "X",
        22.0,
        24.0,
        draw_classe_ii,
    ));
    v.push(std(
        "estraibile",
        "Simbolo di estraibile",
        Installations,
        "CEI 3-19",
        "estraibile carrello sfilabile apparecchio",
        "Q",
        22.0,
        26.0,
        draw_estraibile,
    ));
    v.push(std(
        "condensatore",
        "Condensatore",
        Distribution,
        "CEI 3-16",
        "condensatore capacita rifasamento",
        "C",
        22.0,
        26.0,
        draw_capacitor,
    ));
    v.push(std(
        "alimentatore_knx",
        "Alimentatore bus KNX",
        Automation,
        "CEI 3-38",
        "alimentatore knx bus 30v dc edificio",
        "A",
        30.0,
        32.0,
        |c| draw_simple_box(c, "KNX", Some("30V DC")),
    ));
    v.push(std(
        "accoppiatore_knx",
        "Accoppiatore KNX / linea bus",
        Automation,
        "CEI 3-38",
        "accoppiatore knx linea bus accoppiatore",
        "A",
        30.0,
        30.0,
        |c| draw_simple_box(c, "KNX", Some("ACC")),
    ));
    v.push(std(
        "gateway_knx",
        "Gateway KNX",
        Automation,
        "CEI 3-38",
        "gateway knx supervisione edificio",
        "A",
        32.0,
        32.0,
        |c| draw_simple_box(c, "GATEWAY", Some("KNX")),
    ));
    v.push(std(
        "gateway_dali",
        "Gateway DALI",
        Automation,
        "CEI 3-38",
        "gateway dali illuminazione bus",
        "A",
        32.0,
        32.0,
        |c| draw_simple_box(c, "GATEWAY", Some("DALI")),
    ));
    // Further auxiliary contact combinations from the CEI / EN 60617 legend
    let aux_extra: [(&str, &str, usize, usize, usize, &str); 9] = [
        ("contatti_ausiliari_1na_2nc", "Contatti ausiliari 1NA e 2NC", 1, 2, 0, "contatti ausiliari 1na 2nc"),
        ("contatti_ausiliari_2na_1nc", "Contatti ausiliari 2NA e 1NC", 2, 1, 0, "contatti ausiliari 2na 1nc"),
        ("contatti_ausiliari_2na_2nc", "Contatti ausiliari 2NA e 2NC", 2, 2, 0, "contatti ausiliari 2na 2nc"),
        ("contatti_ausiliari_3na_1nc", "Contatti ausiliari 3NA e 1NC", 3, 1, 0, "contatti ausiliari 3na 1nc"),
        ("contatti_ausiliari_4na_4nc", "Contatti ausiliari 4NA e 4NC", 4, 4, 0, "contatti ausiliari 4na 4nc"),
        ("contatti_ausiliari_8na", "Contatti ausiliari 8NA", 8, 0, 0, "contatti ausiliari 8na"),
        ("contatti_ausiliari_8na_8nc", "Contatti ausiliari 8NA e 8NC", 8, 8, 0, "contatti ausiliari 8na 8nc"),
        ("contatti_ausiliari_1sc_1na", "Contatti ausiliari 1SC e 1NA", 1, 0, 1, "contatti ausiliari 1sc 1na"),
        ("contatti_ausiliari_1sc_1na_1nc", "Contatti ausiliari 1SC, 1NA e 1NC", 1, 1, 1, "contatti ausiliari 1sc 1na 1nc"),
    ];
    for (id, name, na, nc, sc, kw) in aux_extra {
        let width = (14.0 + (na + nc + sc) as f32 * 4.5).clamp(24.0, 76.0);
        let draw: DrawFn = match (na, nc, sc) {
            (1, 2, 0) => |c| draw_aux_contacts(c, 1, 2, 0),
            (2, 1, 0) => |c| draw_aux_contacts(c, 2, 1, 0),
            (2, 2, 0) => |c| draw_aux_contacts(c, 2, 2, 0),
            (3, 1, 0) => |c| draw_aux_contacts(c, 3, 1, 0),
            (8, 0, 0) => |c| draw_aux_contacts(c, 8, 0, 0),
            (8, 8, 0) => |c| draw_aux_contacts(c, 8, 8, 0),
            (1, 0, 1) => |c| draw_aux_contacts(c, 1, 0, 1),
            (1, 1, 1) => |c| draw_aux_contacts(c, 1, 1, 1),
            _ => |c| draw_aux_contacts(c, 4, 4, 0),
        };
        v.push(std(
            id,
            name,
            Automation,
            "CEI 3-19 · CEI 3-39",
            kw,
            "KA",
            width,
            28.0,
            draw,
        ));
    }
    let contattori_extra: [(&str, &str, usize, usize, &str); 4] = [
        ("contattore_2na_2nc", "Contattore con contatti 2NA e 2NC", 2, 2, "contattore con contatti 2na 2nc"),
        ("contattore_3na", "Contattore con contatti 3NA", 3, 0, "contattore con contatti 3na"),
        ("contattore_4na", "Contattore con contatti 4NA", 4, 0, "contattore con contatti 4na"),
        ("contattore_4nc", "Contattore con contatti 4NC", 0, 4, "contattore con contatti 4nc"),
    ];
    for (id, name, na, nc, kw) in contattori_extra {
        let draw: DrawFn = match (na, nc) {
            (3, 0) => |c| draw_contattore_aux(c, 3, 0),
            (4, 0) => |c| draw_contattore_aux(c, 4, 0),
            (0, 4) => |c| draw_contattore_aux(c, 0, 4),
            _ => |c| draw_contattore_aux(c, 2, 2),
        };
        v.push(std(
            id,
            name,
            Protection,
            "CEI 3-19",
            kw,
            "KM",
            32.0,
            30.0,
            draw,
        ));
    }
    v.push(std(
        "interruttore_con_sganciatori",
        "Interruttore automatico magnetotermico con relè o sganciatori",
        Protection,
        "CEI 3-19",
        "interruttore magnetotermico rele sganciatori",
        "Q",
        24.0,
        30.0,
        |c| {
            let mut out = draw_breaker(c, 1, BreakerCfg::MCB);
            out.push(rect(5.0, -5.5, 10.4, 5.5));
            out.push(text_c(7.7, 0.0, "R", 1.7));
            out
        },
    ));
    v.push(std(
        "interruttore_termico_differenziale",
        "Interruttore automatico con sganciatore termico differenziale",
        Protection,
        "CEI 3-19",
        "interruttore termico differenziale id",
        "Q",
        22.0,
        34.0,
        |c| draw_breaker(c, 2, BreakerCfg::RCBO),
    ));
    v.push(std(
        "interruttore_estraibile_magnetico",
        "Interruttore automatico magnetico estraibile",
        Protection,
        "CEI 3-19",
        "interruttore magnetico estraibile carrello",
        "Q",
        22.0,
        38.0,
        |c| draw_withdrawable(c, 3, BreakerCfg::MAGNETIC),
    ));
    v.push(
        std(
            "presa_con_pe",
            "Presa con contatto di protezione (2P+T)",
            Loads,
            "CEI 3-23",
            "presa contatto protezione 2p+t pe terra",
            "P",
            24.0,
            26.0,
            |c| draw_socket(c, "2P+T", false),
        )
        .with_pins(
            two_pins(26.0),
            pins(&[("L", 0.0, -13.0), ("N", 0.0, 13.0), ("PE", 12.0, 0.0)]),
        ),
    );
    v.push(std(
        "interruttore_automatico",
        "Interruttore automatico",
        Protection,
        "CEI 3-19",
        "interruttore automatico generico magnetotermico",
        "Q",
        16.0,
        30.0,
        |c| draw_breaker(c, 1, BreakerCfg::MCB),
    ));
    v.push(std(
        "interruttore_differenziale",
        "Interruttore differenziale",
        Protection,
        "CEI 3-19",
        "interruttore differenziale rcd id",
        "Q",
        20.0,
        34.0,
        |c| draw_breaker(c, 2, BreakerCfg::RCD),
    ));
    v.push(std(
        "sezionatore",
        "Sezionatore",
        Protection,
        "CEI 3-19",
        "sezionatore generico interruttore sezionatore",
        "QS",
        16.0,
        28.0,
        |c| draw_isolator(c, 1, false, false),
    ));
    v.push(std(
        "trasformatore_amperometrico",
        "Trasformatore amperometrico (TA)",
        Distribution,
        "CEI 3-18",
        "trasformatore amperometrico ta corrente",
        "TA",
        24.0,
        30.0,
        |c| draw_transformer(c, "ta"),
    ));
    v.push(std(
        "presa_interbloccata_tripolare",
        "Presa interbloccata tripolare",
        Loads,
        "CEI 3-23",
        "presa interbloccata tripolare 3p+t",
        "P",
        24.0,
        28.0,
        |c| {
            let mut out = draw_socket(c, "3P+T", true);
            out.push(rect(-9.0, -8.0, 9.0, 8.0));
            out
        },
    ));

    v
}

/// Check the registry invariants: stable, non-empty, unique symbol ids.
/// Called by tests and by the CLI; a duplicate id is a hard error because
/// `.ecsch` files store symbol ids, not positions in the registry.
pub fn registry_issues() -> Vec<String> {
    let mut issues = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for def in symbols() {
        if def.id.trim().is_empty() {
            issues.push(format!("simbolo senza id: {}", def.name));
        } else if !seen.insert(def.id) {
            issues.push(format!("id simbolo duplicato: {}", def.id));
        }
        if def.width <= 0.0 || def.height <= 0.0 {
            issues.push(format!("dimensioni non valide per {}", def.id));
        }
        for p in def.pins_single.iter().chain(def.pins_multi.iter()) {
            if !p.x.is_finite() || !p.y.is_finite() {
                issues.push(format!("pin non finito per {}", def.id));
            }
        }
    }
    issues
}
