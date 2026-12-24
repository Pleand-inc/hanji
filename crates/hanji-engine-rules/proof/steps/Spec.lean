module
prelude
public import Trusted.MirSemantics
public import Rules
public import RulesInV2

@[expose] public section

namespace Class

def bell : Nat := 2
def cancel : Nat := 3
def escape : Nat := 4
def backslash : Nat := 12
def high : Nat := 14

end Class

namespace State

def text : Nat := 0
def escape : Nat := 1
def osc : Nat := 7
def oscEscape : Nat := 8
def dcs : Nat := 9
def dcsEscape : Nat := 10
def ignoredString : Nat := 11

end State

namespace Action

def nothing : Nat := 0
def print : Nat := 1
def beginEscape : Nat := 3
def put : Nat := 11
def endOsc : Nat := 12
def endDcs : Nat := 13

end Action

namespace Spec

open Trusted.MirAst Trusted.MirSemantics Rules

def agree (first second : Bool) : Bool := first == second

def implies (first second : Bool) : Bool := !first || second

def isInsideAString (state : Nat) : Bool :=
  state == State.osc || state == State.dcs || state == State.ignoredString

def afterAnEscape (state : Nat) : Nat :=
  if state == State.osc then State.oscEscape
  else if state == State.dcs then State.dcsEscape
  else State.escape

def endsAnOsc (state byteClass : Nat) : Bool :=
  (state == State.osc && byteClass == Class.bell) ||
    (state == State.oscEscape && byteClass == Class.backslash)

def endsADcs (state byteClass : Nat) : Bool :=
  state == State.dcsEscape && byteClass == Class.backslash

def nextStateIsRight : List Nat → Nat → Bool
  | [state, byteClass], next =>
    implies (byteClass == Class.escape) (next == afterAnEscape state) &&
      implies (byteClass == Class.cancel) (next == State.text) &&
      implies (byteClass == Class.high && !isInsideAString state) (next == State.text)
  | _, _ => false

def actionIsRight : List Nat → Nat → Bool
  | [state, byteClass], action =>
    implies (byteClass == Class.escape) (action == Action.beginEscape) &&
      implies (byteClass == Class.cancel) (action == Action.nothing) &&
      implies (byteClass == Class.high && !isInsideAString state) (action == Action.print) &&
      agree (action == Action.endOsc) (endsAnOsc state byteClass) &&
      agree (action == Action.endDcs) (endsADcs state byteClass) &&
      implies (isInsideAString state && !endsAnOsc state byteClass)
        (action == Action.nothing || action == Action.beginEscape || action == Action.put)
  | _, _ => false

def nextState : Rule where
  path := "rust-path-v1::next_state"
  takes := [.oneOf 12, .oneOf 15]
  gives := .oneOf 12
  isRight := fun args result => nextStateIsRight args result = true

def actionOf : Rule where
  path := "rust-path-v1::action_of"
  takes := [.oneOf 12, .oneOf 15]
  gives := .oneOf 14
  isRight := fun args result => actionIsRight args result = true

noncomputable def specs : SpecsV2 :=
  ⟨fun _ _ => True, fun program =>
    RulesInV2.Keeps program nextState ∧ RulesInV2.Keeps program actionOf⟩

end Spec

end
