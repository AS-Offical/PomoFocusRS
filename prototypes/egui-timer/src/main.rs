use eframe::egui::{self, epaint, Color32, FontData, FontDefinitions, FontFamily, FontId, Pos2, Rect, Stroke, Vec2};
use std::sync::Arc;

const SANS: &str = "sans";
const MONO: &str = "mono";
const DISPLAY: &str = "display";

struct App {
    variant: String,
    out: String,
    frame: u32,
}

fn col(h: u32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied((h >> 16) as u8, (h >> 8) as u8, h as u8, a)
}
fn lerp(a: Color32, b: Color32, t: f32) -> Color32 {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()))
}

fn text_spaced(p: &egui::Painter, centre: Pos2, s: &str, font: FontId, color: Color32, spacing: f32) {
    let widths: Vec<f32> = s.chars().map(|c| p.layout_no_wrap(c.to_string(), font.clone(), color).size().x + spacing).collect();
    let total: f32 = widths.iter().sum::<f32>() - spacing;
    let mut x = centre.x - total / 2.0;
    for (c, w) in s.chars().zip(widths) {
        p.text(Pos2::new(x, centre.y), egui::Align2::LEFT_CENTER, c, font.clone(), color);
        x += w;
    }
}

impl eframe::App for App {
    fn ui(&mut self, root: &mut egui::Ui, _f: &mut eframe::Frame) {
        let ctx = root.ctx().clone();
        let dark = self.variant == "dark";
        let dim = self.variant == "dim";
        let (bg0, bg1, bg2) = if dim { (col(0x0c0a09, 255), col(0x0a0807, 255), col(0x080706, 255)) }
            else if dark { (col(0x3b1e1a, 255), col(0x2a1613, 255), col(0x1d0f0d, 255)) }
            else { (col(0xc45e4d, 255), col(0xa84336, 255), col(0x92392f, 255)) };
        let paper = if dim { col(0x181513, 255) } else if dark { col(0x2b2320, 255) } else { col(0xfffbf6, 255) };
        let ink = if dim { col(0xe9dfd8, 255) } else if dark { col(0xf1e6df, 255) } else { col(0x3b2f2a, 255) };
        let soft = if dim { col(0x241f1c, 255) } else if dark { col(0x3a2f2a, 255) } else { col(0xf6ece4, 255) };
        let track = if dim { col(0x302a26, 255) } else if dark { col(0x4a3d37, 255) } else { col(0xeddfd5, 255) };
        let muted = if dim { col(0x8d7e75, 255) } else { col(0xa08c82, 255) };
        let accent = col(0xb84f40, 255);

        egui::CentralPanel::default().frame(egui::Frame::NONE).show(root, |ui| {
            let full = ui.max_rect();
            let p = ui.painter();
            // radial gradient centred at 50% / 7% as a vertex-coloured mesh
            let (n, c) = (64usize, Pos2::new(full.center().x, full.top() + full.height() * 0.07));
            let r = ((full.width() / 2.0).powi(2) + (full.height() * 0.93).powi(2)).sqrt();
            let mut mesh = epaint::Mesh::default();
            for j in 0..=n { for i in 0..=n {
                let pt = Pos2::new(full.left() + full.width() * i as f32 / n as f32, full.top() + full.height() * j as f32 / n as f32);
                let t = (pt - c).length() / r;
                let color = if t < 0.5 { lerp(bg0, bg1, t / 0.5) } else { lerp(bg1, bg2, ((t - 0.5) / 0.5).min(1.0)) };
                mesh.colored_vertex(pt, color);
            }}
            for j in 0..n { for i in 0..n {
                let a = (j * (n + 1) + i) as u32;
                mesh.add_triangle(a, a + 1, a + n as u32 + 1);
                mesh.add_triangle(a + 1, a + n as u32 + 2, a + n as u32 + 1);
            }}
            p.add(mesh);

            let shell_w = full.width().min(640.0);
            let shell_x = full.center().x - shell_w / 2.0;
            // header
            p.circle_filled(Pos2::new(shell_x + 31.0, 42.0), 11.0, col(0xffd9c9, 255));
            p.text(Pos2::new(shell_x + 56.0, 42.0), egui::Align2::LEFT_CENTER, "pomofocus", FontId::new(21.0, FontFamily::Name(DISPLAY.into())), Color32::WHITE);
            for (i, (label, w)) in [("Settings", 82.0), ("Report", 72.0)].iter().enumerate() {
                let right = shell_x + shell_w - 20.0 - if i == 0 { 0.0 } else { 90.0 };
                let rc = Rect::from_min_size(Pos2::new(right - w, 22.0), Vec2::new(*w, 40.0));
                p.rect(rc, 20.0, col(0xffffff, 0x1f), Stroke::new(1.0, col(0xffffff, 0x38)), egui::StrokeKind::Inside);
                p.text(rc.center(), egui::Align2::CENTER_CENTER, label, FontId::new(13.0, FontFamily::Name(SANS.into())), Color32::WHITE);
            }
            // card
            let cw = (full.width() - 40.0).min(490.0);
            let card = Rect::from_min_size(Pos2::new(full.center().x - cw / 2.0, 70.0), Vec2::new(cw, 541.0));
            p.add(egui::Shadow { offset: [0, 30], blur: 70, spread: 0, color: Color32::from_black_alpha(150) }.as_shape(card, 32.0));
            p.rect_filled(card, 32.0, paper);
            // tabs
            let tabs = Rect::from_center_size(Pos2::new(card.center().x, card.top() + 44.5), Vec2::new(320.0, 41.0));
            p.rect_filled(tabs, 99.0, soft);
            let active = Rect::from_min_size(tabs.min + Vec2::new(4.0, 4.0), Vec2::new(98.0, 33.0));
            p.rect_filled(active, 99.0, if dim { col(0xe9dfd8, 255) } else { Color32::WHITE });
            let tf = FontId::new(13.0, FontFamily::Name(SANS.into()));
            p.text(active.center(), egui::Align2::CENTER_CENTER, "Pomodoro", tf.clone(), if dim { col(0x181513, 255) } else { ink });
            p.text(Pos2::new(tabs.center().x + 4.0, tabs.center().y), egui::Align2::CENTER_CENTER, "Short Break", tf.clone(), muted);
            p.text(Pos2::new(tabs.right() - 56.0, tabs.center().y), egui::Align2::CENTER_CENTER, "Long Break", tf, muted);
            // ring
            let ctr = Pos2::new(card.center().x, card.top() + 90.0 + 150.0);
            p.circle_stroke(ctr, 136.0, Stroke::new(5.0, track));
            let prog = 0.35f32;
            let pts: Vec<Pos2> = (0..=120).map(|k| { let a = prog * std::f32::consts::TAU * k as f32 / 120.0 - std::f32::consts::FRAC_PI_2; ctr + Vec2::angled(a) * 136.0 }).collect();
            p.add(epaint::PathShape::line(pts.clone(), Stroke::new(5.0, accent)));
            p.circle_filled(pts[0], 2.5, accent);
            p.circle_filled(*pts.last().unwrap(), 2.5, accent);
            // clock (per-glyph for letter-spacing -3)
            text_spaced(p, Pos2::new(ctr.x, ctr.y - 12.0), if dim { "24:57" } else { "25:00" }, FontId::new(74.0, FontFamily::Name(MONO.into())), ink, -3.0);
            p.text(Pos2::new(ctr.x, ctr.y + 40.0), egui::Align2::CENTER_CENTER, if dim { "Focusing on your work" } else { "Ready when you are" }, FontId::new(12.5, FontFamily::Name(SANS.into())), muted);
            // actions
            let ay = card.top() + 410.0 + 33.0;
            for dx in [-137.0f32, 137.0] { p.circle_filled(Pos2::new(card.center().x + dx, ay), 23.0, soft); }
            let btn = Rect::from_center_size(Pos2::new(card.center().x, ay), Vec2::new(176.0, 56.0));
            p.rect_filled(btn.translate(Vec2::new(0.0, 5.0)), 28.0, if dim { col(0x4a2520, 255) } else { col(0x84382e, 255) });
            p.rect_filled(btn, 28.0, if dim { soft } else { accent });
            text_spaced(p, btn.center(), if dim { "PAUSE" } else { "START" }, FontId::new(14.0, FontFamily::Name(SANS.into())), if dim { ink } else { Color32::WHITE }, 2.24);
            p.text(Pos2::new(card.center().x, card.top() + 497.0 + 8.0), egui::Align2::CENTER_CENTER, "#1  ·  time to focus", FontId::new(12.0, FontFamily::Name(SANS.into())), muted);
        });

        self.frame += 1;
        if self.frame == 4 {
            let path = format!("{}/egui-{}.png", self.out, self.variant);
            ctx.request_screenshot(move |img| {
                let [w, h] = img.size();
                image::save_buffer(&path, img.as_raw(), w as u32, h as u32, image::ColorType::Rgba8).expect("png");
                std::process::exit(0);
            });
        }
        ctx.request_repaint();
    }
}

fn main() -> eframe::Result {
    let out = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    let variant = std::env::args().nth(2).unwrap_or_else(|| "light".into());
    let opts = eframe::NativeOptions { viewport: egui::ViewportBuilder::default().with_inner_size([900.0, 820.0]).with_title("PomoFocus"), ..Default::default() };
    eframe::run_native("PomoFocus", opts, Box::new(move |cc| {
        let mut f = FontDefinitions::default();
        let fonts: [(&str, &str, &[u8]); 3] = [
            (SANS, "dmsans", include_bytes!("../../../assets/fonts/DMSans-SemiBold.ttf")),
            (MONO, "dmmono", include_bytes!("../../../assets/fonts/DMMono-Medium.ttf")),
            (DISPLAY, "fraunces", include_bytes!("../../../assets/fonts/Fraunces-Bold.ttf")),
        ];
        for (fam, name, bytes) in fonts {
            f.font_data.insert(name.into(), Arc::new(FontData::from_static(bytes)));
            f.families.insert(FontFamily::Name(fam.into()), vec![name.into()]);
        }
        cc.egui_ctx.set_fonts(f);
        Ok(Box::new(App { variant, out, frame: 0 }))
    }))
}
