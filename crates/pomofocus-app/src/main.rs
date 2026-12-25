//! PomoFocus desktop application: timer screen.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod chrome;
mod focus;
mod images;
mod instance;
mod kit;
mod notion_ui;
mod report_ui;
mod settings_ui;
mod store;
mod tasks_ui;

use eframe::egui::{self, pos2, vec2, Align2, Color32, FontFamily, FontId, Rect, Stroke, Ui};
use pomofocus_core::{
    calendar::Date, sound, timer::format_clock, Appearance, Mode, Settings, TimerState,
};

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}
const ACCENT: Color32 = rgb(0xb8, 0x4f, 0x40);
const EDGE: Color32 = rgb(0x92, 0x39, 0x2f);

struct Palette {
    page: Color32,
    paper: Color32,
    ink: Color32,
    soft: Color32,
    active: Color32,
    muted: Color32,
    accent: Color32,
    edge: Color32,
}

fn palette(dark: bool, dim: bool) -> Palette {
    let page = if dim {
        rgb(8, 7, 6)
    } else if dark {
        rgb(0x33, 0x1a, 0x16)
    } else {
        rgb(0xa8, 0x43, 0x36)
    };
    if dark || dim {
        let soft = rgb(0x29, 0x23, 0x20);
        let (paper, ink, muted) = (
            rgb(0x18, 0x15, 0x13),
            rgb(0xe9, 0xdf, 0xd8),
            rgb(0xa0, 0x8c, 0x82),
        );
        // Q14: the active tab uses a dark surface so its light text stays readable.
        Palette {
            page,
            accent: ACCENT,
            edge: EDGE,
            paper,
            ink,
            soft: rgb(0x21, 0x1c, 0x1a),
            active: soft,
            muted,
        }
    } else {
        Palette {
            page,
            accent: ACCENT,
            edge: EDGE,
            paper: rgb(0xff, 0xfb, 0xf6),
            ink: rgb(0x3b, 0x2f, 0x2a),
            soft: rgb(0xf6, 0xec, 0xe4),
            active: Color32::WHITE,
            muted: rgb(0x7d, 0x6a, 0x61),
        }
    }
}

/// Dialogs, inputs and task rows take their colours and shapes from the card palette.
fn style(ctx: &egui::Context, p: &Palette, dark: bool) {
    let mut v = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    v.override_text_color = Some(p.ink);
    (v.window_fill, v.panel_fill, v.extreme_bg_color) = (p.paper, p.paper, p.soft);
    v.window_corner_radius = 24.into();
    v.menu_corner_radius = 20.into();
    v.window_stroke = Stroke::NONE;
    v.selection.bg_fill = p.accent.gamma_multiply(0.35);
    v.selection.stroke = Stroke::new(1.5, p.accent);
    for w in [
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.corner_radius = 11.into();
        (w.bg_fill, w.weak_bg_fill) = (p.soft, p.soft);
    }
    // Unchecked boxes and fields need an edge against the paper.
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, p.muted.gamma_multiply(0.5));
    // A visible outline for the hovered or keyboard focused control.
    v.widgets.hovered.bg_stroke = Stroke::new(2.0, p.accent);
    v.widgets.active.bg_stroke = Stroke::new(2.0, p.accent);
    ctx.set_visuals(v);
    ctx.all_styles_mut(|s| s.spacing.menu_margin = 18.into());
}

fn font(name: &str, size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(name.into()))
}

/// Sent from another thread because the system service can be slow to answer.
fn notify(body: &'static str) {
    std::thread::spawn(move || {
        // There is nothing useful to do if the system has no notification service.
        let _ = notify_rust::Notification::new()
            .appname("PomoFocus")
            .summary("Pomofocus")
            .body(body)
            .show();
    });
}

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    macro_rules! add {
        ($name:literal, $file:literal) => {
            let data = egui::FontData::from_static(include_bytes!(concat!(
                "../../../assets/fonts/",
                $file
            )));
            fonts.font_data.insert($name.into(), data.into());
            fonts
                .families
                .insert(FontFamily::Name($name.into()), vec![$name.into()]);
        };
    }
    add!("regular", "DMSans-Regular.ttf");
    add!("ui", "DMSans-SemiBold.ttf");
    add!("bold", "DMSans-Bold.ttf");
    add!("clock", "DMMono-Medium.ttf");
    add!("brand", "Fraunces-Bold.ttf");
    // Plain widgets use DM Sans too, with the built-in fonts as fallback for other glyphs.
    if let Some(family) = fonts.families.get_mut(&FontFamily::Proportional) {
        family.insert(0, "regular".into());
    }
    ctx.set_fonts(fonts);
}

