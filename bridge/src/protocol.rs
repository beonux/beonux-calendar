// SPDX-License-Identifier: MIT OR Apache-2.0
//! Line-delimited JSON request dispatcher and stdio server (App Contract v1).

use std::io::{self, BufRead, Write};
use std::path::Path;

use beonux_calendar_core::{Colour, Day, Event, Moment, When, first_weekday};

use crate::contract::{encode_conflicts, inspect_ics_reply, load_external_calendar, manifest_json, zones_reply};
use crate::encode::{ViewWindow, encode_cli_list, encode_event, encode_snapshot, parse_date};
use crate::json::{Object, flag_field, integer_field, parse_object, quote, text_field};
use crate::nlp::{encode_natural_draft, parse_natural_event};
use crate::repeat::{CUSTOM_CHOICE, parse_minute, repeat_choice, repeat_from_choice};
use crate::store::{Store, encode_audit, fallback_moment};
use crate::templates::{EventTemplate, delete_template, encode_templates, load_templates, upsert_template};

/// Answer the CLI `list [FIRST [LAST]]` command.
#[must_use]
pub fn list_events(store: &Store, arguments: &[String], today: Day) -> String {
    let from = arguments.first().and_then(|text| parse_date(text)).unwrap_or(today);
    let to = arguments.get(1).and_then(|text| parse_date(text)).unwrap_or(from);
    encode_cli_list(store.calendar(), from, to)
}

/// Serve line-delimited JSON requests until EOF.
///
/// # Errors
///
/// Returns an I/O error if reading stdin or writing stdout fails.
pub fn serve(store: &mut Store, input: impl BufRead, mut output: impl Write) -> io::Result<()> {
    for line in input.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let reply = dispatch(store, &line);
        writeln!(output, "{reply}")?;
        output.flush()?;
    }
    Ok(())
}

/// Dispatch one JSON request line and return one JSON response line.
#[must_use]
pub fn dispatch(store: &mut Store, line: &str) -> String {
    let Some(fields) = parse_object(line) else {
        return error_json("invalid json");
    };
    let Some(command) = text_field(&fields, "op") else {
        return error_json("missing op");
    };
    dispatch_core(store, command, &fields)
        .or_else(|| dispatch_ics(store, command, &fields))
        .or_else(|| dispatch_helpers(store, command, &fields))
        .unwrap_or_else(|| error_json("unknown op"))
}

fn dispatch_core(store: &mut Store, command: &str, fields: &Object) -> Option<String> {
    Some(match command {
        "snapshot" => snapshot_reply(store, fields),
        "event" => event_reply(store, fields),
        "save" => save_reply(store, fields),
        "delete" => delete_reply(store, fields),
        "undo" => undo_reply(store, fields),
        "redo" => redo_reply(store, fields),
        "reload" => reload_reply(store),
        _ => return None,
    })
}

fn dispatch_ics(store: &mut Store, command: &str, fields: &Object) -> Option<String> {
    Some(match command {
        "zones" => zones_reply(fields),
        "inspect_ics" => inspect_ics_reply(fields),
        "import_ics" => import_ics_reply(store, fields),
        "export_ics" => export_ics_reply(store, fields),
        "manifest" => manifest_json(),
        "audit" => audit_reply(store),
        "lock" => lock_reply(store, fields),
        _ => return None,
    })
}

fn dispatch_helpers(store: &Store, command: &str, fields: &Object) -> Option<String> {
    Some(match command {
        "parse_time" => parse_time_reply(fields),
        "parse_natural" => parse_natural_reply(fields),
        "list_templates" => templates_json(&load_templates(store)),
        "save_template" => save_template_reply(store, fields),
        "delete_template" => delete_template_reply(store, fields),
        "first_weekday" => first_weekday_reply(fields),
        _ => return dispatch_siblings(store, command, fields),
    })
}

fn parse_natural_reply(fields: &Object) -> String {
    let now = moment_field(fields, "now_day", "now_minute");
    encode_natural_draft(&parse_natural_event(
        text_field(fields, "text").unwrap_or(""),
        now.day,
        now.minute,
    ))
}

fn templates_json(list: &[EventTemplate]) -> String {
    format!("{{\"ok\":true,\"templates\":{}}}", encode_templates(list))
}

fn save_template_reply(store: &Store, fields: &Object) -> String {
    EventTemplate::from_fields(fields)
        .and_then(|tpl| upsert_template(store, tpl).ok())
        .map_or_else(|| error_json("save template failed"), |list| templates_json(&list))
}

fn delete_template_reply(store: &Store, fields: &Object) -> String {
    text_field(fields, "id")
        .and_then(|id| delete_template(store, id).ok())
        .map_or_else(|| error_json("delete template failed"), |list| templates_json(&list))
}

