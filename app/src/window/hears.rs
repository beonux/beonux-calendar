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
        let folder = gio::File::for_path(self.store.file().parent()?);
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
    if let Some(settings) = gtk::Settings::default() {
        settings.connect_gtk_xft_dpi_notify(move |_| {
            weak.upgrade()
                .iter()
                .filter(|this| this.window.width() > 0)
                .for_each(|this| this.fit(this.window.width()));
        });
    }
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

fn handle_key(
    win: &glib::WeakRef<gtk::ApplicationWindow>,
    key: gtk::gdk::Key,
    mods: gtk::gdk::ModifierType,
) -> glib::Propagation {
    let has_mod = mods.intersects(gtk::gdk::ModifierType::CONTROL_MASK | gtk::gdk::ModifierType::ALT_MASK);
    let Some(win) = win.upgrade().filter(|win| !has_mod && !is_typing(win)) else {
        return glib::Propagation::Proceed;
    };
    let Some(ch) = key.to_unicode().map(|ch| ch.to_ascii_lowercase()) else {
        return glib::Propagation::Proceed;
    };
    let Some((_, action)) = BARE_KEYS.iter().find(|(bound, _)| *bound == ch) else {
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
