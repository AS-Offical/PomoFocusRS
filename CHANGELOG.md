# Changelog

Deviations from the original PomoFocus are listed here so they can be traced to the quirk table in
`docs/PORTING-NOTES.md`.

## Unreleased

- The Notion import button shows the Notion logo.
- Task rows match the original. Delete is now inside the task editor.
- Settings now follows the original's layout, with sections, hints and switches.
- The Report dialog now follows the original's layout, with the date, stat tiles and note text.
- Core: timestamp-based timer, modes, pause, resume, reset, skip, auto-start, session accounting, long-break cycle,
  settings with defaults and clamping, tolerant JSON loading. No UI yet.
- Q9 fixed: focus, short and long durations are clamped to 180, 60 and 90 minutes.
- Q11 fixed: a session that ended while the app was closed is still credited. If it ended more than five minutes ago, no
  alarm or notification is produced.
- Q7 kept: skipping a focus session always leads to a short break and is never credited.
- Changing a duration only updates an idle timer when that mode's own length changed (the original reset any idle timer).

- Restore defaults in Settings asks for confirmation inside the dialog, then erases settings, timer, tasks and history.

- Keyboard and screen reader support: focus moves into dialogs and back to the button that opened them, header and
  toolbar buttons show a focus ring and are tabbed left to right, and the timer, status lines, task buttons and report
  bars have spoken names.
- The page opens at the top. Only window geometry is remembered between runs.
- A calendar picks the task due date. The date can still be typed. Weeks start on Monday.
- Custom ringtones: MP3, WAV, OGG (Vorbis) or M4A (AAC-LC), up to 3 MB and 60 seconds. The original accepted whatever
  the browser engine could play, so Opus, FLAC and HE-AAC files work there and not here.
- Q4 fixed: Restore defaults also deletes custom ringtones.

- Tasks: projects, notes, templates, sort, clear completed from the toolbar, short confirmation messages, estimate dots
  and a checked due date.
- Q6: the Templates panel has no dead "Restore defaults" button.

- Custom themes, removing and restoring built-in themes, wallpaper (PNG or JPEG) and profile picture.

- Window size, position and maximised state are remembered. A second launch brings the first window forward. F11 full
  screen, Ctrl/Cmd+Shift+T always on top, Ctrl/Cmd+W closes.

- Notion import. It talks to api.notion.com directly, over HTTPS, only when the import button is pressed.

## Timer screen (unreleased)

- Timer card with mode tabs, ring, clock, Start, Reset, Skip and Space shortcut.
- Header and task area drawn to match the original. Apart from Report, Settings and mute, their buttons do nothing yet.
- Settings and timer state are saved between launches.
- Fixed Q14: the active tab is readable in dim mode.
- Tasks: add, edit, delete, complete and select, saved between launches.
- Fixed Q1: Clear completed removes finished tasks.
- Fixed Q3: tag and due date are shown in the list.
- Settings dialog: durations, long-break interval, daily goal, automation, appearance and the five built-in themes.
- Fixed Q2: the Settings dialog has no premium banner or feature strip.

## Sound and notifications (unreleased)

- Five alarm ringtones, button sounds, optional ticking, volume, a mute button and settings for each.
- A desktop notification when a session ends.
- Deviation: choosing a ringtone plays it; there is no separate preview button.
- Custom ringtones are not built yet.

## Report (unreleased)

- Report dialog: last seven days bar chart, focus hours, Pomodoro count, tasks done, daily goal, Clear history.
- Q8 fixed: CSV cells that start with `=`, `+`, `-`, `@`, tab or carriage return get a leading `'`.
- Deviation: Download CSV writes `pomofocus-report.csv` to the Downloads folder (a number is added if the name exists)
  and shows the path. There is no native save dialog yet, because the file-dialog crates need extra system libraries
  on Linux. To be revisited.
