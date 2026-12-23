//! ElectCraft desktop application (Linux, macOS, Windows via eframe).

#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

use std::collections::VecDeque;
use std::path::{Path, PathBuf};

use electcraft_ui::{ElectApp, OpenedFile, Platform, SaveKind};

struct NativePlatform {
    opened: VecDeque<OpenedFile>,
}

impl NativePlatform {
    fn new() -> Self {
        Self {
            opened: VecDeque::new(),
        }
    }
}

impl Platform for NativePlatform {
    fn request_open(&mut self, _ctx: &eframe::egui::Context) {
        let picked = rfd::FileDialog::new()
            .add_filter("Progetto ElectCraft (.ecsch)", &["ecsch"])
            .add_filter("JSON", &["json"])
            .add_filter("Tutti i file", &["*"])
            .pick_file();
        if let Some(path) = picked {
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("progetto.ecsch")
                .to_string();
            match std::fs::read(&path) {
                Ok(bytes) => self.opened.push_back(OpenedFile {
                    name,
                    bytes,
                    path: Some(path),
                }),
                Err(e) => log::error!("apertura {}: {e}", path.display()),
            }
        }
    }

    fn poll_open(&mut self) -> Option<OpenedFile> {
        self.opened.pop_front()
    }

    fn save_as(
        &mut self,
        kind: SaveKind,
        suggested_name: &str,
        bytes: &[u8],
    ) -> Result<Option<PathBuf>, String> {
        let picked = rfd::FileDialog::new()
            .add_filter(kind.filter_name(), &[kind.extension()])
            .set_file_name(suggested_name)
            .save_file();
        let Some(mut path) = picked else {
            return Ok(None);
        };
        if path.extension().is_none() {
            path.set_extension(kind.extension());
        }
        self.save_path(kind, &path, bytes)?;
        Ok(Some(path))
    }

    fn save_path(&mut self, _kind: SaveKind, path: &Path, bytes: &[u8]) -> Result<(), String> {
        std::fs::write(path, bytes).map_err(|e| format!("impossibile scrivere {}: {e}", path.display()))
    }

    fn print_pdf(&mut self, job_name: &str, pdf: &[u8], copies: u32) -> Result<String, String> {
        let safe: String = job_name
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
            .collect();
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join("electcraft-print");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join(format!("{safe}_{stamp}.pdf"));
        std::fs::write(&path, pdf)
            .map_err(|e| format!("impossibile creare il PDF temporaneo {}: {e}", path.display()))?;
        let copies = copies.max(1);

        // 1) Try lp (CUPS) then lpr.
        let mut tried = Vec::new();
        match std::process::Command::new("lp")
            .arg("-t")
            .arg(job_name)
            .arg("-n")
            .arg(copies.to_string())
            .arg(&path)
            .output()
        {
            Ok(output) if output.status.success() => {
                let out = String::from_utf8_lossy(&output.stdout).trim().to_string();
                let detail = if out.is_empty() { "inviato a CUPS".to_string() } else { out };
                return Ok(format!("Inviato a stampa con lp: {detail} ({copies} copie)"));
            }
            Ok(output) => {
                tried.push(format!(
                    "lp: {}",
                    String::from_utf8_lossy(&output.stderr).trim()
                ));
            }
            Err(e) => tried.push(format!("lp: {e}")),
        }
        match std::process::Command::new("lpr")
            .arg("-#")
            .arg(copies.to_string())
            .arg(&path)
            .output()
        {
            Ok(output) if output.status.success() => {
                return Ok(format!("Inviato a stampa con lpr ({copies} copie)"));
            }
            Ok(output) => {
                tried.push(format!(
                    "lpr: {}",
                    String::from_utf8_lossy(&output.stderr).trim()
                ));
            }
            Err(e) => tried.push(format!("lpr: {e}")),
        }

        // 2) No usable print spooler: open the generated PDF with the system viewer.
        #[cfg(target_os = "linux")]
        let viewer = std::process::Command::new("xdg-open").arg(&path).spawn();
        #[cfg(target_os = "macos")]
        let viewer = std::process::Command::new("open").arg(&path).spawn();
        #[cfg(target_os = "windows")]
        let viewer = std::process::Command::new("cmd")
            .arg("/C")
            .arg("start")
            .arg("")
            .arg(&path)
            .spawn();
        #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
        let viewer = std::process::Command::new("xdg-open").arg(&path).spawn();
        match viewer {
            Ok(_) => Ok(format!(
                "Servizio di stampa non disponibile ({}): PDF aperto nel visualizzatore ({})",
                tried.join("; "),
                path.display()
            )),
            Err(e) => Err(format!(
                "nessun servizio di stampa utilizzabile ({}) e impossibile aprire il PDF {}: {e}",
                tried.join("; "),
                path.display()
            )),
        }
    }

    fn set_window_title(&mut self, _title: &str) {}

    fn is_web(&self) -> bool {
        false
    }
}

fn main() -> eframe::Result {
    let mut initial: Option<PathBuf> = None;
    let mut sample: Option<String> = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" | "-h" => {
                println!(
                    "ElectCraft — schemi unifilari e multifilari per impianti elettrici e quadri\n\nUso: electcraft [file.ecsch]\n     electcraft --sample civile|industriale|fotovoltaico|catalogo\n\nFormato progetto: .ecsch (JSON versionato). Export: SVG, PDF, DXF."
                );
                return Ok(());
            }
            "--version" | "-V" => {
                println!("ElectCraft {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            "--sample" => {
                if let Some(id) = args.next() {
                    sample = Some(id);
                }
            }
            s if s.starts_with('-') => {}
            other => initial = Some(PathBuf::from(other)),
        }
    }

    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1500.0, 920.0])
            .with_min_inner_size([920.0, 600.0])
            .with_title("ElectCraft"),
        ..Default::default()
    };
    eframe::run_native(
        "ElectCraft",
        options,
        Box::new(move |_cc| {
            let mut app = ElectApp::new(Box::new(NativePlatform::new()));
            if let Some(id) = sample {
                app_load_sample(&mut app, &id);
            }
            if let Some(path) = initial {
                app.open_file_at_start(path);
            }
            Ok(Box::new(app))
        }),
    )
}

fn app_load_sample(app: &mut ElectApp, id: &str) {
    app.open_sample(id);
}
