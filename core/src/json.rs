//! Reads JSON, as the window manager answers in it. It keeps what is asked for and nothing else.

use std::iter::Peekable;
use std::str::Chars;

/// Lists and objects do not lie deeper than this in each other.
const DEEP: usize = 32;

/// A piece of JSON.
#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    /// `null`, `true` and `false`.
    Word(&'static str),
    /// A number.
    Number(f64),
    /// A text.
    Text(String),
    /// A list.
    List(Vec<Json>),
    /// Names with what belongs to them.
    Object(Vec<(String, Json)>),
}

impl Json {
    /// Read a whole text. Nothing when it is no JSON.
    #[must_use]
    pub fn read(text: &str) -> Option<Self> {
        let mut signs = text.chars().peekable();
        let value = value(&mut signs, DEEP)?;
        space(&mut signs);
        signs.next().is_none().then_some(value)
    }

    /// What belongs to this name.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&Self> {
        match self {
            Self::Object(all) => all.iter().find(|(known, _)| known == name).map(|(_, value)| value),
            _ => None,
        }
    }

    /// A whole number that is not below zero.
    #[must_use]
    pub fn id(&self) -> Option<u64> {
        // Up to here a number of JSON is exact.
        let is_exact = |number: &f64| (0.0..9e15).contains(number) && number.fract() == 0.0;
        self.number().filter(is_exact).map(|number| number as u64)
    }

    /// A number.
    #[must_use]
    pub fn number(&self) -> Option<f64> {
        match self {
            Self::Number(number) => Some(*number),
            _ => None,
        }
    }

    /// A text.
    #[must_use]
    pub fn text(&self) -> Option<&str> {
        match self {
            Self::Text(text) => Some(text),
            _ => None,
        }
    }

    /// The parts of a list. Everything else has none.
    #[must_use]
    pub fn list(&self) -> &[Self] {
        match self {
            Self::List(all) => all,
            _ => &[],
        }
    }
}

type Signs<'a> = Peekable<Chars<'a>>;

fn space(signs: &mut Signs<'_>) {
    while signs.next_if(|sign| " \t\r\n".contains(*sign)).is_some() {}
}

fn value(signs: &mut Signs<'_>, deep: usize) -> Option<Json> {
    space(signs);
    match signs.peek()? {
        '"' => text(signs).map(Json::Text),
        '[' => list(signs, deep.checked_sub(1)?),
        '{' => object(signs, deep.checked_sub(1)?),
        sign if sign.is_ascii_lowercase() => word(signs),
        _ => number(signs),
    }
}

fn word(signs: &mut Signs<'_>) -> Option<Json> {
    let mut found = String::new();
    while let Some(sign) = signs.next_if(char::is_ascii_lowercase) {
        found.push(sign);
    }
    let known = ["null", "true", "false"].into_iter().find(|word| *word == found);
    known.map(Json::Word)
}

fn number(signs: &mut Signs<'_>) -> Option<Json> {
    let mut found = String::new();
    while let Some(sign) = signs.next_if(|sign| sign.is_ascii_digit() || "+-.eE".contains(*sign)) {
        found.push(sign);
    }
    let number = found.parse::<f64>().ok()?;
    number.is_finite().then_some(Json::Number(number))
}

fn text(signs: &mut Signs<'_>) -> Option<String> {
    signs.next_if_eq(&'"')?;
    let mut found = String::new();
    loop {
        match signs.next()? {
            '"' => return Some(found),
            '\\' => found.push(escaped(signs)?),
            sign => found.push(sign),
        }
    }
}

/// What a sign after `\` means.
fn escaped(signs: &mut Signs<'_>) -> Option<char> {
    Some(match signs.next()? {
        'n' => '\n',
        't' => '\t',
        'r' => '\r',
        'b' => '\u{8}',
        'f' => '\u{c}',
        'u' => unit(signs)?,
        sign => sign,
    })
}

/// A sign by its number. Those beyond the first 65,536 come in two halves.
fn unit(signs: &mut Signs<'_>) -> Option<char> {
    let first = four(signs)?;
    if !(0xd800..0xdc00).contains(&first) {
        return char::from_u32(first);
    }
    signs.next_if_eq(&'\\')?;
    signs.next_if_eq(&'u')?;
    let second = four(signs)?.checked_sub(0xdc00)?;
    char::from_u32(0x1_0000 + ((first - 0xd800) << 10) + second)
}

fn four(signs: &mut Signs<'_>) -> Option<u32> {
    (0..4).try_fold(0, |sum, _| Some(sum * 16 + signs.next()?.to_digit(16)?))
}

/// The parts between two brackets.
fn parts<T>(signs: &mut Signs<'_>, end: char, mut part: impl FnMut(&mut Signs<'_>) -> Option<T>) -> Option<Vec<T>> {
    signs.next();
    space(signs);
    let mut found = Vec::new();
    if signs.next_if_eq(&end).is_some() {
        return Some(found);
    }
    loop {
        found.push(part(signs)?);
        space(signs);
        let next = signs.next()?;
        if next == end {
            return Some(found);
        }
        (next == ',').then_some(())?;
    }
}

fn list(signs: &mut Signs<'_>, deep: usize) -> Option<Json> {
    parts(signs, ']', |signs| value(signs, deep)).map(Json::List)
}

fn object(signs: &mut Signs<'_>, deep: usize) -> Option<Json> {
    let pair = |signs: &mut Signs<'_>| {
        space(signs);
        let name = text(signs)?;
        space(signs);
        signs.next_if_eq(&':')?;
        Some((name, value(signs, deep)?))
    };
    parts(signs, '}', pair).map(Json::Object)
}
