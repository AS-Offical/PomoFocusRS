# AGENTS.md

Guidance for coding agents and humans working in this repository. Read it before changing anything.

## What this project is

PomoFocusRS is a native Rust port of [PomoFocus](https://github.com/AS-Offical/PomoFocus), an offline-first Pomodoro timer
(focus, short break and long break timers, tasks, reports with CSV export, themes and wallpapers, sounds). The original is an
Electron app; this one uses egui/eframe and ships as one small executable for Windows, macOS and Linux, plus an Arch package.

Core principle: everything stays on the user's machine. No accounts, analytics or telemetry. Do not add network behaviour.

Current state: the timer, tasks, report, CSV export and a basic Settings dialog, sounds and notifications work. Custom ringtones work for MP3, WAV, OGG and M4A. Custom themes and wallpapers work. The Notion import is built but untried against Notion. `docs/PORTING-NOTES.md` has the checklist.

## Repository map

| Path | Role |
| --- | --- |
| `crates/pomofocus-core/` | Pure logic: timer, accounting, tasks, reports, settings. No UI and no OS dependencies. All behaviour worth testing lives here. |
| `crates/pomofocus-app/` | The egui/eframe desktop app. Binary name `pomofocus`, app id `pomofocus`. Keep it thin. |
| `assets/` | `fonts/` (DM Sans, DM Mono, Fraunces, OFL texts), `icon.png` (1024 px master), `sounds/` |
| `packaging/` | `arch/` (PKGBUILD, desktop entry) and `icons/hicolor/` (16 to 512 px, generated from `assets/icon.png`) |
| `docs/PORTING-NOTES.md` | Feature checklist with exact numbers, strings and defaults taken from the original, and the list of reference quirks (Q1 to Q14) with the decisions made |
| `docs/TODO.md` | What is left to do |
| `docs/WORKLOG.md` | What has been done, newest first |
| `docs/DECISIONS.md` | Why each technology was chosen. Add an entry when you make a lasting decision. |
| `docs/reference/` | Captures and computed styles from the original app, the visual ground truth |
| `prototypes/` | Toolkit experiments. Not part of the workspace and not built by CI. |
| `.github/workflows/` | `ci.yml` (fmt, clippy, tests on three OSes) and `release.yml` (builds, Arch package, GitHub release) |

## Commands

```bash
cargo run --release -p pomofocus-app     # run the app
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --release --locked -p pomofocus-app
```

Linux needs development libraries for building. See the CI workflow for the exact Debian package list.

Run fmt, clippy and the tests before proposing a change. CI runs them on Linux, Windows and macOS with `RUSTFLAGS=-D warnings`.

## Conventions and rules

- Record every action, fix and change in `docs/WORKLOG.md`, in the same commit when possible, with what was and was not
  checked. Never write secrets there.
- Toolchain: `rust-toolchain.toml` pins 1.100.1 and CI uses it. The minimum supported version is 1.95
  (`rust-version` in `Cargo.toml`). If a pinned toolchain cannot be downloaded, building with a newer installed stable works.
- Lints: `unwrap_used` and `expect_used` are denied across the workspace. Handle errors instead. Unsafe code needs an
  explicit `unsafe` block even inside unsafe functions.
- Keep `pomofocus-core` free of UI and OS code so it stays unit-testable. The app crate calls into it.
- Keep `Cargo.lock` committed and build with `--locked`. Versions are pinned on purpose: a recent `owned_ttf_parser` release
  does not compile with the `ab_glyph` version egui pulls in, so do not bump transitive dependencies casually.
- Licences: the whole stack must stay permissive (MIT or Apache-2.0 compatible). Slint was ruled out because shipping it
  requires either GPLv3 or visible attribution; see `docs/DECISIONS.md`. Check the licence of any new dependency before adding it.
- Timer logic is timestamp-based (store the end time and compute what remains), not tick-counting, so accuracy survives
  sleeping, minimising and relaunching.
- Match the original's look using the measurements in `docs/reference/` and `docs/PORTING-NOTES.md`, not by eye.
- Reference quirks: the decisions in `docs/PORTING-NOTES.md` are binding. Q1 to Q6, Q8, Q9, Q11 and Q14 are fixed in this
  port, Q7 is kept, Q10 (page zoom) is dropped. Each fix needs a unit test and a changelog line so the difference from the
  original stays traceable.
- Fonts are SIL OFL 1.1 and their licence texts must ship with every build. The alarm sounds in `assets/sounds/` came from the
  original and have not had a licence check. Do not add new third-party audio without confirming its licence.
- Writing style for docs and the README: plain language, no em dashes, no filler.

## Packaging and releasing

1. Bump `version` in the workspace `Cargo.toml` and `pkgver` in `packaging/arch/PKGBUILD`.
2. Run fmt, clippy and the tests. Merge to `main` and wait for CI to pass.
3. Publish with `git tag vX.Y.Z && git push origin vX.Y.Z`, or run the Release workflow manually and enter the tag in the
   `tag` input. The manual run creates the tag on GitHub at the commit it ran on.
4. The workflow builds Windows (zip), macOS (x86_64 and aarch64 tar.gz), Linux (x86_64 tar.gz) and the Arch package, adds
   `SHA256SUMS.txt`, and creates the release with the text in `RELEASE_NOTES.md`. Versions below 1.0 are pre-releases.
   Builds are unsigned.

The PKGBUILD in the repo uses `SKIP` for the checksum. CI builds the Arch package from the checked-out commit, not from the
remote tag tarball.

## Things to avoid

- Do not commit secrets or tokens, and do not write credentials into git remotes or config files.
- Do not add telemetry, analytics or any automatic network call.
- Do not claim performance numbers you have not measured. If you measure, record the method and the machine.
- Do not copy the original's quirks listed above back in.
- Do not reformat or restructure files you are not changing.
