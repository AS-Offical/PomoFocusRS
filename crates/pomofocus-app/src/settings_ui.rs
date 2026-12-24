//! Settings dialog.

use eframe::egui::{self, Color32, Slider};
use pomofocus_core::{reset, settings, sound, theme, Appearance, Settings};

pub fn color(hex: u32) -> Color32 {
    let [_, r, g, b] = hex.to_be_bytes();
    Color32::from_rgb(r, g, b)
}

#[derive(Clone, Copy)]
pub enum Picture {
    Wallpaper,
    RemoveWallpaper,
}

pub struct Response {
    pub picture: Option<Picture>,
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
    let mut picture = None;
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
                        let remove = ui.button("Remove");
                        let name = format!("Remove ringtone {}", custom.name);
                        remove.widget_info(|| {
                            egui::WidgetInfo::labeled(egui::Role::Button, true, &name)
                        });
                        if remove.clicked() {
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
                        .add_filter("Audio", &pomofocus_core::ringtone::EXTENSIONS)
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
                themes(ui, s);
                ui.separator();
                ui.horizontal(|ui| {
                    ui.label("Wallpaper");
                    if ui.button("Choose image").clicked() {
                        picture = Some(Picture::Wallpaper);
                    }
                    if ui.button("Remove").clicked() {
                        picture = Some(Picture::RemoveWallpaper);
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
        let closing = ui.button("Close");
        crate::focus::on_open(&closing);
        close = closing.clicked();
    });
    let open = !(close || reset_confirmed || modal.should_close());
    // Closing the dialog drops an unanswered question.
    ctx.data_mut(|d| d.insert_temp(asking_id, asking && open));
    Response {
        picture,
        open,
        preview,
        volume_released,
        reset: reset_confirmed,
    }
}

fn themes(ui: &mut egui::Ui, s: &mut Settings) {
    let list = theme::visible(s);
    let selected = theme::current(s).id;
    let mut removed = None;
    ui.horizontal_wrapped(|ui| {
        for t in &list {
            if ui.radio(selected == t.id, &t.name).clicked() {
                s.theme.clone_from(&t.id);
            }
            if list.len() > 1 {
                let remove = ui.small_button("x").on_hover_text("Remove theme");
                let name = format!("Remove theme {}", t.name);
                remove.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &name));
                if remove.clicked() {
                    removed = Some(t.id.clone());
                }
            }
        }
    });
    if let Some(id) = removed {
        theme::remove(s, &id);
    }
    let id = egui::Id::unique("new-theme");
    let (mut rgb, mut name) = ui.data(|d| {
        d.get_temp::<([u8; 3], String)>(id)
            .unwrap_or(([0x6b, 0x5b, 0x95], String::new()))
    });
    ui.horizontal(|ui| {
        ui.color_edit_button_srgb(&mut rgb);
        ui.add(
            egui::TextEdit::singleline(&mut name)
                .hint_text("Theme name")
                .desired_width(110.0),
        );
        let room = s.custom_themes.len() < theme::MAX_CUSTOM;
        if ui
            .add_enabled(room, egui::Button::new("Add theme"))
            .clicked()
        {
            let hex = format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2]);
            let now = chrono::Utc::now().timestamp_millis();
            if theme::add(s, &hex, &name, now) {
                name.clear();
            }
        }
    });
    ui.data_mut(|d| d.insert_temp(id, (rgb, name)));
    if !s.hidden_themes.is_empty() && ui.button("Restore built-in themes").clicked() {
        s.hidden_themes.clear();
    }
}
