//! The words of a language that say when something is, and how long it takes.

/// The words of a language. Each list is in small letters.
#[derive(Debug)]
pub(super) struct Words {
    pub months: [&'static str; 12],
    pub weekdays: [&'static str; 7],
    pub numbers: [&'static str; 12],
    /// One, in a length such as "an hour".
    pub one: &'static [&'static str],
    pub half: &'static [&'static str],
    pub hours: &'static [&'static str],
    pub minutes: &'static [&'static str],
    pub today: &'static str,
    pub tomorrow: &'static str,
    pub noon: &'static str,
    pub at: &'static [&'static str],
    pub on: &'static [&'static str],
    pub from: &'static [&'static str],
    pub to: &'static [&'static str],
    /// Over when the day begins.
    pub before: &'static [&'static str],
    /// Over when the day ends.
    pub by: &'static [&'static str],
    /// They join a length to what it is for, and are no part of its title.
    pub join: &'static [&'static str],
}

pub(super) static ENGLISH: Words = Words {
    months: [
        "january",
        "february",
        "march",
        "april",
        "may",
        "june",
        "july",
        "august",
        "september",
        "october",
        "november",
        "december",
    ],
    weekdays: [
        "monday",
        "tuesday",
        "wednesday",
        "thursday",
        "friday",
        "saturday",
        "sunday",
    ],
    numbers: [
        "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve",
    ],
    one: &["a", "an"],
    half: &["half"],
    hours: &["hour", "hours", "h", "hr", "hrs"],
    minutes: &["minute", "minutes", "min", "mins"],
    today: "today",
    tomorrow: "tomorrow",
    noon: "noon",
    at: &["at"],
    on: &["on", "next", "this"],
    from: &["from"],
    to: &["to", "until", "till", "-"],
    before: &["before"],
    by: &["by", "until", "till"],
    join: &["for", "to", "the", "a", "an", "my", "of", "on"],
};

pub(super) static FRENCH: Words = Words {
    months: [
        "janvier",
        "février",
        "mars",
        "avril",
        "mai",
        "juin",
        "juillet",
        "août",
        "septembre",
        "octobre",
        "novembre",
        "décembre",
    ],
    weekdays: ["lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi", "dimanche"],
    numbers: [
        "une", "deux", "trois", "quatre", "cinq", "six", "sept", "huit", "neuf", "dix", "onze", "douze",
    ],
    one: &["un"],
    half: &["demi", "demie"],
    hours: &["heure", "heures", "h"],
    minutes: &["minute", "minutes", "min", "mn"],
    today: "aujourd'hui",
    tomorrow: "demain",
    noon: "midi",
    at: &["à", "a", "vers"],
    on: &["le", "ce"],
    from: &["de"],
    to: &["à", "a", "-"],
    before: &["avant"],
    by: &["d'ici", "pour", "jusqu'à"],
    join: &[
        "pour", "de", "du", "des", "le", "la", "les", "un", "une", "mon", "ma", "mes", "d'ici",
    ],
};
