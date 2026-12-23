//! Electrical design utilities: prospective short-circuit current, voltage
//! drop and automatic conductor cross-section sizing.
//!
//! References and assumptions (preliminary design aid, not a substitute for
//! the signed design by a qualified professional):
//! - CEI 64-8 / IEC 60364-4-41, 433.1 (Ib ≤ In ≤ Iz), 525 (voltage drop),
//!   543/544 (protective conductor), 411.3.2.2 (disconnection times).
//! - IEC 60364-5-52 tables for current-carrying capacity, ambient temperature
//!   and grouping correction factors.
//! - IEC 60909-0 for prospective short-circuit current (voltage factor c).
//! - CEI 0-16 for MV/LV transformer short-circuit at LV terminals.
//!
//! Simplifications: reactance of cables is taken as 0.08 mΩ/m; for a
//! three-phase line-to-neutral fault the neutral impedance is assumed equal
//! to the phase impedance (conservative for minimum fault current checks).
//! Aluminium ampacities are derived as 0.78 × copper for the same table.

use serde::{Deserialize, Serialize};

pub const STANDARD_SECTIONS_MM2: [f32; 16] = [
    1.5, 2.5, 4.0, 6.0, 10.0, 16.0, 25.0, 35.0, 50.0, 70.0, 95.0, 120.0, 150.0, 185.0, 240.0,
    300.0,
];

pub const STANDARD_IN_A: [f32; 23] = [
    6.0, 10.0, 13.0, 16.0, 20.0, 25.0, 32.0, 40.0, 50.0, 63.0, 80.0, 100.0, 125.0, 160.0, 200.0,
    250.0, 320.0, 400.0, 500.0, 630.0, 800.0, 1000.0, 1250.0,
];

const RHO20_CU: f32 = 0.0178; // Ω·mm²/m at 20 °C (short-circuit calculation)
const RHO20_AL: f32 = 0.0286;
const RHO_OP_CU: f32 = 0.0225; // Ω·mm²/m at normal operating temperature (voltage drop)
const RHO_OP_AL: f32 = 0.036;
const X_CABLE_PER_M: f32 = 0.00008; // Ω/m (0.08 mΩ/m)
const C_MAX: f32 = 1.05;
const C_MIN: f32 = 0.95;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum SystemType {
    #[default]
    SinglePhase,
    ThreePhase,
}

