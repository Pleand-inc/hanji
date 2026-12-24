module
prelude
public import Trusted.MirSemantics
public import Rules

@[expose] public section

namespace Spec

open Trusted.MirAst Trusted.MirSemantics Rules

def countIsRight : List Nat → Nat → Prop
  | [asked, limit], count =>
    count ≤ limit ∧
      (asked = 0 → 1 ≤ limit → count = 1) ∧
      (1 ≤ asked → asked ≤ limit → count = asked) ∧
      (limit ≤ asked → count = limit)
  | _, _ => False

def boundedCount : Rule where
  path := "rust-path-v1::bounded_count"
  takes := [.number .i16, .number .i16]
  gives := .number .i16
  isRight := countIsRight

noncomputable def specs : Specs :=
  ⟨fun _ _ => True, fun program => Keeps program boundedCount⟩

end Spec

end
