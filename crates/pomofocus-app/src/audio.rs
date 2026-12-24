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

/// Length of an MP3 or WAV file, or `None` if it cannot be decoded.
pub fn seconds(data: &[u8]) -> Option<f64> {
    use rodio::Source;
    decode(data)?.total_duration().map(|d| d.as_secs_f64())
}

fn decode_wav(data: &[u8]) -> Option<SamplesBuffer> {
    let reader = hound::WavReader::new(data).ok()?;
    let spec = reader.spec();
    let channels = NonZero::new(spec.channels)?;
    let rate = NonZero::new(spec.sample_rate)?;
    let samples: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Float => reader.into_samples().collect::<Result<_, _>>().ok()?,
        hound::SampleFormat::Int => {
            let scale = (1_u64 << spec.bits_per_sample.saturating_sub(1)) as f32;
            reader
                .into_samples::<i32>()
                .map(|s| s.map(|v| v as f32 / scale))
                .collect::<Result<_, _>>()
                .ok()?
        }
    };
    (!samples.is_empty()).then(|| SamplesBuffer::new(channels, rate, samples))
}

fn decode(data: &[u8]) -> Option<SamplesBuffer> {
    if data.starts_with(b"RIFF") {
        return decode_wav(data);
    }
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
        let source = match crate::store::read_ringtone(id) {
            Some(data) => decode(&data),
            None => decode(bytes(id)),
        };
        self.alarm = self.play(source, gain);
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
    fn wav_length_is_measured() {
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: 8000,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut file = std::io::Cursor::new(Vec::new());
        if let Ok(mut writer) = hound::WavWriter::new(&mut file, spec) {
            for _ in 0..16_000 {
                assert!(writer.write_sample(0_i16).is_ok());
            }
            assert!(writer.finalize().is_ok());
        }
        assert_eq!(seconds(&file.into_inner()), Some(2.0));
        assert_eq!(seconds(b"not audio"), None);
    }

    #[test]
    fn every_bundled_sound_decodes() {
        for (id, _) in sound::RINGTONES {
            assert!(decode(bytes(id)).is_some(), "{id}");
        }
        assert!(decode(file!("click")).is_some());
    }
}
