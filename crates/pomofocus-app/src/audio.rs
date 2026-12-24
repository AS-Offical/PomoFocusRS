//! Plays the bundled sounds. A machine without a working audio device stays silent.

use pomofocus_core::sound;
use rodio::{buffer::SamplesBuffer, DeviceSinkBuilder, MixerDeviceSink, Player};
use std::num::NonZero;

macro_rules! file {
    ($name:literal) => {
        include_bytes!(concat!("../../../assets/sounds/", $name, ".mp3")).as_slice()
    };
}

fn bytes(id: &str) -> &'static [u8] {
    match sound::ringtone_or_default(id) {
        "alarm-boom" => file!("alarm-boom"),
        "alarm-danger" => file!("alarm-danger"),
        "alarm-faaah" => file!("alarm-faaah"),
        "alarm-stinger" => file!("alarm-stinger"),
        _ => file!("alarm-acapella"),
    }
}

fn decode(data: &[u8]) -> Option<SamplesBuffer> {
    let out = nanomp3::decode_all::<f32>(data);
    let channels = NonZero::new(u16::from(out.channels?.num()))?;
    let rate = NonZero::new(out.sample_rate)?;
    Some(SamplesBuffer::new(channels, rate, out.samples))
}

#[derive(Default)]
pub struct Audio {
    /// Opened on first use. `Some(None)` means opening failed.
    device: Option<Option<MixerDeviceSink>>,
    alarm: Option<Player>,
}

impl Audio {
    fn play(&mut self, source: Option<SamplesBuffer>, gain: f32) -> Option<Player> {
        if gain <= 0.0 {
            return None;
        }
        let device = self.device.get_or_insert_with(|| {
            let mut sink = DeviceSinkBuilder::open_default_sink().ok()?;
            sink.log_on_drop(false);
            Some(sink)
        });
        let player = Player::connect_new(device.as_ref()?.mixer());
        player.set_volume(gain);
        player.append(source?);
        Some(player)
    }

    /// Plays a ringtone once, replacing any that is still playing.
    pub fn alarm(&mut self, id: &str, gain: f32) {
        self.stop_alarm();
        self.alarm = self.play(decode(bytes(id)), gain);
    }

    pub fn stop_alarm(&mut self) {
        // Dropping the player stops it.
        self.alarm = None;
    }

    pub fn click(&mut self, gain: f32) {
        if let Some(player) = self.play(decode(file!("click")), gain) {
            player.detach();
        }
    }

    pub fn tick(&mut self, gain: f32) {
        let rate = 44_100;
        let source = NonZero::new(rate)
            .map(|r| SamplesBuffer::new(NonZero::<u16>::MIN, r, sound::tick_samples(rate)));
        if let Some(player) = self.play(source, gain) {
            player.detach();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_bundled_sound_decodes() {
        for (id, _) in sound::RINGTONES {
            assert!(decode(bytes(id)).is_some(), "{id}");
        }
        assert!(decode(file!("click")).is_some());
    }
}
