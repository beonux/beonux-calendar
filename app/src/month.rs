// SPDX-License-Identifier: GPL-3.0-or-later
//! Six weeks that show a month. A day that is pressed is chosen, and pressed twice it gets a new event.

use std::cell::Cell;

use beonux_calendar_core::{Calendar, Day, Shown, When};
use gtk::accessible::Property;
use gtk::prelude::*;

use crate::words::{WEEKDAYS, clock, long_date, say, week_begins};

/// The height of the number of a day with the space around it, and of one line for an event.
const HEAD: i32 = 24;
const LINE: i32 = 17;

/// The page of a month.
#[derive(Debug)]
pub struct Month {
    /// Everything.
    pub all: gtk::Box,
    grid: gtk::Grid,
    cells: Vec<Cell_>,
    /// The height of all weeks together.
    high: Cell<i32>,
    is_small: bool,
}

/// The place of one day.
#[derive(Debug)]
struct Cell_ {
    button: gtk::Button,
    number: gtk::Label,
    list: gtk::Box,
    day: Cell<Day>,
}

impl Month {
    /// An empty page. `choose` hears which day is pressed, and `add` which one twice.
    pub fn new(
        is_small: bool,
        choose: impl Fn(Day) + Clone + 'static,
        add: Option<impl Fn(Day) + Clone + 'static>,
    ) -> std::rc::Rc<Self> {
        let grid = gtk::Grid::builder()
            .row_homogeneous(true)
            .column_homogeneous(true)
            .hexpand(true)
            .vexpand(!is_small)
            .css_classes(["month"])
            .build();
        let all = gtk::Box::new(gtk::Orientation::Vertical, 0);
        set_class(&all, "small", is_small);
        all.append(&names());
        all.append(&grid);
        let cells = (0..42).map(|_| Cell_::new()).collect();
        let page = std::rc::Rc::new(Self {
            all,
            grid,
            cells,
            high: Cell::new(0),
            is_small,
        });
        for (at, cell) in page.cells.iter().enumerate() {
            page.grid.attach(&cell.button, at as i32 % 7, at as i32 / 7, 1, 1);
            bind_cell(&page, cell, at, choose.clone(), add.clone());
        }
        page
    }

    /// Look again how high the page is. The answer says whether that is another height.
    pub fn measure(&self) -> bool {
        let high = self.grid.height();
        self.high.replace(high) != high
    }

    /// A week that belongs to the next month only would take room from the others. A small page keeps its height.
    fn weeks(&self, sixth: Day, month: Day) -> i32 {
        let has_six = self.is_small || sixth.month_start() == month;
        for cell in &self.cells[35..] {
            cell.button.set_visible(has_six);
        }
        if has_six { 6 } else { 5 }
    }

    /// Show the month of this day.
    pub fn show(&self, calendar: &Calendar, chosen: Day, today: Day) {
        let days = chosen.month_page(week_begins());
        let events = calendar.between(days[0], days[41]);
        let weeks = self.weeks(days[35], chosen.month_start());
        let fits = ((self.high.get() / weeks - HEAD - 4) / LINE).max(0) as usize;
        for (cell, &day) in self.cells.iter().zip(&days) {
            let on: Vec<_> = events.iter().filter(|shown| touches(shown, day)).copied().collect();
            cell.show(day, &on, fits);
            let other_month = day.month_start() != chosen.month_start();
            for (class, holds) in [
                ("other", other_month),
                ("today", day == today),
                ("chosen", day == chosen),
            ] {
                set_class(&cell.button, class, holds);
            }
            let about = say(&format!("{} events", on.len()));
            cell.button
                .update_property(&[Property::Label(&format!("{}, {about}", long_date(day, today)))]);
        }
    }

    /// Go to the chosen day with the keys.
    pub fn focus(&self, day: Day) {
        self.cells.iter().filter(|cell| cell.day.get() == day).for_each(|cell| {
            cell.button.grab_focus();
        });
    }
}

