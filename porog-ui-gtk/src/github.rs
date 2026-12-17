//! The GitHub sign-in window (menu → GitHub sign-in): the one sign-in every Fond app shares
//! (`fond-github` in fond-core). Signing in here signs Sputnik, Kartoteka and Zerkalo in;
//! signing out here signs them out. Porog itself never uses the token: it only keeps it.
//!
//! `fond-github` is a shared Fond crate, not an app's crate, so this links no app (`PLAN.md`
//! P7). Every call into it blocks (keyring over D-Bus, HTTP), so each runs in
//! `gio::spawn_blocking`.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use adw::prelude::*;
use gtk::{gdk, gio, glib};
use gtk4 as gtk;
use libadwaita as adw;

/// How the app names itself to GitHub.
const APP: &str = "Porog";

/// Who uses the sign-in, said once at the top of every state.
const WHO: &str = "Sputnik, Kartoteka and Zerkalo use this one sign-in to back up to GitHub.";

/// What GitHub will ask for, said before anyone approves it (`fond_github::SCOPE`).
const SCOPE_NOTE: &str = "GitHub will ask to let the Fond apps read and write your repositories. \
     That is the only access that can make a private repository and back up to it.";

/// What the menu row says under itself.
pub enum Standing {
    SignedIn,
    SignedOut,
    Unknown,
}

impl Standing {
    pub fn note(&self) -> &'static str {
        match self {
            Standing::SignedIn => "Signed in for the Fond apps.",
            Standing::SignedOut => "Not signed in.",
            Standing::Unknown => "The keyring did not answer.",
        }
    }
}

/// Whether a sign-in is kept, from the keyring only (no network), for the menu's note.
pub async fn standing() -> Standing {
    match gio::spawn_blocking(fond_github::token::load).await {
        Ok(Ok(Some(_))) => Standing::SignedIn,
        Ok(Ok(None)) => Standing::SignedOut,
        _ => Standing::Unknown,
    }
}

/// What the window shows. Each state replaces the whole body.
enum State {
    Checking,
    SignedIn(fond_github::Identity),
    /// Signed in, but GitHub could not be reached to say which account.
    SignedInOffline,
    /// A token is kept, but GitHub turned it away.
    Refused,
    SignedOut,
    Asking,
    Waiting(fond_github::DeviceCode),
    /// The keyring could not be read: neither signed in nor out is known.
    NoKeyring(String),
}

struct Signin {
    window: adw::Window,
    body: gtk::Box,
    toasts: adw::ToastOverlay,
    /// Set to stop a sign-in that is waiting on GitHub (Cancel, or the window closing).
    cancelled: RefCell<Arc<AtomicBool>>,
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
        .title("GitHub sign-in")
        .transient_for(parent)
        .modal(true)
        .default_width(460)
        .default_height(420)
        .content(&toolbar)
        .build();

    let signin = Rc::new(Signin {
        window: window.clone(),
        body,
        toasts,
        cancelled: RefCell::new(Arc::new(AtomicBool::new(false))),
    });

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
    window.connect_close_request({
        let signin = signin.clone();
        move |_| {
            signin.cancel();
            glib::Propagation::Proceed
        }
    });
    window.present();

    check(&signin);
}

impl Signin {
    fn cancel(&self) {
        self.cancelled.borrow().store(true, Ordering::Relaxed);
    }

    /// A fresh flag for the next sign-in, so an earlier Cancel does not stop it.
    fn fresh_flag(&self) -> Arc<AtomicBool> {
        let flag = Arc::new(AtomicBool::new(false));
        *self.cancelled.borrow_mut() = flag.clone();
        flag
    }

    fn toast(&self, text: &str) {
        self.toasts.add_toast(adw::Toast::new(text));
    }
}

