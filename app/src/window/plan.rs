// SPDX-License-Identifier: GPL-3.0-or-later
//! How a plan comes into the window: from the line at the foot, or because something lies on a task. It is shown in the
//! days and told in one sentence, and the person says yes or no.

use std::rc::Rc;

use beonux_calendar_core::{Calendar, Event, Plan, Task, When, Wish, places, plan};
use gtk::glib;
use gtk::prelude::WidgetExt;

use super::Window;
use crate::calls;
use crate::month::title;
use crate::offer::Proposal;
use crate::rules::{self, Rules};
use crate::week::Marks;
use crate::words::{begin, now, say};

/// So many other times are offered.
const OTHERS: usize = 3;

/// The names and the old times of what would move, and the names of what has no room.
pub(super) type Question = (Vec<(String, Option<When>)>, Vec<String>);

/// A plan that waits for a yes.
#[derive(Clone, Debug)]
pub(super) struct Waiting {
    plan: Plan,
    /// The tasks that come with it.
    new: Vec<Event>,
    others: Vec<When>,
    /// The time that the plan found itself.
    first: Option<When>,
    /// The events for which it was made.
    about: Calendar,
}

/// The next times for a plan that moves one thing.
fn others(calendar: &Calendar, new: &[Event], plan: &Plan, rules: Rules) -> Vec<When> {
    let [one] = plan.moves.as_slice() else {
        return Vec::new();
    };
    let known = calendar
        .find(&one.id)
        .or_else(|| new.iter().find(|event| event.id == one.id));
    let there = known.map(|event| Event {
        when: one.to,
        ..event.clone()
    });
    // What is new does not begin before the time that the person has typed.
    let typed = new.iter().find(|event| event.id == one.id);
    let first = typed.map_or(now(), |event| begin(event.when).max(now()));
    let all = there.map(|event| places(calendar, &event, rules.hours, first, OTHERS + 1));
    let all = all.into_iter().flatten().filter(|when| *when != one.to);
    all.take(OTHERS).collect()
}

/// What follows the name of a task at the place that a plan would take it from.
pub(super) const WAS: &str = " was";

impl Window {
    /// Do what the line at the foot says: write an event down, or find a time for a task.
    pub(super) fn ask(self: &Rc<Self>) {
        let id = || glib::uuid_string_random().to_string();
        match self.ask.wish() {
            None => self.ask.refuse(),
            Some(Wish::Event { title, when }) => {
                let event = Event::new(&id(), &title, when);
                let kept = self.store.change(|calendar| calendar.put(event));
                if kept.is_ok() {
                    self.ask.clear();
                }
                self.after(kept, &say("Saved."), when.touches().0);
                self.week.reveal(when);
            }
            Some(Wish::Task { title, long, from, due }) => {
                let mut event = Event::new(&id(), &title, When::times(from, from.plus(long)));
                event.task = Some(Task { due, ..Task::default() });
                self.propose(vec![event], true);
            }
        }
    }

    /// Look whether a task has lost its time. A plan with something new waits for its answer first.
    pub(super) fn check(self: &Rc<Self>) {
        let next = self.store.with(calls::next);
        if self.next.replace(next) != next {
            calls::plan_beside();
        }
        let has_new = self
            .waiting
            .borrow()
            .as_ref()
            .is_some_and(|waits| !waits.new.is_empty());
        if has_new {
            self.look_again();
        } else {
            self.propose(Vec::new(), false);
        }
    }

    /// Make a plan for these new tasks and all that have lost their time, and show it. Without one nothing is shown.
    fn propose(self: &Rc<Self>, new: Vec<Event>, is_asked: bool) {
        let rules = self.rules.get();
        let waits = self.store.with(|calendar| {
            let plan = plan(calendar, &new, rules.hours, now());
            Waiting {
                others: others(calendar, &new, &plan, rules),
                first: plan.moves.first().map(|one| one.to),
                about: calendar.clone(),
                plan,
                new,
            }
        });
        let is_refused = !is_asked && self.refused.borrow().as_ref() == Some(&question(&waits.plan));
        if waits.plan == Plan::default() || is_refused {
            self.withdraw();
            return;
        }
        let moves = !waits.plan.moves.is_empty();
        self.waiting.replace(Some(waits));
        if rules.is_free && moves && !is_asked {
            self.accept();
        } else {
            self.show_plan(is_asked);
        }
    }

    /// Show the plan that waits, and go to its day when the person has asked for it.
    fn show_plan(self: &Rc<Self>, is_asked: bool) {
        let first = self.waiting.borrow().as_ref().and_then(|waits| {
            let to = waits.plan.moves.first().map(|one| one.to);
            self.offer.show(&Proposal {
                calendar: &waits.about,
                new: &waits.new,
                plan: &waits.plan,
                others: &waits.others,
                is_chosen: to != waits.first,
                hours: self.rules.get().hours,
                today: now().day,
            });
            to
        });
        self.ask.wait(true);
        match first.filter(|_| is_asked) {
            Some(when) => {
                self.choose(begin(when).day);
                self.week.reveal(when);
                self.offer.focus();
            }
            None => {
                self.step_back();
                self.show();
            }
        }
    }

