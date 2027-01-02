-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
-- SPDX-License-Identifier: MIT OR Apache-2.0

module
prelude
public import Trusted.MirSemantics

@[expose] public section

namespace Spec

open Trusted.MirAst Trusted.MirSemantics

/-- `id` is the number Anneal gave the function called `name`. -/
def Named (program : Program) (name : String) (id : Nat) : Prop :=
  ∃ body, Trusted.MirSemantics.getElem? program.bodies id = some body ∧
    body.identity = name

/-- Given `args`, function `id` returns `result`. -/
def Returns (program : Program) (id : Nat) (args : List Val) (result : Val) : Prop :=
  Behavior (entryProgForBody program id) { args := args }
    (.returned ⟨result, ⟨[]⟩⟩)

/-- The `i64` that these bits are. Every `i64` is one of them. -/
noncomputable def word (bits : BitVec 128) : ScalarVal := ⟨.i64, true, truncateBits .i64 bits⟩

/-- For all moments, also those before 1970, `is_due` answers yes exactly when
`start` lies strictly after `after` and at or before `stop`. -/
def tells (program : Program) : Prop :=
  ∃ id, Named program "rust-path-v1::is_due" id ∧
    ∀ start after stop : BitVec 128,
      ∃ yes : Bool,
        Returns program id [.scalar (word start), .scalar (word after), .scalar (word stop)]
          (.bool yes) ∧
        (yes = true ↔ decodeScalar (word after) < decodeScalar (word start) ∧
          decodeScalar (word start) ≤ decodeScalar (word stop))

/-- What Anneal must establish. Nothing is asked of callers for safety. -/
def specs : Specs := ⟨fun _ _ => True, tells⟩

end Spec

end
