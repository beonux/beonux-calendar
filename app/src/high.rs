// SPDX-License-Identifier: GPL-3.0-or-later
//! Words that scroll only where there is less room than they need.
//!
//! A `GtkScrolledWindow` alone counts the lines as if the window were narrow, and leaves an empty one below them.

use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{Orientation, SizeRequestMode, glib};

/// So much of the words is always seen: one line.
const LEAST: i32 = 21;

/// A part that is as high as its words need, and scrolls them where it cannot be.
pub fn scroll(words: &gtk::Box) -> gtk::Box {
    let scroll = gtk::ScrolledWindow::builder()
        .child(words)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .build();
    let all = gtk::Box::new(Orientation::Vertical, 0);
    all.append(&scroll);
    all.set_layout_manager(Some(glib::Object::new::<High>()));
    all
}

glib::wrapper! {
    /// Asks for the height of what is scrolled, at the width that there is.
    pub struct High(ObjectSubclass<Layout>) @extends gtk::LayoutManager;
}

/// What GTK calls.
#[derive(Default)]
pub struct Layout;

#[glib::object_subclass]
impl ObjectSubclass for Layout {
    const NAME: &'static str = "BeonuxCalendarHigh";
    type Type = High;
    type ParentType = gtk::LayoutManager;
}

impl ObjectImpl for Layout {}

impl LayoutManagerImpl for Layout {
    fn request_mode(&self, _: &gtk::Widget) -> SizeRequestMode {
        SizeRequestMode::HeightForWidth
    }

    fn measure(&self, all: &gtk::Widget, way: Orientation, size: i32) -> (i32, i32, i32, i32) {
        let scroll = all.first_child().and_downcast::<gtk::ScrolledWindow>();
        let port = scroll.and_then(|scroll| scroll.child());
        let words = port.and_then(|port| port.first_child());
        let (least, usual, ..) = words.map_or((0, 0, -1, -1), |words| words.measure(way, size));
        let least = if way == Orientation::Vertical {
            usual.min(LEAST)
        } else {
            least
        };
        (least, usual, -1, -1)
    }

    fn allocate(&self, all: &gtk::Widget, width: i32, height: i32, _: i32) {
        let scroll = all.first_child();
        scroll
            .iter()
            .for_each(|scroll| scroll.allocate(width, height, -1, None));
    }
}
