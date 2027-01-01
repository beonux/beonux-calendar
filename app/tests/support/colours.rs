// SPDX-License-Identifier: GPL-3.0-or-later
//! Colours and labels, as a person chooses them.

use std::fs;

use gtk::prelude::*;

use crate::seen::{Seen, all, kept, until};
use crate::widths::{look, shoot};

/// The buttons for the colours, in their order.
fn buttons(seen: &Seen) -> Vec<gtk::ToggleButton> {
    let buttons = seen.of_class::<gtk::ToggleButton>("colour");
    assert_eq!(buttons.len(), 8);
    buttons
}

/// The field for the label. Its name is another one in French.
fn label(seen: &Seen) -> gtk::Entry {
    let fields = buttons(seen)[0].ancestor(gtk::FlowBox::static_type()).unwrap();
    let parts = all(&fields.parent().unwrap()).into_iter();
    parts.filter_map(|part| part.downcast().ok()).next().unwrap()
}

/// Press this colour, and the others are not chosen any more.
fn press(seen: &Seen, at: usize) {
    let buttons = buttons(seen);
    buttons[at].emit_clicked();
    let chosen = buttons.iter().map(gtk::ToggleButton::is_active);
    assert_eq!(chosen.filter(|is_on| *is_on).count(), 1);
    assert!(buttons[at].is_active());
}

fn open(seen: &Seen, title: &str) {
    let mut rows = seen.of_class::<gtk::Button>("row").into_iter();
    let is_it = |row: &gtk::Button| {
        let parts = all(row.upcast_ref()).into_iter();
        let mut labels = parts.filter_map(|part| part.downcast::<gtk::Label>().ok());
        labels.any(|label| label.label() == title)
    };
    rows.find(is_it).unwrap().emit_clicked();
}

pub fn choose(seen: &Seen) {
    seen.add("Letter", 0);
    assert!(
        !fs::read_to_string(kept()).unwrap().contains("COLOR"),
        "nobody chose one"
    );
    open(seen, "Letter");
    assert!(buttons(seen)[0].is_active(), "indigo, as before");
    // What was typed for a colour waits there, and only the chosen one counts.
    label(seen).set_text("Never mind");
    press(seen, 1);
    assert_eq!(label(seen).text(), "");
    label(seen).set_text("Work");
    press(seen, 0);
    assert_eq!(label(seen).text(), "Never mind");
    press(seen, 1);
    assert_eq!(label(seen).text(), "Work");
    // The key saves, as in the title.
    label(seen).emit_activate();
    assert_eq!(seen.rows(), ["Letter | 09:00 – 10:00 | Work"]);
    assert_eq!(
        seen.of_class::<gtk::Button>("blue").len(),
        2,
        "in the day and in its list"
    );
    let text = fs::read_to_string(kept()).unwrap();
    assert!(
        text.contains("COLOR:blue") && text.contains("LABEL;COLOR=blue:Work"),
        "{text}"
    );
    assert!(!text.contains("Never mind"));
    // The next event of this colour has the label, and a new name is for both.
    seen.add("Call", 0);
    open(seen, "Call");
    assert!(
        buttons(seen)[0].is_active() && label(seen).text().is_empty(),
        "a new event is indigo"
    );
    press(seen, 1);
    assert_eq!(label(seen).text(), "Work");
    label(seen).set_text("Office");
    seen.press("Done");
    assert!(
        seen.rows().iter().all(|row| row.ends_with("| Office")),
        "{:?}",
        seen.rows()
    );
    assert!(seen.piece("Call").tooltip_text().unwrap().ends_with(", Office"));
    found(seen);
    seen.act("undo");
    assert!(
        seen.rows().iter().any(|row| row.ends_with("| Work")),
        "{:?}",
        seen.rows()
    );
}

/// The search finds the events of a label.
fn found(seen: &Seen) {
    seen.act("search");
    let search = &seen.parts::<gtk::SearchEntry>()[0];
    search.set_text("offi");
    until("both are found", || {
        seen.texts("chosen-day").contains(&"Found".to_owned()) && seen.rows().len() == 2
    });
    seen.act("cancel");
}

/// All is large enough for a finger, and no name is cut off, in each width and with the largest letters.
pub fn fit(seen: &Seen) {
    let settings = gtk::Settings::default().unwrap();
    let usual = settings.gtk_xft_dpi();
    for (size, letters) in [(usual, ""), (usual * 3 / 2, "-large")] {
        settings.set_gtk_xft_dpi(size);
        for width in [987, 612, 302] {
            seen.0.set_default_size(width, 610);
            until("the window has this width", || seen.0.width() == width);
            seen.view("day");
            seen.view("new");
            press(seen, 2);
            label(seen).set_text("École et musique");
            seen.view("line");
            look(seen, "colours");
            names_are_whole(seen);
            shoot(seen, &format!("{width}-colours{letters}"));
            seen.act("cancel");
        }
    }
    settings.set_gtk_xft_dpi(usual);
}

fn names_are_whole(seen: &Seen) {
    for button in buttons(seen) {
        let parts = all(button.upcast_ref()).into_iter();
        for name in parts.filter_map(|part| part.downcast::<gtk::Label>().ok()) {
            let wanted = name.layout().pixel_size().0;
            assert!(
                name.width() >= wanted,
                "{} has {} of {wanted}",
                name.label(),
                name.width()
            );
        }
    }
}
