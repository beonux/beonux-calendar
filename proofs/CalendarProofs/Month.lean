-- SPDX-License-Identifier: GPL-3.0-or-later

import CalendarProofs.Day

/-! # Month grids, weekday rotations and day clamping

Models of `Day::month_page`, `Day::from_number` and `Event::move_all` weekday shifts. -/

namespace Calendar

/-- A 42-day month page always covers every day of a 28- to 31-day month, regardless of which
weekday starts the week. -/
theorem month_page_covers_month (monthStart first offset : Int)
    (h_offset : 0 ≤ offset ∧ offset < 31) :
    weekStart monthStart first ≤ monthStart + offset ∧
      monthStart + offset < weekStart monthStart first + 42 := by
  have h := a_day_lies_in_its_week monthStart first
  omega

/-- Rotating a weekday by `shift` days and back by `-shift` recovers the original weekday. -/
def rotateWeekday (w shift : Int) : Int := (w + shift) % 7

theorem rotateWeekday_inv (w shift : Int) (hw : 0 ≤ w ∧ w < 7) :
    rotateWeekday (rotateWeekday w shift) (-shift) = w := by
  unfold rotateWeekday
  omega

/-- `Day::from_number` clamps any day number into `[firstDay, lastDay]`. -/
def clampDay (firstDay lastDay n : Int) : Int :=
  if n < firstDay then firstDay else if lastDay < n then lastDay else n

/-- Clamping always stays inside the valid calendar range. -/
theorem clampDay_bounds (firstDay lastDay n : Int) (order : firstDay ≤ lastDay) :
    firstDay ≤ clampDay firstDay lastDay n ∧ clampDay firstDay lastDay n ≤ lastDay := by
  unfold clampDay
  split <;> try split
  all_goals omega

/-- Clamping is idempotent: clamping a clamped day changes nothing. -/
theorem clampDay_idempotent (firstDay lastDay n : Int) (order : firstDay ≤ lastDay) :
    clampDay firstDay lastDay (clampDay firstDay lastDay n) = clampDay firstDay lastDay n := by
  unfold clampDay
  split <;> try split
  all_goals (try split) <;> try split
  all_goals omega

/-- Clamping preserves chronological order. -/
theorem clampDay_mono (firstDay lastDay a b : Int) (order : firstDay ≤ lastDay) (hab : a ≤ b) :
    clampDay firstDay lastDay a ≤ clampDay firstDay lastDay b := by
  unfold clampDay
  split <;> try split <;> try split <;> try split
  all_goals omega

end Calendar
