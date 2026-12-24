//! Report dialog: last seven days, totals, CSV export.

use eframe::egui::{self, vec2, Color32, Rect, Sense};
use pomofocus_core::{
    report::{bar_label, to_csv, Report},
    timer::Record,
    Settings,
};
use std::{env, fs, io, path::PathBuf};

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
    let modal = egui::Modal::new(egui::Id::unique("report")).show(ctx, |ui| {
        ui.set_width(380.0);
        ui.heading("Report");
        let Some(report) = Report::build(records, today) else {
            ui.label("Today's date could not be read.");
            return;
        };
        ui.horizontal(|ui| {
            ui.label(format!("Focus {}", report.focus_hours));
            ui.separator();
            ui.label(format!("Pomodoros {}", report.pomodoros));
            ui.separator();
            ui.label(format!("Tasks done {tasks_done}"));
        });
        ui.label(format!("Last 7 days  |  Goal {} / day", settings.goal));
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 150.0), Sense::hover());
        let slot = rect.width() / 7.0;
        let accent = ui.visuals().selection.bg_fill;
        let ink = ui.visuals().text_color();
        for (i, day) in report.days.iter().enumerate() {
            let cx = rect.left() + slot * (i as f32 + 0.5);
            let chart_h = rect.height() - 36.0;
            let h = chart_h * report.bar_percent(day.minutes) / 100.0;
            let bottom = rect.bottom() - 18.0;
            let bar = Rect::from_min_max(
                egui::pos2(cx - 12.0, bottom - h),
                egui::pos2(cx + 12.0, bottom),
            );
            ui.painter().rect_filled(bar, 4.0, accent);
            let column =
                Rect::from_center_size(egui::pos2(cx, rect.center().y), vec2(slot, rect.height()));
            let response = ui.interact(column, ui.scope_id().with(i), Sense::hover());
            let spoken = format!("{}: {} minutes of focus", day.label, day.minutes);
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &spoken));
            let font = egui::FontId::proportional(11.0);
            ui.painter().text(
                egui::pos2(cx, bar.top() - 2.0),
                egui::Align2::CENTER_BOTTOM,
                bar_label(day.minutes),
                font.clone(),
                ink,
            );
            ui.painter().text(
                egui::pos2(cx, rect.bottom()),
                egui::Align2::CENTER_BOTTOM,
                day.label,
                font,
                ink,
            );
        }
        if let Some(n) = note {
            ui.colored_label(Color32::GRAY, n);
        }
        ui.horizontal(|ui| {
            if ui.button("Download CSV").clicked() {
                action = Action::Export;
            }
            if ui.button("Clear history").clicked() {
                action = Action::Clear;
            }
            let close = ui.button("Close");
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
