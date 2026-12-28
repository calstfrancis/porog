//! The "Your Fond" window (menu → Your Fond…): the Fond name a person picks, and where their
//! Fond folder and backup will be. The name is a label kept in `~/.local/share/fond/profile.json`
//! (`fond-backup`, a shared fond-core crate, so `PLAN.md` P7 holds): no password, no account,
//! nothing sent anywhere.
//!
//! Porog only keeps the name. It never creates, reads or backs up the Fond folder itself: each
//! app moves its own work in when the person asks it to, so Porog keeps its narrow sandbox
//! (`xdg-data/fond` only). Every file read and write runs in `gio::spawn_blocking`.

use std::path::{Path, PathBuf};
use std::rc::Rc;

use adw::prelude::*;
use fond_backup::profile::{default_folder, repo_name};
use fond_backup::{fond_dir, validate_name, Profile};
use gtk::{gdk, gio, glib};
use gtk4 as gtk;
use libadwaita as adw;

/// What the menu row says under itself.
pub async fn standing() -> String {
    match gio::spawn_blocking(load).await {
        Ok(Ok(Some(p))) => p.repo_name(),
        Ok(Ok(None)) => "No name chosen yet.".to_string(),
        _ => "The Fond profile couldn't be read.".to_string(),
    }
}

fn load() -> Result<Option<Profile>, String> {
    let dir = fond_dir().ok_or("no home folder")?;
    Profile::load(&dir).map_err(|e| e.to_string())
}

/// The Documents folder as the desktop names it, or `~/Documents`.
fn documents() -> PathBuf {
    glib::user_special_dir(glib::UserDirectory::Documents)
        .unwrap_or_else(|| glib::home_dir().join("Documents"))
}

/// "~/Documents/fond-svoboda", as people read a path.
fn shown(p: &Path) -> String {
    let home = glib::home_dir();
    match p.strip_prefix(&home) {
        Ok(rest) => format!("~/{}", rest.display()),
        Err(_) => p.display().to_string(),
    }
}

/// What a typed name will become, or why it can't be used yet.
fn preview(raw: &str, docs: &Path) -> Result<String, String> {
    let name = validate_name(raw).map_err(|e| e.to_string())?;
    Ok(format!(
        "Your folder will be {}, and your backup a private repository called {} on GitHub.",
        shown(&default_folder(docs, &name)),
        repo_name(&name)
    ))
}

/// The name can change only while nothing carries it yet: no backup repository, no app moved
/// in, and no folder on disk. After that, a rename is a separate step that renames the folder
/// and the repository too, and Porog doesn't do it.
/// The name can change only while nothing has used it: no backup repository, no app moved
/// in (ever, even one since moved back out), and no folder made.
fn can_rename(p: &Profile) -> bool {
    p.untouched() && !p.folder.exists()
}

struct Win {
    window: adw::Window,
    body: gtk::Box,
    toasts: adw::ToastOverlay,
}

