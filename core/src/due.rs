// SPDX-License-Identifier: MIT OR Apache-2.0

//! The one decision that says when a task begins inside a notification window. It needs nothing
//! else, so that Anneal can read this file by itself.

/// Whether a task starting at `start` is announced when checking `(after, until]`: strictly after
/// the last check and at or before `until`.
pub(crate) const fn is_due(start: i64, after: i64, until: i64) -> bool {
    (after < start) & (start <= until)
}
