// SPDX-License-Identifier: GPL-3.0-or-later
//! States beside the happy path: a power cut while writing, a file that cannot be read, and a fresh first start.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use gtk::glib::translate::IntoGlib;
use gtk::prelude::*;
use gtk::{gio, glib};

use crate::reach;
use crate::seen::{Seen, all, kept, until};

/// Run all edge-state checks plus the universal `b` app menu and view-switch checks.
pub fn check(app: &gtk::Application) {
    view_switch_stays_mapped(app);
    inspector_and_views(app);
    app_menu_check(app);
    first_start();
    power_cut_leftover(app);
    unreadable_files(app);
}

fn inspector_and_views(app: &gtk::Application) {
    let _ = fs::remove_file(kept());
    app.activate();
    let seen = Seen(app.windows().remove(0));
    until("the window has its size", || seen.0.width() > 0);
    inspector_nlp_and_chips(&seen);
    inspector_task_due_and_done(&seen);
    date_popover_check(&seen);
    narrow_view_picker_check(&seen);
    bare_shortcuts_and_noops(&seen);
    stale_plan_refresh(&seen);
    seen.0.close();
    until("the window is closed", || app.windows().is_empty());
}

fn send_key(ctrls: &[gtk::EventControllerKey], key: gtk::gdk::Key) {
    let none = gtk::gdk::ModifierType::empty();
    for ctrl in ctrls {
        let _: bool = ctrl.emit_by_name("key-pressed", &[&key.into_glib(), &0_u32, &none]);
    }
}

fn bare_shortcuts_and_noops(seen: &Seen) {
    // Empty ask, take without offer, accept without plan, delete without open event.
    seen.act("ask");
    seen.act("take");
    seen.act("accept");
    seen.act("delete-all");
    // Open an all-day event to exercise When::Days editor fill.
    seen.act("new");
    seen.entry("What is it?").set_text("Holiday");
    flip_switch(seen, 0);
    seen.act("save-all");
    seen.piece("Holiday").emit_clicked();
    seen.act("cancel");
    // Bare single-key shortcut controller: active on non-editable focus, ignored while typing.
    let ctrls: Vec<_> = seen
        .0
        .observe_controllers()
        .into_iter()
        .filter_map(|item| item.ok()?.downcast::<gtk::EventControllerKey>().ok())
        .collect();
    GtkWindowExt::set_focus(&seen.0, None::<&gtk::Widget>);
    send_key(&ctrls, gtk::gdk::Key::w);
    assert_eq!(seen.of_class::<gtk::Button>("head").len(), 7);
    send_key(&ctrls, gtk::gdk::Key::x);
    seen.entry("Example: 2 hours for the report by Friday").grab_focus();
    send_key(&ctrls, gtk::gdk::Key::d);
    assert_eq!(seen.of_class::<gtk::Button>("head").len(), 7);
    seen.act("day");
    // App quit action terminates cleanly on a standalone app instance.
    let quit_app = beonux_calendar::app();
    quit_app.set_application_id(None);
    quit_app.set_flags(quit_app.flags() | gio::ApplicationFlags::NON_UNIQUE);
    quit_app.register(gio::Cancellable::NONE).unwrap();
    ActionGroupExt::activate_action(&quit_app, "quit", None);
}

fn inspector_nlp_and_chips(seen: &Seen) {
    // NLP event & task live preview and save from inspector title.
    seen.act("new");
    seen.entry("What is it?").set_text("Lunch tomorrow at 12");
    seen.act("save-all");
    seen.act("new");
    seen.entry("What is it?").set_text("2 hours for slides by Friday");
    seen.act("save-all");
    // Duration chip sets manual time and updates end time.
    seen.act("new");
    seen.entry("What is it?").set_text("Quick sync");
    seen.press("30 min");
    seen.act("save-all");
}

fn flip_switch(seen: &Seen, at: usize) {
    let switches = seen.parts::<gtk::Switch>();
    switches[at].set_active(true);
}

fn inspector_task_due_and_done(seen: &Seen) {
    seen.act("new");
    seen.entry("What is it?").set_text("Submit form");
    seen.press("Task");
    // Switch 0 = All day, switch 1 = Has a due date.
    flip_switch(seen, 1);
    seen.act("save-all");
    seen.piece("Submit form").emit_clicked();
    // Switch 2 = Mark as done.
    flip_switch(seen, 2);
    seen.act("save-all");
}

fn popover_buttons(root: &gtk::Widget) -> Vec<gtk::Button> {
    all(root)
        .into_iter()
        .filter_map(|w| w.downcast::<gtk::Button>().ok())
        .collect()
}

