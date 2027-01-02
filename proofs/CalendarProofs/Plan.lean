-- SPDX-License-Identifier: GPL-3.0-or-later

/-! # A place in a plan covers nothing

A model of `first_free` in `core/src/free.rs`, written by hand from the code. Minutes are whole
numbers. A piece of time is its first minute and the one after its last. -/

namespace Plan

/-- One turn of the loop: a taken piece that is met pushes the place behind it. -/
def step (long start : Int) (piece : Int × Int) : Int :=
  if piece.1 < start + long ∧ start < piece.2 then piece.2 else start

/-- `first_free(taken, start, long)`. -/
def firstFree (long : Int) : List (Int × Int) → Int → Int
  | [], start => start
  | piece :: rest, start => firstFree long rest (step long start piece)

/-- This much time from `start` on lies beside the piece. -/
def Beside (long start : Int) (piece : Int × Int) : Prop :=
  piece.2 ≤ start ∨ start + long ≤ piece.1

theorem step_never_goes_back (long start : Int) (piece : Int × Int) :
    start ≤ step long start piece := by
  unfold step
  split <;> omega

/-- The place is never before the minute from which it is looked for. -/
theorem first_free_is_not_before_its_start (long : Int) : ∀ taken start,
    start ≤ firstFree long taken start := by
  intro taken
  induction taken with
  | nil => intro start; exact Int.le_refl _
  | cons piece rest ih =>
    intro start
    exact Int.le_trans (step_never_goes_back long start piece) (ih _)

/-- Once the first piece of a sorted list begins behind the place, nothing moves it any more. -/
theorem first_free_stays (long : Int) : ∀ (taken : List (Int × Int)) (start : Int),
    (∀ piece ∈ taken, start + long ≤ piece.1) → firstFree long taken start = start := by
  intro taken
  induction taken with
  | nil => intro start _; rfl
  | cons piece rest ih =>
    intro start behind
    have here := behind piece (List.mem_cons_self ..)
    have same : step long start piece = start := by
      unfold step
      split <;> omega
    rw [firstFree, same]
    exact ih start fun other h => behind other (List.mem_cons_of_mem _ h)

/-- **A place covers nothing.** The pieces are sorted by their first minute, as in the code. -/
theorem first_free_covers_nothing (long : Int) : ∀ (taken : List (Int × Int)) (start : Int),
    taken.Pairwise (fun earlier later => earlier.1 ≤ later.1) →
    ∀ piece ∈ taken, Beside long (firstFree long taken start) piece := by
  intro taken
  induction taken with
  | nil => intro start _ piece h; cases h
  | cons first rest ih =>
    intro start sorted piece h
    have order := List.pairwise_cons.mp sorted
    cases h with
    | tail _ h => exact ih _ order.2 piece h
    | head =>
      rw [firstFree]
      by_cases behind : start + long ≤ first.1
      · -- The list is sorted, so every other piece begins behind the place as well.
        have same : step long start first = start := by
          unfold step
          split <;> omega
        rw [same, first_free_stays long rest start fun other h =>
          Int.le_trans behind (order.1 other h)]
        exact Or.inr behind
      · left
        have past : first.2 ≤ step long start first := by
          unfold step
          split <;> omega
        exact Int.le_trans past (first_free_is_not_before_its_start long rest _)

/-- **It is the first one.** Every minute before it, from the start on, would cover something. -/
theorem first_free_is_the_first (long : Int) :
    ∀ (taken : List (Int × Int)) (start other : Int),
    start ≤ other → (∀ piece ∈ taken, Beside long other piece) →
    firstFree long taken start ≤ other := by
  intro taken
  induction taken with
  | nil => intro start other after _; exact after
  | cons piece rest ih =>
    intro start other after free
    rw [firstFree]
    refine ih _ other ?_ fun one h => free one (List.mem_cons_of_mem _ h)
    have here := free piece (List.mem_cons_self ..)
    unfold Beside at here
    unfold step
    split <;> omega

end Plan