pub fn show(parent: &adw::ApplicationWindow) {
    let body = gtk::Box::new(gtk::Orientation::Vertical, 12);
    body.set_margin_start(24);
    body.set_margin_end(24);
    body.set_margin_top(16);
    body.set_margin_bottom(20);
    let clamp = adw::Clamp::new();
    clamp.set_maximum_size(420);
    clamp.set_child(Some(&body));
    let toasts = adw::ToastOverlay::new();
    toasts.set_child(Some(&clamp));
    let toolbar = adw::ToolbarView::new();
    toolbar.add_top_bar(&adw::HeaderBar::new());
    toolbar.set_content(Some(&toasts));
    let window = adw::Window::builder()
        .title("Your Fond")
        .transient_for(parent)
        .modal(true)
        .default_width(460)
        .default_height(400)
        .content(&toolbar)
        .build();
    let escape = gtk::EventControllerKey::new();
    escape.connect_key_pressed({
        let window = window.clone();
        move |_, key, _, _| {
            if key == gdk::Key::Escape {
                window.close();
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        }
    });
    window.add_controller(escape);
    window.present();

    let win = Rc::new(Win {
        window,
        body,
        toasts,
    });
    refresh(&win);
}

fn refresh(win: &Rc<Win>) {
    clear(win);
    win.body.append(&text("Reading…", &["fond-row-detail"]));
    let win = win.clone();
    glib::spawn_future_local(async move {
        match gio::spawn_blocking(load).await {
            Ok(Ok(Some(p))) => show_profile(&win, p),
            Ok(Ok(None)) => ask_name(&win, None),
            Ok(Err(e)) => show_error(&win, &e),
            Err(_) => show_error(&win, "the read stopped part-way"),
        }
    });
}

fn clear(win: &Win) {
    while let Some(child) = win.body.first_child() {
        win.body.remove(&child);
    }
}

fn show_error(win: &Rc<Win>, detail: &str) {
    clear(win);
    win.body.append(&text(
        "Porog couldn't read your Fond profile, so it changed nothing.",
        &["title-4"],
    ));
    win.body.append(&text(detail, &["caption", "fond-quiet"]));
}

/// Pick a name, or change one that nothing carries yet.
fn ask_name(win: &Rc<Win>, current: Option<Profile>) {
    clear(win);
    win.body.append(&text("Name your Fond", &["title-4"]));
    win.body.append(&text(
        "This is a name for your Fond, not an account. It stays on this computer: there is no \
         password, and nothing is sent anywhere until you back up.",
        &["fond-row-detail"],
    ));

    let entry = gtk::Entry::builder()
        .placeholder_text("svoboda")
        .activates_default(true)
        .build();
    if let Some(p) = &current {
        entry.set_text(&p.name);
    }
    let note = text("", &["caption", "fond-quiet"]);
    let save = button("Save name", Some("suggested-action"));
    win.body.append(&entry);
    win.body.append(&note);
    win.body.append(&save);
    win.window.set_default_widget(Some(&save));

    let docs = documents();
    let update = {
        let note = note.clone();
        let save = save.clone();
        let docs = docs.clone();
        move |raw: &str| match preview(raw, &docs) {
            Ok(line) => {
                note.set_label(&line);
                save.set_sensitive(true);
            }
            Err(why) => {
                note.set_label(if raw.trim().is_empty() {
                    "Letters a to z, digits and hyphens, up to 30 characters."
                } else {
                    &why
                });
                save.set_sensitive(false);
            }
        }
    };
    update(entry.text().as_str());
    entry.connect_changed({
        let update = update.clone();
        move |e| update(e.text().as_str())
    });

    save.connect_clicked({
        let win = win.clone();
        let entry = entry.clone();
        move |save| {
            let Ok(name) = validate_name(entry.text().as_str()) else {
                return;
            };
            save.set_sensitive(false);
            let folder = default_folder(&docs, &name);
            let current = current.clone();
            let win = win.clone();
            glib::spawn_future_local(async move {
                let result = gio::spawn_blocking(move || -> Result<Profile, String> {
                    let dir = fond_dir().ok_or("no home folder")?;
                    // Read again just before writing: another app may have saved a profile
                    // since this window opened, and its moves must not be lost.
                    let on_disk = Profile::load(&dir).map_err(|e| e.to_string())?;
                    let profile = match (on_disk, current) {
                        (Some(mut p), Some(_)) if can_rename(&p) => {
                            p.name = name.clone();
                            p.folder = folder;
                            p
                        }
                        (Some(p), _) => return Ok(p),
                        (None, _) => Profile::new(&name, folder).map_err(|e| e.to_string())?,
                    };
                    profile.save(&dir).map_err(|e| e.to_string())?;
                    Ok(profile)
                })
                .await;
                match result {
                    Ok(Ok(p)) => {
                        win.toasts.add_toast(adw::Toast::new(&format!(
                            "Your Fond is {}.",
                            p.repo_name()
                        )));
                        show_profile(&win, p);
                    }
                    Ok(Err(e)) => show_error(&win, &e),
                    Err(_) => show_error(&win, "the save stopped part-way"),
                }
            });
        }
    });
    entry.grab_focus();
}

fn show_profile(win: &Rc<Win>, p: Profile) {
    clear(win);
    win.body.append(&text(&p.repo_name(), &["title-4"]));
    win.body.append(&text(
        &format!("Folder: {}", shown(&p.folder)),
        &["fond-row-detail"],
    ));
    win.body.append(&text(
        &match &p.repo {
            Some(url) => format!("Backup: {url}"),
            None => "Backup: not set up yet. The first app you move in makes the private \
                     repository."
                .to_string(),
        },
        &["fond-row-detail"],
    ));
    let moved: Vec<&str> = p.moved_from.keys().map(String::as_str).collect();
    win.body.append(&text(
        &if moved.is_empty() {
            "No app has moved in yet. Each app moves its own work in when you choose \"Move \
             into my Fond folder\" in it. Nothing is moved or deleted from an app's old folder."
                .to_string()
        } else {
            format!(
                "Moved in: {}. Their old folders are still where they were.",
                moved.join(", ")
            )
        },
        &["caption", "fond-quiet"],
    ));
    if can_rename(&p) {
        let change = button("Change name", None);
        change.connect_clicked({
            let win = win.clone();
            let p = p.clone();
            move |_| ask_name(&win, Some(p.clone()))
        });
        win.body.append(&change);
    } else {
        win.body.append(&text(
            "The folder and the repository keep this name.",
            &["caption", "fond-quiet"],
        ));
    }
}

fn text(label: &str, classes: &[&str]) -> gtk::Label {
    gtk::Label::builder()
        .label(label)
        .xalign(0.0)
        .wrap(true)
        .css_classes(classes.iter().map(|c| c.to_string()).collect::<Vec<_>>())
        .build()
}

fn button(label: &str, class: Option<&str>) -> gtk::Button {
    let button = gtk::Button::builder()
        .label(label)
        .halign(gtk::Align::Start)
        .css_classes(["pill"])
        .build();
    if let Some(class) = class {
        button.add_css_class(class);
    }
    button
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_preview_says_where_things_will_be() {
        let line = preview("Svoboda", Path::new("/nowhere/Documents")).unwrap();
        assert!(line.contains("/nowhere/Documents/fond-svoboda"), "{line}");
        assert!(
            line.contains("private repository called fond-svoboda"),
            "{line}"
        );
        assert!(preview("no spaces", Path::new("/d")).is_err());
    }

    #[test]
    fn a_name_that_something_carries_cannot_change_here() {
        let mut p = Profile::new("svoboda", PathBuf::from("/nowhere/fond-svoboda")).unwrap();
        assert!(can_rename(&p));
        p.repo = Some("https://github.com/x/fond-svoboda.git".into());
        assert!(!can_rename(&p));
        p.repo = None;
        p.moved_from.insert("Podstrochnik".into(), "/old".into());
        assert!(!can_rename(&p));
    }
}
