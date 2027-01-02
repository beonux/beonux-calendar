// SPDX-License-Identifier: GPL-3.0-or-later
//! Mouse drag-to-create and touch tap-to-create gesture wiring for the hours grid.

use std::cell::Cell;
use std::rc::Rc;

use beonux_calendar_core::{Day, Moment};
use gtk::prelude::*;

use crate::week::{Add, HOUR};

/// Mouse clicks or drags create an event; with a finger, a swipe scrolls and a tap creates an event.
pub(crate) fn bind_drag_create(hours: &gtk::Overlay, day: Rc<Cell<Day>>, add: Add) {
    bind_mouse_drag(hours, day.clone(), add.clone());
    bind_touch_tap(hours, day, add);
}

fn bind_mouse_drag(hours: &gtk::Overlay, day: Rc<Cell<Day>>, add: Add) {
    let drag = gtk::GestureDrag::new();
    drag.set_button(1);
    drag.connect_begin(|drag, seq| {
        if is_touch_event(drag, seq) {
            drag.set_state(gtk::EventSequenceState::Denied);
        }
    });
    let start_y = Rc::new(Cell::new(0.0_f64));
    let begin_y = start_y.clone();
    drag.connect_drag_begin(move |_, _, y| begin_y.set(y));
    drag.connect_drag_end(move |drag, _, dy| {
        let seq = drag.last_updated_sequence();
        if is_touch_event(drag, seq.as_ref()) || is_denied(drag, seq.as_ref()) {
            return;
        }
        let (from, to) = drag_span(day.get(), start_y.get(), dy);
        add(from, to);
    });
    hours.add_controller(drag);
}

fn bind_touch_tap(hours: &gtk::Overlay, day: Rc<Cell<Day>>, add: Add) {
    let tap = gtk::GestureClick::new();
    tap.set_touch_only(true);
    let origin = Rc::new(Cell::new((0.0_f64, 0.0_f64)));
    let press_origin = origin.clone();
    tap.connect_pressed(move |_, _, x, y| press_origin.set((x, y)));
    tap.connect_released(move |tap, _, x, y| {
        let seq = tap.last_updated_sequence();
        let (x0, y0) = origin.get();
        if is_denied(tap, seq.as_ref()) || (x - x0).hypot(y - y0) >= 12.0 {
            return;
        }
        let (from, to) = tap_span(day.get(), y);
        add(from, to);
    });
    hours.add_controller(tap);
}

pub(crate) fn drag_span(day: Day, y0: f64, dy: f64) -> (Moment, Moment) {
    let (top, bottom) = if dy >= 0.0 { (y0, y0 + dy) } else { (y0 + dy, y0) };
    let start = ((top as i32 * 2 / HOUR).clamp(0, 47) * 30) as u16;
    let from = Moment::new(day, start).expect("clamped half-hour fits in a day");
    let span = if dy.abs() < 12.0 {
        60
    } else {
        let end_q = ((bottom as i32 * 4 / HOUR).clamp(1, 96) * 15) as i64;
        (end_q - i64::from(start)).max(30)
    };
    (from, from.plus(span))
}

pub(crate) fn tap_span(day: Day, y: f64) -> (Moment, Moment) {
    let start = ((y as i32 * 2 / HOUR).clamp(0, 47) * 30) as u16;
    let from = Moment::new(day, start).expect("clamped half-hour fits in a day");
    (from, from.plus(60))
}

fn is_touch_event(gesture: &impl IsA<gtk::Gesture>, seq: Option<&gtk::gdk::EventSequence>) -> bool {
    if seq.is_some() {
        return true;
    }
    let Some(event) = gesture.last_event(seq) else {
        return false;
    };
    is_touch_kind(event.event_type(), event.device().map(|d| d.source()))
}

fn is_touch_kind(kind: gtk::gdk::EventType, source: Option<gtk::gdk::InputSource>) -> bool {
    matches!(
        kind,
        gtk::gdk::EventType::TouchBegin
            | gtk::gdk::EventType::TouchUpdate
            | gtk::gdk::EventType::TouchEnd
            | gtk::gdk::EventType::TouchCancel
    ) || source == Some(gtk::gdk::InputSource::Touchscreen)
}

fn is_denied(gesture: &impl IsA<gtk::Gesture>, seq: Option<&gtk::gdk::EventSequence>) -> bool {
    seq.is_some_and(|s| gesture.sequence_state(s) == gtk::EventSequenceState::Denied)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drag_and_tap_spans_snap_and_clamp_both_directions() {
        let day = Day::new(2027, 1, 4).unwrap();
        let at = |m| Moment::new(day, m).unwrap();
        // Short click defaults to 1 hour.
        assert_eq!(drag_span(day, f64::from(9 * HOUR), 4.0), (at(540), at(600)));
        // Downward drag snaps end to quarter-hour.
        assert_eq!(
            drag_span(day, f64::from(9 * HOUR), f64::from(2 * HOUR)),
            (at(540), at(660))
        );
        // Upward drag flips top and bottom cleanly.
        assert_eq!(
            drag_span(day, f64::from(11 * HOUR), -f64::from(HOUR)),
            (at(600), at(660))
        );
        // Tiny drag over threshold keeps minimum 30 minutes.
        assert_eq!(drag_span(day, f64::from(9 * HOUR), 13.0), (at(540), at(570)));
        // Tap creates a 1-hour span clamped to day bounds.
        assert_eq!(tap_span(day, -50.0), (at(0), at(60)));
        assert_eq!(
            tap_span(day, f64::from(30 * HOUR)),
            (at(23 * 60 + 30), at(23 * 60 + 30).plus(60))
        );
        // Touch classification covers all touch event types and touchscreen devices.
        for kind in [
            gtk::gdk::EventType::TouchBegin,
            gtk::gdk::EventType::TouchUpdate,
            gtk::gdk::EventType::TouchEnd,
            gtk::gdk::EventType::TouchCancel,
        ] {
            assert!(is_touch_kind(kind, None));
        }
        assert!(is_touch_kind(
            gtk::gdk::EventType::ButtonPress,
            Some(gtk::gdk::InputSource::Touchscreen)
        ));
        assert!(!is_touch_kind(
            gtk::gdk::EventType::ButtonPress,
            Some(gtk::gdk::InputSource::Mouse)
        ));
    }
}
