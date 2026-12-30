//! The lines of a calendar file (RFC 5545): long ones are broken, and some signs are written in another way.

use std::fmt;

/// Why a file cannot be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    /// It is not a calendar file.
    Strange,
    /// It is larger than any calendar.
    TooLarge,
}

impl fmt::Display for Fault {
    fn fmt(&self, form: &mut fmt::Formatter<'_>) -> fmt::Result {
        form.write_str(match self {
            Self::Strange => "not a calendar file",
            Self::TooLarge => "too large for a calendar file",
        })
    }
}

impl std::error::Error for Fault {}

/// One line: `NAME;PARAMETER=x:value`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// Its name, in capitals.
    pub name: String,
    /// What stands between the name and the value.
    pub about: Vec<(String, String)>,
    /// The value, as it is written.
    pub value: String,
    /// The whole line.
    pub all: String,
}

impl Line {
    fn new(all: &str) -> Option<Self> {
        let mut quoted = false;
        let colon = all.char_indices().find(|&(_, sign)| {
            quoted ^= sign == '"';
            sign == ':' && !quoted
        })?;
        let (head, value) = (&all[..colon.0], &all[colon.0 + 1..]);
        let (name, about) = head.split_once(';').unwrap_or((head, ""));
        let name = name.to_ascii_uppercase();
        let about = about.split(';').filter_map(|part| part.split_once('='));
        Some(Self {
            name,
            about: about
                .map(|(key, value)| (key.to_ascii_uppercase(), value.trim_matches('"').to_owned()))
                .collect(),
            value: value.to_owned(),
            all: all.to_owned(),
        })
    }

    /// What it says about itself under this name.
    pub fn about(&self, name: &str) -> Option<&str> {
        self.about
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }

    /// Whether it is this name with this value.
    pub fn is(&self, name: &str, value: &str) -> bool {
        self.name == name && self.value.trim().eq_ignore_ascii_case(value)
    }
}

/// The lines of a file, with broken ones whole again. What is no line is left out.
pub fn lines(text: &str) -> Vec<Line> {
    let mut whole: Vec<String> = Vec::new();
    for line in text.split('\n').map(|line| line.strip_suffix('\r').unwrap_or(line)) {
        match (line.strip_prefix([' ', '\t']), whole.last_mut()) {
            (Some(more), Some(before)) => before.push_str(more),
            _ => whole.push(line.to_owned()),
        }
    }
    whole.iter().filter_map(|line| Line::new(line)).collect()
}

/// A text as a person reads it.
pub fn plain(value: &str) -> String {
    let mut text = String::with_capacity(value.len());
    let mut signs = value.chars();
    while let Some(sign) = signs.next() {
        match sign {
            '\\' => text.extend(
                signs
                    .next()
                    .map(|sign| if matches!(sign, 'n' | 'N') { '\n' } else { sign }),
            ),
            sign => text.push(sign),
        }
    }
    text
}

/// A text as a file has it. Signs that no person types, such as the bell, are left out.
pub fn escaped(text: &str) -> String {
    let mut value = String::with_capacity(text.len());
    for sign in text.chars() {
        match sign {
            '\n' => value.push_str("\\n"),
            '\\' | ';' | ',' => value.extend(['\\', sign]),
            sign if sign.is_control() => {}
            sign => value.push(sign),
        }
    }
    value
}

/// Write a line, broken after 75 bytes at most.
pub fn fold(line: &str, into: &mut String) {
    let mut room = 75;
    for sign in line.chars() {
        if sign.len_utf8() > room {
            into.push_str("\r\n ");
            room = 74;
        }
        room -= sign.len_utf8();
        into.push(sign);
    }
    into.push_str("\r\n");
}
