//! A plan covers nothing, moves nothing without need, and says why.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use beonux_calendar_core::{Calendar, Day, Event, Hours, Moment, Plan, Task, When, Why, first_free, places, plan};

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

fn planned(events: &[Event], new: &[Event]) -> Plan {
    plan(&calendar(events), new, Hours::default(), at(0, 8, 7))
}

/// What moves: its name, its new first minute and why.
fn told(plan: &Plan) -> Vec<(&str, Moment, Why)> {
    let begin = |when| match when {
        When::Times(from, _) => from,
        When::Days(..) => panic!("a task has hours"),
    };
    plan.moves
        .iter()
        .map(|one| (one.id.as_str(), begin(one.to), one.why.clone()))
        .collect()
}

#[test]
fn a_new_task_gets_the_first_free_place() {
    let team = fixed("Team", at(0, 9, 0), 60);
    let slides = task("Slides", at(0, 0, 0), 120, Some(at(4, 0, 0)));
    let plan = planned(&[team], &[slides]);
    assert_eq!(told(&plan), [("Slides", at(0, 10, 0), Why::New)]);
    assert!(plan.left.is_empty() && plan.moves[0].from.is_none());
}

#[test]
fn without_need_nothing_moves() {
    // One lies in the evening, where the person has put it, and one begins at an odd minute.
    let evening = task("Letter", at(0, 20, 0), 30, None);
    let odd = task("Call", at(1, 9, 7), 20, Some(at(1, 12, 0)));
    let done = Event {
        task: Some(Task {
            is_done: true,
            ..Task::default()
        }),
        ..fixed("Done", at(1, 9, 0), 60)
    };
    let trip = Event::new("Trip", "Trip", When::days(monday(), monday().plus(3)));
    assert_eq!(planned(&[evening, odd, trip], &[]), Plan::default());
    // What is done stays too, and takes its time.
    let report = task("Report", at(1, 9, 0), 60, None);
    let plan = planned(&[done, report], &[]);
    assert_eq!(told(&plan), [("Report", at(1, 10, 0), Why::Covered("Done".into()))]);
}

#[test]
fn a_plan_is_taken_back_days_later() {
    let times = |from: Moment, minutes| When::times(from, from.plus(minutes));
    let now = at(0, 8, 7);
    let mut days = calendar(&[
        fixed("Team", at(1, 9, 0), 60),
        task("Report", at(1, 9, 0), 60, None),
        task("Letter", at(3, 14, 0), 30, None),
        fixed("Lunch", at(3, 14, 0), 60),
        Event {
            when: When::days(monday(), monday()),
            ..task("Trip", at(0, 0, 0), 0, None)
        },
    ]);
    let slides = task("Slides", at(0, 0, 0), 120, None);
    let first = plan(&days, std::slice::from_ref(&slides), Hours::default(), now);
    days.accept(&first, &[slides]);
    assert_ne!(days.find("Report").unwrap().when, times(at(1, 9, 0), 60));
    // What is new has no place to go back to.
    let mut names: Vec<_> = days.before_the_plan(now).into_iter().map(|(name, _)| name).collect();
    names.sort();
    assert_eq!(names, ["Letter", "Report"]);
    // On Thursday morning the old time of the report is over, and the one of the letter is not.
    let mut later = days.clone();
    later.take_plan_back(at(3, 8, 0));
    assert_eq!(later.find("Letter").unwrap().when, times(at(3, 14, 0), 30));
    assert_eq!(
        later.find("Report"),
        days.find("Report")
            .map(|event| Event {
                task: Some(Task::default()),
                ..event.clone()
            })
            .as_ref()
    );
    assert!(later.before_the_plan(now).is_empty(), "it goes back once");
    // Another plan takes the place of the last one.
    let other = plan(&days, &[task("Call", at(0, 0, 0), 30, None)], Hours::default(), now);
    days.accept(&other, &[task("Call", at(0, 0, 0), 30, None)]);
    assert!(days.before_the_plan(now).is_empty());
    days.take_plan_back(now);
    assert!(days.find("Call").is_some());
}

#[test]
fn what_others_see_never_moves() {
    let mut review = task("Review", at(1, 9, 0), 60, None);
    review.other = vec!["attendee;CN=Ana:mailto:ana@example.com".into()];
    let report = task("Report", at(1, 9, 0), 60, None);
    let plan = planned(&[review, report], &[]);
    assert_eq!(told(&plan), [("Report", at(1, 10, 0), Why::Covered("Review".into()))]);
}

#[test]
fn a_covered_task_moves_to_the_nearest_place() {
    let visit = fixed("Visit", at(3, 9, 0), 60);
    let report = task("Report", at(3, 9, 0), 120, Some(at(3, 14, 0)));
    let near = planned(&[visit.clone(), report.clone()], &[]);
    assert_eq!(told(&near), [("Report", at(3, 10, 0), Why::Covered("Visit".into()))]);
    // With the morning full it goes back to the day before, and not behind the day at which it is due.
    let workshop = fixed("Workshop", at(3, 10, 0), 240);
    let before = planned(&[visit, workshop, report], &[]);
    assert_eq!(told(&before), [("Report", at(2, 16, 0), Why::Covered("Visit".into()))]);
}

