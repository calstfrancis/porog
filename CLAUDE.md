# Porog — Claude Instructions

Porog follows the house style and release conventions in `~/Projects/CLAUDE.md`. It is a
Fond suite app. This file only covers what is Porog-specific.

## What this app is

The launcher and dashboard for the Fond suite (Zerkalo, Pereplyot, Kartoteka, Sputnik,
Skrizhal, Podstrochnik). Read `PLAN.md` before any work: it holds the design principles (P1–P7), the
data contract, the phases and the settled decisions.

## Rules that are easy to break

- **Porog links none of the apps.** No `sputnik-core`, `fond-bib` or other app crate as a
  dependency, and no reading of an app's private files. It reads the status files the apps
  write and starts them with `flatpak run` (`PLAN.md` §3).
- **The GitHub sign-in is the suite's, not Porog's.** `github.rs` keeps the shared token through
  `fond-github` (a shared fond-core crate, like `fond-status`, so P7 holds) and never uses it. Every call
  into `fond-github` blocks (keyring, HTTP): run it in `gio::spawn_blocking`.
- **The six rows never reorder, hide or multiply.** `porog_core::APPS` is the order. A new app's row
  goes at the end, so no row or Alt+number moves. Search asks only apps in `search.rs` `SOURCES`.
- **Nothing refreshes while the window is focused.** Refresh on focus gain only.
- **Every command and file read runs off the GTK main thread** (`gio::spawn_blocking`),
  including `flatpak info` and launching.
- **Never build or release unless Cal explicitly says to.**

- **The Now card is Sputnik's, not Porog's.** Porog shows what `sputnik-now` prints and adds
  nothing but the three literal messages in `porog-core/src/now.rs`. Never compute it here.

- **Search is asked for, like the Now card.** Porog reads no app's files; each searchable app
  ships a helper command (`porog-core/src/search.rs` `SOURCES`). Show each app's answer in its words.

- **Ask for what an app can do through `MIN_VERSIONS`** (`porog-core/src/lib.rs`): whenever Porog starts
  asking an app for something new, add its first release there so messages can say what to update to.
- **Helper replies have shared examples** in `fond_status::contracts`; add one for any new reply and test it.
- **`./smoke-test.sh`** starts the real window headlessly against a fake `flatpak`; run it after window changes.
- **Plain letters start a search** (window-level key controller in `window.rs`): never give a row or the window
  a bare-letter shortcut; use Alt+letter. A key handler must ignore keys while a text box has focus.
- **Start at login is opt-in and needs the tray** (D19). `--background` and `--note` build the window without
  showing it only when the tray is on (`QUIET_START` in `main.rs`); with no tray they show it, so Porog is
  never running unseen.
- Tray (`tray.rs`) runs on its own thread and reaches the GTK thread only through `tray::set_handler`.

## Version

`porog-ui-gtk/Cargo.toml`'s `version` is the sole source of truth. `porog-core` keeps its
own version.

## Packaging

CI-published flatpak, same shape as Pereplyot's (`release-flatpak.yml`,
`publish-flatpak-local.sh`, `RELEASE-CI-SETUP.md`). Whenever `Cargo.lock` changes,
regenerate `packaging/cargo-sources.json` per the root `CLAUDE.md`. The manifest grants only
`--filesystem=xdg-data/fond:create` (no home access; the host is asked whether a resume path
exists). 
## Release machinery

`RELEASE_NAME` is in `porog-ui-gtk/src/welcome.rs` beside the What's New list (`NEW`): bump both
at release, with the CHANGELOG heading and the metainfo entry. Unreleased work sits under
`## [Unreleased] — Title`; at release that heading becomes `## [X.Y.Z] "Name" — DATE — Title`, the shape
`porog_core::changelog` parses for the changelog window (its test reads the real file). `./release-preflight.sh` cross-checks
all of it. A release is that bump pushed to main: `release-flatpak.yml` tags the commit itself
and publishes the flatpak in the same run (no tag push, no laptop step). `./capture-screenshots.sh` refreshes `screenshots/` from fictional status files and a fake
`flatpak` (needs `cargo build --release`). `POROG_NO_WELCOME=1` hides the Welcome window.
`fond-status` is a git dependency on `fond-core` (one rev, shared with every app that links `fond-core`
crates: a second rev breaks the offline flatpak build's single cargo source entry).

## Testing the window headlessly

Launch under Xvfb with `GDK_BACKEND=x11`, `WAYLAND_DISPLAY` unset, `dbus-run-session`,
`ADW_DISABLE_PORTAL=1` (without it the window takes too long to map) and a compositing
window manager (`xfwm4 --compositor=on`), then capture with `import -window <id>`. Put a
fake `flatpak` script first on `PATH` so nothing real is launched, and point
`XDG_CONFIG_HOME` at a throwaway dir.
