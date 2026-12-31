// SPDX-License-Identifier: GPL-3.0-or-later
//! What the window says at its foot.

use beonux_look::button::round;
use gtk::prelude::*;

use crate::words::say;

/// One line at the foot of the window, with one button.
pub struct Note {
    /// Everything.
    pub all: gtk::Box,
    text: gtk::Label,
    button: gtk::Button,
}

impl Note {
    /// An empty line, not seen yet.
    pub fn new() -> Self {
        let text = gtk::Label::builder().xalign(0.0).wrap(true).hexpand(true).build();
        let button = gtk::Button::builder().css_classes(["plain"]).build();
        let close = round("window-close-symbolic", &say("Close this line"));
        close.set_action_name(Some("win.cancel"));
        let all = gtk::Box::builder()
            .spacing(8)
            .css_classes(["note"])
            .visible(false)
            .build();
        all.append(&text);
        all.append(&button);
        all.append(&close);
        Self { all, text, button }
    }

    /// Say this, with a button of this name for this action.
    pub fn say(&self, text: &str, button: Option<(&str, &str)>) {
        self.text.set_label(text);
        self.button.set_visible(button.is_some());
        if let Some((name, action)) = button {
            self.button.set_label(name);
            self.button.set_action_name(Some(action));
        }
        self.all.set_visible(true);
        self.text.announce(text, gtk::AccessibleAnnouncementPriority::Medium);
    }
}
