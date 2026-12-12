# NIRUFLOW 1.3.0 (2026-12-12)

Nirufont via NIRUKIT 0.11.0; old fonts remain the fallback. The text is
drawn in Nirufont Mono (NIRUKIT's font pattern: Nirufont Mono,
JetBrainsMono Nerd Font, JetBrains Mono, DejaVu Sans Mono) when Nirufont
is installed; without it the app looks as before. A `font_path` the user
set still wins.

# NIRUFLOW 1.2.0 (2026-12-07)

The suite's key standard and look from NIRUKIT 0.6.0 (`nirukit::keys`,
`nirukit::look`); needs NIRUKIT 0.6.0.

- `?` and `F1` open a help overlay with every key, drawn from the same key
  table the keys are dispatched from, in NIRUFLOW's own colours. In a text
  field or a dialog's text box `?` types and F1 shows the keys. `Esc`,
  `?`, `F1` or a click outside closes it.
- `/` focuses the page's filter like `Ctrl+F`, and both now work with a
  table focused too (before only with nothing focused).
- All earlier keys keep working (Ctrl or Alt with `1` to `9`,
  Ctrl+PageUp and Ctrl+PageDown, F5, Tab, the table keys with and without
  Shift, Ctrl+A, Ctrl+C, Ctrl+V, Menu and Shift+F10, Enter, Esc, `y`, `n`,
  Left and Right in a confirmation, Ctrl+H in a folder choice, Ctrl+Q and
  Ctrl+W, also with Shift). Ctrl with Tab, Up, Down, Home and End still
  acts as the bare key (hidden from the help); Ctrl+PageUp and
  Ctrl+PageDown keep their own meaning (the page before and the next).
- HiDPI: the window follows the suite's scale (`NIRU_UI_SCALE`, `ui_scale`
  in `~/.config/niruwm/appearance.toml`, else `Xft.dpi`) on top of the
  theme's font size; at scale 1 nothing changes.
- Errors in the status line read "Could not save the settings: REASON"
  (also "finish the analysis" and "read the history") instead of
  "Error: REASON".

# NIRUFLOW 1.1.0

Built on NIRUKIT (the shared toolkit of the NIRUX apps) instead of its own
copies of the theme, font, canvas, window and event loop code; a fix in
NIRUKIT now reaches NIRUFLOW with its next release. Same pages, keys and
look: 37 of 39 golden images (every page, a storage scan, a selected row,
the confirmation dialog and the theme list, in three themes) are
identical pixel for pixel, and the other two differ only in the live disk
line of the overview.

- First frame about 29 ms (1.0.0: about 30 to 32 ms on the same machine),
  memory after start about 10.7 MB (1.0.0: about 13.2 MB), no CPU use
  while idle. The binary is 1 % larger.
- The font lookup (`fc-match`) is cached between starts, the window does
  not draw while it is hidden, and a keyboard layout change is followed
  without a restart.
- The window class is now `niruflow` for both parts of `WM_CLASS` (it was
  `niruflow` and `NIRUFLOW`), as in the desktop file's `StartupWMClass`.

# NIRUFLOW 1.0.0

A rewrite in Rust with full feature parity: one static binary instead of a
Python virtual environment with PySide6.

- The window is drawn on its own canvas over X11 (x11rb, no Qt, GTK or web
  engine) in the NIRUFM style, with all nine pages, dialogs and typed
  confirmations of 0.x. It shows its first frame in about 11 to 40 ms and
  idles at about 13 MB (0.6.1: about 530 ms and 90 MB) with no CPU use.
- Scans run on worker threads with a parallel directory walk; the window
  never blocks and storage scans can be cancelled. `large-files` on a real
  home went from 128 s to 0.6 s.
- The command line is the same, with byte-compatible JSON. `large-files`
  lists the true largest files (no 20,000-file cut-off) once each when
  locations overlap; `forgotten` returns the oldest files; `projects`, which
  failed in 0.6.1, works again; `doctor` reports `python`/`pyside6` as not
  required.
- Deletion is as guarded as before: quarantine by atomic rename that never
  overwrites, restore from History, revalidated identity and content
  fingerprints, the sync-folder guards and the typed DELETE, SYNC DELETE,
  DELETE IMAGES and REMOVE CONTAINER confirmations.
- The NIRUX desktop theme follows NIRUWM live through the root window
  property and inotify instead of a 1.5 s timer.
- `config.json`, `history.sqlite3`, the quarantine and backup ZIPs from 0.x
  are used unchanged. `install.sh` downloads the release binary, verifies
  its SHA-256 (or builds with `--build`), replaces a 0.x install and points
  an installed scheduler unit at the new binary.

# NIRUFLOW 0.6.1

Installer and uninstaller release; the application is unchanged.

- New `uninstall.sh` (and `nirux extras uninstall niruflow`): disables and
  removes the scheduler timer, the launcher, desktop entry, icon and installed
  versions, and keeps rules, history and quarantine unless `--purge` is given.
- On a fresh Debian system the installer installs `python3-venv` when venv
  support is missing (asks in a terminal; `NIRUFLOW_ASSUME_YES=1` or
  `NIRUX_ASSUME_YES=1` unattended) instead of failing.
- A virtual environment left without pip by a failed attempt is rebuilt.

# NIRUFLOW 0.6.0

This release tightens the parts that could otherwise look finished while still
being unsafe.

- GUI storage rows now retain device, inode, ctime and content fingerprint
  data until deletion, so the protection is actually used by the interface.
- Full SHA-256 for files up to 64 MiB; larger files use a bounded first/last
  block fingerprint and the UI states that limitation.
- Sync protection covers Nextcloud, ownCloud, Dropbox, OneDrive, Google Drive,
  MEGAsync, pCloud, iCloud Drive, Seafile, Syncthing and rclone path roots.
- **NIRUX desktop** theme follows the active NIRUWM theme live while the window
  is open.
- PySide6 is bounded to the 6.x major series.
- Offscreen GUI smoke mode (`NIRUFLOW_SMOKE=1`) added for CI/release checks.
- Desktop icon added.
