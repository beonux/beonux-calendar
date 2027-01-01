// SPDX-License-Identifier: GPL-3.0-or-later
//! Universal Beonux `b` app menu pattern: app actions, then User Guide and About, then Quit.
//! Designed as a standalone module ready to lift directly into `beonux-common/look`.

use std::fs;
use std::io::ErrorKind;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use beonux_look::button::{self, Weight};
use beonux_look::menu::{self, Line};
use beonux_look::symbol::known;
use gtk::accessible::Property;
use gtk::prelude::*;
use gtk::{gdk, glib};

/// Version and series shown in the About window.
const VERSION: &str = concat!(env!("CARGO_PKG_VERSION"), " (Prodigy)");

/// App metadata and translated labels for the shared `b` menu footer and About window.
#[derive(Clone, Copy, Debug)]
pub struct AppInfo<'a> {
    /// Localized app name, such as `Calendar`.
    pub title: &'a str,
    /// One calm sentence explaining what the app does.
    pub summary: &'a str,
    /// Label for the User Guide menu item.
    pub guide_label: &'a str,
    /// Label for the About menu item.
    pub about_label: &'a str,
    /// Label for the Quit menu item.
    pub quit_label: &'a str,
    /// Label for the Close button in the About window.
    pub close_label: &'a str,
}

