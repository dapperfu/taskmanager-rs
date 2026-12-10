//! Native window entry point.
//! Implements: SSS001, SSS002, SSS029

use std::path::PathBuf;

use clap::Parser;
use rust_task_manager::app::{install_theme, TaskApp};
use rust_task_manager::backend::linux::{LinuxCollector, LinuxController};

use rust_task_manager::cli::{decide, Cli, CliOutcome};
use rust_task_manager::config::{self, ThemeChoice};
use rust_task_manager::model::process::ProcessAction;
use rust_task_manager::ui::state::{filter_rows, selection_visible};

fn main() -> eframe::Result {
    let cli = Cli::parse();
    let xdg = xdg_config();
    let (settings, save) = match decide(&cli, &xdg) {
        CliOutcome::Run { settings, save } => (settings, save),
        CliOutcome::Exit(code) => std::process::exit(code),
    };
    let app = TaskApp::spawn(
        Box::new(LinuxCollector::live()),
        Box::new(LinuxController::live(std::process::id())),
        settings.clone(),
        save,
    );
    let viewport = egui::ViewportBuilder::default()
        .with_inner_size([1100.0, 700.0])
        .with_min_inner_size([800.0, 500.0])
        .with_title("Rust Task Manager");
    let options = eframe::NativeOptions {
        viewport,
        ..eframe::NativeOptions::default()
    };
    eframe::run_native(
        "rust-task-manager",
        options,
        Box::new(move |cc| {
            install_theme(&cc.egui_ctx, settings.theme);
            Ok(Box::new(Shell {
                app,
                tab: Tab::Processes,
                xdg,
            }))
        }),
    )
}

fn xdg_config() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let home = std::env::var_os("HOME").unwrap_or_else(|| ".".into());
            PathBuf::from(home).join(".config")
        })
}

struct Shell {
    app: TaskApp,
    tab: Tab,
    xdg: PathBuf,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Processes,
    Performance,
    Details,
    Filesystems,
    System,
}

impl eframe::App for Shell {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.app.apply_latest();
        ctx.request_repaint_after(std::time::Duration::from_millis(200));
        if ctx.input(|i| i.key_pressed(egui::Key::F5)) {
            self.app
                .handles
                .manual
                .store(true, std::sync::atomic::Ordering::Relaxed);
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.app.cancel();
        }
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Rust Task Manager");
                if ui.button("Pause").clicked() {
                    let p = self
                        .app
                        .handles
                        .paused
                        .load(std::sync::atomic::Ordering::Relaxed);
                    self.app
                        .handles
                        .paused
                        .store(!p, std::sync::atomic::Ordering::Relaxed);
                }
                if ui.button("Refresh").clicked() {
                    self.app
                        .handles
                        .manual
                        .store(true, std::sync::atomic::Ordering::Relaxed);
                }
                if ui.button("Settings").clicked() {
                    self.tab = Tab::System;
                }
            });
            ui.label(&self.app.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                for (tab, label) in [
                    (Tab::Processes, "Processes"),
                    (Tab::Performance, "Performance"),
                    (Tab::Details, "Details"),
                    (Tab::Filesystems, "Filesystems"),
                    (Tab::System, "System"),
                ] {
                    if ui.selectable_label(self.tab == tab, label).clicked() {
                        self.tab = tab;
                    }
                }
            });
            let snap = self
                .app
                .latest
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .clone();
            let Some(snap) = snap else {
                ui.label("waiting for the first sample");
                return;
            };
            ui.label(rust_task_manager::ui::summary_line(&snap));
            match self.tab {
                Tab::Processes => self.processes(ui, &snap),
                Tab::Performance => {
                    ui.label("CPU, memory, swap, disk and network use counter deltas.");
                    ui.label(format!("history points {}", self.app.histories.cpu.len()));
                }
                Tab::Details => {
                    if let Some(key) = self.app.view.selected {
                        if let Some(row) = snap.processes.iter().find(|p| p.key == key) {
                            for line in rust_task_manager::ui::details::detail_lines(row) {
                                ui.label(line);
                            }
                            if ui.button("Copy details").clicked() {
                                ui.ctx().copy_text(
                                    rust_task_manager::ui::details::detail_lines(row).join("\n"),
                                );
                            }
                        }
                    } else {
                        ui.label("no selection");
                    }
                }
                Tab::Filesystems => {
                    for m in &snap.mounts {
                        ui.label(rust_task_manager::ui::filesystems::mount_line(m));
                    }
                }
                Tab::System => {
                    for line in rust_task_manager::ui::system::lines(&snap.system) {
                        ui.label(line);
                    }
                    ui.label(rust_task_manager::ui::settings::describe(
                        &self.app.settings,
                    ));
                    if ui.button("Light").clicked() {
                        self.app.settings.theme = ThemeChoice::Light;
                        install_theme(ctx, ThemeChoice::Light);
                    }
                    if ui.button("Dark").clicked() {
                        self.app.settings.theme = ThemeChoice::Dark;
                        install_theme(ctx, ThemeChoice::Dark);
                    }
                }
            }
            if let Some(pending) = self.app.view.pending.clone() {
                egui::Window::new("Confirm").show(ctx, |ui| {
                    ui.label(rust_task_manager::ui::dialogs::confirm_text(&pending));
                    if ui.button("Cancel").clicked() {
                        self.app.cancel();
                    }
                    if ui.button("Confirm").clicked() {
                        let _ = self.app.enqueue(pending.key, pending.action);
                        self.app.cancel();
                    }
                });
            }
        });
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if self.app.save_on_exit {
            let path = config::config_path(&self.xdg);
            let _ = config::store(&path, &self.app.settings);
        }
    }
}

