//! Only one copy runs at a time. A second launch leaves a note for the first and exits.
//! This uses files, so no network socket is opened.

use std::{
    fs::{self, File, OpenOptions, TryLockError},
    path::Path,
};

const LOCK: &str = "instance.lock";
const WAKE: &str = "instance.wake";

/// Returns `false` when another copy already holds the lock. If locking is not possible at all,
/// the app starts anyway and keeps no lock.
pub fn acquire(folder: &Path) -> (bool, Option<File>) {
    let file = fs::create_dir_all(folder).and_then(|()| {
        OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .open(folder.join(LOCK))
    });
    let Ok(file) = file else { return (true, None) };
    match file.try_lock() {
        Ok(()) => {
            let _ = fs::remove_file(folder.join(WAKE));
            (true, Some(file))
        }
        Err(TryLockError::WouldBlock) => {
            // Best effort: without the note the first window just stays where it is.
            let _ = fs::write(folder.join(WAKE), b"");
            (false, None)
        }
        Err(TryLockError::Error(_)) => (true, None),
    }
}

/// True once after another launch asked for the window.
pub fn woken(folder: &Path) -> bool {
    fs::remove_file(folder.join(WAKE)).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn second_launch_wakes_the_first() {
        let folder = std::env::temp_dir().join(format!("pomofocus-lock-{}", std::process::id()));
        let (first, lock) = acquire(&folder);
        assert!(first && lock.is_some() && !woken(&folder));
        assert!(!acquire(&folder).0);
        assert!(woken(&folder));
        assert!(!woken(&folder));
        drop(lock);
        let _ = fs::remove_dir_all(folder);
    }
}