    /// One question at a time: a plan that waits is not seen while the fields of an event are open.
    pub(super) fn step_back(&self) {
        self.offer
            .all
            .set_visible(self.is_at_days() && self.waiting.borrow().is_some());
    }

    /// The plan goes, and nothing has changed.
    fn withdraw(self: &Rc<Self>) {
        self.offer.hide();
        self.ask.wait(false);
        if self.waiting.take().is_some() {
            self.show();
        }
    }

    /// The person says no. The same plan does not come again by itself.
    pub(super) fn not_now(self: &Rc<Self>) {
        self.refused
            .replace(self.waiting.borrow().as_ref().map(|waits| question(&waits.plan)));
        self.withdraw();
    }

    /// Another time for the one thing that the plan moves.
    pub(super) fn other(self: &Rc<Self>, at: usize) {
        if let Some(waits) = self.waiting.borrow_mut().as_mut() {
            let old = waits.plan.moves.first_mut().zip(waits.others.get_mut(at));
            old.into_iter()
                .for_each(|(one, other)| std::mem::swap(&mut one.to, other));
            waits.others.sort_by_key(|when| begin(*when).minutes());
        }
        self.show_plan(true);
    }

    /// Whether the plan that waits still fits: nobody has changed the events, and none of its times has begun.
    fn is_fresh(&self) -> bool {
        let waits = self.waiting.borrow();
        waits.as_ref().is_some_and(|waits| {
            let now = now();
            let is_ahead = waits.plan.moves.iter().all(|one| begin(one.to) >= now);
            is_ahead && self.store.with(|calendar| *calendar == waits.about)
        })
    }

    /// Make the plan that waits anew, when it does not fit any more.
    fn look_again(self: &Rc<Self>) {
        if !self.is_fresh() {
            let new = self.waiting.take().map(|waits| waits.new).unwrap_or_default();
            self.propose(new, false);
        }
    }

    /// The person says yes.
    pub(super) fn accept(self: &Rc<Self>) {
        self.store.look();
        if !self.is_fresh() {
            self.look_again();
            self.note
                .say(&say("Your calendar changed. Here is an updated plan."), None);
            return;
        }
        let Some(waits) = self.waiting.borrow().clone() else {
            return;
        };
        let Some(first) = waits.plan.moves.first().map(|one| one.to) else {
            return;
        };
        let kept = self.store.change(|calendar| calendar.accept(&waits.plan, &waits.new));
        if kept.is_ok() {
            if !waits.new.is_empty() {
                self.ask.clear();
            }
            self.waiting.take();
            self.offer.hide();
            self.ask.wait(false);
        }
        self.after(kept, &say("Scheduled."), begin(first).day);
        self.week.reveal(first);
    }

    /// Take the last plan back, also days after it.
    pub(super) fn plan_back(self: &Rc<Self>) {
        let back = self.store.with(|calendar| calendar.before_the_plan(now()));
        let Some((_, first)) = back.first().cloned() else {
            return;
        };
        // What came with the plan goes away, and the page stays where it is.
        let day = first.map_or_else(|| self.chosen.get(), |first| begin(first).day);
        let kept = self.store.change(|calendar| calendar.take_plan_back(now()));
        self.after(kept, &say("Last plan undone."), day);
    }

    /// Where a person says when something may be planned.
    pub(super) fn open_planning(self: &Rc<Self>) {
        self.planning.show(self.rules.get());
        self.turn_side("planning");
    }

    /// Keep what that page says.
    pub(super) fn keep_rules(self: &Rc<Self>) {
        let rules = self.planning.read();
        let old = self.rules.replace(rules);
        if rules == old {
            return;
        }
        if rules.keep(&rules::file()).is_err() {
            // What is not saved does not count either.
            self.rules.set(old);
            self.planning.show(old);
            self.note
                .say(&say("Couldn’t save your planning hours. Please try again."), None);
        }
        self.check();
    }

    /// The events as the plan would have them, with their old places.
    pub(super) fn preview(&self, calendar: &Calendar) -> (Calendar, Marks) {
        let (mut shown, mut marks) = (calendar.clone(), Marks::default());
        if let Some(waits) = self.waiting.borrow().as_ref() {
            shown.accept(&waits.plan, &waits.new);
            for one in &waits.plan.moves {
                marks.new.push(one.id.clone());
                let Some(from) = one.from else { continue };
                let old = format!("{}{WAS}", one.id);
                let name = calendar
                    .find(&one.id)
                    .map_or_else(String::new, |event| title(&event.title));
                shown.put(Event::new(&old, &name, from));
                marks.old.push(old);
            }
        }
        (shown, marks)
    }
}

/// What a plan asks: the free times may be others a quarter of an hour later, and the question is the same.
fn question(plan: &Plan) -> Question {
    let moves = plan.moves.iter().map(|one| (one.id.clone(), one.from));
    (moves.collect(), plan.left.clone())
}
