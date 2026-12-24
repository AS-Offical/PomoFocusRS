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

/// Length of a ringtone file, or `None` if it cannot be decoded.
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

/// Decoding stops here, so a small file of very long, quiet audio cannot use up memory.
/// It is past the longest ringtone allowed, so such a file is still reported as too long.
fn sample_limit(channels: u16, rate: u32) -> usize {
    let seconds = pomofocus_core::ringtone::MAX_SECONDS as usize + 1;
    usize::from(channels) * rate as usize * seconds
}

fn decode_ogg(data: &[u8]) -> Option<SamplesBuffer> {
    let mut reader = lewton::inside_ogg::OggStreamReader::new(std::io::Cursor::new(data)).ok()?;
    let channels = NonZero::new(u16::from(reader.ident_hdr.audio_channels))?;
    let rate = NonZero::new(reader.ident_hdr.audio_sample_rate)?;
    let limit = sample_limit(channels.get(), rate.get());
    let mut samples = Vec::new();
    while let Some(packet) = reader.read_dec_packet_itl().ok()? {
        samples.extend(packet.into_iter().map(|v| f32::from(v) / 32_768.0));
        if samples.len() >= limit {
            break;
        }
    }
    (!samples.is_empty()).then(|| SamplesBuffer::new(channels, rate, samples))
}

/// AAC-LC in an MP4 container. HE-AAC is left switched off.
fn decode_m4a(data: &[u8]) -> Option<SamplesBuffer> {
    let track = pomofocus_core::m4a::aac_track(data)?;
    let config = ruaac::AudioSpecificConfig::parse(track.config).ok()?;
    let mut decoder = ruaac::AacDecoder::new(&config).ok()?;
    let count = decoder.channels();
    let length = decoder.frame_length();
    let channels = NonZero::new(u16::try_from(count).ok()?)?;
    let rate = NonZero::new(config.sample_rate())?;
    let limit = sample_limit(channels.get(), rate.get());
    let mut planar = vec![0.0_f32; count.checked_mul(length)?];
    let mut samples = Vec::new();
    for frame in track.frames {
        decoder.decode(data.get(frame)?, &mut planar).ok()?;
        for i in 0..length {
            samples.extend((0..count).filter_map(|c| planar.get(c * length + i)));
        }
        if samples.len() >= limit {
            break;
        }
    }
    (!samples.is_empty()).then(|| SamplesBuffer::new(channels, rate, samples))
}

fn decode(data: &[u8]) -> Option<SamplesBuffer> {
    if data.starts_with(b"RIFF") {
        return decode_wav(data);
    }
    if data.starts_with(b"OggS") {
        return decode_ogg(data);
    }
    if data.get(4..8) == Some(b"ftyp") {
        return decode_m4a(data);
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
    fn ogg_and_m4a_decode_at_full_length() {
        // Half a second of a 440 Hz tone, made with ffmpeg for these tests.
        for (name, data) in [
            ("ogg", include_bytes!("../tests/data/tone.ogg").as_slice()),
            ("m4a", include_bytes!("../tests/data/tone.m4a").as_slice()),
        ] {
            let length = seconds(data);
            assert!(
                length.is_some_and(|s| (0.45..0.6).contains(&s)),
                "{name}: {length:?}"
            );
            for cut in [12, data.len() / 3, data.len() - 1] {
                let _ = seconds(&data[..cut]);
            }
        }
    }

    #[test]
    fn every_bundled_sound_decodes() {
        for (id, _) in sound::RINGTONES {
            assert!(decode(bytes(id)).is_some(), "{id}");
        }
        assert!(decode(file!("click")).is_some());
    }
}