fn dispatch_siblings(store: &Store, command: &str, fields: &Object) -> Option<String> {
    Some(match command {
        "save_view" => save_sibling_reply(store, "calendar-view.json", fields),
        "load_view" => load_sibling_reply(store, "calendar-view.json"),
        "save_draft" => save_sibling_reply(store, "calendar-draft.json", fields),
        "load_draft" => load_sibling_reply(store, "calendar-draft.json"),
        "clear_draft" => clear_sibling_reply(store, "calendar-draft.json"),
        _ => return None,
    })
}

fn error_json(message: &str) -> String {
    format!("{{\"ok\":false,\"error\":{}}}", quote(message))
}

fn coded_error(code: &str, message: &str, revision: &str) -> String {
    format!(
        "{{\"ok\":false,\"code\":{},\"error\":{},\"revision\":{}}}",
        quote(code),
        quote(message),
        quote(revision)
    )
}

fn snapshot_reply(store: &mut Store, fields: &Object) -> String {
    let today = day_field(fields, "today").unwrap_or_else(|| fallback_moment().day);
    let chosen = day_field(fields, "chosen").unwrap_or(today);
    let first = integer_field(fields, "first_weekday").unwrap_or(0).rem_euclid(7) as u32;
    let week_days = integer_field(fields, "week_days").unwrap_or(7);
    let mode = text_field(fields, "mode").unwrap_or("");
    let query = text_field(fields, "query").unwrap_or("");
    let damaged = store.take_damaged();
    let view = ViewWindow {
        chosen,
        today,
        first_weekday: first,
        week_days,
        mode,
        query,
    };
    encode_snapshot(
        store.calendar(),
        view,
        store.can_undo(),
        store.can_redo(),
        damaged,
        store.revision(),
    )
}

fn event_reply(store: &Store, fields: &Object) -> String {
    let Some(id) = text_field(fields, "id") else {
        return error_json("missing id");
    };
    match store.calendar().find(id) {
        Some(event) => encode_event(event),
        None => error_json("not found"),
    }
}

fn save_reply(store: &mut Store, fields: &Object) -> String {
    if !store.matches_revision(text_field(fields, "if_match")) {
        return coded_error("CONFLICT", "stale revision", store.revision());
    }
    let Some(request) = SaveInput::from_fields(fields) else {
        return error_json("invalid save fields");
    };
    let actor = text_field(fields, "actor").unwrap_or("human");
    if let Some(blocked) = check_save_lock(store, &request, actor, fields) {
        return blocked;
    }
    let original = request
        .original_id
        .as_deref()
        .and_then(|id| store.calendar().find(id))
        .cloned();
    let event = build_event(&request, original.as_ref());
    let focus = focus_day(&event, original.as_ref(), &request);
    let conflicts = encode_conflicts(store.calendar(), &event, request.original_id.as_deref());
    if flag_field(fields, "dry_run").unwrap_or(false) {
        return format!(
            "{{\"ok\":true,\"dry_run\":true,\"effect\":\"mutate_local\",\"focus_day\":{},\"revision\":{},\"conflicts\":{conflicts}}}",
            focus.number(),
            quote(store.revision())
        );
    }
    let now = moment_field(fields, "now_day", "now_minute");
    let outcome = store.change_as(actor, "save", now, |calendar| {
        if let Some(previous) = original.as_ref().filter(|_| !request.all) {
            calendar.skip(&previous.id, request.occurrence_day);
        }
        calendar.put(event);
    });
    match outcome {
        Ok(()) => format!(
            "{{\"ok\":true,\"focus_day\":{},\"revision\":{},\"conflicts\":{conflicts}}}",
            focus.number(),
            quote(store.revision())
        ),
        Err(_) => error_json("save failed"),
    }
}

fn check_save_lock(store: &Store, request: &SaveInput, actor: &str, fields: &Object) -> Option<String> {
    let target_id = request.original_id.as_deref()?;
    let locked = store.is_human_locked(target_id, actor) && !flag_field(fields, "force").unwrap_or(false);
    locked.then(|| coded_error("HUMAN_LOCKED", "event is being edited by human", store.revision()))
}

fn delete_reply(store: &mut Store, fields: &Object) -> String {
    if !store.matches_revision(text_field(fields, "if_match")) {
        return coded_error("CONFLICT", "stale revision", store.revision());
    }
    let Some(id) = text_field(fields, "id") else {
        return error_json("missing id");
    };
    let actor = text_field(fields, "actor").unwrap_or("human");
    if store.is_human_locked(id, actor) && !flag_field(fields, "force").unwrap_or(false) {
        return coded_error("HUMAN_LOCKED", "event is being edited by human", store.revision());
    }
    let all = flag_field(fields, "all").unwrap_or(true);
    let occurrence = day_field(fields, "occurrence_day").unwrap_or_else(|| fallback_moment().day);
    if flag_field(fields, "dry_run").unwrap_or(false) {
        let exists = store.calendar().find(id).is_some();
        return format!(
            "{{\"ok\":true,\"dry_run\":true,\"effect\":\"mutate_local\",\"would_delete\":{exists},\"revision\":{}}}",
            quote(store.revision())
        );
    }
    let now = moment_field(fields, "now_day", "now_minute");
    let outcome = store.change_as(actor, "delete", now, |calendar| {
        if all {
            calendar.remove(id);
        } else {
            calendar.skip(id, occurrence);
        }
    });
    match outcome {
        Ok(()) => format!("{{\"ok\":true,\"revision\":{}}}", quote(store.revision())),
        Err(_) => error_json("delete failed"),
    }
}

