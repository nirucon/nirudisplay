# Changelog

## 0.5.0 (unreleased)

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
