// SPDX-License-Identifier: GPL-3.0-or-later
//! What a plan proposes, at the foot of the window: one sentence, the reasons for it, and a yes or a no. Nothing has
//! moved while it is there.

use beonux_calendar_core::{Calendar, Day, Event, Move, Plan, When, Why};
use beonux_look::button::wrap;
use gtk::prelude::*;

use crate::ask::moment;
use crate::month::{empty, title};
use crate::words::{begin, colon, say};

/// The card.
pub struct Offer {
    /// Everything.
    pub all: gtk::Box,
    text: gtk::Label,
    /// The reasons, and other times.
    more: gtk::Box,
    why: gtk::ToggleButton,
    no: gtk::Button,
    yes: gtk::Button,
}

impl Offer {
    /// A card that is not seen yet.
    pub fn new() -> Self {
        let text = gtk::Label::builder()
            .xalign(0.0)
            .wrap(true)
            .hexpand(true)
            .css_classes(["heading"])
            .accessible_role(gtk::AccessibleRole::Heading)
            .build();
        let column = |space| gtk::Box::new(gtk::Orientation::Vertical, space);
        let more = column(5);
        let room = gtk::Revealer::builder().child(&more).build();
        let why = gtk::ToggleButton::builder()
            .label(say("Why?"))
            .css_classes(["plain"])
            .build();
        why.bind_property("active", &room, "reveal-child").build();
        let press = |name: &str, action: &str, class: &str| {
            let button = gtk::Button::builder().label(name).action_name(action);
            button.css_classes([class]).build()
        };
        let no = press(&say("Not Now"), "win.not-now", "plain");
        let yes = press(&say("Accept"), "win.accept", "main");
        let buttons = beside();
        for button in [why.upcast_ref::<gtk::Button>(), &no, &yes] {
            add(&buttons, button);
        }
        let all = column(8);
        all.add_css_class("offer");
        all.set_visible(false);
        for part in [
            text.upcast_ref::<gtk::Widget>(),
            room.upcast_ref(),
            buttons.upcast_ref(),
        ] {
            all.append(part);
        }
        Self {
            all,
            text,
            more,
            why,
            no,
            yes,
        }
    }

    /// Show this plan. `others` are the other times of a plan that moves one thing.
    pub fn show(&self, calendar: &Calendar, new: &[Event], plan: &Plan, others: &[When], today: Day) {
        let text = sentence(calendar, new, plan, today);
        let is_new = self.text.label() != text || !self.all.is_visible();
        self.text.set_label(&text);
        empty(&self.more);
        for one in &plan.moves {
            let is_chosen = others.iter().any(|other| begin(*other) < begin(one.to));
            self.more.append(&line(&reason(calendar, new, one, is_chosen, today)));
        }
        if !others.is_empty() {
            self.more.append(&line(&say("Other times:")));
            let times = beside();
            for (at, when) in others.iter().enumerate() {
                let other = gtk::Button::builder().label(moment(*when, today));
                let other = other.action_name("win.other").action_target(&(at as i32).to_variant());
                add(&times, &other.css_classes(["plain"]).build());
            }
            self.more.append(&times);
        }
        let can_move = !plan.moves.is_empty();
        self.why.set_visible(can_move);
        self.yes.set_visible(can_move);
        let no = if can_move { say("Not Now") } else { say("Close") };
        self.no.set_label(&no);
        self.all.set_visible(true);
        if is_new {
            self.text.announce(&text, gtk::AccessibleAnnouncementPriority::Medium);
        }
    }

    /// Ready for a yes with one key.
    pub fn focus(&self) {
        let button = if self.yes.get_visible() { &self.yes } else { &self.no };
        button.grab_focus();
    }

    /// Take it away.
    pub fn hide(&self) {
        self.why.set_active(false);
        self.all.set_visible(false);
    }
}

/// Up to three buttons beside each other. In a narrow window they go below each other.
fn beside() -> gtk::FlowBox {
    gtk::FlowBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .homogeneous(true)
        .max_children_per_line(3)
        .column_spacing(8)
        .row_spacing(5)
        .build()
}

/// Only the button has the keys, and not its place.
fn add(buttons: &gtk::FlowBox, button: &gtk::Button) {
    wrap(button);
    let place = gtk::FlowBoxChild::builder().child(button).focusable(false).build();
    buttons.append(&place);
}

fn line(text: &str) -> gtk::Label {
    gtk::Label::builder().label(text).xalign(0.0).wrap(true).build()
}

/// The name of something that is in the calendar, or comes with the plan.
fn name(calendar: &Calendar, new: &[Event], id: &str) -> String {
    let known = calendar.find(id).or_else(|| new.iter().find(|event| event.id == id));
    title(known.map_or("", |event| &event.title))
}

