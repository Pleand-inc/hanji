module
prelude
public import Trusted.MirSemantics
public import Rules

@[expose] public section

namespace Purpose

def loading : Nat := 0
def building : Nat := 1
def running : Nat := 2

end Purpose

namespace Group

def everywhere : Nat := 0
def loading : Nat := 1
def building : Nat := 2
def running : Nat := 3
def loadingAndRunning : Nat := 4
def buildingAndRunning : Nat := 5

end Group

namespace Spec

open Trusted.MirAst Trusted.MirSemantics Rules

def isNamedBy (group purpose : Nat) : Bool :=
  group == Group.everywhere ||
    (purpose == Purpose.loading &&
      (group == Group.loading || group == Group.loadingAndRunning)) ||
    (purpose == Purpose.building &&
      (group == Group.building || group == Group.buildingAndRunning)) ||
    (purpose == Purpose.running &&
      (group == Group.running || group == Group.loadingAndRunning ||
        group == Group.buildingAndRunning))

def allowedIsRight : List Nat → Nat → Bool
  | [purpose, group], answer => (answer == 1) == isNamedBy group purpose
  | _, _ => false

def allowed : Rule where
  path := "rust-path-v1::allowed"
  takes := [.oneOf 3, .oneOf 6]
  gives := .truth
  isRight := fun args result => allowedIsRight args result = true

noncomputable def specs : Specs := ⟨fun _ _ => True, fun program => Keeps program allowed⟩

end Spec

end
