//! Start at login, quietly in the tray (`PLAN.md` D19). Off unless the user turns it on.
//!
//! In the sandbox the Background portal writes the login entry and may ask the user first; outside
//! one Porog writes `~/.config/autostart/` itself. Either way what runs at login is
//! `porog --background`: the tray icon and no window.

use std::fs;
use std::io;
use std::path::PathBuf;

use gtk::{gio, glib};
use gtk4 as gtk;

use glib::prelude::*;

const ENTRY_NAME: &str = "io.github.calstfrancis.Porog.desktop";

fn entry_path() -> PathBuf {
    glib::user_config_dir().join("autostart").join(ENTRY_NAME)
}

/// The login entry for a Porog that is not in a sandbox.
fn desktop_entry(exe: &str) -> String {
    format!(
        "[Desktop Entry]\nType=Application\nName=Porog\nComment=The way back into the Fond suite\n\
         Exec={exe} --background\nIcon=io.github.calstfrancis.Porog\nNoDisplay=true\n\
         X-GNOME-Autostart-enabled=true\n"
    )
}

/// Write or remove the login entry. Blocks on the disk, so call it from a worker thread.
fn set_file(on: bool) -> io::Result<()> {
    let path = entry_path();
    if !on {
        return match fs::remove_file(&path) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        };
    }
    let exe = std::env::current_exe()?;
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::write(path, desktop_entry(&exe.to_string_lossy()))
}

/// Ask the Background portal to start Porog at login (or stop). `Ok(true)` when the portal
/// says it is now set as asked.
async fn set_with_portal(on: bool) -> Result<bool, glib::Error> {
    let connection = gio::bus_get_future(gio::BusType::Session).await?;
    let token = "porog_autostart";
    let sender = connection
        .unique_name()
        .map(|n| n.trim_start_matches(':').replace('.', "_"))
        .unwrap_or_default();
    let request = format!("/org/freedesktop/portal/desktop/request/{sender}/{token}");
    let (done, answered) = futures_channel::oneshot::channel::<bool>();
    let done = std::cell::RefCell::new(Some(done));
    let subscription = connection.subscribe_to_signal(
        Some("org.freedesktop.portal.Desktop"),
        Some("org.freedesktop.portal.Request"),
        Some("Response"),
        Some(&request),
        None,
        gio::DBusSignalFlags::NONE,
        move |signal| {
            // (u response, a{sv} results): 0 is success; the results say what is now true.
            let ok = signal.parameters.child_value(0).get::<u32>() == Some(0)
                && glib::VariantDict::new(Some(&signal.parameters.child_value(1)))
                    .lookup::<bool>("autostart")
                    .ok()
                    .flatten()
                    == Some(on);
            if let Some(done) = done.borrow_mut().take() {
                let _ = done.send(ok);
            }
        },
    );
    let options = glib::VariantDict::new(None);
    options.insert("handle_token", token);
    options.insert("reason", "Keep Porog in the system tray after you log in");
    options.insert("autostart", on);
    options.insert("dbus-activatable", false);
    options.insert("commandline", vec!["porog", "--background"]);
    let call = connection
        .call_future(
            Some("org.freedesktop.portal.Desktop"),
            "/org/freedesktop/portal/desktop",
            "org.freedesktop.portal.Background",
            "RequestBackground",
            Some(&("", options.end()).to_variant()),
            None,
            gio::DBusCallFlags::NONE,
            -1,
        )
        .await;
    let outcome = match call {
        // The portal may ask the user, so the answer can take as long as they do.
        Ok(_) => Ok(answered.await.unwrap_or(false)),
        Err(error) => Err(error),
    };
    drop(subscription);
    outcome
}

/// Turn start-at-login on or off. `Ok(true)` when it is now as asked; `Ok(false)` when the
/// user or the portal said no.
pub async fn set(on: bool) -> Result<bool, String> {
    if porog_core::in_flatpak_sandbox() {
        return set_with_portal(on).await.map_err(|e| e.to_string());
    }
    gio::spawn_blocking(move || set_file(on))
        .await
        .map_err(|_| "the worker stopped".to_string())?
        .map(|()| true)
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_login_entry_starts_porog_in_the_background() {
        let entry = desktop_entry("/usr/bin/porog");
        assert!(entry.contains("Exec=/usr/bin/porog --background\n"));
        assert!(entry.starts_with("[Desktop Entry]\n"));
    }
}
