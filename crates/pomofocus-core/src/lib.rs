//! Pure logic for PomoFocus. No UI, no OS, no I/O dependencies.
#![forbid(unsafe_code)]
#![cfg_attr(test, allow(clippy::expect_used, clippy::unwrap_used))]

pub mod calendar;
pub mod lossy;
pub mod m4a;
pub mod notion;
pub mod report;
pub mod reset;
pub mod ringtone;
pub mod settings;
pub mod sound;
pub mod tasks;
pub mod theme;
pub mod timer;

pub use settings::{Appearance, Settings};
pub use timer::{Mode, Outcome, Record, TimerState, STALE_ALARM_MS};

/// Human-readable application name.
pub const APP_NAME: &str = "PomoFocus";

/// Reverse-DNS application id (Windows AppUserModelID, macOS bundle id, Linux app-id base).
pub const APP_ID: &str = "io.github.as-offical.pomofocus";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_constants_are_stable() {
        assert_eq!(APP_NAME, "PomoFocus");
        assert_eq!(APP_ID, "io.github.as-offical.pomofocus");
    }
}