fn date_popover_check(seen: &Seen) {
    let anchor = seen
        .parts::<gtk::MenuButton>()
        .into_iter()
        .find(|btn| btn.has_css_class("date-anchor"))
        .expect("date anchor");
    anchor.popup();
    let pop = anchor.popover().unwrap().child().unwrap();
    until("date popover opens", || !popover_buttons(&pop).is_empty());
    let click_tip = |tip: &str| {
        popover_buttons(&pop)
            .into_iter()
            .find(|b| b.tooltip_text().is_some_and(|t| t == tip))
            .unwrap()
            .emit_clicked();
    };
    click_tip("Next month");
    click_tip("Month before");
    let day_btn = popover_buttons(&pop)
        .into_iter()
        .find(|b| b.has_css_class("day") && !b.has_css_class("other"))
        .unwrap();
    double_click_day(&day_btn, seen);
    day_btn.emit_clicked();
}

fn double_click_day(day_btn: &gtk::Button, seen: &Seen) {
    let click = day_btn
        .observe_controllers()
        .into_iter()
        .filter_map(|item| item.ok()?.downcast::<gtk::GestureClick>().ok())
        .next();
    if let Some(click) = click {
        click.emit_by_name::<()>("pressed", &[&1_i32, &10.0_f64, &10.0_f64]);
        click.emit_by_name::<()>("pressed", &[&2_i32, &10.0_f64, &10.0_f64]);
        seen.act("cancel");
    }
}

fn narrow_view_picker_check(seen: &Seen) {
    seen.0.set_default_size(420, 610);
    let picker = || {
        seen.parts::<gtk::MenuButton>()
            .into_iter()
            .find(|btn| btn.has_css_class("view-picker") && btn.is_visible())
    };
    until("compact view picker appears", || picker().is_some());
    let menu = picker().unwrap();
    menu.popup();
    let list = menu.popover().unwrap().child().unwrap();
    let item = all(&list)
        .into_iter()
        .filter_map(|w| w.downcast::<gtk::ToggleButton>().ok())
        .find(|b| b.label().is_some_and(|l| l == "3 Days"))
        .unwrap();
    item.emit_clicked();
    seen.0.set_default_size(987, 610);
    until("wide segmented view returns", || {
        !seen.of_class::<gtk::Box>("segmented").is_empty()
    });
}

fn stale_plan_refresh(seen: &Seen) {
    seen.entry("Example: 2 hours for the report by Friday")
        .set_text("1 hour for review by Friday");
    seen.act("ask");
    until("plan offer appears", || !seen.of_class::<gtk::Box>("offer").is_empty());
    // Externally mutate calendar.ics while the plan waits so Accept sees a stale calendar.
    let mut text = fs::read_to_string(kept()).unwrap();
    let extra = "BEGIN:VEVENT\r\nUID:ext-1\r\nSUMMARY:External\r\nDTSTART;VALUE=DATE:20270501\r\nEND:VEVENT\r\n";
    text = text.replace("END:VCALENDAR", &format!("{extra}END:VCALENDAR"));
    fs::write(kept(), text).unwrap();
    seen.act("accept");
    until("updated plan notice appears", || {
        !seen.of_class::<gtk::Box>("note").is_empty() && seen.note().contains("updated plan")
    });
    seen.act("not-now");
}

/// Switching between Day, Week, Month, and Year never unmaps the segmented view bar.
fn view_switch_stays_mapped(app: &gtk::Application) {
    let _ = fs::remove_file(kept());
    app.activate();
    let seen = Seen(app.windows().remove(0));
    until("the window has its size", || seen.0.width() > 0);
    let unmaps = std::rc::Rc::new(std::cell::Cell::new(0_usize));
    let seg = seen.of_class::<gtk::Box>("segmented").remove(0);
    let count = unmaps.clone();
    seg.connect_unmap(move |_| count.set(count.get() + 1));
    seen.press("Week");
    assert_eq!(seen.of_class::<gtk::Button>("head").len(), 7);
    seen.press("Month");
    assert!(seen.of_class::<gtk::Button>("day").len() >= 35);
    seen.press("Year");
    assert_eq!(seen.of_class::<gtk::Button>("year-month-head").len(), 12);
    seen.press("Day");
    assert!(seen.of_class::<gtk::Button>("head").is_empty());
    assert_eq!(
        unmaps.get(),
        0,
        "segmented view buttons must never unmap on steady width"
    );
    seen.0.close();
    until("the window is closed", || app.windows().is_empty());
}

