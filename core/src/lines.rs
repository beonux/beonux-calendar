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

/// The most lines a calendar file may hold, and the most parameters on one line.
const MAX_LINES: usize = 1_000_000;
const MAX_PARAMS: usize = 64;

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
    fn new(all: &str) -> Result<Option<Self>, Fault> {
        // A line starting with space or tab is a folding continuation, never a property of its own.
        if all.starts_with([' ', '\t']) {
            return Ok(None);
        }
        let mut quoted = false;
        let Some(colon) = all.char_indices().find(|&(_, sign)| {
            quoted ^= sign == '"';
            sign == ':' && !quoted
        }) else {
            return Ok(None);
        };
        let (head, value) = (&all[..colon.0], &all[colon.0 + 1..]);
        let (name, rest) = head.split_once(';').unwrap_or((head, ""));
        let mut about = Vec::new();
        for (key, val) in rest.split(';').filter_map(|part| part.split_once('=')) {
            if about.len() == MAX_PARAMS {
                return Err(Fault::TooLarge);
            }
            about.push((key.to_ascii_uppercase(), val.trim_matches('"').to_owned()));
        }
        Ok(Some(Self {
            name: name.to_ascii_uppercase(),
            about,
            value: value.to_owned(),
            all: all.to_owned(),
        }))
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

/// Feed each unfolded line of a file to `take`, stopping when a limit is exceeded.
pub fn each_line(text: &str, mut take: impl FnMut(Line) -> Result<(), Fault>) -> Result<(), Fault> {
    let mut buf = String::new();
    let mut count = 0_usize;
    for raw in text.split('\n').map(|line| line.strip_suffix('\r').unwrap_or(line)) {
        if let Some(more) = raw.strip_prefix([' ', '\t']).filter(|_| !buf.is_empty()) {
            buf.push_str(more);
        } else {
            flush_line(&mut buf, &mut count, &mut take)?;
            buf.push_str(raw);
        }
    }
    flush_line(&mut buf, &mut count, &mut take)
}

fn flush_line(
    buf: &mut String,
    count: &mut usize,
    take: &mut impl FnMut(Line) -> Result<(), Fault>,
) -> Result<(), Fault> {
    if buf.is_empty() {
        return Ok(());
    }
    *count += 1;
    if *count > MAX_LINES {
        return Err(Fault::TooLarge);
    }
    if let Some(line) = Line::new(buf)? {
        take(line)?;
    }
    buf.clear();
    Ok(())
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
