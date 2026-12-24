module
prelude
public import Trusted.MirSemantics
public import Rules

@[expose] public section

namespace RulesInV2

open Trusted.MirAst Trusted.MirSemantics Rules

noncomputable def Answers (program : Program) (id : DefId) (body : Body)
    (isRight : List Nat → Nat → Prop) : Prop :=
  ∀ query : Query, ValidEntryArgsV2 body query →
    (¬ DivergesV2 (entryProgForBody program id) query) ∧
    SatisfiesPostV2 (entryProgForBody program id) query
      (fun outcome => ∃ result : Val,
        outcome = TerminalOut.returned ⟨result, query.callerMem⟩ ∧
          isRight (query.args.map reading) (reading result)) ∧
    ∃ outcome : TerminalOut, BehaviorV2 (entryProgForBody program id) query outcome

noncomputable def Keeps (program : Program) (rule : Rule) : Prop :=
  ∃ (id : DefId) (body : Body) (given : MirTy),
    Trusted.MirSemantics.getElem? program.bodies id = some body ∧
    body.identity = rule.path ∧
    (takenBy body).map kindOf = rule.takes ∧
    Trusted.MirSemantics.getElem? body.locals 0 = some given ∧
    kindOf given = rule.gives ∧
    Answers program id body rule.isRight

end RulesInV2

end