fn undo_reply(store: &mut Store, fields: &Object) -> String {
    if !store.matches_revision(text_field(fields, "if_match")) {
        return coded_error("CONFLICT", "stale revision", store.revision());
    }
    let now = moment_field(fields, "now_day", "now_minute");
    match store.undo(now) {
        Ok(restored) => format!(
            "{{\"ok\":true,\"restored\":{restored},\"revision\":{}}}",
            quote(store.revision())
        ),
        Err(_) => error_json("undo failed"),
    }
}

fn redo_reply(store: &mut Store, fields: &Object) -> String {
    if !store.matches_revision(text_field(fields, "if_match")) {
        return coded_error("CONFLICT", "stale revision", store.revision());
    }
    let now = moment_field(fields, "now_day", "now_minute");
    match store.redo(now) {
        Ok(restored) => format!(
            "{{\"ok\":true,\"restored\":{restored},\"revision\":{}}}",
            quote(store.revision())
        ),
        Err(_) => error_json("redo failed"),
    }
}

fn reload_reply(store: &mut Store) -> String {
    let changed = store.reload();
    format!(
        "{{\"ok\":true,\"changed\":{changed},\"revision\":{}}}",
        quote(store.revision())
    )
}

fn audit_reply(store: &Store) -> String {
    format!("{{\"ok\":true,\"entries\":{}}}", encode_audit(store.audit_log()))
}

fn lock_reply(store: &mut Store, fields: &Object) -> String {
    store.lock_event(text_field(fields, "id").map(str::to_owned));
    "{\"ok\":true}".to_owned()
}

fn save_sibling_reply(store: &Store, filename: &str, fields: &Object) -> String {
    let Some(data) = text_field(fields, "state") else {
        return error_json("missing state");
    };
    match store.write_sibling(filename, data) {
        Ok(()) => "{\"ok\":true}".to_owned(),
        Err(_) => error_json("write failed"),
    }
}

fn load_sibling_reply(store: &Store, filename: &str) -> String {
    match store.read_sibling(filename) {
        Some(text) => format!("{{\"ok\":true,\"state\":{}}}", quote(&text)),
        None => "{\"ok\":true,\"state\":null}".to_owned(),
    }
}

fn clear_sibling_reply(store: &Store, filename: &str) -> String {
    store.remove_sibling(filename);
    "{\"ok\":true}".to_owned()
}

fn import_ics_reply(store: &mut Store, fields: &Object) -> String {
    if !store.matches_revision(text_field(fields, "if_match")) {
        return coded_error("CONFLICT", "stale revision", store.revision());
    }
    let Some(incoming) = load_external_calendar(fields) else {
        return error_json("not a calendar");
    };
    if incoming.events.is_empty() {
        return error_json("empty calendar");
    }
    let focus = incoming.events[0].when.touches().0;
    let count = incoming.events.len();
    if flag_field(fields, "dry_run").unwrap_or(false) {
        return format!(
            "{{\"ok\":true,\"dry_run\":true,\"effect\":\"mutate_local\",\"origin\":\"untrusted\",\
             \"count\":{count},\"focus_day\":{},\"revision\":{}}}",
            focus.number(),
            quote(store.revision())
        );
    }
    let actor = text_field(fields, "actor").unwrap_or("human");
    let now = moment_field(fields, "now_day", "now_minute");
    let outcome = store.change_as(actor, "import", now, |calendar| {
        incoming.events.into_iter().for_each(|event| calendar.put(event));
    });
    match outcome {
        Ok(()) => format!(
            "{{\"ok\":true,\"count\":{count},\"focus_day\":{},\"revision\":{}}}",
            focus.number(),
            quote(store.revision())
        ),
        Err(_) => error_json("save failed"),
    }
}

fn export_ics_reply(store: &Store, fields: &Object) -> String {
    let Some(path) = text_field(fields, "path") else {
        return error_json("missing path");
    };
    let now = moment_field(fields, "now_day", "now_minute");
    match store.export_copy(Path::new(path), now) {
        Ok(()) => "{\"ok\":true}".to_owned(),
        Err(_) => error_json("export failed"),
    }
}

