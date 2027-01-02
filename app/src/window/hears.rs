// SPDX-License-Identifier: GPL-3.0-or-later
//! What the window hears that no button says: the clock, another program that writes the file, and its own size.

use std::cell::RefCell;
use std::rc::{Rc, Weak};

use gtk::prelude::*;
use gtk::{gio, glib};

use super::Window;

impl Window {
    pub(super) fn listen(self: &Rc<Self>) {
        let weak = Rc::downgrade(self);
        self.search
            .connect_search_changed(move |_| weak.upgrade().iter().for_each(Self::show));
        let weak = Rc::downgrade(self);
        self.planning
            .listen(move || weak.upgrade().iter().for_each(Self::keep_rules));
        // Once a minute the line for now moves on, and at midnight the day does.
        let weak = Rc::downgrade(self);
        let minute = glib::timeout_add_seconds_local(60, move || {
            weak.upgrade().iter().for_each(|this| {
                this.check();
                this.show();
            });
            glib::ControlFlow::Continue
        });
        let held = RefCell::new(Some((self.watch(), minute)));
        self.window.connect_destroy(move |_| {
            if let Some((_, minute)) = held.take() {
                minute.remove();
            }
        });
        let weak = Rc::downgrade(self);
        self.window.connect_realize(move |window| {
            window.surface().iter().for_each(|surface| fits(surface, &weak));
        });
        watch_dpi(Rc::downgrade(self));
        self.window.add_controller(shortcuts(&self.window));
    }

    /// Another program, such as the top bar, may write the same file.
    fn watch(self: &Rc<Self>) -> Option<gio::FileMonitor> {
        let folder = gio::File::for_path(self.store.file().parent().expect("calendar path has a parent"));
        let watch = folder.monitor_directory(gio::FileMonitorFlags::WATCH_MOVES, gio::Cancellable::NONE);
        let weak = Rc::downgrade(self);
        let looks = move |this: &Rc<Self>| {
            if this.store.look() {
                this.check();
                this.show();
            }
        };
        watch
            .inspect(|watch| {
                watch.connect_changed(move |_, _, _, _| weak.upgrade().iter().for_each(looks));
            })
            .ok()
    }
}

/// Tell the window when it has another size.
fn fits(surface: &gtk::gdk::Surface, weak: &Weak<Window>) {
    let weak = weak.clone();
    surface.connect_layout(move |_, width, _| {
        let weak = weak.clone();
        // The parts have their new size after this.
        glib::idle_add_local_once(move || weak.upgrade().iter().for_each(|this| this.fit(width)));
    });
}

fn watch_dpi(weak: Weak<Window>) {
    gtk::Settings::default().iter().for_each(|settings| {
        let weak = weak.clone();
        settings.connect_gtk_xft_dpi_notify(move |_| {
            weak.upgrade()
                .iter()
                .filter(|this| this.window.width() > 0)
                .for_each(|this| this.fit(this.window.width()));
        });
    });
}

/// Single-key shortcuts when no text field has the keys: D, W, M, Y, N, C, T and /.
const BARE_KEYS: [(char, &str); 8] = [
    ('d', "win.day"),
    ('w', "win.week"),
    ('m', "win.month"),
    ('y', "win.year"),
    ('n', "win.new"),
    ('c', "win.new"),
    ('t', "win.today"),
    ('/', "win.search"),
];

fn shortcuts(window: &gtk::ApplicationWindow) -> gtk::EventControllerKey {
    let keys = gtk::EventControllerKey::new();
    let win = window.downgrade();
    keys.connect_key_pressed(move |_, key, _, mods| handle_key(&win, key, mods));
    keys
}

fn bare_action(key: gtk::gdk::Key, mods: gtk::gdk::ModifierType, typing: bool) -> Option<&'static str> {
    let has_mod = mods.intersects(gtk::gdk::ModifierType::CONTROL_MASK | gtk::gdk::ModifierType::ALT_MASK);
    if has_mod || typing {
        return None;
    }
    let ch = key.to_unicode()?.to_ascii_lowercase();
    BARE_KEYS
        .iter()
        .find(|(bound, _)| *bound == ch)
        .map(|(_, action)| *action)
}

fn handle_key(
    win: &glib::WeakRef<gtk::ApplicationWindow>,
    key: gtk::gdk::Key,
    mods: gtk::gdk::ModifierType,
) -> glib::Propagation {
    let Some(win) = win.upgrade() else {
        return glib::Propagation::Proceed;
    };
    let Some(action) = bare_action(key, mods, is_typing(&win)) else {
        return glib::Propagation::Proceed;
    };
    let _ = WidgetExt::activate_action(&win, action, None);
    glib::Propagation::Stop
}

fn is_typing(window: &gtk::ApplicationWindow) -> bool {
    let Some(focus) = gtk::prelude::GtkWindowExt::focus(window) else {
        return false;
    };
    let mut current = Some(focus);
    while let Some(widget) = current {
        if widget.is::<gtk::Editable>() || widget.is::<gtk::TextView>() {
            return true;
        }
        current = widget.parent();
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bare_action_maps_shortcuts_only_when_unmodified_and_not_typing() {
        let none = gtk::gdk::ModifierType::empty();
        assert_eq!(bare_action(gtk::gdk::Key::d, none, false), Some("win.day"));
        assert_eq!(bare_action(gtk::gdk::Key::W, none, false), Some("win.week"));
        assert_eq!(bare_action(gtk::gdk::Key::m, none, false), Some("win.month"));
        assert_eq!(bare_action(gtk::gdk::Key::y, none, false), Some("win.year"));
        assert_eq!(bare_action(gtk::gdk::Key::n, none, false), Some("win.new"));
        assert_eq!(bare_action(gtk::gdk::Key::slash, none, false), Some("win.search"));
        assert_eq!(bare_action(gtk::gdk::Key::x, none, false), None);
        assert_eq!(bare_action(gtk::gdk::Key::Shift_L, none, false), None);
        assert_eq!(bare_action(gtk::gdk::Key::d, none, true), None);
        assert_eq!(
            bare_action(gtk::gdk::Key::d, gtk::gdk::ModifierType::CONTROL_MASK, false),
            None
        );
        let dead: glib::WeakRef<gtk::ApplicationWindow> = glib::WeakRef::new();
        assert_eq!(handle_key(&dead, gtk::gdk::Key::d, none), glib::Propagation::Proceed);
        let day = beonux_calendar_core::Day::new(2027, 1, 4).unwrap();
        assert_eq!(super::super::at_a_good_hour_at(day, 10).minute, 600);
        assert_eq!(super::super::at_a_good_hour_at(day, 23).minute, 540);
    }
}
