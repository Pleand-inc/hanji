module
prelude
public import Rules
public import Bodies
public import Anneal.MirWp
public import Anneal.MirSymExec
public import Anneal.MirSymExecCall

@[expose] public section

namespace Cases

open Trusted.MirAst Trusted.MirSemantics Rules Bodies
open Anneal.MirWp Anneal.MirSymExec Anneal.MirSymExecCall

def everyBelow : Nat → (Nat → Bool) → Bool
  | 0, _ => true
  | count + 1, holds => holds count && everyBelow count holds

def everyValue (type : MirTy) (holds : Val → Bool) : Bool :=
  match type with
  | .bool => holds (.bool false) && holds (.bool true)
  | .enum variants =>
    everyBelow variants.discriminants.length fun place => holds (.enumVal variants place)
  | .int .i8 false => everyBelow 256 fun value => holds (number .i8 value)
  | _ => false

def everyCall : List MirTy → (List Val → Bool) → Bool
  | [], holds => holds []
  | type :: rest, holds =>
    everyValue type fun value => everyCall rest fun more => holds (value :: more)

def nothing : SymEnv := fun _ => .unit

noncomputable def isRightAt (program : Program) (id : DefId) (body : Body)
    (right : List Nat → Nat → Bool) (args : List Val) : Bool :=
  match symProgRunSteps (entryProgForBody program id) 400
      (symProgEntry id body (args.map SymVal.conc)) with
  | .ret value conditions =>
    condsHold nothing conditions && right (args.map reading) (reading (value.eval nothing))
  | .step _ => false
  | .stuck => false

noncomputable def isRightAlways (program : Program) (id : DefId) (body : Body)
    (right : List Nat → Nat → Bool) : Bool :=
  everyCall (takenBy body) (isRightAt program id body right)

noncomputable def everyBodyEnds (program : Program) : List Body → DefId → Bool
  | [], _ => true
  | body :: rest, id =>
    (BodyStaticAdmitted program body && isRightAlways program id body fun _ _ => true) &&
      everyBodyEnds program rest (id + 1)

theorem both {first second : Bool} (holds : (first && second) = true) :
    first = true ∧ second = true := by
  cases first <;> cases second <;> first | exact ⟨rfl, rfl⟩ | cases holds

theorem each_below : ∀ (count : Nat) (holds : Nat → Bool), everyBelow count holds = true →
    ∀ place, place < count → holds place = true
  | 0, _, _, place, inside => absurd inside (Nat.not_lt_zero place)
  | count + 1, holds, every, place, inside => by
    have parts : holds count = true ∧ everyBelow count holds = true := both every
    cases Nat.lt_or_eq_of_le (Nat.le_of_lt_succ inside) with
    | inl below => exact each_below count holds parts.2 place below
    | inr same => rw [same]; exact parts.1

theorem each_value {type : MirTy} {holds : Val → Bool} (every : everyValue type holds = true)
    (value : Val) (valid : checkVal value type = true) : holds value = true := by
  cases type with
  | bool =>
    have parts : holds (.bool false) = true ∧ holds (.bool true) = true := both every
    let ⟨truth, same⟩ := checkVal_bool_iff.mp valid
    subst same
    cases truth with
    | false => exact parts.1
    | true => exact parts.2
  | enum variants =>
    let ⟨_, place, same⟩ := checkVal_enum_iff.mp valid
    subst same
    exact each_below variants.discriminants.length
      (fun place => holds (.enumVal variants place)) every place.val place.isLt
  | int width signed =>
    cases width with
    | i8 =>
      cases signed with
      | false =>
        let ⟨read, small, same⟩ := number_of valid
        subst same
        exact each_below 256 (fun value => holds (number .i8 value)) every read small
      | true =>
        have wrong : false = true := every
        cases wrong
    | _ =>
      have wrong : false = true := every
      cases wrong
  | _ =>
    have wrong : false = true := every
    cases wrong

theorem each_call : ∀ (types : List MirTy) (holds : List Val → Bool),
    everyCall types holds = true →
      ∀ args : List Val, checkArgsMatch args types = true → holds args = true
  | [], _, every, args, valid => by
    rw [checkArgsMatch_nil_iff.mp valid]
    exact every
  | type :: rest, holds, every, args, valid => by
    let ⟨value, more, same, validValue, validMore⟩ := checkArgsMatch_cons_iff.mp valid
    subst same
    have later := each_value (type := type)
      (holds := fun value => everyCall rest fun more => holds (value :: more))
      every value validValue
    exact each_call rest (fun more => holds (value :: more)) later more validMore

theorem unchanged (env : SymEnv) : ∀ args : List Val,
    (args.map SymVal.conc).map (SymVal.eval env) = args
  | [] => rfl
  | value :: rest => congrArg (List.cons value) (unchanged env rest)

theorem answers {program : Program} {id : DefId} {body : Body} {right : List Nat → Nat → Bool}
    (found : Trusted.MirSemantics.getElem? program.bodies id = some body)
    (admitted : BodyStaticAdmitted program body = true)
    (every : isRightAlways program id body right = true) :
    Answers program id body (fun args result => right args result = true) := by
  intro args valid
  have kept := each_call (takenBy body) (isRightAt program id body right) every args valid
  unfold isRightAt at kept
  cases ran : symProgRunSteps (entryProgForBody program id) 400
      (symProgEntry id body (args.map SymVal.conc)) with
  | step next =>
    rw [ran] at kept
    have wrong : false = true := kept
    cases wrong
  | stuck =>
    rw [ran] at kept
    have wrong : false = true := kept
    cases wrong
  | ret value conditions =>
    rw [ran] at kept
    have parts : condsHold nothing conditions = true ∧
        right (args.map reading) (reading (value.eval nothing)) = true := both kept
    have same := unchanged nothing args
    have validHere : ValidEntryArgs body ((args.map SymVal.conc).map (SymVal.eval nothing)) := by
      rw [same]
      exact valid
    have said := symProgRunSteps_entry_behavior found admitted nothing validHere ran parts.1
    rw [same] at said
    exact ⟨said.2.2.1, said.2.2.2 _ ⟨_, rfl, parts.2⟩, _, said.2.1⟩

theorem all_sound {program : Program} : ∀ (bodies : List Body) (start : DefId),
    everyBodyEnds program bodies start = true → AllSound program bodies start
  | [], _, _ => True.intro
  | body :: rest, start, every => by
    have parts : (BodyStaticAdmitted program body &&
          isRightAlways program start body fun _ _ => true) = true ∧
        everyBodyEnds program rest (start + 1) = true := both every
    have ends := both parts.1
    exact And.intro
      (fun found => sound_of ends.1 (answers found ends.1 ends.2) found)
      (all_sound rest (start + 1) parts.2)

end Cases

end
