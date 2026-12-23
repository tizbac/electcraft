//! `electcraft-cli`: inspect, validate, convert and export ElectCraft `.ecsch`
//! projects, generate examples, export symbol catalogues and run circuit
//! sizing / short-circuit calculations without the GUI.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand, ValueEnum};

macro_rules! outln {
    ($($arg:tt)*) => {{
        use std::io::Write;
        let _ = writeln!(std::io::stdout(), $($arg)*);
    }};
}
use electcraft_core::calc::{
    CircuitInput, ConductorMaterial, Curve, Insulation, InstallationMethod, LoadType, SourceMode,
    SystemType, calculate_circuit, format_result_it,
};
use electcraft_core::model::Project;
use electcraft_core::samples::{catalog_project, sample_projects};
use electcraft_core::symbols;
use electcraft_core::validate::validate_project;
use electcraft_core::{RenderOptions, dxf, pdf, svg};

#[derive(Parser)]
#[command(
    name = "electcraft-cli",
    version,
    about = "ElectCraft: progetti di impianti elettrici e quadri in formato .ecsch"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Mostra riepilogo del progetto e diagnostica
    Inspect {
        file: PathBuf,
        #[arg(long)]
        json: bool,
    },
    /// Verifica il progetto (errori e avvisi); esce con codice 1 se ci sono errori
    Validate {
        file: PathBuf,
        #[arg(long)]
        json: bool,
    },
    /// Crea un nuovo progetto .ecsch
    New {
        #[arg(short, long)]
        out: PathBuf,
        /// Modello: vuoto, civile, industriale, fotovoltaico, catalogo
        #[arg(long, default_value = "vuoto")]
        sample: String,
    },
    /// Scrive tutti i progetti di esempio .ecsch nella cartella indicata
    Examples {
        #[arg(long, alias = "out", default_value = "examples")]
        out_dir: PathBuf,
    },
    /// Esporta una o tutte le tavole in SVG
    ExportSvg {
        file: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
        /// Numero tavola (1-based). Se omesso con --all esporta tutte.
        #[arg(long)]
        page: Option<usize>,
        #[arg(long)]
        all: bool,
        #[arg(long)]
        grid: bool,
        #[arg(long)]
        no_title_block: bool,
        #[arg(long)]
        no_labels: bool,
    },
    /// Esporta il progetto in PDF vettoriale (tutte le tavole o una sola)
    ExportPdf {
        file: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
        #[arg(long)]
        page: Option<usize>,
        #[arg(long)]
        grid: bool,
        #[arg(long)]
        no_title_block: bool,
    },
    /// Esporta il progetto in DXF R12 (tutte le tavole affiancate o una sola)
    ExportDxf {
        file: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
        #[arg(long)]
        page: Option<usize>,
        #[arg(long)]
        grid: bool,
        #[arg(long)]
        no_title_block: bool,
    },
    /// Esporta il catalogo completo di tutti i simboli in SVG
    ExportLibrary {
        #[arg(short, long)]
        out: PathBuf,
    },
    /// Stampa il progetto (o una tavola) tramite lp/lpr; --dry-run salva solo il PDF
    Print {
        file: PathBuf,
        #[arg(long)]
        page: Option<usize>,
        #[arg(long, default_value_t = 1)]
        copies: u32,
        #[arg(long)]
        printer: Option<String>,
        #[arg(long)]
        dry_run: bool,
        #[arg(long)]
        grid: bool,
        #[arg(long)]
        no_title_block: bool,
    },
    /// Elenca i simboli della libreria (id stabili, nome, categoria, riferimento CEI)
    Symbols {
        #[arg(long)]
        json: bool,
        #[arg(long)]
        filter: Option<String>,
    },
    /// Calcolo corrente di corto presunta e sezione conduttori
    Calc(CalcArgs),
}

