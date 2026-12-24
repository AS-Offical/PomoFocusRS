//! Finds the AAC track in an MP4 (`.m4a`) file and lists its frames. Every read is bounds checked,
//! so a damaged file gives `None` and never panics (release builds abort on a panic).

use std::ops::Range;

/// Far more frames than a ringtone can hold (about 190 s at 44.1 kHz).
const MAX_FRAMES: usize = 8192;

#[derive(Debug, PartialEq, Eq)]
pub struct Track<'a> {
    /// The AudioSpecificConfig the decoder is set up with.
    pub config: &'a [u8],
    /// Byte range of each access unit within the file.
    pub frames: Vec<Range<usize>>,
}

fn u32_at(data: &[u8], at: usize) -> Option<u32> {
    let bytes = data.get(at..at.checked_add(4)?)?;
    Some(u32::from_be_bytes(bytes.try_into().ok()?))
}

fn size_at(data: &[u8], at: usize) -> Option<usize> {
    usize::try_from(u32_at(data, at)?).ok()
}

/// The child boxes of `data` as (type, body).
fn boxes(mut data: &[u8]) -> impl Iterator<Item = (&[u8], &[u8])> {
    std::iter::from_fn(move || {
        let (header, size) = match size_at(data, 0)? {
            0 => (8, data.len()),
            1 => {
                let high = u64::from(u32_at(data, 8)?) << 32;
                let size = high | u64::from(u32_at(data, 12)?);
                (16, usize::try_from(size).ok()?)
            }
            size => (8, size),
        };
        let kind = data.get(4..8)?;
        let body = data.get(header..size)?;
        data = data.get(size..)?;
        Some((kind, body))
    })
}

fn child<'a>(data: &'a [u8], kind: &[u8; 4]) -> Option<&'a [u8]> {
    boxes(data).find(|(k, _)| *k == kind).map(|(_, body)| body)
}

/// One MPEG-4 descriptor: (tag, body, what follows it).
fn descriptor(data: &[u8]) -> Option<(u8, &[u8], &[u8])> {
    let tag = *data.first()?;
    let mut length = 0_usize;
    let mut at = 1;
    loop {
        let byte = *data.get(at)?;
        at += 1;
        length = (length << 7) | usize::from(byte & 0x7f);
        if byte & 0x80 == 0 {
            break;
        }
        if at > 4 {
            return None;
        }
    }
    let end = at.checked_add(length)?;
    Some((tag, data.get(at..end)?, data.get(end..)?))
}

/// AudioSpecificConfig from an `esds` box body.
fn audio_config(esds: &[u8]) -> Option<&[u8]> {
    let (tag, es, _) = descriptor(esds.get(4..)?)?;
    if tag != 3 {
        return None;
    }
    let flags = *es.get(2)?;
    let mut at = 3;
    if flags & 0x80 != 0 {
        at += 2;
    }
    if flags & 0x40 != 0 {
        at += 1 + usize::from(*es.get(at)?);
    }
    if flags & 0x20 != 0 {
        at += 2;
    }
    let (tag, decoder, _) = descriptor(es.get(at..)?)?;
    // 0x40 is MPEG-4 audio, 0x67 is MPEG-2 AAC-LC.
    if tag != 4 || !matches!(decoder.first(), Some(0x40 | 0x67)) {
        return None;
    }
    let (tag, config, _) = descriptor(decoder.get(13..)?)?;
    (tag == 5).then_some(config)
}

/// `stsd` to the `esds` of its `mp4a` entry, including the QuickTime `wave` wrapper.
fn sample_config(stsd: &[u8]) -> Option<&[u8]> {
    let entry = child(stsd.get(8..)?, b"mp4a")?;
    let version = u32_at(entry, 8)? >> 16;
    let fixed = match version {
        0 => 28,
        1 => 44,
        2 => 64,
        _ => return None,
    };
    let extra = entry.get(fixed..)?;
    let esds = child(extra, b"esds").or_else(|| child(child(extra, b"wave")?, b"esds"))?;
    audio_config(esds)
}

