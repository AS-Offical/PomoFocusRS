//! Page background, header and tasks area. The header and task controls are
//! drawn to match the original. Some header buttons do nothing yet.

use super::{font, text};
use eframe::egui::{
    epaint::Mesh, pos2, vec2, Color32, Pos2, Rect, Shape, Stroke, StrokeKind, TextureHandle, Ui,
};

const FILL: Color32 = Color32::from_rgba_premultiplied(31, 31, 31, 31);
const LINE: Color32 = Color32::from_rgba_premultiplied(56, 56, 56, 56);

/// Radial highlight centred at 50% / 7% of the window.
pub fn background(ui: &Ui, page: Color32) {
    let screen = ui.ctx().content_rect();
    let centre = pos2(screen.center().x, screen.top() + screen.height() * 0.07);
    let mut mesh = Mesh::default();
    mesh.colored_vertex(centre, page.lerp_to_gamma(Color32::WHITE, 0.16));
    for i in 0..=48u32 {
        let a = std::f32::consts::TAU * i as f32 / 48.0;
        mesh.colored_vertex(
            centre + screen.height() * 0.55 * vec2(a.cos(), a.sin()),
            page,
        );
        if i > 0 {
            mesh.add_triangle(0, i, i + 1);
        }
    }
    ui.painter().add(Shape::mesh(mesh));
}

/// The user's picture, cropped to cover the window, under a dark veil.
pub fn wallpaper(ui: &Ui, texture: &TextureHandle, dim: bool) {
    let screen = ui.ctx().content_rect();
    let size = texture.resolution_vec2();
    let scale = (screen.width() / size.x).max(screen.height() / size.y);
    let shown = screen.size() / (size * scale);
    let uv = Rect::from_center_size(pos2(0.5, 0.5), shown);
    ui.painter().image(texture.id(), screen, uv, Color32::WHITE);
    let veil = if dim {
        Color32::from_rgba_unmultiplied(0x21, 0x1d, 0x1a, 0x88)
    } else {
        Color32::from_rgba_unmultiplied(0x27, 0x1b, 0x18, 0xaa)
    };
    ui.painter().rect_filled(screen, 0.0, veil);
}

/// Own line drawings, so no third-party icon licence is involved.
pub fn icon(ui: &Ui, c: Pos2, name: &str, color: Color32) {
    let strokes: &[&[(f32, f32)]] = match name {
        "reset" => &[
            &[
                (-5., -4.),
                (0., -7.),
                (6., -3.),
                (6., 4.),
                (0., 7.),
                (-6., 4.),
                (-6., 0.),
            ],
            &[(-6., -8.), (-5., -3.), (0., -3.)],
        ],
        "skip" => &[
            &[(-5., -6.), (4., 0.), (-5., 6.), (-5., -6.)],
            &[(6., -6.), (6., 6.)],
        ],
        "report" => &[
            &[(-7., -7.), (-7., 7.), (7., 7.)],
            &[(-3., 3.), (-3., -1.)],
            &[(1., 3.), (1., -6.)],
            &[(5., 3.), (5., -3.)],
        ],
        "settings" => &[
            &[(-7., -5.), (7., -5.)],
            &[(-7., 0.), (7., 0.)],
            &[(-7., 5.), (7., 5.)],
            &[(2., -7.), (2., -3.)],
            &[(-3., -2.), (-3., 2.)],
            &[(3., 3.), (3., 7.)],
        ],
        "image" => &[
            &[(-7., -7.), (7., -7.), (7., 7.), (-7., 7.), (-7., -7.)],
            &[(-5., 7.), (2., 0.), (7., 5.)],
        ],
        "sound" => &[
            &[
                (-8., -3.),
                (-4., -3.),
                (0., -7.),
                (0., 7.),
                (-4., 3.),
                (-8., 3.),
                (-8., -3.),
            ],
            &[(4., -3.), (5., 0.), (4., 3.)],
        ],
        "mute" => &[
            &[
                (-8., -3.),
                (-4., -3.),
                (0., -7.),
                (0., 7.),
                (-4., 3.),
                (-8., 3.),
                (-8., -3.),
            ],
            &[(3., -3.), (8., 3.)],
            &[(8., -3.), (3., 3.)],
        ],
        "grid" => &[
            &[(-7., -7.), (-2., -7.), (-2., -2.), (-7., -2.), (-7., -7.)],
            &[(2., -7.), (7., -7.), (7., -2.), (2., -2.), (2., -7.)],
            &[(-7., 2.), (-2., 2.), (-2., 7.), (-7., 7.), (-7., 2.)],
            &[(2., 2.), (7., 2.), (7., 7.), (2., 7.), (2., 2.)],
        ],
        "templates" => &[
            &[(-7., -7.), (7., -7.), (7., -2.), (-7., -2.), (-7., -7.)],
            &[(-7., 2.), (-2., 2.), (-2., 7.), (-7., 7.), (-7., 2.)],
            &[(2., 2.), (7., 2.), (7., 7.), (2., 7.), (2., 2.)],
        ],
        "sort" => &[
            &[(-4., 7.), (-4., -7.), (-7., -4.)],
            &[(4., -7.), (4., 7.), (7., 4.)],
        ],
        "more" => &[
            &[(-6., 0.), (-4., 0.)],
            &[(-1., 0.), (1., 0.)],
            &[(4., 0.), (6., 0.)],
        ],
        _ => &[],
    };
    for line in strokes {
        let points = line.iter().map(|&(x, y)| c + vec2(x, y)).collect();
        ui.painter()
            .add(Shape::line(points, Stroke::new(1.6, color)));
    }
}

