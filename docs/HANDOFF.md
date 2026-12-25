# Handoff, 2026-12-25

For the next agent or person. It replaces earlier handoffs. Also read `AGENTS.md`, `TODO.md`, `PORTING-NOTES.md`,
`DECISIONS.md` and `WORKLOG.md`.

## Task

Rust and egui port of PomoFocus (Electron, v3.4.2), to full production quality. Owner's order: remaining features, then
the visual match, then macOS and the remaining checks. Record every action, fix and change in the docs.

- Repo: `AS-Offical/PomoFocusRS` (public, MIT), branch `main`.
- Reference app: `AS-Offical/PomoFocus` (private, read only).

## State

Features, the visual match and packaging are written. CI passed on Linux, Windows and macOS at `fffc93a`. A build-only
Release run at the same commit built every package. Nothing has been released since 0.1.0.

## Left, and it needs the owner

1. Alarm sound licence: confirm the files in `assets/sounds/` may be redistributed, or replace them. This blocks release.
2. Hand checks on real Windows, macOS and Linux desktops: see `TODO.md`.
3. Confirm `webpki-roots` (CDLA-Permissive-2.0) is acceptable.
4. Then bump the version and push a tag.

## Notes

- Rules: egui 0.38, permissive licences (check every new one), no telemetry or accounts, Notion import is the only
  network feature, each bug fix needs a test and a changelog line, plain writing with no em dashes.
- Sandbox: Rust 1.100.1 from conda-forge via micromamba; install `libasound2-dev`. Set `CARGO_PROFILE_DEV_DEBUG=0`,
  `CARGO_PROFILE_TEST_DEBUG=0` and `CARGO_INCREMENTAL=0`. Screenshots: Xvfb and xdotool. Build artifacts cannot be
  downloaded from the sandbox.
- Pushing needs a token from the owner. No token is stored in the repo.