/// Build the `b` menu button: app-specific lines, then hairline + User Guide / About, then hairline + Quit.
#[must_use]
pub fn build(menu_name: &str, actions: &[Line<'_>], info: &AppInfo<'_>) -> gtk::MenuButton {
    let button = menu::of(menu_name, actions);
    let Some(popover) = button.popover() else {
        return button;
    };
    let Some(list) = popover.child().and_downcast::<gtk::Box>() else {
        return button;
    };
    list.append(&divider());
    list.append(&row(
        "help-browser-symbolic",
        info.guide_label,
        "F1",
        "win.guide",
        &popover,
    ));
    list.append(&row("help-about-symbolic", info.about_label, "", "win.about", &popover));
    list.append(&divider());
    list.append(&row(
        "application-exit-symbolic",
        info.quit_label,
        "Ctrl Q",
        "app.quit",
        &popover,
    ));
    button
}

fn divider() -> gtk::Separator {
    let sep = gtk::Separator::new(gtk::Orientation::Horizontal);
    sep.add_css_class("menu-sep");
    sep
}

fn row(symbol: &str, name: &str, keys: &str, action: &str, popover: &gtk::Popover) -> gtk::Button {
    let parts = gtk::Box::new(gtk::Orientation::Horizontal, 13);
    parts.append(&gtk::Image::from_icon_name(known(symbol)));
    let label = gtk::Label::builder().label(name).xalign(0.0).hexpand(true).build();
    let shortcut = gtk::Label::builder().label(keys).css_classes(["quiet"]).build();
    parts.append(&label);
    parts.append(&shortcut);
    let item = gtk::Button::builder().child(&parts).build();
    item.set_detailed_action_name(action);
    item.update_property(&[Property::Label(name), Property::KeyShortcuts(keys)]);
    let menu = popover.downgrade();
    item.connect_clicked(move |_| {
        menu.upgrade().inspect(gtk::Popover::popdown);
    });
    item
}

/// Show the calm Beonux About sheet transient to `parent`.
pub fn show_about(parent: &gtk::ApplicationWindow, info: &AppInfo<'_>) {
    let body = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(13)
        .halign(gtk::Align::Center)
        .css_classes(["about"])
        .build();
    body.append(&button::logo(55));
    let title = centered_label(info.title, &["title"]);
    title.set_accessible_role(gtk::AccessibleRole::Heading);
    body.append(&title);
    body.append(&centered_label(VERSION, &["quiet"]));
    body.append(&centered_label(info.summary, &[]));
    body.append(&centered_label(
        "GPL-3.0-or-later\nSebastien Rousseau and Beonux contributors",
        &["quiet"],
    ));
    let close = button::words(info.close_label, Weight::Main);
    body.append(&close);
    let dialog = gtk::Window::builder()
        .transient_for(parent)
        .modal(true)
        .resizable(false)
        .decorated(false)
        .title(info.about_label)
        .child(&body)
        .default_widget(&close)
        .css_classes(["beonux"])
        .build();
    let weak = dialog.downgrade();
    close.connect_clicked(move |_| {
        weak.upgrade().iter().for_each(gtk::Window::close);
    });
    close_on_escape(&dialog);
    dialog.present();
}

fn centered_label(text: &str, classes: &[&str]) -> gtk::Label {
    gtk::Label::builder()
        .label(text)
        .css_classes(classes)
        .justify(gtk::Justification::Center)
        .wrap(true)
        .max_width_chars(34)
        .build()
}

fn close_on_escape(window: &gtk::Window) {
    let keys = gtk::EventControllerKey::new();
    let weak = window.downgrade();
    keys.connect_key_pressed(move |_, key, _, _| {
        if key == gdk::Key::Escape {
            weak.upgrade().iter().for_each(gtk::Window::close);
            return glib::Propagation::Stop;
        }
        glib::Propagation::Proceed
    });
    window.add_controller(keys);
}

/// Open the app's offline User Guide in `beonux-text-editor` (falling back to rendered man page and `xdg-open`).
pub fn open_guide(package: &str) {
    let Some(path) = find_guide(package) else {
        return;
    };
    let _ = launch_editor(&path);
}

/// Find the installed `USER-MANUAL.md`, or render the installed man page into a clean read-only text file.
pub fn find_guide(package: &str) -> Option<PathBuf> {
    if let Some(found) = std::env::current_exe()
        .ok()
        .and_then(|exe| guide_beside_exe(&exe, package))
    {
        return Some(found);
    }
    for prefix in ["/usr/share/doc", "/usr/local/share/doc"] {
        let candidate = Path::new(prefix).join(package).join("USER-MANUAL.md");
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    render_manpage(package)
}

fn guide_beside_exe(exe: &Path, package: &str) -> Option<PathBuf> {
    let installed = exe
        .parent()?
        .parent()?
        .join("share/doc")
        .join(package)
        .join("USER-MANUAL.md");
    if installed.is_file() {
        return Some(installed);
    }
    // Development builds under target/{debug,release}/: check the repository root.
    let dev = exe.parent()?.parent()?.parent()?.join("docs/USER-MANUAL.md");
    dev.is_file().then_some(dev)
}

fn render_manpage(package: &str) -> Option<PathBuf> {
    let output = Command::new("man")
        .env("MANWIDTH", "80")
        .args(["-P", "cat", package])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !output.status.success() || output.stdout.is_empty() {
        return None;
    }
    let clean = strip_overstrike(&String::from_utf8_lossy(&output.stdout));
    let out = std::env::temp_dir().join(format!("{package}-manual.txt"));
    let _ = fs::set_permissions(&out, fs::Permissions::from_mode(0o600));
    fs::write(&out, clean).ok()?;
    let _ = fs::set_permissions(&out, fs::Permissions::from_mode(0o444));
    Some(out)
}

fn strip_overstrike(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        if ch == '\u{8}' {
            out.pop();
        } else {
            out.push(ch);
        }
    }
    out
}

fn launch_editor(path: &Path) -> bool {
    let spawn = |program: &str| {
        Command::new(program)
            .arg(path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
    };
    match spawn("beonux-text-editor") {
        Ok(_) => true,
        Err(err) if err.kind() == ErrorKind::NotFound => spawn("xdg-open").is_ok(),
        Err(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strip_overstrike_removes_man_bold_and_underline() {
        assert_eq!(
            strip_overstrike("N\x08NA\x08AM\x08ME\x08E _\x08t_\x08e_\x08x_\x08t"),
            "NAME text"
        );
    }

    #[test]
    fn guide_beside_exe_finds_installed_manual_first() {
        let root = std::env::temp_dir().join(format!("beonux-cal-guide-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let exe = root.join("usr/bin/beonux-calendar");
        let doc = root.join("usr/share/doc/beonux-calendar/USER-MANUAL.md");
        fs::create_dir_all(exe.parent().unwrap()).unwrap();
        fs::create_dir_all(doc.parent().unwrap()).unwrap();
        fs::write(&exe, b"").unwrap();
        fs::write(&doc, "# Guide\n").unwrap();
        assert_eq!(guide_beside_exe(&exe, "beonux-calendar"), Some(doc));
        let _ = fs::remove_dir_all(&root);
    }
}
