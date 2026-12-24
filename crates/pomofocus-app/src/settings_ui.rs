//! Settings dialog.

use eframe::egui::{self, Color32, Slider};
use pomofocus_core::{reset, settings, sound, Appearance, Settings};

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

pub struct Response {
    /// False once the dialog should close.
    pub open: bool,
    /// A ringtone to play now.
    pub preview: Option<String>,
    pub volume_released: bool,
    /// The user confirmed "Restore defaults".
    pub reset: bool,
}

pub fn show(ctx: &egui::Context, s: &mut Settings) -> Response {
    let (mut close, mut volume_released) = (false, false);
    let mut preview = None;
    let mut reset_confirmed = false;
    let asking_id = egui::Id::unique("confirm-reset");
    let mut asking = ctx.data(|d| d.get_temp::<bool>(asking_id).unwrap_or(false));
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
                ui.checkbox(&mut s.alarm, "Alarm when a session ends");
                ui.checkbox(&mut s.notification, "Desktop notification");
                ui.checkbox(&mut s.ticking, "Ticking while focusing");
                ui.checkbox(&mut s.ui_sounds, "Button sounds");
                let volume = ui.add(Slider::new(&mut s.volume, 0.0..=1.0).text("Volume"));
                volume_released = volume.drag_stopped();
                let current = sound::selected(s).to_owned();
                ui.horizontal_wrapped(|ui| {
                    for (id, name) in sound::RINGTONES {
                        // Choosing a ringtone also plays it.
                        if ui.radio(current == id, name).clicked() {
                            s.ringtone = id.into();
                            preview = Some(id.into());
                        }
                    }
                });
                let mut removed = None;
                for custom in &s.custom_ringtones {
                    ui.horizontal(|ui| {
                        if ui.radio(current == custom.id, &custom.name).clicked() {
                            s.ringtone.clone_from(&custom.id);
                            preview = Some(custom.id.clone());
                        }
                        if ui.button("Remove").clicked() {
                            removed = Some(custom.id.clone());
                        }
                    });
                }
                let note_id = egui::Id::unique("ringtone-note");
                if let Some(id) = removed {
                    crate::store::remove_ringtone(&id);
                    s.custom_ringtones.retain(|c| c.id != id);
                    ui.data_mut(|d| d.insert_temp(note_id, "Ringtone removed"));
                }
                if ui.button("Add your own (mp3 or wav)").clicked() {
                    let picked = rfd::FileDialog::new()
                        .add_filter("Audio", &["mp3", "wav"])
                        .pick_file();
                    if let Some(path) = picked {
                        let now = chrono::Utc::now().timestamp_millis();
                        let note = match crate::store::add_ringtone(&path, now) {
                            Ok(custom) => {
                                s.ringtone.clone_from(&custom.id);
                                preview = Some(custom.id.clone());
                                s.custom_ringtones.push(custom);
                                "Ringtone added"
                            }
                            Err(message) => message,
                        };
                        ui.data_mut(|d| d.insert_temp(note_id, note));
                    }
                }
                if let Some(note) = ui.data(|d| d.get_temp::<&'static str>(note_id)) {
                    ui.label(note);
                }
                if !s.sound_on {
                    ui.label("Sounds are muted. Use the speaker icon in the header to unmute.");
                }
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
        ui.separator();
        if asking {
            ui.label(reset::CONFIRM);
            ui.horizontal(|ui| {
                reset_confirmed = ui.button("Erase everything").clicked();
                if ui.button("Cancel").clicked() {
                    asking = false;
                }
            });
        } else if ui.button("Restore defaults").clicked() {
            asking = true;
        }
        close = ui.button("Close").clicked();
    });
    let open = !(close || reset_confirmed || modal.should_close());
    // Closing the dialog drops an unanswered question.
    ctx.data_mut(|d| d.insert_temp(asking_id, asking && open));
    Response {
        open,
        preview,
        volume_released,
        reset: reset_confirmed,
    }
}
