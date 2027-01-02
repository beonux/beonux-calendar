// SPDX-License-Identifier: GPL-3.0-or-later
//! The bar above the page: app menu, full date jumper, quick add, view switcher, navigation, and search.

use beonux_look::button::round;
use beonux_look::menu::Line;
use gtk::accessible::Property;
use gtk::prelude::*;

use crate::app_menu::{self, AppInfo};

use crate::words::say;

/// The upper edge of the window.
#[derive(Debug)]
pub struct Bar {
    /// All of it.
    pub all: gtk::Box,
    rows: [gtk::Box; 2],
    title: gtk::Label,
    date_button: gtk::MenuButton,
    segmented: gtk::Box,
    view_menu: gtk::MenuButton,
    view_label: gtk::Label,
    search: gtk::Button,
}

/// The room at both sides of the bar, and in the narrowest window, as the style sheet has it.
const EDGES: (i32, i32) = (26, 10);
/// The room between two parts of a row.
const BETWEEN: i32 = 8;

/// The four views, in order of temporal scope.
const VIEW_ITEMS: [(&str, &str); 4] = [
    ("Day", "win.day"),
    ("Week", "win.week"),
    ("Month", "win.month"),
    ("Year", "win.year"),
];

/// The bar above the page.
pub fn bar(title: &gtk::Label, calendar_popover: &gtk::Popover) -> Bar {
    let bar = gtk::Box::builder().css_classes(["bar"]).spacing(BETWEEN).build();
    let first = gtk::Box::new(gtk::Orientation::Horizontal, 5);
    let second = gtk::Box::new(gtk::Orientation::Horizontal, 5);
    first.set_hexpand(true);
    first.append(&menu());
    let date_button = date_anchor(title, calendar_popover);
    first.append(&date_button);
    let add = round("list-add-symbolic", &say("New Event"));
    add.add_css_class("add-event");
    add.set_action_name(Some("win.new"));
    first.append(&add);
    let segmented = segmented_views();
    let (view_menu, view_label) = compact_views();
    let steps = navigation();
    second.append(&segmented);
    second.append(&view_menu);
    second.append(&steps);
    let search = round("search-symbolic", &say("Search"));
    search.set_action_name(Some("win.search"));
    second.append(&search);
    bar.append(&first);
    bar.append(&second);
    Bar {
        all: bar,
        rows: [first, second],
        title: title.clone(),
        date_button,
        segmented,
        view_menu,
        view_label,
        search,
    }
}

fn date_anchor(title: &gtk::Label, popover: &gtk::Popover) -> gtk::MenuButton {
    title.set_wrap(false);
    title.set_ellipsize(gtk::pango::EllipsizeMode::None);
    let arrow = gtk::Image::builder()
        .icon_name("pan-down-symbolic")
        .pixel_size(14)
        .css_classes(["quiet"])
        .build();
    let content = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(5)
        .valign(gtk::Align::Center)
        .build();
    content.append(title);
    content.append(&arrow);
    let button = gtk::MenuButton::builder()
        .child(&content)
        .popover(popover)
        .css_classes(["date-anchor"])
        .valign(gtk::Align::Center)
        .build();
    button.set_tooltip_text(Some(&say("Choose a date")));
    button.update_property(&[Property::Label(&say("Choose a date"))]);
    button
}

fn segmented_views() -> gtk::Box {
    let group = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(2)
        .css_classes(["segmented"])
        .valign(gtk::Align::Center)
        .build();
    for (name, action) in VIEW_ITEMS {
        let label = say(name);
        let button = gtk::ToggleButton::builder()
            .label(&label)
            .action_name(action)
            .css_classes(["segment"])
            .build();
        button.update_property(&[Property::Label(&label)]);
        group.append(&button);
    }
    group
}

fn compact_views() -> (gtk::MenuButton, gtk::Label) {
    let list = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(2)
        .build();
    let popover = gtk::Popover::builder()
        .child(&list)
        .has_arrow(false)
        .css_classes(["lines"])
        .build();
    for (name, action) in VIEW_ITEMS {
        let label = say(name);
        let item = gtk::ToggleButton::builder()
            .label(&label)
            .action_name(action)
            .css_classes(["view-item"])
            .build();
        let pop = popover.downgrade();
        item.connect_clicked(move |_| {
            if let Some(pop) = pop.upgrade() {
                pop.popdown();
            }
        });
        list.append(&item);
    }
    let view_label = gtk::Label::new(Some(&say("Day")));
    let arrow = gtk::Image::builder()
        .icon_name("pan-down-symbolic")
        .pixel_size(14)
        .build();
    let inner = gtk::Box::new(gtk::Orientation::Horizontal, 5);
    inner.append(&view_label);
    inner.append(&arrow);
    let button = gtk::MenuButton::builder()
        .child(&inner)
        .popover(&popover)
        .css_classes(["view-picker"])
        .valign(gtk::Align::Center)
        .visible(false)
        .build();
    button.set_tooltip_text(Some(&say("View")));
    button.update_property(&[Property::Label(&say("View"))]);
    (button, view_label)
}

fn navigation() -> gtk::Box {
    let steps = gtk::Box::new(gtk::Orientation::Horizontal, 3);
    let press = |button: &gtk::Button, action: &str| {
        button.set_action_name(Some(action));
        steps.append(button);
    };
    press(&round("go-previous-symbolic", &say("Back")), "win.back");
    let today = gtk::Button::builder()
        .label(say("Today"))
        .css_classes(["plain"])
        .valign(gtk::Align::Center)
        .build();
    press(&today, "win.today");
    press(&round("go-next-symbolic", &say("Forward")), "win.on");
    steps
}

