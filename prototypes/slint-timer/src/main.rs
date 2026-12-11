use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, WindowAdapter};
use slint::{PhysicalSize, PlatformError, Rgb8Pixel, SharedPixelBuffer};
use std::rc::Rc;

slint::include_modules!();

struct Headless(Rc<MinimalSoftwareWindow>);
impl Platform for Headless {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, PlatformError> {
        Ok(self.0.clone())
    }
}

fn shot(name: &str, w: u32, h: u32, f: impl Fn(&MainWindow)) {
    let win = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(Headless(win.clone()))).ok();
    let ui = MainWindow::new().expect("window");
    f(&ui);
    win.set_size(PhysicalSize::new(w, h));
    ui.show().expect("show");
    let mut buf = SharedPixelBuffer::<Rgb8Pixel>::new(w, h);
    win.draw_if_needed(|r| {
        r.render(buf.make_mut_slice(), w as usize);
    });
    image::save_buffer(name, buf.as_bytes(), w, h, image::ColorType::Rgb8).expect("png");
}

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    let variant = std::env::args().nth(2).unwrap_or_else(|| "light".into());
    let (w, h) = (640, 760);
    shot(&format!("{out}/slint-{variant}.png"), w, h, |u| match variant.as_str() {
        "dark" => u.set_dark(true),
        "dim" => { u.set_dim(true); u.set_running(true); u.set_clock("24:12".into()); }
        _ => {}
    });
}
