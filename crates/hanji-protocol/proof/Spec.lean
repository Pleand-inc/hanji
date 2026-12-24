module
prelude
public import Trusted.MirSemantics
public import Rules

@[expose] public section

namespace Spec

open Trusted.MirAst Trusted.MirSemantics Rules

def lengthIsRight : List Nat → Nat → Prop
  | [named], answer => answer = 1 ↔ (1 ≤ named ∧ named ≤ 1048576)
  | _, _ => False

def drawerIsRight : List Nat → Nat → Prop
  | [share, rowsOfTheTab], drawer =>
    drawer ≤ rowsOfTheTab ∧
      (rowsOfTheTab < 2 → drawer = 0) ∧
      (2 ≤ rowsOfTheTab → 1 ≤ drawer ∧ drawer < rowsOfTheTab) ∧
      (1 ≤ share → share < rowsOfTheTab → drawer = share)
  | _, _ => False

def isALength : Rule where
  path := "rust-path-v1::is_a_length"
  takes := [.number .isize]
  gives := .truth
  isRight := lengthIsRight

def rowsOfADrawer : Rule where
  path := "rust-path-v1::rows_of_a_drawer"
  takes := [.number .i16, .number .i16]
  gives := .number .i16
  isRight := drawerIsRight

noncomputable def specs : Specs :=
  ⟨fun _ _ => True, fun program => Keeps program isALength ∧ Keeps program rowsOfADrawer⟩

end Spec

end
