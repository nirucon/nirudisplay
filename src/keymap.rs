//! NIRUDISPLAY's keys: one table for what a key does and for the help
//! overlay (`?`, `F1`), so the two cannot drift apart. The suite's standard
//! keys come first; the keys NIRUDISPLAY had before keep working (`q`
//! closes like `Ctrl+Q`, Caps Lock does not change a letter key).
use nirukit::keys::{Keymap, Standard};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum K {
    Help,
    /// Esc: cancel a drag, clear the focus, revert this window's preview,
    /// then close.
    Close,
    /// Close the window (asks first during a preview or with changes).
    Quit,
    NextFocus,
    PrevFocus,
    /// Press the focused control; with nothing focused preview the draft
    /// (or keep this window's running preview).
    Enter,
    /// Press the focused control.
    Press,
    Arrow,
    /// Shift with an arrow: 10 px.
    ArrowFar,
    PageUp,
    PageDown,
    Identify,
    Reload,
    Undo,
    SaveAs,
    ResetZoom,
}

pub fn table() -> Keymap<K> {
    Keymap::new()
        .standard(Standard {
            help: K::Help,
            close: K::Close,
            quit: Some(K::Quit),
            close_window: None,
            find: None,
        })
        .bind(
            "q, ~Q",
            K::Quit,
            "Close (asks Keep or Revert during a preview, or about unsaved changes)",
        )
        .section("Screens")
        .bind(
            "Tab",
            K::NextFocus,
            "Move between every control (Esc clears the focus)",
        )
        .bind("Shift+Tab", K::PrevFocus, "Move back between the controls")
        .bind(
            "Left, Right, Up, Down",
            K::Arrow,
            "Move the selected screen 1 px, or step a focused list",
        )
        .bind(
            "Shift+Left, Shift+Right, Shift+Up, Shift+Down",
            K::ArrowFar,
            "Move it 10 px (or drag it with the mouse; edges snap)",
        )
        .bind(
            "Enter, ~KP_Enter",
            K::Enter,
            "Press the focused control, else preview for 15 s (Enter keeps)",
        )
        .bind("Space", K::Press, "Press the focused control")
        .bind(
            "PgUp",
            K::PageUp,
            "The screens before (or the < button, the wheel)",
        )
        .bind(
            "PgDn",
            K::PageDown,
            "The next screens (or the > button, the wheel)",
        )
        .bind("i, ~I", K::Identify, "Identify every screen")
        .bind(
            "r, ~R",
            K::Reload,
            "Reload the actual state (Ctrl+Z brings the draft back)",
        )
        .bind("Ctrl+Z", K::Undo, "Undo the last draft change")
        .bind(
            "Ctrl+S",
            K::SaveAs,
            "Save as a profile (click one to load, double-click to preview)",
        )
        .bind(
            "0",
            K::ResetZoom,
            "Fit the canvas (the wheel zooms, middle-drag pans)",
        )
}

/// The keys of an open question (close, delete, replace, a preview's
/// Keep or Revert). Not in the help: the dialog shows its buttons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Q {
    Yes,
    No,
    Keep,
    Revert,
}

pub fn question() -> Keymap<Q> {
    Keymap::new()
        .bind("Enter, ~KP_Enter, y, ~Y", Q::Yes, "The first button")
        .bind("Esc, n, ~N", Q::No, "Cancel")
        .bind("k, ~K", Q::Keep, "Keep the layout")
        .bind("r, ~R", Q::Revert, "Revert the layout")
}

#[cfg(test)]
mod tests {
    use super::*;
    use nirukit::shell::KeyEv;

    fn ch(c: char, shift: bool) -> KeyEv {
        KeyEv {
            sym: c as u32,
            ctrl: false,
            shift,
            alt: false,
            logo: false,
            base: c.to_ascii_lowercase() as u32,
            ch: Some(c),
        }
    }

    #[test]
    fn the_key_tables_are_sound() {
        let t = table();
        assert!(t.problems().is_empty(), "{:?}", t.problems());
        let q = question();
        assert!(q.problems().is_empty(), "{:?}", q.problems());
        assert_eq!(t.keys_for(K::Help), "?, F1");
        assert_eq!(t.key_for(K::SaveAs).as_deref(), Some("Ctrl+S"));
    }

    #[test]
    fn the_old_letter_keys_still_work_with_caps_lock() {
        let t = table();
        assert_eq!(t.lookup(&ch('i', false)), Some(K::Identify));
        assert_eq!(t.lookup(&ch('I', true)), Some(K::Identify));
        assert_eq!(t.lookup(&ch('q', false)), Some(K::Quit));
        assert_eq!(t.lookup(&ch('R', true)), Some(K::Reload));
        assert_eq!(t.lookup(&ch('?', true)), Some(K::Help));
        let mut ctrl_q = ch('q', false);
        ctrl_q.ctrl = true;
        ctrl_q.ch = None;
        assert_eq!(t.lookup(&ctrl_q), Some(K::Quit));
    }
}
