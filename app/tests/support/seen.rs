// SPDX-License-Identifier: GPL-3.0-or-later
//! What the tries of the window share: how to find a part of it, press it and wait.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use gtk::glib;
use gtk::prelude::*;

pub fn kept() -> PathBuf {
    glib::user_data_dir().join("beonux-calendar/calendar.ics")
}

/// Let GTK work until this holds.
pub fn until(what: &str, holds: impl Fn() -> bool) {
    let end = Instant::now() + Duration::from_secs(20);
    while !holds() {
        assert!(Instant::now() < end, "still not: {what}");
        glib::MainContext::default().iteration(false);
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// Everything in a widget that is seen.
pub fn all(inside: &gtk::Widget) -> Vec<gtk::Widget> {
    let mut found = vec![inside.clone()];
    let mut child = inside.first_child();
    while let Some(widget) = child {
        if widget.is_child_visible() && widget.is_visible() {
            found.extend(all(&widget));
        }
        child = widget.next_sibling();
    }
    found
}

/// The lines of a list, however deep they are.
pub fn lines(inside: &gtk::Widget) -> Vec<gtk::ToggleButton> {
    let children = std::iter::successors(inside.first_child(), gtk::Widget::next_sibling);
    children
        .flat_map(|child| {
            child
                .clone()
                .downcast()
                .map_or_else(|_| lines(&child), |line| vec![line])
        })
        .collect()
}

/// The window as a person sees it.
pub struct Seen(pub gtk::Window);

impl Seen {
    pub fn parts<T: IsA<gtk::Widget>>(&self) -> Vec<T> {
        let parts = all(self.0.upcast_ref()).into_iter();
        parts.filter_map(|part| part.downcast().ok()).collect()
    }

    pub fn of_class<T: IsA<gtk::Widget>>(&self, class: &str) -> Vec<T> {
        let mut parts = self.parts::<T>();
        parts.retain(|part| part.has_css_class(class));
        parts
    }

    pub fn text(&self, class: &str) -> String {
        self.of_class::<gtk::Label>(class)[0].label().into()
    }

    /// A screen reader can jump from heading to heading.
    pub fn assert_that_headings_are_told(&self) {
        let headings = self.of_class::<gtk::Label>("heading");
        assert!(
            headings
                .iter()
                .all(|label| label.accessible_role() == gtk::AccessibleRole::Heading)
        );
    }

    /// What the words of all labels with this class are.
    pub fn texts(&self, class: &str) -> Vec<String> {
        self.of_class::<gtk::Label>(class)
            .iter()
            .map(|label| label.label().into())
            .collect()
    }

    pub fn act(&self, name: &str) {
        WidgetExt::activate_action(&self.0, &format!("win.{name}"), None).unwrap();
    }

    /// The piece of a week for the event with this title.
    pub fn piece(&self, title: &str) -> gtk::Button {
        let mut pieces = self.of_class::<gtk::Button>("piece").into_iter();
        let named = |piece: &gtk::Button| piece.tooltip_text().is_some_and(|text| text.starts_with(title));
        pieces.find(named).unwrap()
    }

    /// Where it lies in its day.
    pub fn place(&self, title: &str) -> gtk::graphene::Rect {
        let piece = self.piece(title);
        piece.compute_bounds(&piece.parent().unwrap()).unwrap()
    }

    pub fn press(&self, name: &str) {
        let mut buttons = self.parts::<gtk::Button>().into_iter();
        let named = |button: &gtk::Button| {
            button.label().is_some_and(|text| text == name) || button.tooltip_text().is_some_and(|text| text == name)
        };
        buttons
            .find(named)
            .unwrap_or_else(|| panic!("no button {name}"))
            .emit_clicked();
    }

    /// The field with this name: a day, a title or a time.
    pub fn entry(&self, name: &str) -> gtk::Entry {
        let mut entries = self.parts::<gtk::Entry>().into_iter();
        let named = |entry: &gtk::Entry| {
            entry.placeholder_text().is_some_and(|text| text == name)
                || entry.tooltip_text().is_some_and(|text| text == name)
        };
        entries.find(named).unwrap_or_else(|| panic!("no field {name}"))
    }

    pub fn day(&self, name: &str) -> gtk::MenuButton {
        let mut days = self.parts::<gtk::MenuButton>().into_iter();
        days.find(|day| day.tooltip_text().is_some_and(|text| text == name))
            .unwrap()
    }

    pub fn write(&self, name: &str, text: &str) {
        let entry = self.entry(name);
        entry.set_text(text);
        entry.emit_activate();
    }

    /// The chosen line of the list for the rhythm, and how many there are. A person can choose another one.
    pub fn repeats(&self, press: Option<usize>) -> (usize, usize) {
        let choices = self.of_class::<gtk::MenuButton>("choice").into_iter();
        let lists = choices.filter_map(|button| Some(lines(&button.popover()?.child()?)));
        let lines = lists
            .into_iter()
            .find(|lines| !lines.is_empty())
            .expect("a list with lines");
        press.iter().for_each(|&at| lines[at].emit_clicked());
        let chosen = lines.iter().position(gtk::ToggleButton::is_active).unwrap();
        (chosen, lines.len())
    }

    /// A new event with this title that begins at nine.
    pub fn add(&self, title: &str, repeat: usize) {
        self.act("new");
        self.entry("Beginning").set_text("9");
        self.entry("Beginning").emit_activate();
        if repeat > 0 {
            self.more();
            self.repeats(Some(repeat));
        }
        self.entry("What is it?").set_text(title);
        self.press("Done");
    }

    /// Expand the "More options" disclosure inside the event inspector if it is closed.
    pub fn more(&self) {
        let toggle = self.of_class::<gtk::ToggleButton>("more-toggle").remove(0);
        if !toggle.is_active() {
            toggle.set_active(true);
            // A busy computer takes longer for it.
            until("more options are open", || {
                let rooms = self.parts::<gtk::Revealer>();
                !rooms.is_empty() && rooms.iter().all(gtk::Revealer::is_child_revealed)
            });
        }
    }

    /// Open an event on the current day or week hours by its title.
    pub fn open_event(&self, title: &str) {
        self.piece(title).emit_clicked();
    }

    /// The rows of the chosen day: title, and when it is.
    pub fn rows(&self) -> Vec<String> {
        let rows = self.of_class::<gtk::Button>("row");
        let text = |row: &gtk::Button| {
            let parts = all(row.upcast_ref())
                .into_iter()
                .filter_map(|part| part.downcast::<gtk::Label>().ok());
            parts
                .map(|label| label.label().to_string())
                .collect::<Vec<_>>()
                .join(" | ")
        };
        rows.iter().map(text).collect()
    }

    /// The number in the place of a day.
    pub fn number(day: &gtk::Button) -> String {
        let mut labels = all(day.upcast_ref()).into_iter();
        let number = labels.find(|part| part.has_css_class("number")).unwrap();
        number.downcast::<gtk::Label>().unwrap().label().into()
    }

    pub fn note(&self) -> String {
        let note = &self.of_class::<gtk::Box>("note")[0];
        note.first_child().and_downcast::<gtk::Label>().unwrap().label().into()
    }

    /// What stands in the days of the month.
    pub fn in_month(&self) -> Vec<String> {
        self.act("month");
        self.sizes();
        let texts = self.texts("event");
        self.act("day");
        texts
    }

    /// How many days of the month show an event with this title.
    pub fn days_with(&self, title: &str) -> usize {
        self.in_month().iter().filter(|text| text.ends_with(title)).count()
    }

    /// Go to this page of the three, and wait until each part has its place.
    pub fn view(&self, name: &str) {
        self.act(name);
        let end = Instant::now() + Duration::from_millis(100);
        until("the parts have their places", || Instant::now() > end);
    }

    fn sizes(&self) {
        until("the days know how many events fit", || {
            self.of_class::<gtk::Button>("day").iter().all(|day| day.height() > 44)
        });
        // One more turn, in which the number of events is counted.
        let end = Instant::now() + Duration::from_millis(100);
        until("the page is drawn again", || Instant::now() > end);
    }
}