impl Shell {
    fn processes(
        &mut self,
        ui: &mut egui::Ui,
        snap: &rust_task_manager::model::snapshot::SystemSnapshot,
    ) {
        ui.horizontal(|ui| {
            ui.label("Search");
            let resp = ui.text_edit_singleline(&mut self.app.view.query);
            if ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::F)) {
                resp.request_focus();
            }
            if ui
                .button(if self.app.view.current_user_only {
                    "Current user"
                } else {
                    "All users"
                })
                .clicked()
            {
                self.app.view.current_user_only = !self.app.view.current_user_only;
            }
            if ui
                .button(if self.app.view.tree { "Tree" } else { "List" })
                .clicked()
            {
                self.app.view.tree = !self.app.view.tree;
            }
        });
        let visible = filter_rows(&snap.processes, &self.app.view);
        let mut rows = visible.clone();
        rust_task_manager::ui::state::sort_rows(
            &mut rows,
            self.app.view.sort_col,
            self.app.view.sort_dir,
        );
        let enabled = selection_visible(&self.app.view, &rows);
        egui::ScrollArea::vertical().show(ui, |ui| {
            egui_extras::TableBuilder::new(ui)
                .column(egui_extras::Column::remainder().resizable(true))
                .column(egui_extras::Column::exact(80.0))
                .column(egui_extras::Column::exact(80.0))
                .column(egui_extras::Column::exact(60.0))
                .column(egui_extras::Column::exact(80.0))
                .body(|body| {
                    body.rows(18.0, rows.len(), |mut row| {
                        let i = row.index();
                        let proc = &rows[i];
                        row.col(|ui| {
                            if ui
                                .selectable_label(
                                    self.app.view.selected == Some(proc.key),
                                    &proc.name,
                                )
                                .clicked()
                            {
                                self.app.view.selected = Some(proc.key);
                            }
                        });
                        row.col(|ui| {
                            ui.label(proc.key.pid.to_string());
                        });
                        row.col(|ui| {
                            ui.label(proc.user.display());
                        });
                        row.col(|ui| {
                            ui.label(proc.state.display());
                        });
                        row.col(|ui| {
                            ui.label(rust_task_manager::ui::processes::cell_cpu(proc));
                        });
                    });
                });
        });
        ui.horizontal(|ui| {
            ui.add_enabled_ui(enabled, |ui| {
                if ui.button("End task").clicked() {
                    if let Some(key) = self.app.view.selected {
                        if let Some(row) = rows.iter().find(|r| r.key == key) {
                            rust_task_manager::ui::state::request_action(
                                &mut self.app.view,
                                row,
                                ProcessAction::Terminate,
                            );
                        }
                    }
                }
            });
        });
    }
}
