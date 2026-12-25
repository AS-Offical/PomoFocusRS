//! Task rows and the inline editor.

use crate::kit;
use eframe::egui::{self, Color32, RichText, Ui};
use pomofocus_core::{
    calendar::{self, Date, Month},
    tasks::{valid_due, Task, TaskList},
};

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

/// A button that opens a month calendar and writes the chosen day into `due`.
fn due_picker(ui: &mut Ui, due: &mut String, today: Option<Date>) {
    let button = ui.button("Calendar");
    let shown = egui::Id::unique("calendar-month");
    if button.clicked() {
        let start = Date::parse(due.trim()).or(today);
        ui.data_mut(|d| d.insert_temp(shown, start.map(Date::month)));
    }
    egui::Popup::menu(&button)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            let Some(mut month) = ui.data(|d| d.get_temp::<Option<Month>>(shown).flatten()) else {
                return;
            };
            ui.set_width(7.0 * 32.0 + 6.0 * ui.spacing().item_spacing.x);
            ui.horizontal(|ui| {
                if named(ui.button("<"), "Previous month").clicked() {
                    month = month.previous();
                }
                ui.label(month.title());
                if named(ui.button(">"), "Next month").clicked() {
                    month = month.next();
                }
            });
            let chosen = Date::parse(due.trim());
            egui::Grid::new("calendar")
                .min_col_width(32.0)
                .show(ui, |ui| {
                    for name in calendar::WEEKDAYS {
                        ui.label(name);
                    }
                    ui.end_row();
                    let lead = month.lead();
                    for cell in 0..lead + month.days() {
                        if cell < lead {
                            ui.label("");
                        } else {
                            let date = month.date(cell - lead + 1);
                            let mut label = RichText::new(date.day.to_string());
                            if Some(date) == today {
                                label = label.strong().underline();
                            }
                            let day = egui::Button::selectable(chosen == Some(date), label)
                                .min_size(egui::vec2(32.0, 28.0));
                            if named(ui.add(day), &date.iso()).clicked() {
                                *due = date.iso();
                                ui.close();
                            }
                        }
                        if cell % 7 == 6 {
                            ui.end_row();
                        }
                    }
                });
            if ui.button("No due date").clicked() {
                due.clear();
                ui.close();
            }
            ui.data_mut(|d| d.insert_temp(shown, Some(month)));
        });
}

/// Gives a button whose text says little a full name for screen readers.
fn named(response: egui::Response, name: &str) -> egui::Response {
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
    response
}

/// Returns true when the list changed.
pub fn show(
    ui: &mut Ui,
    list: &mut TaskList,
    view: &mut View,
    check_to_bottom: bool,
    today: Option<Date>,
) -> bool {
    let before = list.clone();
    // Read before the calendar handles Esc, so one press closes only the calendar.
    let popup_open = egui::Popup::is_any_open(ui.ctx());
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
            ui.visuals().window_fill
        } else {
            ui.visuals().extreme_bg_color
        };
        egui::Frame::new()
            .fill(fill)
            .corner_radius(18)
            .inner_margin(egui::Margin::symmetric(16, 12))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                let ink = ui.visuals().text_color();
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 13.0;
                    let action = if t.done { "Reopen" } else { "Mark complete" };
                    let name = format!("{action}: {}", t.title);
                    if kit::check(ui, t.done, &name).clicked() {
                        list.toggle_done(t.id);
                        notice = Some(if t.done {
                            "Task reopened".into()
                        } else {
                            "Task complete. Nicely done.".into()
                        });
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let edit = format!("Edit task {}", t.title);
                        if kit::more(ui, &edit).clicked() {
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
                                ui.painter().circle_filled(centre, 3.0, ink);
                            } else {
                                ui.painter().circle_stroke(centre, 3.0, (1.0, ink));
                            }
                        }
                        let copy = egui::Layout::top_down(egui::Align::Min);
                        ui.with_layout(copy, |ui| {
                            ui.spacing_mut().item_spacing.y = 4.0;
                            let mut title = RichText::new(&t.title).font(kit::named("ui", 14.5));
                            if t.done {
                                title = title.strikethrough().color(kit::muted(ui));
                            }
                            let title = egui::Label::new(title)
                                .truncate()
                                .sense(egui::Sense::click());
                            if ui.add(title).clicked() {
                                list.active = Some(t.id);
                                notice = Some(format!("Now focusing on “{}”", t.title));
                            }
                            // Q3: tag and due date are visible in the list.
                            let details = t.details().unwrap_or_default();
                            let parts = [&t.project, &t.note, &details];
                            let sub: Vec<&str> = parts
                                .into_iter()
                                .map(String::as_str)
                                .filter(|s| !s.is_empty())
                                .collect();
                            if !sub.is_empty() {
                                let sub = RichText::new(sub.join(" \u{b7} "))
                                    .size(11.5)
                                    .color(kit::muted(ui));
                                ui.add(egui::Label::new(sub).truncate());
                            }
                        });
                    });
                });
            });
    }
    let mut close = false;
    if let Some(task) = draft {
        egui::Frame::new()
            .fill(ui.visuals().window_fill)
            .corner_radius(16)
            .inner_margin(14)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 9.0;
                ui.spacing_mut().button_padding = egui::vec2(14.0, 8.0);
                let field = |ui: &mut Ui, value: &mut String, hint: &str, width: f32| {
                    ui.add(
                        egui::TextEdit::singleline(value)
                            .hint_text(hint)
                            .margin(egui::vec2(11.0, 10.0))
                            .desired_width(width),
                    );
                };
                field(
                    ui,
                    &mut task.title,
                    "What are you working on?",
                    f32::INFINITY,
                );
                field(ui, &mut task.tag, "Tag", f32::INFINITY);
                ui.horizontal(|ui| {
                    let width = ui.available_width() - 130.0;
                    field(ui, &mut task.due, "Due date (YYYY-MM-DD)", width);
                    due_picker(ui, &mut task.due, today);
                });
                field(
                    ui,
                    &mut task.note,
                    "Notes: a small next step",
                    f32::INFINITY,
                );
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
                            egui::Button::new(RichText::new("Save").color(Color32::WHITE))
                                .fill(ui.visuals().selection.stroke.color),
                        )
                        .clicked();
                    if ui.button("Save template").clicked() {
                        notice = Some(if list.save_template(task) {
                            "Template saved".into()
                        } else {
                            "Add a task name first".into()
                        });
                    }
                    close = (save && list.save(task.clone())) || ui.button("Cancel").clicked();
                    let existing = list.items.iter().any(|t| t.id == task.id);
                    if existing && ui.button("Delete").clicked() {
                        list.delete(task.id);
                        close = true;
                    }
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
    if close || (!popup_open && ui.input(|i| i.key_pressed(egui::Key::Escape))) {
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
