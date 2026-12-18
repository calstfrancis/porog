# Porog

Porog (порог, "threshold") is the way back into the Fond suite: one window with a fixed
row for each of Sputnik, Pereplyot, Kartoteka, Zerkalo, Skrizhal and Podstrochnik.

It is at an early stage. Each row opens its app, or says "Not installed", and shows what you
were last doing there with a *Resume* button when the app can reopen it, and the top of the window
shows Sputnik's Now card. Ctrl+K searches the whole suite; see `PLAN.md`.

## Using it

| Key | What it does |
|---|---|
| Up / Down | Move between the rows |
| Enter | Do what the focused row's button says (Resume or Open) |
| Alt+N / Alt+W | The focused row's note, or its app's What's New |
| Just type | A letter or digit anywhere that is not a text box starts a search with it |
| Ctrl+K | Search the suite. With nothing typed, the first line is *Continue*: the newest thing any app can resume. Enter opens the first result |
| Alt+1 … Alt+6 | The same, for Sputnik, Pereplyot, Kartoteka, Zerkalo, Skrizhal, Podstrochnik |

A row's button says *Resume* (a soft filled button) when it can reopen what you were last doing, and
*Open* (an outlined one) when it opens the app. Clicking an app's name always opens it plainly. The ⋯
beside the button holds the rest: *Open without resuming*, a one-line note for yourself that shows under
that row until you clear it, and the app's What's New. Drop a PDF or EPUB on the window to read it in
Pereplyot, or a `.typ` file to edit it in Zerkalo. The `details` word in the status bar shows the
last three things per app. A button reads "Starting…" until its app is running.

The menu (top right) has the System / Light / Dark theme choice, *GitHub sign-in* (the one GitHub sign-in Sputnik, Kartoteka and Zerkalo share for backups: sign in or out for all of them), *The suite* (each app's version and what it answers), the changelog and About.
The version number at the bottom right also opens the changelog: the release you have in full, earlier ones
folded to one line each until opened. The theme choice is kept in `~/.config/porog/config.json`.

## From the tray and the command line

*Show in system tray* in the menu (off by default) keeps an icon. A left click drops down a list: Show
Porog, then each installed Fond app. Click an app's name to open it, or switch to it if it is already
running; when it has something to resume, a line under it (`Resume “essay-2.typ”`, a long title cut at a
word) reopens that. *Search the suite…*, *Leave a note ▸* (a small box that writes the same note as a row's ⋯ menu) and *Quit Porog* are at the bottom. While the icon is on, closing the window hides it and Porog keeps running. GNOME shows tray icons only with the AppIndicator extension.

*Start at login* (menu, off by default, needs the tray icon on) starts Porog quietly after you log in: the
tray icon and no window; the window opens only when you ask. In the flatpak your desktop may ask first.

```sh
porog --resume=zerkalo   # what the Zerkalo row's button says: Resume or Open
porog --open=kartoteka   # open the app plainly
porog --search=grace     # search the suite for "grace"
porog --search-box       # open the search box
porog --continue         # resume the newest thing in any app, with no window
porog --note=zerkalo     # leave Zerkalo a note, in a small box of its own
porog --background       # start in the tray with no window (what start-at-login runs)
```

The app is named as in its status file: `sputnik`, `pereplyot`, `kartoteka`, `zerkalo`, `skrizhal`. To bind
one to a key in GNOME: Settings → Keyboard → Custom Shortcuts → command
`flatpak run io.github.calstfrancis.Porog --resume=zerkalo`. A request for a row does not raise an
existing Porog window; the point is to get to the app.

## Where the rows come from

Each app writes `~/.local/share/fond/status/<app>.json` (the `fond-status` crate in
`fond-core`). Porog reads those files, checks that a file to resume still exists, and hands the
app's own arguments back to `flatpak run`. Porog links none of the apps.

The Now card at the top is asked for, not stored: each time the window gains focus Porog runs
`flatpak run --command=sputnik-now io.github.calstfrancis.Sputnik`, which prints Sputnik's Today
card as one line of JSON (needs a Sputnik that has the command). When the item is a reading or a paper
assignment the reply also carries an `action` (`label`, `app`, `args`); Porog shows it as a button and
hands `args` back to `flatpak run` for that app (*Start reading* → Pereplyot, *New essay* → Zerkalo's
`--new-document=TITLE`).

Search is asked for too: `flatpak run --command=<app>-search <app id> WORDS` (`sputnik-search`,
`pereplyot-search`, `kartoteka-search`, `zerkalo-search`, `skrizhal-search`) prints that app's hits as
one line of JSON. A hit carries either its `args` (Pereplyot: the file and `--annotation=ID`;
Zerkalo: the file; Sputnik: a `sputnik:SEMESTER/COURSE/KIND[/FILE]` link) or a `key` that Porog turns
into `kartoteka:KEY` / `skrizhal:KEY`. Enter hands them back to `flatpak run`.

## Requirements

- GTK 4.10 or later and libadwaita 1.4 or later
- The Fond apps installed as flatpaks from the personal repo. Porog starts them with
  `flatpak run`; it does not link or bundle them.

## Build and run

```sh
cargo build
cargo run -p porog-ui-gtk
cargo test
```

The flatpak manifest is in `packaging/`. It builds from the GitHub repository, which does
not exist yet, so there is no flatpak build so far. Once it does: `./dev-build.sh`.

## Layout

| Path | What it is |
|---|---|
| `crates/porog-core` | The app registry, how each app is launched, and the config file. No GTK. |
| `porog-ui-gtk` | The window. Its `Cargo.toml` carries the app version. |
| `porog-ui-gtk/style/fond.css` | Vendored copy of `fond-style`'s stylesheet. |
| `packaging/` | Flatpak manifest, desktop file, metainfo, icon, vendored cargo sources. |
| `PLAN.md` | Design, data contract and phases. |
