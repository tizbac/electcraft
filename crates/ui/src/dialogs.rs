//! Dialogs: about, shortcuts, CEI guide, validation report, page/project
//! settings, electrical calculation and print.

use eframe::egui::{self, RichText};
use electcraft_core::calc::{
    ConductorMaterial, Curve, Insulation, InstallationMethod, LoadType, SourceMode, SystemType,
    STANDARD_SECTIONS_MM2, calculate_circuit, format_result_it,
};
use electcraft_core::render::RenderOptions;
use electcraft_core::validate::validate_project;

use crate::{Action, DialogKind, ElectApp, severity_color};

impl ElectApp {
    pub(crate) fn dialogs(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        if let Some(msg) = self.error_message.clone() {
            let mut close = false;
            let p = self.palette.clone();
            egui::Window::new("Errore")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .default_width(480.0)
                .show(ctx, |ui| {
                    ui.label(RichText::new(msg).color(p.bad));
                    ui.add_space(6.0);
                    if ui.button("Chiudi").clicked() {
                        close = true;
                    }
                });
            if close {
                self.error_message = None;
            }
        }
        let Some(dialog) = self.dialog.clone() else {
            return;
        };
        match dialog {
            DialogKind::About => self.about_dialog(ctx),
            DialogKind::Shortcuts => self.shortcuts_dialog(ctx),
            DialogKind::Guide => self.guide_dialog(ctx),
            DialogKind::Validate => self.validate_dialog(ctx, actions),
            DialogKind::PageSettings => self.page_settings_dialog(ctx),
            DialogKind::ProjectSettings => self.project_settings_dialog(ctx),
            DialogKind::Calc => self.calc_dialog(ctx),
            DialogKind::Print => self.print_dialog(ctx, actions),
            DialogKind::ConfirmClose => self.confirm_close_dialog(ctx),
        }
    }

