// SPDX-License-Identifier: MIT OR Apache-2.0
//! Minimal zero-dependency JSON encoding and flat object decoding.

use std::collections::BTreeMap;
use std::fmt::Write;

/// A JSON value inside a flat request object.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    /// A JSON string.
    Text(String),
    /// A signed integer.
    Integer(i64),
    /// A boolean.
    Flag(bool),
    /// Null.
    Null,
}

/// A parsed JSON object mapping keys to values.
pub type Object = BTreeMap<String, Value>;

/// Format a string as a quoted JSON literal.
#[must_use]
pub fn quote(text: &str) -> String {
    let mut output = String::with_capacity(text.len() + 2);
    output.push('"');
    for symbol in text.chars() {
        match symbol {
            '"' | '\\' => output.extend(['\\', symbol]),
            symbol if symbol < ' ' => {
                let _ = write!(output, "\\u{:04x}", u32::from(symbol));
            }
            symbol => output.push(symbol),
        }
    }
    output.push('"');
    output
}

/// Parse a flat JSON object (`{"key": value, ...}`).
#[must_use]
pub fn parse_object(input: &str) -> Option<Object> {
    let mut scanner = Scanner::new(input);
    scanner.skip_space();
    scanner.expect_byte(b'{')?;
    let mut fields = Object::new();
    scanner.skip_space();
    if scanner.consume_byte(b'}') {
        return Some(fields);
    }
    loop {
        scanner.skip_space();
        let key = scanner.read_string()?;
        scanner.skip_space();
        scanner.expect_byte(b':')?;
        scanner.skip_space();
        let entry = scanner.read_value()?;
        fields.insert(key, entry);
        scanner.skip_space();
        if scanner.consume_byte(b'}') {
            return Some(fields);
        }
        scanner.expect_byte(b',')?;
    }
}

/// Look up a string field in a parsed object.
#[must_use]
pub fn text_field<'a>(fields: &'a Object, key: &str) -> Option<&'a str> {
    match fields.get(key) {
        Some(Value::Text(text)) => Some(text.as_str()),
        _ => None,
    }
}

/// Look up an integer field in a parsed object.
#[must_use]
pub fn integer_field(fields: &Object, key: &str) -> Option<i64> {
    match fields.get(key) {
        Some(Value::Integer(number)) => Some(*number),
        _ => None,
    }
}

/// Look up a boolean field in a parsed object.
#[must_use]
pub fn flag_field(fields: &Object, key: &str) -> Option<bool> {
    match fields.get(key) {
        Some(Value::Flag(flag)) => Some(*flag),
        _ => None,
    }
}

struct Scanner<'a> {
    bytes: &'a [u8],
    offset: usize,
}

impl<'a> Scanner<'a> {
    fn new(input: &'a str) -> Self {
        Self {
            bytes: input.as_bytes(),
            offset: 0,
        }
    }

    fn skip_space(&mut self) {
        while self.offset < self.bytes.len() && self.bytes[self.offset].is_ascii_whitespace() {
            self.offset += 1;
        }
    }

    fn consume_byte(&mut self, wanted: u8) -> bool {
        if self.bytes.get(self.offset) == Some(&wanted) {
            self.offset += 1;
            true
        } else {
            false
        }
    }

    fn expect_byte(&mut self, wanted: u8) -> Option<()> {
        self.consume_byte(wanted).then_some(())
    }

    fn read_value(&mut self) -> Option<Value> {
        let first = *self.bytes.get(self.offset)?;
        match first {
            b'"' => self.read_string().map(Value::Text),
            b't' => self.consume_literal(b"true").then_some(Value::Flag(true)),
            b'f' => self.consume_literal(b"false").then_some(Value::Flag(false)),
            b'n' => self.consume_literal(b"null").then_some(Value::Null),
            b'-' | b'0'..=b'9' => self.read_integer().map(Value::Integer),
            _ => None,
        }
    }

    fn consume_literal(&mut self, literal: &[u8]) -> bool {
        if self.bytes[self.offset..].starts_with(literal) {
            self.offset += literal.len();
            true
        } else {
            false
        }
    }

    fn read_integer(&mut self) -> Option<i64> {
        let start = self.offset;
        self.consume_byte(b'-');
        let digits = self.offset;
        while self.offset < self.bytes.len() && self.bytes[self.offset].is_ascii_digit() {
            self.offset += 1;
        }
        if self.offset == digits {
            return None;
        }
        std::str::from_utf8(&self.bytes[start..self.offset]).ok()?.parse().ok()
    }

    fn read_string(&mut self) -> Option<String> {
        self.expect_byte(b'"')?;
        let mut output = String::new();
        while self.offset < self.bytes.len() {
            let current = self.bytes[self.offset];
            if current == b'"' {
                self.offset += 1;
                return Some(output);
            }
            if current == b'\\' {
                self.offset += 1;
                self.read_escape(&mut output)?;
            } else {
                let tail = std::str::from_utf8(&self.bytes[self.offset..]).ok()?;
                let symbol = tail.chars().next()?;
                output.push(symbol);
                self.offset += symbol.len_utf8();
            }
        }
        None
    }

    fn read_escape(&mut self, output: &mut String) -> Option<()> {
        const SIMPLE: [(u8, char); 8] = [
            (b'"', '"'),
            (b'\\', '\\'),
            (b'/', '/'),
            (b'b', '\u{0008}'),
            (b'f', '\u{000c}'),
            (b'n', '\n'),
            (b'r', '\r'),
            (b't', '\t'),
        ];
        let code = *self.bytes.get(self.offset)?;
        self.offset += 1;
        if code == b'u' {
            return self.read_unicode_escape(output);
        }
        let (_, symbol) = SIMPLE.iter().find(|&&(key, _)| key == code)?;
        output.push(*symbol);
        Some(())
    }

    fn read_unicode_escape(&mut self, output: &mut String) -> Option<()> {
        let first = self.read_hex_u16()?;
        if (0xD800..=0xDBFF).contains(&first) {
            self.expect_byte(b'\\')?;
            self.expect_byte(b'u')?;
            let second = self.read_hex_u16()?;
            let scalar = 0x10000 + ((u32::from(first) - 0xD800) << 10) + (u32::from(second) - 0xDC00);
            output.push(char::from_u32(scalar)?);
        } else {
            output.push(char::from_u32(u32::from(first))?);
        }
        Some(())
    }

    fn read_hex_u16(&mut self) -> Option<u16> {
        let slice = self.bytes.get(self.offset..self.offset + 4)?;
        self.offset += 4;
        let text = std::str::from_utf8(slice).ok()?;
        u16::from_str_radix(text, 16).ok()
    }
}
