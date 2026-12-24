module
prelude
public import Trusted.MirSemantics

@[expose] public section

namespace Rules

open Trusted.MirAst Trusted.MirSemantics

inductive Kind where
  | number (width : IntWidth)
  | truth
  | oneOf (count : Nat)
  | another

def kindOf : MirTy → Kind
  | .int width false => .number width
  | .bool => .truth
  | .enum variants => .oneOf variants.discriminants.length
  | _ => .another

def bit : Bool → Nat
  | true => 1
  | false => 0

def reading : Val → Nat
  | .scalar number => number.bits.toNat
  | .bool truth => bit truth
  | .enumVal _ place => place
  | _ => 0

def takenBy (body : Body) : List MirTy :=
  (body.locals.drop 1).take body.argumentCount

noncomputable def Answers (program : Program) (id : DefId) (body : Body)
    (isRight : List Nat → Nat → Prop) : Prop :=
  ∀ args : List Val, ValidEntryArgs body args →
    (¬ Diverges (entryProgForBody program id) { args := args }) ∧
    SatisfiesPost (entryProgForBody program id) { args := args }
      (fun outcome => ∃ result : Val,
        outcome = TerminalOut.returned ⟨result, ⟨[]⟩⟩ ∧
          isRight (args.map reading) (reading result)) ∧
    ∃ outcome : TerminalOut,
      Behavior (entryProgForBody program id) { args := args } outcome

structure Rule where
  path : String
  takes : List Kind
  gives : Kind
  isRight : List Nat → Nat → Prop

noncomputable def Keeps (program : Program) (rule : Rule) : Prop :=
  ∃ (id : DefId) (body : Body) (given : MirTy),
    Trusted.MirSemantics.getElem? program.bodies id = some body ∧
    body.identity = rule.path ∧
    (takenBy body).map kindOf = rule.takes ∧
    Trusted.MirSemantics.getElem? body.locals 0 = some given ∧
    kindOf given = rule.gives ∧
    Answers program id body rule.isRight

end Rules

end