#[derive(Parser, Debug)]
struct CalcArgs {
    #[arg(long, value_enum, default_value = "trifase")]
    system: SystemArg,
    /// Tensione nominale (default 230 V monofase, 400 V trifase)
    #[arg(long)]
    voltage: Option<f32>,
    #[arg(long, default_value_t = 15.0)]
    power_kw: f32,
    #[arg(long, default_value_t = 0.9)]
    cos_phi: f32,
    #[arg(long, default_value_t = 0.95)]
    efficiency: f32,
    #[arg(long, default_value_t = 0.0)]
    current_a: f32,
    #[arg(long, value_enum, default_value = "motor")]
    load_type: LoadTypeArg,
    #[arg(long, default_value_t = 40.0)]
    length_m: f32,
    #[arg(long, value_enum, default_value = "cu")]
    material: MaterialArg,
    #[arg(long, value_enum, default_value = "pvc")]
    insulation: InsulationArg,
    #[arg(long, value_enum, default_value = "c")]
    method: MethodArg,
    #[arg(long, default_value_t = 30.0)]
    ambient_c: f32,
    #[arg(long, default_value_t = 1)]
    grouped: u32,
    #[arg(long, default_value_t = 1)]
    parallel: u32,
    #[arg(long, default_value_t = 0.0)]
    section: f32,
    #[arg(long, default_value_t = 0.0)]
    allowed_dv: f32,
    #[arg(long, default_value_t = 0.0)]
    in_a: f32,
    #[arg(long, value_enum, default_value = "c")]
    curve: CurveArg,
    #[arg(long, default_value_t = 0.0)]
    icu_ka: f32,
    #[arg(long, default_value_t = 0.4)]
    disconnect_time: f32,
    #[arg(long, value_enum, default_value = "transformer")]
    source: SourceArg,
    #[arg(long, default_value_t = 630.0)]
    trafo_kva: f32,
    #[arg(long, default_value_t = 6.0)]
    uk: f32,
    #[arg(long, default_value_t = 1.2)]
    pcu: f32,
    #[arg(long, default_value_t = 400.0)]
    trafo_v: f32,
    #[arg(long, default_value_t = 10.0)]
    icc_ka: f32,
    #[arg(long, default_value_t = 0.2)]
    rx: f32,
    #[arg(long)]
    json: bool,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum SystemArg {
    Mono,
    Trifase,
}
#[derive(Clone, Copy, Debug, ValueEnum)]
enum LoadTypeArg {
    Lighting,
    Socket,
    Power,
    Motor,
    Generic,
}
#[derive(Clone, Copy, Debug, ValueEnum)]
enum MaterialArg {
    Cu,
    Al,
}
#[derive(Clone, Copy, Debug, ValueEnum)]
enum InsulationArg {
    Pvc,
    Xlpe,
}
#[derive(Clone, Copy, Debug, ValueEnum)]
enum MethodArg {
    B1,
    B2,
    C,
    E,
    F,
}
#[derive(Clone, Copy, Debug, ValueEnum)]
enum CurveArg {
    B,
    C,
    D,
    K,
    Z,
}
#[derive(Clone, Copy, Debug, ValueEnum)]
enum SourceArg {
    Transformer,
    Icc,
}

fn render_options(grid: bool, no_title_block: bool, no_labels: bool) -> RenderOptions {
    RenderOptions {
        show_grid: grid,
        show_title_block: !no_title_block,
        show_labels: !no_labels,
        ..RenderOptions::default()
    }
}

fn read_project(path: &Path) -> Result<Project, String> {
    let data = fs::read_to_string(path)
        .map_err(|e| format!("impossibile leggere {}: {e}", path.display()))?;
    Project::from_ecsch(&data).map_err(|e| format!("{}: {e}", path.display()))
}

fn write_file(path: &Path, data: impl AsRef<[u8]>) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("impossibile creare {}: {e}", parent.display()))?;
        }
    }
    fs::write(path, data).map_err(|e| format!("impossibile scrivere {}: {e}", path.display()))
}

fn make_project(sample: &str) -> Option<Result<Project, String>> {
    match sample {
        "vuoto" | "empty" => Some(Ok(electcraft_core::samples::empty_project())),
        "catalogo" | "catalog" => Some(Ok(catalog_project())),
        other => sample_projects()
            .into_iter()
            .find(|s| s.id == other)
            .map(|s| Ok(s.project))
            .or_else(|| {
                Some(Err(format!(
                    "modello sconosciuto \"{other}\" (usa: vuoto, civile, industriale, fotovoltaico, catalogo)"
                )))
            }),
    }
}

