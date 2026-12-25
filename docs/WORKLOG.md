# Work log

Every action, fix and change, newest first. Say what was checked and what was not.

## 2026-12-25

- The owner confirmed permission to release the alarm sounds.
- The Notion import button shows the Notion logo, from an SVG the owner supplied, rendered to `assets/icons/notion.png`.
- Packaging: added deb and rpm (nfpm 2.49.0), AppImage (appimagetool 1.9.1), macOS dmg and a Windows Inno Setup
  installer to the Release workflow; downloaded tools are pinned by checksum. appimagetool still fetches its own runtime.
  Removed `prototypes/` (kept in git history) and rewrote the release notes. No release was published.
- Visual match: added the leaf on the logo and put the session line's words in the data font. The only `brand-icon` in the
  original is on the Notion button, so the header logo needs no artwork.
- Visual match: task rows now follow the original (round tick, one sub line, dots and count, a menu button that opens the
  editor). Delete moved into the editor, shown only for saved tasks, as in the original. Long titles are cut with an
  ellipsis. Editor fields are taller. Clicked on Linux: menu, Delete and tick.
- Visual match: rebuilt Settings from the original's markup (sections, title and hint rows, switches, timer boxes, chips
  for ringtones and themes, Done button). The premium banner stays out (Q2), as does the Motion row, which only reported
  a browser setting. Shared dialog parts moved to `kit.rs`. Screenshotted on Linux at 900 (light, dark) and 430 (light);
  Report also at 430. Escape closes Settings.

## 2026-12-24

- Visual match: rebuilt the Report dialog from the original's markup (title and close button, date, three stat tiles,
  rounded bars, note text, primary Close button). Added `Date::short` with a test. Screenshotted on Linux under a virtual
  display at 900 wide, light theme, with sample history. Dark, dim and narrow were not looked at, and the buttons were
  not clicked. Settings and task layouts from an earlier session were never committed and still need doing.
- Accessibility pass (new `app/src/focus.rs` with a test): dialog focus in and out, focus rings, Tab order, spoken names.
  Also stopped persisting egui memory, which had reopened the page partly scrolled. Keyboard use of Report and Settings
  was checked under a virtual display. No screen reader was run.
- Added a calendar popup for the due date (new `core/src/calendar.rs` with tests). Under a virtual display on Linux,
  choosing a day filled the field and Esc closed only the calendar.
- Added OGG and M4A ringtones (`lewton`, `ruaac`, new `core/src/m4a.rs`). Tests decode two short tones generated with
  ffmpeg and feed the MP4 reader truncated and damaged input. fmt, clippy and tests passed on Linux. Not heard, and not
  tried through the file dialog.
- Wrote `docs/HANDOFF.md`. CI passed on all three systems for `e7aa0db`, `ff3f3a0` and `eb0af53`; the `e95180b` macOS job
  was never picked up by a runner.
- Visual match: dialogs, inputs and task rows now use the card palette and DM Sans, plus a card shadow and focus outline.
  Settings and the timer were screenshotted under a virtual display at 900 wide, light theme.
- Built the Notion import with `ureq` and rustls (adds `ring`, ISC/Apache, and `webpki-roots`, CDLA-Permissive-2.0).
  Mapping and input checks have tests; fmt, clippy and tests passed on Linux. No request was sent to Notion, so the
  import is untested against the real service.
- Built window memory (eframe `persistence`), single instance (lock file, no socket) and window shortcuts. A full disk in
  the build sandbox stopped one test run; after cleaning, fmt, clippy and tests passed on Linux. None of the window
  behaviour was tried by hand. The second-launch focus may be ignored by some window managers.
- Built custom themes, theme removal and restore, wallpaper and profile picture. Added the `image` crate with only JPEG
  and PNG. fmt, clippy and tests passed on Linux. File dialogs and the look were not tried by hand.
- Built task projects, notes, templates, toolbar buttons (projects, templates, sort, clear), messages and estimate dots.
  The due date is typed and checked; there is no calendar picker. fmt, clippy and tests passed on Linux. One screenshot
  under a virtual display showed the dots as empty boxes, which was fixed by drawing them. Panels were not clicked through.
- Checked CI: `cf6c6dd` and `2a6a620` show as failed only because no hosted macOS arm64 runner took the job (GitHub
  reported capacity constraints). Linux and Windows passed. For `6ec036f`, Linux and Windows passed and macOS was queued.
- Added custom ringtones (MP3 and WAV): pick, check, copy to the data folder, play, remove, delete on Restore defaults.
  New `core/src/ringtone.rs`. Added `rfd` 0.18 (MIT) and `hound` 3 (Apache-2.0). fmt, clippy and tests passed on Linux.
  The file dialog, adding, removing and playback were not tried in the running app. There is no test for the file deletion.
- Added this log and the rule in `AGENTS.md` to keep it.
- `cf6c6dd`: added Restore defaults to Settings, with an inline confirmation. New `core/src/reset.rs` and test. Updated the
  changelog, porting checklist and TODO. Set up Rust 1.100.1 and `libasound2-dev`; fmt, clippy and tests passed on Linux.
  The button was not clicked through in the running app. CI status was not read after the push.
- Confirmed that CI for `491f46e` shows success.
- `16458ef`: added `docs/TODO.md`.
- `491f46e`: added sounds and desktop notifications, using nanomp3 to avoid MPL code. A build-only Release run built all
  targets. No sound was heard and no notification seen on a real desktop.
- `6b82342`: turned off the Arch debug package, added the Q3 test and Q2 changelog line, updated docs.