/// The ring around a header or toolbar button that has keyboard focus.
fn focus_ring(ui: &Ui, r: Rect, response: &eframe::egui::Response) {
    if response.has_focus() {
        let stroke = Stroke::new(2.0, Color32::WHITE);
        ui.painter()
            .rect_stroke(r.expand(3.0), 23.0, stroke, StrokeKind::Outside);
    }
}

fn pill(ui: &Ui, c: Pos2, width: f32) {
    let r = Rect::from_center_size(c, vec2(width, 40.0));
    ui.painter()
        .rect(r, 20.0, FILL, Stroke::new(1.0, LINE), StrokeKind::Inside);
}

#[derive(Default)]
pub struct HeaderClicks {
    pub settings: bool,
    pub report: bool,
    pub sound: bool,
    pub wallpaper: bool,
    pub avatar: bool,
}

pub fn header(
    ui: &mut Ui,
    mid: f32,
    y: f32,
    width: f32,
    sound_on: bool,
    picture: Option<&TextureHandle>,
) -> HeaderClicks {
    let half = (width - 20.0).min(600.0) / 2.0;
    let (left, right) = (mid - half, mid + half);
    ui.painter().circle_filled(
        pos2(left + 11.0, y),
        12.0,
        Color32::from_rgb(0xff, 0xd9, 0xcc),
    );
    // The leaf on top.
    let leaf = Rect::from_center_size(pos2(left + 12.5, y - 11.5), vec2(9.0, 6.0));
    ui.painter()
        .rect_filled(leaf, 3.0, Color32::from_rgb(0x9b, 0xc5, 0x9f));
    text(
        ui,
        pos2(left + 84.0, y + 1.0),
        "pomofocus",
        font("brand", 21.0),
        Color32::WHITE,
        -0.5,
    );
    let wide = width >= 600.0;
    let mut clicks = HeaderClicks::default();
    // Listed left to right, which is also the Tab order.
    // Q5: no hard-coded initial in the avatar circle.
    let buttons = [
        ("report", "Report", 100.0),
        ("settings", "Settings", 110.0),
        ("image", "", 40.0),
        ("avatar", "", 40.0),
        ("sound", "", 40.0),
    ]
    .map(|(name, label, w)| (name, label, if wide { w } else { 40.0 }));
    let total: f32 = buttons.iter().map(|b| b.2 + 8.0).sum::<f32>() - 8.0;
    let mut x = right - total;
    for (name, label, w) in buttons {
        let c = pos2(x + w / 2.0, y);
        pill(ui, c, w);
        let title = match name {
            "settings" => Some("Settings"),
            "report" => Some("Report"),
            "sound" if sound_on => Some("Mute all sounds"),
            "sound" => Some("Unmute sounds"),
            "image" => Some("Choose a wallpaper"),
            "avatar" => Some("Choose a profile picture"),
            _ => None,
        };
        if let Some(title) = title {
            let r = Rect::from_center_size(c, vec2(w, 40.0));
            let hit = ui.interact(r, ui.scope_id().with(name), eframe::egui::Sense::click());
            hit.widget_info(|| {
                eframe::egui::WidgetInfo::labeled(eframe::egui::Role::Button, true, title)
            });
            focus_ring(ui, r, &hit);
            match name {
                "settings" => clicks.settings = hit.clicked(),
                "report" => clicks.report = hit.clicked(),
                "image" => clicks.wallpaper = hit.clicked(),
                "avatar" => clicks.avatar = hit.clicked(),
                _ => clicks.sound = hit.clicked(),
            }
        }
        if name == "avatar" {
            ui.painter()
                .circle_filled(c, 19.0, Color32::from_rgb(0xf6, 0xec, 0xe4));
            if let Some(texture) = picture {
                eframe::egui::Image::new(texture)
                    .corner_radius(19)
                    .paint_at(ui, Rect::from_center_size(c, vec2(38.0, 38.0)));
            }
        } else if w > 40.0 {
            icon(ui, c - vec2(w / 2.0 - 24.0, 0.0), name, Color32::WHITE);
            text(
                ui,
                c + vec2(12.0, 0.0),
                label,
                font("ui", 13.0),
                Color32::WHITE,
                0.0,
            );
        } else {
            let shown = if name == "sound" && !sound_on {
                "mute"
            } else {
                name
            };
            icon(ui, c, shown, Color32::WHITE);
        }
        x += w + 8.0;
    }
    clicks
}

