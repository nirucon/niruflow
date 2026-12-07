//! NIRUFLOW's keys: one table for what a key does and for the help overlay
//! (`?`, `F1`), so the two cannot drift apart. The suite's standard keys
//! come first; every key NIRUFLOW had before keeps working (the Shift
//! variants of its Ctrl keys as hidden aliases). Typing in a field or a
//! dialog's text box is not in the table: there a letter, `?` and `/` type.
use nirukit::keys::{Keymap, Standard};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum K {
    Help,
    /// Esc: the menu, then the dialog, then the focus of a field or table.
    Close,
    Quit,
    /// `/`, Ctrl+F: the page's filter (its first field).
    Find,
    /// Ctrl+1 to Ctrl+9, Alt+1 to Alt+9.
    Page,
    NextPage,
    PrevPage,
    Refresh,
    NextFocus,
    PrevFocus,
    Up,
    Down,
    PageUp,
    PageDown,
    Home,
    End,
    SelectAll,
    Copy,
    Paste,
    Menu,
    Accept,
    /// Left, Right: Yes or No in a confirmation.
    Switch,
    Yes,
    No,
    Hidden,
}

pub fn table() -> Keymap<K> {
    Keymap::new()
        .standard(Standard {
            help: K::Help,
            close: K::Close,
            quit: Some(K::Quit),
            close_window: None,
            find: Some(K::Find),
        })
        .bind("~Ctrl+Shift+Q, ~Ctrl+Shift+W", K::Quit, "")
        .bind("~Ctrl+Shift+F", K::Find, "")
        .section("Pages")
        .bind(
            "Ctrl+1, ~Ctrl+2, ~Ctrl+3, ~Ctrl+4, ~Ctrl+5, ~Ctrl+6, ~Ctrl+7, ~Ctrl+8, ~Ctrl+9, \
             Alt+1, ~Alt+2, ~Alt+3, ~Alt+4, ~Alt+5, ~Alt+6, ~Alt+7, ~Alt+8, ~Alt+9",
            K::Page,
            "A page: 1 to 9 from the top of the list",
        )
        .bind("Ctrl+PgDn", K::NextPage, "The next page")
        .bind("Ctrl+PgUp", K::PrevPage, "The page before")
        .bind("F5", K::Refresh, "Refresh the page")
        .bind("Tab, ~Ctrl+Tab", K::NextFocus, "The next field or table")
        .bind(
            "Shift+Tab, ~Ctrl+Shift+Tab",
            K::PrevFocus,
            "The field or table before",
        )
        .section("Tables")
        .bind(
            "Up, ~Shift+Up, ~Ctrl+Up, ~Ctrl+Shift+Up",
            K::Up,
            "Move up (Shift extends)",
        )
        .bind(
            "Down, ~Shift+Down, ~Ctrl+Down, ~Ctrl+Shift+Down",
            K::Down,
            "Move down (Shift extends)",
        )
        .bind("PgUp, ~Shift+PgUp", K::PageUp, "Up a page (Shift extends)")
        .bind(
            "PgDn, ~Shift+PgDn",
            K::PageDown,
            "Down a page (Shift extends)",
        )
        .bind(
            "Home, ~Shift+Home, ~Ctrl+Home, ~Ctrl+Shift+Home",
            K::Home,
            "To the first (Shift extends)",
        )
        .bind(
            "End, ~Shift+End, ~Ctrl+End, ~Ctrl+Shift+End",
            K::End,
            "To the last (Shift extends)",
        )
        .bind("Ctrl+A, ~Ctrl+Shift+A", K::SelectAll, "Select all rows")
        .bind(
            "Ctrl+C, ~Ctrl+Shift+C",
            K::Copy,
            "Copy the selected rows (tab separated), or a field",
        )
        .bind("Ctrl+V, ~Ctrl+Shift+V", K::Paste, "Paste into a field")
        .bind(
            "Menu, Shift+F10",
            K::Menu,
            "Storage: the menu of the files (also a right click)",
        )
        .section("Dialogs")
        .bind(
            "Enter, ~KP_Enter",
            K::Accept,
            "OK (Yes/No dialogs: the focused button, No at first); scan in Media",
        )
        .bind("Left, Right", K::Switch, "Yes or No (also Tab)")
        .bind("y, ~Y", K::Yes, "Yes")
        .bind("n, ~N", K::No, "No")
        .bind("Ctrl+H", K::Hidden, "Folder choice: show hidden folders")
}

#[cfg(test)]
mod tests {
    use super::*;
    use nirukit::shell::KeyEv;

    fn ev(sym: u32, ch: Option<char>, shift: bool, ctrl: bool, alt: bool) -> KeyEv {
        KeyEv {
            sym,
            ctrl,
            shift,
            alt,
            logo: false,
            base: if (0x41..=0x5a).contains(&sym) {
                sym + 0x20
            } else {
                sym
            },
            ch,
        }
    }

    #[test]
    fn the_key_table_is_sound() {
        let t = table();
        assert!(t.problems().is_empty(), "{:?}", t.problems());
        assert_eq!(t.keys_for(K::Find), "/, Ctrl+F");
        assert_eq!(t.keys_for(K::Quit), "Ctrl+Q, Ctrl+W");
    }

    #[test]
    fn the_old_keys_still_work() {
        let t = table();
        let cases = [
            (ev(0x71, Some('q'), false, true, false), K::Quit),
            (ev(0x51, Some('Q'), true, true, false), K::Quit),
            (ev(0x77, Some('w'), false, true, false), K::Quit),
            (ev(0x33, Some('3'), false, true, false), K::Page),
            (ev(0x39, Some('9'), false, false, true), K::Page),
            (ev(0xff56, None, false, true, false), K::NextPage),
            (ev(0xff55, None, false, true, false), K::PrevPage),
            (ev(0xffc2, None, false, false, false), K::Refresh),
            (ev(0xff09, None, false, false, false), K::NextFocus),
            (ev(0xfe20, None, true, false, false), K::PrevFocus),
            (ev(0xff54, None, true, false, false), K::Down),
            (ev(0xff50, None, true, false, false), K::Home),
            (ev(0x61, Some('a'), false, true, false), K::SelectAll),
            (ev(0x43, Some('C'), true, true, false), K::Copy),
            (ev(0x66, Some('f'), false, true, false), K::Find),
            (ev(0x2f, Some('/'), false, false, false), K::Find),
            (ev(0xff67, None, false, false, false), K::Menu),
            (ev(0xffc7, None, true, false, false), K::Menu),
            (ev(0xff8d, None, false, false, false), K::Accept),
            (ev(0xff1b, None, false, false, false), K::Close),
            (ev(0x59, Some('Y'), true, false, false), K::Yes),
            (ev(0x6e, Some('n'), false, false, false), K::No),
            (ev(0x68, Some('h'), false, true, false), K::Hidden),
            (ev(0xffbe, None, false, false, false), K::Help),
            (ev(0xff09, None, false, true, false), K::NextFocus),
            (ev(0xfe20, None, true, true, false), K::PrevFocus),
            (ev(0xff52, None, false, true, false), K::Up),
            (ev(0xff54, None, true, true, false), K::Down),
            (ev(0xff50, None, false, true, false), K::Home),
            (ev(0xff57, None, false, true, false), K::End),
        ];
        for (k, want) in cases {
            assert_eq!(t.lookup(&k), Some(want), "{k:?}");
        }
    }
}
