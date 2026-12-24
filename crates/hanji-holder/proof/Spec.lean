module
prelude
public import Trusted.MirSemantics
public import Rules

@[expose] public section

namespace Spec

open Trusted.MirAst Trusted.MirSemantics Rules

def inputIsRight : List Nat → Nat → Prop
  | [waiting, more], answer => answer = 1 ↔ waiting + more ≤ 4194304
  | _, _ => False

def placeIsRight : List Nat → Nat → Prop
  | [placeFrom1, tabs], answer => answer = 1 ↔ (1 ≤ placeFrom1 ∧ placeFrom1 ≤ tabs)
  | _, _ => False

def inputFits : Rule where
  path := "rust-path-v1::input_fits"
  takes := [.number .isize, .number .isize]
  gives := .truth
  isRight := inputIsRight

def isAPlace : Rule where
  path := "rust-path-v1::is_a_place"
  takes := [.number .isize, .number .isize]
  gives := .truth
  isRight := placeIsRight

noncomputable def specs : Specs :=
  ⟨fun _ _ => True, fun program => Keeps program inputFits ∧ Keeps program isAPlace⟩

end Spec

end
