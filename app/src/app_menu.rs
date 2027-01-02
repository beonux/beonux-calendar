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
    let popover = button.popover().expect("menu button has a popover");
    let list = popover
        .child()
        .and_downcast::<gtk::Box>()
        .expect("menu popover has a list");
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
    keys.connect_key_pressed(move |_, key, _, _| escape_key(&weak, key));
    window.add_controller(keys);
}

fn escape_key(weak: &glib::WeakRef<gtk::Window>, key: gdk::Key) -> glib::Propagation {
    if key == gdk::Key::Escape {
        weak.upgrade().iter().for_each(gtk::Window::close);
        return glib::Propagation::Stop;
    }
    glib::Propagation::Proceed
}

/// Open the app's offline User Guide in `beonux-text-editor` (falling back to rendered man page and `xdg-open`).
pub fn open_guide(package: &str) {
    open_guide_with(package, "beonux-text-editor", "xdg-open");
}

fn open_guide_with(package: &str, primary: &str, fallback: &str) {
    if let Some(path) = find_guide(package) {
        let _ = launch_with(&path, primary, fallback);
    }
}

/// Find the installed `USER-MANUAL.md`, or render the installed man page into a clean read-only text file.
pub fn find_guide(package: &str) -> Option<PathBuf> {
    let exe = std::env::current_exe().ok();
    let prefixes = [Path::new("/usr/share/doc"), Path::new("/usr/local/share/doc")];
    find_guide_in(exe.as_deref(), &prefixes, package, |pkg| {
        render_manpage_with("man", pkg, &std::env::temp_dir())
    })
}

fn find_guide_in(
    exe: Option<&Path>,
    prefixes: &[&Path],
    package: &str,
    render: impl FnOnce(&str) -> Option<PathBuf>,
) -> Option<PathBuf> {
    if let Some(found) = exe.and_then(|exe| guide_beside_exe(exe, package)) {
        return Some(found);
    }
    for prefix in prefixes {
        let candidate = prefix.join(package).join("USER-MANUAL.md");
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    render(package)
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

fn render_manpage_with(man: &str, package: &str, dir: &Path) -> Option<PathBuf> {
    let output = Command::new(man)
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
    let out = dir.join(format!("{package}-manual.txt"));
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

fn launch_with(path: &Path, primary: &str, fallback: &str) -> bool {
    let spawn = |program: &str| {
        Command::new(program)
            .arg(path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
    };
    match spawn(primary) {
        Ok(_) => true,
        Err(err) if err.kind() == ErrorKind::NotFound => spawn(fallback).is_ok(),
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
    fn guide_lookup_checks_installed_dev_prefix_and_man_fallback() {
        let root = std::env::temp_dir().join(format!("beonux-cal-guide-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let exe = root.join("usr/bin/beonux-calendar");
        let doc = root.join("usr/share/doc/beonux-calendar/USER-MANUAL.md");
        fs::create_dir_all(exe.parent().unwrap()).unwrap();
        fs::create_dir_all(doc.parent().unwrap()).unwrap();
        fs::write(&exe, b"").unwrap();
        fs::write(&doc, "# Guide\n").unwrap();
        assert_eq!(
            find_guide_in(Some(&exe), &[], "beonux-calendar", |_| None),
            Some(doc.clone())
        );
        fs::remove_file(&doc).unwrap();
        // Dev checkout fallback under parent/parent/parent/docs/USER-MANUAL.md.
        let dev_doc = root.join("docs/USER-MANUAL.md");
        fs::create_dir_all(dev_doc.parent().unwrap()).unwrap();
        fs::write(&dev_doc, "# Dev\n").unwrap();
        assert_eq!(guide_beside_exe(&exe, "beonux-calendar"), Some(dev_doc.clone()));
        fs::remove_file(&dev_doc).unwrap();
        assert_eq!(guide_beside_exe(&exe, "beonux-calendar"), None);
        // Prefix fallback and render fallback.
        let prefix = root.join("prefix");
        let prefixed = prefix.join("beonux-calendar/USER-MANUAL.md");
        fs::create_dir_all(prefixed.parent().unwrap()).unwrap();
        fs::write(&prefixed, "# Prefix\n").unwrap();
        assert_eq!(
            find_guide_in(None, &[prefix.as_path()], "beonux-calendar", |_| None),
            Some(prefixed)
        );
        let fallback = root.join("man.txt");
        assert_eq!(
            find_guide_in(None, &[root.as_path()], "missing", |_| Some(fallback.clone())),
            Some(fallback)
        );
        // Public lookup finds the repo guide or returns None for a nonexistent package.
        assert_eq!(guide_beside_exe(Path::new("/"), "cal"), None);
        assert_eq!(guide_beside_exe(Path::new("/a"), "cal"), None);
        assert_eq!(guide_beside_exe(Path::new("/a/b"), "cal"), None);
        assert!(find_guide("beonux-calendar-missing-pkg").is_none());
        open_guide("beonux-calendar-missing-pkg");
        open_guide_with("beonux-calendar", "/bin/true", "/bin/true");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn manpage_render_and_launcher_handle_success_fallback_and_errors() {
        let root = std::env::temp_dir().join(format!("beonux-cal-launch-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let fake_man = root.join("fake-man");
        fs::write(&fake_man, "#!/bin/sh\nprintf 'H\\010Hi\\n'\n").unwrap();
        fs::set_permissions(&fake_man, fs::Permissions::from_mode(0o755)).unwrap();
        let rendered = render_manpage_with(fake_man.to_str().unwrap(), "cal", &root).unwrap();
        assert_eq!(fs::read_to_string(&rendered).unwrap(), "Hi\n");
        // Empty or failing man command returns None.
        assert!(render_manpage_with("/bin/true", "cal", &root).is_none());
        assert!(render_manpage_with("/bin/false", "cal", &root).is_none());
        assert!(render_manpage_with("/nonexistent/man", "cal", &root).is_none());
        assert!(render_manpage_with(fake_man.to_str().unwrap(), "cal", &root.join("missing")).is_none());
        // Launcher tries primary, falls back on NotFound, returns false on non-executable error.
        let non_exec = root.join("not-exec");
        fs::write(&non_exec, b"").unwrap();
        fs::set_permissions(&non_exec, fs::Permissions::from_mode(0o600)).unwrap();
        assert!(launch_with(&rendered, "/bin/true", "/nonexistent"));
        assert!(launch_with(&rendered, "/nonexistent-beonux-editor", "/bin/true"));
        assert!(!launch_with(&rendered, non_exec.to_str().unwrap(), "/bin/true"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn escape_key_stops_only_on_escape() {
        let weak: glib::WeakRef<gtk::Window> = glib::WeakRef::new();
        assert_eq!(escape_key(&weak, gdk::Key::Escape), glib::Propagation::Stop);
        assert_eq!(escape_key(&weak, gdk::Key::Return), glib::Propagation::Proceed);
    }
}
