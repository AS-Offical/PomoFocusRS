//! Pieces shared by the dialogs, sized after the original's stylesheet.

use eframe::egui::{
    self, vec2, Color32, FontFamily, FontId, Response, RichText, Sense, Stroke, Ui,
};

pub fn named(name: &str, size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(name.into()))
}

pub fn muted(ui: &Ui) -> Color32 {
    let visuals = ui.visuals();
    let ink = visuals.override_text_color;
    ink.unwrap_or_else(|| visuals.text_color())
        .gamma_multiply(0.7)
}

pub fn accent(ui: &Ui) -> Color32 {
    ui.visuals().selection.stroke.color
}

/// Content width of a dialog, narrower when the window is.
pub fn width(ctx: &egui::Context) -> f32 {
    (ctx.content_rect().width() - 68.0).clamp(260.0, 458.0)
}

pub fn frame(ctx: &egui::Context) -> egui::Frame {
    egui::Frame::popup(&ctx.global_style())
        .inner_margin(26)
        .corner_radius(26)
}

/// Title and round close button. Returns true when the button was used.
pub fn header(ui: &mut Ui, title: &str, close_name: &str) -> bool {
    let mut close = false;
    ui.horizontal(|ui| {
        ui.label(RichText::new(title).font(named("brand", 24.0)));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let x = egui::Button::new(RichText::new("\u{d7}").size(18.0))
                .corner_radius(17)
                .min_size(vec2(34.0, 34.0));
            let x = ui.add(x);
            x.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, close_name));
            close = x.clicked();
        });
    });
    ui.separator();
    close
}

pub fn section(ui: &mut Ui, title: &str) {
    ui.add_space(14.0);
    let text = RichText::new(title.to_uppercase())
        .font(named("bold", 11.0))
        .color(muted(ui));
    ui.label(text);
}

/// A title and hint on the left, a control on the right, a line below.
/// The control is given the title's id so it can take it as its name.
pub fn row(ui: &mut Ui, title: &str, hint: &str, control: impl FnOnce(&mut Ui, egui::Id)) {
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        let text_width = (ui.available_width() - 190.0).clamp(140.0, 260.0);
        let id = ui
            .vertical(|ui| {
                ui.set_width(text_width);
                ui.spacing_mut().item_spacing.y = 2.0;
                let title = ui.label(RichText::new(title).font(named("ui", 13.0)));
                let hint = RichText::new(hint).size(11.0).color(muted(ui));
                ui.label(hint);
                title.id
            })
            .inner;
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            control(ui, id);
        });
    });
    ui.add_space(4.0);
    ui.separator();
}

/// The original's 44 by 26 switch.
pub fn switch(ui: &mut Ui, on: &mut bool, name: &str) -> Response {
    let (rect, mut response) = ui.allocate_exact_size(vec2(44.0, 26.0), Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let selected = *on;
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Switch, true, selected, name));
    let track = if selected {
        accent(ui)
    } else {
        muted(ui).gamma_multiply(0.45)
    };
    ui.painter().rect_filled(rect, 13.0, track);
    let x = if selected { 31.0 } else { 13.0 };
    let knob = egui::pos2(rect.left() + x, rect.center().y);
    ui.painter().circle_filled(knob, 10.0, Color32::WHITE);
    if response.has_focus() {
        let stroke = Stroke::new(2.0, accent(ui));
        ui.painter()
            .rect_stroke(rect.expand(3.0), 16.0, stroke, egui::StrokeKind::Outside);
    }
    response
}

/// The filled button that finishes a dialog.
pub fn primary(ui: &mut Ui, label: &str) -> Response {
    let fill = accent(ui);
    let text = RichText::new(label).color(Color32::WHITE);
    ui.add(
        egui::Button::new(text)
            .fill(fill)
            .min_size(vec2(80.0, 36.0)),
    )
}

/// The round tick box on a task row.
pub fn check(ui: &mut Ui, done: bool, name: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::click());
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, done, name));
    let centre = rect.center();
    let painter = ui.painter();
    if done {
        painter.circle_filled(centre, 11.0, accent(ui));
        let tick = [vec2(-5.0, 0.0), vec2(-1.5, 3.5), vec2(5.0, -3.5)].map(|v| centre + v);
        painter.line(tick.to_vec(), Stroke::new(2.0, Color32::WHITE));
    } else {
        painter.circle_stroke(
            centre,
            10.0,
            Stroke::new(2.0, muted(ui).gamma_multiply(0.6)),
        );
    }
    if response.has_focus() {
        painter.circle_stroke(centre, 14.0, Stroke::new(2.0, accent(ui)));
    }
    response
}

/// A borderless button showing three dots.
pub fn more(ui: &mut Ui, name: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
    if response.hovered() || response.has_focus() {
        let fill = ui.visuals().extreme_bg_color;
        ui.painter().circle_filled(rect.center(), 16.0, fill);
    }
    for x in [-6.0, 0.0, 6.0] {
        let dot = rect.center() + vec2(x, 0.0);
        ui.painter().circle_filled(dot, 1.8, muted(ui));
    }
    response
}