impl SystemType {
    pub fn label_it(self) -> &'static str {
        match self {
            SystemType::SinglePhase => "Monofase (230 V)",
            SystemType::ThreePhase => "Trifase (400 V)",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ConductorMaterial {
    #[default]
    Copper,
    Aluminium,
}

impl ConductorMaterial {
    pub fn label_it(self) -> &'static str {
        match self {
            ConductorMaterial::Copper => "Rame (Cu)",
            ConductorMaterial::Aluminium => "Alluminio (Al)",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Insulation {
    #[default]
    Pvc,
    Xlpe,
}

impl Insulation {
    pub fn label_it(self) -> &'static str {
        match self {
            Insulation::Pvc => "PVC (70 °C)",
            Insulation::Xlpe => "XLPE / EPR (90 °C)",
        }
    }
    pub fn ambient_table(self) -> &'static [(f32, f32)] {
        match self {
            Insulation::Pvc => &[
                (10.0, 1.22),
                (15.0, 1.17),
                (20.0, 1.12),
                (25.0, 1.06),
                (30.0, 1.00),
                (35.0, 0.94),
                (40.0, 0.87),
                (45.0, 0.79),
                (50.0, 0.71),
                (55.0, 0.61),
                (60.0, 0.50),
            ],
            Insulation::Xlpe => &[
                (10.0, 1.15),
                (15.0, 1.12),
                (20.0, 1.08),
                (25.0, 1.04),
                (30.0, 1.00),
                (35.0, 0.96),
                (40.0, 0.91),
                (45.0, 0.87),
                (50.0, 0.82),
                (55.0, 0.76),
                (60.0, 0.71),
            ],
        }
    }
    pub fn k_adiabatic_cu(self) -> f32 {
        match self {
            Insulation::Pvc => 115.0,
            Insulation::Xlpe => 143.0,
        }
    }
    pub fn k_adiabatic_al(self) -> f32 {
        match self {
            Insulation::Pvc => 76.0,
            Insulation::Xlpe => 94.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum InstallationMethod {
    /// Conduttori isolati in tubo su parete termoisolata (B1).
    #[default]
    B1,
    /// Cavo multipolare in tubo su parete (B2).
    B2,
    /// Cavo fissato direttamente su parete o annegato (C).
    C,
    /// Cavo multipolare in aria libera (E).
    E,
    /// Conduttori unipolari in aria libera a contatto (F).
    F,
}

impl InstallationMethod {
    pub const ALL: [InstallationMethod; 5] = [
        InstallationMethod::B1,
        InstallationMethod::B2,
        InstallationMethod::C,
        InstallationMethod::E,
        InstallationMethod::F,
    ];
    pub fn label_it(self) -> &'static str {
        match self {
            InstallationMethod::B1 => "B1 · conduttori in tubo su parete isolata",
            InstallationMethod::B2 => "B2 · cavo multipolare in tubo su parete",
            InstallationMethod::C => "C · cavo su parete / annegato",
            InstallationMethod::E => "E · cavo multipolare in aria libera",
            InstallationMethod::F => "F · unipolari in aria libera",
        }
    }
    fn index(self) -> usize {
        match self {
            InstallationMethod::B1 => 0,
            InstallationMethod::B2 => 1,
            InstallationMethod::C => 2,
            InstallationMethod::E => 3,
            InstallationMethod::F => 4,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Curve {
    B,
    #[default]
    C,
    D,
    K,
    Z,
}

impl Curve {
    pub const ALL: [Curve; 5] = [Curve::B, Curve::C, Curve::D, Curve::K, Curve::Z];
    pub fn label_it(self) -> &'static str {
        match self {
            Curve::B => "Curva B",
            Curve::C => "Curva C",
            Curve::D => "Curva D",
            Curve::K => "Curva K",
            Curve::Z => "Curva Z",
        }
    }
    /// Upper limit of the instantaneous magnetic trip threshold (× In).
    pub fn magnetic_multiplier(self) -> f32 {
        match self {
            Curve::B => 5.0,
            Curve::C => 10.0,
            Curve::D => 20.0,
            Curve::K => 14.0,
            Curve::Z => 3.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum LoadType {
    Lighting,
    #[default]
    Socket,
    Power,
    Motor,
    Generic,
}

impl LoadType {
    pub const ALL: [LoadType; 5] = [
        LoadType::Lighting,
        LoadType::Socket,
        LoadType::Power,
        LoadType::Motor,
        LoadType::Generic,
    ];
    pub fn label_it(self) -> &'static str {
        match self {
            LoadType::Lighting => "Illuminazione",
            LoadType::Socket => "Prese",
            LoadType::Power => "Potenza / forza motrice",
            LoadType::Motor => "Motore",
            LoadType::Generic => "Generico",
        }
    }
    pub fn min_section_mm2(self) -> f32 {
        match self {
            LoadType::Lighting => 1.5,
            LoadType::Socket => 2.5,
            LoadType::Power => 2.5,
            LoadType::Motor => 1.5,
            LoadType::Generic => 1.5,
        }
    }
    /// Default voltage-drop limit per CEI 64-8 sez. 525 (public LV supply).
    pub fn default_dv_percent(self) -> f32 {
        match self {
            LoadType::Lighting => 3.0,
            _ => 5.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum SourceMode {
    /// MV/LV transformer: Icc from kVA, uk% and pcu%.
    #[default]
    Transformer,
    /// Known prospective short-circuit current at the origin.
    GivenIcc,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SourceSpec {
    pub mode: SourceMode,
    pub trafo_kva: f32,
    pub trafo_uk_percent: f32,
    pub trafo_pcu_percent: f32,
    pub trafo_secondary_v: f32,
    /// Prospective three-phase (or line-to-neutral for single-phase) Icc at origin, kA.
    pub given_icc_ka: f32,
    /// R/X ratio of the source impedance at the origin.
    pub given_rx: f32,
}

impl Default for SourceSpec {
    fn default() -> Self {
        Self {
            mode: SourceMode::Transformer,
            trafo_kva: 630.0,
            trafo_uk_percent: 6.0,
            trafo_pcu_percent: 1.2,
            trafo_secondary_v: 400.0,
            given_icc_ka: 10.0,
            given_rx: 0.2,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CircuitInput {
    pub system: SystemType,
    /// Nominal voltage: 230 V single-phase or 400 V three-phase line-to-line.
    pub voltage_v: f32,
    pub power_kw: f32,
    pub cos_phi: f32,
    pub efficiency: f32,
    /// Optional direct load current (A). If > 0 it overrides the power calculation.
    pub current_a: f32,
    pub load_type: LoadType,
    pub length_m: f32,
    pub material: ConductorMaterial,
    pub insulation: Insulation,
    pub method: InstallationMethod,
    pub ambient_c: f32,
    pub grouped_circuits: u32,
    pub parallel_conductors: u32,
    /// 0 = automatic selection of the smallest section that passes; > 0 = fixed section.
    pub section_mm2: f32,
    pub allowed_dv_percent: f32,
    /// Nominal current of the protective device (A). 0 = automatic.
    pub in_a: f32,
    pub curve: Curve,
    pub breaking_capacity_ka: f32,
    /// Disconnection time for the adiabatic check (s): 0.4 s final circuits, 5 s distribution.
    pub disconnect_time_s: f32,
    pub source: SourceSpec,
}

impl Default for CircuitInput {
    fn default() -> Self {
        Self {
            system: SystemType::ThreePhase,
            voltage_v: 400.0,
            power_kw: 15.0,
            cos_phi: 0.9,
            efficiency: 0.95,
            current_a: 0.0,
            load_type: LoadType::Motor,
            length_m: 40.0,
            material: ConductorMaterial::Copper,
            insulation: Insulation::Pvc,
            method: InstallationMethod::C,
            ambient_c: 30.0,
            grouped_circuits: 1,
            parallel_conductors: 1,
            section_mm2: 0.0,
            allowed_dv_percent: 0.0,
            in_a: 0.0,
            curve: Curve::C,
            breaking_capacity_ka: 0.0,
            disconnect_time_s: 0.4,
            source: SourceSpec::default(),
        }
    }
}

impl CircuitInput {
    pub fn effective_voltage(&self) -> f32 {
        if self.voltage_v > 1.0 {
            self.voltage_v
        } else {
            match self.system {
                SystemType::SinglePhase => 230.0,
                SystemType::ThreePhase => 400.0,
            }
        }
    }
    pub fn effective_cos_phi(&self) -> f32 {
        self.cos_phi.clamp(0.4, 1.0)
    }
    pub fn effective_efficiency(&self) -> f32 {
        if self.efficiency > 0.1 {
            self.efficiency.clamp(0.1, 1.0)
        } else {
            1.0
        }
    }
    pub fn effective_length(&self) -> f32 {
        self.length_m.max(0.0)
    }
    pub fn effective_ambient(&self) -> f32 {
        self.ambient_c.clamp(5.0, 60.0)
    }
    pub fn effective_grouping(&self) -> u32 {
        self.grouped_circuits.max(1)
    }
    pub fn effective_parallel(&self) -> u32 {
        self.parallel_conductors.max(1)
    }
    pub fn effective_dv_limit(&self) -> f32 {
        if self.allowed_dv_percent > 0.0 {
            self.allowed_dv_percent
        } else {
            self.load_type.default_dv_percent()
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, Default)]
pub struct Impedance {
    pub r_ohm: f32,
    pub x_ohm: f32,
}

impl Impedance {
    pub fn magnitude(self) -> f32 {
        (self.r_ohm * self.r_ohm + self.x_ohm * self.x_ohm).sqrt()
    }
    pub fn add(self, other: Impedance) -> Impedance {
        Impedance {
            r_ohm: self.r_ohm + other.r_ohm,
            x_ohm: self.x_ohm + other.x_ohm,
        }
    }
    pub fn scaled(self, k: f32) -> Impedance {
        Impedance {
            r_ohm: self.r_ohm * k,
            x_ohm: self.x_ohm * k,
        }
    }
}

/// Short-circuit current at the LV terminals of a MV/LV transformer (kA),
/// nominal without voltage factor: Icc3 = S / (√3 · U · uk).
pub fn transformer_icc_ka(kva: f32, uk_percent: f32, secondary_v: f32) -> f32 {
    if kva <= 0.0 || uk_percent <= 0.0 || secondary_v <= 0.0 {
        return 0.0;
    }
    let s = kva * 1000.0;
    let z = (uk_percent / 100.0) * secondary_v * secondary_v / s;
    if z <= 0.0 {
        0.0
    } else {
        secondary_v / (3.0f32.sqrt() * z) / 1000.0
    }
}

/// Equivalent source impedance at the origin (Ω).
/// For three-phase systems this is the per-phase star impedance; for
/// single-phase systems it is the loop (phase + neutral) impedance.
pub fn source_impedance(input: &CircuitInput) -> Impedance {
    let u = input.effective_voltage();
    match input.source.mode {
        SourceMode::Transformer => {
            let s = (input.source.trafo_kva.max(0.0)) * 1000.0;
            let u_t = if input.source.trafo_secondary_v > 1.0 {
                input.source.trafo_secondary_v
            } else {
                u
            };
            if s <= 0.0 || input.source.trafo_uk_percent <= 0.0 {
                return Impedance::default();
            }
            let z = (input.source.trafo_uk_percent / 100.0) * u_t * u_t / s;
            let r = (input.source.trafo_pcu_percent.max(0.0) / 100.0) * u_t * u_t / s;
            let r = r.min(z * 0.98);
            let x = (z * z - r * r).max(0.0).sqrt();
            // Scale if the system nominal voltage differs from the transformer secondary.
            let k = if u_t > 0.0 { u / u_t } else { 1.0 };
            Impedance {
                r_ohm: r * k,
                x_ohm: x * k,
            }
        }
        SourceMode::GivenIcc => {
            let icc_ka = input.source.given_icc_ka.max(0.0);
            if icc_ka <= 0.0 {
                return Impedance::default();
            }
            let icc = icc_ka * 1000.0;
            let z = match input.system {
                SystemType::ThreePhase => C_MAX * u / (3.0f32.sqrt() * icc),
                SystemType::SinglePhase => C_MAX * u / icc,
            };
            let rx = input.source.given_rx.clamp(0.0, 5.0);
            // rx = R / X
            let x = z / (1.0 + rx * rx).sqrt();
            let r = rx * x;
            Impedance { r_ohm: r, x_ohm: x }
        }
    }
}

pub fn line_impedance(
    length_m: f32,
    section_mm2: f32,
    material: ConductorMaterial,
    parallel: u32,
    hot: bool,
) -> Impedance {
    let l = length_m.max(0.0);
    let s = section_mm2.max(0.01);
    let p = parallel.max(1) as f32;
    let rho = match (material, hot) {
        (ConductorMaterial::Copper, false) => RHO20_CU,
        (ConductorMaterial::Aluminium, false) => RHO20_AL,
        (ConductorMaterial::Copper, true) => RHO_OP_CU,
        (ConductorMaterial::Aluminium, true) => RHO_OP_AL,
    };
    Impedance {
        r_ohm: rho * l / (s * p),
        x_ohm: X_CABLE_PER_M * l / p,
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, Default)]
pub struct ShortCircuitResult {
    pub icc_origin_ka: f32,
    pub icc3_end_ka: f32,
    pub icc1_end_ka: f32,
    pub icc1_min_ka: f32,
    pub source_r_ohm: f32,
    pub source_x_ohm: f32,
    pub line_r_ohm: f32,
    pub line_x_ohm: f32,
}

/// Prospective short-circuit currents at the origin and at the end of the
/// cable. `section_mm2` selects the cable cross-section used for the line.
pub fn short_circuit(input: &CircuitInput, section_mm2: f32) -> ShortCircuitResult {
    let u = input.effective_voltage();
    let src = source_impedance(input);
    let line = line_impedance(
        input.effective_length(),
        section_mm2.max(0.01),
        input.material,
        input.effective_parallel(),
        false,
    );
    let total = src.add(line);
    match input.system {
        SystemType::ThreePhase => {
            let icc_origin = if src.magnitude() > 1e-9 {
                C_MAX * u / (3.0f32.sqrt() * src.magnitude()) / 1000.0
            } else {
                0.0
            };
            let icc3 = if total.magnitude() > 1e-9 {
                C_MAX * u / (3.0f32.sqrt() * total.magnitude()) / 1000.0
            } else {
                0.0
            };
            let u0 = u / 3.0f32.sqrt();
            // Conservative: neutral impedance equal to the phase impedance.
            let z_loop = total.magnitude() * 2.0;
            let icc1 = if z_loop > 1e-9 {
                C_MAX * u0 / z_loop / 1000.0
            } else {
                0.0
            };
            let icc1_min = if z_loop > 1e-9 {
                C_MIN * u0 / z_loop / 1000.0
            } else {
                0.0
            };
            ShortCircuitResult {
                icc_origin_ka: icc_origin,
                icc3_end_ka: icc3,
                icc1_end_ka: icc1,
                icc1_min_ka: icc1_min,
                source_r_ohm: src.r_ohm,
                source_x_ohm: src.x_ohm,
                line_r_ohm: line.r_ohm,
                line_x_ohm: line.x_ohm,
            }
        }
        SystemType::SinglePhase => {
            // Source impedance is already the loop impedance.
            let icc_origin = if src.magnitude() > 1e-9 {
                C_MAX * u / src.magnitude() / 1000.0
            } else {
                0.0
            };
            let z_loop = src.add(line.scaled(2.0));
            let icc = if z_loop.magnitude() > 1e-9 {
                C_MAX * u / z_loop.magnitude() / 1000.0
            } else {
                0.0
            };
            let icc_min = if z_loop.magnitude() > 1e-9 {
                C_MIN * u / z_loop.magnitude() / 1000.0
            } else {
                0.0
            };
            ShortCircuitResult {
                icc_origin_ka: icc_origin,
                icc3_end_ka: icc,
                icc1_end_ka: icc,
                icc1_min_ka: icc_min,
                source_r_ohm: src.r_ohm,
                source_x_ohm: src.x_ohm,
                line_r_ohm: line.r_ohm,
                line_x_ohm: line.x_ohm,
            }
        }
    }
}

// IEC 60364-5-52 base ampacity (A) for copper, 3 loaded conductors, 30 °C.
// Rows: sections 1.5 .. 300 mm². Columns: B1, B2, C, E, F.
const AMPACITY_PVC_CU: [[f32; 5]; 16] = [
    [13.5, 13.0, 15.5, 17.5, 19.5],
    [18.0, 17.5, 21.0, 24.0, 27.0],
    [24.0, 23.0, 28.0, 32.0, 36.0],
    [31.0, 29.0, 36.0, 41.0, 46.0],
    [42.0, 39.0, 50.0, 57.0, 63.0],
    [56.0, 52.0, 68.0, 76.0, 85.0],
    [73.0, 68.0, 89.0, 96.0, 112.0],
    [89.0, 83.0, 110.0, 119.0, 138.0],
    [108.0, 99.0, 134.0, 144.0, 168.0],
    [136.0, 125.0, 171.0, 184.0, 213.0],
    [164.0, 150.0, 207.0, 223.0, 258.0],
    [188.0, 172.0, 239.0, 259.0, 299.0],
    [216.0, 196.0, 275.0, 299.0, 344.0],
    [245.0, 223.0, 314.0, 341.0, 392.0],
    [286.0, 261.0, 370.0, 403.0, 461.0],
    [328.0, 298.0, 424.0, 464.0, 530.0],
];

const AMPACITY_XLPE_CU: [[f32; 5]; 16] = [
    [17.0, 16.5, 19.0, 22.0, 24.0],
    [23.0, 22.0, 26.0, 30.0, 33.0],
    [30.0, 29.0, 35.0, 40.0, 44.0],
    [38.0, 37.0, 45.0, 51.0, 56.0],
    [51.0, 48.0, 61.0, 70.0, 77.0],
    [68.0, 63.0, 81.0, 94.0, 104.0],
    [89.0, 82.0, 106.0, 119.0, 141.0],
    [109.0, 99.0, 131.0, 148.0, 176.0],
    [130.0, 118.0, 158.0, 180.0, 216.0],
    [164.0, 149.0, 200.0, 232.0, 275.0],
    [197.0, 179.0, 241.0, 282.0, 335.0],
    [225.0, 206.0, 278.0, 328.0, 391.0],
    [257.0, 233.0, 318.0, 379.0, 454.0],
    [290.0, 264.0, 362.0, 434.0, 522.0],
    [338.0, 308.0, 424.0, 514.0, 615.0],
    [386.0, 352.0, 486.0, 593.0, 710.0],
];

/// Base ampacity in amperes for a standard section (interpolated if needed).
pub fn ampacity_base(
    section_mm2: f32,
    material: ConductorMaterial,
    insulation: Insulation,
    method: InstallationMethod,
) -> f32 {
    let table = match insulation {
        Insulation::Pvc => &AMPACITY_PVC_CU,
        Insulation::Xlpe => &AMPACITY_XLPE_CU,
    };
    let col = method.index();
    let s = section_mm2.max(0.1);
    // Find the bracketing standard sections.
    if s <= STANDARD_SECTIONS_MM2[0] {
        let base = table[0][col] * (s / STANDARD_SECTIONS_MM2[0]).powf(0.7);
        return apply_material(base, material);
    }
    for i in 0..STANDARD_SECTIONS_MM2.len() - 1 {
        let a = STANDARD_SECTIONS_MM2[i];
        let b = STANDARD_SECTIONS_MM2[i + 1];
        if s >= a && s <= b {
            let t = (s - a) / (b - a);
            let base = table[i][col] + (table[i + 1][col] - table[i][col]) * t;
            return apply_material(base, material);
        }
    }
    let last_i = STANDARD_SECTIONS_MM2.len() - 1;
    let extra = (s / STANDARD_SECTIONS_MM2[last_i]).powf(0.7);
    apply_material(table[last_i][col] * extra, material)
}

fn apply_material(value: f32, material: ConductorMaterial) -> f32 {
    match material {
        ConductorMaterial::Copper => value,
        ConductorMaterial::Aluminium => value * 0.78,
    }
}

/// Ambient temperature correction factor (interpolated).
pub fn ambient_factor(insulation: Insulation, ambient_c: f32) -> f32 {
    let table = insulation.ambient_table();
    let t = ambient_c.clamp(table[0].0, table[table.len() - 1].0);
    for pair in table.windows(2) {
        let (ta, ka) = pair[0];
        let (tb, kb) = pair[1];
        if t >= ta && t <= tb {
            let u = if tb > ta { (t - ta) / (tb - ta) } else { 0.0 };
            return ka + (kb - ka) * u;
        }
    }
    table[table.len() - 1].1
}

/// Grouping correction factor for bunched circuits (IEC 60364-5-52 table B.52.17,
/// bunched in air / on a surface, conservative).
pub fn grouping_factor(grouped_circuits: u32) -> f32 {
    const TABLE: [(u32, f32); 12] = [
        (1, 1.00),
        (2, 0.80),
        (3, 0.70),
        (4, 0.65),
        (5, 0.60),
        (6, 0.57),
        (7, 0.54),
        (8, 0.52),
        (9, 0.50),
        (10, 0.50),
        (11, 0.50),
        (12, 0.50),
    ];
    let n = grouped_circuits.clamp(1, 12);
    TABLE
        .iter()
        .find(|(count, _)| *count == n)
        .map(|(_, f)| *f)
        .unwrap_or(0.5)
}

/// Current-carrying capacity after temperature and grouping corrections.
pub fn ampacity_corrected(
    input: &CircuitInput,
    section_mm2: f32,
) -> (f32, f32, f32, f32) {
    let base = ampacity_base(
        section_mm2,
        input.material,
        input.insulation,
        input.method,
    );
    let kt = ambient_factor(input.insulation, input.effective_ambient());
    let kg = grouping_factor(input.effective_grouping());
    let parallel = input.effective_parallel() as f32;
    (base * kt * kg * parallel, base, kt, kg)
}

/// Load current in amperes.
pub fn load_current(input: &CircuitInput) -> f32 {
    if input.current_a > 0.0 {
        return input.current_a;
    }
    let p = input.power_kw.max(0.0) * 1000.0;
    let cos = input.effective_cos_phi();
    let eff = input.effective_efficiency();
    let u = input.effective_voltage();
    match input.system {
        SystemType::SinglePhase => p / (u * cos * eff),
        SystemType::ThreePhase => p / (3.0f32.sqrt() * u * cos * eff),
    }
}

/// Voltage drop in volts and percent for the given section and load current.
pub fn voltage_drop(input: &CircuitInput, section_mm2: f32) -> (f32, f32) {
    let ib = load_current(input);
    let cos = input.effective_cos_phi();
    let sin = (1.0 - cos * cos).max(0.0).sqrt();
    let line = line_impedance(
        input.effective_length(),
        section_mm2.max(0.01),
        input.material,
        input.effective_parallel(),
        true,
    );
    let coeff = match input.system {
        SystemType::SinglePhase => 2.0,
        SystemType::ThreePhase => 3.0f32.sqrt(),
    };
    let drop = coeff * ib * (line.r_ohm * cos + line.x_ohm * sin);
    let u = input.effective_voltage();
    let pct = if u > 0.0 { drop / u * 100.0 } else { 0.0 };
    (drop, pct)
}

/// Suggested PE cross-section per CEI 64-8 / IEC 60364-5-54 table 54.2.
pub fn pe_section_mm2(phase_mm2: f32) -> f32 {
    let s = phase_mm2.max(0.0);
    if s <= 16.0 {
        // Use the same standard section (minimum 1.5 for protected conductors).
        let target = s.max(1.5);
        STANDARD_SECTIONS_MM2
            .iter()
            .copied()
            .find(|v| *v >= target - 1e-3)
            .unwrap_or(target)
    } else if s <= 35.0 {
        16.0
    } else {
        let half = s * 0.5;
        STANDARD_SECTIONS_MM2
            .iter()
            .copied()
            .find(|v| *v >= half - 1e-3)
            .unwrap_or(half)
    }
}

/// Next standard nominal rating ≥ current.
pub fn next_standard_in(current_a: f32) -> f32 {
    for rating in STANDARD_IN_A {
        if rating >= current_a - 1e-3 {
            return rating;
        }
    }
    STANDARD_IN_A[STANDARD_IN_A.len() - 1]
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CircuitResult {
    pub ok: bool,
    pub ib_a: f32,
    pub in_a: f32,
    pub in_auto: bool,
    pub section_mm2: f32,
    pub pe_section_mm2: f32,
    pub iz_base_a: f32,
    pub iz_a: f32,
    pub kt: f32,
    pub kg: f32,
    pub delta_v: f32,
    pub delta_v_percent: f32,
    pub allowed_dv_percent: f32,
    pub voltage_drop_ok: bool,
    pub ampacity_ok: bool,
    pub short_circuit: ShortCircuitResult,
    pub magnetic_threshold_a: f32,
    pub magnetic_ok: Option<bool>,
    pub breaking_ok: Option<bool>,
    pub adiabatic_min_mm2: f32,
    pub adiabatic_time_s: f32,
    pub adiabatic_ok: Option<bool>,
    pub warnings: Vec<String>,
    pub notes: Vec<String>,
}

fn parse_section(input: &CircuitInput) -> f32 {
    if input.section_mm2 > 0.0 {
        input.section_mm2
    } else {
        input.load_type.min_section_mm2()
    }
}

/// Full calculation: load current, protective rating, automatic or fixed
/// section, voltage drop, short-circuit currents and practical checks.
pub fn calculate_circuit(input: &CircuitInput) -> CircuitResult {
    let mut warnings = Vec::new();
    let mut notes = Vec::new();
    let ib = load_current(input);
    let in_auto = input.in_a <= 0.0;
    let in_a = if in_auto {
        next_standard_in(ib)
    } else {
        input.in_a
    };
    if in_a + 1e-3 < ib {
        warnings.push(format!(
            "Corrente di impiego Ib = {:.1} A superiore a In = {:.0} A: aumentare il dispositivo di protezione.",
            ib, in_a
        ));
    }
    let allowed_dv = input.effective_dv_limit();
    let fixed_section = input.section_mm2 > 0.0;
    let mut chosen = parse_section(input);

    if !fixed_section {
        let candidate = STANDARD_SECTIONS_MM2
            .iter()
            .copied()
            .filter(|s| *s + 1e-3 >= input.load_type.min_section_mm2())
            .find(|s| {
                let (iz, _, _, _) = ampacity_corrected(input, *s);
                let (_, dv) = voltage_drop(input, *s);
                iz + 1e-3 >= in_a && iz + 1e-3 >= ib && dv <= allowed_dv + 1e-3
            });
        if let Some(s) = candidate {
            chosen = s;
        } else {
            // Pick the largest standard section and report why it fails.
            chosen = *STANDARD_SECTIONS_MM2.last().unwrap_or(&300.0);
            warnings.push(format!(
                "Nessuna sezione standard fino a {:.0} mm² soddisfa insieme portata e caduta di tensione: valutare conduttori in parallelo o tratta più corta.",
                chosen
            ));
        }
    }

    let (iz, iz_base, kt, kg) = ampacity_corrected(input, chosen);
    let (dv, dv_pct) = voltage_drop(input, chosen);
    let ampacity_ok = iz + 1e-3 >= in_a && iz + 1e-3 >= ib;
    if !ampacity_ok {
        warnings.push(format!(
            "Portata corretta Iz = {:.1} A (base {:.1} A × kt {:.2} × kg {:.2}) inferiore a In = {:.0} A.",
            iz, iz_base, kt, kg, in_a
        ));
    }
    let voltage_drop_ok = dv_pct <= allowed_dv + 1e-3;
    if !voltage_drop_ok {
        warnings.push(format!(
            "Caduta di tensione {:.2}% superiore al limite {:.1}%.",
            dv_pct, allowed_dv
        ));
    }
    if input.effective_parallel() > 1 && !fixed_section {
        notes.push(format!(
            "Calcolo eseguito con {} conduttori in parallelo per fase.",
            input.effective_parallel()
        ));
    }

    let sc = short_circuit(input, chosen);
    let icc_end = match input.system {
        SystemType::ThreePhase => sc.icc3_end_ka,
        SystemType::SinglePhase => sc.icc1_end_ka,
    };
    let breaking_ok = if input.breaking_capacity_ka > 0.0 {
        let ok = input.breaking_capacity_ka + 1e-3 >= sc.icc_origin_ka;
        if !ok {
            warnings.push(format!(
                "Potere di interruzione {:.1} kA inferiore alla Icc presunta all'origine {:.2} kA: scegliere un dispositivo con Icu ≥ {:.1} kA.",
                input.breaking_capacity_ka,
                sc.icc_origin_ka,
                sc.icc_origin_ka.max(input.breaking_capacity_ka)
            ));
        }
        Some(ok)
    } else {
        notes.push(format!(
            "Verificare Icu del dispositivo ≥ {:.2} kA (Icc presunta all'origine).",
            sc.icc_origin_ka
        ));
        None
    };

    let magnetic_threshold = input.curve.magnetic_multiplier() * in_a;
    let icc1_min_a = sc.icc1_min_ka * 1000.0;
    let magnetic_ok = if icc1_min_a > 0.0 {
        let ok = icc1_min_a + 1e-3 >= magnetic_threshold;
        if !ok {
            warnings.push(format!(
                "Corrente minima di guasto fase-neutro a fondo linea {:.0} A < soglia magnetica {:.0} A ({} × In): verificare il coordinamento (curva B, sezione maggiore o differenziale) e i tempi di interruzione (CEI 64-8 411.3.2.2).",
                icc1_min_a, magnetic_threshold, input.curve.magnetic_multiplier()
            ));
        }
        Some(ok)
    } else {
        None
    };

    // Adiabatic check of the phase conductor for the disconnection time.
    let k = match (input.material, input.insulation) {
        (ConductorMaterial::Copper, Insulation::Pvc) => input.insulation.k_adiabatic_cu(),
        (ConductorMaterial::Copper, Insulation::Xlpe) => input.insulation.k_adiabatic_cu(),
        (ConductorMaterial::Aluminium, Insulation::Pvc) => input.insulation.k_adiabatic_al(),
        (ConductorMaterial::Aluminium, Insulation::Xlpe) => input.insulation.k_adiabatic_al(),
    };
    let disconnect_t = if input.disconnect_time_s > 0.0 {
        input.disconnect_time_s
    } else {
        0.4
    };
    // When the instantaneous magnetic threshold is met, a current-limiting
    // breaker clears the fault well below the conventional disconnection
    // time; 0.05 s is a cautious estimate for the adiabatic check. Otherwise
    // the full conventional time (0.4 s final circuits, 5 s distribution) is used.
    let t = if magnetic_ok == Some(true) {
        disconnect_t.min(0.05)
    } else {
        disconnect_t
    };
    let s_min = (icc_end * 1000.0 * t.sqrt() / k).max(0.0);
    let adiabatic_ok = if icc_end > 0.0 {
        let ok = chosen + 1e-3 >= s_min;
        if !ok {
            warnings.push(format!(
                "Verifica adiabatica: con Icc a fondo linea {:.2} kA per {:.2} s serve almeno {:.1} mm² (k = {:.0}); verificare la curva/energia limitata del dispositivo o aumentare la sezione.",
                icc_end, t, s_min, k
            ));
        }
        Some(ok)
    } else {
        None
    };

    notes.push(format!(
        "Sorgente: {} · Icc origine {:.2} kA · Icc fondo linea {:.2} kA (fase-neutro minima {:.2} kA).",
        match input.source.mode {
            SourceMode::Transformer => format!(
                "trasformatore {} kVA {} kV uk {}% pcu {}%",
                input.source.trafo_kva,
                input.source.trafo_secondary_v / 1000.0,
                input.source.trafo_uk_percent,
                input.source.trafo_pcu_percent
            ),
            SourceMode::GivenIcc => format!("Icc nota {:.2} kA", input.source.given_icc_ka),
        },
        sc.icc_origin_ka,
        match input.system {
            SystemType::ThreePhase => sc.icc3_end_ka,
            SystemType::SinglePhase => sc.icc1_end_ka,
        },
        sc.icc1_min_ka
    ));
    notes.push(
        "Calcolo preliminare secondo CEI 64-8 / IEC 60364-5-52 / IEC 60909: verificare tabelle, condizioni di posa reali e dati del costruttore; la responsabilità del progetto resta del professionista abilitato."
            .to_string(),
    );

    // The adiabatic check uses a simplified assumed clearing time and is
    // reported as an advisory warning; it does not by itself fail the sizing.
    let ok = ampacity_ok
        && voltage_drop_ok
        && in_a + 1e-3 >= ib
        && breaking_ok.unwrap_or(true);

    CircuitResult {
        ok,
        ib_a: ib,
        in_a,
        in_auto,
        section_mm2: chosen,
        pe_section_mm2: pe_section_mm2(chosen),
        iz_base_a: iz_base,
        iz_a: iz,
        kt,
        kg,
        delta_v: dv,
        delta_v_percent: dv_pct,
        allowed_dv_percent: allowed_dv,
        voltage_drop_ok,
        ampacity_ok,
        short_circuit: sc,
        magnetic_threshold_a: magnetic_threshold,
        magnetic_ok,
        breaking_ok,
        adiabatic_min_mm2: s_min,
        adiabatic_time_s: t,
        adiabatic_ok,
        warnings,
        notes,
    }
}

/// Plain-text Italian report suitable for a note on a schematic or the CLI.
pub fn format_result_it(input: &CircuitInput, r: &CircuitResult) -> String {
    let mut s = String::new();
    use std::fmt::Write;
    let _ = writeln!(s, "CALCOLO CIRCUITO — {}", input.system.label_it());
    let _ = writeln!(
        s,
        "Carico: {:.2} kW, cos fi {:.2}, resa {:.2} → Ib = {:.1} A",
        input.power_kw,
        input.effective_cos_phi(),
        input.effective_efficiency(),
        r.ib_a
    );
    let _ = writeln!(
        s,
        "Protezione: In = {:.0} A {} · curva {} · soglia magnetica {:.0} A",
        r.in_a,
        if r.in_auto { "(automatica)" } else { "(fissata)" },
        input.curve.label_it(),
        r.magnetic_threshold_a
    );
    let _ = writeln!(
        s,
        "Cavo: {} {} · {:.0} m · posa {} · {} conduttori in parallelo",
        input.material.label_it(),
        input.insulation.label_it(),
        input.effective_length(),
        input.method.label_it(),
        input.effective_parallel()
    );
    let _ = writeln!(
        s,
        "Sezione fase: {:.1} mm² · PE: {:.1} mm²",
        r.section_mm2, r.pe_section_mm2
    );
    let _ = writeln!(
        s,
        "Portata: base {:.1} A × kt {:.2} × kg {:.2} = {:.1} A ({} )",
        r.iz_base_a,
        r.kt,
        r.kg,
        r.iz_a,
        if r.ampacity_ok { "OK" } else { "NON VERIFICATA" }
    );
    let _ = writeln!(
        s,
        "Caduta di tensione: {:.1} V = {:.2}% (limite {:.1}% — {})",
        r.delta_v,
        r.delta_v_percent,
        r.allowed_dv_percent,
        if r.voltage_drop_ok { "OK" } else { "NON VERIFICATA" }
    );
    let _ = writeln!(
        s,
        "Icc presunta: origine {:.2} kA · fondo linea {:.2} kA · fase-neutro minima {:.2} kA (c max {:.2}, c min {:.2})",
        r.short_circuit.icc_origin_ka,
        match input.system {
            SystemType::ThreePhase => r.short_circuit.icc3_end_ka,
            SystemType::SinglePhase => r.short_circuit.icc1_end_ka,
        },
        r.short_circuit.icc1_min_ka,
        C_MAX,
        C_MIN
    );
    let _ = writeln!(
        s,
        "Verifica adiabatica: sezione minima {:.1} mm² (t = {:.2} s) — {}",
        r.adiabatic_min_mm2,
        r.adiabatic_time_s,
        match r.adiabatic_ok {
            Some(true) => "OK",
            Some(false) => "NON VERIFICATA",
            None => "n/d",
        }
    );
    let _ = writeln!(
        s,
        "Esito complessivo: {}",
        if r.ok { "POSITIVO" } else { "DA VERIFICARE" }
    );
    if !r.warnings.is_empty() {
        s.push_str("Avvertenze:\n");
        for w in &r.warnings {
            let _ = writeln!(s, "- {w}");
        }
    }
    s
}
