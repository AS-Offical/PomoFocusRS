//! Timestamp-based timer and session accounting.
//!
//! The timer stores the moment it will end, never a tick count, so it stays
//! correct when the window is hidden, the machine sleeps, or frames are skipped.
//! All times are Unix milliseconds passed in by the caller; this module never
//! reads a clock.

use serde::{Deserialize, Serialize};

use crate::lossy::from_json_lossy;
use crate::settings::{Settings, FOCUS_MAX};

/// A session that ended longer ago than this plays no alarm and sends no
/// notification when it is credited (quirk Q11). Five minutes.
pub const STALE_ALARM_MS: i64 = 5 * 60 * 1000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    #[default]
    Focus,
    Short,
    Long,
}

impl Mode {
    pub const ALL: [Mode; 3] = [Mode::Focus, Mode::Short, Mode::Long];

    /// Stable id, as stored in the history and written to CSV.
    pub fn id(self) -> &'static str {
        match self {
            Mode::Focus => "focus",
            Mode::Short => "short",
            Mode::Long => "long",
        }
    }

    /// Tab label.
    pub fn label(self) -> &'static str {
        match self {
            Mode::Focus => "Pomodoro",
            Mode::Short => "Short Break",
            Mode::Long => "Long Break",
        }
    }
}

/// One finished session, as used by reports.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    /// Local calendar day, `YYYY-MM-DD`.
    pub date: String,
    pub mode: Mode,
    /// Configured length of the mode when it finished.
    pub mins: u32,
    /// Active task title for focus sessions, otherwise empty.
    pub task: String,
}

/// What happened when a session ended or was skipped. The caller applies the
/// side effects (task updates, sound, notification, toast).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    pub finished: Mode,
    pub next: Mode,
    /// True for a completion, false for a skip.
    pub credited: bool,
    /// The active task should get `pomos += 1` (credited focus only).
    pub focus_credited: bool,
    pub play_alarm: bool,
    pub notify: bool,
    /// The next session was started automatically.
    pub auto_started: bool,
    /// The session ended long before it was noticed (app was closed or asleep).
    pub stale: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TimerState {
    pub mode: Mode,
    /// Seconds left while paused or idle. Ignored while running.
    pub remaining_secs: u32,
    /// Unix ms at which the running session ends. `None` when not running.
    pub end_at_ms: Option<i64>,
    /// Credited focus sessions.
    pub completed: u32,
    pub records: Vec<Record>,
    #[serde(skip)]
    last_tick_sound_secs: Option<u32>,
}

impl Default for TimerState {
    fn default() -> Self {
        Self::new(&Settings::default())
    }
}

impl TimerState {
    pub fn new(settings: &Settings) -> Self {
        Self {
            mode: Mode::Focus,
            remaining_secs: settings.seconds(Mode::Focus),
            end_at_ms: None,
            completed: 0,
            records: Vec::new(),
            last_tick_sound_secs: None,
        }
    }

    pub fn is_running(&self) -> bool {
        self.end_at_ms.is_some()
    }

    /// Whole seconds left, rounded up, never negative.
    pub fn remaining(&self, now_ms: i64) -> u32 {
        match self.end_at_ms {
            Some(end) => {
                let ms = (end - now_ms).max(0);
                u32::try_from((ms + 999) / 1000).unwrap_or(u32::MAX)
            }
            None => self.remaining_secs,
        }
    }

    /// Progress 0..=1 for the ring.
    pub fn progress(&self, now_ms: i64, settings: &Settings) -> f32 {
        let total = settings.seconds(self.mode).max(1) as f32;
        (1.0 - self.remaining(now_ms) as f32 / total).clamp(0.0, 1.0)
    }

    pub fn start(&mut self, now_ms: i64, settings: &Settings) {
        if self.is_running() {
            return;
        }
        if self.remaining_secs == 0 {
            self.remaining_secs = settings.seconds(self.mode);
        }
        self.end_at_ms = Some(now_ms + i64::from(self.remaining_secs) * 1000);
        self.last_tick_sound_secs = None;
    }

    pub fn pause(&mut self, now_ms: i64) {
        if self.is_running() {
            self.remaining_secs = self.remaining(now_ms);
            self.end_at_ms = None;
        }
    }

    pub fn toggle(&mut self, now_ms: i64, settings: &Settings) {
        if self.is_running() {
            self.pause(now_ms);
        } else {
            self.start(now_ms, settings);
        }
    }

