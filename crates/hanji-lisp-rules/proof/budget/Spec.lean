module
prelude
public import Trusted.MirSemantics
public import Rules

@[expose] public section

namespace Spec

open Trusted.MirAst Trusted.MirSemantics Rules

def fitsIsRight : List Nat → Nat → Prop
  | [used, cost, limit], answer => answer = 1 ↔ used + cost ≤ limit
  | _, _ => False

def afterIsRight : List Nat → Nat → Prop
  | [used, cost], sum =>
    (used + cost ≤ 18446744073709551615 → sum = used + cost) ∧
      (18446744073709551615 < used + cost → sum = 18446744073709551615)
  | _, _ => False

def fits : Rule where
  path := "rust-path-v1::fits"
  takes := [.number .isize, .number .isize, .number .isize]
  gives := .truth
  isRight := fitsIsRight

def after : Rule where
  path := "rust-path-v1::after"
  takes := [.number .isize, .number .isize]
  gives := .number .isize
  isRight := afterIsRight

noncomputable def specs : Specs :=
  ⟨fun _ _ => True, fun program => Keeps program fits ∧ Keeps program after⟩

end Spec

end
