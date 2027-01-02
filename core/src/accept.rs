//! Does what a plan proposes, and takes it back.

use crate::calendar::Calendar;
use crate::day::Moment;
use crate::event::{Event, Task, Was, When};
use crate::free::{moment, span};
use crate::plan::Plan;

impl Calendar {
    /// Do what this plan proposes. New tasks come with it, and what moves remembers where it was.
    pub fn accept(&mut self, plan: &Plan, new: &[Event]) {
        self.forget_places();
        for one in &plan.moves {
            let known = self
                .find(&one.id)
                .or_else(|| new.iter().find(|event| event.id == one.id));
            let moved = known.map(|event| Event {
                when: one.to,
                task: event.task.map(|task| Task {
                    was: one.from.map_or(Some(Was::New), |from| begin(from).map(Was::At)),
                    ..task
                }),
                ..event.clone()
            });
            moved.into_iter().for_each(|event| self.put(event));
        }
    }

    /// Only the last plan can be taken back.
    fn forget_places(&mut self) {
        let tasks = self.events.iter_mut().filter_map(|event| event.task.as_mut());
        tasks.for_each(|task| task.was = None);
    }

    /// What goes back when the last plan is taken back: its name, and its time before. What came with the plan had none,
    /// and goes away. A time that is over does not come again, so its task stays where it is.
    #[must_use]
    pub fn before_the_plan(&self, now: Moment) -> Vec<(String, Option<When>)> {
        let old = |event: &Event| {
            let (from, to) = span(event.when)?;
            let (begin, when) = match event.task.filter(|task| !task.is_done)?.was? {
                Was::New => (from, None),
                Was::At(was) => (was.minutes(), Some(When::times(was, was.plus(to - from)))),
            };
            (begin >= now.minutes()).then(|| (event.id.clone(), when))
        };
        self.events.iter().filter_map(old).collect()
    }

    /// Take the last plan back, also days later.
    pub fn take_plan_back(&mut self, now: Moment) {
        for (id, when) in self.before_the_plan(now) {
            let Some(when) = when else {
                self.remove(&id);
                continue;
            };
            let known = self.find(&id).cloned();
            known.into_iter().for_each(|event| self.put(Event { when, ..event }));
        }
        self.forget_places();
    }
}

fn begin(when: When) -> Option<Moment> {
    span(when).map(|(from, _)| moment(from))
}