    /// Stop and restore the full length of the current mode.
    pub fn reset(&mut self, settings: &Settings) {
        self.end_at_ms = None;
        self.remaining_secs = settings.seconds(self.mode);
    }

    /// Tab click: stops the timer and resets to that mode's length.
    pub fn set_mode(&mut self, mode: Mode, settings: &Settings) {
        self.mode = mode;
        self.reset(settings);
    }

    /// Call after settings changed. If the current mode's length changed and the
    /// timer is not running, the display follows immediately.
    pub fn settings_changed(&mut self, old: &Settings, new: &Settings) {
        if !self.is_running() && old.seconds(self.mode) != new.seconds(self.mode) {
            self.remaining_secs = new.seconds(self.mode);
        }
    }

    /// Call on a short interval and when the window becomes visible. Returns an
    /// outcome when the running session has ended.
    pub fn tick(
        &mut self,
        now_ms: i64,
        day: &str,
        active_task: &str,
        settings: &Settings,
    ) -> Option<Outcome> {
        let end = self.end_at_ms?;
        if self.remaining(now_ms) > 0 {
            return None;
        }
        Some(self.advance(true, now_ms, end, day, active_task, settings))
    }

    /// Skip to the next mode. Nothing is recorded or credited, no alarm.
    pub fn skip(&mut self, now_ms: i64, settings: &Settings) -> Outcome {
        self.advance(false, now_ms, now_ms, "", "", settings)
    }

    fn advance(
        &mut self,
        credit: bool,
        now_ms: i64,
        ended_at_ms: i64,
        day: &str,
        active_task: &str,
        settings: &Settings,
    ) -> Outcome {
        let finished = self.mode;
        let stale = credit && now_ms - ended_at_ms > STALE_ALARM_MS;
        if credit {
            self.records.push(Record {
                date: day.to_owned(),
                mode: finished,
                mins: settings.minutes(finished),
                task: if finished == Mode::Focus {
                    active_task.to_owned()
                } else {
                    String::new()
                },
            });
            if finished == Mode::Focus {
                self.completed += 1;
            }
        }
        let next = match finished {
            Mode::Focus
                if credit && self.completed.is_multiple_of(settings.long_interval.max(1)) =>
            {
                Mode::Long
            }
            Mode::Focus => Mode::Short,
            _ => Mode::Focus,
        };
        self.mode = next;
        self.end_at_ms = None;
        self.remaining_secs = settings.seconds(next);
        let auto_started = credit
            && match finished {
                Mode::Focus => settings.auto_break,
                _ => settings.auto_focus,
            };
        if auto_started {
            self.start(now_ms, settings);
        }
        Outcome {
            finished,
            next,
            credited: credit,
            focus_credited: credit && finished == Mode::Focus,
            play_alarm: credit && settings.alarm && !stale,
            notify: credit && settings.notification && !stale,
            auto_started,
            stale,
        }
    }

    /// True once per displayed second while a focus session runs and `ticking`
    /// is on. `last` memory is kept inside the state and not saved.
    pub fn tick_sound_due(&mut self, now_ms: i64, settings: &Settings) -> bool {
        if !settings.ticking || !self.is_running() || self.mode != Mode::Focus {
            return false;
        }
        let secs = self.remaining(now_ms);
        if secs == 0 || self.last_tick_sound_secs == Some(secs) {
            return false;
        }
        self.last_tick_sound_secs = Some(secs);
        true
    }

    /// Clean up loaded data so a damaged file cannot break the timer.
    pub fn sanitize(&mut self, settings: &Settings) {
        let max = FOCUS_MAX * 60;
        self.remaining_secs = self.remaining_secs.min(max);
        if self.remaining_secs == 0 && !self.is_running() {
            self.remaining_secs = settings.seconds(self.mode);
        }
    }

    pub fn from_json_lossy(json: &str, settings: &Settings) -> Self {
        let mut state: TimerState = from_json_lossy(json);
        if state.remaining_secs == TimerState::default().remaining_secs
            && !json.contains("remaining_secs")
        {
            state.remaining_secs = settings.seconds(state.mode);
        }
        state.sanitize(settings);
        state
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_else(|_| "{}".into())
    }

