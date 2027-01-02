// SPDX-License-Identifier: MIT OR Apache-2.0

//! The one decision that says whether two half-open minute spans overlap. It needs nothing else, so
//! that Anneal can read this file by itself.

/// Whether `[from_a, to_a)` overlaps `[from_b, to_b)`.
pub(crate) const fn overlaps(from_a: i64, to_a: i64, from_b: i64, to_b: i64) -> bool {
    (from_a < to_b) & (from_b < to_a)
}
