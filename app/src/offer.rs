// SPDX-License-Identifier: GPL-3.0-or-later
//! What a plan proposes, at the foot of the window: one sentence, the reasons for it, and a yes or a no. Nothing has
//! moved while it is there.

use beonux_calendar_core::{Calendar, Day, Event, Hours, Moment, Move, Plan, When, Why};
use beonux_look::button::wrap;
use gtk::prelude::*;

use crate::ask::{length, moment, until};
use crate::high;
use crate::month::{empty, title};
use crate::words::{clock, colon, say, short};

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
        let words = column(8);
        words.append(&text);
        words.append(&room);
        // In a small window the words scroll. The buttons, the days and the line at the foot stay in sight.
        let words = high::scroll(&words);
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
        all.append(&words);
        all.append(&buttons);
        Self {
            all,
            text,
            more,
            why,
            no,
            yes,
        }
    }

    /// Show this plan.
    pub fn show(&self, plan: &Proposal<'_>) {
        let text = plan.sentence();
        let is_new = self.text.label() != text || !self.all.is_visible();
        self.text.set_label(&text);
        empty(&self.more);
        plan.reasons().iter().for_each(|text| self.more.append(&line(text)));
        if !plan.others.is_empty() {
            self.more.append(&line(&say("Other times:")));
            let times = beside();
            for (at, when) in plan.others.iter().enumerate() {
                let other = gtk::Button::builder().label(moment(*when, plan.today));
                let other = other.action_name("win.other").action_target(&(at as i32).to_variant());
                add(&times, &other.css_classes(["plain"]).build());
            }
            self.more.append(&times);
        }
        let can_move = !plan.plan.moves.is_empty();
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

/// A plan, and all that is needed to tell it.
pub struct Proposal<'a> {
    /// The events for which it was made.
    pub calendar: &'a Calendar,
    /// The tasks that come with it.
    pub new: &'a [Event],
    /// What it would change.
    pub plan: &'a Plan,
    /// The other times of a plan that moves one thing.
    pub others: &'a [When],
    /// Somebody has taken another time than the first one.
    pub is_chosen: bool,
    /// When something may be planned.
    pub hours: Hours,
    /// The day of the person.
    pub today: Day,
}

impl Proposal<'_> {
    /// Something that is in the calendar, or comes with the plan.
    fn event(&self, id: &str) -> Option<&Event> {
        let new = || self.new.iter().find(|event| event.id == id);
        self.calendar.find(id).or_else(new)
    }

    fn name(&self, id: &str) -> String {
        title(self.event(id).map_or("", |event| &event.title))
    }

    /// When something is due. What is over does not count any more.
    fn due(&self, id: &str) -> Option<Moment> {
        let due = self.event(id)?.task?.due?;
        (due.day >= self.today).then_some(due)
    }

    /// What the plan does, in one sentence.
    fn sentence(&self) -> String {
        let first = match self.plan.moves.as_slice() {
            [] => None,
            [one] => Some(say(&self.one(one))),
            more => Some(say(&format!("{} tasks could move to another time.", more.len()))),
        };
        let rest = self.plan.left.iter().map(|id| {
            let name = self.name(id);
            say(&match self.due(id) {
                Some(_) => format!("No free time found for {name} before its deadline."),
                None => format!("No free time found for {name} in your planning hours."),
            })
        });
        first.into_iter().chain(rest).collect::<Vec<_>>().join(" ")
    }

    /// Where the only thing that moves would be, and what lies on its time.
    fn one(&self, one: &Move) -> String {
        let (name, to) = (self.name(&one.id), moment(one.to, self.today));
        match &one.why {
            Why::New => format!("{name} fits on {to}."),
            Why::Covered(other) => format!("{name} could move to {to} (conflict: {}).", title(other)),
            _ => format!("{name} could move to {to}."),
        }
    }

    /// Why each thing has its place, and what has none would need.
    fn reasons(&self) -> Vec<String> {
        let moves = self.plan.moves.iter().flat_map(|one| self.reason(one));
        let mut all: Vec<String> = moves.chain(self.plan.left.iter().map(|id| self.need(id))).collect();
        if !self.plan.left.is_empty() {
            all.push(self.open());
        }
        if self.plan.is_partly {
            all.push(say("There are many tasks, so not every order was tried."));
        }
        all
    }

    /// Where one thing goes from and to, what is wrong with its time, and why it gets this other one.
    fn reason(&self, one: &Move) -> Vec<String> {
        let right = match &one.why {
            _ if self.is_chosen => Some(say("You chose this time.")),
            Why::New => Some(say("First open slot in your planning hours.")),
            _ => one.is_nearest.then(|| say("Nearest open slot in your planning hours.")),
        };
        let way = one.from.map(|from| {
            let (from, to) = (moment(from, self.today), moment(one.to, self.today));
            format!("{}{}{from} → {to}", self.name(&one.id), colon())
        });
        let why: Vec<String> = wrong(&one.why).into_iter().chain(right).collect();
        way.into_iter().chain([why.join(" ")]).collect()
    }

    /// How long something is that finds no place, and when it is due.
    fn need(&self, id: &str) -> String {
        let long = self.event(id).and_then(|event| match event.when {
            When::Times(from, to) => Some(length(to.minutes() - from.minutes())),
            When::Days(..) => None,
        });
        let (name, long) = (self.name(id), long.unwrap_or_default());
        say(&match self.due(id) {
            Some(due) => format!("{name} needs {long} by {}.", until(due, self.today)),
            None => format!("{name} needs {long}."),
        })
    }

    /// The hours in which something may be planned.
    fn open(&self) -> String {
        let Hours { from, to, days } = self.hours;
        let monday = self.today.week_start(0);
        let days = (0..7)
            .filter(|day| days >> day & 1 == 1)
            .map(|day| short(monday.plus(day)));
        let hours = format!("{} – {}", clock(from), clock(to % 1_440));
        let all: Vec<String> = std::iter::once(hours).chain(days).collect();
        format!("{}{}{}", say("Planning Hours"), colon(), all.join(", "))
    }
}

