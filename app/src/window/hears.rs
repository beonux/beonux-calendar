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
