# Porog v0.11.0 "Shared Hearth"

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

Your Fond. Pick a name for your Fond, such as svoboda, from the menu's *Your Fond*, and Porog shows where your Fond folder (`~/Documents/fond-svoboda`) and your private backup repository (`fond-svoboda`) will be. The name is a label kept on this computer, not an account. Sputnik, Kartoteka, Skrizhal, Zerkalo and Podstrochnik can then each move their work into that one folder, backed up to that one repository, when you ask them to; nothing is moved or deleted from an app's old folder. The name stays fixed once any app has used it.

The shared GitHub sign-in now reaches the system keyring through zbus 6.9, clear of RUSTSEC-2026-0724. Your saved sign-in carries over as it is.

## Full changelog

See [CHANGELOG.md](CHANGELOG.md).
