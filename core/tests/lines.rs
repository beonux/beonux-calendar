//! A typed line says what, when, how long and until when, in English and French.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use beonux_calendar_core::{Day, Moment, Tongue, When, Wish, understand};

/// Monday, 4 January 2027, 8:10.
fn now() -> Moment {
    Moment::new(Day::new(2027, 1, 4).unwrap(), 490).unwrap()
}

/// The answer in a few signs: days from Monday and the clock.
fn told(wish: Option<Wish>) -> String {
    let clock = |moment: Moment| {
        let days = moment.day.number() - now().day.number();
        format!("{days}/{:02}:{:02}", moment.minute / 60, moment.minute % 60)
    };
    match wish {
        None => "nothing".into(),
        Some(Wish::Event { title, when }) => match when {
            When::Times(from, to) => format!("{title} | {} {}", clock(from), clock(to)),
            When::Days(first, _) => format!("{title} | {}", first.number() - now().day.number()),
        },
        Some(Wish::Task { title, long, from, due }) => {
            let due = due.map_or_else(|| "never".into(), clock);
            format!("{title} | {long} min from {} due {due}", clock(from))
        }
    }
}

fn check(tongue: Tongue, lines: &[(&str, &str)]) {
    let wrong: Vec<_> = lines
        .iter()
        .map(|(line, wanted)| (*line, *wanted, told(understand(line, now(), tongue))))
        .filter(|(_, wanted, told)| wanted != told)
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_line_in_english_is_understood() {
    check(
        Tongue::English,
        &[
            (
                "two hours for the slides before Friday",
                "Slides | 120 min from 0/08:10 due 4/00:00",
            ),
            (
                "Two hours for the slides by friday",
                "Slides | 120 min from 0/08:10 due 5/00:00",
            ),
            (
                "report 90 min before wed 14:00",
                "Report | 90 min from 0/08:10 due 2/14:00",
            ),
            ("half an hour to call Sam", "Call Sam | 30 min from 0/08:10 due never"),
            ("an hour and a half for taxes", "Taxes | 90 min from 0/08:10 due never"),
            (
                "1h30 letter to the bank on thursday",
                "Letter to the bank | 90 min from 3/00:00 due 4/00:00",
            ),
            ("lunch with ana tuesday 13", "Lunch with ana | 1/13:00 1/14:00"),
            ("lunch with Ana, tue 13!", "Lunch with Ana | 1/13:00 1/14:00"),
            ("Team at 10 tomorrow for 30 minutes", "Team | 1/10:00 1/10:30"),
            ("Dentist 12 January 9:30", "Dentist | 8/09:30 8/10:30"),
            ("Dentist January 12 from 9 to 10:30", "Dentist | 8/09:00 8/10:30"),
            ("Party 2027-01-08 20-23", "Party | 4/20:00 4/23:00"),
            ("Night watch friday 22:00 - 6:00", "Night watch | 4/22:00 5/06:00"),
            ("Call at 7", "Call | 1/07:00 1/08:00"),
            ("Call 1:30pm", "Call | 0/13:30 0/14:30"),
            ("Call 12 am", "Call | 1/00:00 1/01:00"),
            ("Call 2 pm today", "Call | 0/14:00 0/15:00"),
            ("Lunch at noon", "Lunch | 0/12:00 0/13:00"),
            ("Trip on monday", "Trip | 7"),
            ("Trip 3rd january", "Trip | 364"),
            ("Taxes before Friday", "Taxes | 3"),
            ("2 hours for the taxes by", "Taxes | 120 min from 0/08:10 due never"),
            ("2 hours for the taxes before", "Taxes | 120 min from 0/08:10 due never"),
        ],
    );
}

#[test]
fn a_line_in_french_is_understood() {
    check(
        Tongue::French,
        &[
            (
                "deux heures pour les diapos avant vendredi",
                "Diapos | 120 min from 0/08:10 due 4/00:00",
            ),
            (
                "Deux heures pour les diapos d’ici vendredi",
                "Diapos | 120 min from 0/08:10 due 5/00:00",
            ),
            ("déjeuner avec Ana mardi 13h", "Déjeuner avec Ana | 1/13:00 1/14:00"),
            (
                "déjeuner avec Ana mardi à 13 heures",
                "Déjeuner avec Ana | 1/13:00 1/14:00",
            ),
            ("dentiste le 12 janvier à 9h30", "Dentiste | 8/09:30 8/10:30"),
            ("réunion demain de 9h à 10h30", "Réunion | 1/09:00 1/10:30"),
            (
                "rapport 1h30 avant mercredi 14h",
                "Rapport | 90 min from 0/08:10 due 2/14:00",
            ),
            (
                "une heure et demie pour les impôts",
                "Impôts | 90 min from 0/08:10 due never",
            ),
            (
                "une demi-heure pour appeler Sam",
                "Appeler Sam | 30 min from 0/08:10 due never",
            ),
            ("appel 14h aujourd’hui", "Appel | 0/14:00 0/15:00"),
            ("appel 14 heures", "Appel | 0/14:00 0/15:00"),
            ("déjeuner midi", "Déjeuner | 0/12:00 0/13:00"),
        ],
    );
}

#[test]
fn what_says_no_time_is_no_wish() {
    let lines = [
        "",
        "  ",
        "Milk",
        "tuesday 13",
        "two hours",
        "may I",
        "12",
        "buy 3 eggs",
        "at the sea",
    ];
    check(Tongue::English, &lines.map(|line| (line, "nothing")));
    check(
        Tongue::French,
        &["Lait", "aller à la mer"].map(|line| (line, "nothing")),
    );
}

#[test]
fn strange_lines_do_no_harm() {
    let parts = [
        "99999999999999999999",
        "31 february",
        "29 february",
        "-1h",
        "h",
        ":",
        "25:00",
        "13:60",
        "0h",
        "am",
        "13pm",
        "from",
        "to",
        "before",
        "half",
        "-",
        "1-",
        "9999-99-99",
        "two",
        "hours",
        "é’",
        "min",
        "5",
        "h30",
        "monday",
    ];
    for first in parts {
        for second in parts {
            for third in parts {
                let line = format!("{first} {second} {third}");
                let _ = understand(&line, now(), Tongue::English);
                let _ = understand(&line, now(), Tongue::French);
            }
        }
    }
}
