# Decisions

Each entry: date, decision, evidence, consequences. Newest last. Anything marked **open** is not decided yet.

## D1 (2026-12-11): Slint is excluded on licence grounds

**Decision (owner):** the project stays pure-permissive. Slint is not used.

**Evidence.** Slint 1.19.1 is offered under three licences: GPL-3.0-only, the Slint Royalty-free licence 2.0 and a paid
commercial licence (`GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0`). From Slint's own
`LICENSE.md` and `FAQ.md`: your own source files may stay MIT, but the *distributed product* is either GPLv3 as a whole or
under the Royalty-free licence, which is free for desktop apps **only if the app discloses its use of Slint** (the
`AboutSlint` widget or the Slint badge). A fork of an MIT project would have to pick its own Slint licence.
That is not "MIT all the way down", so it was rejected even though the prototype showed the best design fidelity.

**What the prototype showed (kept as evidence in the git history of `prototypes/slint-timer/` and `docs/prototypes/slint-*.png`):** ring,
pill tabs, press-edge button, letter-spacing, animated colours and an offset radial gradient were all achievable;
the software renderer showed faint vertical banding in the gradient; cold release build 4.5 min on 1 CPU; 16 MB binary.
The prototype is not part of the workspace and will be deleted before `v0.1.0`.

## D2: toolkit, egui/eframe 0.38

**Decided by the owner.** Slint was rejected on licence grounds (see D1), and iced was never prototyped.

Evidence for egui/eframe: the prototype builds and runs, the release binary is about 8 to 10 MB, AccessKit support is
built in, and the crates are licensed MIT OR Apache-2.0. The whole dependency stack stays permissive.

Toolkit-dependent items from `PORTING-NOTES.md` (gradient and image fades, tabular figures, date picker, IME, fractional
scaling) are checked when the screen that needs them is built. Anything egui cannot do is reported as a trade-off
before it is dropped.

## Audio and notifications (2026-12-24)

- Playback uses `rodio` with only its `playback` feature. MP3 decoding uses `nanomp3` (MIT or Apache-2.0).
  rodio's own MP3 feature was not used because it depends on `symphonia`, which is MPL-2.0.
- Notifications use `notify-rust` (MIT or Apache-2.0).
- Linux builds need ALSA (`libasound2-dev` on Debian, `alsa-lib` on Arch).

## Ringtones: rfd and hound

`rfd` (MIT) gives the native file dialog. On Linux it needs a desktop portal at run time. `hound` (Apache-2.0) reads WAV.
See the next entry for OGG and M4A.

## OGG and M4A ringtones (2026-12-24)

- OGG Vorbis: `lewton` 0.10.2 (MIT or Apache-2.0), with `ogg` 0.8 (BSD-3-Clause) and `tinyvec`.
- AAC-LC: `ruaac` 0.2.0 (MIT, no dependencies), pinned exactly. It was nine days old when added, so read its changes
  before moving the pin. `symphonia` is MPL-2.0. `rusty_aac` is Apache-2.0 but contains tables taken from FFmpeg, so it
  was left out. `fdk-aac` wraps a C library with its own restrictive licence.
- The MP4 container is read by `core/src/m4a.rs`. Release builds abort on a panic, so it checks every read, and a small
  dedicated reader avoids a parser crate with five more dependencies.
- HE-AAC is left switched off.
- **Open (owner):** AAC has had patent licensing programmes. This is not legal advice; drop `ruaac` and the `m4a`
  extension if that is a concern.

## Notion requests: ureq with rustls

No system TLS library is needed. `webpki-roots` (the certificate list) is CDLA-Permissive-2.0, a permissive data
licence. The request runs on its own thread so the window stays responsive.
