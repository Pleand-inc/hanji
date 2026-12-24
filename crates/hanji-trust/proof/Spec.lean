module
prelude
public import Trusted.MirSemantics
public import Rules

@[expose] public section

namespace Asked

def withProof : Nat := 2

end Asked

namespace InThePersonalGroup

def member : Nat := 1
def removed : Nat := 2

end InThePersonalGroup

namespace InTheOrganisation

def letIn : Nat := 3

end InTheOrganisation

namespace Spec

open Trusted.MirAst Trusted.MirSemantics Rules

def agree (first second : Bool) : Bool := first == second

def openingIsRight : List Nat → Nat → Bool
  | [asked, personal, organisation], answer =>
    agree (answer == 1)
      (asked == Asked.withProof &&
        !(personal == InThePersonalGroup.removed) &&
        (personal == InThePersonalGroup.member || organisation == InTheOrganisation.letIn))
  | _, _ => false

def countingIsRight : List Nat → Nat → Bool
  | [signerMayApprove, signerIsRemoved, everyRemovalKeepsIt], answer =>
    agree (answer == 1)
      (signerMayApprove == 1 && (signerIsRemoved == 0 || everyRemovalKeepsIt == 1))
  | _, _ => false

def placeIsRight : List Nat → Nat → Prop
  | [signedAt, now], answer => answer = 1 ↔ now < signedAt + 7776000
  | _, _ => False

def mayOpen : Rule where
  path := "rust-path-v1::may_open"
  takes := [.oneOf 3, .oneOf 3, .oneOf 4]
  gives := .truth
  isRight := fun args result => openingIsRight args result = true

def approvalCounts : Rule where
  path := "rust-path-v1::approval_counts"
  takes := [.truth, .truth, .truth]
  gives := .truth
  isRight := fun args result => countingIsRight args result = true

def placeHolds : Rule where
  path := "rust-path-v1::place_holds"
  takes := [.number .i64, .number .i64]
  gives := .truth
  isRight := placeIsRight

noncomputable def specs : Specs :=
  ⟨fun _ _ => True, fun program =>
    Keeps program mayOpen ∧ Keeps program approvalCounts ∧ Keeps program placeHolds⟩

end Spec

end
