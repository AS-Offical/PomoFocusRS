//! Report dialog: last seven days, totals, CSV export.

use eframe::egui::{self, vec2, Color32, FontFamily, FontId, Rect, RichText, Sense};
use pomofocus_core::{
    calendar::Date,
    report::{bar_label, to_csv, Report},
    timer::Record,
    Settings,
};
use std::{env, fs, io, path::PathBuf};

const NOTE: &str = "Sessions are recorded on this device when a timer completes. Keep showing up; consistency grows one focused interval at a time.";

pub enum Action {
    None,
    Close,
    Export,
    Clear,
}

pub fn show(
    ctx: &egui::Context,
    records: &[Record],
    today: &str,
    tasks_done: usize,
    settings: &Settings,
    note: Option<&str>,
) -> Action {
    let mut action = Action::None;
    let width = (ctx.content_rect().width() - 68.0).clamp(260.0, 458.0);
    let visuals = ctx.global_style().visuals.clone();
    let frame = egui::Frame::popup(&ctx.global_style())
        .inner_margin(26)
        .corner_radius(26);
    let id = egui::Id::unique("report");
    let modal = egui::Modal::new(id).frame(frame).show(ctx, |ui| {
        ui.set_width(width);
        let ink = visuals
            .override_text_color
            .unwrap_or_else(|| visuals.text_color());
        let muted = ink.gamma_multiply(0.7);
        let accent = visuals.selection.stroke.color;
        let named = |name: &str, size: f32| FontId::new(size, FontFamily::Name(name.into()));
        ui.horizontal(|ui| {
            ui.label(RichText::new("Your focus report").font(named("brand", 24.0)));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let x = egui::Button::new(RichText::new("\u{d7}").size(18.0))
                    .corner_radius(17)
                    .min_size(vec2(34.0, 34.0));
                let x = ui.add(x);
                x.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::Role::Button, true, "Close report")
                });
                if x.clicked() {
                    action = Action::Close;
                }
            });
        });
        ui.separator();
        ui.add_space(10.0);
        let Some(report) = Report::build(records, today) else {
            ui.label("Today's date could not be read.");
            return;
        };
        let small = |s: String| RichText::new(s).size(12.0).color(muted);
        let row = |ui: &mut egui::Ui, left: &str, right: String| {
            ui.horizontal(|ui| {
                ui.label(small(left.to_owned()));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(small(right));
                });
            });
        };
        let date = Date::parse(today).map(Date::short).unwrap_or_default();
        row(ui, "LAST 7 DAYS", date);
        ui.add_space(12.0);

        let (tiles, _) = ui.allocate_exact_size(vec2(width, 68.0), Sense::hover());
        let tile_w = (width - 18.0) / 3.0;
        let stats = [
            (report.focus_hours.clone(), "Focus time"),
            (report.pomodoros.to_string(), "Pomodoros"),
            (tasks_done.to_string(), "Tasks done"),
        ];
        for (i, (value, name)) in stats.into_iter().enumerate() {
            let min = tiles.min + vec2((tile_w + 9.0) * i as f32, 0.0);
            let tile = Rect::from_min_size(min, vec2(tile_w, 68.0));
            ui.painter()
                .rect_filled(tile, 14.0, visuals.extreme_bg_color);
            let at = tile.min + vec2(12.0, 12.0);
            let top = egui::Align2::LEFT_TOP;
            ui.painter()
                .text(at, top, &value, named("clock", 23.0), ink);
            let below = at + vec2(0.0, 31.0);
            ui.painter()
                .text(below, top, name, named("regular", 10.0), muted);
            let area = ui.interact(tile, ui.scope_id().with(name), Sense::hover());
            let spoken = format!("{name}: {value}");
            area.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &spoken));
        }
        ui.add_space(18.0);
        row(
            ui,
            "FOCUS TIME BY DAY",
            format!("Goal {} / day", settings.goal),
        );

        let (rect, _) = ui.allocate_exact_size(vec2(width, 160.0), Sense::hover());
        let slot = rect.width() / 7.0;
        for (i, day) in report.days.iter().enumerate() {
            let cx = rect.left() + slot * (i as f32 + 0.5);
            let bottom = rect.bottom() - 20.0;
            let h = ((rect.height() - 40.0) * report.bar_percent(day.minutes) / 78.0).max(3.0);
            let bar = Rect::from_min_max(
                egui::pos2(cx - 12.0, bottom - h),
                egui::pos2(cx + 12.0, bottom),
            );
            let corners = egui::CornerRadius {
                nw: 6,
                ne: 6,
                sw: 2,
                se: 2,
            };
            ui.painter().rect_filled(bar, corners, accent);
            let column =
                Rect::from_center_size(egui::pos2(cx, rect.center().y), vec2(slot, rect.height()));
            let response = ui.interact(column, ui.scope_id().with(i), Sense::hover());
            let spoken = format!("{}: {} minutes of focus", day.label, day.minutes);
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &spoken));
            let base = egui::Align2::CENTER_BOTTOM;
            let font = named("regular", 11.0);
            let above = egui::pos2(cx, bar.top() - 4.0);
            let value = bar_label(day.minutes);
            ui.painter().text(above, base, value, font.clone(), muted);
            let under = egui::pos2(cx, rect.bottom());
            ui.painter().text(under, base, day.label, font, muted);
        }
        ui.add_space(14.0);
        ui.label(small(NOTE.to_owned()));
        if let Some(n) = note {
            ui.label(small(n.to_owned()));
        }
        ui.add_space(14.0);
        ui.horizontal_wrapped(|ui| {
            let plain = |s: &str| egui::Button::new(s).min_size(vec2(0.0, 36.0));
            if ui.add(plain("Download CSV")).clicked() {
                action = Action::Export;
            }
            if ui.add(plain("Clear history")).clicked() {
                action = Action::Clear;
            }
            let close = RichText::new("Close").color(Color32::WHITE);
            let close = egui::Button::new(close)
                .fill(accent)
                .min_size(vec2(80.0, 36.0));
            let close = ui.add(close);
            crate::focus::on_open(&close);
            if close.clicked() {
                action = Action::Close;
            }
        });
    });
    if modal.should_close() {
        action = Action::Close;
    }
    action
}

fn downloads() -> Option<PathBuf> {
    let home = env::var_os("USERPROFILE")
        .or_else(|| env::var_os("HOME"))
        .map(PathBuf::from)?;
    let dir = home.join("Downloads");
    Some(if dir.is_dir() { dir } else { home })
}

/// Writes `pomofocus-report.csv`, adding a number if the name is taken. Returns the path written.
pub fn export(records: &[Record]) -> io::Result<PathBuf> {
    let dir = downloads().ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))?;
    let mut path = dir.join("pomofocus-report.csv");
    let mut n = 1;
    while path.exists() {
        n += 1;
        path = dir.join(format!("pomofocus-report-{n}.csv"));
    }
    fs::write(&path, to_csv(records))?;
    Ok(path)
}
