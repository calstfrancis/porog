# Porog v0.10.0 "Sixth Door"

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

Podstrochnik joins the window. Podstrochnik, for Greek and Hebrew exegesis, has its own row below Skrizhal: it opens the app, says when it is not installed, and offers *Resume* for the last passage you worked on. Alt+6 opens it, and `porog --resume=podstrochnik` works from the command line.

The new row is at the end, so every other row and its Alt+number stays where it was. Podstrochnik has no search helper yet, so Ctrl+K does not ask it.

## Full changelog

See [CHANGELOG.md](CHANGELOG.md).
