# Work log

Every action, fix and change, newest first. Say what was checked and what was not.

## 2026-12-24

- Added this log and the rule in `AGENTS.md` to keep it.
- `cf6c6dd`: added Restore defaults to Settings, with an inline confirmation. New `core/src/reset.rs` and test. Updated the
  changelog, porting checklist and TODO. Set up Rust 1.100.1 and `libasound2-dev`; fmt, clippy and tests passed on Linux.
  The button was not clicked through in the running app. CI status was not read after the push.
- Confirmed that CI for `491f46e` shows success.
- `16458ef`: added `docs/TODO.md`.
- `491f46e`: added sounds and desktop notifications, using nanomp3 to avoid MPL code. A build-only Release run built all
  targets. No sound was heard and no notification seen on a real desktop.
- `6b82342`: turned off the Arch debug package, added the Q3 test and Q2 changelog line, updated docs.
