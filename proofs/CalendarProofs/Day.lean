-- SPDX-License-Identifier: GPL-3.0-or-later

/-! # Days, weeks and months

A model of the sums in `core/src/day.rs`, written by hand from the code. -/

namespace Calendar

/-- `Day::weekday`: from 0 for Monday to 6 for Sunday. -/
def weekday (day : Int) : Int := (day + 3) % 7

/-- `Day::week_start`: the first day of the week, when weeks begin on `first`. -/
def weekStart (day first : Int) : Int := day - (weekday day + 7 - first % 7) % 7

/-- A week begins on the day of the week that the person chose. -/
theorem a_week_begins_on_its_first_day (day first : Int) (h : 0 ≤ first ∧ first < 7) :
    weekday (weekStart day first) = first := by
  unfold weekStart weekday
  omega

/-- A day lies in the week that is shown for it. -/
theorem a_day_lies_in_its_week (day first : Int) :
    weekStart day first ≤ day ∧ day < weekStart day first + 7 := by
  unfold weekStart
  omega

/-- The days of a year before this month, when a year begins in March. -/
def before (month : Nat) : Nat := (153 * month + 2) / 5

/-- The month in which this day of the year lies. -/
def monthOf (left : Nat) : Nat := (5 * left + 2) / 153

/-- `Day::new`, then `Day::date`: every day finds its month again. -/
theorem the_month_comes_back (month day : Nat) (h : month < 12) (inside : before month + day < before (month + 1)) :
    monthOf (before month + day) = month := by
  unfold before at inside
  unfold before monthOf
  omega

/-- The days before this year of an age of 400 years. -/
def beforeYear (year : Nat) : Nat := 365 * year + year / 4 - year / 100

/-- The next year begins after 365 or 366 days, so no day is skipped or counted twice. -/
theorem years_follow_each_other (year : Nat) :
    beforeYear year + 365 ≤ beforeYear (year + 1) ∧ beforeYear (year + 1) ≤ beforeYear year + 366 := by
  unfold beforeYear
  omega

end Calendar
