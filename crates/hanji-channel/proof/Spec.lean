module
prelude
public import Trusted.MirSemantics
public import Rules

@[expose] public section

namespace Spec

open Trusted.MirAst Trusted.MirSemantics Rules

def waitIsRight : List Nat → Nat → Prop
  | [before, isSetBack], wait =>
    1 ≤ wait ∧
      wait ≤ 60 ∧
      (isSetBack = 1 → wait = 1) ∧
      (isSetBack = 0 → before = 0 → wait = 1) ∧
      (isSetBack = 0 → 1 ≤ before → before * 2 ≤ 60 → wait = before * 2) ∧
      (isSetBack = 0 → 60 < before * 2 → wait = 60)
  | _, _ => False

def sendingIsRight : List Nat → Nat → Prop
  | [onTheWay, length], answer => answer = 1 ↔ onTheWay + length ≤ 262144
  | _, _ => False

def longestWait : Rule where
  path := "rust-path-v1::longest_wait"
  takes := [.number .i32, .truth]
  gives := .number .i32
  isRight := waitIsRight

def maySend : Rule where
  path := "rust-path-v1::may_send"
  takes := [.number .isize, .number .isize]
  gives := .truth
  isRight := sendingIsRight

noncomputable def specs : Specs :=
  ⟨fun _ _ => True, fun program => Keeps program longestWait ∧ Keeps program maySend⟩

end Spec

end
