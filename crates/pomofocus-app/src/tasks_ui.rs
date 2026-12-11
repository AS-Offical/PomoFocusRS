//! Task rows and the inline editor.

use eframe::egui::{self, Color32, RichText, Ui};
use pomofocus_core::tasks::{Task, TaskList};

const INK: Color32 = Color32::from_rgb(0x3b, 0x2f, 0x2a);

/// Returns true when the list changed.
pub fn show(
    ui: &mut Ui,
    list: &mut TaskList,
    draft: &mut Option<Task>,
    check_to_bottom: bool,
) -> bool {
    let before = list.clone();
    let mut order = list.items.clone();
    if check_to_bottom {
        order.sort_by_key(|t| t.done);
    }
    if order.is_empty() && draft.is_none() {
        ui.vertical_centered(|ui| {
            ui.label(
                RichText::new("A clear list makes room for good work.")
                    .color(Color32::WHITE)
                    .italics(),
            )
        });
    }
    for t in order {
        let fill = if list.active == Some(t.id) && !t.done {
            Color32::WHITE
        } else {
            Color32::from_rgb(0xf6, 0xec, 0xe4)
        };
        egui::Frame::new()
            .fill(fill)
            .corner_radius(16)
            .inner_margin(12)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.visuals_mut().override_text_color = Some(INK);
                ui.visuals_mut().widgets.inactive.weak_bg_fill =
                    Color32::from_rgb(0xee, 0xdf, 0xd5);
                ui.horizontal(|ui| {
                    let mut done = t.done;
                    let check = ui.checkbox(&mut done, "");
                    check.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::Role::CheckBox, true, "Mark complete")
                    });
                    if check.changed() {
                        list.toggle_done(t.id);
                    }
                    let mut title = RichText::new(&t.title).size(15.0);
                    if t.done {
                        title = title.strikethrough();
                    }
                    if ui
                        .add(egui::Label::new(title).sense(egui::Sense::click()))
                        .clicked()
                    {
                        list.active = Some(t.id);
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Delete").clicked() {
                            list.delete(t.id);
                        }
                        if ui.button("Edit").clicked() {
                            *draft = Some(t.clone());
                        }
                        let shown = if t.done { t.estimate } else { t.pomos };
                        ui.label(format!("{shown}/{}", t.estimate));
                    });
                });
                // Q3: tag and due date are visible in the list.
                if !t.tag.is_empty() || !t.due.is_empty() {
                    ui.small(format!("{}  {}", t.tag, t.due));
                }
            });
    }
    let mut close = false;
    if let Some(task) = draft {
        egui::Frame::new()
            .fill(Color32::WHITE)
            .corner_radius(16)
            .inner_margin(14)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.visuals_mut().override_text_color = Some(INK);
                for (value, hint) in [
                    (&mut task.title, "What are you working on?"),
                    (&mut task.tag, "Tag"),
                    (&mut task.due, "Due date (YYYY-MM-DD)"),
                ] {
                    ui.add(
                        egui::TextEdit::singleline(value)
                            .hint_text(hint)
                            .desired_width(f32::INFINITY)
                            .background_color(Color32::from_rgb(0xf6, 0xec, 0xe4)),
                    );
                }
                ui.add(egui::Slider::new(&mut task.estimate, 1..=8).text("sessions"));
                ui.horizontal(|ui| {
                    let save = ui
                        .button(RichText::new("Save").color(Color32::WHITE))
                        .clicked();
                    close = (save && list.save(task.clone()))
                        || ui
                            .button(RichText::new("Cancel").color(Color32::WHITE))
                            .clicked();
                });
            });
    } else if ui
        .add_sized(
            [ui.available_width(), 62.0],
            egui::Button::new(RichText::new("+ Add task").color(Color32::WHITE))
                .fill(Color32::from_white_alpha(16))
                .corner_radius(20),
        )
        .clicked()
    {
        *draft = Some(Task {
            estimate: 1,
            ..Task::default()
        });
    }
    if close || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        *draft = None;
    }
    if list.items.iter().any(|t| t.done) {
        let id = egui::Id::unique("confirm-clear");
        let asking = ui.data(|d| d.get_temp::<bool>(id).unwrap_or(false));
        let label = if asking {
            "Clear completed tasks? Click again"
        } else {
            "Clear completed"
        };
        if ui
            .button(RichText::new(label).color(Color32::WHITE))
            .clicked()
        {
            if asking {
                list.clear_completed();
            }
            ui.data_mut(|d| d.insert_temp(id, !asking));
        }
    }
    before != *list
}
