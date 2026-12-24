//! Task rows and the inline editor.

use eframe::egui::{self, Color32, RichText, Ui};
use pomofocus_core::tasks::{valid_due, Task, TaskList};

/// State of the task area that is not saved.
#[derive(Default)]
pub struct View {
    pub draft: Option<Task>,
    pub projects_open: bool,
    pub templates_open: bool,
    new_project: String,
    toast: Option<(String, f64)>,
}

impl View {
    pub fn toast(&mut self, ctx: &egui::Context, message: impl Into<String>) {
        self.toast = Some((message.into(), ctx.input(|i| i.time) + 2.2));
    }

    fn show_toast(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        self.toast.take_if(|t| t.1 <= now);
        if let Some((message, _)) = &self.toast {
            egui::Area::new(egui::Id::unique("toast"))
                .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -20.0])
                .show(ctx, |ui| {
                    egui::Frame::popup(ui.style()).show(ui, |ui| ui.label(message));
                });
        }
    }
}

const INK: Color32 = Color32::from_rgb(0x3b, 0x2f, 0x2a);

/// Returns true when the list changed.
pub fn show(ui: &mut Ui, list: &mut TaskList, view: &mut View, check_to_bottom: bool) -> bool {
    let before = list.clone();
    let mut notice: Option<String> = None;
    panels(ui, list, view, &mut notice);
    let draft = &mut view.draft;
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
                        notice = Some(if t.done {
                            "Task reopened".into()
                        } else {
                            "Task complete. Nicely done.".into()
                        });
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
                        notice = Some(format!("Now focusing on “{}”", t.title));
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Delete").clicked() {
                            list.delete(t.id);
                        }
                        if ui.button("Edit").clicked() {
                            *draft = Some(t.clone());
                        }
                        let shown = if t.done { t.estimate } else { t.pomos };
                        let count = t.estimate.min(8);
                        ui.label(format!("{shown}/{}", t.estimate));
                        let size = egui::vec2(9.0 * count as f32, 9.0);
                        let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
                        for i in 0..count {
                            let centre = rect.left_center() + egui::vec2(9.0 * i as f32 + 4.5, 0.0);
                            if i < shown {
                                ui.painter().circle_filled(centre, 3.0, INK);
                            } else {
                                ui.painter().circle_stroke(centre, 3.0, (1.0, INK));
                            }
                        }
                    });
                });
                // Q3: tag and due date are visible in the list.
                if let Some(details) = t.details() {
                    ui.small(details);
                }
                for extra in [&t.project, &t.note] {
                    if !extra.is_empty() {
                        ui.small(extra);
                    }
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
                    (&mut task.note, "Notes: a small next step"),
                ] {
                    ui.add(
                        egui::TextEdit::singleline(value)
                            .hint_text(hint)
                            .desired_width(f32::INFINITY)
                            .background_color(Color32::from_rgb(0xf6, 0xec, 0xe4)),
                    );
                }
                let chosen = if task.project.is_empty() {
                    "No project"
                } else {
                    &task.project
                };
                egui::ComboBox::from_id_salt("project")
                    .selected_text(chosen.to_owned())
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut task.project, String::new(), "No project");
                        for name in &list.projects {
                            ui.selectable_value(&mut task.project, name.clone(), name);
                        }
                    });
                ui.add(egui::Slider::new(&mut task.estimate, 1..=8).text("sessions"));
                let date_ok = valid_due(task.due.trim());
                if !date_ok {
                    ui.label("Write the date as YYYY-MM-DD.");
                }
                ui.horizontal(|ui| {
                    let save = ui
                        .add_enabled(
                            date_ok,
                            egui::Button::new(RichText::new("Save").color(Color32::WHITE)),
                        )
                        .clicked();
                    if ui
                        .button(RichText::new("Save template").color(Color32::WHITE))
                        .clicked()
                    {
                        notice = Some(if list.save_template(task) {
                            "Template saved".into()
                        } else {
                            "Add a task name first".into()
                        });
                    }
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
    if let Some(message) = notice {
        view.toast(ui.ctx(), message);
    }
    view.show_toast(ui.ctx());
    before != *list
}

/// The Projects and Templates panels.
fn panels(ui: &mut Ui, list: &mut TaskList, view: &mut View, notice: &mut Option<String>) {
    if view.projects_open {
        egui::Window::new("Projects")
            .open(&mut view.projects_open)
            .collapsible(false)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut view.new_project).hint_text("e.g. Thesis"),
                    );
                    if ui.button("Add").clicked() && list.add_project(&view.new_project) {
                        view.new_project.clear();
                    }
                });
                if list.projects.is_empty() {
                    ui.label("No projects yet.");
                }
                for name in list.projects.clone() {
                    ui.horizontal(|ui| {
                        ui.label(&name);
                        if ui.button("Remove").clicked() {
                            list.remove_project(&name);
                        }
                    });
                }
            });
    }
    if view.templates_open {
        egui::Window::new("Task templates")
            .open(&mut view.templates_open)
            .collapsible(false)
            .show(ui.ctx(), |ui| {
                if list.templates.is_empty() {
                    ui.label("No templates saved. Save one from the task editor.");
                }
                for (i, template) in list.templates.clone().into_iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.label(format!("{} ({})", template.title, template.estimate));
                        if ui.button("Add").clicked() && list.use_template(i) {
                            *notice = Some("Task added".into());
                        }
                    });
                }
            });
    }
    if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        (view.projects_open, view.templates_open) = (false, false);
    }
}
