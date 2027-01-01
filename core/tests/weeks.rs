//! Thousands of weeks that look like chance: what a plan promises holds in each of them.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use beonux_calendar_core::{Calendar, Day, Event, Hours, Moment, Plan, Task, When, Why, first_free, plan};

/// Monday, 4 January 2027.
fn monday() -> Day {
    Day::new(2027, 1, 4).unwrap()
}

fn at(day: i64, hour: i64, minute: i64) -> Moment {
    let midnight = Moment::new(monday().plus(day), 0).unwrap();
    midnight.plus(hour * 60 + minute)
}

fn fixed(title: &str, from: Moment, minutes: i64) -> Event {
    Event::new(title, title, When::times(from, from.plus(minutes)))
}

fn task(title: &str, from: Moment, minutes: i64, due: Option<Moment>) -> Event {
    let mut event = fixed(title, from, minutes);
    event.task = Some(Task { due, ..Task::default() });
    event
}

fn calendar(events: &[Event]) -> Calendar {
    Calendar {
        events: events.to_vec(),
    }
}

/// Numbers that look like chance, and are the same each time.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: i64) -> i64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) as i64 % sides
    }
}

fn is_over(one: When, other: When) -> bool {
    let minutes = |when| match when {
        When::Times(from, to) => (from.minutes(), to.minutes()),
        When::Days(..) => (0, 0),
    };
    let (one, other) = (minutes(one), minutes(other));
    one.0 < other.1 && other.0 < one.1
}

fn some_event(dice: &mut Dice, number: i64) -> Event {
    let begin = at(dice.roll(10), 6 + dice.roll(14), dice.roll(60));
    let long = 15 + dice.roll(200);
    let title = number.to_string();
    if dice.roll(2) == 0 {
        return fixed(&title, begin, long);
    }
    let due = (dice.roll(3) > 0).then(|| begin.plus(dice.roll(2_500) - 900));
    task(&title, begin, long, due)
}

#[test]
fn no_plan_covers_anything() {
    let mut dice = Dice(7);
    let (mut moves, mut left) = (0, 0);
    for _ in 0..1_000 {
        let count = 1 + dice.roll(14);
        let all: Vec<_> = (0..count).map(|number| some_event(&mut dice, number)).collect();
        let mut all = calendar(&all);
        let now = at(0, 8, dice.roll(60));
        let plan = plan(&all, &[], Hours::default(), now);
        assert_eq!(plan, beonux_calendar_core::plan(&all, &[], Hours::default(), now));
        let old = all.clone();
        all.accept(&plan, &[]);
        moves += plan.moves.len();
        left += plan.left.len();
        for one in &plan.moves {
            let (event, before) = (all.find(&one.id).unwrap(), old.find(&one.id).unwrap());
            assert!(before.task.is_some() && event.when == one.to, "only a task moves");
            let When::Times(from, to) = one.to else {
                panic!("a task has hours");
            };
            assert!(from >= now && (540..1_080).contains(&from.minute) && to.minute <= 1_080);
            assert!(from.day.weekday() < 5 && from.day == to.day);
            // A due time that is over does not count any more.
            let due = event.task.unwrap().due.filter(|due| *due > now);
            assert!(due.is_none_or(|due| to <= due), "it is late");
            let mut others = all
                .events
                .iter()
                .filter(|other| other.id != one.id && !plan.left.contains(&other.id));
            assert!(
                !others.any(|other| is_over(other.when, one.to)),
                "{one:?} covers something"
            );
        }
    }
    assert!(moves > 300 && left > 10, "{moves} moves, {left} left");
}

#[test]
fn the_first_free_minute_is_the_first() {
    let taken = [(0, 60), (30, 45), (100, 130), (135, 200)];
    assert_eq!(first_free(&taken, 0, 40), 60);
    assert_eq!(first_free(&taken, 0, 41), 200);
    assert_eq!(first_free(&taken, 300, 5), 300);
    assert_eq!(first_free(&[], 5, 5), 5);
    let mut dice = Dice(3);
    for _ in 0..500 {
        let mut taken: Vec<_> = (0..dice.roll(6)).map(|_| (dice.roll(90), 1 + dice.roll(20))).collect();
        taken.iter_mut().for_each(|(from, to)| *to += *from);
        taken.sort_unstable();
        let (start, long) = (dice.roll(60), 1 + dice.roll(25));
        let is_free = |at: i64| taken.iter().all(|&(from, to)| to <= at || at + long <= from);
        let wanted = (start..).find(|&at| is_free(at)).unwrap();
        assert_eq!(first_free(&taken, start, long), wanted, "{taken:?} {start} {long}");
    }
}

/// A week in which there is hardly any room.
fn full_event(dice: &mut Dice, number: i64) -> Event {
    let begin = at(dice.roll(3), 9 + dice.roll(8), 5 * dice.roll(12));
    let long = 10 + 5 * dice.roll(40);
    let title = number.to_string();
    if dice.roll(4) == 0 {
        return fixed(&title, begin, long);
    }
    task(&title, begin, long, Some(at(dice.roll(3), 11 + dice.roll(8), 0)))
}

fn span(when: When) -> (i64, i64) {
    match when {
        When::Times(from, to) => (from.minutes(), to.minutes()),
        When::Days(..) => panic!("everything here has hours"),
    }
}

