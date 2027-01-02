//! A plan covers nothing, moves nothing without need, and says why.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use beonux_calendar_core::{Calendar, Day, Event, Hours, Moment, Plan, Task, When, Why, places, plan};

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
        ..Calendar::default()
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
    // What is new goes away again.
    let mut names: Vec<_> = days.before_the_plan(now).into_iter().collect();
    names.sort_by(|one, other| one.0.cmp(&other.0));
    let old = |name: &str, when| (name.to_owned(), when);
    let (letter, report) = (times(at(3, 14, 0), 30), times(at(1, 9, 0), 60));
    let all = [
        old("Letter", Some(letter)),
        old("Report", Some(report)),
        old("Slides", None),
    ];
    assert_eq!(names, all);
    // On Thursday morning the old time of the report is over, and so is the one of the slides. Both stay.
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
    assert!(later.find("Slides").is_some());
    assert!(later.before_the_plan(now).is_empty(), "it goes back once");
    // Another plan takes the place of the last one.
    let other = plan(&days, &[task("Call", at(0, 0, 0), 30, None)], Hours::default(), now);
    days.accept(&other, &[task("Call", at(0, 0, 0), 30, None)]);
    assert_eq!(days.before_the_plan(now), [old("Call", None)]);
    days.take_plan_back(now);
    assert!(days.find("Call").is_none() && days.find("Slides").is_some());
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

#[test]
fn only_what_has_to_be_done_is_told() {
    let done = Event {
        task: Some(Task {
            is_done: true,
            ..Task::default()
        }),
        ..fixed("Done", at(0, 14, 0), 60)
    };
    let days = calendar(&[
        task("Report", at(0, 14, 0), 60, None),
        task("Letter", at(1, 9, 0), 30, None),
        fixed("Team", at(0, 14, 0), 60),
        done,
        Event {
            when: When::days(monday(), monday()),
            ..task("Trip", at(0, 0, 0), 0, None)
        },
    ]);
    let told = |after, until| {
        let calls = days.calls(after, until).into_iter();
        calls
            .map(|one| (one.from, one.to, one.event.title.clone()))
            .collect::<Vec<_>>()
    };
    let report = (at(0, 14, 0), at(0, 15, 0), "Report".to_owned());
    let letter = (at(1, 9, 0), at(1, 9, 30), "Letter".to_owned());
    let team = (at(0, 14, 0), at(0, 15, 0), "Team".to_owned());
    assert_eq!(told(at(0, 0, 0), at(2, 0, 0)), [team.clone(), report.clone(), letter]);
    // An appointment is told ten minutes before, and a task when it begins.
    assert_eq!(told(at(0, 13, 49), at(0, 13, 50)), [team]);
    assert_eq!(told(at(0, 13, 50), at(0, 14, 0)), [report]);
    assert!(
        told(at(0, 14, 0), at(1, 8, 59)).is_empty(),
        "the moment before counts no more"
    );
    // Ten minutes before midnight somebody is told of the next day.
    let early = calendar(&[fixed("Flight", at(1, 0, 5), 60)]);
    let calls = early.calls(at(0, 23, 54), at(0, 23, 55));
    assert_eq!(calls.iter().map(|one| one.at).collect::<Vec<_>>(), [at(0, 23, 55)]);
}