    fn confirm_close_dialog(&mut self, ctx: &egui::Context) {
        let file_name = self.file_name.clone();
        let mut choice: Option<u8> = None; // 1 save, 2 discard, 3 cancel
        egui::Window::new("Modifiche non salvate")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .default_width(460.0)
            .show(ctx, |ui| {
                ui.label(
                    RichText::new(format!(
                        "Il progetto «{}» contiene modifiche non salvate.",
                        file_name
                    ))
                    .strong(),
                );
                ui.add_space(4.0);
                ui.label("Vuoi salvare prima di chiudere ElectCraft?");
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if ui
                        .button(RichText::new("Salva").strong())
                        .on_hover_text("Salva il progetto e chiude ElectCraft")
                        .clicked()
                    {
                        choice = Some(1);
                    }
                    if ui
                        .button("Non salvare")
                        .on_hover_text("Chiude ElectCraft senza salvare le modifiche")
                        .clicked()
                    {
                        choice = Some(2);
                    }
                    if ui
                        .button("Annulla")
                        .on_hover_text("Torna all'editor senza chiudere (Esc)")
                        .clicked()
                    {
                        choice = Some(3);
                    }
                });
                if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    choice = Some(3);
                }
            });
        match choice {
            Some(1) => {
                let saved = self.save(false);
                if saved {
                    self.dialog = None;
                    self.allow_close = true;
                    self.status = "Progetto salvato, chiusura in corso".to_string();
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                } else {
                    // Save-as cancelled or error: keep the editor open.
                    self.dialog = None;
                    if self.error_message.is_none() {
                        self.status = "Salvataggio annullato: chiusura annullata".to_string();
                    }
                }
            }
            Some(2) => {
                self.dirty = false;
                self.allow_close = true;
                self.dialog = None;
                self.status = "Chiusura senza salvataggio".to_string();
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            Some(3) => {
                self.dialog = None;
                self.allow_close = false;
                self.status = "Chiusura annullata".to_string();
            }
            _ => {}
        }
    }

    fn about_dialog(&mut self, ctx: &egui::Context) {
        let p = self.palette.clone();
        let mut open = true;
        let mut close = false;
        egui::Window::new("Informazioni su ElectCraft")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(520.0)
            .show(ctx, |ui| {
                ui.label(RichText::new("ElectCraft").size(22.0).strong().color(p.accent));
                ui.label(format!(
                    "Versione {} - editor di schemi unifilari e multifilari per impianti elettrici e quadri",
                    env!("CARGO_PKG_VERSION")
                ));
                ui.add_space(6.0);
                ui.label(
                    "Progetti multi-tavola in formato aperto .ecsch (JSON versionato), libreria di simboli CEI per ambito civile, industriale, fotovoltaico, accumulo e automazione, esportazione SVG / PDF vettoriale / DXF R12 e stampa.",
                );
                ui.add_space(6.0);
                ui.label(RichText::new("Costruito con le librerie Rust di StoryTold").strong());
                ui.label("craft-libs - craft-theme - craft-host - egui/eframe (fork StoryTold)");
                ui.add_space(6.0);
                ui.label(RichText::new("Riferimenti normativi").strong());
                ui.label("CEI 3-14, 3-15, 3-16, 3-18, 3-19, 3-20, 3-23, 3-33, 3-35…3-42 - CEI 64-8 - CEI 0-16 - CEI 0-21 - CEI 82-25 - IEC 60364-5-52 - IEC 60909 - IEC 60364-7-712 - IEC TS 62548.");
                ui.add_space(6.0);
                ui.label(
                    RichText::new(
                        "Gli schemi e i calcoli inclusi sono esempi e strumenti di supporto alla progettazione: non sostituiscono la relazione e la firma di un professionista abilitato né le verifiche sulle schede tecniche dei costruttori.",
                    )
                    .small()
                    .color(p.muted),
                );
                ui.add_space(8.0);
                if ui.button("Chiudi").clicked() {
                    close = true;
                }
            });
        if !open || close {
            self.dialog = None;
        }
    }

    fn shortcuts_dialog(&mut self, ctx: &egui::Context) {
        let mut open = true;
        let mut close = false;
        let rows: [(&str, &str); 27] = [
            ("Ctrl+N", "Nuovo progetto"),
            ("Ctrl+O", "Apri progetto .ecsch"),
            ("Ctrl+S / Ctrl+Shift+S", "Salva / Salva con nome"),
            ("Ctrl+P", "Stampa"),
            ("Ctrl+Z / Ctrl+Y", "Annulla / Ripeti"),
            ("Ctrl+C / Ctrl+V", "Copia / Incolla elementi selezionati"),
            ("Ctrl+D", "Duplica elementi selezionati"),
            ("Canc / Backspace", "Elimina selezione"),
            ("R", "Ruota elementi selezionati o simbolo in inserimento di 90°"),
            ("V", "Strumento Seleziona"),
            ("Trascina sul vuoto", "Selezione rettangolare di più elementi"),
            ("Ctrl+clic", "Aggiunge o toglie un elemento dalla selezione"),
            ("W", "Strumento Cavo (snap ai pin)"),
            ("T", "Strumento Testo"),
            ("Shift+clic (cavo)", "Aggiunge un waypoint intermediario"),
            ("Enter", "Termina il cavo sull'ultimo waypoint"),
            ("Esc", "Annulla cavo / torna a Seleziona / deseleziona"),
            ("Frecce (Shift)", "Sposta elemento di 1 mm (5 mm)"),
            ("Rotella mouse", "Zoom centrato sul puntatore"),
            ("Tasto centrale / Spazio+trascina", "Pan della tavola"),
            ("F / Home / Ctrl+0", "Adatta la tavola alla finestra"),
            ("+ / -", "Zoom avanti / indietro"),
            ("G", "Mostra/nascondi griglia"),
            ("S", "Attiva/disattiva snap (pin, estremità, griglia 5 mm)"),
            ("O", "Attiva/disattiva instradamento ortogonale"),
            ("PagSu / PagGiù", "Tavola precedente / successiva"),
            ("F1", "Questa finestra"),
        ];
        egui::Window::new("Scorciatoie da tastiera")
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_width(520.0)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().max_height(480.0).show(ui, |ui| {
                    egui::Grid::new("shortcuts_grid")
                        .num_columns(2)
                        .spacing([16.0, 5.0])
                        .striped(true)
                        .show(ui, |ui| {
                            for (key, desc) in rows {
                                ui.label(RichText::new(key).strong());
                                ui.label(desc);
                                ui.end_row();
                            }
                        });
                });
                ui.add_space(6.0);
                if ui.button("Chiudi").clicked() {
                    close = true;
                }
            });
        if !open || close {
            self.dialog = None;
        }
    }

    fn guide_dialog(&mut self, ctx: &egui::Context) {
        let p = self.palette.clone();
        let mut open = true;
        let mut close = false;
        let text = GUIDE_TEXT;
        egui::Window::new("Guida CEI: schemi unifilari e multifilari")
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_width(640.0)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().max_height(520.0).show(ui, |ui| {
                    for line in text.lines() {
                        if let Some(title) = line.strip_prefix("## ") {
                            ui.add_space(6.0);
                            ui.label(RichText::new(title).strong().size(15.0).color(p.accent));
                        } else if let Some(bullet) = line.strip_prefix("- ") {
                            ui.label(format!("• {bullet}"));
                        } else if line.is_empty() {
                            ui.add_space(3.0);
                        } else {
                            ui.label(line);
                        }
                    }
                });
                ui.add_space(6.0);
                if ui.button("Chiudi").clicked() {
                    close = true;
                }
            });
        if !open || close {
            self.dialog = None;
        }
    }

    fn validate_dialog(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        let p = self.palette.clone();
        let mut report = self.validation.clone();
        let mut open = true;
        let mut close = false;
        egui::Window::new("Verifica progetto")
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_width(600.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("{} errori", report.errors())).strong().color(if report.errors() > 0 { p.bad } else { p.good }));
                    ui.label(RichText::new(format!("{} avvisi", report.warnings())).color(if report.warnings() > 0 { p.warn } else { p.muted }));
                    ui.label(RichText::new(format!("{} note", report.infos())).color(p.muted));
                    if ui.button("Ricalcola").clicked() {
                        report = validate_project(&self.project);
                        self.validation = report.clone();
                    }
                });
                ui.separator();
                egui::ScrollArea::vertical().max_height(420.0).show(ui, |ui| {
                    if report.diagnostics.is_empty() {
                        ui.label(RichText::new("Nessun rilievo: il progetto supera i controlli strutturali e le verifiche di buona pratica.").color(p.good));
                    }
                    for d in &report.diagnostics {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new(format!("[{}]", d.severity.label_it()))
                                    .strong()
                                    .color(severity_color(&p, d.severity)),
                            );
                            if let Some(page) = d.page {
                                if ui
                                    .add(egui::Button::new(format!("Tav. {page}")).small())
                                    .on_hover_text("Vai alla tavola")
                                    .clicked()
                                {
                                    actions.push(Action::GotoPage(page.saturating_sub(1)));
                                    close = true;
                                }
                            }
                            if !d.target.trim().is_empty() {
                                ui.label(RichText::new(&d.target).strong());
                            }
                            ui.label(&d.message);
                        });
                    }
                });
                ui.add_space(6.0);
                if ui.button("Chiudi").clicked() {
                    close = true;
                }
            });
        if !open || close {
            self.dialog = None;
        }
    }

    fn page_settings_dialog(&mut self, ctx: &egui::Context) {
        let p = self.palette.clone();
        let mut open = true;
        let mut close = false;
        let mut apply = false;
        egui::Window::new("Impostazioni tavola")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(520.0)
            .show(ctx, |ui| {
                egui::Grid::new("page_dialog_grid")
                    .num_columns(2)
                    .spacing([10.0, 5.0])
                    .show(ui, |ui| {
                        ui.label("Titolo");
                        ui.add(egui::TextEdit::singleline(&mut self.page_dialog_title).desired_width(330.0));
                        ui.end_row();
                        ui.label("Tipo di schema");
                        egui::ComboBox::from_id_salt("page_dlg_kind")
                            .selected_text(self.page_dialog_kind.label_it())
                            .width(330.0)
                            .show_ui(ui, |ui| {
                                for kind in electcraft_core::PageKind::ALL {
                                    ui.selectable_value(&mut self.page_dialog_kind, kind, kind.label_it());
                                }
                            });
                        ui.end_row();
                        ui.label("Formato");
                        egui::ComboBox::from_id_salt("page_dlg_paper")
                            .selected_text(self.page_dialog_paper.label())
                            .width(330.0)
                            .show_ui(ui, |ui| {
                                for paper in electcraft_core::PaperSize::ALL {
                                    ui.selectable_value(&mut self.page_dialog_paper, paper, paper.label());
                                }
                            });
                        ui.end_row();
                        ui.label("Orientamento");
                        ui.horizontal(|ui| {
                            ui.radio_value(&mut self.page_dialog_landscape, true, "Orizzontale");
                            ui.radio_value(&mut self.page_dialog_landscape, false, "Verticale");
                        });
                        ui.end_row();
                        ui.label("Tabella caratteristiche");
                        ui.checkbox(&mut self.page_dialog_show_characteristics, "Mostra nel cartiglio (modificabile cliccando le celle sulla tavola)");
                        ui.end_row();
                        ui.label("Revisione");
                        ui.add(egui::TextEdit::singleline(&mut self.page_dialog_revision).desired_width(330.0));
                        ui.end_row();
                        ui.label("Descrizione");
                        ui.add(egui::TextEdit::multiline(&mut self.page_dialog_description).desired_rows(3).desired_width(330.0));
                        ui.end_row();
                    });
                ui.label(
                    RichText::new("Unifilare = una linea per circuito; multifilare = conduttori e poli separati. La legenda e la distinta sono generate automaticamente.")
                        .small()
                        .color(p.muted),
                );
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.button("Applica").clicked() {
                        apply = true;
                    }
                    if ui.button("Annulla").clicked() {
                        close = true;
                    }
                });
            });
        if apply {
            if let Some(mut page) = self.page().cloned() {
                page.title = self.page_dialog_title.clone();
                page.kind = self.page_dialog_kind;
                page.paper = self.page_dialog_paper;
                page.landscape = self.page_dialog_landscape;
                page.revision = self.page_dialog_revision.clone();
                page.description = self.page_dialog_description.clone();
                page.show_characteristics = self.page_dialog_show_characteristics;
                self.apply_page_edit(page, ctx);
                self.view.needs_fit = true;
                self.status = "Impostazioni tavola applicate".to_string();
            }
            self.dialog = None;
        } else if !open || close {
            self.dialog = None;
        }
    }

    fn project_settings_dialog(&mut self, ctx: &egui::Context) {
        let mut proj = self.project.clone();
        let mut open = true;
        let mut close = false;
        let mut apply = false;
        egui::Window::new("Impostazioni progetto")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(520.0)
            .show(ctx, |ui| {
                egui::Grid::new("proj_dialog_grid")
                    .num_columns(2)
                    .spacing([10.0, 5.0])
                    .show(ui, |ui| {
                        ui.label("Titolo progetto");
                        ui.add(egui::TextEdit::singleline(&mut proj.title).desired_width(330.0));
                        ui.end_row();
                        ui.label("Committente");
                        ui.add(egui::TextEdit::singleline(&mut proj.client).desired_width(330.0));
                        ui.end_row();
                        ui.label("Progettista");
                        ui.add(egui::TextEdit::singleline(&mut proj.designer).desired_width(330.0));
                        ui.end_row();
                        ui.label("Luogo / impianto");
                        ui.add(egui::TextEdit::singleline(&mut proj.location).desired_width(330.0));
                        ui.end_row();
                        ui.label("Data");
                        ui.add(egui::TextEdit::singleline(&mut proj.date).desired_width(330.0));
                        ui.end_row();
                        ui.label("Revisione");
                        ui.add(egui::TextEdit::singleline(&mut proj.revision).desired_width(330.0));
                        ui.end_row();
                        ui.label("Descrizione");
                        ui.add(egui::TextEdit::multiline(&mut proj.description).desired_rows(3).desired_width(330.0));
                        ui.end_row();
                        ui.label("Note generali");
                        ui.add(egui::TextEdit::multiline(&mut proj.notes).desired_rows(2).desired_width(330.0));
                        ui.end_row();
                    });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.button("Applica").clicked() {
                        apply = true;
                    }
                    if ui.button("Annulla").clicked() {
                        close = true;
                    }
                });
            });
        if apply {
            self.apply_project_edit(proj, ctx);
            self.status = "Impostazioni progetto applicate".to_string();
            self.dialog = None;
        } else if !open || close {
            self.dialog = None;
        }
    }

    fn calc_dialog(&mut self, ctx: &egui::Context) {
        let p = self.palette.clone();
        let mut input = self.calc.input.clone();
        let before = input.clone();
        let mut open = true;
        let mut close = false;
        let mut create_sheet = false;
        let mut copy_report = false;
        egui::Window::new("Calcolo sezioni e corrente di corto presunta")
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_width(780.0)
            .default_height(780.0)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().max_height(740.0).show(ui, |ui| {
                    ui.label(
                        RichText::new("Calcolo preliminare - CEI 64-8 / IEC 60364-5-52 / IEC 60909")
                            .strong()
                            .color(p.accent),
                    );
                    ui.label(
                        RichText::new("Ib <= In <= Iz - caduta di tensione - Icc presunta (c max 1,05 / c min 0,95) - verifica magnetica, potere di interruzione e adiabatica.")
                            .small()
                            .color(p.muted),
                    );
                    ui.add_space(4.0);

                    egui::CollapsingHeader::new("Carico e sistema").default_open(true).show(ui, |ui| {
                        egui::Grid::new("calc_load").num_columns(2).spacing([10.0, 4.0]).show(ui, |ui| {
                            ui.label("Sistema");
                            let old_sys = input.system;
                            egui::ComboBox::from_id_salt("calc_system")
                                .selected_text(input.system.label_it())
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut input.system, SystemType::SinglePhase, SystemType::SinglePhase.label_it());
                                    ui.selectable_value(&mut input.system, SystemType::ThreePhase, SystemType::ThreePhase.label_it());
                                });
                            if input.system != old_sys {
                                if input.system == SystemType::SinglePhase && (input.voltage_v - 400.0).abs() < 1.0 {
                                    input.voltage_v = 230.0;
                                    if input.source.trafo_secondary_v > 300.0 {
                                        input.source.trafo_secondary_v = 230.0;
                                    }
                                } else if input.system == SystemType::ThreePhase && (input.voltage_v - 230.0).abs() < 1.0 {
                                    input.voltage_v = 400.0;
                                    if input.source.trafo_secondary_v < 300.0 {
                                        input.source.trafo_secondary_v = 400.0;
                                    }
                                }
                            }
                            ui.end_row();
                            ui.label("Tensione nominale");
                            ui.add(egui::DragValue::new(&mut input.voltage_v).range(100.0..=1000.0).speed(1.0).suffix(" V"));
                            ui.end_row();
                            ui.label("Potenza attiva");
                            ui.add(egui::DragValue::new(&mut input.power_kw).range(0.0..=5000.0).speed(0.1).suffix(" kW"));
                            ui.end_row();
                            ui.label("cos fi");
                            ui.add(egui::DragValue::new(&mut input.cos_phi).range(0.4..=1.0).speed(0.01));
                            ui.end_row();
                            ui.label("Rendimento");
                            ui.add(egui::DragValue::new(&mut input.efficiency).range(0.1..=1.0).speed(0.01));
                            ui.end_row();
                            ui.label("Corrente imposta (0 = da potenza)");
                            ui.add(egui::DragValue::new(&mut input.current_a).range(0.0..=5000.0).speed(0.5).suffix(" A"));
                            ui.end_row();
                            ui.label("Tipo di carico");
                            egui::ComboBox::from_id_salt("calc_load_type")
                                .selected_text(input.load_type.label_it())
                                .show_ui(ui, |ui| {
                                    for lt in LoadType::ALL {
                                        ui.selectable_value(&mut input.load_type, lt, lt.label_it());
                                    }
                                });
                            ui.end_row();
                        });
                    });

                    egui::CollapsingHeader::new("Cavo e condizioni di posa").default_open(true).show(ui, |ui| {
                        egui::Grid::new("calc_cable").num_columns(2).spacing([10.0, 4.0]).show(ui, |ui| {
                            ui.label("Lunghezza tratta");
                            ui.add(egui::DragValue::new(&mut input.length_m).range(0.0..=5000.0).speed(0.5).suffix(" m"));
                            ui.end_row();
                            ui.label("Materiale");
                            egui::ComboBox::from_id_salt("calc_material")
                                .selected_text(input.material.label_it())
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut input.material, ConductorMaterial::Copper, ConductorMaterial::Copper.label_it());
                                    ui.selectable_value(&mut input.material, ConductorMaterial::Aluminium, ConductorMaterial::Aluminium.label_it());
                                });
                            ui.end_row();
                            ui.label("Isolamento");
                            egui::ComboBox::from_id_salt("calc_insulation")
                                .selected_text(input.insulation.label_it())
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut input.insulation, Insulation::Pvc, Insulation::Pvc.label_it());
                                    ui.selectable_value(&mut input.insulation, Insulation::Xlpe, Insulation::Xlpe.label_it());
                                });
                            ui.end_row();
                            ui.label("Metodo di posa");
                            egui::ComboBox::from_id_salt("calc_method")
                                .selected_text(input.method.label_it())
                                .width(360.0)
                                .show_ui(ui, |ui| {
                                    for m in InstallationMethod::ALL {
                                        ui.selectable_value(&mut input.method, m, m.label_it());
                                    }
                                });
                            ui.end_row();
                            ui.label("Temperatura ambiente");
                            ui.add(egui::DragValue::new(&mut input.ambient_c).range(5.0..=60.0).speed(0.5).suffix(" °C"));
                            ui.end_row();
                            ui.label("Circuiti raggruppati");
                            ui.add(egui::DragValue::new(&mut input.grouped_circuits).range(1..=12).speed(1));
                            ui.end_row();
                            ui.label("Conduttori in parallelo per fase");
                            ui.add(egui::DragValue::new(&mut input.parallel_conductors).range(1..=8).speed(1));
                            ui.end_row();
                            ui.label("Sezione fase");
                            egui::ComboBox::from_id_salt("calc_section")
                                .selected_text(if input.section_mm2 <= 0.0 {
                                    "Automatica (sezione suggerita)".to_string()
                                } else {
                                    format!("{:.1} mm^2 (fissata)", input.section_mm2)
                                })
                                .width(240.0)
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut input.section_mm2, 0.0, "Automatica (sezione suggerita)");
                                    for s in STANDARD_SECTIONS_MM2 {
                                        ui.selectable_value(&mut input.section_mm2, s, format!("{s:.1} mm^2"));
                                    }
                                });
                            ui.end_row();
                            ui.label("Caduta di tensione max");
                            ui.add(egui::DragValue::new(&mut input.allowed_dv_percent).range(0.0..=15.0).speed(0.1).suffix(" % (0 = default)"));
                            ui.end_row();
                        });
                    });

                    egui::CollapsingHeader::new("Protezione").default_open(true).show(ui, |ui| {
                        egui::Grid::new("calc_prot").num_columns(2).spacing([10.0, 4.0]).show(ui, |ui| {
                            ui.label("In dispositivo (0 = automatico)");
                            ui.add(egui::DragValue::new(&mut input.in_a).range(0.0..=2500.0).speed(1.0).suffix(" A"));
                            ui.end_row();
                            ui.label("Curva magnetica");
                            egui::ComboBox::from_id_salt("calc_curve")
                                .selected_text(input.curve.label_it())
                                .show_ui(ui, |ui| {
                                    for c in Curve::ALL {
                                        ui.selectable_value(&mut input.curve, c, c.label_it());
                                    }
                                });
                            ui.end_row();
                            ui.label("Potere di interruzione Icu");
                            ui.add(egui::DragValue::new(&mut input.breaking_capacity_ka).range(0.0..=100.0).speed(0.5).suffix(" kA"));
                            ui.end_row();
                            ui.label("Tempo di interruzione convenzionale");
                            ui.add(egui::DragValue::new(&mut input.disconnect_time_s).range(0.01..=10.0).speed(0.05).suffix(" s"));
                            ui.end_row();
                        });
                    });

                    egui::CollapsingHeader::new("Sorgente rete / cabina").default_open(true).show(ui, |ui| {
                        egui::Grid::new("calc_source").num_columns(2).spacing([10.0, 4.0]).show(ui, |ui| {
                            ui.label("Modello sorgente");
                            egui::ComboBox::from_id_salt("calc_source_mode")
                                .selected_text(match input.source.mode {
                                    SourceMode::Transformer => "Trasformatore MT/BT (kVA, uk%, pcu%)",
                                    SourceMode::GivenIcc => "Icc presunta nota all'origine (kA)",
                                })
                                .width(360.0)
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut input.source.mode, SourceMode::Transformer, "Trasformatore MT/BT (kVA, uk%, pcu%)");
                                    ui.selectable_value(&mut input.source.mode, SourceMode::GivenIcc, "Icc presunta nota all'origine (kA)");
                                });
                            ui.end_row();
                            match input.source.mode {
                                SourceMode::Transformer => {
                                    ui.label("Potenza trasformatore");
                                    ui.add(egui::DragValue::new(&mut input.source.trafo_kva).range(10.0..=5000.0).speed(5.0).suffix(" kVA"));
                                    ui.end_row();
                                    ui.label("Tensione secondaria");
                                    ui.add(egui::DragValue::new(&mut input.source.trafo_secondary_v).range(100.0..=1000.0).speed(1.0).suffix(" V"));
                                    ui.end_row();
                                    ui.label("Tensione di corto circuito uk%");
                                    ui.add(egui::DragValue::new(&mut input.source.trafo_uk_percent).range(1.0..=15.0).speed(0.1).suffix(" %"));
                                    ui.end_row();
                                    ui.label("Perdite in rame pcu%");
                                    ui.add(egui::DragValue::new(&mut input.source.trafo_pcu_percent).range(0.0..=5.0).speed(0.05).suffix(" %"));
                                    ui.end_row();
                                }
                                SourceMode::GivenIcc => {
                                    ui.label("Icc presunta all'origine");
                                    ui.add(egui::DragValue::new(&mut input.source.given_icc_ka).range(0.01..=200.0).speed(0.1).suffix(" kA"));
                                    ui.end_row();
                                    ui.label("Rapporto R/X della sorgente");
                                    ui.add(egui::DragValue::new(&mut input.source.given_rx).range(0.0..=2.0).speed(0.01));
                                    ui.end_row();
                                }
                            }
                        });
                    });

                    ui.separator();
                    let result = calculate_circuit(&input);
                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Esito calcolo").strong().size(15.0));
                            ui.label(
                                RichText::new(if result.ok { "POSITIVO" } else { "DA VERIFICARE" })
                                    .strong()
                                    .color(if result.ok { p.good } else { p.bad }),
                            );
                        });
                        egui::Grid::new("calc_result").num_columns(2).spacing([14.0, 3.0]).striped(true).show(ui, |ui| {
                            ui.label("Corrente di impiego Ib");
                            ui.label(RichText::new(format!("{:.1} A", result.ib_a)).strong());
                            ui.end_row();
                            ui.label("Protezione In");
                            ui.label(format!(
                                "{:.0} A {} - {} - soglia magnetica {:.0} A",
                                result.in_a,
                                if result.in_auto { "(automatica)" } else { "(fissata)" },
                                input.curve.label_it(),
                                result.magnetic_threshold_a
                            ));
                            ui.end_row();
                            ui.label("Sezione fase suggerita / verificata");
                            ui.label(RichText::new(format!("{:.1} mm^2 - PE {:.1} mm^2", result.section_mm2, result.pe_section_mm2)).strong());
                            ui.end_row();
                            ui.label("Portata corretta Iz");
                            ui.label(format!(
                                "{:.1} A (base {:.1} A x kt {:.2} x kg {:.2}) - {}",
                                result.iz_a,
                                result.iz_base_a,
                                result.kt,
                                result.kg,
                                if result.ampacity_ok { "OK" } else { "NON VERIFICATA" }
                            ));
                            ui.end_row();
                            ui.label("Caduta di tensione");
                            ui.label(format!(
                                "{:.1} V = {:.2}% su limite {:.1}% - {}",
                                result.delta_v,
                                result.delta_v_percent,
                                result.allowed_dv_percent,
                                if result.voltage_drop_ok { "OK" } else { "NON VERIFICATA" }
                            ));
                            ui.end_row();
                            ui.label("Icc presunta all'origine");
                            ui.label(format!("{:.2} kA (c max 1,05)", result.short_circuit.icc_origin_ka));
                            ui.end_row();
                            ui.label(if input.system == SystemType::ThreePhase {
                                "Icc trifase a fondo linea"
                            } else {
                                "Icc fase-neutro a fondo linea"
                            });
                            ui.label(format!(
                                "{:.2} kA - fase-neutro minima {:.2} kA (c min 0,95)",
                                if input.system == SystemType::ThreePhase {
                                    result.short_circuit.icc3_end_ka
                                } else {
                                    result.short_circuit.icc1_end_ka
                                },
                                result.short_circuit.icc1_min_ka
                            ));
                            ui.end_row();
                            ui.label("Potere di interruzione Icu");
                            ui.label(match result.breaking_ok {
                                Some(true) => format!("{:.1} kA >= {:.2} kA - OK", input.breaking_capacity_ka, result.short_circuit.icc_origin_ka),
                                Some(false) => format!("{:.1} kA < {:.2} kA - NON OK", input.breaking_capacity_ka, result.short_circuit.icc_origin_ka),
                                None => "non indicato: verificare".to_string(),
                            });
                            ui.end_row();
                            ui.label("Soglia magnetica");
                            ui.label(match result.magnetic_ok {
                                Some(true) => "raggiunta dalla Icc minima fase-neutro - OK".to_string(),
                                Some(false) => "NON raggiunta: verificare coordinamento / curva / differenziale".to_string(),
                                None => "n/d".to_string(),
                            });
                            ui.end_row();
                            ui.label("Verifica adiabatica");
                            ui.label(format!(
                                "sezione minima {:.1} mm^2 (t = {:.2} s) - {}",
                                result.adiabatic_min_mm2,
                                result.adiabatic_time_s,
                                match result.adiabatic_ok {
                                    Some(true) => "OK",
                                    Some(false) => "NON VERIFICATA (verificare energia limitata del dispositivo)",
                                    None => "n/d",
                                }
                            ));
                            ui.end_row();
                        });
                        for w in &result.warnings {
                            ui.label(RichText::new(format!("! {w}")).color(p.warn));
                        }
                        for n in &result.notes {
                            ui.label(RichText::new(format!("• {n}")).small().color(p.muted));
                        }
                    });

                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        if ui
                            .button("Crea tavola con il calcolo")
                            .on_hover_text("Aggiunge una nuova tavola A4 con il report del calcolo")
                            .clicked()
                        {
                            create_sheet = true;
                        }
                        if ui.button("Copia risultato").clicked() {
                            copy_report = true;
                        }
                        if ui.button("Chiudi").clicked() {
                            close = true;
                        }
                    });
                });
            });
        if input != before || self.calc.result.is_none() {
            self.calc.result = Some(calculate_circuit(&input));
            self.calc.input = input.clone();
        }
        if copy_report {
            let result = calculate_circuit(&input);
            ctx.copy_text(format_result_it(&input, &result));
            self.status = "Risultato del calcolo copiato negli appunti".to_string();
        }
        if create_sheet {
            let result = calculate_circuit(&input);
            self.calc.input = input.clone();
            self.calc.result = Some(result.clone());
            self.add_calc_sheet(&input, &result);
            self.dialog = None;
        } else if !open || close {
            self.dialog = None;
        }
    }

    fn print_dialog(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        let p = self.palette.clone();
        let mut state = self.print_state.clone();
        let mut open = true;
        let mut close = false;
        let mut do_print = false;
        let mut save_pdf = false;
        egui::Window::new("Stampa")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(480.0)
            .show(ctx, |ui| {
                ui.label(RichText::new("Stampa schemi").strong().size(16.0).color(p.accent));
                ui.label(
                    RichText::new("Il progetto viene impaginato in PDF vettoriale con le stesse tavole, cartiglio e simboli dell'editor.")
                        .small()
                        .color(p.muted),
                );
                ui.separator();
                ui.radio_value(
                    &mut state.all_pages,
                    true,
                    format!("Tutto il progetto ({} tavole)", self.project.pages.len()),
                );
                ui.radio_value(
                    &mut state.all_pages,
                    false,
                    format!(
                        "Solo la tavola corrente (n. {} - {})",
                        self.current_page + 1,
                        self.page().map(|pg| pg.title.as_str()).unwrap_or("")
                    ),
                );
                ui.horizontal(|ui| {
                    ui.label("Copie:");
                    ui.add(egui::DragValue::new(&mut state.copies).range(1..=50));
                });
                ui.separator();
                ui.label(RichText::new("Opzioni di stampa").strong());
                ui.checkbox(&mut state.grid, "Includi griglia 10 mm");
                ui.checkbox(&mut state.title_block, "Includi cartiglio e dati progetto");
                ui.checkbox(&mut state.labels, "Includi sigle, descrizioni e dati tecnici");
                ui.add_space(4.0);
                let sheets: Vec<String> = if state.all_pages {
                    self.project
                        .pages
                        .iter()
                        .enumerate()
                        .map(|(i, pg)| {
                            format!(
                                "{}. {} - {} ({})",
                                i + 1,
                                pg.title,
                                pg.kind.short_label(),
                                pg.paper.label()
                            )
                        })
                        .collect()
                } else if let Some(pg) = self.page() {
                    vec![format!(
                        "{}. {} - {} ({})",
                        self.current_page + 1,
                        pg.title,
                        pg.kind.short_label(),
                        pg.paper.label()
                    )]
                } else {
                    Vec::new()
                };
                ui.label(RichText::new(format!("Tavole da stampare ({}):", sheets.len())).small().strong());
                egui::ScrollArea::vertical().max_height(110.0).show(ui, |ui| {
                    for s in &sheets {
                        ui.label(RichText::new(s).small());
                    }
                });
                if let Some(msg) = &state.message {
                    ui.separator();
                    let is_error = msg.to_lowercase().contains("non riuscita");
                    ui.label(RichText::new(msg).color(if is_error { p.bad } else { p.good }));
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui
                        .button("Stampa")
                        .on_hover_text("Invia al servizio di stampa predefinito (lp/lpr sul desktop) o scarica il PDF sul web")
                        .clicked()
                    {
                        do_print = true;
                    }
                    if ui.button("Salva PDF…").on_hover_text("Esporta il PDF con una finestra di salvataggio").clicked() {
                        save_pdf = true;
                    }
                    if ui.button("Chiudi").clicked() {
                        close = true;
                    }
                });
                ui.label(
                    RichText::new("Desktop: usa lp/lpr (stampante predefinita); se non disponibili apre il PDF con il visualizzatore di sistema. Web: scarica il PDF da stampare dal browser.")
                        .small()
                        .color(p.muted),
                );
            });
        self.print_state.all_pages = state.all_pages;
        self.print_state.copies = state.copies;
        self.print_state.grid = state.grid;
        self.print_state.title_block = state.title_block;
        self.print_state.labels = state.labels;
        if do_print {
            let opts = RenderOptions {
                show_grid: state.grid,
                show_title_block: state.title_block,
                show_labels: state.labels,
                show_notes: self.show_notes,
                ..RenderOptions::default()
            };
            self.print(state.all_pages, state.copies, &opts);
        }
        if save_pdf {
            actions.push(if state.all_pages {
                Action::ExportPdfProject
            } else {
                Action::ExportPdfPage
            });
        }
        if !open || close {
            self.dialog = None;
        }
    }
}