fn text(label: &str, classes: &[&str]) -> gtk::Label {
    gtk::Label::builder()
        .label(label)
        .xalign(0.0)
        .wrap(true)
        .selectable(false)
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

/// Read the keyring, then ask GitHub whose sign-in it is.
fn check(signin: &Rc<Signin>) {
    render(signin, State::Checking);
    let signin = signin.clone();
    glib::spawn_future_local(async move {
        let found = gio::spawn_blocking(|| match fond_github::token::load() {
            Ok(Some(token)) => match fond_github::fetch_identity(APP, &token) {
                Ok(identity) => State::SignedIn(identity),
                Err(e) if e.is_unauthorized() => State::Refused,
                Err(_) => State::SignedInOffline,
            },
            Ok(None) => State::SignedOut,
            Err(e) => State::NoKeyring(e.detail),
        })
        .await
        .unwrap_or_else(|_| State::NoKeyring("Porog's worker stopped".to_string()));
        render(&signin, found);
    });
}

fn render(signin: &Rc<Signin>, state: State) {
    let body = &signin.body;
    while let Some(child) = body.first_child() {
        body.remove(&child);
    }
    match state {
        State::Checking => {
            body.append(&text("Checking…", &["fond-row-detail"]));
        }
        State::SignedIn(identity) => {
            let who = if identity.name == identity.login {
                format!("Signed in as {}.", identity.login)
            } else {
                format!("Signed in as {} ({}).", identity.name, identity.login)
            };
            body.append(&text(&who, &["title-4"]));
            body.append(&text(WHO, &[]));
            sign_out_button(signin);
        }
        State::SignedInOffline => {
            body.append(&text("Signed in.", &["title-4"]));
            body.append(&text(
                "GitHub could not be reached to say which account. The apps back up once the \
                 connection is back.",
                &[],
            ));
            body.append(&text(WHO, &["fond-quiet"]));
            sign_out_button(signin);
        }
        State::Refused => {
            body.append(&text("The saved sign-in no longer works.", &["title-4"]));
            body.append(&text(
                "GitHub turned it away, so it was probably revoked or has expired. Sign in \
                 again and the Fond apps can back up again.",
                &[],
            ));
            body.append(&text(SCOPE_NOTE, &["caption", "fond-quiet"]));
            sign_in_button(signin, "Sign in again");
        }
        State::SignedOut => {
            body.append(&text("Not signed in.", &["title-4"]));
            body.append(&text(WHO, &[]));
            body.append(&text(SCOPE_NOTE, &["caption", "fond-quiet"]));
            sign_in_button(signin, "Sign in…");
        }
        State::Asking => {
            body.append(&text(
                "Asking GitHub for a sign-in code…",
                &["fond-row-detail"],
            ));
        }
        State::Waiting(device) => {
            body.append(&text("Open GitHub and enter this code:", &[]));
            let code = gtk::Label::builder()
                .label(&device.user_code)
                .xalign(0.0)
                .css_classes(["title-1", "monospace"])
                .build();
            body.append(&code);
            let line = gtk::Box::new(gtk::Orientation::Horizontal, 8);
            let open = button("Open GitHub", Some("suggested-action"));
            open.connect_clicked({
                let uri = device.verification_uri.clone();
                let window = signin.window.clone();
                move |_| {
                    gtk::UriLauncher::new(&uri).launch(
                        Some(&window),
                        gio::Cancellable::NONE,
                        |_| {},
                    );
                }
            });
            let copy = button("Copy code", None);
            copy.connect_clicked({
                let user_code = device.user_code.clone();
                let signin = signin.clone();
                move |_| {
                    signin.window.clipboard().set_text(&user_code);
                    signin.toast("Code copied.");
                }
            });
            line.append(&open);
            line.append(&copy);
            body.append(&line);
            open.grab_focus();
            body.append(&text(
                &format!("The page is {}.", device.verification_uri),
                &["caption", "fond-quiet"],
            ));
            body.append(&text(
                "Waiting for you to approve it on GitHub…",
                &["fond-row-detail"],
            ));
            let cancel = button("Cancel", None);
            cancel.connect_clicked({
                let signin = signin.clone();
                move |_| {
                    signin.cancel();
                    render(&signin, State::SignedOut);
                }
            });
            body.append(&cancel);
            wait(signin, device);
        }
        State::NoKeyring(detail) => {
            body.append(&text("The system keyring did not answer.", &["title-4"]));
            body.append(&text(
                "Porog can't tell whether you are signed in. Unlock the keyring or log in \
                 again, then open this window again.",
                &[],
            ));
            body.append(&text(&detail, &["caption", "fond-quiet"]));
        }
    }
}

fn sign_in_button(signin: &Rc<Signin>, label: &str) {
    let start = button(label, Some("suggested-action"));
    start.connect_clicked({
        let signin = signin.clone();
        move |_| ask(&signin)
    });
    signin.body.append(&start);
}

fn sign_out_button(signin: &Rc<Signin>) {
    let out = button("Sign out", Some("destructive-action"));
    out.connect_clicked({
        let signin = signin.clone();
        move |out| {
            out.set_sensitive(false);
            let signin = signin.clone();
            glib::spawn_future_local(async move {
                match gio::spawn_blocking(fond_github::token::sign_out).await {
                    Ok(Ok(())) => {
                        render(&signin, State::SignedOut);
                        signin.toast("Signed out of the Fond apps.");
                    }
                    _ => {
                        check(&signin);
                        signin.toast("The keyring did not answer, so nothing was signed out.");
                    }
                }
            });
        }
    });
    signin.body.append(&out);
    signin.body.append(&text(
        "Signing out here signs out of Sputnik, Kartoteka and Zerkalo too.",
        &["caption", "fond-quiet"],
    ));
}

/// Ask GitHub for a code to show.
fn ask(signin: &Rc<Signin>) {
    render(signin, State::Asking);
    let signin = signin.clone();
    glib::spawn_future_local(async move {
        match gio::spawn_blocking(|| fond_github::request_device_code(APP)).await {
            Ok(Ok(device)) => render(&signin, State::Waiting(device)),
            Ok(Err(e)) if e.is_offline() => {
                render(&signin, State::SignedOut);
                signin.toast("GitHub could not be reached. Check the connection and try again.");
            }
            _ => {
                render(&signin, State::SignedOut);
                signin.toast("GitHub did not give a sign-in code. Try again in a moment.");
            }
        }
    });
}

/// Wait for the code to be approved, then keep the token for every Fond app.
fn wait(signin: &Rc<Signin>, device: fond_github::DeviceCode) {
    let flag = signin.fresh_flag();
    let signin = signin.clone();
    glib::spawn_future_local(async move {
        let waiting = flag.clone();
        let result = gio::spawn_blocking(move || {
            let token = fond_github::poll_for_access_token(APP, &device, &waiting)?;
            let kept = fond_github::token::save(&token).err();
            let identity = fond_github::fetch_identity(APP, &token).ok();
            Ok::<_, fond_github::Error>((identity, kept))
        })
        .await;
        // Cancelled, or the window closed: the body already says what is true.
        if flag.load(Ordering::Relaxed) {
            return;
        }
        match result {
            Ok(Ok((identity, kept))) => {
                render(
                    &signin,
                    match identity {
                        Some(identity) => State::SignedIn(identity),
                        None => State::SignedInOffline,
                    },
                );
                if kept.is_some() {
                    signin.toast(
                        "Signed in, but the keyring did not keep it, so the other apps can't use it.",
                    );
                } else {
                    signin.toast("Signed in for the Fond apps.");
                }
            }
            Ok(Err(fond_github::Error::AccessDenied)) => {
                render(&signin, State::SignedOut);
                signin.toast("The sign-in was declined on GitHub.");
            }
            Ok(Err(fond_github::Error::ExpiredToken)) => {
                render(&signin, State::SignedOut);
                signin
                    .toast("The code expired before it was approved. Sign in again for a new one.");
            }
            Ok(Err(e)) if e.is_offline() => {
                render(&signin, State::SignedOut);
                signin.toast("The connection to GitHub was lost while waiting. Try again.");
            }
            _ => {
                render(&signin, State::SignedOut);
                signin.toast("The sign-in did not finish. Try again.");
            }
        }
    });
}
