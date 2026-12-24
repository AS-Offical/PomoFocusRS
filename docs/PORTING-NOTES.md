# Porting notes: PomoFocus (Electron, v3.4.2) → PomoFocusRS

Source of truth: <https://github.com/AS-Offical/PomoFocus> at `main` (read-only). Every item below was taken from the
reference code (`index.html` script, `core.js`, `main.js`, `audio.js`, `preload.js`, packaging files), not from memory.
Where the reference is ambiguous, the rule is **copy the reference exactly**. Items that look like reference bugs are
listed in [§ Reference quirks](#reference-quirks-need-a-decision) and are **not** ported or fixed until agreed.

Legend: `[ ]` not started · `[x]` done and verified · `[~]` agreed deviation (note why).
An unticked item that starts with "Partly" is partly built; the note says what is missing. A tick means the code and its
unit tests or a Linux run cover it. Nothing has been checked by hand on Windows or macOS.

Reference screenshots: captured by running the real Electron reference under Xvfb with the three fonts installed locally
(without them Chromium silently falls back, because the reference loads fonts from Google Fonts at runtime and this
sandbox is offline). Light / dark / dim at 900×820 and 430×770 are in `docs/reference/`; computed styles of the key
elements are in `docs/reference/computed-styles-w900.json`. A capture of the original with a wallpaper applied is in
`docs/images/screenshot-wallpaper.png` (1456×819, not one of the two reference sizes). Caveats: Xvfb, software
GL, no fractional scaling, Linux only.

---

## 1. Timer

- [x] Three modes: **Pomodoro** (`focus`), **Short Break** (`short`), **Long Break** (`long`). Defaults 25 / 5 / 15 min.
- [x] Start / Pause (one button, label `START` / `PAUSE`), Reset (current mode only), Skip.
- [x] **Timestamp based**: store `end_at`; remaining = `ceil((end_at - now) / 1s)`, clamped to ≥ 0. Re-evaluated on a short
      interval and whenever the window becomes visible/focused again (reference: 250 ms + `visibilitychange`).
- [x] Pause clears `end_at` and keeps `remaining`. Start with `remaining <= 0` first resets to the mode duration.
- [x] Switching mode (tab click) while running **stops** the timer and resets `remaining` to that mode's duration. No prompt.
- [~] (Differs: only a change to the current mode's own length updates the idle timer.) Changing a duration in Settings while that mode is selected and not running updates `remaining` immediately.
      Durations are clamped to ≥ 1 min in the reference JS (the HTML `max` attributes are 180 / 60 / 90; see quirk Q9).
- [x] Long-break interval (default 4, min 2, max 12) and daily goal (default 8, min 1, max 24).
- [ ] Partly (no toast; sound and notification not heard or seen on a real desktop). **Completion** (`advance(credit = true)`): record `{date: local day, mode, mins: configured duration of that mode,
      task: active task title if focus else ""}`; focus → `completed += 1`, active task `pomos += 1`; if `auto_check` and
      `pomos >= estimate` the task becomes done; play alarm if `alarm`; toast; notification if enabled.
- [x] Next mode after focus completion: `long` if `completed % long_interval == 0`, else `short`. After any break: `focus`.
- [x] **Skip** (`advance(false)`): no record, no `completed`, no task `pomos`, no alarm/toast/notification. Skipping from focus
      always goes to `short` (never `long`); skipping a break goes to `focus`.
- [x] Auto-start: after a *credited* focus → start the break if `auto_break`; after a *credited* break → start focus if
      `auto_focus`. Never after Skip.
- [x] Relaunch while running: if `end_at` is in the future the timer continues; if it already passed, the session is
      **completed and credited** on launch (reference calls `advance(true)`), which also plays the alarm (see quirk Q11).
- [ ] Partly (built, not heard on real audio hardware). Optional **ticking** sound: once per displayed second, **focus mode only**, synthesized 1100 Hz blip, ~40 ms,
      gain 0.04 with exponential decay.
- [x] Session line: `#{completed + 1} · {time to focus | a short pause | a longer reset}`.
- [x] "Meta" line: `Ready when you are` / `Focusing on {active task title or "your work"}` (shown while running).
- [x] Window title: `MM:SS — {Pomodoro|Short Break|Long Break} | PomoFocus`.
- [~] (Q12: the ring is drawn instead. It updates four times a second with no easing.) Progress along the top of the card = `1 - remaining / duration`, clamped 0..1, eased width (~0.6 s).
      (The markup also contains an unused circular `dial`/`ring`; see quirk Q12.)

## 2. Tasks, projects, templates

- [~] (No Notion source id yet.) Task fields: `id`, `title` (≤ 100), `project`, `note`, `estimate` (1–8 in the form), `tag`, `due` (date), `pomos`,
      `done`, optional `source_id` (Notion). IDs are millisecond timestamps in the reference; any unique id is fine as long as
      old data imports.
- [x] (The date picker is a calendar popup; the date can also be typed.) Add task (inline editor): name (required), project (select, "No project"), notes, sessions, tag, **due date (native
      date picker)**. New task becomes the **active task**.
- [x] Edit task, Delete task (if it was active, the first remaining task becomes active, else none).
- [ ] Partly (only the title is clickable). Click a task row = make it active (toast `Now focusing on “{title}”`). Active, not-done task is highlighted.
- [x] Check button: done ⇄ reopen. Completing sets `pomos = max(pomos, estimate)`; toasts `Task complete. Nicely done.` /
      `Task reopened`.
- [x] Estimate dots (max 8) + `pomos/estimate` label; done tasks show `estimate/estimate`.
- [x] "Move checked tasks to bottom" (`check_to_bottom`, default on): stable sort by `done` on every render.
      Sort button: sort by `done`, then `id`.
- [x] Clear completed (see quirk Q1).
- [x] Empty state text: `A clear list makes room for good work.`
- [~] (Floating panel.) Projects: add (unique, trimmed), remove (clears `project` on tasks using it). Shown in the same inline slot.
- [~] (Floating panel.) Templates: "Save template" in the task editor (needs a title; toast `Add a task name first` / `Template saved`);
      Templates dialog lists them with `Add` (creates a fresh task: new id, `pomos 0`, `done false`, becomes active).
      Empty text: `No templates saved. Save one from the task editor.`
- [ ] Partly (Settings, Report and the inline editor only, focus return not checked). Task/Template/Project/Notion dialogs and Settings/Report dialogs behave as in the reference: modal dialogs for
      settings/report/templates/notion, inline editor for task/projects. `Esc` closes. Focus returns to the opener.

## 3. Reports

- [x] "Last 7 days": today and the previous six local calendar days.
- [x] Stats: focus hours = `round(total_minutes / 60 * 10) / 10` + `h`; Pomodoros = number of focus records in range
      (so it stays right after duration changes); Tasks done = all done tasks.
- [ ] Partly (no date in the header). Bar chart, one bar per day: height `max(2, minutes / max_minutes * 78)` %, label above `X.Yh` (empty if 0), weekday
      initials (first 2 letters) below. Header shows `LAST 7 DAYS` and today's short date; second header `Goal {n} / day`.
- [ ] Partly (no note text). Note text under the chart (copy verbatim). Buttons: Download CSV, Clear history (no confirm), Close.
- [~] (No native save dialog: the file goes to the Downloads folder.) CSV: header `date,type,minutes,task`; every field double-quoted with `"` doubled; `\n` line breaks; default file name
      `pomofocus-report.csv`; native **save dialog**. (Quirk Q8: spreadsheet formula injection.)

## 4. Themes, appearance, wallpaper, dim

- [x] Built-in themes `[id, name, bg, bg2, accent]`:
      `tomato Tomato #a84336 #92392f #b84f40` · `ocean Tide #397782 #2d6570 #418b94` ·
      `forest Moss #52745b #3f6049 #5d8566` · `sand Ochre #9c7343 #806037 #a27b4a` · `rose Rose #a55068 #8c4057 #af536d`.
- [~] (PNG and JPEG pictures only for wallpaper and avatar.) Custom themes: colour picker + name (≤ 16, default `Custom N`), max **12**, id `c{timestamp}`, only `#rrggbb`
      accepted on load. For a custom colour: if relative luminance > 0.3 use `mix(colour 55%, black)`; bg2 = 82 % of that
      mixed with black; accent = 90 % of it mixed with white.
- [x] Remove any theme (built-ins are hidden, customs deleted) except the last remaining one; `Restore built-in themes`.
      If the selected theme disappears, fall back to the first available.
- [ ] Partly (Auto has not been checked against a live OS theme change). Appearance: Light / Dark / Auto (follow OS, live). Dark palette = each theme colour mixed 24 % with `#0e0c0b`.
- [ ] Partly (simpler gradient, no noise). Background: radial gradient centred at 50 % / 7 % (`mix(bg 84% , white)` → `bg` at 50 % → `bg2`). Faint noise
      overlay (9 % overlay blend) in the reference; optional.
- [ ] Wallpaper: choose an image → downscale to **max edge 1800 px**, store JPEG q ≈ 0.78 inside app data; drawn with
      `cover` under a veil (`#271b18aa`); removable at any time (button text `Choose image` / `Change`, `Remove`);
      toasts `Wallpaper saved on this device` / `Wallpaper removed` / `No wallpaper to remove`.
- [ ] Partly (dim colours only, no veil or fade). **Dim while focusing** (`dim_when_running`): only while the timer runs; veil `#211d1a88` (wallpaper) or
      `#211d1a75` over the gradient; outer background `#080706`; smooth fade (~0.35 s). No visible seams/strips at the
      window edges (the reference had this bug class; see its `AGENTS.md`).
- [ ] Avatar: round header button, click to pick an image, downscale to max edge 400 px, JPEG q ≈ 0.8; fallback shows an
      initial (hard-coded `K` in the reference; see quirk Q5).
- [ ] Motion: respect "reduce motion" where the OS exposes it.

## 5. Sound

- [ ] Partly (built, not heard on real audio hardware). Five alarm ringtones (`alarm-acapella` Acapella, `alarm-boom` Boom, `alarm-danger` Danger, `alarm-faaah` Faaah,
      `alarm-stinger` Stinger), default Acapella. Click sound `click.mp3`.
- [ ] Partly (no toasts). Master volume 0–1 (default 0.85, step 0.05, applies to everything); mute button in the header (`soundOn`);
      toasts `Sounds on` / `Sounds muted`.
- [ ] Partly (buttons and checkboxes, ringtone choices excluded; not heard on real hardware). Button sounds (`ui_sounds`, default on): click on every enabled button except the ringtone preview buttons.
      Releasing the volume slider plays a click.
- [ ] Partly (no separate preview button per row). Ringtone list: radio group, preview button per row, selecting a row selects *and* plays it.
- [ ] Partly (MP3, WAV, OGG Vorbis and AAC-LC; not tried on a desktop). Custom ringtone: file ≤ **3 MB**, must decode, duration ≤ **60 s** (error strings in `audio.js`), name = file name
      without extension, ≤ 40 chars; add selects and plays it; removable (`Ringtone removed`). If the selected ringtone no
      longer exists fall back to the first built-in.
- [ ] Partly (built, not heard on real audio hardware). Alarm plays **once**; any key press or pointer press stops it.
- [ ] Partly (the hint is always shown in Settings while muted). Muted + user presses a preview: hint `Sounds are muted. Use the speaker icon in the header to unmute.`
- [ ] Error toasts are throttled (once per 8 s).

## 6. Notifications and window

- [ ] Partly (sent through notify-rust, not seen on a real desktop on any OS). Desktop notification at session end, title `Pomofocus`, body `Focus session complete. Time for a break.` /
      `Break is over.` Setting `notification` (default on).
- [~] (Not tried by hand.) Window: default 900×820, minimum 380×560, remembers size, position (only if still on a connected display) and
      maximised state. Saves are debounced (~400 ms) and atomic.
- [~] (Not tried by hand.) Single instance: a second launch focuses (and restores) the first window.
- [~] (No zoom, see Q10. Not tried by hand.) Shortcuts: `Space` start/pause (not while a dialog/inline editor is open, and not when a text field, select, button,
      link or radio has focus); `Esc` closes dialogs; `F11` fullscreen; `Ctrl/Cmd+Shift+T` always on top;
      `Ctrl/Cmd +/-/0` zoom (steps of 0.5 within ±3 — decision needed for a native UI, see Q10); `Ctrl+W` closes on
      Windows/Linux. macOS keeps a standard app menu.
- [ ] Partly (Linux app id and desktop entry only). App identity: Windows AppUserModelID `io.github.as-offical.pomofocus`; Linux WM_CLASS / app-id `pomofocus` with
      `pomofocus.desktop`; macOS bundle id (to be chosen, keep the reverse-DNS above).

## 7. Settings dialog (all controls)

Timer (3 durations, long interval, goal) · Automation toggles: `auto_check`, `check_to_bottom`, `auto_break`,
`auto_focus`, `ticking`, `alarm`, `notification`, `dim_when_running` · Sound (`ui_sounds`, volume, ringtone list, upload) ·
Appearance (Light/Dark/Auto), wallpaper, theme grid, add/remove custom theme · **Restore defaults** (confirm text:
`Reset all settings and erase tasks, projects, templates, wallpaper, profile picture, and report history?`).
Toggles are switches (`role=switch`); radio groups are `role=radiogroup`.

- [ ] Partly (compare against the original). All of the above, with the same defaults as `defaults` in `index.html`:
      `appearance light, soundOn true, uiSounds true, volume .85, ringtone alarm-acapella, durations 25/5/15,
      autoBreak false, autoFocus false, ticking false, alarm true, notification true, goal 8, longInterval 4,
      checkToBottom true, autoCheck false, theme tomato, dimWhenRunning false`.

## 8. Notion import (the only network feature)

- [~] (Not tried against Notion.) Dialog fields: integration token (password), data source / database ID; token is never persisted; cleared when the
      dialog closes.
- [~] (Not tried against Notion.) Request shape from `core.js`: `GET https://api.notion.com/v1/databases/{id}` with `Authorization: Bearer`,
      `Notion-Version: 2026-03-11`; source id = `data_sources[0].id` or the given id; then up to **5** pages of
      `POST /v1/data_sources/{sourceId}/query` following `next_cursor` while `has_more`.
- [~] (Not tried against Notion.) Body limit **12 000 bytes** (HTTP 413 `Request too large.` in the browser build; here: reject oversized input with the
      same text). Missing input → `Add your Notion integration token and data source ID.` API errors surface Notion's
      `message`, else `Notion could not read that database. Check the token, ID, and sharing permissions.` /
      `Notion could not query that database.`; anything else `Could not connect to Notion.`
- [~] (Not tried against Notion.) Import mapping: title = joined `plain_text` of the first `title` property (skip empty); project = first `select`
      value (added to `projects` if new); skip rows whose `source_id` already exists; new tasks: `note "Imported from
      Notion"`, `estimate 1`, `pomos 0`, `done false`. Status text `Imported N task(s).`, dialog closes after ~0.9 s.

## 9. Persistence and robustness

- [ ] Partly (atomic writes to three JSON files, no version number or debounce). Reference state key `pomo-state` (JSON). New app: versioned JSON in the OS app-data dir, atomic write (temp +
      rename), debounced saves (the reference saves ~250 ms after a change), forced save on start/exit.
- [ ] Partly (settings, timer and tasks load tolerantly, custom themes do not exist yet). Missing fields get defaults; non-array lists become `[]`; invalid custom themes are dropped; invalid JSON → defaults.
- [~] (Ringtones only.) Custom ringtones: stored as files next to the state (not inside the JSON); wallpaper/avatar likewise.
- [ ] One-time import of the Electron app's data: **optional**, not blocking (data lives in Chromium LevelDB/IndexedDB,
      so only feasible via an export; to be evaluated in milestone 2).

## 10. Accessibility (reference baseline to match or beat)

- [ ] Dialog semantics (`role=dialog`, labelled title, focus moved in and returned on close).
- [ ] Toggles = switches; ringtone and appearance and theme groups = radio groups; timer has `role=timer`.
- [ ] Partly (timer buttons, Settings, Report and the task checkbox). Every icon button has a label (`Reset timer`, `Skip to next`, `Mute all sounds`, `Manage projects`,
      `Import from Notion`, `Task templates`, `Sort tasks`, `Clear completed`, `Edit task`, `Mark complete` / `Reopen task`,
      `Change wallpaper`, `Choose profile picture`, `Close`).
- [ ] Partly (painted timer buttons only, in the accent colour). Visible focus ring (2 px accent outline, white on the header) for every control.
- [ ] Toolkit limits documented honestly in the README once the toolkit is chosen.

## 11. Assets, fonts, licences

- [ ] Partly (built into the binary, licence unchecked). `sounds/*.mp3` (5 alarms + `click.mp3`, ~290 KB total) and `build/icon.png` (1024², RGBA) are reused.
      **Sound licence is an open item in the reference** (`PLAN.md`); keep the same warning in the README.
- [ ] Partly (bundled with OFL texts, not re-checked against upstream). Fonts: the reference loads **DM Sans** (UI), **DM Mono** (clock), **Fraunces** (display/titles) from Google Fonts at
      runtime. All three are published under the SIL OFL 1.1 on Google Fonts, which permits bundling; this must be
      re-verified against each family's upstream repository and the OFL text shipped with the binary. Remote fonts are not
      allowed in this app, so they get bundled.
- [~] (Own line drawings, approximate. A plain "N" stands in for the Notion logo.) Icons: the reference uses inline SVG symbols (line icons, 24×24, stroke 1.75) and a Notion logo SVG. Check the
      origin/licence of each symbol before copying; otherwise redraw or use an MIT/ISC/Apache icon set.

## 12. Packaging parity (what the reference ships)

Windows NSIS + portable x64 · macOS dmg x64 + arm64 · Linux AppImage, deb, rpm · Arch `PKGBUILD` (hicolor icons
16–512 px, `.desktop` with `StartupWMClass=pomofocus`, licence in `/usr/share/licenses`). Artifact naming in the reference:
`${name}-${version}-${os}-${arch}.${ext}`. Unsigned. Release drafts are created from `v*` tags.

---

## Reference quirks (need a decision)

**Decisions (owner, 2026-12-11): fix the bugs; verification on Windows/macOS is delegated to the CI runners; for Q10
"do what's best".** Resulting plan, one row per quirk below: Q1, Q2, Q3, Q4, Q5, Q6, Q8, Q9, Q11, Q14 are **fixed as proposed**;
Q10 is **dropped** (no page zoom and no UI-scale setting: native toolkits follow the OS scale factor, and a second scale
knob adds complexity for no clear user benefit; revisit only if an accessibility need appears); Q12 **ring** (corrected, see table); Q7 is
**kept** (it is not a defect: skipping never counts as a completed session, so it can never trigger a long break); Q13 is
not applicable. Each fix gets a unit test and a line in the changelog so the deviation from the reference is traceable.

| # | What the reference does | Proposal |
| --- | --- | --- |
| Q1 | **Clear completed** (`#moreTasks`) checks `tasks.filter(t => !t.done)` (the *unfinished* ones): it asks "Clear completed tasks?" whenever any unfinished task exists, and says "No completed tasks to clear yet." when every task is done. The filter condition is inverted. | Fix: act when ≥ 1 task is done; confirm; remove done tasks. |
| Q2 | The Settings dialog opens with a banner `PREMIUM · UNLOCKED … Every feature is available in this local edition` and a "Custom timer lengths / Focus themes / Detailed reports / Project task tags" strip; the footer link `Settings` has id `premiumLink`. This is leftover parody of a paid tier. | Drop the banner and strip; keep the footer link. |
| Q3 | Task `tag` and `due` are collected and stored but **never shown** in the task list. | Show both (small, unobtrusive) because a date picker with no visible result is pointless. Needs your OK. |
| Q4 | "Reset all" does not delete custom ringtones (they are in IndexedDB) although the confirm text promises to erase "everything" except that. | Also delete custom ringtones. |
| Q5 | The avatar fallback initial is a hard-coded `K`. | Use a neutral glyph or no initial. |
| Q6 | The Templates dialog shows a **Restore defaults** button that has no handler there (only Settings binds it): a dead button. | Remove it from Templates. |
| Q7 | Skipping a focus session always goes to a *short* break, even if the next credited session would have been a long break. | Port as is (it is deliberate-looking and harmless). |
| Q8 | CSV fields are quoted but not protected against spreadsheet formulas (`=`, `+`, `-`, `@` prefixes in task titles). | Prefix such cells with `'`. Changes CSV bytes vs the reference. |
| Q9 | Duration inputs: HTML `max` is 180/60/90 but JS only enforces ≥ 1, so larger values typed in are accepted. | Clamp to the documented maxima. |
| Q10 | Zoom (`Ctrl +/-/0`) scales the web page. A native UI has no page zoom. | Replace with an optional UI-scale setting only if the toolkit supports it cheaply; otherwise drop and tell you. |
| Q11 | If the app is relaunched after a running timer's end time has passed, the session is credited and the alarm sounds at launch (even hours later). | Port the crediting; suppress the *sound* when the end was more than a few minutes ago and show the toast only. Needs your OK. |
| Q12 | **Retracted.** I first read the CSS incompletely and wrongly concluded the circular ring was unused. Running the reference shows the ring **is** the main progress indicator (300 px SVG circle, r 136, stroke 5, `stroke-dasharray 855`, round caps, starts at 12 o'clock, 1 s linear transition); the 4 px bar along the card top is hidden/covered by the redesign. | Port the **ring**. |
| Q13 | README download table lists `3.4.0` file names while the release is `3.4.2`. | Irrelevant here; noted for the changelog. |
| Q14 | In *dim while focusing* the active mode tab keeps a white pill (`#fff`) while its text colour becomes the light dim ink (`#e9dfd8`): nearly invisible text (seen in `docs/reference/w900-dim.png`). | Fix: active pill uses the dim `soft` surface; text keeps contrast ≥ 4.5:1. |

## Toolkit-dependent items (decided in `docs/DECISIONS.md` after the prototypes)

Gradients and image backgrounds with fade · custom fonts and OpenType features (`tabular-nums` for the clock) ·
native-looking date picker · text input/IME · screen-reader support · fractional scaling · notifications on each OS ·
native file dialogs. Any item the chosen toolkit cannot do will be reported as a trade-off before it is dropped.


## Measured reference layout (900×820 window, light, computed styles)

Shell max-width 640 (centred; page scrolls vertically). Brand `Fraunces 700 21px, -0.5px`. Nav pills `DM Sans 600 13px`,
40 px high, radius 99, fill `#ffffff1f`, 1 px `#ffffff38`. Timer card **490 px wide, radius 32, paper `#fffbf6`, ink
`#3b2f2a`**, shadow `0 30px 70px -20px` dark-tinted. Mode tabs: a 320×41 pill container (`soft #f6ece4`), each tab 33 px
high radius 99, `DM Sans 600 13px`; active tab white. Dial 300×300 (`min(300px, 74vw)`), clock **DM Mono 500 74px,
letter-spacing -3px**, meta `DM Sans 12.5px #a08c82`. START **176×56 pill, DM Sans 700 14px, letter-spacing .16em (2.24px)**,
fill accent `#b84f40`, 5 px lower "press" edge, soft drop shadow. Round buttons 46×46 `soft`, icon `#7d6a61`. Session line
`DM Sans 12px` with the bold part in DM Mono 500. Tasks title `Fraunces 600 24px`. Add-task button 520×62, dashed outline,
radius 20, fill `#ffffff10`. Dim: card `#181513`, ink `#e9dfd8`, top bar/tasks/footer at 55 % opacity (100 % on hover),
page near-black.
