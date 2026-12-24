<p align="center">
  <img src="docs/images/cover1.png" alt="PomoFocus, an offline-first Pomodoro timer" width="100%">
</p>

<h1 align="center">PomoFocusRS</h1>
<p align="center"><b>PomoFocus, rewritten in Rust.</b><br>
A native, offline-first Pomodoro timer. No browser engine, no account, no telemetry.</p>

<p align="center">
  <a href="https://github.com/AS-Offical/PomoFocusRS/actions/workflows/ci.yml"><img alt="CI" src="https://img.shields.io/github/actions/workflow/status/AS-Offical/PomoFocusRS/ci.yml?label=CI"></a>
  <a href="https://github.com/AS-Offical/PomoFocusRS/releases"><img alt="Release" src="https://img.shields.io/github/v/release/AS-Offical/PomoFocusRS?include_prereleases&label=release"></a>
  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-b84f40"></a>
  <img alt="Platforms" src="https://img.shields.io/badge/platforms-Windows%20%7C%20macOS%20%7C%20Linux-444">
  <img alt="Built with Rust" src="https://img.shields.io/badge/built%20with-Rust-dea584">
</p>

---

## What this is

[PomoFocus](https://github.com/AS-Offical/PomoFocus) is a calm Pomodoro timer with tasks, reports, themes and wallpapers. It ships as an Electron app. PomoFocusRS is a ground-up port of it to Rust with [egui](https://github.com/emilk/egui), so the app is one small native executable instead of a bundled copy of Chromium.

The goal is the same app, the same look and the same data privacy, with the bugs found in the original fixed along the way.

## Status

PomoFocusRS is at an early stage. The `main` branch has a working timer and tasks. The only release so far, 0.1.0, is older: its binary opens a window and nothing more. Build from source to try the current state.

| | |
| --- | --- |
| Working on `main` | Timer (three modes, skip, auto-start), tasks, a report for the last seven days with CSV export, a Settings dialog with light, dark, auto and five colour themes, alarm and button sounds, desktop notifications, state saved between launches |
| Not built yet | Custom ringtones, projects, notes and templates, custom themes and wallpapers, window memory, single instance, Notion import, an accessibility pass |

Only the light theme at 900x820 has been compared with the original, by eye. Windows and macOS builds are compiled and tested by CI but have not been run by hand. The showcase and screenshots below show the original PomoFocus, which this port is built to match. Progress is tracked in [docs/PORTING-NOTES.md](docs/PORTING-NOTES.md).

## Showcase

<p align="center">
  <img src="docs/images/showcase.gif" alt="PomoFocus showcase" width="80%"><br>
  <sub>Short preview. <a href="docs/media/showcase.mp4">Watch the full video</a>.</sub>
</p>

## Screenshots

The interface being ported:

<table>
  <tr>
    <td width="50%"><img src="docs/images/screenshot-wallpaper.png" alt="Timer with a wallpaper"><br><sub><b>Wallpaper.</b> Use any photo as the backdrop, or remove it to return to the theme.</sub></td>
    <td width="50%"><img src="docs/images/screenshot-dark.png" alt="Dark mode"><br><sub><b>Dark mode.</b> Easy on the eyes for late sessions.</sub></td>
  </tr>
  <tr>
    <td colspan="2" align="center"><img src="docs/images/screenshot-light.png" alt="Light mode" width="50%"><br><sub><b>Light mode.</b> The classic tomato theme.</sub></td>
  </tr>
</table>

## Planned features

These come from the original app and are the target for 1.0:

- Focus, short break and long break timers with pause, resume, reset, skip and auto-start
- Tasks with estimates, notes, tags, due dates and templates
- Reports for the last seven days, with CSV export
- Five colour themes, light, dark and auto modes, photo wallpapers and a dim-while-focusing mode
- Alarm ringtones, button sounds, volume control and your own ringtone files
- Desktop notifications when a session ends
- Everything stored on your machine

Fixes over the original are listed in the [porting notes](docs/PORTING-NOTES.md#reference-quirks-need-a-decision). A few examples: "Clear completed" now clears completed tasks, the leftover "Premium" banner is gone, task tags and due dates are shown in the list, and CSV export no longer lets task titles act as spreadsheet formulas.

## Download

Builds are on the [releases page](https://github.com/AS-Offical/PomoFocusRS/releases). They are unsigned.

| Platform | File |
| --- | --- |
| Windows x64 | `pomofocus-<version>-windows-x86_64.zip` |
| macOS Intel | `pomofocus-<version>-macos-x86_64.tar.gz` |
| macOS Apple Silicon | `pomofocus-<version>-macos-aarch64.tar.gz` |
| Linux x86_64 | `pomofocus-<version>-linux-x86_64.tar.gz` |
| Arch Linux | `pomofocus-<version>-1-x86_64.pkg.tar.zst` |

On macOS, right-click the app and choose Open the first time. On Windows, SmartScreen may warn about an unsigned app.

### Arch Linux

Install the package from the release:

```bash
sudo pacman -U pomofocus-0.1.0-1-x86_64.pkg.tar.zst
```

Or build it from source with the PKGBUILD in this repo:

```bash
git clone https://github.com/AS-Offical/PomoFocusRS.git
cd PomoFocusRS/packaging/arch
makepkg -si
```

The package installs the `pomofocus` binary, a desktop entry, icons from 16 to 512 px and the licences.

## Build from source

You need Rust 1.95 or newer. The repo pins its toolchain in `rust-toolchain.toml`.

On Linux, install the development libraries first (Debian and Ubuntu names):

```bash
sudo apt-get install pkg-config libasound2-dev libxkbcommon-dev libwayland-dev \
  libx11-dev libxcursor-dev libxrandr-dev libxi-dev libgl1-mesa-dev libdbus-1-dev
```

Then:

```bash
git clone https://github.com/AS-Offical/PomoFocusRS.git && cd PomoFocusRS
cargo run --release -p pomofocus-app
cargo test --workspace
```

Keep `Cargo.lock` committed. Pinned dependency versions matter here: a recent `owned_ttf_parser` release does not compile with the `ab_glyph` version egui pulls in.

## Project layout

```text
crates/pomofocus-core/   timer, accounting, tasks, reports, settings (no UI, no OS code)
crates/pomofocus-app/    the egui desktop app
assets/                  fonts, icon, sounds
packaging/               Arch PKGBUILD, desktop entry, icon sizes
docs/                    porting notes, design decisions, reference captures
prototypes/              toolkit experiments, kept as evidence and not part of the build
```

[docs/DECISIONS.md](docs/DECISIONS.md) records why egui was chosen and why Slint was ruled out (its licence would stop the binary from being plain MIT).

## Releasing

Push a tag like `v0.1.0`. The release workflow builds Windows, macOS (both architectures) and Linux archives plus the Arch package, then publishes them with a `SHA256SUMS.txt`. Versions below 1.0 are marked as pre-releases.

## Licence

Source code is [MIT](LICENSE). The bundled fonts (DM Sans, DM Mono and Fraunces) are under the SIL Open Font Licence 1.1, and their licence texts are in `assets/fonts/`.

The alarm sounds in `assets/sounds/` came from the original project and have not had a licence check yet. Confirm you may redistribute them, or swap in your own, before you ship a fork.

PomoFocusRS is an independent project and is not affiliated with or endorsed by pomofocus.io.
