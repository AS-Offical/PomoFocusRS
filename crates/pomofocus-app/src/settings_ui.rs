//! Settings dialog. Sound and notification options arrive with those features.

use eframe::egui::{self, Color32, Slider};
use pomofocus_core::{settings, Appearance, Settings};

/// Built-in themes: id, name, background, darker background, accent.
pub const THEMES: [(&str, &str, u32, u32, u32); 5] = [
    ("tomato", "Tomato", 0xa84336, 0x92392f, 0xb84f40),
    ("ocean", "Tide", 0x397782, 0x2d6570, 0x418b94),
    ("forest", "Moss", 0x52745b, 0x3f6049, 0x5d8566),
    ("sand", "Ochre", 0x9c7343, 0x806037, 0xa27b4a),
    ("rose", "Rose", 0xa55068, 0x8c4057, 0xaf536d),
];

pub fn color(hex: u32) -> Color32 {
    let [_, r, g, b] = hex.to_be_bytes();
    Color32::from_rgb(r, g, b)
}

/// Returns false once the dialog should close.
pub fn show(ctx: &egui::Context, s: &mut Settings) -> bool {
    let mut close = false;
    let modal = egui::Modal::new(egui::Id::unique("settings")).show(ctx, |ui| {
        ui.set_width(320.0);
        egui::ScrollArea::vertical()
            .max_height(460.0)
            .show(ui, |ui| {
                ui.heading("Settings");
                ui.add(
                    Slider::new(&mut s.focus_mins, 1..=settings::FOCUS_MAX).text("Pomodoro (min)"),
                );
                ui.add(Slider::new(&mut s.short_mins, 1..=settings::SHORT_MAX).text("Short break"));
                ui.add(Slider::new(&mut s.long_mins, 1..=settings::LONG_MAX).text("Long break"));
                let interval = settings::INTERVAL_MIN..=settings::INTERVAL_MAX;
                ui.add(Slider::new(&mut s.long_interval, interval).text("Long break every"));
                ui.add(
                    Slider::new(&mut s.goal, settings::GOAL_MIN..=settings::GOAL_MAX)
                        .text("Daily goal"),
                );
                ui.separator();
                ui.checkbox(&mut s.auto_break, "Auto-start breaks");
                ui.checkbox(&mut s.auto_focus, "Auto-start Pomodoros");
                ui.checkbox(&mut s.auto_check, "Auto-check finished tasks");
                ui.checkbox(&mut s.check_to_bottom, "Move checked tasks to bottom");
                ui.checkbox(&mut s.dim_when_running, "Dim while focusing");
                ui.separator();
                ui.horizontal(|ui| {
                    for (value, name) in [
                        (Appearance::Light, "Light"),
                        (Appearance::Dark, "Dark"),
                        (Appearance::Auto, "Auto"),
                    ] {
                        ui.radio_value(&mut s.appearance, value, name);
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    for (id, name, ..) in THEMES {
                        if ui.radio(s.theme == id, name).clicked() {
                            s.theme = id.into();
                        }
                    }
                });
            });
        close = ui.button("Close").clicked();
    });
    !(close || modal.should_close())
}
