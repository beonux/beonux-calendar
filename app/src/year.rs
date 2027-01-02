// SPDX-License-Identifier: GPL-3.0-or-later
//! Twelve months of a year at a glance: subtle colour dots show the rhythm of the year without clutter.

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;

use beonux_calendar_core::{Calendar, Colour, Day};
use gtk::accessible::Property;
use gtk::prelude::*;

use crate::month::{set_class, title};
use crate::words::{MONTHS, WEEKDAYS, colon, long_date, say, week_begins};

/// What a day of a year shows: the colour of its first event and the titles on it.
struct DayMark {
    colour: Colour,
    titles: Vec<String>,
}

/// The page of a whole year.
pub struct Year {
    /// Everything.
    pub all: gtk::Box,
    months: Vec<YearMonth>,
}

struct YearMonth {
    card: gtk::Box,
    head: gtk::Button,
    days: Vec<gtk::Label>,
    slots: Rc<std::cell::RefCell<[Option<Day>; 42]>>,
    first: Rc<Cell<Day>>,
}

impl Year {
    /// Twelve empty months. `open_month` opens a month, and `open_day` opens one day.
    pub fn new(open_month: impl Fn(Day) + Clone + 'static, open_day: impl Fn(Day) + Clone + 'static) -> Self {
        let grid = gtk::FlowBox::builder()
            .homogeneous(true)
            .min_children_per_line(1)
            .max_children_per_line(4)
            .column_spacing(10)
            .row_spacing(10)
            .selection_mode(gtk::SelectionMode::None)
            .css_classes(["year-grid"])
            .build();
        let months: Vec<_> = (0..12)
            .map(|index| YearMonth::new(index, open_month.clone(), open_day.clone()))
            .collect();
        for month in &months {
            let place = gtk::FlowBoxChild::builder().child(&month.card).focusable(false).build();
            grid.append(&place);
        }
        let scroll = gtk::ScrolledWindow::builder()
            .child(&grid)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .vexpand(true)
            .build();
        let all = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .css_classes(["year"])
            .build();
        all.append(&scroll);
        Self { all, months }
    }

    /// Show the year of `chosen`, with a quiet colour mark on every day that has an event.
    pub fn show(&self, calendar: &Calendar, chosen: Day, today: Day) {
        let year = chosen.date().year;
        let start = Day::new(year, 1, 1).unwrap_or(chosen);
        let end = Day::new(year, 12, 31).unwrap_or(chosen);
        let marks = collect_marks(calendar, start, end);
        for (index, month) in self.months.iter().enumerate() {
            let first = Day::new(year, (index + 1) as u32, 1).unwrap_or(start);
            month.show(first, chosen, today, &marks);
        }
    }
}

fn collect_marks(calendar: &Calendar, start: Day, end: Day) -> HashMap<Day, DayMark> {
    let mut marks: HashMap<Day, DayMark> = HashMap::new();
    for shown in calendar.between(start, end) {
        let (from, to) = shown.when.touches();
        let (from, to) = (from.max(start), to.min(end));
        let mut day = from;
        while day <= to {
            let entry = marks.entry(day).or_insert_with(|| DayMark {
                colour: shown.event.colour,
                titles: Vec::new(),
            });
            if entry.titles.len() < 4 {
                entry.titles.push(title(&shown.event.title));
            }
            if day == to {
                break;
            }
            day = day.plus(1);
        }
    }
    marks
}

impl YearMonth {
    fn new(index: usize, open_month: impl Fn(Day) + 'static, open_day: impl Fn(Day) + 'static) -> Self {
        let name = say(MONTHS[index]);
        let head = gtk::Button::builder()
            .label(&name)
            .css_classes(["year-month-head"])
            .build();
        head.update_property(&[Property::Label(&name)]);
        let first = Rc::new(Cell::new(Day::from_number(0)));
        let month_day = first.clone();
        head.connect_clicked(move |_| open_month(month_day.get()));
        let grid = gtk::Grid::builder()
            .column_homogeneous(true)
            .row_homogeneous(true)
            .column_spacing(2)
            .row_spacing(2)
            .css_classes(["year-days"])
            .build();
        for col in 0..7 {
            let label = weekday_initial(col);
            grid.attach(&label, col as i32, 0, 1, 1);
        }
        let slots = Rc::new(std::cell::RefCell::new([None; 42]));
        let mut days = Vec::with_capacity(42);
        for slot in 0..42_i32 {
            let cell = gtk::Label::builder()
                .css_classes(["year-day"])
                .halign(gtk::Align::Center)
                .valign(gtk::Align::Center)
                .build();
            grid.attach(&cell, slot % 7, slot / 7 + 1, 1, 1);
            days.push(cell);
        }
        bind_day_press(&grid, slots.clone(), open_day);
        let card = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(5)
            .css_classes(["year-month"])
            .build();
        card.append(&head);
        card.append(&grid);
        Self {
            card,
            head,
            days,
            slots,
            first,
        }
    }