#[test]
fn what_is_due_first_gets_the_room() {
    let full = |day| fixed("Course", at(day, 9, 0), 420);
    let letter = task("Letter", at(0, 16, 0), 120, None);
    let bank = task("Bank", at(0, 0, 0), 120, Some(at(0, 18, 0)));
    let plan = planned(&[full(0), full(1), letter], &[bank]);
    assert_eq!(
        told(&plan),
        [("Bank", at(0, 16, 0), Why::New), ("Letter", at(1, 16, 0), Why::Room)]
    );
}

#[test]
fn a_task_behind_its_date_comes_forward() {
    let report = task("Report", at(3, 9, 0), 120, Some(at(2, 12, 0)));
    assert_eq!(told(&planned(&[report], &[])), [("Report", at(2, 10, 0), Why::Late)]);
}

#[test]
fn a_task_that_was_not_done_gets_another_time() {
    // One was for last Friday and due then, one is done, and one goes on just now.
    let walk = task("Walk", at(-3, 9, 0), 60, Some(at(-3, 18, 0)));
    let mut letter = task("Letter", at(-3, 11, 0), 60, None);
    letter.task = Some(Task {
        is_done: true,
        ..Task::default()
    });
    let call = task("Call", at(0, 8, 0), 30, None);
    let plan = planned(&[walk.clone(), letter, call], &[]);
    assert_eq!(told(&plan), [("Walk", at(0, 9, 0), Why::Over)]);
    assert_eq!(plan.moves[0].from, Some(walk.when));
}

#[test]
fn two_tasks_do_not_share_an_hour() {
    let (first, second) = (
        task("First", at(1, 9, 0), 60, Some(at(1, 12, 0))),
        task("Second", at(1, 9, 30), 60, Some(at(2, 12, 0))),
    );
    assert_eq!(
        told(&planned(&[second, first], &[])),
        [("Second", at(1, 10, 0), Why::Room)]
    );
}

#[test]
fn what_has_no_room_is_said() {
    let long = task("Book", at(0, 0, 0), 600, None);
    let late = task("Taxes", at(0, 0, 0), 60, Some(at(-1, 12, 0)));
    let plan = planned(&[], &[long, late]);
    assert!(plan.moves.is_empty());
    assert_eq!(plan.left, ["Taxes", "Book"]);
    // Without one open day nothing can be planned, and nothing is broken.
    let closed = Hours {
        days: 0,
        ..Hours::default()
    };
    let letter = task("Letter", at(0, 0, 0), 15, None);
    assert_eq!(plan_with(&[letter], closed).left, ["Letter"]);
}

fn plan_with(new: &[Event], hours: Hours) -> Plan {
    plan(&Calendar::default(), new, hours, at(0, 8, 7))
}

#[test]
fn what_is_no_task_has_no_plan() {
    let trip = Event::new("Trip", "Trip", When::days(monday(), monday()));
    assert_eq!(planned(&[], std::slice::from_ref(&trip)), Plan::default());
    assert!(places(&Calendar::default(), &trip, Hours::default(), at(0, 8, 0), 3).is_empty());
    let meeting = fixed("Meeting", at(0, 9, 0), 60);
    assert_eq!(planned(&[], &[meeting]), Plan::default());
}

#[test]
fn other_places_lie_on_other_days() {
    let report = task("Report", at(2, 13, 0), 120, Some(at(4, 18, 0)));
    let letter = task("Letter", at(0, 9, 0), 30, None);
    let all = calendar(&[fixed("Course", at(1, 9, 0), 300), report.clone(), letter]);
    let found = places(&all, &report, Hours::default(), at(0, 8, 0), 9);
    let days: Vec<_> = found
        .iter()
        .map(|when| when.touches().0.number() - monday().number())
        .collect();
    assert_eq!(days, [2, 3, 1, 4, 0]);
    assert_eq!(places(&all, &report, Hours::default(), at(0, 8, 0), 2).len(), 2);
}

#[test]
fn a_plan_that_is_accepted_is_done() {
    let mut all = calendar(&[fixed("Visit", at(3, 9, 0), 60), task("Report", at(3, 9, 0), 120, None)]);
    let slides = task("Slides", at(0, 0, 0), 60, None);
    let plan = plan(&all, std::slice::from_ref(&slides), Hours::default(), at(0, 8, 0));
    all.accept(&plan, std::slice::from_ref(&slides));
    assert_eq!(all.events.len(), 3);
    let begin = |id: &str| all.find(id).unwrap().when;
    assert_eq!(begin("Report"), When::times(at(3, 10, 0), at(3, 12, 0)));
    assert_eq!(begin("Slides"), When::times(at(0, 9, 0), at(0, 10, 0)));
    // A plan for something that is gone since does nothing.
    all.remove("Report");
    all.accept(&plan, &[]);
    assert!(all.find("Report").is_none());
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
