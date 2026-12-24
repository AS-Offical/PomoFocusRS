//! User settings with defaults and clamping.

use serde::{Deserialize, Serialize};

use crate::lossy::from_json_lossy;
use crate::{ringtone::Custom, Mode};

pub const FOCUS_MAX: u32 = 180;
pub const SHORT_MAX: u32 = 60;
pub const LONG_MAX: u32 = 90;
pub const INTERVAL_MIN: u32 = 2;
pub const INTERVAL_MAX: u32 = 12;
pub const GOAL_MIN: u32 = 1;
pub const GOAL_MAX: u32 = 24;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Appearance {
    #[default]
    Light,
    Dark,
    Auto,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub appearance: Appearance,
    pub sound_on: bool,
    pub ui_sounds: bool,
    pub volume: f32,
    pub ringtone: String,
    pub custom_ringtones: Vec<Custom>,
    pub focus_mins: u32,
    pub short_mins: u32,
    pub long_mins: u32,
    pub auto_break: bool,
    pub auto_focus: bool,
    pub ticking: bool,
    pub alarm: bool,
    pub notification: bool,
    pub goal: u32,
    pub long_interval: u32,
    pub check_to_bottom: bool,
    pub auto_check: bool,
    pub theme: String,
    pub custom_themes: Vec<crate::theme::Custom>,
    pub hidden_themes: Vec<String>,
    pub dim_when_running: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            appearance: Appearance::Light,
            sound_on: true,
            ui_sounds: true,
            volume: 0.85,
            ringtone: "alarm-acapella".into(),
            custom_ringtones: Vec::new(),
            focus_mins: 25,
            short_mins: 5,
            long_mins: 15,
            auto_break: false,
            auto_focus: false,
            ticking: false,
            alarm: true,
            notification: true,
            goal: 8,
            long_interval: 4,
            check_to_bottom: true,
            auto_check: false,
            theme: "tomato".into(),
            custom_themes: Vec::new(),
            hidden_themes: Vec::new(),
            dim_when_running: false,
        }
    }
}

impl Settings {
    /// Configured length of `mode` in minutes.
    pub fn minutes(&self, mode: Mode) -> u32 {
        match mode {
            Mode::Focus => self.focus_mins,
            Mode::Short => self.short_mins,
            Mode::Long => self.long_mins,
        }
    }

    /// Configured length of `mode` in seconds.
    pub fn seconds(&self, mode: Mode) -> u32 {
        self.minutes(mode) * 60
    }

    /// Clamp every numeric field to its documented range (quirk Q9: the
    /// reference accepted durations above the documented maxima).
    pub fn sanitize(&mut self) {
        let defaults = Settings::default();
        self.focus_mins = self.focus_mins.clamp(1, FOCUS_MAX);
        self.short_mins = self.short_mins.clamp(1, SHORT_MAX);
        self.long_mins = self.long_mins.clamp(1, LONG_MAX);
        self.long_interval = self.long_interval.clamp(INTERVAL_MIN, INTERVAL_MAX);
        self.goal = self.goal.clamp(GOAL_MIN, GOAL_MAX);
        self.volume = if self.volume.is_finite() {
            self.volume.clamp(0.0, 1.0)
        } else {
            defaults.volume
        };
        if self.ringtone.trim().is_empty() {
            self.ringtone = defaults.ringtone;
        }
        self.custom_ringtones
            .retain(|c| crate::ringtone::valid_id(&c.id));
        self.custom_themes
            .retain(|c| crate::theme::parse_hex(&c.color).is_some());
        self.custom_themes.truncate(crate::theme::MAX_CUSTOM);
        if self.theme.trim().is_empty() {
            self.theme = defaults.theme;
        }
    }

    pub fn sanitized(mut self) -> Self {
        self.sanitize();
        self
    }

    /// Load from JSON, tolerating missing, extra and wrongly typed fields.
    pub fn from_json_lossy(json: &str) -> Self {
        from_json_lossy::<Settings>(json).sanitized()
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_else(|_| "{}".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_reference() {
        let s = Settings::default();
        assert_eq!((s.focus_mins, s.short_mins, s.long_mins), (25, 5, 15));
        assert_eq!((s.goal, s.long_interval), (8, 4));
        assert!((s.volume - 0.85).abs() < f32::EPSILON);
        assert_eq!(s.ringtone, "alarm-acapella");
        assert_eq!(s.theme, "tomato");
        assert!(s.sound_on && s.ui_sounds && s.alarm && s.notification);
        assert!(s.check_to_bottom);
        assert!(
            !s.auto_break && !s.auto_focus && !s.ticking && !s.auto_check && !s.dim_when_running
        );
        assert_eq!(s.appearance, Appearance::Light);
    }

    /// Q9: durations above the documented maxima are clamped.
    #[test]
    fn q9_durations_are_clamped() {
        let s = Settings {
            focus_mins: 999,
            short_mins: 500,
            long_mins: 1000,
            ..Settings::default()
        }
        .sanitized();
        assert_eq!((s.focus_mins, s.short_mins, s.long_mins), (180, 60, 90));
        let s = Settings {
            focus_mins: 0,
            short_mins: 0,
            long_mins: 0,
            ..Settings::default()
        }
        .sanitized();
        assert_eq!((s.focus_mins, s.short_mins, s.long_mins), (1, 1, 1));
    }

    #[test]
    fn interval_goal_and_volume_clamp() {
        let s = Settings {
            long_interval: 1,
            goal: 99,
            volume: 7.0,
            ..Settings::default()
        }
        .sanitized();
        assert_eq!((s.long_interval, s.goal), (2, 24));
        assert!((s.volume - 1.0).abs() < f32::EPSILON);
        let s = Settings {
            long_interval: 50,
            goal: 0,
            volume: f32::NAN,
            ..Settings::default()
        }
        .sanitized();
        assert_eq!((s.long_interval, s.goal), (12, 1));
        assert!((s.volume - 0.85).abs() < f32::EPSILON);
    }

    #[test]
    fn missing_fields_get_defaults() {
        let s = Settings::from_json_lossy(r#"{"focus_mins": 30}"#);
        assert_eq!(s.focus_mins, 30);
        assert_eq!(s.short_mins, 5);
        assert_eq!(s.theme, "tomato");
    }

    #[test]
    fn wrong_typed_field_only_loses_itself() {
        let s = Settings::from_json_lossy(r#"{"focus_mins": "lots", "short_mins": 7, "alarm": 3}"#);
        assert_eq!(s.focus_mins, 25);
        assert_eq!(s.short_mins, 7);
        assert!(s.alarm);
    }

    #[test]
    fn invalid_json_gives_defaults() {
        assert_eq!(Settings::from_json_lossy("not json"), Settings::default());
        assert_eq!(Settings::from_json_lossy("[1,2]"), Settings::default());
        assert_eq!(Settings::from_json_lossy(""), Settings::default());
    }

    #[test]
    fn unknown_fields_are_ignored_and_loaded_values_are_clamped() {
        let s = Settings::from_json_lossy(r#"{"future_thing": true, "focus_mins": 5000}"#);
        assert_eq!(s.focus_mins, 180);
    }

    #[test]
    fn json_round_trip() {
        let s = Settings {
            focus_mins: 50,
            appearance: Appearance::Dark,
            theme: "c123".into(),
            ..Settings::default()
        };
        assert_eq!(Settings::from_json_lossy(&s.to_json()), s);
    }
}
