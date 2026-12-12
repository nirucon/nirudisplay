# Changelog

## 0.7.0 (2026-12-12)

Nirufont via NIRUKIT 0.11.0; old fonts remain the fallback. The text is
drawn in Nirufont Mono (NIRUKIT's font pattern: Nirufont Mono,
JetBrainsMono Nerd Font, JetBrains Mono, DejaVu Sans Mono) when Nirufont
is installed; without it the app looks as before. A `font_path` the user
set still wins.

- The check mark of the mode, rate and rotation lists is the Nirufont
  check icon when the font has it, else the old check mark, else `*`.

## 0.6.0 (2026-12-07)

The suite's key standard and look from NIRUKIT 0.6.0 (`nirukit::keys`,
`nirukit::look`); needs NIRUKIT 0.6.0.

- `?` and `F1` open the suite's help overlay with every key, drawn from the
  same key table the window dispatches from (`src/keymap.rs`), so the help
  and the keys cannot drift apart. It replaces the hand-drawn F1 page; the
  mouse tips of that page are now in the lines of the keys they belong to.
  `Esc`, `?`, `F1`, `q` or a click outside closes it, and the arrows and
  PgUp/PgDn scroll it in a small window. In the "Save as" name field `?`
  still types; `F1` always shows the keys.
- `Ctrl+Q` and `Ctrl+W` close the window like `Q` (asking first during a
  preview or with unsaved changes); while an action runs they close at once,
  like `Esc`.
- All earlier keys keep working: `Esc`, `Q`, `Tab`, `Shift+Tab`, the arrows
  and `Shift` with them, `Enter`, keypad `Enter`, `Space`, PgUp/PgDn, `I`,
  `R`, `Ctrl+Z`, `Ctrl+S`, `0`, and `Enter`/`Y`, `Esc`/`N`, `K`, `R` in a
  question. Letter keys still work with Caps Lock. A key with modifiers
  the table does not list does what it did in 0.5.0 (for example
  `Ctrl+Left` moves 1 px, `Alt+I` identifies, `Shift+Esc` closes,
  `Ctrl+Tab` moves the focus): those are read as before, by the key's
  base symbol. Only Super combinations no longer reach NIRUDISPLAY, since
  the window manager owns Super.
- HiDPI: the window lays out in logical pixels and draws them at the
  suite's scale (`NIRU_UI_SCALE`, `ui_scale` in
  `~/.config/niruwm/appearance.toml`, else `Xft.dpi`), and opens at its
  size times that scale. At scale 1 nothing changes: the 33 golden images
  other than help match 0.5.0.
- Errors from `niructl` read "Could not preview the layout: REASON" (save,
  rename, delete, keep, revert and the rest likewise), and an empty profile
  list says "No saved profiles yet: press Ctrl+S to save the layout".
- The focus ring uses the suite's ring width (the same 2 px as before).

## 0.5.0 (2026-12-07)

- The window is built on NIRUKIT, the toolkit the NIRUX GUI apps share:
  the theme, the suite font, drawing and the event loop come from the kit
  instead of copies of NIRUDISPLAY's own (`text.rs`, the theme file
  reader, the inotify watcher, the wake pipe, the cursors and the window
  setup are gone). The RandR, EDID, hotplug and automatic-switching logic
  and every `niructl display` call are unchanged.
- Same look: the 36 golden images (12 views in three themes, against a
  still stand-in for `niructl display`) match 0.4.1 within anti-aliasing,
  at most one pixel per image over the tolerance.
- The frame is painted tile by tile into shared memory instead of with one
  X request (and one round trip) per rectangle and per text label.
- The window follows NIRUWM's `font_path` and the theme NIRUWM publishes on
  the root window, like the other apps on NIRUKIT. `NIRUDISPLAY_TIMING=1`
  prints the time to the first frame.
- Numbers (othala, Xvfb, three runs of 21 starts each, a busy machine):
  first frame 41 to 48 ms (median) before, 31 ms now; memory after the
  first frame 3.4 MB before, 4.7 MB now (the shared-memory tile and the
  glyph cache); binary 1,186,496 bytes before, 1,304,024 now (+9.9 %; the
  musl release 1,315,688 and 1,430,472, +8.7 %). Idle: no CPU time and
  no wake-ups in 10 s, as before.
