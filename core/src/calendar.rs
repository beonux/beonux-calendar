//! All events, and those of some days.

use std::collections::HashMap;

use crate::colour::Colour;
use crate::day::{Day, Moment};
use crate::event::{Event, When};

/// All events of a person.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Calendar {
    /// The events, in no order.
    pub events: Vec<Event>,
    /// What the person calls each colour, in the order of [`Colour::ALL`]. One without a label is empty.
    pub labels: [String; 8],
}

/// One time that an event happens.
#[derive(Clone, Copy, Debug)]
pub struct Shown<'a> {
    /// The event.
    pub event: &'a Event,
    /// The label of its colour, or nothing.
    pub label: &'a str,
    /// When it is this time.
    pub when: When,
}

impl Shown<'_> {
    /// Whole days come first, then what begins earlier, then what is longer.
    fn order(&self) -> (bool, i64, i64, &str) {
        let title = self.event.title.as_str();
        match self.when {
            When::Days(first, last) => (false, first.number(), -last.number(), title),
            When::Times(from, to) => (true, from.minutes(), -to.minutes(), title),
        }
    }
}

impl Calendar {
    /// Everything that touches one of these days, in the order of the clock.
    #[must_use]
    pub fn between(&self, first: Day, last: Day) -> Vec<Shown<'_>> {
        let mut all: Vec<_> = self
            .events
            .iter()
            .flat_map(|event| {
                event.between(first, last).into_iter().map(move |when| Shown {
                    event,
                    label: self.label(event.colour),
                    when,
                })
            })
            .collect();
        all.sort_by(|one, other| one.order().cmp(&other.order()));
        all
    }

    /// What the person is told of from one moment until another: when it begins, and when it ends. The moment `after`
    /// itself does not count, and `until` does.
    #[must_use]
    pub fn calls(&self, after: Moment, until: Moment) -> Vec<(Moment, Moment, &Event)> {
        let shown = self.between(after.day, until.day).into_iter();
        let calls = shown.filter(|shown| shown.event.calls());
        let times = calls.filter_map(|shown| match shown.when {
            When::Times(from, to) => Some((from, to, shown.event)),
            When::Days(..) => None,
        });
        times
            .filter(|(from, ..)| crate::due::is_due(from.minutes(), after.minutes(), until.minutes()))
            .collect()
    }

    /// What the person calls this colour.
    #[must_use]
    pub fn label(&self, colour: Colour) -> &str {
        &self.labels[colour as usize]
    }

    /// Give this colour a label. All of its events have it then. An empty one takes it away.
    pub fn call(&mut self, colour: Colour, label: &str) {
        label.trim().clone_into(&mut self.labels[colour as usize]);
    }

    /// Put in what another calendar has. Its labels count only for colours that have none here.
    pub fn take(&mut self, other: Self) {
        let mut index: HashMap<String, usize> = HashMap::with_capacity(self.events.len());
        for (at, event) in self.events.iter().enumerate() {
            index.entry(event.id.clone()).or_insert(at);
        }
        for event in other.events {
            if let Some(&at) = index.get(&event.id) {
                self.events[at] = event;
            } else {
                index.insert(event.id.clone(), self.events.len());
                self.events.push(event);
            }
        }
        let mine = self.labels.iter_mut().zip(other.labels);
        mine.filter(|(mine, _)| mine.is_empty())
            .for_each(|(mine, label)| *mine = label);
    }

    /// The event with this name.
    #[must_use]
    pub fn find(&self, id: &str) -> Option<&Event> {
        self.events.iter().find(|event| event.id == id)
    }

    /// Put an event in, in the place of the one with its name.
    pub fn put(&mut self, event: Event) {
        match self.events.iter_mut().find(|known| known.id == event.id) {
            Some(known) => *known = event,
            None => self.events.push(event),
        }
    }

    /// Take an event out.
    pub fn remove(&mut self, id: &str) -> Option<Event> {
        let at = self.events.iter().position(|event| event.id == id)?;
        Some(self.events.remove(at))
    }

    /// Take only the time out that begins on this day. The last one takes the event with it.
    pub fn skip(&mut self, id: &str, day: Day) {
        let Some(event) = self.events.iter_mut().find(|event| event.id == id) else {
            return;
        };
        if event.repeat.is_none() {
            self.remove(id);
        } else if !event.skipped.contains(&day) {
            event.skipped.push(day);
        }
    }

    /// Events whose title, place, notes or label have this text, in capitals or not.
    pub fn search<'a>(&'a self, text: &str) -> impl Iterator<Item = &'a Event> {
        let wanted = text.trim().to_lowercase();
        let has = move |text: &str| text.to_lowercase().contains(&wanted);
        self.events.iter().filter(move |event| {
            [&event.title, &event.place, &event.notes, self.label(event.colour)]
                .into_iter()
                .any(&has)
        })
    }
}
