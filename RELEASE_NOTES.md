## PomoFocusRS

A native, offline-first Pomodoro timer. This is the Rust port of [PomoFocus](https://github.com/AS-Offical/PomoFocus), built with egui. No bundled browser, no account and no telemetry. The only network feature is the optional Notion import.

### In this release

Timer with breaks and auto-start, tasks with projects and templates, a seven day report with CSV export, sounds and desktop notifications, custom ringtones, themes, wallpaper, light, dark and auto appearance, and Notion import.

This is a pre-release. Windows and macOS builds are compiled by CI but have not been run by hand.

### Downloads

| Platform | File |
| --- | --- |
| Windows x64 installer | `pomofocus-*-windows-x86_64-setup.exe` |
| Windows x64 portable | `pomofocus-*-windows-x86_64.zip` |
| macOS Intel | `pomofocus-*-macos-x86_64.dmg` or `.tar.gz` |
| macOS Apple Silicon | `pomofocus-*-macos-aarch64.dmg` or `.tar.gz` |
| Debian, Ubuntu | `pomofocus-*-linux-x86_64.deb` |
| Fedora and other RPM systems | `pomofocus-*-linux-x86_64.rpm` |
| Other Linux | `pomofocus-*-linux-x86_64.AppImage` or `.tar.gz` |
| Arch Linux | `pomofocus-*-x86_64.pkg.tar.zst` |

`SHA256SUMS.txt` lists checksums for every file.

### Notes

- Builds are unsigned. On macOS, right-click the app and choose Open the first time. Windows SmartScreen may show a warning.
- The Linux packages are built on Ubuntu 24.04 and need a system at least that new. The AppImage uses the system's sound and window libraries.
- The bundled fonts are under the SIL Open Font Licence 1.1. The Notion logo belongs to Notion Labs and marks the import button only.