/// Wire single-click and optional double-click handlers for one cell.
fn bind_cell(
    page: &std::rc::Rc<Month>,
    cell: &Cell_,
    at: usize,
    choose: impl Fn(Day) + 'static,
    add: Option<impl Fn(Day) + 'static>,
) {
    let weak = std::rc::Rc::downgrade(page);
    cell.button.connect_clicked(move |_| {
        weak.upgrade().iter().for_each(|page| choose(page.cells[at].day.get()));
    });
    if let Some(add) = add {
        let weak = std::rc::Rc::downgrade(page);
        twice(&cell.button, move || {
            weak.upgrade().iter().for_each(|page| add(page.cells[at].day.get()));
        });
    }
}

/// Hear when this button is pressed twice.
fn twice(button: &gtk::Button, hears: impl Fn() + 'static) {
    let press = gtk::GestureClick::new();
    press.connect_pressed(move |_, count, _, _| {
        if count == 2 {
            hears();
        }
    });
    press.set_propagation_phase(gtk::PropagationPhase::Capture);
    button.add_controller(press);
}

/// Whether an event is on this day.
pub fn touches(shown: &Shown<'_>, day: Day) -> bool {
    let (first, last) = shown.when.touches();
    (first..=last).contains(&day)
}

/// Give a part of the window this class, or take it away.
pub fn set_class(widget: &impl IsA<gtk::Widget>, class: &str, holds: bool) {
    if holds {
        widget.add_css_class(class);
    } else {
        widget.remove_css_class(class);
    }
}

/// Take everything out of a box.
pub fn empty(list: &gtk::Box) {
    while let Some(child) = list.first_child() {
        list.remove(&child);
    }
}

/// The names of the days, with three letters.
fn names() -> gtk::Box {
    let line = gtk::Box::builder().homogeneous(true).css_classes(["names"]).build();
    for day in 0..7 {
        let name = say(WEEKDAYS[(week_begins() as usize + day) % 7]);
        let short: String = name.chars().take(3).collect();
        line.append(
            &gtk::Label::builder()
                .label(short)
                .tooltip_text(name)
                .css_classes(["quiet"])
                .build(),
        );
    }
    line
}

/// One event as a line of a day.
pub fn line(shown: &Shown<'_>, on: Day) -> gtk::Label {
    let title = title(&shown.event.title);
    let text = match shown.when {
        When::Times(from, _) if from.day == on => format!("{} {title}", clock(from.minute)),
        _ => title,
    };
    let line = gtk::Label::builder()
        .label(text)
        .xalign(0.0)
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .build();
    line.add_css_class("event");
    crate::colour::paint(&line, shown.event.colour);
    set_class(&line, "whole", matches!(shown.when, When::Days(..)));
    line
}

/// The title of an event. One without a title is still seen.
pub fn title(title: &str) -> String {
    if title.trim().is_empty() {
        say("Event without a title")
    } else {
        title.lines().next().unwrap_or_default().to_owned()
    }
}

impl Cell_ {
    fn new() -> Self {
        let number = gtk::Label::builder()
            .css_classes(["number"])
            .halign(gtk::Align::Start)
            .build();
        let list = gtk::Box::new(gtk::Orientation::Vertical, 1);
        let both = gtk::Box::new(gtk::Orientation::Vertical, 2);
        both.append(&number);
        both.append(&list);
        Self {
            button: gtk::Button::builder().child(&both).css_classes(["day"]).build(),
            number,
            list,
            day: Cell::new(Day::from_number(0)),
        }
    }

    fn show(&self, day: Day, events: &[Shown<'_>], fits: usize) {
        self.day.set(day);
        self.number.set_label(&day.date().day.to_string());
        empty(&self.list);
        // The last line says how many more there are.
        let shown = if events.len() > fits {
            fits.saturating_sub(1)
        } else {
            events.len()
        };
        events[..shown]
            .iter()
            .for_each(|event| self.list.append(&line(event, day)));
        if events.len() > shown && fits > 0 {
            let more = say(&format!("{} more", events.len() - shown));
            self.list.append(
                &gtk::Label::builder()
                    .label(more)
                    .xalign(0.0)
                    .css_classes(["quiet"])
                    .build(),
            );
        }
        set_class(&self.button, "busy", fits == 0 && !events.is_empty());
    }
}