fn parse_time_reply(fields: &Object) -> String {
    let text = text_field(fields, "text").unwrap_or("");
    match parse_minute(text) {
        Some(minute) => format!("{{\"ok\":true,\"minute\":{minute}}}"),
        None => "{\"ok\":true,\"minute\":null}".to_owned(),
    }
}

fn first_weekday_reply(fields: &Object) -> String {
    let locale = text_field(fields, "locale").unwrap_or("");
    format!("{{\"ok\":true,\"weekday\":{}}}", first_weekday(locale))
}

struct SaveInput {
    id: String,
    original_id: Option<String>,
    occurrence_day: Day,
    all: bool,
    title: String,
    place: String,
    notes: String,
    colour: String,
    when: When,
    repeat_choice: usize,
    repeat_end_day: Option<Day>,
}

impl SaveInput {
    fn from_fields(fields: &Object) -> Option<Self> {
        let id = text_field(fields, "id")?.to_owned();
        let all_day = flag_field(fields, "all_day").unwrap_or(false);
        let from_day = day_field(fields, "from_day")?;
        let to_day = day_field(fields, "to_day").unwrap_or(from_day);
        let when = if all_day {
            When::days(from_day, to_day)
        } else {
            let from_minute = integer_field(fields, "from_minute")?.clamp(0, 1_439) as u16;
            let to_minute = integer_field(fields, "to_minute")?.clamp(0, 1_439) as u16;
            When::times(Moment::new(from_day, from_minute)?, Moment::new(to_day, to_minute)?)
        };
        Some(Self {
            id,
            original_id: text_field(fields, "original_id")
                .filter(|s| !s.is_empty())
                .map(str::to_owned),
            occurrence_day: day_field(fields, "occurrence_day").unwrap_or(from_day),
            all: flag_field(fields, "all").unwrap_or(true),
            title: text_field(fields, "title").unwrap_or("").trim().to_owned(),
            place: text_field(fields, "place").unwrap_or("").trim().to_owned(),
            notes: text_field(fields, "notes").unwrap_or("").trim_end().to_owned(),
            colour: text_field(fields, "colour").unwrap_or("").trim().to_lowercase(),
            when,
            repeat_choice: integer_field(fields, "repeat_choice").unwrap_or(0).max(0) as usize,
            repeat_end_day: day_field(fields, "repeat_end_day"),
        })
    }
}

fn build_event(input: &SaveInput, original: Option<&Event>) -> Event {
    let mut event = match original {
        None => Event::new(&input.id, "", input.when),
        Some(previous) if input.all => {
            let mut moved = previous.clone();
            moved.move_all(input.occurrence_day, input.when);
            moved
        }
        Some(previous) => Event {
            id: input.id.clone(),
            when: input.when,
            repeat: None,
            skipped: Vec::new(),
            ..previous.clone()
        },
    };
    event.title = input.title.clone();
    event.place = input.place.clone();
    event.notes = input.notes.clone();
    event.colour = parse_colour(&input.colour);
    apply_repeat(&mut event, input, original.is_some());
    event
}

fn parse_colour(raw: &str) -> Colour {
    let trimmed = raw.trim();
    if trimmed.eq_ignore_ascii_case("amber") {
        return Colour::Orange;
    }
    if trimmed.eq_ignore_ascii_case("purple") {
        return Colour::Indigo;
    }
    Colour::named(trimmed).unwrap_or_default()
}

fn apply_repeat(event: &mut Event, input: &SaveInput, existed: bool) {
    let (known, last) = repeat_choice(event);
    let ends = input.repeat_end_day.map(|day| day.max(input.when.touches().0));
    let single_instance = existed && !input.all;
    if !single_instance && (input.repeat_choice, ends) != (known, last) && input.repeat_choice != CUSTOM_CHOICE {
        event.repeat = repeat_from_choice(input.repeat_choice, event.when.touches().0, ends);
        event.skipped.clear();
    }
}

fn focus_day(event: &Event, original: Option<&Event>, input: &SaveInput) -> Day {
    if original.is_some() && input.all {
        event
            .between(input.occurrence_day, input.occurrence_day.plus(366))
            .first()
            .map_or(input.occurrence_day, |when| when.touches().0)
    } else {
        event.when.touches().0
    }
}

fn day_field(fields: &Object, key: &str) -> Option<Day> {
    integer_field(fields, key).map(Day::from_number)
}

fn moment_field(fields: &Object, day_key: &str, minute_key: &str) -> Moment {
    let fallback = fallback_moment();
    let day = day_field(fields, day_key).unwrap_or(fallback.day);
    let minute = integer_field(fields, minute_key).map_or(fallback.minute, |value| value.clamp(0, 1_439) as u16);
    Moment::new(day, minute).unwrap_or(fallback)
}
