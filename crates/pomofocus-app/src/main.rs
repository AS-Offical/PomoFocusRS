//! PomoFocus desktop application entry point.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;

/// Placeholder shell: the real UI arrives in milestone 3.
struct Shell;

impl eframe::App for Shell {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading(pomofocus_core::APP_NAME);
        });
    }
}

fn main() -> eframe::Result {
    let viewport = egui::ViewportBuilder::default()
        .with_title(pomofocus_core::APP_NAME)
        .with_app_id("pomofocus")
        .with_inner_size([900.0, 820.0])
        .with_min_inner_size([380.0, 560.0]);
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        pomofocus_core::APP_NAME,
        options,
        Box::new(|_cc| Ok(Box::new(Shell))),
    )
}
