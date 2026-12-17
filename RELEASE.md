# Porog v0.9.0 "Spare Key"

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


One GitHub sign-in, from Porog. Sputnik, Kartoteka and Zerkalo share one GitHub sign-in for their backups, and the menu's *GitHub sign-in* can now sign in or out for all of them. The window says which account is signed in, or shows the code to enter on GitHub with *Open GitHub* and *Copy code*. Under the menu row a quiet line says whether you are signed in.

Porog itself never uses the sign-in. The flatpak now asks for network access and the system keyring for it.

## Full changelog

See [CHANGELOG.md](CHANGELOG.md).
