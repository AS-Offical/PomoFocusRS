//! Rules for the user's own ringtones. The files are stored by the app crate.

use serde::{Deserialize, Serialize};

/// What the file dialog offers.
pub const EXTENSIONS: [&str; 4] = ["mp3", "wav", "ogg", "m4a"];

pub const MAX_BYTES: u64 = 3 * 1024 * 1024;
pub const MAX_SECONDS: f64 = 60.0;
pub const NAME_MAX: usize = 40;

pub const WRONG_TYPE: &str = "Choose an audio file (mp3, wav, ogg or m4a).";
pub const TOO_BIG: &str = "That file is over 3 MB. Try a shorter clip.";
pub const UNDECODABLE: &str = "That file could not be decoded as audio.";
pub const TOO_LONG: &str = "Ringtones can be up to 60 seconds.";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Custom {
    /// Also the file name in the ringtone folder.
    pub id: String,
    pub name: String,
}

/// Accepts only ids made by [`new_id`], so a stored id can never point outside the folder.
pub fn valid_id(id: &str) -> bool {
    id.strip_prefix("custom-")
        .and_then(|rest| rest.split_once('.'))
        .is_some_and(|(stamp, ext)| {
            !stamp.is_empty()
                && stamp.bytes().all(|b| b.is_ascii_digit())
                && matches!(ext, "mp3" | "wav" | "ogg" | "m4a")
        })
}

/// `None` when the extension is not supported.
pub fn new_id(now_ms: i64, extension: &str) -> Option<String> {
    let id = format!("custom-{now_ms}.{}", extension.to_ascii_lowercase());
    valid_id(&id).then_some(id)
}

/// The file name without its extension, at most [`NAME_MAX`] characters.
pub fn name_from_stem(stem: &str) -> String {
    stem.chars().take(NAME_MAX).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_cannot_leave_the_folder() {
        assert_eq!(new_id(5, "MP3").as_deref(), Some("custom-5.mp3"));
        assert_eq!(new_id(5, "flac"), None);
        for bad in [
            "../x.mp3",
            "custom-../1.mp3",
            "custom-1.exe",
            "custom-1.mp3/..",
            "custom-.wav",
            "alarm-boom",
        ] {
            assert!(!valid_id(bad), "{bad}");
        }
    }

    #[test]
    fn every_offered_extension_is_accepted() {
        for ext in EXTENSIONS {
            assert!(new_id(1, ext).is_some(), "{ext}");
        }
    }

    #[test]
    fn names_are_cut_by_characters() {
        assert_eq!(name_from_stem(&"é".repeat(50)).chars().count(), NAME_MAX);
    }
}
