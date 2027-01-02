-- SPDX-License-Identifier: GPL-3.0-or-later

import CalendarProofs.Plan

/-! # Notification windows and half-open interval overlap

Models of `core/src/due.rs` (`is_due`) and `core/src/overlap.rs` (`overlaps`),
connecting them to `Plan.Beside` in `proofs/CalendarProofs/Plan.lean`. -/

namespace Calendar

/-- `due::is_due`: a task starting at `start` is announced in `(after, stop]`. -/
def isDue (start after stop : Int) : Prop :=
  after < start ∧ start ≤ stop

/-- Consecutive polling windows `(a, b]` and `(b, c]` cover `(a, c]` without skipping a minute. -/
theorem isDue_partition (t a b c : Int) (hab : a ≤ b) (hbc : b ≤ c) :
    isDue t a c ↔ isDue t a b ∨ isDue t b c := by
  unfold isDue
  omega

/-- Consecutive polling windows `(a, b]` and `(b, c]` never announce the same task twice. -/
theorem isDue_disjoint (t a b c : Int) : ¬ (isDue t a b ∧ isDue t b c) := by
  unfold isDue
  omega

/-- `overlap::overlaps`: whether `[fromA, toA)` shares a minute with `[fromB, toB)`. -/
def overlaps (fromA toA fromB toB : Int) : Prop :=
  fromA < toB ∧ fromB < toA

/-- Overlap is symmetric. -/
theorem overlaps_symm (a1 a2 b1 b2 : Int) :
    overlaps a1 a2 b1 b2 ↔ overlaps b1 b2 a1 a2 := by
  unfold overlaps
  omega

/-- A span ending at or before another begins does not overlap it. -/
theorem overlaps_before_false (a1 a2 b1 b2 : Int) (before : a2 ≤ b1) :
    ¬ overlaps a1 a2 b1 b2 := by
  unfold overlaps
  omega

/-- Touching spans `[a, b)` and `[b, c)` do not overlap. -/
theorem overlaps_adjacent_false (a b c : Int) : ¬ overlaps a b b c := by
  unfold overlaps
  omega

/-- Two empty spans never overlap. -/
theorem overlaps_empty_self_false (a b : Int) : ¬ overlaps a a b b := by
  unfold overlaps
  omega

/-- A span lies beside a piece exactly when it does not overlap that piece. -/
theorem not_beside_iff_overlaps (long start : Int) (piece : Int × Int) :
    ¬ Plan.Beside long start piece ↔ overlaps start (start + long) piece.1 piece.2 := by
  unfold Plan.Beside overlaps
  omega

end Calendar