/// What is wrong with the time that a task has.
fn wrong(why: &Why) -> Option<String> {
    Some(match why {
        Why::New => return None,
        Why::Covered(other) => say(&format!("{} overlaps its current time.", title(other))),
        Why::Late => say("Its current time ends after the deadline."),
        Why::Room => say("An earlier-due task needs its current time."),
        Why::Over => say("Scheduled time ended. Not marked as done."),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use beonux_calendar_core::{Task, plan};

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
                ..Calendar::default()
            };
            let told = Proposal {
                calendar: &calendar,
                new,
                plan: &plan(&calendar, new, Hours::default(), at(0, 8)),
                others: &[],
                is_chosen: false,
                hours: Hours::default(),
                today: monday,
            };
            (told.sentence(), told.reasons())
        };
        let team = event("Team", at(0, 9), None);
        let report = event("Report", at(0, 9), Some(None));
        let (new, why) = said(std::slice::from_ref(&team), std::slice::from_ref(&report));
        assert_eq!(new, "Report fits on Monday 4 January, 10:00 – 11:00.");
        assert_eq!(why, ["First open slot in your planning hours."]);
        let (covered, why) = said(&[team.clone(), report.clone()], &[]);
        assert_eq!(
            covered,
            "Report could move to Monday 4 January, 10:00 – 11:00 (conflict: Team)."
        );
        let way = "Report: Monday 4 January, 09:00 – 10:00 → Monday 4 January, 10:00 – 11:00";
        assert_eq!(
            why,
            [
                way,
                "Team overlaps its current time. Nearest open slot in your planning hours."
            ]
        );
        let (many, why) = said(&[team.clone(), report, event("", at(0, 9), Some(None))], &[]);
        assert_eq!(many, "2 tasks could move to another time.");
        assert!(why.iter().any(|line| line.starts_with("Event without a title: ")));
        let why = |event: Event| said(&[event], &[]).1.join(" ");
        let late = event("Letter", at(3, 9), Some(Some(at(1, 0))));
        assert!(why(late).contains("Its current time ends after the deadline."));
        let over = event("Walk", at(-3, 9), Some(Some(at(-2, 0))));
        assert!(why(over).contains("Scheduled time ended. Not marked as done."));
    }

    #[test]
    fn without_a_time_it_says_what_is_needed() {
        let monday = Day::new(2027, 1, 4).unwrap();
        let at = |day: i64, hour: u16| Moment::new(monday.plus(day), hour * 60).unwrap();
        let said = |count: usize, due| {
            let mut book = Event::new("Book", "Book", When::times(at(0, 9), at(0, 19)));
            book.task = Some(Task { due, ..Task::default() });
            let new = vec![book; count];
            let told = Proposal {
                calendar: &Calendar::default(),
                new: &new,
                plan: &plan(&Calendar::default(), &new, Hours::default(), at(0, 8)),
                others: &[],
                is_chosen: false,
                hours: Hours::default(),
                today: monday,
            };
            (told.sentence(), told.reasons())
        };
        let hours = "Planning Hours: 09:00 – 18:00, Mon, Tue, Wed, Thu, Fri";
        let (none, why) = said(1, None);
        assert_eq!(none, "No free time found for Book in your planning hours.");
        assert_eq!(why, ["Book needs 10 h.", hours]);
        let (none, why) = said(1, Some(at(2, 0)));
        assert_eq!(none, "No free time found for Book before its deadline.");
        assert_eq!(why, ["Book needs 10 h by Tuesday 5 January.", hours]);
        assert_eq!(
            said(1, Some(at(1, 14))).1[0],
            "Book needs 10 h by Tuesday 5 January, 14:00."
        );
    }

    #[test]
    fn room_and_partial_reasons_are_shown() {
        let monday = Day::new(2027, 1, 4).unwrap();
        let at = |day: i64, hour: u16| Moment::new(monday.plus(day), hour * 60).unwrap();
        let whole = Event::new("whole", "Whole", When::days(monday, monday));
        let cal = Calendar {
            events: vec![whole],
            ..Calendar::default()
        };
        let plan = Plan {
            moves: vec![Move {
                id: "m".into(),
                from: Some(When::times(at(0, 9), at(0, 10))),
                to: When::times(at(0, 10), at(0, 11)),
                why: Why::Room,
                is_nearest: false,
            }],
            left: vec!["whole".into()],
            is_partly: true,
        };
        let told = Proposal {
            calendar: &cal,
            new: &[],
            plan: &plan,
            others: &[],
            is_chosen: false,
            hours: Hours::default(),
            today: monday,
        };
        let reasons = told.reasons();
        assert!(reasons.iter().any(|r| r.contains("earlier-due task")));
        assert!(reasons.iter().any(|r| r.contains("not every order was tried")));
        assert!(reasons.iter().any(|r| r.contains("Whole needs")));
        assert_eq!(told.due("missing"), None);
    }
}