/// Toolbar button that was clicked, if any.
pub fn tasks(ui: &Ui, mid: f32, y: f32, width: f32) -> Option<&'static str> {
    let mut clicked = None;
    let half = (width - 20.0).min(520.0) / 2.0;
    text(
        ui,
        pos2(mid - half + 30.0, y),
        "Tasks",
        font("brand", 24.0),
        Color32::WHITE,
        0.0,
    );
    for (i, name) in ["grid", "notion", "templates", "sort", "more"]
        .into_iter()
        .enumerate()
    {
        let c = pos2(mid + half - 214.0 + 48.0 * i as f32, y);
        pill(ui, c, 40.0);
        let title = match name {
            "more" => Some("Clear completed tasks"),
            "sort" => Some("Sort tasks"),
            "templates" => Some("Task templates"),
            "grid" => Some("Projects"),
            "notion" => Some("Import from Notion"),
            _ => None,
        };
        if let Some(title) = title {
            let r = Rect::from_center_size(c, vec2(40.0, 40.0));
            let hit = ui
                .interact(r, ui.scope_id().with(name), eframe::egui::Sense::click())
                .on_hover_text(title);
            hit.widget_info(|| {
                eframe::egui::WidgetInfo::labeled(eframe::egui::Role::Button, true, title)
            });
            focus_ring(ui, r, &hit);
            if hit.clicked() {
                clicked = Some(name);
            }
        }
        if name == "notion" {
            notion_logo(ui, c);
        } else {
            icon(ui, c, name, Color32::WHITE);
        }
    }
    clicked
}

/// The Notion logo, decoded once and kept as a texture. Notion owns the mark; it
/// is shown only on the button that imports from Notion.
fn notion_logo(ui: &eframe::egui::Ui, centre: eframe::egui::Pos2) {
    use eframe::egui::{Id, TextureHandle, TextureOptions};
    let id = Id::unique("notion-logo");
    let cached: Option<TextureHandle> = ui.data(|d| d.get_temp(id));
    let texture = cached.or_else(|| {
        let bytes = include_bytes!("../../../assets/icons/notion.png");
        let pixels = image::load_from_memory(bytes).ok()?.to_rgba8();
        let size = [pixels.width() as usize, pixels.height() as usize];
        let picture = eframe::egui::ColorImage::from_rgba_unmultiplied(size, &pixels);
        let options = TextureOptions::LINEAR;
        let texture = ui.ctx().load_texture("notion", picture, options);
        ui.data_mut(|d| d.insert_temp(id, texture.clone()));
        Some(texture)
    });
    if let Some(texture) = texture {
        let area = Rect::from_center_size(centre, vec2(22.0, 22.0));
        let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        ui.painter()
            .image(texture.id(), area, whole, Color32::WHITE);
    }
}
