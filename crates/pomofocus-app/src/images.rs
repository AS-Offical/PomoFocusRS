//! The wallpaper and profile picture, stored as resized JPEG files next to the state.

use eframe::egui::{ColorImage, Context, TextureHandle, TextureOptions};
use std::{fs, path::Path};

pub const WALLPAPER: (&str, u32) = ("wallpaper.jpg", 1800);
pub const AVATAR: (&str, u32) = ("avatar.jpg", 400);

/// Shrinks the picture so that neither side is above the limit, then saves it.
pub fn import(source: &Path, target: &Path, limit: u32) -> Result<(), image::ImageError> {
    let mut picture = image::open(source)?;
    if picture.width() > limit || picture.height() > limit {
        picture = picture.thumbnail(limit, limit);
    }
    if let Some(folder) = target.parent() {
        fs::create_dir_all(folder)?;
    }
    picture.to_rgb8().save(target)
}

pub fn load(ctx: &Context, slot: (&str, u32)) -> Option<TextureHandle> {
    let picture = image::open(crate::store::file(slot.0)?).ok()?.to_rgb8();
    let size = [picture.width() as usize, picture.height() as usize];
    let pixels = ColorImage::from_rgb(size, picture.as_raw());
    Some(ctx.load_texture(slot.0, pixels, TextureOptions::LINEAR))
}

/// Asks for a picture and stores it. `None` when the user cancels.
pub fn choose(slot: (&str, u32)) -> Option<Result<(), String>> {
    let source = rfd::FileDialog::new()
        .add_filter("Pictures", &["png", "jpg", "jpeg"])
        .pick_file()?;
    let Some(target) = crate::store::file(slot.0) else {
        return Some(Err("No data folder.".into()));
    };
    Some(import(&source, &target, slot.1).map_err(|e| format!("Could not use that picture: {e}")))
}

pub fn remove(slot: (&str, u32)) {
    if let Some(path) = crate::store::file(slot.0) {
        // A file that is already gone is fine.
        let _ = fs::remove_file(path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn large_pictures_are_shrunk() {
        let folder = std::env::temp_dir().join(format!("pomofocus-img-{}", std::process::id()));
        let (source, target) = (folder.join("in.png"), folder.join("out.jpg"));
        assert!(fs::create_dir_all(&folder).is_ok());
        assert!(image::RgbImage::new(1000, 500).save(&source).is_ok());
        assert!(import(&source, &target, 400).is_ok());
        assert_eq!(image::image_dimensions(&target).ok(), Some((400, 200)));
        let _ = fs::remove_dir_all(folder);
    }
}