/// Nothing that moves lies over anything, and it is as long as it was.
fn assert_that_nothing_is_covered(old: &Calendar, new: &Calendar, plan: &Plan) {
    for one in &plan.moves {
        let mut others = new.events.iter().filter(|other| other.id != one.id);
        assert!(
            !others.any(|other| is_over(other.when, one.to)),
            "{one:?} covers something"
        );
        let (from, to) = span(one.to);
        let known = old.find(&one.id).map(|event| span(event.when));
        assert!(known.is_none_or(|known| known.1 - known.0 == to - from), "{one:?}");
    }
}

/// Whether a plan may put something there: on a weekday, between 9 and 18.
fn is_open(when: When) -> bool {
    let When::Times(from, to) = when else { return false };
    from.day.weekday() < 5 && from.minute >= 540 && from.day == to.day && to.minute <= 1_080
}

/// Whether nothing but this one lies there.
fn is_free(calendar: &Calendar, one: &str, place: When) -> bool {
    let mut others = calendar.events.iter().filter(|other| other.id != one);
    !others.any(|other| is_over(other.when, place))
}

/// Where a plan says that this is the first free time, no earlier quarter of an hour in the hours is free.
fn assert_that_the_first_is_the_first(new: &Calendar, plan: &Plan, now: Moment) {
    let first = plan.moves.iter().filter(|one| one.why == Why::New);
    for one in first {
        let (from, to) = span(one.to);
        let begins = (now.minutes()..from).filter(|begin| begin % 15 == 0);
        let earlier = begins.map(|begin| now.plus(begin - now.minutes()));
        let mut places = earlier.map(|begin| When::times(begin, begin.plus(to - from)));
        let first = places.find(|place| is_open(*place) && is_free(new, &one.id, *place));
        assert_eq!(first, None, "{one:?} is not the first");
    }
}

/// Every order of so many things.
fn orders(count: usize) -> Vec<Vec<usize>> {
    let Some(last) = count.checked_sub(1) else {
        return vec![Vec::new()];
    };
    let with = |order: Vec<usize>| {
        (0..=order.len()).map(move |at| {
            let mut order = order.clone();
            order.insert(at, last);
            order
        })
    };
    orders(last).into_iter().flat_map(with).collect()
}

/// What begins and ends at a quarter of an hour, and covers this.
fn quarters((from, to): (i64, i64)) -> (i64, i64) {
    (from - from.rem_euclid(15), to + (-to).rem_euclid(15))
}

/// The closed hours of four weeks, and what has a fixed time.
fn full(calendar: &Calendar, now: Moment) -> Vec<(i64, i64)> {
    let fixed = calendar.events.iter().filter(|event| event.task.is_none());
    let mut full: Vec<_> = fixed.map(|event| quarters(span(event.when))).collect();
    for day in 0..29 {
        let day = now.day.plus(day);
        let (midnight, opens) = (day.number() * 1_440, if day.weekday() < 5 { 540 } else { 1_080 });
        full.extend([(midnight, midnight + opens), (midnight + 1_080, midnight + 1_440)]);
    }
    full.sort_unstable();
    full
}

/// Whether all tasks find a place in some order, each one at its first free time.
fn has_room_for_all(calendar: &Calendar, now: Moment) -> bool {
    let begin = quarters((0, now.minutes())).1;
    let tasks = calendar.events.iter().filter_map(|event| {
        let (from, to) = span(event.when);
        Some((to - from, event.task?.due.map(Moment::minutes)))
    });
    let (tasks, full): (Vec<_>, _) = (tasks.collect(), full(calendar, now));
    let fits = |order: Vec<usize>| {
        let mut taken = full.clone();
        order.into_iter().all(|at| {
            let (long, due) = tasks[at];
            let first = first_free(&taken, begin, long);
            taken.push(quarters((first, first + long)));
            taken.sort_unstable();
            due.is_none_or(|due| first + long <= due)
        })
    };
    orders(tasks.len()).into_iter().any(fits)
}

#[test]
fn a_full_week_is_planned_as_it_is_told() {
    let mut dice = Dice(11);
    let (mut left, mut missed) = (0, 0);
    for _ in 0..4_000 {
        let events: Vec<_> = (0..3 + dice.roll(6))
            .map(|number| full_event(&mut dice, number))
            .collect();
        let mut all = calendar(&events);
        let now = at(0, 8, dice.roll(60));
        let new = [task("new", now, 30 + 15 * dice.roll(8), Some(at(dice.roll(4), 18, 0)))];
        let plan = plan(&all, &new, Hours::default(), now);
        let old = all.clone();
        all.accept(&plan, &new);
        assert_that_nothing_is_covered(&old, &all, &plan);
        assert_that_the_first_is_the_first(&all, &plan, now);
        let mut back = all.clone();
        back.take_plan_back(now);
        assert_eq!(back, old, "the plan is taken back whole");
        if !plan.left.is_empty() {
            left += 1;
            let whole = calendar(&[events, new.to_vec()].concat());
            let tasks = whole.events.iter().filter(|event| event.task.is_some()).count();
            missed += usize::from(tasks < 7 && has_room_for_all(&whole, now));
        }
    }
    assert!(left > 300, "{left} weeks without room");
    assert_eq!(missed, 0, "of {left} weeks without room");
}
