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

/-- For all four signed 64-bit minutes, `overlaps` answers yes exactly when
`[from_a, to_a)` and `[from_b, to_b)` share at least one instant. -/
def tells (program : Program) : Prop :=
  ∃ id, Named program "rust-path-v1::overlaps" id ∧
    ∀ fromA toA fromB toB : BitVec 128,
      ∃ yes : Bool,
        Returns program id
          [.scalar (word fromA), .scalar (word toA), .scalar (word fromB), .scalar (word toB)]
          (.bool yes) ∧
        (yes = true ↔ decodeScalar (word fromA) < decodeScalar (word toB) ∧
          decodeScalar (word fromB) < decodeScalar (word toA))

/-- What Anneal must establish. Nothing is asked of callers for safety. -/
def specs : Specs := ⟨fun _ _ => True, tells⟩

end Spec

end
