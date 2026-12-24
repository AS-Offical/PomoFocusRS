//! Sound and notification rules. Playback itself lives in the app crate.

use crate::{Mode, Settings};

/// Built-in alarm ringtones: id and name.
pub const RINGTONES: [(&str, &str); 5] = [
    ("alarm-acapella", "Acapella"),
    ("alarm-boom", "Boom"),
    ("alarm-danger", "Danger"),
    ("alarm-faaah", "Faaah"),
    ("alarm-stinger", "Stinger"),
];

/// The stored ringtone if it exists, otherwise the first built-in.
pub fn ringtone_or_default(id: &str) -> &'static str {
    RINGTONES
        .iter()
        .find(|r| r.0 == id)
        .unwrap_or(&RINGTONES[0])
        .0
}

/// The chosen ringtone, built in or the user's own. A missing one falls back to the first built-in.
pub fn selected(settings: &Settings) -> &str {
    let id = settings.ringtone.as_str();
    if settings.custom_ringtones.iter().any(|c| c.id == id) {
        id
    } else {
        ringtone_or_default(id)
    }
}

/// Master volume after mute. Zero means nothing should be played.
pub fn gain(settings: &Settings) -> f32 {
    if settings.sound_on {
        settings.volume.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// The optional tick: a 1100 Hz blip of 40 ms that starts at 0.04 and decays exponentially.
pub fn tick_samples(rate: u32) -> Vec<f32> {
    let len = rate / 25;
    (0..len)
        .map(|i| {
            let t = i as f32 / rate as f32;
            let envelope = 0.04 * (0.0025_f32).powf(i as f32 / len as f32);
            envelope * (std::f32::consts::TAU * 1100.0 * t).sin()
        })
        .collect()
}

/// Notification text for a session that has just finished.
pub fn notification_body(finished: Mode) -> &'static str {
    match finished {
        Mode::Focus => "Focus session complete. Time for a break.",
        Mode::Short | Mode::Long => "Break is over.",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_ringtone_falls_back() {
        assert_eq!(ringtone_or_default("alarm-boom"), "alarm-boom");
        assert_eq!(ringtone_or_default("custom:1"), "alarm-acapella");
    }

    #[test]
    fn a_removed_custom_ringtone_falls_back() {
        let mut s = Settings {
            ringtone: "custom-1.wav".into(),
            ..Settings::default()
        };
        assert_eq!(selected(&s), "alarm-acapella");
        s.custom_ringtones.push(crate::ringtone::Custom {
            id: "custom-1.wav".into(),
            name: "Mine".into(),
        });
        assert_eq!(selected(&s), "custom-1.wav");
    }

    #[test]
    fn mute_silences_without_losing_the_volume() {
        let mut s = Settings {
            volume: 0.5,
            ..Settings::default()
        };
        assert_eq!(gain(&s), 0.5);
        s.sound_on = false;
        assert_eq!((gain(&s), s.volume), (0.0, 0.5));
    }

    #[test]
    fn tick_is_short_and_quiet() {
        let samples = tick_samples(44_100);
        assert_eq!(samples.len(), 1764);
        assert!(samples.iter().all(|x| x.abs() <= 0.04));
        assert!(samples[1700..].iter().all(|x| x.abs() < 0.001));
    }

    #[test]
    fn notification_text_depends_on_what_finished() {
        assert!(notification_body(Mode::Focus).starts_with("Focus session"));
        assert_eq!(notification_body(Mode::Long), "Break is over.");
    }
}