fn app_menu_check(app: &gtk::Application) {
    let _ = fs::remove_file(kept());
    app.activate();
    let seen = Seen(app.windows().remove(0));
    until("the window has its size", || seen.0.width() > 0);
    let bee = seen
        .parts::<gtk::MenuButton>()
        .into_iter()
        .find(|btn| btn.has_css_class("bee"))
        .expect("the b app menu button");
    bee.popup();
    let list = bee.popover().unwrap().child().unwrap();
    until("the app menu opens", || !labels_in(&list).is_empty());
    let names = labels_in(&list);
    for expected in ["Calendar User Guide", "About Calendar", "Quit Calendar"] {
        assert!(names.iter().any(|n| n == expected), "missing {expected} in {names:?}");
    }
    // Clicking About inside the b menu opens the About sheet and closes the popover.
    popover_buttons(&list)
        .into_iter()
        .find(|b| labels_in(b.upcast_ref()).iter().any(|l| l == "About Calendar"))
        .unwrap()
        .emit_clicked();
    verify_about_sheet(&seen);
    seen.0.close();
    until("the window is closed", || app.windows().is_empty());
}

fn verify_about_sheet(seen: &Seen) {
    until("the about window opens", || toplevel("About Calendar").is_some());
    let dialog = toplevel("About Calendar").unwrap();
    until("the about window has its size", || dialog.width() > 0);
    assert!(labels_in(dialog.upcast_ref()).iter().any(|t| t == "Version 0.0.1"));
    reach::assert_that_each_control_is_reached(&dialog);
    press_escape(&dialog);
    until("the about window closes on Escape", || {
        toplevel("About Calendar").is_none()
    });
    seen.act("about");
    until("the about window opens again", || toplevel("About Calendar").is_some());
    close_button(&toplevel("About Calendar").unwrap()).emit_clicked();
    until("the about window closes", || toplevel("About Calendar").is_none());
    verify_guide(seen);
}

/// The guide opens once.
fn verify_guide(seen: &Seen) {
    seen.act("guide");
    until("the guide opens", || toplevel("Calendar User Guide").is_some());
    let guide = toplevel("Calendar User Guide").unwrap();
    seen.act("guide");
    assert_eq!(
        toplevel("Calendar User Guide").as_ref(),
        Some(&guide),
        "there is only one"
    );
    guide.close();
    until("the guide closes", || toplevel("Calendar User Guide").is_none());
}

/// Use the shortcut for Escape of this window.
fn press_escape(dialog: &gtk::Window) {
    let controllers = dialog.observe_controllers();
    let keys = (0..controllers.n_items())
        .filter_map(|place| controllers.item(place)?.downcast::<gtk::ShortcutController>().ok());
    let mut all = keys.flat_map(|keys| (0..keys.n_items()).filter_map(move |place| keys.item(place)));
    let escape = all
        .find_map(|one| {
            let one = one.downcast::<gtk::Shortcut>().ok()?;
            (one.trigger()?.to_str() == "Escape").then_some(one)
        })
        .expect("Escape closes it");
    let leave = escape.action().unwrap();
    assert!(leave.activate(gtk::ShortcutActionFlags::empty(), dialog, None));
}

fn labels_in(root: &gtk::Widget) -> Vec<String> {
    all(root)
        .into_iter()
        .filter_map(|w| w.downcast::<gtk::Label>().ok())
        .map(|l| l.label().into())
        .collect()
}

fn toplevel(title: &str) -> Option<gtk::Window> {
    gtk::Window::list_toplevels()
        .into_iter()
        .filter_map(|w| w.downcast::<gtk::Window>().ok())
        .find(|w| w.title().is_some_and(|t| t == title) && w.is_visible())
}

fn close_button(dialog: &gtk::Window) -> gtk::Button {
    all(dialog.upcast_ref())
        .into_iter()
        .filter_map(|w| w.downcast::<gtk::Button>().ok())
        .find(|b| b.label().is_some_and(|l| l == "Close"))
        .unwrap()
}

