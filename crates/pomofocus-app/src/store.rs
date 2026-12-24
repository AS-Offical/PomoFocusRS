//! Saves settings and timer state as JSON in the per-user data folder.

use pomofocus_core::{
    lossy::from_json_lossy,
    ringtone::{self, Custom},
    tasks::TaskList,
    Settings, TimerState,
};
use std::{env, fs, io, path::Path, path::PathBuf};

fn dir() -> Option<PathBuf> {
    let var = |k| env::var_os(k).map(PathBuf::from);
    let base = if cfg!(windows) {
        var("APPDATA")
    } else if cfg!(target_os = "macos") {
        var("HOME").map(|h| h.join("Library/Application Support"))
    } else {
        var("XDG_DATA_HOME").or_else(|| var("HOME").map(|h| h.join(".local/share")))
    };
    base.map(|b| b.join("pomofocus"))
}

pub fn load() -> (Settings, TimerState, TaskList) {
    let read = |name| dir().and_then(|d| fs::read_to_string(d.join(name)).ok());
    let settings =
        read("settings.json").map_or_else(Settings::default, |s| Settings::from_json_lossy(&s));
    let timer = read("timer.json").map_or_else(
        || TimerState::new(&settings),
        |s| TimerState::from_json_lossy(&s, &settings),
    );
    let tasks = read("tasks.json").map_or_else(TaskList::default, |s| from_json_lossy(&s));
    (settings, timer, tasks)
}

/// Writes to a temporary file first, then renames it over the old one.
pub fn save(settings: &Settings, timer: &TimerState, tasks: &TaskList) -> io::Result<()> {
    let dir = dir().ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))?;
    fs::create_dir_all(&dir)?;
    let tasks = serde_json::to_string(tasks)?;
    for (name, body) in [
        ("tasks.json", tasks),
        ("settings.json", settings.to_json()),
        ("timer.json", timer.to_json()),
    ] {
        let tmp = dir.join(format!("{name}.tmp"));
        fs::write(&tmp, body)?;
        fs::rename(tmp, dir.join(name))?;
    }
    Ok(())
}

pub fn file(name: &str) -> Option<PathBuf> {
    dir().map(|d| d.join(name))
}

fn ringtones() -> Option<PathBuf> {
    dir().map(|d| d.join("ringtones"))
}

pub fn read_ringtone(id: &str) -> Option<Vec<u8>> {
    if !ringtone::valid_id(id) {
        return None;
    }
    fs::read(ringtones()?.join(id)).ok()
}

/// Checks a chosen file and copies it into the data folder.
pub fn add_ringtone(path: &Path, now_ms: i64) -> Result<Custom, &'static str> {
    let id = path
        .extension()
        .and_then(|e| e.to_str())
        .and_then(|e| ringtone::new_id(now_ms, e))
        .ok_or(ringtone::WRONG_TYPE)?;
    let size = fs::metadata(path).map_err(|_| ringtone::UNDECODABLE)?.len();
    if size > ringtone::MAX_BYTES {
        return Err(ringtone::TOO_BIG);
    }
    let data = fs::read(path).map_err(|_| ringtone::UNDECODABLE)?;
    let seconds = crate::audio::seconds(&data).ok_or(ringtone::UNDECODABLE)?;
    if seconds > ringtone::MAX_SECONDS {
        return Err(ringtone::TOO_LONG);
    }
    let save_failed = "The ringtone could not be saved.";
    let folder = ringtones().ok_or(save_failed)?;
    fs::create_dir_all(&folder).map_err(|_| save_failed)?;
    fs::write(folder.join(&id), data).map_err(|_| save_failed)?;
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    Ok(Custom {
        id,
        name: ringtone::name_from_stem(&stem),
    })
}

pub fn remove_ringtone(id: &str) {
    if let (true, Some(folder)) = (ringtone::valid_id(id), ringtones()) {
        // A file that is already gone is fine.
        let _ = fs::remove_file(folder.join(id));
    }
}

pub fn remove_all_ringtones() {
    if let Some(folder) = ringtones() {
        let _ = fs::remove_dir_all(folder);
    }
}