const GUIDE_TEXT: &str = "\
## Schema unifilare e schema multifilare
Lo schema unifilare (CEI 3-23 / CEI 3-33) rappresenta l'impianto con una sola linea per circuito: è il documento di sintesi per distribuzione, protezioni, sezioni, tarature e coordinamento. Sopra si dispongono sorgente e contatore, a seguire dispositivo generale, sbarra, partenze verso carichi o sottoquadri, con terra e SPD.
Lo schema multifilare (CEI 3-33 / CEI 3-39) disegna separatamente ogni conduttore e ogni polo: si usa per circuiti di comando, avviamento motori, inversioni, luce commutata, collegamenti dei morsetti e verifica dei conduttori L1/L2/L3/N/PE.
- Unifilare: una linea = più conduttori; si riportano sigle (Q1, KM1, M1), caratteristiche (C16 2P 30 mA tipo A, 4.5 kA) e sezione del cavo.
- Multifilare: ogni conduttore o polo è una linea; i simboli multipolari mostrano i poli separati e i cavi possono essere disegnati come fascio di conduttori affiancati.
- In ElectCraft il tipo di tavola si sceglie in Proprietà -> Tavola (Unifilare, Multifilare, Funzionale, Planimetria, Cabina MT/BT, Fotovoltaico, Legenda, Distinta).
## Riferimenti normativi principali
- CEI 3-14, 3-15, 3-16, 3-18, 3-19, 3-20, 3-23: segni grafici per schemi (elementi generali, conduttori, componenti passivi, produzione/trasformazione, comando e protezione, strumenti e lampade, schemi e piani d'installazione).
- CEI 3-25, 3-33, 3-35…3-42: generalità, schemi circuitali, diagrammi funzionali e documenti elettrotecnici.
- CEI 64-8: impianti utilizzatori BT (protezione, sezioni minime, caduta di tensione, terra, SPD sez. 443, tempi di interruzione 411.3.2.2).
- CEI 0-16: cabine di trasformazione MT/BT e connessione in media tensione.
- CEI 0-21: connessione di utenti attivi in BT (SPI, DDI, DG, DDG, contatori M1/M2).
- CEI 82-25, IEC 60364-7-712, IEC TS 62548: impianti fotovoltaici lato DC e AC, stringhe, fusibili gPV, SPD DC, sezionatori.
## Simboli civili
Illuminazione (lampada, applique, plafoniera, faro, striscia LED, emergenza, uscita), prese 2P+T 10/16 A, Schuko, bipasso, industriali 3P+T/3P+N+T/CEE 63 A, interbloccate, USB/TV/telefono/dati, comandi (interruttore, bipolare, deviatore, invertitore, pulsanti, relè passo-passo, temporizzatore, crepuscolare, PIR, fotocellula, dimmer), campanello, citofono, videocitofono, termostato, valvola, scatole, cassette, canalina, passerella.
## Simboli industriali
Cabina MT/BT: rete MT, sezionatore MT, interruttore MT, sezionatore sotto carico, sezionatore di terra, TA/TV, relè di protezione, trasformatore, sbarra MT/BT, ACB, MCCB, contattore, fusibili, sezionatore portafusibili, SPD T1/T2/T1+2/T3, rifasamento, UPS, gruppo elettrogeno, ATS.
Automazione: contatti NA/NC/commutazione, pulsanti, selettori, fine corsa, pressostato, flussostato, galleggiante, bobine, temporizzatori, PLC, HMI, modulo I/O, bus di campo, PT100, trasduttori 4-20 mA, elettrovalvole, serrande, encoder, alimentatore 24 V.
## Fotovoltaico e accumulo
Modulo e stringa PV, quadro DC/string box, fusibili gPV, sezionatore DC, interruttore DC, SPD DC, inverter monofase/trifase/ibrido, inverter batteria AC-coupled, batteria e banco batterie con BMS, ottimizzatore, contatori M1/M2, SPI/DDI CEI 0-21, carichi backup.
- Stringa: moduli in serie; da 3 stringhe in parallelo servono fusibili gPV; SPD DC con Uc superiore alla Voc a freddo.
- Lato AC: interruttore con corrente >= Iac,max dell'inverter, differenziale tipo A/F/B secondo la scheda dell'inverter, SPD tipo 2 (o 1+2), SPI/DDI.
## Calcolo sezioni e corrente di corto presunta
- Corrente d'impiego: monofase Ib = P / (U - cos fi - η); trifase Ib = P / (sqrt3 - U - cos fi - η).
- Coordinamento: Ib <= In <= Iz, con Iz = Iz_base x kt (temperatura) x kg (raggruppamento) x conduttori in parallelo.
- Caduta di tensione (CEI 64-8 sez. 525): dV = 2-I-L-(R cos fi + X sin fi) monofase, sqrt3-I-L-(R cos fi + X sin fi) trifase; limiti tipici 3% illuminazione, 5% altri.
- Corto circuito (IEC 60909): dal trasformatore Z = uk% - U^2 / (100 - S), R = pcu% - U^2 / (100 - S), X = sqrt(Z^2 - R^2); oppure da Icc nota all'origine. A fondo linea si sommano R e X del cavo (rho Cu 0,0178 ohm-mm^2/m a 20 °C, Al 0,0286, X 0,08 mohm/m).
- Icc trifase = c-U/(sqrt3-|Z|); fase-neutro = c-U0/(2-|Z|) in ipotesi cautelativa di neutro uguale alla fase; c max 1,05, c min 0,95.
- Verifiche: Icu >= Icc all'origine, soglia magnetica della curva (B 5xIn, C 10xIn, D 20xIn, K 14xIn, Z 3xIn) raggiunta dalla Icc minima fase-neutro, verifica adiabatica k^2S^2 >= I^2t e sezione PE secondo CEI 64-8/IEC 60364-5-54.
- Questi strumenti sono di supporto preliminare: verificare tabelle, condizioni di posa reali, schede tecniche e relazione di calcolo firmata.
## Formato .ecsch e stampe
- Il file .ecsch è JSON versionato con envelope format/version/generator e progetto multi-tavola; i simboli sono riferiti da id stabili (es. magnetotermico_2p, inverter_ibrido, batteria).
- Export: SVG (tavola), PDF vettoriale multi-pagina, DXF R12 in millimetri (layer per colore/ruolo), catalogo simboli SVG.
- Stampa: File -> Stampa (Ctrl+P) invia il PDF vettoriale alla stampante predefinita (lp/lpr) oppure lo salva/apre; sul web scarica il PDF.
";