impl Bar {
    /// Update the compact view label to match the active page.
    pub fn set_view_name(&self, name: &str) {
        self.view_label.set_label(&say(name));
    }

    /// Close the mini-month date jumper popover if open.
    pub fn popdown_date(&self) {
        self.date_button.popdown();
    }

    /// Adapt between full segmented pills on wide screens, compact view menu on medium screens, and two rows on phones.
    pub fn fit(&self, width: i32) {
        let ellipsize = if width < super::SLIM {
            gtk::pango::EllipsizeMode::End
        } else {
            gtk::pango::EllipsizeMode::None
        };
        if self.title.ellipsize() != ellipsize {
            self.title.set_ellipsize(ellipsize);
        }
        let base_need = row_width(&self.rows[0], &[])
            + row_width(
                &self.rows[1],
                &[self.segmented.upcast_ref(), self.view_menu.upcast_ref()],
            );
        let wide_fits = base_need + measure_width(&self.segmented) + 5 + BETWEEN + EDGES.0 <= width;
        if self.segmented.get_visible() != wide_fits {
            self.segmented.set_visible(wide_fits);
        }
        if self.view_menu.get_visible() != !wide_fits {
            self.view_menu.set_visible(!wide_fits);
        }
        let is_narrow = !wide_fits && base_need + measure_width(&self.view_menu) + 5 + BETWEEN + EDGES.0 > width;
        self.place_rows(is_narrow, width);
    }

    fn place_rows(&self, is_narrow: bool, width: i32) {
        let side = if is_narrow {
            gtk::Orientation::Vertical
        } else {
            gtk::Orientation::Horizontal
        };
        if self.all.orientation() != side {
            self.all.set_orientation(side);
            self.rows[usize::from(is_narrow)].remove(&self.search);
            self.rows[usize::from(!is_narrow)].append(&self.search);
        }
        let second = &self.rows[1];
        let want = if row_width(second, &[]) + EDGES.1 + 10 > width {
            gtk::Orientation::Vertical
        } else {
            gtk::Orientation::Horizontal
        };
        if second.orientation() != want {
            second.set_orientation(want);
        }
    }
}

/// Build the mini-month jumper popover attached to the full date in the top bar.
pub fn date_popover(small: &gtk::Box, step: impl Fn(i64) + Clone + 'static) -> (gtk::Popover, gtk::Label) {
    let head = gtk::Label::builder()
        .hexpand(true)
        .css_classes(["heading"])
        .accessible_role(gtk::AccessibleRole::Heading)
        .build();
    let back = round("go-previous-symbolic", &say("Month before"));
    let next = round("go-next-symbolic", &say("Next month"));
    for (button, delta) in [(&back, -1_i64), (&next, 1_i64)] {
        let step = step.clone();
        button.connect_clicked(move |_| step(delta));
    }
    let top = gtk::Box::new(gtk::Orientation::Horizontal, 5);
    top.append(&back);
    top.append(&head);
    top.append(&next);
    let inner = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(5)
        .css_classes(["date-popover"])
        .build();
    inner.append(&top);
    inner.append(small);
    let popover = gtk::Popover::builder()
        .child(&inner)
        .has_arrow(false)
        .css_classes(["lines"])
        .build();
    (popover, head)
}

/// Measure natural width without ever unmapping a widget that is already visible.
fn measure_width(widget: &impl IsA<gtk::Widget>) -> i32 {
    if widget.get_visible() {
        return widget.measure(gtk::Orientation::Horizontal, -1).1;
    }
    widget.set_visible(true);
    let width = widget.measure(gtk::Orientation::Horizontal, -1).1;
    widget.set_visible(false);
    width
}

fn row_width(row: &gtk::Box, skip: &[&gtk::Widget]) -> i32 {
    let parts = std::iter::successors(row.first_child(), WidgetExt::next_sibling);
    let visible = parts.filter(|part| part.is_visible() && !skip.contains(&part));
    visible
        .map(|part| part.measure(gtk::Orientation::Horizontal, -1).1 + 5)
        .sum()
}

pub(super) fn about_words() -> (String, String, String, String, String, String) {
    (
        say("Calendar"),
        say("Your days, events, and plans in one file on this computer."),
        say("Calendar User Guide"),
        say("About Calendar"),
        say("Quit Calendar"),
        say("Close"),
    )
}

fn menu() -> gtk::MenuButton {
    let (new, undo, back, hours, open, copy) = (
        say("New Event"),
        say("Undo"),
        say("Undo Last Plan"),
        say("Planning Hours"),
        say("Open a Calendar File"),
        say("Save a Copy"),
    );
    let line = |symbol, name, keys, action| Line {
        symbol,
        name,
        keys,
        action,
    };
    let (title, summary, guide, about, quit, close) = about_words();
    let info = AppInfo {
        title: &title,
        summary: &summary,
        guide_label: &guide,
        about_label: &about,
        quit_label: &quit,
        close_label: &close,
    };
    app_menu::build(
        &say("App menu"),
        &[
            line("list-add-symbolic", &new, "Ctrl N", "win.new"),
            line("edit-undo-symbolic", &undo, "Ctrl Z", "win.undo"),
            line("edit-undo-symbolic", &back, "", "win.plan-back"),
            line("preferences-system-time-symbolic", &hours, "", "win.planning"),
            line("document-open-symbolic", &open, "Ctrl O", "win.open"),
            line("document-save-as-symbolic", &copy, "", "win.copy"),
        ],
        &info,
    )
}
