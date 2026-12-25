//! Settings dialog.

use crate::kit;
use eframe::egui::{self, Color32, Slider};
use pomofocus_core::{reset, settings, sound, theme, Appearance, Settings};
use std::ops::RangeInclusive;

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
    let width = kit::width(ctx);
    let height = (ctx.content_rect().height() - 210.0).max(200.0);
    let frame = kit::frame(ctx);
    let id = egui::Id::unique("settings");
    let modal = egui::Modal::new(id).frame(frame).show(ctx, |ui| {
        ui.set_width(width);
        close = kit::header(ui, "Settings", "Close settings");
        egui::ScrollArea::vertical()
            .max_height(height)
            .show(ui, |ui| {
                ui.set_width(width - 28.0);
                timer(ui, s);
                kit::section(ui, "Automation");
                toggle(
                    ui,
                    &mut s.auto_check,
                    "Auto-check completed tasks",
                    "Mark a task complete when its estimate is reached",
                );
                toggle(
                    ui,
                    &mut s.check_to_bottom,
                    "Move checked tasks to bottom",
                    "Keep active work near the top of the list",
                );
                toggle(
                    ui,
                    &mut s.auto_break,
                    "Auto-start breaks",
                    "Begin the next break when a focus session ends",
                );
                toggle(
                    ui,
                    &mut s.auto_focus,
                    "Auto-start Pomodoros",
                    "Begin focusing when a break ends",
                );
                toggle(
                    ui,
                    &mut s.ticking,
                    "Ticking sound",
                    "A quiet tick while the timer runs",
                );
                toggle(
                    ui,
                    &mut s.alarm,
                    "Completion sound",
                    "Play a chime when a session ends",
                );
                toggle(
                    ui,
                    &mut s.notification,
                    "Desktop notifications",
                    "Show a notification at session end",
                );
                toggle(
                    ui,
                    &mut s.dim_when_running,
                    "Dim colors while focusing",
                    "A calmer, darker screen while the timer runs",
                );

                kit::section(ui, "Sound");
                toggle(
                    ui,
                    &mut s.ui_sounds,
                    "Button sounds",
                    "A soft click on every button",
                );
                kit::row(ui, "Volume", "Applies to every sound", |ui, label| {
                    let slider = Slider::new(&mut s.volume, 0.0..=1.0).show_value(false);
                    volume_released = ui.add(slider).labelled_by(label).drag_stopped();
                });
                if !s.sound_on {
                    ui.label("Sounds are muted. Use the speaker icon in the header to unmute.");
                }
                ringtones(ui, s, &mut preview);

                kit::section(ui, "Appearance and wallpaper");
                kit::row(
                    ui,
                    "Appearance",
                    "Light, dark, or follow your device",
                    |ui, _| {
                        // Right to left, so the last one is added first.
                        for (value, name) in [
                            (Appearance::Auto, "Auto"),
                            (Appearance::Dark, "Dark"),
                            (Appearance::Light, "Light"),
                        ] {
                            ui.selectable_value(&mut s.appearance, value, name);
                        }
                    },
                );
                kit::row(
                    ui,
                    "Custom wallpaper",
                    "Use a photo as your background",
                    |ui, _| {
                        if ui.button("Choose image").clicked() {
                            picture = Some(Picture::Wallpaper);
                        }
                        if ui.button("Remove").clicked() {
                            picture = Some(Picture::RemoveWallpaper);
                        }
                    },
                );
                ui.add_space(12.0);
                themes(ui, s);
            });
        ui.add_space(12.0);
        if asking {
            ui.label(reset::CONFIRM);
            ui.horizontal(|ui| {
                reset_confirmed = ui.button("Erase everything").clicked();
                if ui.button("Cancel").clicked() {
                    asking = false;
                }
            });
        }
        ui.horizontal(|ui| {
            if !asking && ui.button("Restore defaults").clicked() {
                asking = true;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let done = kit::primary(ui, "Done");
                crate::focus::on_open(&done);
                close |= done.clicked();
            });
        });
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

fn toggle(ui: &mut egui::Ui, on: &mut bool, title: &str, hint: &str) {
    kit::row(ui, title, hint, |ui, _| {
        kit::switch(ui, on, title);
    });
}

fn number(ui: &mut egui::Ui, value: &mut u32, range: RangeInclusive<u32>, label: egui::Id) {
    let box_size = [65.0, 36.0];
    ui.add_sized(
        box_size,
        egui::DragValue::new(value).range(range).speed(0.1),
    )
    .labelled_by(label);
}

fn timer(ui: &mut egui::Ui, s: &mut Settings) {
    kit::section(ui, "Timer");
    ui.add_space(6.0);
    ui.columns(3, |columns| {
        let fields = [
            ("Pomodoro (min)", &mut s.focus_mins, settings::FOCUS_MAX),
            ("Short break", &mut s.short_mins, settings::SHORT_MAX),
            ("Long break", &mut s.long_mins, settings::LONG_MAX),
        ];
        for (ui, (title, value, max)) in columns.iter_mut().zip(fields) {
            let text = egui::RichText::new(title)
                .font(kit::named("ui", 12.0))
                .color(kit::muted(ui));
            let label = ui.label(text).id;
            let size = [ui.available_width(), 40.0];
            let field = egui::DragValue::new(value).range(1..=max).speed(0.1);
            ui.add_sized(size, field).labelled_by(label);
        }
    });
    ui.add_space(8.0);
    ui.separator();
    let hint = "Long break after this many focus sessions";
    kit::row(ui, "Long break interval", hint, |ui, label| {
        let range = settings::INTERVAL_MIN..=settings::INTERVAL_MAX;
        number(ui, &mut s.long_interval, range, label);
    });
    let hint = "Pomodoros to aim for each day";
    kit::row(ui, "Daily focus goal", hint, |ui, label| {
        let range = settings::GOAL_MIN..=settings::GOAL_MAX;
        number(ui, &mut s.goal, range, label);
    });
}

fn ringtones(ui: &mut egui::Ui, s: &mut Settings, preview: &mut Option<String>) {
    ui.add_space(8.0);
    ui.label(egui::RichText::new("Alarm ringtone").font(kit::named("ui", 13.0)));
    let current = sound::selected(s).to_owned();
    ui.horizontal_wrapped(|ui| {
        for (id, name) in sound::RINGTONES {
            // Choosing a ringtone also plays it.
            if ui.selectable_label(current == id, name).clicked() {
                s.ringtone = id.into();
                *preview = Some(id.into());
            }
        }
    });
    let mut removed = None;
    for custom in &s.custom_ringtones {
        ui.horizontal(|ui| {
            if ui
                .selectable_label(current == custom.id, &custom.name)
                .clicked()
            {
                s.ringtone.clone_from(&custom.id);
                *preview = Some(custom.id.clone());
            }
            let remove = ui.button("Remove");
            let name = format!("Remove ringtone {}", custom.name);
            remove.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &name));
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
    let mut own = None;
    kit::row(
        ui,
        "Your own ringtone",
        "mp3, wav, ogg or m4a, up to 3 MB, stays on this device",
        |ui, _| own = Some(ui.button("Upload")),
    );
    if own.is_some_and(|b| b.clicked()) {
        let picked = rfd::FileDialog::new()
            .add_filter("Audio", &pomofocus_core::ringtone::EXTENSIONS)
            .pick_file();
        if let Some(path) = picked {
            let now = chrono::Utc::now().timestamp_millis();
            let note = match crate::store::add_ringtone(&path, now) {
                Ok(custom) => {
                    s.ringtone.clone_from(&custom.id);
                    *preview = Some(custom.id.clone());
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
}

fn themes(ui: &mut egui::Ui, s: &mut Settings) {
    let list = theme::visible(s);
    let selected = theme::current(s).id;
    let mut removed = None;
    ui.horizontal_wrapped(|ui| {
        for t in &list {
            // The leading spaces leave room for the swatch.
            let chip = egui::Button::new(format!("      {}", t.name))
                .selected(selected == t.id)
                .min_size(egui::vec2(0.0, 36.0));
            let chip = ui.add(chip);
            chip.widget_info(|| {
                let on = selected == t.id;
                egui::WidgetInfo::selected(egui::Role::RadioButton, true, on, &t.name)
            });
            let at = egui::pos2(chip.rect.left() + 16.0, chip.rect.center().y);
            ui.painter().circle_filled(at, 7.0, color(t.background));
            if chip.clicked() {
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