fn text(ui: &Ui, at: egui::Pos2, s: &str, f: FontId, color: Color32, spacing: f32) {
    let mut job = egui::text::LayoutJob::default();
    let format = egui::TextFormat {
        font_id: f,
        color,
        extra_letter_spacing: spacing,
        ..Default::default()
    };
    job.append(s, 0.0, format);
    let galley = ui.painter().layout_job(job);
    let rect = Align2::CENTER_CENTER.anchor_size(at, galley.size());
    ui.painter().galley(rect.min, galley, color);
}

/// Gives painted text to screen readers.
fn announce(ui: &Ui, at: egui::Pos2, key: &str, words: &str) {
    let area = Rect::from_center_size(at, vec2(280.0, 16.0));
    let response = ui.interact(area, ui.scope_id().with(key), egui::Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, words));
}

/// A painted button with an accessible name and a visible focus ring.
fn button(ui: &mut Ui, rect: Rect, label: &str, fill: Color32) -> bool {
    let response = ui.interact(rect, ui.scope_id().with(label), egui::Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    ui.painter().rect_filled(rect, rect.height() / 2.0, fill);
    if response.has_focus() {
        let stroke = Stroke::new(2.0, ACCENT);
        ui.painter().rect_stroke(
            rect.expand(3.0),
            rect.height() / 2.0 + 3.0,
            stroke,
            egui::StrokeKind::Outside,
        );
    }
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

struct App {
    settings: Settings,
    timer: TimerState,
    dirty: bool,
    settings_open: bool,
    report_open: bool,
    export_note: Option<String>,
    tasks: pomofocus_core::tasks::TaskList,
    view: tasks_ui::View,
    audio: audio::Audio,
    clearing: bool,
    notion: Option<notion_ui::Notion>,
    on_top: bool,
    /// Keeps keyboard focus sensible around dialogs.
    focus: focus::Return,
    wallpaper: Option<egui::TextureHandle>,
    avatar: Option<egui::TextureHandle>,
}

impl App {
    fn dialog_open(&self) -> bool {
        self.settings_open || self.report_open || self.clearing || self.notion.is_some()
    }

    /// F11 full screen, Ctrl or Cmd with Shift+T for always on top, Ctrl or Cmd with W to close.
    fn window_keys(&mut self, ctx: &egui::Context) {
        use egui::{Key, Modifiers, ViewportCommand, WindowLevel};
        let shift = Modifiers::COMMAND | Modifiers::SHIFT;
        let (full, top, close) = ctx.input_mut(|i| {
            (
                i.consume_key(Modifiers::NONE, Key::F11),
                i.consume_key(shift, Key::T),
                i.consume_key(Modifiers::COMMAND, Key::W),
            )
        });
        if full {
            let now = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
            ctx.send_viewport_cmd(ViewportCommand::Fullscreen(!now));
        }
        if top {
            self.on_top = !self.on_top;
            let level = if self.on_top {
                WindowLevel::AlwaysOnTop
            } else {
                WindowLevel::Normal
            };
            ctx.send_viewport_cmd(ViewportCommand::WindowLevel(level));
            let note = if self.on_top { "on" } else { "off" };
            self.view.toast(ctx, format!("Always on top {note}"));
        }
        if close {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
    }

    /// Lets the user pick a new wallpaper or profile picture.
    fn picture(&mut self, ctx: &egui::Context, slot: (&str, u32)) {
        match images::choose(slot) {
            Some(Ok(())) => {
                let texture = images::load(ctx, slot);
                if slot == images::WALLPAPER {
                    self.wallpaper = texture;
                    self.view.toast(ctx, "Wallpaper saved on this device");
                } else {
                    self.avatar = texture;
                }
            }
            Some(Err(message)) => self.view.toast(ctx, message),
            None => {}
        }
    }

    fn card(&mut self, ui: &mut Ui, p: &Palette, now: i64) {
        let width = ui.available_width();
        let (area, _) = ui.allocate_exact_size(vec2(width, 730.0), egui::Sense::hover());
        let mid = area.center().x;
        chrome::background(ui, p.page);
        if let Some(wallpaper) = &self.wallpaper {
            let dim = self.settings.dim_when_running && self.timer.is_running();
            chrome::wallpaper(ui, wallpaper, dim);
        }
        let clicked = chrome::header(
            ui,
            mid,
            area.top() + 42.0,
            width,
            self.settings.sound_on,
            self.avatar.as_ref(),
        );
        if clicked.wallpaper {
            self.picture(ui.ctx(), images::WALLPAPER);
        }
        if clicked.avatar {
            self.picture(ui.ctx(), images::AVATAR);
        }
        self.settings_open |= clicked.settings;
        self.report_open |= clicked.report;
        if clicked.sound {
            self.settings.sound_on = !self.settings.sound_on;
            self.audio.stop_alarm();
            self.dirty = true;
        }
        match chrome::tasks(ui, mid, area.top() + 690.0, width) {
            Some("grid") => self.view.projects_open = !self.view.projects_open,
            Some("templates") => self.view.templates_open = !self.view.templates_open,
            Some("sort") => {
                self.tasks.sort();
                self.dirty = true;
            }
            Some("more") => self.clearing = true,
            Some("notion") => self.notion = Some(notion_ui::Notion::default()),
            _ => {}
        }
        let card = Rect::from_min_size(
            pos2(mid - (width - 20.0).min(490.0) / 2.0, area.top() + 92.0),
            vec2((width - 20.0).min(490.0), 541.0),
        );
        let shadow = egui::Shadow {
            offset: [0, 24],
            blur: 60,
            spread: 0,
            color: Color32::from_black_alpha(70),
        };
        ui.painter().add(shadow.as_shape(card, 32.0));
        ui.painter().rect_filled(card, 32.0, p.paper);
        let top = card.top();

        let tabs = Rect::from_center_size(pos2(mid, top + 44.0), vec2(320.0, 41.0));
        ui.painter().rect_filled(tabs, 20.0, p.soft);
        for (i, mode) in Mode::ALL.into_iter().enumerate() {
            let tab = Rect::from_min_size(
                tabs.min + vec2(4.0 + 104.0 * i as f32, 4.0),
                vec2(104.0, 33.0),
            );
            let on = self.timer.mode == mode;
            if button(ui, tab, mode.label(), if on { p.active } else { p.soft }) {
                self.timer.set_mode(mode, &self.settings);
                self.dirty = true;
            }
            let color = if on { p.ink } else { p.muted };
            text(ui, tab.center(), mode.label(), font("ui", 13.0), color, 0.0);
        }

        let c = pos2(mid, top + 241.0);
        ui.painter()
            .circle_stroke(c, 136.0, Stroke::new(5.0, p.soft));
        let progress = self.timer.progress(now, &self.settings);
        if progress > 0.0 {
            let points: Vec<_> = (0..=180)
                .map(|i| {
                    let a = std::f32::consts::TAU * (progress * i as f32 / 180.0 - 0.25);
                    c + 136.0 * vec2(a.cos(), a.sin())
                })
                .collect();
            for end in [points.first(), points.last()].into_iter().flatten() {
                ui.painter().circle_filled(*end, 2.5, p.accent);
            }
            ui.painter().line(points, Stroke::new(5.0, p.accent));
        }
        let clock = format_clock(self.timer.remaining(now));
        let area = Rect::from_center_size(c, vec2(240.0, 90.0));
        let reading = ui.interact(area, ui.scope_id().with("clock"), egui::Sense::hover());
        let spoken = format!("{}, {clock} remaining", self.timer.mode.label());
        reading.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Timer, true, &spoken));
        text(
            ui,
            c - vec2(0.0, 13.0),
            &clock,
            font("clock", 74.0),
            p.ink,
            -3.0,
        );
        let meta = self.timer.meta_line(self.tasks.active_title());
        announce(ui, c + vec2(0.0, 40.0), "meta", &meta);
        text(
            ui,
            c + vec2(0.0, 40.0),
            &meta,
            font("regular", 12.5),
            p.muted,
            0.0,
        );

        let y = top + 439.0;
        let start = Rect::from_center_size(pos2(mid, y), vec2(176.0, 56.0));
        ui.painter()
            .rect_filled(start.translate(vec2(0.0, 5.0)), 28.0, p.edge);
        let label = if self.timer.is_running() {
            "PAUSE"
        } else {
            "START"
        };
        let space = ui.memory(|m| m.focused().is_none())
            && !self.dialog_open()
            && self.view.draft.is_none()
            && ui.input(|i| i.key_pressed(egui::Key::Space));
        if button(ui, start, "Start or pause", p.accent) || space {
            self.timer.toggle(now, &self.settings);
            self.dirty = true;
        }
        text(
            ui,
            start.center(),
            label,
            font("bold", 14.0),
            Color32::WHITE,
            2.24,
        );
        for (dx, name, short) in [
            (-125.0, "Reset timer", "reset"),
            (125.0, "Skip to next", "skip"),
        ] {
            let r = Rect::from_center_size(pos2(mid + dx, y), vec2(46.0, 46.0));
            if button(ui, r, name, p.soft) {
                if short == "reset" {
                    self.timer.reset(&self.settings);
                } else {
                    self.timer.skip(now, &self.settings);
                }
                self.dirty = true;
            }
            chrome::icon(ui, r.center(), short, p.muted);
        }
        let session = self.timer.session_line();
        announce(ui, pos2(mid, top + 499.0), "session", &session);
        // The count is plain and the words are in the data font, as in the original.
        let (count, words) = session.split_at(session.find("\u{b7} ").map_or(0, |i| i + 3));
        let mut line = egui::text::LayoutJob::default();
        let plain = egui::TextFormat::simple(font("ui", 12.0), p.muted);
        let data = egui::TextFormat::simple(font("clock", 12.0), p.ink);
        line.append(count, 0.0, plain);
        line.append(words, 0.0, data);
        let galley = ui.painter().layout_job(line);
        let at = Align2::CENTER_CENTER.anchor_size(pos2(mid, top + 499.0), galley.size());
        ui.painter().galley(at.min, galley, p.muted);
    }
}

impl eframe::App for App {
    /// Window geometry is remembered. Scroll positions and open panels are not.
    fn persist_egui_memory(&self) -> bool {
        false
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let now = chrono::Utc::now().timestamp_millis();
        let day = chrono::Local::now().format("%Y-%m-%d").to_string();
        let title = self.tasks.active_title().to_owned();
        let dialog = self.dialog_open();
        self.focus.track(ui.ctx(), dialog);
        self.window_keys(ui.ctx());
        if store::file("").is_some_and(|folder| instance::woken(&folder)) {
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Focus);
        }
        // Any key or pointer press stops a ringing alarm.
        let pressed = ui.input(|i| {
            i.events.iter().any(|e| {
                matches!(
                    e,
                    egui::Event::Key { pressed: true, .. }
                        | egui::Event::PointerButton { pressed: true, .. }
                )
            })
        });
        if pressed {
            self.audio.stop_alarm();
        }
        if let Some(done) = self.timer.tick(now, &day, &title, &self.settings) {
            if done.focus_credited {
                self.tasks.credit(self.settings.auto_check);
            }
            if done.play_alarm {
                self.audio
                    .alarm(sound::selected(&self.settings), sound::gain(&self.settings));
            }
            if done.notify {
                notify(sound::notification_body(done.finished));
            }
            self.dirty = true;
        }
        if self.timer.tick_sound_due(now, &self.settings) {
            self.audio.tick(sound::gain(&self.settings));
        }
        let dark = match self.settings.appearance {
            Appearance::Light => false,
            Appearance::Dark => true,
            Appearance::Auto => ui.ctx().system_theme() == Some(egui::Theme::Dark),
        };
        let mut p = palette(
            dark,
            self.settings.dim_when_running && self.timer.is_running(),
        );
        let theme = pomofocus_core::theme::current(&self.settings);
        (p.accent, p.edge) = (
            settings_ui::color(theme.accent),
            settings_ui::color(theme.darker),
        );
        if !(self.settings.dim_when_running && self.timer.is_running()) {
            let base = settings_ui::color(theme.background);
            let night = rgb(0x0e, 0x0c, 0x0b);
            p.page = if dark {
                night.lerp_to_gamma(base, 0.24)
            } else {
                base
            };
        }
        style(ui.ctx(), &p, dark);
        let frame = egui::Frame::new().fill(p.page);
        egui::CentralPanel::default().frame(frame).show(ui, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink(false)
                .show(ui, |ui| {
                    self.card(ui, &p, now);
                    let width = (ui.available_width() - 20.0).min(520.0);
                    let side = (ui.available_width() - width) / 2.0;
                    ui.horizontal(|ui| {
                        ui.add_space(side);
                        ui.vertical(|ui| {
                            ui.set_width(width);
                            let bottom = self.settings.check_to_bottom;
                            let today = Date::parse(&day);
                            self.dirty |=
                                tasks_ui::show(ui, &mut self.tasks, &mut self.view, bottom, today);
                            ui.add_space(30.0);
                        });
                    });
                });
        });
        if let Some(state) = &mut self.notion {
            let (open, added) = notion_ui::show(ui.ctx(), state, &mut self.tasks);
            self.dirty |= added;
            if !open {
                // Dropping the state also drops the token.
                self.notion = None;
            }
        }
        if self.clearing {
            if !self.tasks.items.iter().any(|t| t.done) {
                self.view
                    .toast(ui.ctx(), "No completed tasks to clear yet.");
                self.clearing = false;
            } else {
                let modal = egui::Modal::new(egui::Id::unique("clear")).show(ui.ctx(), |ui| {
                    ui.label("Clear completed tasks?");
                    ui.horizontal(|ui| {
                        if ui.button("Clear").clicked() {
                            self.tasks.clear_completed();
                            self.dirty = true;
                            self.clearing = false;
                        }
                        let cancel = ui.button("Cancel");
                        focus::on_open(&cancel);
                        if cancel.clicked() {
                            self.clearing = false;
                        }
                    });
                });
                if modal.should_close() {
                    self.clearing = false;
                }
            }
        }
        if self.settings_open {
            let old = self.settings.clone();
            let result = settings_ui::show(ui.ctx(), &mut self.settings);
            self.settings_open = result.open;
            if let Some(id) = result.preview {
                self.audio.alarm(&id, sound::gain(&self.settings));
            }
            if result.volume_released {
                self.audio.click(sound::gain(&self.settings));
            }
            if old != self.settings {
                self.settings.sanitize();
                self.timer.settings_changed(&old, &self.settings);
                self.dirty = true;
            }
            match result.picture {
                Some(settings_ui::Picture::Wallpaper) => self.picture(ui.ctx(), images::WALLPAPER),
                Some(settings_ui::Picture::RemoveWallpaper) => {
                    images::remove(images::WALLPAPER);
                    self.wallpaper = None;
                }
                None => {}
            }
            if result.reset {
                store::remove_all_ringtones();
                images::remove(images::WALLPAPER);
                images::remove(images::AVATAR);
                (self.wallpaper, self.avatar) = (None, None);
                (self.settings, self.timer, self.tasks) = pomofocus_core::reset::fresh();
                self.view = tasks_ui::View::default();
                self.export_note = None;
                self.audio.stop_alarm();
                self.dirty = true;
            }
        }
        if self.report_open {
            let done = self.tasks.items.iter().filter(|t| t.done).count();
            let action = report_ui::show(
                ui.ctx(),
                &self.timer.records,
                &day,
                done,
                &self.settings,
                self.export_note.as_deref(),
            );
            match action {
                report_ui::Action::None => {}
                report_ui::Action::Close => {
                    self.report_open = false;
                    self.export_note = None;
                }
                report_ui::Action::Export => {
                    self.export_note = Some(match report_ui::export(&self.timer.records) {
                        Ok(path) => format!("Saved to {}", path.display()),
                        Err(e) => format!("Could not save the file: {e}"),
                    });
                }
                report_ui::Action::Clear => {
                    self.timer.records.clear();
                    self.dirty = true;
                }
            }
        }
        let button_clicked = ui.ctx().output(|o| {
            o.events.iter().any(|e| {
                matches!(e, egui::output::OutputEvent::Clicked(w)
                    if matches!(w.role, egui::Role::Button | egui::Role::CheckBox))
            })
        });
        if button_clicked && self.settings.ui_sounds {
            self.audio.click(sound::gain(&self.settings));
        }
        let title = self.timer.window_title(now);
        ui.ctx()
            .send_viewport_cmd(egui::ViewportCommand::Title(title));
        if self.dirty {
            // A failed save is retried on the next frame.
            self.dirty = store::save(&self.settings, &self.timer, &self.tasks).is_err();
        }
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(250));
    }
}

