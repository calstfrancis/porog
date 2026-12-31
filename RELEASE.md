# Porog v0.11.1 "Steady Hearth"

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

A safer link to the keyring. The GitHub sign-in that every Fond app shares now talks to your system keyring through zbus 6.12, so one message on the session bus can no longer cut Porog off from your saved sign-in or make it use up memory (RUSTSEC-2026-0740). Your sign-in carries over as it is.

## Full changelog

See [CHANGELOG.md](CHANGELOG.md).
