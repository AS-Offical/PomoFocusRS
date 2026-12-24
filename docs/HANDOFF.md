# Handoff, 2026-12-24

For the next agent or person. It replaces earlier handoffs. Also read `AGENTS.md`, `TODO.md`, `PORTING-NOTES.md`,
`DECISIONS.md` and `WORKLOG.md`.

## Task

Rust and egui port of PomoFocus (Electron, v3.4.2), to full production quality. Owner's order: remaining features, then
the visual match, then macOS and the remaining checks. Record every action, fix and change in the docs.

- Repo: `AS-Offical/PomoFocusRS` (public, MIT), branch `main`.
- Reference app: `AS-Offical/PomoFocus` (private, read only).

## State

Code is at `eb0af53`. CI passed there on Linux, Windows and macOS. `e95180b` shows as failed only because no macOS runner
took the job; the later runs include its code.

## Done

- Before 2026-12-24: timer, timer screen, basic tasks, basic Settings and themes, seven day report with CSV, saved state.
- Sounds and desktop notifications; custom ringtones (MP3, WAV).
- Restore defaults.
- Tasks: projects, notes, templates, sort, clear completed, messages, estimate dots, checked due date.
- Custom themes, built-in theme removal and restore, wallpaper, profile picture.
- Window memory, single instance, full screen, always on top, close shortcut.
- Notion import.
- Shared card style for dialogs, inputs and task rows; card shadow; focus outline.

## Not verified

- No sound heard and no notification seen on a real desktop.
- Nothing run by hand on Windows or macOS.
- File dialogs, most new buttons and panels, and the window behaviour have not been clicked through.
- No request has been sent to Notion.
- The restyled Report has not been looked at. Screenshots covered the timer, task rows and Settings (light), and the
  timer and tasks in dark mode and a narrow window.
- The Arch debug package fix is unconfirmed.

## Left to do

1. OGG and M4A ringtones (check decoder licences first), a calendar date picker, an accessibility pass.
2. Visual match: Settings, Report and task layouts, logo, session line font, side by side with `docs/reference/`.
3. Hand checks on Linux, Windows and macOS.
4. Release: alarm sound licence (owner's decision, blocks release), release notes, version bump, Windows installer and
   portable, macOS dmg, AppImage, deb, rpm, remove `prototypes/`.

## Notes

- Rules: egui 0.38, permissive licences (check every new one), no telemetry or accounts, Notion import is the only
  network feature, each bug fix needs a test and a changelog line, plain writing with no em dashes.
- `webpki-roots` (CDLA-Permissive-2.0) came in with the Notion import; the owner has been asked to confirm it.
- Sandbox: Rust 1.100.1 from conda-forge via micromamba; install `libasound2-dev`. Set `CARGO_PROFILE_DEV_DEBUG=0`,
  `CARGO_PROFILE_TEST_DEBUG=0` and `CARGO_INCREMENTAL=0`, or `target/` can fill the disk. Screenshots: Xvfb and xdotool.
- GitHub job logs could not be downloaded from the sandbox; job status and annotations can be read through the API.
- Pushing needs a token from the owner. Tokens pasted into chat should be revoked and replaced with a fine-grained one
  limited to these two repositories. No token is stored in the repo.
