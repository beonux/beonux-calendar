-- SPDX-License-Identifier: GPL-3.0-or-later

/-! # Events that overlap stand beside each other

A model of `core/src/lanes.rs`, written by hand from the code. `free i` is the minute at
which lane `i` of the group is free again, and `count` says how many lanes there are. -/

namespace Calendar

/-- `free.iter().position(|&end| end <= from).unwrap_or(free.len())`: the first lane that is
free at this minute, or a new one behind the last. -/
def pick (free : Nat → Int) (start : Int) : Nat → Nat
  | 0 => 0
  | n + 1 =>
    if pick free start n < n then pick free start n
    else if free n ≤ start then n else n + 1

/-- The lane is one of those that are there and free, or a new one. -/
theorem pick_is_free_or_new (free : Nat → Int) (start : Int) : ∀ n,
    pick free start n ≤ n ∧ (pick free start n < n → free (pick free start n) ≤ start) := by
  intro n
  induction n with
  | zero => exact ⟨Nat.le_refl _, fun h => absurd h (Nat.not_lt_zero _)⟩
  | succ n ih =>
    rw [pick]
    split
    · rename_i old
      exact ⟨by omega, fun _ => ih.2 old⟩
    · split
      · rename_i now
        exact ⟨by omega, fun _ => now⟩
      · exact ⟨Nat.le_refl _, fun h => absurd h (Nat.lt_irrefl _)⟩

/-- An event that has its lane, with the minute it begins at and the first one after it. -/
structure Placed where
  lane : Nat
  start : Int
  stop : Int

/-- What holds for a group, its newest event first. -/
structure Good (count : Nat) (free : Nat → Int) (group : List Placed) : Prop where
  lane : ∀ a ∈ group, a.lane < count
  free : ∀ a ∈ group, a.stop ≤ free a.lane
  apart : group.Pairwise fun later earlier => later.lane = earlier.lane → earlier.stop ≤ later.start

/-- It holds for a group without events. -/
theorem good_at_first (free : Nat → Int) : Good 0 free [] where
  lane := by intro a h; cases h
  free := by intro a h; cases h
  apart := List.Pairwise.nil

/-- One more turn of the loop keeps it: two events in one lane never overlap. -/
theorem good_after_each {count : Nat} {free : Nat → Int} {group : List Placed} {start stop : Int}
    (good : Good count free group) (long : start < stop) :
    Good (max count (pick free start count + 1))
      (fun i => if i = pick free start count then stop else free i)
      (⟨pick free start count, start, stop⟩ :: group) := by
  have picked := pick_is_free_or_new free start count
  -- Whatever stands in the chosen lane is over when the new event begins.
  have over : ∀ a ∈ group, pick free start count = a.lane → a.stop ≤ start := by
    intro a h same
    have inside := good.lane a h
    have until_free := good.free a h
    rw [← same] at inside until_free
    exact Int.le_trans until_free (picked.2 inside)
  refine ⟨?_, ?_, List.Pairwise.cons over good.apart⟩
  · intro a h
    cases h with
    | head => exact Nat.lt_of_lt_of_le (Nat.lt_succ_self _) (Nat.le_max_right _ _)
    | tail _ h => have := good.lane a h; omega
  · intro a h
    cases h with
    | head => simp
    | tail _ h =>
      show a.stop ≤ if a.lane = pick free start count then stop else free a.lane
      split
      · rename_i same
        have := over a h same.symm
        omega
      · exact good.free a h

/-- A new group begins when every lane is free. Everything before it is over then, and as
events come sorted by their beginning, nothing of the new group touches it. -/
theorem a_new_group_touches_nothing {count : Nat} {free : Nat → Int} {group : List Placed} {start : Int}
    (good : Good count free group) (all_free : ∀ i < count, free i ≤ start) :
    ∀ a ∈ group, a.stop ≤ start :=
  fun a h => Int.le_trans (good.free a h) (all_free a.lane (good.lane a h))

end Calendar