fn calc_args_to_input(a: &CalcArgs) -> CircuitInput {
    let system = match a.system {
        SystemArg::Mono => SystemType::SinglePhase,
        SystemArg::Trifase => SystemType::ThreePhase,
    };
    let default_voltage = match system {
        SystemType::SinglePhase => 230.0,
        SystemType::ThreePhase => 400.0,
    };
    let mut input = CircuitInput {
        system,
        voltage_v: a.voltage.unwrap_or(default_voltage),
        power_kw: a.power_kw,
        cos_phi: a.cos_phi,
        efficiency: a.efficiency,
        current_a: a.current_a,
        load_type: match a.load_type {
            LoadTypeArg::Lighting => LoadType::Lighting,
            LoadTypeArg::Socket => LoadType::Socket,
            LoadTypeArg::Power => LoadType::Power,
            LoadTypeArg::Motor => LoadType::Motor,
            LoadTypeArg::Generic => LoadType::Generic,
        },
        length_m: a.length_m,
        material: match a.material {
            MaterialArg::Cu => ConductorMaterial::Copper,
            MaterialArg::Al => ConductorMaterial::Aluminium,
        },
        insulation: match a.insulation {
            InsulationArg::Pvc => Insulation::Pvc,
            InsulationArg::Xlpe => Insulation::Xlpe,
        },
        method: match a.method {
            MethodArg::B1 => InstallationMethod::B1,
            MethodArg::B2 => InstallationMethod::B2,
            MethodArg::C => InstallationMethod::C,
            MethodArg::E => InstallationMethod::E,
            MethodArg::F => InstallationMethod::F,
        },
        ambient_c: a.ambient_c,
        grouped_circuits: a.grouped,
        parallel_conductors: a.parallel,
        section_mm2: a.section,
        allowed_dv_percent: a.allowed_dv,
        in_a: a.in_a,
        curve: match a.curve {
            CurveArg::B => Curve::B,
            CurveArg::C => Curve::C,
            CurveArg::D => Curve::D,
            CurveArg::K => Curve::K,
            CurveArg::Z => Curve::Z,
        },
        breaking_capacity_ka: a.icu_ka,
        disconnect_time_s: a.disconnect_time,
        ..CircuitInput::default()
    };
    input.source.mode = match a.source {
        SourceArg::Transformer => SourceMode::Transformer,
        SourceArg::Icc => SourceMode::GivenIcc,
    };
    input.source.trafo_kva = a.trafo_kva;
    input.source.trafo_uk_percent = a.uk;
    input.source.trafo_pcu_percent = a.pcu;
    input.source.trafo_secondary_v = a.trafo_v;
    input.source.given_icc_ka = a.icc_ka;
    input.source.given_rx = a.rx;
    input
}