/// That one thing finds no place. Only what is due has a deadline.
fn no_room(calendar: &Calendar, new: &[Event], id: &str, today: Day) -> String {
    let known = calendar.find(id).or_else(|| new.iter().find(|event| event.id == id));
    let due = known.and_then(|event| event.task?.due);
    let name = name(calendar, new, id);
    say(&if due.is_some_and(|due| due.day >= today) {
        format!("No free time found for {name} before its deadline.")
    } else {
        format!("No free time found for {name} in your planning hours.")
    })
}

/// What the plan does, in one sentence.
fn sentence(calendar: &Calendar, new: &[Event], plan: &Plan, today: Day) -> String {
    let name = |id: &str| name(calendar, new, id);
    let first = match plan.moves.as_slice() {
        [] => None,
        [one] if one.from.is_none() => Some(say(&format!("{} fits on {}.", name(&one.id), moment(one.to, today)))),
        [one] => Some(say(&format!(
            "{} could move to {}.",
            name(&one.id),
            moment(one.to, today)
        ))),
        more => Some(say(&format!("{} tasks could move to another time.", more.len()))),
    };
    let rest = plan.left.iter().map(|id| no_room(calendar, new, id, today));
    first.into_iter().chain(rest).collect::<Vec<_>>().join(" ")
}

/// Why one thing has its place. Somebody can choose another time than the first one.
fn reason(calendar: &Calendar, new: &[Event], one: &Move, is_chosen: bool, today: Day) -> String {
    let name = name(calendar, new, &one.id);
    let why = match &one.why {
        Why::New if is_chosen => say("You chose this time."),
        Why::New => say("First open slot in your planning hours."),
        Why::Covered(other) => say(&format!("{} is now at that time.", title(other))),
        Why::Late => say("Its current time ends after the deadline."),
        Why::Room => say("An earlier-due task needs this slot."),
        Why::Over => say("Scheduled time ended. Not marked as done."),
    };
    one.from.map_or_else(
        || why.clone(),
        |from| {
            let (from, to) = (moment(from, today), moment(one.to, today));
            format!("{name}{}{from} → {to}. {why}", colon())
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use beonux_calendar_core::{Hours, Moment, Task, plan};

    #[test]
    fn a_plan_says_what_moves_and_why() {
        let monday = Day::new(2027, 1, 4).unwrap();
        let at = |day: i64, hour: u16| Moment::new(monday.plus(day), hour * 60).unwrap();
        let event = |name: &str, from: Moment, due: Option<Option<Moment>>| {
            let mut event = Event::new(name, name, When::times(from, from.plus(60)));
            event.task = due.map(|due| Task { due, ..Task::default() });
            event
        };
        let said = |events: &[Event], new: &[Event]| {
            let calendar = Calendar {
                events: events.to_vec(),
            };
            let plan = plan(&calendar, new, Hours::default(), at(0, 8));
            let why: Vec<_> = plan
                .moves
                .iter()
                .map(|one| reason(&calendar, new, one, false, monday))
                .collect();
            (sentence(&calendar, new, &plan, monday), why.join("\n"))
        };
        let team = event("Team", at(0, 9), None);
        let report = event("Report", at(0, 9), Some(None));
        let new = said(std::slice::from_ref(&team), std::slice::from_ref(&report));
        assert_eq!(new.0, "Report fits on Monday 4 January, 10:00 – 11:00.");
        assert_eq!(new.1, "First open slot in your planning hours.");
        let covered = said(&[team.clone(), report.clone()], &[]);
        assert_eq!(covered.0, "Report could move to Monday 4 January, 10:00 – 11:00.");
        assert_eq!(
            covered.1,
            "Report: Monday 4 January, 09:00 – 10:00 → Monday 4 January, 10:00 – 11:00. Team is now at that time."
        );
        let other = event("", at(0, 9), Some(None));
        let many = said(&[team.clone(), report, other], &[]);
        assert_eq!(many.0, "2 tasks could move to another time.");
        assert!(many.1.contains("Event without a title: "));
        let why = |event: Event| said(&[event], &[]).1;
        let late = event("Letter", at(3, 9), Some(Some(at(1, 0))));
        assert!(why(late).ends_with("Its current time ends after the deadline."));
        let over = event("Walk", at(-3, 9), Some(Some(at(-2, 0))));
        assert!(why(over).ends_with("Scheduled time ended. Not marked as done."));
        let mut long = event("Book", at(0, 9), Some(None));
        long.when = When::times(at(0, 9), at(1, 9));
        assert_eq!(
            said(&[], &[long]).0,
            "No free time found for Book in your planning hours."
        );
        let none = said(&[team], &[event("Call", at(0, 9), Some(Some(at(0, 9))))]);
        assert_eq!(
            none,
            (
                "No free time found for Call before its deadline.".to_owned(),
                String::new()
            )
        );
    }
}
