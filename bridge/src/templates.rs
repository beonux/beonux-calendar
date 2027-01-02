// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reusable event templates persisted as `0600` atomic JSON lines beside `calendar.ics`.

use crate::json::{Object, flag_field, integer_field, parse_object, quote, text_field};
use crate::store::Store;

/// Filename stored beside `calendar.ics` for reusable event templates.
pub const TEMPLATES_FILE: &str = "calendar-templates.jsonl";

/// One saved event template for one-click event creation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventTemplate {
    /// Stable template identifier.
    pub id: String,
    /// Display name shown in the Templates picker.
    pub name: String,
    /// Default event title.
    pub title: String,
    /// Default event location or meeting URL.
    pub place: String,
    /// Default notes.
    pub notes: String,
    /// Optional RFC 7986 event colour (`""`, `"blue"`, `"green"`, `"amber"`, `"red"`, `"purple"`).
    pub colour: String,
    /// Whether events created from this template are all-day.
    pub all_day: bool,
    /// Default duration in minutes (`15..1440`).
    pub duration_minutes: i64,
    /// Recurrence choice index (`0..7`).
    pub repeat_choice: usize,
}

impl EventTemplate {
    /// Parse a template from a JSON request object.
    #[must_use]
    pub fn from_fields(fields: &Object) -> Option<Self> {
        let id = text_field(fields, "id").filter(|s| !s.is_empty())?.to_owned();
        let name = text_field(fields, "name")
            .or_else(|| text_field(fields, "title"))
            .unwrap_or("")
            .trim()
            .to_owned();
        if name.is_empty() {
            return None;
        }
        Some(Self {
            id,
            name,
            title: text_field(fields, "title").unwrap_or("").trim().to_owned(),
            place: text_field(fields, "place").unwrap_or("").trim().to_owned(),
            notes: text_field(fields, "notes").unwrap_or("").trim_end().to_owned(),
            colour: text_field(fields, "colour").unwrap_or("").trim().to_lowercase(),
            all_day: flag_field(fields, "all_day").unwrap_or(false),
            duration_minutes: integer_field(fields, "duration_minutes").unwrap_or(60).clamp(15, 1_440),
            repeat_choice: integer_field(fields, "repeat_choice").unwrap_or(0).clamp(0, 7) as usize,
        })
    }

    /// Encode this template as a compact single-line JSON object.
    #[must_use]
    pub fn encode(&self) -> String {
        format!(
            "{{\"id\":{},\"name\":{},\"title\":{},\"place\":{},\"notes\":{},\"colour\":{},\
             \"all_day\":{},\"duration_minutes\":{},\"repeat_choice\":{}}}",
            quote(&self.id),
            quote(&self.name),
            quote(&self.title),
            quote(&self.place),
            quote(&self.notes),
            quote(&self.colour),
            self.all_day,
            self.duration_minutes,
            self.repeat_choice
        )
    }
}

/// Load all saved templates from the store's sibling JSONL file.
#[must_use]
pub fn load_templates(store: &Store) -> Vec<EventTemplate> {
    let Some(text) = store.read_sibling(TEMPLATES_FILE) else {
        return Vec::new();
    };
    text.lines()
        .filter_map(parse_object)
        .filter_map(|fields| EventTemplate::from_fields(&fields))
        .collect()
}

/// Insert or replace a template and write atomically.
///
/// # Errors
///
/// Returns an I/O error if persisting the sibling file fails.
pub fn upsert_template(store: &Store, template: EventTemplate) -> std::io::Result<Vec<EventTemplate>> {
    let mut list = load_templates(store);
    if let Some(existing) = list.iter_mut().find(|item| item.id == template.id) {
        *existing = template;
    } else {
        list.push(template);
    }
    write_templates(store, &list)?;
    Ok(list)
}

/// Delete a template by identifier and write atomically.
///
/// # Errors
///
/// Returns an I/O error if persisting the sibling file fails.
pub fn delete_template(store: &Store, id: &str) -> std::io::Result<Vec<EventTemplate>> {
    let mut list = load_templates(store);
    list.retain(|item| item.id != id);
    write_templates(store, &list)?;
    Ok(list)
}

/// Encode a slice of templates as a JSON array.
#[must_use]
pub fn encode_templates(list: &[EventTemplate]) -> String {
    let items: Vec<String> = list.iter().map(EventTemplate::encode).collect();
    format!("[{}]", items.join(","))
}

fn write_templates(store: &Store, list: &[EventTemplate]) -> std::io::Result<()> {
    let mut content = String::new();
    for item in list {
        content.push_str(&item.encode());
        content.push('\n');
    }
    store.write_sibling(TEMPLATES_FILE, &content)
}
