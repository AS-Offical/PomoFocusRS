# What is left

State on 2026-12-24, after commit `491f46e`. The item by item checklist is in `PORTING-NOTES.md`.

## Check first

- CI for `491f46e`: Linux and Windows passed. The macOS job was cancelled once and rerun, and was still queued when this
  was written. A build-only Release run for the same commit built all targets, including both macOS builds.
- Confirm that the Release workflow no longer produces a `pomofocus-debug` Arch package. The build log has not been read.
- Sounds and notifications have not been heard or seen on a real desktop on any OS.

## Features not built

- Custom ringtones (file up to 3 MB and 60 seconds). `rfd` (MIT) was being looked at for the file picker, and might also
  replace the Downloads folder CSV export with a save dialog. It has not been added or tried. Check which formats can be
  decoded without MPL or GPL code.
- Q4: Restore defaults must also delete custom ringtones once they exist (see `core/src/reset.rs`).
- Tasks: projects, notes, templates (Q6), the toolbar buttons, a date picker with validation, toasts.
- Themes: custom themes, wallpapers, avatar picture.
- Window: remembered size and position, single instance, always on top, full screen.
- Notion import.
- Accessibility pass: dialog focus, labels on every icon button, focus ring everywhere, keyboard use.

## Visual match

- Restyle Settings, Report and task rows, which use egui's default look.
- Card shadow, logo, session line font, italic empty tasks text.
- Icons are hand drawn. Find the source and licence of the original's icons.
- Compare dark, dim and the narrow window with `reference/`.

## Before the next release and 1.0

- Check the licence of `assets/sounds/`, or replace the files. They are now built into the program.
- Rewrite `RELEASE_NOTES.md`, bump the version and release.
- Packaging: Windows installer and portable, macOS dmg, Linux AppImage, deb, rpm.
- Remove `prototypes/`.
