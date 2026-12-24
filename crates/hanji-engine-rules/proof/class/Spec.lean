module
prelude
public import Trusted.MirSemantics
public import Rules
public import RulesInV2

@[expose] public section

namespace Spec

open Trusted.MirAst Trusted.MirSemantics Rules

def bell : Nat := 2
def cancel : Nat := 3
def escape : Nat := 4
def backslash : Nat := 12
def high : Nat := 14

def agree (first second : Bool) : Bool := first == second

def classIsRight : List Nat → Nat → Bool
  | [byte], found =>
    agree (found == escape) (byte == 0x1B) &&
      agree (found == cancel) (byte == 0x18 || byte == 0x1A) &&
      agree (found == bell) (byte == 0x07) &&
      agree (found == backslash) (byte == 0x5C) &&
      agree (found == high) (Nat.ble 0x80 byte)
  | _, _ => false

def classOf : Rule where
  path := "rust-path-v1::class_of"
  takes := [.number .i8]
  gives := .oneOf 15
  isRight := fun args result => classIsRight args result = true

noncomputable def specs : SpecsV2 :=
  ⟨fun _ _ => True, fun program => RulesInV2.Keeps program classOf⟩

end Spec

end
