// SPDX-License-Identifier: GPL-3.0-or-later
//! Helper widgets and rhythm conversions shared by the event inspector.

use beonux_calendar_core::{Day, End, Event, Every, Repeat};
use beonux_look::button::wrap;
use beonux_look::choice::Choice;
use beonux_look::{field, row};
use gtk::accessible::Property;
use gtk::prelude::*;

use crate::words::say;

/// How an event can come back. The last one is shown only for an event that comes back in another way.
pub const REPEATS: [&str; 8] = [
    "Never",
    "Every day",
    "Every week",
    "Every two weeks",
    "Every month on this date",
    "Every month on this weekday",
    "Every year",
    "As it is now",
];
/// The index for a rhythm that the list does not name.
pub const AS_NOW: usize = 7;

/// The `Event | Task` mode switcher at the top of the inspector.
pub fn mode_switch() -> (gtk::Box, gtk::ToggleButton, gtk::ToggleButton) {
    let event = gtk::ToggleButton::builder()
        .label(say("Event"))
        .active(true)
        .css_classes(["segment"])
        .build();
    let task = gtk::ToggleButton::builder()
        .label(say("Task"))
        .group(&event)
        .css_classes(["segment"])
        .build();
    let row = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .homogeneous(true)
        .spacing(2)
        .css_classes(["segmented", "mode-switch"])
        .build();
    row.append(&event);
    row.append(&task);
    (row, event, task)
}

/// A left-aligned quiet label.
pub fn quiet_label(text: &str) -> gtk::Label {
    gtk::Label::builder()
        .label(text)
        .xalign(0.0)
        .css_classes(["quiet"])
        .build()
}

/// An expanding single-line text entry.
pub fn wide_entry(name: &str) -> gtk::Entry {
    let entry = field::field(name, name);
    entry.set_hexpand(true);
    entry
}

/// The quiet live-parsing hint below the title.
pub fn quiet_hint() -> gtk::Label {
    gtk::Label::builder()
        .xalign(0.0)
        .wrap(true)
        .css_classes(["quiet", "nlp-hint"])
        .visible(false)
        .build()
}

/// The multi-line notes editor.
pub fn notes_view() -> gtk::TextView {
    gtk::TextView::builder()
        .wrap_mode(gtk::WrapMode::WordChar)
        .accepts_tab(false)
        .css_classes(["notes"])
        .build()
}

/// An action button with wrapping text.
pub fn action(name: &str, action: &str, class: &str) -> gtk::Button {
    let button = gtk::Button::builder()
        .label(name)
        .action_name(action)
        .css_classes([class])
        .build();
    wrap(&button);
    button
}

/// The list for how an event comes back.
pub fn rhythms(chosen: usize, heard: impl Fn(usize) + 'static) -> Choice {
    let names = REPEATS[..AS_NOW.max(chosen + 1)].iter().map(|name| say(name));
    Choice::new(&say("Repeat"), &names.collect::<Vec<_>>(), chosen, heard)
}

/// The line of the list for how an event comes back, and its last day.
pub fn choice(event: &Event) -> (usize, Option<Day>) {
    let Some(repeat) = event.repeat else { return (0, None) };
    let first = event.when.touches().0;
    let last = match repeat.end {
        End::With(day) => Some(day),
        _ => None,
    };
    let known = (1..AS_NOW).find(|&choice| self::repeat(choice, first, last) == Some(repeat));
    known.map_or((AS_NOW, None), |choice| (choice, last))
}

/// How an event comes back that begins on this day, by its line in the list.
pub fn repeat(choice: usize, first: Day, last: Option<Day>) -> Option<Repeat> {
    let week = Every::Week(1 << first.weekday());
    let is_fifth = first.date().day > 28;
    let (every, step) = match choice {
        1 => (Every::Day, 1),
        2 => (week, 1),
        3 => (week, 2),
        4 => (Every::Month, 1),
        5 if is_fifth => (Every::LastPlace, 1),
        5 => (Every::Place, 1),
        6 => (Every::Year, 1),
        _ => return None,
    };
    let end = last.map_or(End::Never, End::With);
    Some(Repeat { every, step, end })
}

/// Remove top-level `COLOR` lines when a person chooses another colour. Parts such as alarms keep theirs.
pub fn drop_colours(lines: &mut Vec<String>) {
    let mut inside = 0_usize;
    lines.retain(|line| {
        let name = line.split([':', ';']).next().unwrap_or_default();
        inside += usize::from(name.eq_ignore_ascii_case("BEGIN"));
        let is_kept = inside > 0 || !name.eq_ignore_ascii_case("COLOR");
        inside = inside.saturating_sub(usize::from(name.eq_ignore_ascii_case("END")));
        is_kept
    });
}

/// A name with a switch at its right.
pub fn switch(name: &str, switch: &gtk::Switch) -> gtk::Box {
    switch.update_property(&[Property::Label(name)]);
    let line = row::line(name, switch);
    let word = line.first_child().and_downcast::<gtk::Label>();
    word.iter().for_each(|word| word.set_wrap(true));
    line
}

#[cfg(test)]
mod tests {
    use beonux_calendar_core::When;

    use super::*;

    #[test]
    fn a_choice_in_the_list_is_found_again() {
        for date in [1, 8, 15, 28, 29, 31] {
            let first = Day::new(2026, 12, date).unwrap();
            let mut event = Event::new("a", "", When::days(first, first));
            assert_eq!(choice(&event), (0, None));
            for last in [None, Some(first.plus(90))] {
                for line in 1..AS_NOW {
                    event.repeat = repeat(line, first, last);
                    assert_eq!(choice(&event), (line, last), "{date}");
                    assert_eq!(event.between(first, first).len(), 1, "it begins with its first day");
                }
            }
            event.repeat = Some(Repeat {
                every: Every::Day,
                step: 3,
                end: End::Never,
            });
            assert_eq!(choice(&event), (AS_NOW, None));
        }
        assert_eq!(repeat(AS_NOW, Day::from_number(0), None), None);
    }

    #[test]
    fn choosing_a_colour_drops_only_top_level_colours() {
        let mut lines: Vec<String> = [
            "COLOR:turquoise",
            "color;X-A=1:plum",
            "BEGIN:VALARM",
            "COLOR:gold",
            "END:VALARM",
            "X-THING:kept",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect();
        drop_colours(&mut lines);
        assert_eq!(lines, ["BEGIN:VALARM", "COLOR:gold", "END:VALARM", "X-THING:kept"]);
    }
}
