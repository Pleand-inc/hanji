module
prelude
public import Trusted.MirSemantics
public import Rules

@[expose] public section

namespace Spec

open Trusted.MirAst Trusted.MirSemantics Rules

def parameterIsRight : List Nat → Nat → Prop
  | [value, digit], after =>
    value ≤ after ∧
      after ≤ 65535 ∧
      (9 < digit → after = value) ∧
      (digit ≤ 9 → value * 10 + digit ≤ 65535 → after = value * 10 + digit) ∧
      (digit ≤ 9 → 65535 < value * 10 + digit → after = 65535)
  | _, _ => False

def forwardIsRight : List Nat → Nat → Prop
  | [place, count, last], after =>
    after ≤ last ∧
      (place + count ≤ last → after = place + count) ∧
      (last < place + count → after = last)
  | _, _ => False

def backIsRight : List Nat → Nat → Prop
  | [place, count, first], after =>
    first ≤ after ∧
      (first + count ≤ place → after + count = place) ∧
      (place < first + count → after = first)
  | _, _ => False

def fitsIsRight : List Nat → Nat → Prop
  | [held, added, limit], answer => answer = 1 ↔ held + added ≤ limit
  | _, _ => False

def changedIsRight : List Nat → Nat → Prop
  | [row, reader, present], answer => answer = 1 ↔ (reader < row ∨ present < reader)
  | _, _ => False

def parameterAfter : Rule where
  path := "rust-path-v1::parameter_after"
  takes := [.number .i16, .number .i16]
  gives := .number .i16
  isRight := parameterIsRight

def forwardWithin : Rule where
  path := "rust-path-v1::forward_within"
  takes := [.number .i16, .number .i16, .number .i16]
  gives := .number .i16
  isRight := forwardIsRight

def backWithin : Rule where
  path := "rust-path-v1::back_within"
  takes := [.number .i16, .number .i16, .number .i16]
  gives := .number .i16
  isRight := backIsRight

def fits : Rule where
  path := "rust-path-v1::fits"
  takes := [.number .isize, .number .isize, .number .isize]
  gives := .truth
  isRight := fitsIsRight

def changedSince : Rule where
  path := "rust-path-v1::changed_since"
  takes := [.number .i64, .number .i64, .number .i64]
  gives := .truth
  isRight := changedIsRight

noncomputable def specs : Specs :=
  ⟨fun _ _ => True, fun program =>
    Keeps program parameterAfter ∧
      Keeps program forwardWithin ∧
      Keeps program backWithin ∧
      Keeps program fits ∧
      Keeps program changedSince⟩

end Spec

end