/// Byte ranges of the samples, from the size, chunk offset and sample-to-chunk tables.
fn frames(stbl: &[u8], file_len: usize) -> Option<Vec<Range<usize>>> {
    let stsz = child(stbl, b"stsz")?;
    let fixed = size_at(stsz, 4)?;
    let count = size_at(stsz, 8)?;
    if count == 0 || count > MAX_FRAMES {
        return None;
    }
    let (offsets, wide) = match child(stbl, b"stco") {
        Some(table) => (table, false),
        None => (child(stbl, b"co64")?, true),
    };
    let chunks = size_at(offsets, 4)?;
    let stsc = child(stbl, b"stsc")?;
    let runs = size_at(stsc, 4)?;

    let mut out = Vec::with_capacity(count);
    let mut run = 0;
    for chunk in 0..chunks {
        // Runs name the first chunk they apply to, counting from 1.
        while run + 1 < runs && size_at(stsc, 8 + (run + 1) * 12)? <= chunk + 1 {
            run += 1;
        }
        let per_chunk = size_at(stsc, 8 + run * 12 + 4)?;
        let mut at = if wide {
            let high = u64::from(u32_at(offsets, 8 + chunk * 8)?) << 32;
            usize::try_from(high | u64::from(u32_at(offsets, 12 + chunk * 8)?)).ok()?
        } else {
            size_at(offsets, 8 + chunk * 4)?
        };
        for _ in 0..per_chunk {
            if out.len() == count {
                return Some(out);
            }
            let size = if fixed > 0 {
                fixed
            } else {
                size_at(stsz, 12 + out.len() * 4)?
            };
            let end = at.checked_add(size)?;
            if end > file_len {
                return None;
            }
            out.push(at..end);
            at = end;
        }
    }
    (out.len() == count).then_some(out)
}

/// The first AAC audio track of the file.
pub fn aac_track(file: &[u8]) -> Option<Track<'_>> {
    let moov = child(file, b"moov")?;
    boxes(moov)
        .filter(|(kind, _)| *kind == b"trak")
        .find_map(|(_, trak)| {
            let stbl = child(child(child(trak, b"mdia")?, b"minf")?, b"stbl")?;
            let config = sample_config(child(stbl, b"stsd")?)?;
            Some(Track {
                config,
                frames: frames(stbl, file.len())?,
            })
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mp4_box(kind: &[u8; 4], body: &[u8]) -> Vec<u8> {
        let mut out = u32::try_from(body.len() + 8)
            .unwrap_or(0)
            .to_be_bytes()
            .to_vec();
        out.extend_from_slice(kind);
        out.extend_from_slice(body);
        out
    }

    fn words(values: &[u32]) -> Vec<u8> {
        values.iter().flat_map(|v| v.to_be_bytes()).collect()
    }

    /// Two chunks: two frames in the first, one in the second.
    fn file() -> Vec<u8> {
        let mut decoder = vec![0x40];
        decoder.extend([0; 12]);
        decoder.extend([5, 2, 0x12, 0x10]);
        let mut es = vec![0, 1, 0, 4, u8::try_from(decoder.len()).unwrap_or(0)];
        es.extend(decoder);
        let mut esds = vec![0, 0, 0, 0, 3, u8::try_from(es.len()).unwrap_or(0)];
        esds.extend(es);
        let mut entry = vec![0; 28];
        entry.extend(mp4_box(b"esds", &esds));
        let mut stsd = words(&[0, 1]);
        stsd.extend(mp4_box(b"mp4a", &entry));
        let mdat = mp4_box(b"mdat", &[1, 1, 2, 2, 2, 9, 3]);
        let tables = [
            mp4_box(b"stsd", &stsd),
            mp4_box(b"stsz", &words(&[0, 0, 3, 2, 3, 1])),
            mp4_box(b"stsc", &words(&[0, 2, 1, 2, 1, 2, 1, 1])),
            mp4_box(b"stco", &words(&[0, 2, 8, 14])),
        ]
        .concat();
        let trak = mp4_box(b"mdia", &mp4_box(b"minf", &mp4_box(b"stbl", &tables)));
        let mut out = mdat;
        out.extend(mp4_box(b"moov", &mp4_box(b"trak", &trak)));
        out
    }

    #[test]
    fn frames_follow_the_chunk_tables() {
        let data = file();
        let track = aac_track(&data);
        assert_eq!(
            track,
            Some(Track {
                config: &[0x12, 0x10],
                frames: vec![8..10, 10..13, 14..15],
            })
        );
    }

    #[test]
    fn damaged_files_are_refused_without_panicking() {
        let data = file();
        for length in 0..data.len() {
            assert_eq!(aac_track(&data[..length]), None, "{length}");
        }
        for at in 0..data.len() {
            for value in [0x00, 0x01, 0x7f, 0xff] {
                let mut bad = data.clone();
                bad[at] = value;
                let _ = aac_track(&bad);
            }
        }
    }
}
