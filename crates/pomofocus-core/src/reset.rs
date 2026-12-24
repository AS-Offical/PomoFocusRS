//! "Restore defaults": erase everything the user has saved.

use crate::{tasks::TaskList, Settings, TimerState};

/// Confirmation text, as in the reference.
pub const CONFIRM: &str = "Reset all settings and erase tasks, projects, templates, wallpaper, \
profile picture, and report history?";

/// Fresh state for a full reset. Custom ringtones are not built yet. When they are, the reset
/// must delete them too (quirk Q4).
pub fn fresh() -> (Settings, TimerState, TaskList) {
    let settings = Settings::default();
    let timer = TimerState::new(&settings);
    (settings, timer, TaskList::default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fresh_state_is_empty_and_default() {
        let (settings, timer, tasks) = fresh();
        assert_eq!(settings, Settings::default());
        assert!(!timer.is_running());
        assert!(timer.records.is_empty());
        assert!(tasks.items.is_empty());
    }
}
