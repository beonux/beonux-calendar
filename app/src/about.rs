// SPDX-License-Identifier: GPL-3.0-or-later
//! The windows behind the last lines of the menu: the guide, and the one on Calendar itself.

use beonux_look::about::{self, About};
use beonux_look::guide;
use gtk::prelude::*;

use crate::words::{is_french, say};

/// The manual in both languages, which is a part of the program.
const MANUAL: &str = include_str!("USER-MANUAL.md");
const FRENCH: &str = include_str!("USER-MANUAL.fr.md");

/// Open the user guide beside the window of the app.
pub fn guide(over: &impl IsA<gtk::Window>) -> gtk::Window {
    let text = if is_french() { FRENCH } else { MANUAL };
    guide::open(over, &say("Calendar User Guide"), text)
}

/// Open the window on the app over its own.
pub fn open(over: &impl IsA<gtk::Window>) -> gtk::Window {
    about::open(
        over,
        &About {
            title: &say("About Calendar"),
            name: &say("Calendar"),
            version: &say(concat!("Version ", env!("CARGO_PKG_VERSION"))),
            sentence: &say("Your days, events, and plans in one file on this computer."),
            licence: &[
                say("© 2026 Sebastien Rousseau and Beonux contributors"),
                say(concat!("Free software, ", env!("CARGO_PKG_LICENSE"))),
            ]
            .join("\n"),
            page: (&say("Website"), "https://beonux.com"),
            close: &say("Close"),
        },
    )
}
