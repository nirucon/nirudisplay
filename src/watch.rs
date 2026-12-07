//! Knowing when the display state may have changed, without asking.
//!
//! The window used to run `niructl display status --json` every 2 s (every
//! second during a preview), and each run made `xrandr` reprobe every output
//! and read its EDID over DDC. Now it listens: RandR events on the root window
//! say when the hardware or the layout changed, inotify says when `niructl`
//! wrote the profile file or the preview transaction, and a stamp guard keeps
//! the window's own status read from triggering another one. A burst of
//! changes is debounced into one refresh. NIRUKIT's event loop does the
//! waiting: it wakes for the worker, for inotify on the folders below and
//! for X events, and never polls.

use std::{
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

/// How long the window waits after the last change before it refreshes.
pub const DEBOUNCE: Duration = Duration::from_millis(300);
/// A steady stream of changes still refreshes at least this often.
pub const DEBOUNCE_MAX: Duration = Duration::from_millis(1000);

/// A trailing debounce: the refresh runs `DEBOUNCE` after the last change,
/// and never later than `DEBOUNCE_MAX` after the first one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Debounce {
    first: Option<Instant>,
    last: Option<Instant>,
}

impl Debounce {
    /// Record one change.
    pub fn note(&mut self, now: Instant) {
        self.first.get_or_insert(now);
        self.last = Some(now);
    }

    /// When the refresh is due, if a change is pending.
    pub fn due_at(&self) -> Option<Instant> {
        let first = self.first?;
        let last = self.last?;
        Some((last + DEBOUNCE).min(first + DEBOUNCE_MAX))
    }

    /// How long the event loop may sleep, or `None` for "until an event".
    #[cfg(test)]
    pub fn timeout(&self, now: Instant) -> Option<Duration> {
        self.due_at().map(|at| at.saturating_duration_since(now))
    }

    /// True once, when the refresh is due; the debounce is then reset.
    pub fn take(&mut self, now: Instant) -> bool {
        match self.due_at() {
            Some(at) if now >= at => {
                *self = Self::default();
                true
            }
            _ => false,
        }
    }

    #[cfg(test)]
    pub fn pending(&self) -> bool {
        self.first.is_some()
    }
}

/// A fingerprint of the screen's RandR state: the change stamps
/// (`timestamp`, the last time a layout was set, and `config_timestamp`,
/// the last time the hardware changed), the screen size, every CRTC's
/// geometry, mode, rotation and outputs, and every output's connection.
/// It is read with `GetScreenResourcesCurrent`, which does not probe.
pub type Stamps = u64;

/// Decides whether a RandR event needs a new status read.
///
/// `niructl display status` runs `xrandr --query`, which reprobes every
/// output; on some drivers that alone sends output or property events. The
/// stamps are recorded after every status read, so an event that only
/// reports the window's own reprobe finds them unchanged and is dropped,
/// and the window cannot feed itself a reload loop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StampGuard {
    seen: Option<Stamps>,
}

impl StampGuard {
    /// Remember the stamps a status read was made at.
    pub fn record(&mut self, stamps: Option<Stamps>) {
        if stamps.is_some() {
            self.seen = stamps;
        }
    }

    /// True when the stamps differ from the last status read, or when they
    /// cannot be read at all (then every event counts).
    pub fn changed(&self, stamps: Option<Stamps>) -> bool {
        match (stamps, self.seen) {
            (Some(now), Some(seen)) => now != seen,
            _ => true,
        }
    }
}

/// The identity of a file's content as far as a reload cares: inode, size,
/// modification time. `None` when the file does not exist.
pub type FileStamp = Option<(u64, u64, i64, i64)>;

pub fn file_stamp(path: &Path) -> FileStamp {
    let meta = std::fs::metadata(path).ok()?;
    Some((meta.ino(), meta.len(), meta.mtime(), meta.mtime_nsec()))
}

/// The NIRUWM configuration directory, as `niructl` and the theme use it.
pub fn config_dir() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config")
        })
        .join("niruwm")
}

/// The NIRUWM state directory that holds `display-preview.toml`.
pub fn state_dir() -> PathBuf {
    std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".local/state")
        })
        .join("niruwm")
}

/// The two files whose content decides the profile list and the preview.
pub fn display_files() -> [PathBuf; 2] {
    [
        config_dir().join("displays.toml"),
        state_dir().join("display-preview.toml"),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_burst_of_changes_is_one_refresh_300_ms_after_the_last() {
        let t0 = Instant::now();
        let mut d = Debounce::default();
        assert_eq!(d.timeout(t0), None, "nothing pending: block forever");
        assert!(!d.take(t0));
        d.note(t0);
        d.note(t0 + Duration::from_millis(100));
        d.note(t0 + Duration::from_millis(200));
        assert!(!d.take(t0 + Duration::from_millis(400)), "too early");
        assert_eq!(
            d.timeout(t0 + Duration::from_millis(400)),
            Some(Duration::from_millis(100))
        );
        assert!(d.take(t0 + Duration::from_millis(500)));
        assert!(!d.take(t0 + Duration::from_millis(600)), "only once");
        assert!(!d.pending());
    }

    #[test]
    fn a_steady_stream_of_events_still_refreshes_within_a_second() {
        let t0 = Instant::now();
        let mut d = Debounce::default();
        let mut refreshed_at = None;
        for step in 0..30u64 {
            let now = t0 + Duration::from_millis(step * 100);
            if d.take(now) {
                refreshed_at = Some(step * 100);
                break;
            }
            d.note(now);
        }
        assert_eq!(refreshed_at, Some(1000));
    }

    #[test]
    fn the_windows_own_reprobe_cannot_start_a_reload_loop() {
        let mut guard = StampGuard::default();
        assert!(guard.changed(Some(57)), "nothing recorded yet");
        // The window reads the status; niructl's xrandr --query reprobes and
        // the driver sends output/property events, but the fingerprint
        // recorded after the read is the one the events report.
        guard.record(Some(57));
        assert!(!guard.changed(Some(57)), "own reprobe is no change");
        // A cable, `xrandr --output … --mode …` or a new screen size
        // changes the fingerprint.
        assert!(guard.changed(Some(58)), "a new layout");
        // Without RandR every event counts, and an unreadable read keeps
        // the last good fingerprint.
        assert!(guard.changed(None));
        guard.record(None);
        assert!(!guard.changed(Some(57)));
    }

    #[test]
    fn a_file_stamp_changes_with_the_file() {
        let root = std::env::temp_dir().join(format!("nirudisplay-watch-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let file = root.join("displays.toml");
        assert_eq!(file_stamp(&file), None);
        std::fs::write(&file, b"x").unwrap();
        let before = file_stamp(&file);
        assert!(before.is_some());
        assert_eq!(before, file_stamp(&file));
        std::fs::write(root.join("displays.new"), b"xy").unwrap();
        std::fs::rename(root.join("displays.new"), &file).unwrap();
        assert_ne!(
            before,
            file_stamp(&file),
            "the rename into place is a change"
        );
        std::fs::remove_dir_all(root).unwrap();
    }
}