fn main() -> eframe::Result {
    // Held until the program ends.
    let mut _lock = None;
    if let Some(folder) = store::file("") {
        let (first, lock) = instance::acquire(&folder);
        if !first {
            return Ok(());
        }
        _lock = lock;
    }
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
        Box::new(|cc| {
            install_fonts(&cc.egui_ctx);
            let (settings, timer, tasks) = store::load();
            Ok(Box::new(App {
                settings,
                timer,
                dirty: false,
                settings_open: false,
                report_open: false,
                export_note: None,
                tasks,
                view: tasks_ui::View::default(),
                clearing: false,
                notion: None,
                on_top: false,
                focus: focus::Return::default(),
                wallpaper: images::load(&cc.egui_ctx, images::WALLPAPER),
                avatar: images::load(&cc.egui_ctx, images::AVATAR),
                audio: audio::Audio::default(),
            }))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Q14: the active tab text stays readable in dim mode.
    #[test]
    fn q14_dim_active_tab_contrast() {
        let lum = |c: Color32| {
            let l = egui::Rgba::from(c);
            0.2126 * l.r() + 0.7152 * l.g() + 0.0722 * l.b()
        };
        let p = palette(false, true);
        assert!((lum(p.ink) + 0.05) / (lum(p.active) + 0.05) >= 4.5);
    }
}
