# What is left

State on 2026-12-25. The item by item checklist is in `PORTING-NOTES.md`.

## Owner decisions, before a release

- Check the licence of `assets/sounds/`, or replace the files. They are built into the program.
- Confirm `webpki-roots` (CDLA-Permissive-2.0).

## Hand checks on each system

- Install and start each package.
- Sounds and notifications.
- Custom ringtones, pictures, wallpaper and CSV export through the file dialogs.
- Restore defaults, Projects, Templates, window memory, single instance and shortcuts.
- Notion import with a real integration token and database.
- A real screen reader. Focus return in the confirm, Notion, Projects and Templates panels.
- Confirm the Release run no longer builds a `pomofocus-debug` Arch package.

## Smaller differences from the original

- Projects and templates open as floating panels, not inline.
- The task editor's layout was only given more room, not matched field by field.
- Icons are hand drawn. Find the source and licence of the original's icons.
- Dim has not been compared; dark and the narrow window were checked on some screens only.
- Picture formats other than PNG and JPEG.