    fn show(&self, first: Day, chosen: Day, today: Day, marks: &HashMap<Day, DayMark>) {
        self.first.set(first);
        let month_number = first.date().month;
        let name = format!("{} {}", say(MONTHS[month_number as usize - 1]), first.date().year);
        self.head.update_property(&[Property::Label(&name)]);
        let mut map = self.slots.borrow_mut();
        for (slot, (label, day)) in self.days.iter().zip(first.month_page(week_begins())).enumerate() {
            let in_month = day.date().month == month_number;
            map[slot] = in_month.then_some(day);
            paint_cell(label, in_month.then_some(day), chosen, today, marks);
        }
    }
}

fn weekday_initial(offset: usize) -> gtk::Label {
    let name = say(WEEKDAYS[(week_begins() as usize + offset) % 7]);
    let initial: String = name.chars().take(1).collect();
    gtk::Label::builder()
        .label(initial)
        .tooltip_text(name)
        .css_classes(["quiet", "year-weekday"])
        .build()
}

fn bind_day_press(
    grid: &gtk::Grid,
    slots: Rc<std::cell::RefCell<[Option<Day>; 42]>>,
    open_day: impl Fn(Day) + 'static,
) {
    let press = gtk::GestureClick::new();
    let origin = Rc::new(Cell::new((0.0_f64, 0.0_f64)));
    let press_origin = origin.clone();
    press.connect_pressed(move |_, _, x, y| press_origin.set((x, y)));
    let grid_ref = grid.clone();
    press.connect_released(move |press, _, x, y| {
        let denied = press
            .last_updated_sequence()
            .is_some_and(|s| press.sequence_state(&s) == gtk::EventSequenceState::Denied);
        let (x0, y0) = origin.get();
        if denied || (x - x0).hypot(y - y0) >= 12.0 {
            return;
        }
        if let Some(day) = day_at(&grid_ref, &slots.borrow(), x, y) {
            open_day(day);
        }
    });
    grid.add_controller(press);
}

fn day_at(grid: &gtk::Grid, slots: &[Option<Day>; 42], x: f64, y: f64) -> Option<Day> {
    day_at_point(f64::from(grid.width()), f64::from(grid.height()), slots, x, y)
}

fn day_at_point(wide: f64, high: f64, slots: &[Option<Day>; 42], x: f64, y: f64) -> Option<Day> {
    if wide <= 0.0 || high <= 0.0 {
        return None;
    }
    let col = ((x / wide) * 7.0).floor() as i32;
    let row = ((y / high) * 7.0).floor() as i32 - 1;
    ((0..7).contains(&col) && (0..6).contains(&row)).then(|| slots[(row * 7 + col) as usize])?
}

fn paint_cell(label: &gtk::Label, day: Option<Day>, chosen: Day, today: Day, marks: &HashMap<Day, DayMark>) {
    for colour in Colour::ALL {
        label.remove_css_class(colour.name());
    }
    let Some(day) = day else {
        label.set_label("");
        label.set_tooltip_text(None);
        for class in ["today", "chosen", "busy"] {
            label.remove_css_class(class);
        }
        return;
    };
    label.set_label(&day.date().day.to_string());
    set_class(label, "today", day == today);
    set_class(label, "chosen", day == chosen);
    let mark = marks.get(&day);
    set_class(label, "busy", mark.is_some());
    if let Some(mark) = mark {
        crate::colour::paint(label, mark.colour);
        let tip = format!("{}{}{}", long_date(day, today), colon(), mark.titles.join(", "));
        label.set_tooltip_text(Some(&tip));
    } else {
        label.set_tooltip_text(Some(&long_date(day, today)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day_at_point_maps_grid_cells_and_ignores_header_or_outside() {
        let jan1 = Day::new(2027, 1, 1).unwrap();
        let mut slots = [None; 42];
        slots[4] = Some(jan1);
        assert_eq!(day_at_point(0.0, 140.0, &slots, 10.0, 30.0), None);
        assert_eq!(day_at_point(140.0, 0.0, &slots, 10.0, 30.0), None);
        // Header row (y in 0..20) has no day.
        assert_eq!(day_at_point(140.0, 140.0, &slots, 90.0, 10.0), None);
        // Row 0, col 4 hits jan1; col 0 is empty slot.
        assert_eq!(day_at_point(140.0, 140.0, &slots, 90.0, 30.0), Some(jan1));
        assert_eq!(day_at_point(140.0, 140.0, &slots, 10.0, 30.0), None);
        // Outside grid returns None.
        assert_eq!(day_at_point(140.0, 140.0, &slots, -1.0, 30.0), None);
        assert_eq!(day_at_point(140.0, 140.0, &slots, 150.0, 30.0), None);
    }

    #[test]
    fn collect_marks_caps_tooltip_titles_at_four() {
        let day = Day::new(2027, 1, 4).unwrap();
        let mut cal = Calendar::default();
        for i in 0..5 {
            cal.put(beonux_calendar_core::Event::new(
                &format!("e{i}"),
                &format!("Item {i}"),
                beonux_calendar_core::When::days(day, day),
            ));
        }
        let marks = collect_marks(&cal, day, day);
        assert_eq!(marks[&day].titles.len(), 4);
    }
}