fn fresh_home(name: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("beonux-calendar-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&home);
    fs::create_dir_all(&home).unwrap();
    home
}

fn isolated(program: &str, home: &Path) -> Command {
    let mut cmd = Command::new(program);
    cmd.env("HOME", home)
        .env("XDG_DATA_HOME", home.join("data"))
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("XDG_STATE_HOME", home.join("state"))
        .env("XDG_CACHE_HOME", home.join("cache"))
        .env("TZ", "Europe/London");
    cmd
}

/// First start of the program itself on a completely empty home writes nothing.
fn first_start() {
    let home = fresh_home("first-start");
    let program = env!("CARGO_BIN_EXE_beonux-calendar");
    let list = isolated(program, &home).arg("list").output().unwrap();
    assert!(list.status.success(), "{:?}", list.status);
    assert_eq!(String::from_utf8(list.stdout).unwrap(), "[]\n");
    let plan = isolated(program, &home).arg("plan").output().unwrap();
    assert!(plan.status.success(), "{:?}", plan.status);
    let mut child = isolated(program, &home).spawn().unwrap();
    std::thread::sleep(Duration::from_secs(1));
    assert!(child.try_wait().unwrap().is_none(), "it ended on first start");
    child.kill().unwrap();
    child.wait().unwrap();
    assert!(!home.join("data/beonux-calendar/calendar.ics").exists());
    assert!(!home.join("config/beonux-calendar/rules").exists());
    assert!(!home.join("state/beonux-calendar/told").exists());
    let due = isolated(program, &home).arg("due").output().unwrap();
    assert!(due.status.success(), "{:?}", due.status);
    let _ = fs::remove_dir_all(&home);
}

/// A half-written calendar.new left by a power cut does not hide existing events.
fn power_cut_leftover(app: &gtk::Application) {
    let file = kept();
    let new = file.with_extension("new");
    let _ = fs::remove_file(&file);
    let _ = fs::remove_file(&new);
    app.activate();
    let seen = Seen(app.windows().remove(0));
    until("the window has its size", || seen.0.width() > 0);
    seen.add("Doctor", 0);
    seen.0.close();
    until("the window is closed", || app.windows().is_empty());
    fs::write(&new, "BEGIN:VCALENDAR\r\nTRUNCATED").unwrap();
    app.activate();
    let seen = Seen(app.windows().remove(0));
    until("the window has its size", || seen.0.width() > 0);
    assert!(seen.piece("Doctor").is_visible());
    seen.add("Lunch", 0);
    assert!(!new.exists(), "next save removes leftover temp file");
    seen.0.close();
    until("the window is closed", || app.windows().is_empty());
    let _ = fs::remove_file(&file);
}

/// An unreadable calendar.ics or opened .ics file fails loudly and never destroys events.
fn unreadable_files(app: &gtk::Application) {
    let file = kept();
    let _ = fs::remove_file(&file);
    app.activate();
    let seen = Seen(app.windows().remove(0));
    until("the window has its size", || seen.0.width() > 0);
    seen.add("Keep", 0);
    seen.0.close();
    until("the window is closed", || app.windows().is_empty());
    let original = fs::read_to_string(&file).unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o000)).unwrap();
    if fs::read(&file).is_err() {
        check_unreadable_cli();
        check_unreadable_window(app);
    }
    fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), original);
    let _ = fs::remove_file(&file);
}

fn check_unreadable_cli() {
    let program = env!("CARGO_BIN_EXE_beonux-calendar");
    let list = Command::new(program).arg("list").output().unwrap();
    assert!(
        !list.status.success(),
        "list must fail when calendar.ics cannot be read"
    );
    assert!(String::from_utf8_lossy(&list.stderr).contains("cannot be read"));
    let plan = Command::new(program).arg("plan").output().unwrap();
    assert!(
        !plan.status.success(),
        "plan must fail when calendar.ics cannot be read"
    );
    assert!(String::from_utf8_lossy(&plan.stderr).contains("cannot be read"));
}

fn check_unreadable_window(app: &gtk::Application) {
    let sent = glib::user_data_dir().join("closed.ics");
    fs::write(&sent, "BEGIN:VCALENDAR\r\nEND:VCALENDAR\r\n").unwrap();
    fs::set_permissions(&sent, fs::Permissions::from_mode(0o000)).unwrap();
    app.activate();
    let seen = Seen(app.windows().remove(0));
    until("the window has its size", || seen.0.width() > 0);
    assert!(!kept().with_file_name("calendar-damaged.ics").exists());
    seen.add("Blocked", 0);
    assert!(seen.note().contains("could not be saved"));
    app.open(&[gio::File::for_path(&sent)], "");
    until("unreadable file is refused", || {
        app.windows().iter().any(|window| {
            let w = Seen(window.clone());
            !w.of_class::<gtk::Box>("note").is_empty() && w.note() == "There is no event in this file."
        })
    });
    app.windows().iter().for_each(gtk::Window::close);
    until("all windows closed", || app.windows().is_empty());
    let _ = fs::set_permissions(&sent, fs::Permissions::from_mode(0o600));
    let _ = fs::remove_file(&sent);
}
