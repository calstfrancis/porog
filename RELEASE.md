# Porog v0.8.0 "Short Step"

Install via Flatpak:

```bash
flatpak remote-add --user calstfrancis \
  https://calstfrancis.github.io/flatpak/calstfrancis.flatpakrepo
flatpak install calstfrancis io.github.calstfrancis.Porog
```

Already installed? Update with:

```bash
flatpak update io.github.calstfrancis.Porog
```

---

### What's new

A shorter way back. Press Ctrl+K with nothing typed and the first line is *Continue*: the newest thing any of your apps can resume, by the time each app wrote for it. Enter opens it. `porog --continue` does the same with no window, so one keyboard shortcut can take you straight back.

A letter typed anywhere in the window now starts a search, so there is no shortcut to remember first. To make room, a row's note and What's New keys became Alt+N and Alt+W.

The tray menu has *Leave a note*, and so does `porog --note=zerkalo`: a small box that writes the same note a row's ⋯ menu does, without opening the window.

*Start at login* (in the menu, off by default, needs the tray icon) starts Porog quietly after you log in: the tray icon, no window, until you ask. Your desktop may ask first.

Also fixed: the tray menu could show older resume lines than the window.

### Full changelog

See [CHANGELOG.md](CHANGELOG.md).
