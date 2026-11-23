//! A small box for leaving an app a note, without the main window: from the tray menu or
//! `porog --note=APP`. It writes the same note the row's ⋯ menu does (`PLAN.md` D11).

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use adw::prelude::*;
use gtk::{gio, glib};
use gtk4 as gtk;
use libadwaita as adw;

use porog_core::config::{Config, NOTE_MAX};
use porog_core::App;

/// Show the box for `app`. `saved` runs on the main thread once the note is kept.
pub fn show(
    application: &adw::Application,
    app: &'static App,
    config: &Rc<RefCell<Config>>,
    config_path: PathBuf,
    saved: impl Fn() + 'static,
) {
    let entry = gtk::Entry::builder()
        .text(config.borrow().note(app))
        .max_length(NOTE_MAX as i32)
        .placeholder_text("next: …")
        .hexpand(true)
        .build();
    entry.update_property(&[gtk::accessible::Property::Label(&format!(
        "A note to yourself, under {}",
        app.name
    ))]);
    let hint = gtk::Label::builder()
        .label("Enter keeps it. An empty line removes it.")
        .xalign(0.0)
        .css_classes(["caption", "fond-quiet"])
        .build();
    let body = gtk::Box::new(gtk::Orientation::Vertical, 8);
    body.set_margin_start(18);
    body.set_margin_end(18);
    body.set_margin_top(16);
    body.set_margin_bottom(16);
    body.append(&entry);
    body.append(&hint);
    let toasts = adw::ToastOverlay::new();
    toasts.set_child(Some(&body));

    let header = adw::HeaderBar::new();
    header.add_css_class("fond-chrome");
    header.set_title_widget(Some(&adw::WindowTitle::new(
        &format!("A note under {}", app.name),
        "",
    )));
    let view = adw::ToolbarView::new();
    view.add_top_bar(&header);
    view.set_content(Some(&toasts));
    let window = adw::Window::builder()
        .application(application)
        .title("Leave a note")
        .default_width(420)
        .resizable(false)
        .content(&view)
        .build();
    crate::welcome::close_on_escape(&window);

    let saved = Rc::new(saved);
    entry.connect_activate({
        let window = window.clone();
        let config = config.clone();
        move |entry| {
            config.borrow_mut().set_note(app, &entry.text());
            let snapshot = config.borrow().clone();
            let path = config_path.clone();
            let (window, toasts, saved) = (window.clone(), toasts.clone(), saved.clone());
            glib::spawn_future_local(async move {
                let written = gio::spawn_blocking(move || snapshot.save(&path)).await;
                saved();
                if matches!(written, Ok(Ok(()))) {
                    window.close();
                } else {
                    toasts.add_toast(adw::Toast::new(
                        "The note could not be saved. It lasts until Porog closes.",
                    ));
                }
            });
        }
    });
    window.present();
    entry.grab_focus();
    entry.select_region(0, -1);
}