    /// `#N · time to focus`, `#N · a short pause` or `#N · a longer reset`.
    pub fn session_line(&self) -> String {
        let tail = match self.mode {
            Mode::Focus => "time to focus",
            Mode::Short => "a short pause",
            Mode::Long => "a longer reset",
        };
        format!("#{} \u{b7} {}", self.completed + 1, tail)
    }

    /// Line under the clock.
    pub fn meta_line(&self, active_task: &str) -> String {
        if self.is_running() {
            let what = if active_task.trim().is_empty() {
                "your work"
            } else {
                active_task
            };
            format!("Focusing on {what}")
        } else {
            "Ready when you are".into()
        }
    }

    /// `MM:SS \u{2014} Pomodoro | PomoFocus`. The dash here is the app's own window
    /// title format, matching the reference.
    pub fn window_title(&self, now_ms: i64) -> String {
        format!(
            "{} \u{2014} {} | PomoFocus",
            format_clock(self.remaining(now_ms)),
            self.mode.label()
        )
    }
}

/// `MM:SS`, minutes grow past two digits for sessions of 100 minutes or more.
pub fn format_clock(secs: u32) -> String {
    format!("{:02}:{:02}", secs / 60, secs % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: &str = "2026-12-11";

    fn s() -> Settings {
        Settings::default()
    }

    fn running(now: i64) -> (TimerState, Settings) {
        let set = s();
        let mut t = TimerState::new(&set);
        t.start(now, &set);
        (t, set)
    }

    #[test]
    fn starts_idle_with_full_focus_time() {
        let t = TimerState::new(&s());
        assert!(!t.is_running());
        assert_eq!(t.remaining(123), 25 * 60);
        assert_eq!(t.mode, Mode::Focus);
    }

    #[test]
    fn remaining_rounds_up_and_never_goes_negative() {
        let (t, _) = running(0);
        assert_eq!(t.remaining(0), 1500);
        assert_eq!(t.remaining(1), 1500);
        assert_eq!(t.remaining(999), 1500);
        assert_eq!(t.remaining(1000), 1499);
        assert_eq!(t.remaining(1_499_001), 1);
        assert_eq!(t.remaining(1_500_000), 0);
        assert_eq!(t.remaining(9_999_999), 0);
    }

    #[test]
    fn timer_uses_timestamps_not_ticks() {
        let (mut t, set) = running(1_000);
        // No tick call for ten minutes: the time still adds up.
        assert_eq!(t.remaining(1_000 + 600_000), 900);
        assert!(t.tick(1_000 + 600_000, DAY, "", &set).is_none());
    }

    #[test]
    fn pause_keeps_remaining_and_resume_continues() {
        let (mut t, set) = running(0);
        t.pause(10_000);
        assert!(!t.is_running());
        assert_eq!(t.remaining(10_000), 1490);
        assert_eq!(t.remaining(500_000), 1490, "paused time does not move");
        t.start(500_000, &set);
        assert_eq!(t.remaining(500_000), 1490);
        assert_eq!(t.remaining(510_000), 1480);
    }

    #[test]
    fn pause_when_idle_and_double_start_are_harmless() {
        let set = s();
        let mut t = TimerState::new(&set);
        t.pause(5);
        assert_eq!(t.remaining(5), 1500);
        t.start(0, &set);
        t.start(60_000, &set);
        assert_eq!(t.remaining(60_000), 1440, "second start must not restart");
    }

    #[test]
    fn start_with_zero_remaining_resets_first() {
        let set = s();
        let mut t = TimerState::new(&set);
        t.remaining_secs = 0;
        t.start(0, &set);
        assert_eq!(t.remaining(0), 1500);
    }

    #[test]
    fn toggle_flips() {
        let set = s();
        let mut t = TimerState::new(&set);
        t.toggle(0, &set);
        assert!(t.is_running());
        t.toggle(1000, &set);
        assert!(!t.is_running());
    }

    #[test]
    fn reset_affects_current_mode_only_and_stops() {
        let (mut t, set) = running(0);
        t.reset(&set);
        assert!(!t.is_running());
        assert_eq!(t.remaining(0), 1500);
        t.set_mode(Mode::Short, &set);
        t.start(0, &set);
        t.reset(&set);
        assert_eq!(t.mode, Mode::Short);
        assert_eq!(t.remaining(0), 300);
    }

    #[test]
    fn switching_mode_while_running_stops_and_resets() {
        let (mut t, set) = running(0);
        t.set_mode(Mode::Long, &set);
        assert!(!t.is_running());
        assert_eq!(t.mode, Mode::Long);
        assert_eq!(t.remaining(50_000), 900);
        assert!(t.records.is_empty());
    }

    #[test]
    fn duration_change_updates_idle_timer_only_for_current_mode() {
        let old = s();
        let mut t = TimerState::new(&old);
        let new = Settings {
            focus_mins: 40,
            ..old.clone()
        };
        t.settings_changed(&old, &new);
        assert_eq!(t.remaining(0), 2400);

        let mut t = TimerState::new(&old);
        let new = Settings {
            short_mins: 9,
            ..old.clone()
        };
        t.settings_changed(&old, &new);
        assert_eq!(
            t.remaining(0),
            1500,
            "other mode's change must not touch it"
        );
    }

    #[test]
    fn duration_change_while_running_is_ignored_until_next_session() {
        let (mut t, old) = running(0);
        let new = Settings {
            focus_mins: 40,
            ..old.clone()
        };
        t.settings_changed(&old, &new);
        assert_eq!(t.remaining(0), 1500);
    }

    #[test]
    fn paused_timer_with_unrelated_setting_change_keeps_its_time() {
        let (mut t, old) = running(0);
        t.pause(100_000);
        let new = Settings {
            alarm: false,
            ..old.clone()
        };
        t.settings_changed(&old, &new);
        assert_eq!(t.remaining(0), 1400);
    }

    #[test]
    fn tick_before_end_does_nothing() {
        let (mut t, set) = running(0);
        assert!(t.tick(1_499_000, DAY, "", &set).is_none());
        assert!(t.is_running());
    }

    #[test]
    fn focus_completion_is_recorded_and_credited() {
        let (mut t, set) = running(0);
        let o = t.tick(1_500_000, DAY, "Write docs", &set).expect("done");
        assert!(o.credited && o.focus_credited && o.play_alarm && o.notify);
        assert!(!o.stale && !o.auto_started);
        assert_eq!((o.finished, o.next), (Mode::Focus, Mode::Short));
        assert_eq!(t.completed, 1);
        assert_eq!(
            t.records,
            vec![Record {
                date: DAY.into(),
                mode: Mode::Focus,
                mins: 25,
                task: "Write docs".into()
            }]
        );
        assert_eq!(t.mode, Mode::Short);
        assert!(!t.is_running());
        assert_eq!(t.remaining(0), 300);
    }

    #[test]
    fn record_uses_configured_minutes_at_completion() {
        let set = Settings {
            focus_mins: 50,
            ..s()
        };
        let mut t = TimerState::new(&set);
        t.start(0, &set);
        t.tick(3_000_000, DAY, "", &set);
        assert_eq!(t.records[0].mins, 50);
    }

    #[test]
    fn break_completion_records_without_task_and_does_not_count() {
        let set = s();
        let mut t = TimerState::new(&set);
        t.set_mode(Mode::Short, &set);
        t.start(0, &set);
        let o = t.tick(300_000, DAY, "ignored", &set).expect("done");
        assert!(o.credited && !o.focus_credited);
        assert_eq!(o.next, Mode::Focus);
        assert_eq!(t.completed, 0);
        assert_eq!(t.records[0].task, "");
        assert_eq!(t.records[0].mode, Mode::Short);
    }

    #[test]
    fn long_break_comes_every_fourth_focus() {
        let set = s();
        let mut t = TimerState::new(&set);
        let mut nexts = Vec::new();
        let mut now = 0;
        for _ in 0..8 {
            t.set_mode(Mode::Focus, &set);
            t.start(now, &set);
            now += 1_500_000;
            nexts.push(t.tick(now, DAY, "", &set).expect("done").next);
        }
        use Mode::{Long, Short};
        assert_eq!(
            nexts,
            [Short, Short, Short, Long, Short, Short, Short, Long]
        );
    }

    #[test]
    fn custom_long_interval_is_respected() {
        let set = Settings {
            long_interval: 2,
            ..s()
        };
        let mut t = TimerState::new(&set);
        t.start(0, &set);
        assert_eq!(
            t.tick(1_500_000, DAY, "", &set).expect("a").next,
            Mode::Short
        );
        t.set_mode(Mode::Focus, &set);
        t.start(0, &set);
        assert_eq!(
            t.tick(1_500_000, DAY, "", &set).expect("b").next,
            Mode::Long
        );
    }

    #[test]
    fn skip_records_nothing_and_never_sounds() {
        let (mut t, set) = running(0);
        let o = t.skip(1000, &set);
        assert!(!o.credited && !o.focus_credited && !o.play_alarm && !o.notify);
        assert_eq!(t.completed, 0);
        assert!(t.records.is_empty());
        assert_eq!(t.mode, Mode::Short);
        assert!(!t.is_running());
    }

    /// Q7: skipping focus always goes to a short break, even on the fourth.
    #[test]
    fn q7_skipping_focus_never_gives_long_break() {
        let set = s();
        let mut t = TimerState::new(&set);
        t.completed = 3;
        let o = t.skip(0, &set);
        assert_eq!(o.next, Mode::Short);
        t.set_mode(Mode::Focus, &set);
        t.completed = 4;
        assert_eq!(t.skip(0, &set).next, Mode::Short);
    }

    #[test]
    fn skipping_a_break_goes_to_focus() {
        let set = s();
        let mut t = TimerState::new(&set);
        t.set_mode(Mode::Long, &set);
        assert_eq!(t.skip(0, &set).next, Mode::Focus);
        assert_eq!(t.remaining(0), 1500);
    }

    #[test]
    fn auto_break_starts_after_credited_focus_only() {
        let set = Settings {
            auto_break: true,
            ..s()
        };
        let mut t = TimerState::new(&set);
        t.start(0, &set);
        let o = t.tick(1_500_000, DAY, "", &set).expect("done");
        assert!(o.auto_started);
        assert!(t.is_running());
        assert_eq!(t.mode, Mode::Short);
        assert_eq!(t.remaining(1_500_000), 300);

        let mut t = TimerState::new(&set);
        t.start(0, &set);
        let o = t.skip(10, &set);
        assert!(!o.auto_started);
        assert!(!t.is_running(), "skip never auto-starts");
    }

    #[test]
    fn auto_focus_starts_after_credited_break_only() {
        let set = Settings {
            auto_focus: true,
            ..s()
        };
        let mut t = TimerState::new(&set);
        t.set_mode(Mode::Short, &set);
        t.start(0, &set);
        let o = t.tick(300_000, DAY, "", &set).expect("done");
        assert!(o.auto_started && t.is_running());
        assert_eq!(t.mode, Mode::Focus);

        let mut t = TimerState::new(&set);
        t.set_mode(Mode::Short, &set);
        t.start(0, &set);
        assert!(!t.skip(10, &set).auto_started);
    }

    #[test]
    fn auto_break_does_not_start_focus_and_vice_versa() {
        let set = Settings {
            auto_break: true,
            ..s()
        };
        let mut t = TimerState::new(&set);
        t.set_mode(Mode::Short, &set);
        t.start(0, &set);
        let o = t.tick(300_000, DAY, "", &set).expect("done");
        assert!(!o.auto_started, "auto_break must not auto-start focus");
    }

    #[test]
    fn alarm_and_notification_follow_settings() {
        let set = Settings {
            alarm: false,
            notification: false,
            ..s()
        };
        let mut t = TimerState::new(&set);
        t.start(0, &set);
        let o = t.tick(1_500_000, DAY, "", &set).expect("done");
        assert!(o.credited && !o.play_alarm && !o.notify);
    }

    /// Q11: a session that ended while the app was closed is credited, but the
    /// alarm and notification are suppressed when it ended long ago.
    #[test]
    fn q11_stale_completion_is_credited_without_sound() {
        let (mut t, set) = running(0);
        let hours_later = 1_500_000 + 3 * 3_600_000;
        let o = t.tick(hours_later, DAY, "Report", &set).expect("done");
        assert!(o.credited && o.focus_credited && o.stale);
        assert!(!o.play_alarm && !o.notify);
        assert_eq!(t.completed, 1);
        assert_eq!(t.records.len(), 1);
        assert_eq!(t.records[0].task, "Report");
    }

    #[test]
    fn q11_just_ended_still_sounds() {
        let (mut t, set) = running(0);
        let o = t.tick(1_500_000 + 60_000, DAY, "", &set).expect("done");
        assert!(!o.stale && o.play_alarm && o.notify);
        let (mut t, set) = running(0);
        let o = t
            .tick(1_500_000 + STALE_ALARM_MS, DAY, "", &set)
            .expect("done");
        assert!(!o.stale, "exactly at the limit still counts as fresh");
        let (mut t, set) = running(0);
        let o = t
            .tick(1_500_000 + STALE_ALARM_MS + 1, DAY, "", &set)
            .expect("done");
        assert!(o.stale);
    }

    #[test]
    fn restore_running_session_that_is_still_in_the_future_continues() {
        let (t, set) = running(0);
        let json = t.to_json();
        let mut back = TimerState::from_json_lossy(&json, &set);
        assert!(back.is_running());
        assert_eq!(back.remaining(100_000), 1400);
        assert!(back.tick(100_000, DAY, "", &set).is_none());
    }

    #[test]
    fn restore_running_session_that_already_ended_completes_on_first_tick() {
        let (t, set) = running(0);
        let mut back = TimerState::from_json_lossy(&t.to_json(), &set);
        let o = back.tick(10_000_000, DAY, "", &set).expect("credited");
        assert!(o.credited && o.stale);
    }

    #[test]
    fn progress_runs_from_zero_to_one() {
        let (t, set) = running(0);
        assert!((t.progress(0, &set)).abs() < 1e-6);
        assert!((t.progress(750_000, &set) - 0.5).abs() < 1e-3);
        assert!((t.progress(1_500_000, &set) - 1.0).abs() < 1e-6);
        assert!((t.progress(9_000_000, &set) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn tick_sound_fires_once_per_second_in_focus_only() {
        let set = Settings {
            ticking: true,
            ..s()
        };
        let mut t = TimerState::new(&set);
        assert!(!t.tick_sound_due(0, &set), "not running");
        t.start(0, &set);
        assert!(t.tick_sound_due(0, &set));
        assert!(!t.tick_sound_due(100, &set));
        assert!(!t.tick_sound_due(999, &set));
        assert!(t.tick_sound_due(1000, &set));
        assert!(!t.tick_sound_due(1500, &set));

        let mut t = TimerState::new(&set);
        t.set_mode(Mode::Short, &set);
        t.start(0, &set);
        assert!(!t.tick_sound_due(0, &set), "breaks are silent");

        let off = s();
        let mut t = TimerState::new(&off);
        t.start(0, &off);
        assert!(!t.tick_sound_due(0, &off), "setting off");
    }

    #[test]
    fn text_lines() {
        let set = s();
        let mut t = TimerState::new(&set);
        assert_eq!(t.session_line(), "#1 \u{b7} time to focus");
        assert_eq!(t.meta_line("Read"), "Ready when you are");
        t.start(0, &set);
        assert_eq!(t.meta_line("Read"), "Focusing on Read");
        assert_eq!(t.meta_line("  "), "Focusing on your work");
        t.completed = 4;
        t.set_mode(Mode::Short, &set);
        assert_eq!(t.session_line(), "#5 \u{b7} a short pause");
        t.set_mode(Mode::Long, &set);
        assert_eq!(t.session_line(), "#5 \u{b7} a longer reset");
    }

    #[test]
    fn clock_and_title() {
        assert_eq!(format_clock(0), "00:00");
        assert_eq!(format_clock(65), "01:05");
        assert_eq!(format_clock(1500), "25:00");
        assert_eq!(format_clock(180 * 60), "180:00");
        let t = TimerState::new(&s());
        assert_eq!(t.window_title(0), "25:00 \u{2014} Pomodoro | PomoFocus");
    }

    #[test]
    fn damaged_state_file_is_survivable() {
        let set = s();
        let t = TimerState::from_json_lossy("garbage", &set);
        assert_eq!(t.remaining(0), 1500);
        let t =
            TimerState::from_json_lossy(r#"{"remaining_secs": 99999999, "completed": "x"}"#, &set);
        assert_eq!(t.remaining(0), 180 * 60);
        assert_eq!(t.completed, 0);
        let t = TimerState::from_json_lossy(r#"{"mode":"short"}"#, &set);
        assert_eq!(t.mode, Mode::Short);
        assert_eq!(t.remaining(0), 300, "missing remaining follows the mode");
    }

    #[test]
    fn json_round_trip_keeps_history() {
        let set = s();
        let mut t = TimerState::new(&set);
        t.start(0, &set);
        t.tick(1_500_000, DAY, "A", &set);
        let back = TimerState::from_json_lossy(&t.to_json(), &set);
        assert_eq!(back, t);
    }
}
