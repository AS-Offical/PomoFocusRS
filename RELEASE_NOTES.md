## PomoFocusRS

A native, offline-first Pomodoro timer. This is the Rust port of [PomoFocus](https://github.com/AS-Offical/PomoFocus), built with egui. One small executable, no bundled browser, no account and no telemetry.

### This release

This is an early pre-release. It is the foundation of the port: the project structure, CI on three operating systems, bundled fonts, packaging and release automation. The app opens a native window. The timer screen, tasks, reports, themes and sounds are the next milestones, tracked in `docs/PORTING-NOTES.md`.

### Downloads

| Platform | File |
| --- | --- |
| Windows x64 | `pomofocus-*-windows-x86_64.zip` |
| macOS Intel | `pomofocus-*-macos-x86_64.tar.gz` |
| macOS Apple Silicon | `pomofocus-*-macos-aarch64.tar.gz` |
| Linux x86_64 | `pomofocus-*-linux-x86_64.tar.gz` |
| Arch Linux | `pomofocus-*-x86_64.pkg.tar.zst` (install with `sudo pacman -U`) |

`SHA256SUMS.txt` lists checksums for every file.

### Notes

- Builds are unsigned. On macOS, right-click the app and choose Open the first time. Windows SmartScreen may show a warning.
- Windows and macOS builds are produced and compiled by CI runners but have not been run by hand.
- The bundled fonts are under the SIL Open Font Licence 1.1. The alarm sounds from the original project still need a licence check.