fn run(cli: Cli) -> Result<ExitCode, String> {
    match cli.command {
        Commands::Inspect { file, json } => {
            let project = read_project(&file)?;
            let report = validate_project(&project);
            let stats = project.stats();
            if json {
                let v = serde_json::json!({
                    "file": file,
                    "title": project.title,
                    "client": project.client,
                    "designer": project.designer,
                    "date": project.date,
                    "revision": project.revision,
                    "pages": project.pages.iter().enumerate().map(|(i,p)| serde_json::json!({
                        "number": i+1,
                        "title": p.title,
                        "kind": p.kind,
                        "paper": p.paper,
                        "landscape": p.landscape,
                        "elements": p.elements.len(),
                        "wires": p.wires.len(),
                        "texts": p.texts.len(),
                    })).collect::<Vec<_>>(),
                    "stats": {
                        "pages": stats.pages,
                        "elements": stats.elements,
                        "wires": stats.wires,
                        "texts": stats.texts,
                        "symbols_used": project.used_symbols().len(),
                    },
                    "validation": report,
                });
                outln!("{}", serde_json::to_string_pretty(&v).unwrap());
            } else {
                outln!("ElectCraft · {}", project.title);
                if !project.description.trim().is_empty() {
                    outln!("  {}", project.description);
                }
                outln!(
                    "  Committente: {} · Progettista: {} · Data: {} · Rev. {}",
                    if project.client.is_empty() { "—" } else { &project.client },
                    if project.designer.is_empty() { "—" } else { &project.designer },
                    if project.date.is_empty() { "—" } else { &project.date },
                    project.revision
                );
                outln!(
                    "  Tavole: {} · Elementi: {} · Fili: {} · Note: {} · Simboli distinti: {}",
                    stats.pages,
                    stats.elements,
                    stats.wires,
                    stats.texts,
                    project.used_symbols().len()
                );
                for (i, page) in project.pages.iter().enumerate() {
                    let (w, h) = page.dimensions_mm();
                    outln!(
                        "  [{:>2}] {:<38} {:<20} {} {:.0}×{:.0} mm  · {} elem, {} fili",
                        i + 1,
                        page.title,
                        page.kind.short_label(),
                        page.paper.label(),
                        w,
                        h,
                        page.elements.len(),
                        page.wires.len()
                    );
                }
                outln!(
                    "  Verifica: {} errori, {} avvisi, {} note",
                    report.errors(),
                    report.warnings(),
                    report.infos()
                );
                for d in &report.diagnostics {
                    outln!(
                        "    [{}]{} {}: {}",
                        d.severity.label_it(),
                        d.page.map(|p| format!(" tav.{p}")).unwrap_or_default(),
                        d.target,
                        d.message
                    );
                }
            }
            Ok(ExitCode::SUCCESS)
        }
        Commands::Validate { file, json } => {
            let project = read_project(&file)?;
            let report = validate_project(&project);
            if json {
                outln!("{}", serde_json::to_string_pretty(&report).unwrap());
            } else {
                outln!(
                    "{}: {} errori, {} avvisi, {} note",
                    file.display(),
                    report.errors(),
                    report.warnings(),
                    report.infos()
                );
                for d in &report.diagnostics {
                    outln!(
                        "[{}]{} {}: {}",
                        d.severity.label_it(),
                        d.page.map(|p| format!(" tav.{p}")).unwrap_or_default(),
                        d.target,
                        d.message
                    );
                }
            }
            Ok(if report.has_errors() {
                ExitCode::from(1)
            } else {
                ExitCode::SUCCESS
            })
        }
        Commands::New { out, sample } => {
            let project = make_project(&sample).unwrap()?;
            write_file(&out, project.to_ecsch().map_err(|e| e.to_string())?)?;
            outln!("Creato {} ({} tavole, modello {})", out.display(), project.pages.len(), sample);
            Ok(ExitCode::SUCCESS)
        }
        Commands::Examples { out_dir } => {
            fs::create_dir_all(&out_dir)
                .map_err(|e| format!("impossibile creare {}: {e}", out_dir.display()))?;
            for sample in sample_projects() {
                let path = out_dir.join(sample.file_name);
                let data = sample.project.to_ecsch().map_err(|e| e.to_string())?;
                write_file(&path, data)?;
                outln!(
                    "{} · {} tavole · {} · {}",
                    path.display(),
                    sample.project.pages.len(),
                    sample.title,
                    sample.description
                );
            }
            Ok(ExitCode::SUCCESS)
        }
        Commands::ExportSvg {
            file,
            out,
            page,
            all,
            grid,
            no_title_block,
            no_labels,
        } => {
            let project = read_project(&file)?;
            let opts = render_options(grid, no_title_block, no_labels);
            if let Some(n) = page {
                let idx = n.saturating_sub(1);
                let text = svg::page_to_svg(&project, idx, &opts);
                write_file(&out, text)?;
                outln!("Esportata tavola {} in {}", n, out.display());
            } else if all || project.pages.len() > 1 && out.extension().is_none() {
                fs::create_dir_all(&out)
                    .map_err(|e| format!("impossibile creare {}: {e}", out.display()))?;
                for i in 0..project.pages.len() {
                    let text = svg::page_to_svg(&project, i, &opts);
                    let name = format!("tavola_{:02}.svg", i + 1);
                    write_file(&out.join(name), text)?;
                }
                outln!("Esportate {} tavole SVG in {}", project.pages.len(), out.display());
            } else {
                let text = svg::page_to_svg(&project, 0, &opts);
                write_file(&out, text)?;
                outln!("Esportata tavola 1 in {}", out.display());
            }
            Ok(ExitCode::SUCCESS)
        }
        Commands::ExportPdf {
            file,
            out,
            page,
            grid,
            no_title_block,
        } => {
            let project = read_project(&file)?;
            let opts = render_options(grid, no_title_block, false);
            let bytes = if let Some(n) = page {
                pdf::page_to_pdf(&project, n.saturating_sub(1), &opts)
            } else {
                pdf::project_to_pdf(&project, &opts)
            };
            write_file(&out, bytes)?;
            outln!("Esportato PDF in {}", out.display());
            Ok(ExitCode::SUCCESS)
        }
        Commands::ExportDxf {
            file,
            out,
            page,
            grid,
            no_title_block,
        } => {
            let project = read_project(&file)?;
            let opts = render_options(grid, no_title_block, false);
            let text = if let Some(n) = page {
                dxf::page_to_dxf(&project, n.saturating_sub(1), &opts)
            } else {
                dxf::project_to_dxf(&project, &opts)
            };
            write_file(&out, text)?;
            outln!("Esportato DXF in {}", out.display());
            Ok(ExitCode::SUCCESS)
        }
        Commands::Print {
            file,
            page,
            copies,
            printer,
            dry_run,
            grid,
            no_title_block,
        } => {
            let project = read_project(&file)?;
            let opts = render_options(grid, no_title_block, false);
            let bytes = if let Some(n) = page {
                pdf::page_to_pdf(&project, n.saturating_sub(1), &opts)
            } else {
                pdf::project_to_pdf(&project, &opts)
            };
            let job = if project.title.trim().is_empty() {
                file.file_stem().and_then(|s| s.to_str()).unwrap_or("electcraft").to_string()
            } else {
                project.title.clone()
            };
            let safe: String = job
                .chars()
                .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
                .collect();
            let dir = std::env::temp_dir().join("electcraft-print");
            std::fs::create_dir_all(&dir).map_err(|e| format!("impossibile creare {}: {e}", dir.display()))?;
            let path = dir.join(format!("{safe}.pdf"));
            write_file(&path, &bytes)?;
            let copies = copies.max(1);
            if dry_run {
                outln!("PDF pronto per la stampa: {} ({} tavole, {} copie)", path.display(), if page.is_some() { 1 } else { project.pages.len() }, copies);
                return Ok(ExitCode::SUCCESS);
            }
            let mut lp = std::process::Command::new("lp");
            lp.arg("-t").arg(&job).arg("-n").arg(copies.to_string());
            if let Some(pr) = &printer {
                lp.arg("-d").arg(pr);
            }
            lp.arg(&path);
            match lp.output() {
                Ok(o) if o.status.success() => {
                    outln!("Inviato a stampa con lp: {}", String::from_utf8_lossy(&o.stdout).trim());
                    return Ok(ExitCode::SUCCESS);
                }
                Ok(o) => eprintln!("lp non riuscito: {}", String::from_utf8_lossy(&o.stderr).trim()),
                Err(e) => eprintln!("lp non disponibile: {e}"),
            }
            let mut lpr = std::process::Command::new("lpr");
            lpr.arg("-#").arg(copies.to_string());
            if let Some(pr) = &printer {
                lpr.arg("-P").arg(pr);
            }
            lpr.arg(&path);
            match lpr.output() {
                Ok(o) if o.status.success() => {
                    outln!("Inviato a stampa con lpr ({copies} copie)");
                    Ok(ExitCode::SUCCESS)
                }
                Ok(o) => Err(format!(
                    "stampa non riuscita (lp/lpr): {}. PDF disponibile in {}",
                    String::from_utf8_lossy(&o.stderr).trim(),
                    path.display()
                )),
                Err(e) => Err(format!("nessun servizio di stampa disponibile (lp/lpr: {e}). PDF disponibile in {}", path.display())),
            }
        }
        Commands::ExportLibrary { out } => {
            let text = svg::library_catalog_svg();
            write_file(&out, text)?;
            outln!(
                "Catalogo simboli ({} simboli) esportato in {}",
                symbols::symbols().len(),
                out.display()
            );
            Ok(ExitCode::SUCCESS)
        }
        Commands::Symbols { json, filter } => {
            let filter = filter.unwrap_or_default().to_lowercase();
            let defs: Vec<_> = symbols::symbols()
                .iter()
                .filter(|s| {
                    filter.is_empty()
                        || s.id.to_lowercase().contains(&filter)
                        || s.name.to_lowercase().contains(&filter)
                        || s.category.label_it().to_lowercase().contains(&filter)
                })
                .collect();
            if json {
                let v: Vec<_> = defs
                    .iter()
                    .map(|s| {
                        serde_json::json!({
                            "id": s.id,
                            "name": s.name,
                            "category": s.category,
                            "cei": s.cei,
                            "tag_prefix": s.tag_prefix,
                            "width_mm": s.width,
                            "height_mm": s.height,
                            "pins_single": s.pins_single.len(),
                            "pins_multi": s.pins_multi.len(),
                            "keywords": s.keywords,
                        })
                    })
                    .collect();
                outln!("{}", serde_json::to_string_pretty(&v).unwrap());
            } else {
                for s in &defs {
                    outln!(
                        "{:<30} {:<36} {:<28} {}",
                        s.id,
                        s.name,
                        s.category.label_it(),
                        s.cei
                    );
                }
                outln!("{} simboli", defs.len());
            }
            Ok(ExitCode::SUCCESS)
        }
        Commands::Calc(args) => {
            let input = calc_args_to_input(&args);
            let result = calculate_circuit(&input);
            if args.json {
                let v = serde_json::json!({
                    "input": input,
                    "result": result,
                });
                outln!("{}", serde_json::to_string_pretty(&v).unwrap());
            } else {
                print!("{}", format_result_it(&input, &result));
            }
            Ok(ExitCode::SUCCESS)
        }
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("errore: {e}");
            ExitCode::from(2)
        }
    }
}
