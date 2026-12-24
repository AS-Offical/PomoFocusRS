# What is left

State on 2026-12-24, after commit `6ec036f`. The item by item checklist is in `PORTING-NOTES.md`.

## Check first

- macOS CI has not run for `cf6c6dd` onwards (no runner available). Check the run for `6ec036f`.
- Click through Restore defaults in the running app.
- Confirm that the Release workflow no longer produces a `pomofocus-debug` Arch package. The build log has not been read.
- Sounds and notifications have not been heard or seen on a real desktop on any OS.

## Features not built

- Custom ringtones: OGG and M4A. Try the file dialog, adding, removing and playback on each OS.
- Tasks: a calendar date picker. Projects and templates open as floating panels, not inline as in the original. Click
  through them by hand.
- Themes and pictures: try them by hand. Other picture formats than PNG and JPEG.
- Window: try memory, single instance and shortcuts by hand on each OS.
- Notion import: try it with a real integration token and database.
- Accessibility pass: dialog focus, labels on every icon button, focus ring everywhere, keyboard use.

## Visual match

- Settings, Report and task rows share the card style now; match their layout to the original more closely.
- Logo and session line font.
- Icons are hand drawn. Find the source and licence of the original's icons.
- Compare dark, dim and the narrow window with `reference/`.

## Before the next release and 1.0

- Check the licence of `assets/sounds/`, or replace the files. They are now built into the program.
- Rewrite `RELEASE_NOTES.md`, bump the version and release.
- Packaging: Windows installer and portable, macOS dmg, Linux AppImage, deb, rpm.
- Remove `prototypes/`.
