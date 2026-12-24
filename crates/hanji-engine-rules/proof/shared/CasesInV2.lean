module
prelude
public import Rules
public import RulesInV2
public import Bodies
public import Cases
public import Anneal.MirWp
public import Anneal.MirWp.V2Memory
public import Anneal.MirWp.V2StepShield
public import Anneal.MirWp.ProofErgonomics

@[expose] public section

namespace CasesInV2

open Trusted.MirAst Trusted.MirSemantics Rules
open Anneal.MirWp
open Anneal.InitLemmas (bv_toNat_ofNat_of_lt)
open Anneal.MirSymExecCall (forceNatHead forceNatHead_eq forceOptionHead forceOptionHead_eq
  forceListWith forceListWith_eq)

section Attempts

variable {α β : Type}

def chain (first : Option α) (next : α → Option β) : Option β :=
  match first with
  | some value => next value
  | none => none

def given (test : Bool) (next : Option α) : Option α :=
  match test with
  | true => next
  | false => none

def kept (found : Except FaultKind α) : Option α :=
  match found with
  | .ok value => some value
  | .error _ => none

theorem never {value : α} {claim : Prop} (known : (none : Option α) = some value) : claim := by
  cases known

theorem chained {first : Option α} {next : α → Option β} {result : β}
    (known : chain first next = some result) :
    ∃ value, first = some value ∧ next value = some result := by
  cases first with
  | none => exact never known
  | some value => exact ⟨value, rfl, known⟩

theorem given_so {test : Bool} {next : Option α} {result : α}
    (known : given test next = some result) : test = true ∧ next = some result := by
  cases test with
  | false => exact never known
  | true => exact ⟨rfl, known⟩

theorem kept_so {found : Except FaultKind α} {value : α} (known : kept found = some value) :
    found = .ok value := by
  cases found with
  | error _ => exact never known
  | ok other => exact congrArg Except.ok (Option.some.inj known)

theorem impossible {claim : Prop} (known : false = true) : claim := by
  cases known

theorem off {test : Bool} (known : (!test) = true) : test = false := by
  cases test with
  | false => rfl
  | true => exact impossible known

theorem passed {test : Bool} (known : test = true) : (!test) = false :=
  congrArg Bool.not known

end Attempts

section PlainTypes

def plain : MirTy → Bool
  | .bool => true
  | .int _ _ => true
  | .enum _ => true
  | _ => false

def allPlain : List MirTy → Bool
  | [] => true
  | type :: rest => plain type && allPlain rest

noncomputable def light (types : List MirTy) : Bool :=
  allPlain types && (!tyListHasNestedHeapHandleV2 types && !tyListHasDynV2 types)

theorem no_reference (mem : MemoryState) {type : MirTy} (value : Val)
    (isPlain : plain type = true) :
    refsValidInMem mem type value = true ∧ refAccessSpans type value = [] ∧
      valueAccessSpans mem type value = [] ∧
      ∀ cm : CallerMemory, refsStayInCallerMem cm type value = true := by
  cases type with
  | bool => cases value <;> exact ⟨rfl, rfl, rfl, fun _ => rfl⟩
  | int _ _ => cases value <;> exact ⟨rfl, rfl, rfl, fun _ => rfl⟩
  | enum _ => cases value <;> exact ⟨rfl, rfl, rfl, fun _ => rfl⟩
  | _ => exact impossible isPlain

theorem no_references (mem : MemoryState) : ∀ (types : List MirTy) (values : List Val),
    allPlain types = true → checkArgsMatchV2 values types = true →
      refsValidInMemList mem types values = true ∧ refAccessSpansList types values = []
  | [], [], _, _ => ⟨rfl, rfl⟩
  | [], _ :: _, _, matched => impossible matched
  | _ :: _, [], _, matched => impossible matched
  | type :: rest, value :: more, arePlain, matched => by
    have parts : plain type = true ∧ allPlain rest = true := Cases.both arePlain
    have fits : checkValV2 value type = true ∧ checkArgsMatchV2 more rest = true :=
      Cases.both matched
    have here := no_reference mem value parts.1
    have later := no_references mem rest more parts.2 fits.2
    refine ⟨?_, ?_⟩
    · show (refsValidInMem mem type value && refsValidInMemList mem rest more) = true
      rw [here.1, later.1] <;> rfl
    · show refAccessSpans type value ++ refAccessSpansList rest more = []
      rw [here.2.1, later.2] <;> rfl

theorem light_arguments (mem : MemoryState) {types : List MirTy} {values : List Val}
    (areLight : light types = true) (matched : checkArgsMatchV2 values types = true) :
    refsValidInMemList mem types values = true ∧
      spansPairwiseDisjoint (valueAccessSpansList mem types values) = true ∧
      tyListHasDynV2 types = false := by
  have parts := Cases.both areLight
  have others := Cases.both parts.2
  have none_held := no_references mem types values parts.1 matched
  refine ⟨none_held.1, ?_, off others.2⟩
  unfold valueAccessSpansList
  rw [ite_bool_true others.1, none_held.2] <;> rfl

theorem as_before {type : MirTy} {value : Val} (isPlain : plain type = true)
    (valid : checkValV2 value type = true) : checkVal value type = true := by
  cases type with
  | bool => exact checkVal_bool_iff.mpr (checkValV2_bool_iff.mp valid)
  | int _ _ => exact checkVal_int_iff.mpr (checkValV2_int_iff.mp valid)
  | enum _ =>
    cases value with
    | enumVal _ _ => exact valid
    | boxPtr _ held => cases held <;> cases valid
    | optionVal held => cases held <;> cases valid
    | _ => cases valid
  | _ => exact impossible isPlain

theorem all_as_before : ∀ (types : List MirTy) (values : List Val),
    allPlain types = true → checkArgsMatchV2 values types = true →
      checkArgsMatch values types = true
  | [], [], _, _ => rfl
  | [], _ :: _, _, matched => impossible matched
  | _ :: _, [], _, matched => impossible matched
  | type :: rest, value :: more, arePlain, matched => by
    have parts : plain type = true ∧ allPlain rest = true := Cases.both arePlain
    have fits : checkValV2 value type = true ∧ checkArgsMatchV2 more rest = true :=
      Cases.both matched
    exact checkArgsMatch_cons_iff.mpr
      ⟨value, more, rfl, as_before parts.1 fits.1, all_as_before rest more parts.2 fits.2⟩

end PlainTypes

section Slots

def direct : LocalSlot → Bool
  | .indirect _ => false
  | _ => true

def allDirect : List LocalSlot → Bool
  | [] => true
  | slot :: rest => direct slot && allDirect rest

theorem freed (mem : MemoryState) {slot : LocalSlot} (isDirect : direct slot = true) :
    deallocateLocal mem slot = .ok mem := by
  cases slot with
  | indirect _ => exact impossible isDirect
  | _ => rfl

theorem all_freed (mem : MemoryState) : ∀ slots : List LocalSlot,
    allDirect slots = true → deallocateFrameLocalsV2 mem slots = .ok mem
  | [], _ => rfl
  | slot :: rest, areDirect => by
    have parts : direct slot = true ∧ allDirect rest = true := Cases.both areDirect
    unfold deallocateFrameLocalsV2
    rw [freed mem parts.1]
    exact all_freed mem rest parts.2

noncomputable def heldAt (locals : List LocalSlot) (place : LocalId) : Option Val :=
  match Trusted.MirSemantics.getElem? locals place with
  | some (.immediate (some value)) => some value
  | _ => none

theorem held_is {locals : List LocalSlot} {place : LocalId} {value : Val}
    (known : heldAt locals place = some value) :
    Trusted.MirSemantics.getElem? locals place = some (.immediate (some value)) := by
  unfold heldAt at known
  cases found : Trusted.MirSemantics.getElem? locals place with
  | none =>
    rw [found] at known
    exact never known
  | some slot =>
    rw [found] at known
    cases slot with
    | immediate content =>
      cases content with
      | none => exact never known
      | some other =>
        exact congrArg (fun read => some (LocalSlot.immediate (some read)))
          (Option.some.inj known)
    | _ => exact never known

noncomputable def writtenTo (locals : List LocalSlot) (place : LocalId) (type : MirTy)
    (value : Val) : Option (List LocalSlot) :=
  given (checkValV2 value type)
    (chain (Trusted.MirSemantics.getElem? locals place) fun slot =>
      match slot with
      | .immediate _ => Trusted.MirSemantics.setElem? locals place (.immediate (some value))
      | _ => none)

theorem written_is (mem : MemoryState) {locals after : List LocalSlot} {place : LocalId}
    {type : MirTy} {value : Val} (known : writtenTo locals place type value = some after) :
    writePlaceDestV2 locals mem (.local place) type value = .ok (after, mem) := by
  let ⟨checked, later⟩ := given_so known
  let ⟨slot, held, last⟩ := chained later
  cases slot with
  | immediate old => exact writePlaceDestV2_immediate_ok checked held last
  | _ => exact never last

end Slots

section Values

structure Read where
  type : MirTy
  value : Val
  after : List LocalSlot

structure Made where
  value : Val
  after : List LocalSlot

variable {types : List MirTy} {locals : List LocalSlot}

noncomputable def readAt (types : List MirTy) (locals : List LocalSlot) (moves : Bool)
    (place : Place) : Option Read :=
  match place.projection with
  | [] =>
    chain (Trusted.MirSemantics.getElem? types place.localId) fun type =>
      given (isSupportedV2LocalTy type)
        (chain (heldAt locals place.localId) fun value =>
          match moves with
          | false => some ⟨type, value, locals⟩
          | true =>
            chain
              (Trusted.MirSemantics.setElem? locals place.localId (liveUninitSlot type))
              fun after => some ⟨type, value, after⟩)
  | _ :: _ => none

theorem read_is (mem : MemoryState) {moves : Bool} {place : Place} {read : Read}
    (known : readAt types locals moves place = some read) :
    readPlaceV2 types locals mem moves place =
      .ok (read.type, some read.value, read.after, mem) := by
  cases place with
  | mk place projection =>
    cases projection with
    | cons _ _ => exact never known
    | nil =>
      let ⟨type, typed, later⟩ :=
        chained (first := Trusted.MirSemantics.getElem? types place) known
      let ⟨supported, rest⟩ := given_so later
      let ⟨value, held, last⟩ := chained rest
      cases moves with
      | false =>
        have same : Read.mk type value locals = read := Option.some.inj last
        subst same
        exact readPlaceV2_copy_local typed (held_is held) supported
      | true =>
        let ⟨after, moved, ending⟩ := chained last
        have same : Read.mk type value after = read := Option.some.inj ending
        subst same
        exact readPlaceV2_move_local typed (held_is held) supported moved

noncomputable def operandAt (types : List MirTy) (locals : List LocalSlot)
    (operand : Operand) : Option Read :=
  match operand with
  | .copy place => readAt types locals false place
  | .move place => readAt types locals true place
  | .constant ⟨type, .scalar bits⟩ =>
    given (plain type)
      (chain (kept (evalConstLit type (.scalar bits))) fun value => some ⟨type, value, locals⟩)
  | .constant _ => none

theorem operand_is (mem : MemoryState) {operand : Operand} {read : Read}
    (known : operandAt types locals operand = some read) :
    evalOperandToSlotV2 types locals mem operand =
      .ok (read.type, some read.value, read.after, mem) := by
  cases operand with
  | copy place => exact read_is mem known
  | move place => exact read_is mem known
  | constant content =>
    cases content with
    | mk type literal =>
      cases literal with
      | scalar bits =>
        let ⟨isPlain, later⟩ := given_so (test := plain type) known
        let ⟨value, found, last⟩ := chained later
        have same : Read.mk type value locals = read := Option.some.inj last
        subst same
        have evaluated := kept_so found
        cases type with
        | bool =>
          unfold evalOperandToSlotV2
          dsimp only
          rw [evaluated] <;> rfl
        | int _ _ =>
          unfold evalOperandToSlotV2
          dsimp only
          rw [evaluated] <;> rfl
        | enum _ =>
          unfold evalOperandToSlotV2
          dsimp only
          rw [evaluated] <;> rfl
        | _ => exact impossible isPlain
      | _ => exact never known

noncomputable def primitiveAt (types : List MirTy) (locals : List LocalSlot)
    (operand : Operand) : Option Made :=
  chain (operandAt types locals operand) fun read =>
    given (isPrimitiveReadableTy read.type) (some ⟨read.value, read.after⟩)

theorem primitive_is (mem : MemoryState) {operand : Operand} {made : Made}
    (known : primitiveAt types locals operand = some made) :
    evalPrimitiveOperandV2 types locals mem operand = .ok (made.value, made.after, mem) := by
  let ⟨read, found, later⟩ := chained (first := operandAt types locals operand) known
  let ⟨readable, last⟩ := given_so later
  have same : Made.mk read.value read.after = made := Option.some.inj last
  subst same
  unfold evalPrimitiveOperandV2
  rw [operand_is mem found]
  dsimp only
  rw [ite_bool_false (passed readable)] <;> rfl

noncomputable def discriminantOf (variants : EnumTy) (value : Val) (locals : List LocalSlot) :
    Option Made :=
  match variants.tagRepr, value with
  | .scalar _ _, .enumVal other place =>
    given (enumAdmitted variants &&
        (EnumTy.beq variants other && Nat.blt place variants.discriminants.length))
      (chain (Trusted.MirSemantics.getElem? variants.discriminants place) fun discriminant =>
        some ⟨.scalar ⟨variants.discrWidth, variants.discrSigned,
          truncateBits variants.discrWidth (BitVec.ofNat 128 discriminant)⟩, locals⟩)
  | _, _ => none

theorem discriminant_is (mem : MemoryState) {variants : EnumTy} {value : Val} {made : Made}
    (known : discriminantOf variants value locals = some made) :
    evalDiscriminantOfVal variants (some value) locals mem =
      .ok (made.value, made.after, mem) := by
  unfold discriminantOf at known
  unfold evalDiscriminantOfVal
  cases shape : variants.tagRepr with
  | zeroSized =>
    rw [shape] at known
    cases value <;> exact never known
  | scalar width signed =>
    rw [shape] at known
    cases value with
    | enumVal other place =>
      let ⟨tests, later⟩ := given_so known
      let ⟨discriminant, found, last⟩ := chained later
      have same := Option.some.inj last
      subst same
      have parts := Cases.both tests
      rw [ite_bool_false (passed parts.1)]
      dsimp only
      rw [ite_bool_true parts.2, found] <;> rfl
    | _ => exact never known

noncomputable def madeAt (types : List MirTy) (locals : List LocalSlot) (target : MirTy)
    (rvalue : Rvalue) : Option Made :=
  match rvalue with
  | .use operand =>
    chain (operandAt types locals operand) fun read =>
      given (MirTy.beq read.type target && !isMemoryCopyReprTyV2 target)
        (some ⟨read.value, read.after⟩)
  | .discriminant ⟨place, []⟩ =>
    chain (Trusted.MirSemantics.getElem? types place) fun type =>
      chain (heldAt locals place) fun value =>
        match type with
        | .enum variants =>
          given (MirTy.beq target (.int variants.discrWidth variants.discrSigned))
            (discriminantOf variants value locals)
        | _ => none
  | .binaryOp .le left right =>
    chain (primitiveAt types locals left) fun first =>
      chain (primitiveAt types first.after right) fun second =>
        chain (kept (evalBinOp .le first.value second.value)) fun value =>
          some ⟨value, second.after⟩
  | .aggregateAdtEnum (.enum variants) place [] =>
    given (MirTy.beq target (.enum variants) &&
        (enumAdmitted variants && Nat.blt place variants.discriminants.length))
      (some ⟨.enumVal variants place, locals⟩)
  | _ => none

theorem made_is (mem : MemoryState) (vtables : List VTableDesc) (written : LocalId)
    {target : MirTy} {rvalue : Rvalue} {made : Made}
    (known : madeAt types locals target rvalue = some made) :
    evalRvalueV2 types locals mem target rvalue vtables =
        .ok (made.value, made.after, mem) ∧
      checkAssignCopyHazardV2 types locals mem (.local written) target rvalue = .ok () := by
  cases rvalue with
  | use operand =>
    let ⟨read, found, later⟩ := chained (first := operandAt types locals operand) known
    let ⟨tests, last⟩ := given_so later
    have same : Made.mk read.value read.after = made := Option.some.inj last
    subst same
    have parts := Cases.both tests
    refine And.intro ?_ ?_
    · unfold evalRvalueV2
      dsimp only
      rw [operand_is mem found]
      dsimp only
      rw [ite_bool_false (passed parts.1)] <;> rfl
    · cases operand with
      | constant _ => rfl
      | copy _ =>
        unfold checkAssignCopyHazardV2
        dsimp only
        rw [ite_bool_true parts.2] <;> rfl
      | move _ =>
        unfold checkAssignCopyHazardV2
        dsimp only
        rw [ite_bool_true parts.2] <;> rfl
  | discriminant place =>
    cases place with
    | mk place projection =>
      cases projection with
      | cons _ _ => exact never known
      | nil =>
        let ⟨type, typed, later⟩ :=
          chained (first := Trusted.MirSemantics.getElem? types place) known
        let ⟨value, held, last⟩ := chained later
        cases type with
        | enum variants =>
          let ⟨same, ending⟩ := given_so last
          refine And.intro ?_ rfl
          unfold evalRvalueV2
          dsimp only
          rw [typed, held_is held]
          show (if !MirTy.beq target (.int variants.discrWidth variants.discrSigned) then
              Except.error FaultKind.unsupported
            else evalDiscriminantOfVal variants (some value) locals mem) = _
          rw [ite_bool_false (passed same)]
          exact discriminant_is mem ending
        | _ => exact never last
  | binaryOp operation left right =>
    cases operation with
    | le =>
      let ⟨first, foundFirst, later⟩ := chained (first := primitiveAt types locals left) known
      let ⟨second, foundSecond, rest⟩ := chained later
      let ⟨value, computed, last⟩ := chained rest
      have same : Made.mk value second.after = made := Option.some.inj last
      subst same
      refine And.intro ?_ rfl
      unfold evalRvalueV2
      dsimp only
      rw [primitive_is mem foundFirst]
      dsimp only
      rw [primitive_is mem foundSecond]
      dsimp only
      rw [kept_so computed] <;> rfl
    | _ => exact never known
  | aggregateAdtEnum type place fields =>
    cases type with
    | enum variants =>
      cases fields with
      | nil =>
        let ⟨tests, last⟩ :=
          given_so (next := some (Made.mk (.enumVal variants place) locals)) known
        have same : Made.mk (.enumVal variants place) locals = made := Option.some.inj last
        subst same
        have parts := Cases.both tests
        have others := Cases.both parts.2
        refine And.intro ?_ rfl
        unfold evalRvalueV2
        show evalFieldlessEnumAggregateV2 locals mem target (.enum variants) place [] = _
        unfold evalFieldlessEnumAggregateV2
        dsimp only
        rw [parts.1, others.1, others.2] <;> rfl
      | cons _ _ => exact never known
    | _ => exact never known
  | _ => exact never known

noncomputable def argumentsAt (types : List MirTy) :
    List Operand → List LocalSlot → Option (List (MirTy × Val) × List LocalSlot)
  | [], locals => some ([], locals)
  | operand :: rest, locals =>
    chain (operandAt types locals operand) fun read =>
      chain (argumentsAt types rest read.after) fun more =>
        some ((read.type, read.value) :: more.1, more.2)

theorem arguments_are (mem : MemoryState) :
    ∀ (operands : List Operand) (locals : List LocalSlot)
      (found : List (MirTy × Val) × List LocalSlot),
      argumentsAt types operands locals = some found →
        evalArgOperandsV2 types locals mem operands = .ok (found.1, found.2, mem)
  | [], locals, found, known => by
    have same : ([], locals) = found := Option.some.inj known
    rw [← same] <;> rfl
  | operand :: rest, locals, found, known => by
    let ⟨read, first, later⟩ := chained (first := operandAt types locals operand) known
    let ⟨more, others, last⟩ := chained later
    have same : ((read.type, read.value) :: more.1, more.2) = found := Option.some.inj last
    have after := arguments_are mem rest read.after more others
    rw [← same]
    unfold evalArgOperandsV2
    rw [operand_is mem first]
    dsimp only
    rw [after] <;> rfl

end Values

section Statements

noncomputable def statementAt (body : Body) (locals : List LocalSlot)
    (statement : StatementKind) : Option (List LocalSlot) :=
  match statement with
  | .nop => some locals
  | .storageLive place =>
    chain (Trusted.MirSemantics.getElem? body.locals place) fun type =>
      chain (Trusted.MirSemantics.getElem? locals place) fun old =>
        given (direct old) (Trusted.MirSemantics.setElem? locals place (liveUninitSlot type))
  | .storageDead place =>
    given (!Nat.beq place 0)
      (chain (Trusted.MirSemantics.getElem? locals place) fun old =>
        given (direct old) (Trusted.MirSemantics.setElem? locals place .dead))
  | .assign ⟨place, []⟩ rvalue =>
    chain (Trusted.MirSemantics.getElem? body.locals place) fun target =>
      chain (madeAt body.locals locals target rvalue) fun made =>
        writtenTo made.after place target made.value
  | _ => none

theorem statement_is (cm : CallerMemory) (mem : MemoryState) {body : Body} {frame : FrameState}
    {statement : StatementKind} {after : List LocalSlot}
    (known : statementAt body frame.locals statement = some after) :
    evalStatementV2 body frame mem cm statement =
      .step (stateV2 { frame with stmtIdx := frame.stmtIdx + 1, locals := after } cm mem) := by
  cases statement with
  | nop =>
    have same : frame.locals = after := Option.some.inj known
    subst same
    rfl
  | storageLive place =>
    let ⟨type, typed, later⟩ :=
      chained (first := Trusted.MirSemantics.getElem? body.locals place) known
    let ⟨old, held, rest⟩ := chained later
    let ⟨isDirect, last⟩ := given_so rest
    unfold evalStatementV2
    dsimp only
    rw [typed, held]
    dsimp only
    rw [last]
    dsimp only
    rw [freed mem isDirect] <;> rfl
  | storageDead place =>
    let ⟨other, later⟩ := given_so (test := !Nat.beq place 0) known
    let ⟨old, held, rest⟩ := chained later
    let ⟨isDirect, last⟩ := given_so rest
    unfold evalStatementV2
    dsimp only
    rw [ite_bool_false (off other), held]
    dsimp only
    rw [last]
    dsimp only
    rw [freed mem isDirect] <;> rfl
  | assign place rvalue =>
    cases place with
    | mk place projection =>
      cases projection with
      | cons _ _ => exact never known
      | nil =>
        let ⟨target, typed, later⟩ :=
          chained (first := Trusted.MirSemantics.getElem? body.locals place) known
        let ⟨made, found, last⟩ := chained later
        have evaluated := made_is mem body.vtables place found
        have static : placeStaticTyV2 body.locals ⟨place, []⟩ = some target := by
          unfold placeStaticTyV2
          dsimp only
          rw [typed] <;> rfl
        exact evalStatementV2_assign_local_frame static evaluated.1 (written_is mem last)
          evaluated.2
  | _ => exact never known

end Statements

section Settling

variable {γ : Type}

theorem bits_are (bits : BitVec 128) : BitVec.ofNat 128 bits.toNat = bits :=
  bitVec_eq_of_toNat_eq (bv_toNat_ofNat_of_lt bits.toFin.isLt)

def settleValue (value : Val) (next : Val → γ) : γ :=
  match value with
  | .scalar ⟨width, signed, bits⟩ =>
    forceNatHead bits.toNat fun number =>
      next (.scalar ⟨width, signed, BitVec.ofNat 128 number⟩)
  | .bool true => next (.bool true)
  | .bool false => next (.bool false)
  | .enumVal variants place => forceNatHead place fun place => next (.enumVal variants place)
  | other => next other

theorem settle_value_is (value : Val) (next : Val → γ) : settleValue value next = next value := by
  cases value with
  | scalar number =>
    cases number with
    | mk width signed bits =>
      show forceNatHead bits.toNat (fun number =>
        next (.scalar ⟨width, signed, BitVec.ofNat 128 number⟩)) = _
      rw [forceNatHead_eq, bits_are]
  | bool truth => cases truth <;> rfl
  | enumVal variants place =>
    show forceNatHead place (fun place => next (.enumVal variants place)) = _
    rw [forceNatHead_eq]
  | _ => rfl

def settleSlot (slot : LocalSlot) (next : LocalSlot → List LocalSlot → γ)
    (rest : List LocalSlot) : γ :=
  match slot with
  | .immediate (some value) =>
    settleValue value fun value => next (.immediate (some value)) rest
  | .immediate none => next (.immediate none) rest
  | other => next other rest

theorem settle_slot_is (slot : LocalSlot) (next : LocalSlot → List LocalSlot → γ)
    (rest : List LocalSlot) : settleSlot slot next rest = next slot rest := by
  cases slot with
  | immediate content =>
    cases content with
    | none => rfl
    | some value =>
      exact settle_value_is value fun value => next (.immediate (some value)) rest
  | _ => rfl

def settleFrame (frame : FrameState) (next : FrameState → List FrameState → γ)
    (rest : List FrameState) : γ :=
  match frame with
  | ⟨id, block, statement, locals, operation, destination, target⟩ =>
    forceNatHead id fun id =>
    forceNatHead block fun block =>
    forceNatHead statement fun statement =>
    forceListWith settleSlot locals fun locals =>
    forceOptionHead operation fun operation =>
    forceOptionHead destination fun destination =>
    forceOptionHead target fun target =>
      next ⟨id, block, statement, locals, operation, destination, target⟩ rest

theorem settle_frame_is (frame : FrameState) (next : FrameState → List FrameState → γ)
    (rest : List FrameState) : settleFrame frame next rest = next frame rest := by
  cases frame with
  | mk id block statement locals operation destination target =>
    unfold settleFrame
    try dsimp only
    rw [forceNatHead_eq, forceNatHead_eq, forceNatHead_eq, forceListWith_eq settle_slot_is,
      forceOptionHead_eq, forceOptionHead_eq, forceOptionHead_eq]

def settled (frames : List FrameState) : Option (List FrameState) :=
  forceListWith settleFrame frames some

theorem settled_is (frames : List FrameState) : settled frames = some frames :=
  forceListWith_eq settle_frame_is frames some

end Settling

section Moves

inductive Move where
  | on (frames : List FrameState)
  | ended (value : Val)

structure AtTheEnd (program : Program) (frame : FrameState) (body : Body)
    (block : BasicBlock) : Prop where
  inBody : activeFrameBody program frame = some body
  inBlock : Trusted.MirSemantics.getElem? body.basicBlocks frame.blockIdx = some block
  noStatement : Trusted.MirSemantics.getElem? block.statements frame.stmtIdx = none
  isLast : Nat.beq frame.stmtIdx block.statements.length = true

noncomputable def Follows (program : Program) (cm : CallerMemory) (frames : List FrameState) :
    Move → Prop
  | .on after =>
    evalStepV2 program (stackStateV2 frames cm (entryMemoryWithCaller cm)) =
      .step (stackStateV2 after cm (entryMemoryWithCaller cm))
  | .ended value =>
    evalStepV2 program (stackStateV2 frames cm (entryMemoryWithCaller cm)) =
      .done (.returned ⟨value, cm⟩)

variable {program : Program} {cm : CallerMemory} {body : Body} {block : BasicBlock}
  {frame : FrameState} {callers : List FrameState} {move : Move}

noncomputable def chosen (value : Val) (targets : SwitchTargets) : Option BasicBlockId :=
  match value with
  | .scalar number =>
    kept (evalSwitchBranches number.width number.bits targets.otherwise targets.branches)
  | .bool truth => kept (evalBoolSwitchBranches truth targets.otherwise targets.branches)
  | _ => none

noncomputable def switched (body : Body) (frame : FrameState) (callers : List FrameState)
    (operand : Operand) (targets : SwitchTargets) : Option Move :=
  chain (primitiveAt body.locals frame.locals operand) fun made =>
    chain (chosen made.value targets) fun target =>
      some (.on
        ({ frame with blockIdx := target, stmtIdx := 0, locals := made.after } :: callers))

theorem switched_is (here : AtTheEnd program frame body block) {operand : Operand}
    {targets : SwitchTargets} (form : block.terminator = .switchInt operand targets)
    (known : switched body frame callers operand targets = some move) :
    Follows program cm (frame :: callers) move := by
  let ⟨made, found, later⟩ :=
    chained (first := primitiveAt body.locals frame.locals operand) known
  let ⟨target, choice, last⟩ := chained later
  have same := Option.some.inj last
  subst same
  have read := primitive_is (entryMemoryWithCaller cm) found
  cases made with
  | mk value after =>
    cases value with
    | scalar number =>
      exact evalStepV2_term_callers here.inBody here.inBlock here.noStatement here.isLast
        (Or.inr ⟨operand, targets, form⟩)
        (evalTerminatorV2_switchInt_scalar_ok form read (kept_so choice))
    | bool truth =>
      exact evalStepV2_term_callers here.inBody here.inBlock here.noStatement here.isLast
        (Or.inr ⟨operand, targets, form⟩)
        (evalTerminatorV2_switchInt_bool_ok form read (kept_so choice))
    | _ => exact never choice

noncomputable def called (program : Program) (body : Body) (frame : FrameState)
    (callers : List FrameState) (callee : DefId) (operands : List Operand) (place : Place)
    (target : BasicBlockId) : Option Move :=
  chain (Trusted.MirSemantics.getElem? body.locals place.localId) fun type =>
  chain (Trusted.MirSemantics.getElem? program.bodies callee) fun other =>
  chain (Trusted.MirSemantics.getElem? other.locals 0) fun result =>
  chain (argumentsAt body.locals operands frame.locals) fun read =>
  chain (Trusted.MirSemantics.getElem? read.2 place.localId) fun slot =>
  given (bodyCallAdmittedV2 other) (
  given (MirTy.beq result type) (
  given (typedArgsMatchV2 read.1 (takenBy other)) (
  given (checkArgsMatchV2 (argValues read.1) (takenBy other)) (
  given (light (takenBy other)) (
  given (moveDefinitelyDisjoint operands place) (
  given (!callInPlaceArgsV2 frame.locals operands) (
  given (!localIsIndirectV2 frame.locals place.localId) (
  given ((program.vtables.isEmpty && other.vtables.isEmpty) ||
    vtableDescListBeq other.vtables program.vtables) (
  match slot with
  | .immediate _ =>
    some (.on ({
        defId := callee, blockIdx := 0, stmtIdx := 0,
        locals := initLocalsLoop other (argValues read.1) 0 other.locals,
        retDst? := some place, retTarget? := some target
      } :: { frame with locals := read.2 } :: callers))
  | _ => none)))))))))

theorem called_is (here : AtTheEnd program frame body block) {callee : DefId}
    {operands : List Operand} {place : Place} {target : BasicBlockId}
    (form : block.terminator = .call callee operands place (some target) .continue_)
    (known : called program body frame callers callee operands place target = some move) :
    Follows program cm (frame :: callers) move := by
  let ⟨type, typed, known⟩ :=
    chained (first := Trusted.MirSemantics.getElem? body.locals place.localId) known
  let ⟨other, found, known⟩ := chained known
  let ⟨result, returns, known⟩ := chained known
  let ⟨read, arguments, known⟩ := chained known
  let ⟨slot, held, known⟩ := chained known
  let ⟨admitted, known⟩ := given_so known
  let ⟨same_type, known⟩ := given_so known
  let ⟨typed_match, known⟩ := given_so known
  let ⟨matched, known⟩ := given_so known
  let ⟨are_light, known⟩ := given_so known
  let ⟨disjoint, known⟩ := given_so known
  let ⟨not_in_place, known⟩ := given_so known
  let ⟨not_indirect, known⟩ := given_so known
  let ⟨tables, known⟩ := given_so known
  cases slot with
  | immediate old =>
    have same := Option.some.inj known
    subst same
    have lightly := light_arguments (entryMemoryWithCaller cm) are_light matched
    exact evalStepV2_call_ok_imm here.inBody here.inBlock here.noStatement here.isLast form
      typed found admitted returns same_type
      (arguments_are (entryMemoryWithCaller cm) operands frame.locals read arguments) rfl
      typed_match matched lightly.1 lightly.2.1 rfl rfl disjoint held (off not_in_place)
      (off not_indirect) lightly.2.2 tables
  | _ => exact never known

noncomputable def returnedTo (program : Program) (body : Body) (frame caller : FrameState)
    (rest : List FrameState) : Option Move :=
  chain (Trusted.MirSemantics.getElem? body.locals 0) fun type =>
  chain (heldAt frame.locals 0) fun value =>
  chain frame.retDst? fun place =>
  chain frame.retTarget? fun target =>
  chain (activeFrameBody program caller) fun callerBody =>
  chain (Trusted.MirSemantics.getElem? callerBody.basicBlocks caller.blockIdx) fun callerBlock =>
  chain (Trusted.MirSemantics.getElem? callerBody.locals place.localId) fun written =>
  given (plain type) (
  given (!tyHasDynV2 type) (
  given (allDirect frame.locals) (
  given (Nat.beq caller.stmtIdx callerBlock.statements.length) (
  match place, callerBlock.terminator with
  | ⟨id, []⟩, .call _ _ _ _ _ =>
    chain (writtenTo caller.locals id written value) fun after =>
      some (.on ({ caller with blockIdx := target, stmtIdx := 0, locals := after } :: rest))
  | _, _ => none))))

theorem returned_is (here : AtTheEnd program frame body block) {caller : FrameState}
    {rest : List FrameState} (form : block.terminator = .return_)
    (clean : block.cleanup = false)
    (known : returnedTo program body frame caller rest = some move) :
    Follows program cm (frame :: caller :: rest) move := by
  let ⟨type, typed, known⟩ :=
    chained (first := Trusted.MirSemantics.getElem? body.locals 0) known
  let ⟨value, held, known⟩ := chained known
  let ⟨place, destination, known⟩ := chained known
  let ⟨target, next, known⟩ := chained known
  let ⟨callerBody, inCaller, known⟩ := chained known
  let ⟨callerBlock, inCallerBlock, known⟩ := chained known
  let ⟨written, writtenType, known⟩ := chained known
  let ⟨isPlain, known⟩ := given_so known
  let ⟨noDyn, known⟩ := given_so known
  let ⟨areDirect, known⟩ := given_so known
  let ⟨callerLast, known⟩ := given_so known
  cases place with
  | mk id projection =>
    cases projection with
    | cons _ _ => exact never known
    | nil =>
      cases ending : callerBlock.terminator with
      | call callee operands destinationThere targetThere unwind =>
        rw [ending] at known
        let ⟨after, wrote, last⟩ := chained known
        have same := Option.some.inj last
        subst same
        have nowhere := no_reference (entryMemoryWithCaller cm) value isPlain
        have disjoint : spansPairwiseDisjoint
            (valueAccessSpans (entryMemoryWithCaller cm) type value) = true := by
          rw [nowhere.2.2.1] <;> rfl
        have write : writePlaceV2 callerBody.locals caller.locals (entryMemoryWithCaller cm)
            ⟨id, []⟩ written value = .ok (after, entryMemoryWithCaller cm) := by
          unfold writePlaceV2
          rw [resolvePlaceDestV2_local_ok]
          exact written_is (entryMemoryWithCaller cm) wrote
        exact evalStepV2_return_call_ok here.inBody here.inBlock here.noStatement here.isLast
          form clean typed (held_is held)
          (all_freed (entryMemoryWithCaller cm) frame.locals areDirect) nowhere.1 disjoint
          destination next inCaller inCallerBlock ending writtenType callerLast rfl write
          (off noDyn)
      | _ =>
        rw [ending] at known
        exact never known

noncomputable def endedWith (body : Body) (frame : FrameState) : Option Move :=
  chain (Trusted.MirSemantics.getElem? body.locals 0) fun type =>
  chain (heldAt frame.locals 0) fun value =>
  given (plain type) (
  given (!tyHasDynV2 type) (
  given (!tyHasRawPtrV2 type) (some (.ended value))))

theorem ended_is (valid : validCallerMemory cm = true)
    (here : AtTheEnd program frame body block) (form : block.terminator = .return_)
    (clean : block.cleanup = false) (known : endedWith body frame = some move) :
    Follows program cm [frame] move := by
  let ⟨type, typed, known⟩ :=
    chained (first := Trusted.MirSemantics.getElem? body.locals 0) known
  let ⟨value, held, known⟩ := chained known
  let ⟨isPlain, known⟩ := given_so known
  let ⟨noDyn, known⟩ := given_so known
  let ⟨noRaw, known⟩ := given_so known
  have same := Option.some.inj known
  subst same
  have nowhere := no_reference (entryMemoryWithCaller cm) value isPlain
  have disjoint : spansPairwiseDisjoint
      (valueAccessSpans (entryMemoryWithCaller cm) type value) = true := by
    rw [nowhere.2.2.1] <;> rfl
  have unchanged :
      extractReturnMemoryV2 cm (entryMemoryWithCaller cm) frame.locals = cm :=
    (extractReturnMemoryV2_entryMemory cm frame.locals).trans (extractCallerMemory_entry cm valid)
  have step := evalStepV2_return_top here.inBody here.inBlock here.noStatement here.isLast form
    (evalTerminatorV2_return_ok (ps := program.panicStrategy)
      (hLocal := program.hasLocalPanicHandler) (oc := program.overflowChecks) form clean typed
      (held_is held) (nowhere.2.2.2 cm) nowhere.1 disjoint (off noRaw) (off noDyn))
  rw [unchanged] at step
  exact step

noncomputable def atTheEnd (program : Program) (body : Body) (block : BasicBlock)
    (frame : FrameState) (callers : List FrameState) : Option Move :=
  match block.terminator with
  | .goto target => some (.on ({ frame with blockIdx := target, stmtIdx := 0 } :: callers))
  | .switchInt operand targets => switched body frame callers operand targets
  | .call callee operands place (some target) .continue_ =>
    called program body frame callers callee operands place target
  | .return_ =>
    given (!block.cleanup)
      (match callers with
      | [] => endedWith body frame
      | caller :: rest => returnedTo program body frame caller rest)
  | _ => none

theorem at_the_end_is (valid : validCallerMemory cm = true)
    (here : AtTheEnd program frame body block)
    (known : atTheEnd program body block frame callers = some move) :
    Follows program cm (frame :: callers) move := by
  unfold atTheEnd at known
  cases form : block.terminator with
  | goto target =>
    rw [form] at known
    have same := Option.some.inj known
    subst same
    exact evalStepV2_term_callers here.inBody here.inBlock here.noStatement here.isLast
      (Or.inl ⟨target, form⟩)
      (by
        unfold evalTerminatorV2
        rw [form] <;> rfl)
  | switchInt operand targets =>
    rw [form] at known
    exact switched_is here form known
  | call callee operands place target unwind =>
    rw [form] at known
    cases target with
    | none => exact never known
    | some target =>
      cases unwind with
      | continue_ => exact called_is here form known
      | _ => exact never known
  | return_ =>
    rw [form] at known
    let ⟨clean, later⟩ := given_so (test := !block.cleanup) known
    cases callers with
    | nil => exact ended_is valid here form (off clean) later
    | cons caller rest => exact returned_is here form (off clean) later
  | _ =>
    rw [form] at known
    exact never known

noncomputable def moveOf (program : Program) (frames : List FrameState) : Option Move :=
  match frames with
  | [] => none
  | frame :: callers =>
    chain (activeFrameBody program frame) fun body =>
    chain (Trusted.MirSemantics.getElem? body.basicBlocks frame.blockIdx) fun block =>
      match Trusted.MirSemantics.getElem? block.statements frame.stmtIdx with
      | some statement =>
        chain (statementAt body frame.locals statement) fun after =>
          some (.on ({ frame with stmtIdx := frame.stmtIdx + 1, locals := after } :: callers))
      | none =>
        given (Nat.beq frame.stmtIdx block.statements.length)
          (atTheEnd program body block frame callers)

theorem move_is (valid : validCallerMemory cm = true) {frames : List FrameState}
    (known : moveOf program frames = some move) : Follows program cm frames move := by
  cases frames with
  | nil => exact never known
  | cons frame callers =>
    let ⟨body, inBody, later⟩ := chained (first := activeFrameBody program frame) known
    let ⟨block, inBlock, rest⟩ := chained later
    cases at_statement : Trusted.MirSemantics.getElem? block.statements frame.stmtIdx with
    | some statement =>
      rw [at_statement] at rest
      let ⟨after, made, last⟩ := chained rest
      have same := Option.some.inj last
      subst same
      exact evalStepV2_stmt_callers inBody inBlock at_statement
        (statement_is cm (entryMemoryWithCaller cm) made)
    | none =>
      rw [at_statement] at rest
      let ⟨isLast, last⟩ := given_so rest
      exact at_the_end_is valid ⟨inBody, inBlock, at_statement, isLast⟩ last

def onwards (later : List FrameState → Option Val) (move : Move) : Option Val :=
  match move with
  | .on after => later after
  | .ended value => some value

noncomputable def once (program : Program) (later : List FrameState → Option Val)
    (frames : List FrameState) : Option Val :=
  chain (settled frames) fun frames => chain (moveOf program frames) (onwards later)

noncomputable def run (program : Program) (fuel : Nat) : List FrameState → Option Val :=
  @Nat.rec (fun _ => List FrameState → Option Val) (fun _ => none)
    (fun _ later => once program later) fuel

theorem run_is (valid : validCallerMemory cm = true) {value : Val}
    {post : TerminalOut → Prop} (right : post (.returned ⟨value, cm⟩)) :
    ∀ (fuel : Nat) (frames : List FrameState), run program fuel frames = some value →
      RunsV2 program post (stackStateV2 frames cm (entryMemoryWithCaller cm))
  | 0, _, known => never known
  | fuel + 1, frames, known => by
    have begun : once program (run program fuel) frames = some value := known
    let ⟨settledFrames, found, rest⟩ := chained (first := settled frames) begun
    have same : settledFrames = frames :=
      Option.some.inj (found.symm.trans (settled_is frames))
    rw [same] at rest
    let ⟨move, moved, later⟩ := chained (first := moveOf program frames) rest
    have follows := move_is valid moved
    cases move with
    | on after =>
      have step : evalStepV2 program (stackStateV2 frames cm (entryMemoryWithCaller cm)) =
          .step (stackStateV2 after cm (entryMemoryWithCaller cm)) := follows
      exact runsV2_step step (run_is valid right fuel after later)
    | ended other =>
      have same : other = value := Option.some.inj later
      have step : evalStepV2 program (stackStateV2 frames cm (entryMemoryWithCaller cm)) =
          .done (.returned ⟨other, cm⟩) := follows
      rw [same] at step
      exact runsV2_done step right

end Moves

section Calls

noncomputable def answerOf (program : Program) (id : DefId) (body : Body) (args : List Val) :
    Option Val :=
  run (entryProgForBody program id) 400
    [frameV2 id 0 0 (initLocalsLoop body args 0 body.locals)]

noncomputable def isRightAt (program : Program) (id : DefId) (body : Body)
    (right : List Nat → Nat → Bool) (args : List Val) : Bool :=
  match answerOf program id body args with
  | some result => right (args.map reading) (reading result)
  | none => false

def partOf (parts : Nat) : List Val → Nat
  | [] => 0
  | value :: _ => reading value % parts

noncomputable def isRightIn (program : Program) (id : DefId) (body : Body)
    (right : List Nat → Nat → Bool) (parts part : Nat) : Bool :=
  (allPlain (takenBy body) && !tyListHasRawPtrV2 (takenBy body)) &&
    Cases.everyCall (takenBy body) fun args =>
      !Nat.beq (partOf parts args) part || isRightAt program id body right args

structure IsRight (program : Program) (id : DefId) (body : Body)
    (right : List Nat → Nat → Bool) : Prop where
  takesPlain : allPlain (takenBy body) = true
  takesNoPointer : tyListHasRawPtrV2 (takenBy body) = false
  isRight : ∀ args : List Val, checkArgsMatch args (takenBy body) = true →
    isRightAt program id body right args = true

theorem not_past {more count : Nat} {claim : Prop} (below : more + count < count) : claim :=
  absurd (Nat.le_trans (Nat.succ_le_succ (Nat.le_add_left count more)) below)
    (Nat.not_succ_le_self count)

theorem itself : ∀ number : Nat, Nat.beq number number = true
  | 0 => rfl
  | number + 1 => itself number

theorem part_below {parts : Nat} (positive : 0 < parts) :
    ∀ args : List Val, partOf parts args < parts
  | [] => positive
  | value :: _ => Nat.mod_lt (reading value) positive

theorem right_in_parts {program : Program} {id : DefId} {body : Body}
    {right : List Nat → Nat → Bool} (parts : Nat) (positive : 0 < parts)
    (every : ∀ part, part < parts → isRightIn program id body right parts part = true) :
    IsRight program id body right := by
  have types := Cases.both (Cases.both (every 0 positive)).1
  refine ⟨types.1, off types.2, ?_⟩
  intro args matched
  have here : (!Nat.beq (partOf parts args) (partOf parts args) ||
      isRightAt program id body right args) = true :=
    Cases.each_call (takenBy body)
      (fun others => !Nat.beq (partOf parts others) (partOf parts args) ||
        isRightAt program id body right others)
      (Cases.both (every (partOf parts args) (part_below positive args))).2 args matched
  rw [itself] at here
  exact here

theorem right_at_once {program : Program} {id : DefId} {body : Body}
    {right : List Nat → Nat → Bool}
    (every : isRightIn program id body right 1 0 = true) : IsRight program id body right := by
  refine right_in_parts 1 (Nat.succ_pos 0) ?_
  intro part below
  cases part with
  | zero => exact every
  | succ _ => exact not_past below

theorem answers {program : Program} {id : DefId} {body : Body} {right : List Nat → Nat → Bool}
    (found : Trusted.MirSemantics.getElem? program.bodies id = some body)
    (admitted : BodyStaticAdmittedV2 program body = true)
    (every : IsRight program id body right) :
    RulesInV2.Answers program id body (fun args result => right args result = true) := by
  intro query valid
  let ⟨validMemory, matched, _⟩ := valid
  have right_here := every.isRight query.args
    (all_as_before (takenBy body) query.args every.takesPlain matched)
  unfold isRightAt at right_here
  cases ran : answerOf program id body query.args with
  | none =>
    rw [ran] at right_here
    exact impossible right_here
  | some result =>
    rw [ran] at right_here
    have start := BodyCtx.initStateV2_ok_frameV2 ⟨program, id, body⟩ found admitted valid
      every.takesNoPointer
    have runs := run_is (program := entryProgForBody program id) (cm := query.callerMem)
      (value := result)
      (post := fun outcome => outcome = TerminalOut.returned ⟨result, query.callerMem⟩)
      validMemory rfl 400 [frameV2 id 0 0 (initLocalsLoop body query.args 0 body.locals)] ran
    let ⟨fuel, executed⟩ := execProgV2_of_runsV2 start runs
    have said := spec_and_behaviorV2_of_exec_eq executed
    exact ⟨said.2.2.1, said.2.2.2 _ ⟨result, rfl, right_here⟩, _, said.2.1⟩

theorem verified_of {program : Program} {id : DefId} {body : Body}
    {right : List Nat → Nat → Bool}
    (found : Trusted.MirSemantics.getElem? program.bodies id = some body)
    (admitted : BodyStaticAdmittedV2 program body = true)
    (every : IsRight program id body right) :
    BodyVerifiedV2 program id body (fun _ => True) :=
  ⟨found, admitted, fun query valid _ => (answers found admitted every query valid).2.1.1⟩

noncomputable def Verified (program : Program) : List Body → DefId → Prop
  | [], _ => True
  | body :: rest, id =>
    (Trusted.MirSemantics.getElem? program.bodies id = some body →
      BodyVerifiedV2 program id body (fun _ => True)) ∧
      Verified program rest (id + 1)

theorem ends {program : Program} {id : DefId} {body : Body}
    (admitted : BodyStaticAdmittedV2 program body = true)
    (every : isRightIn program id body (fun _ _ => true) 1 0 = true)
    (found : Trusted.MirSemantics.getElem? program.bodies id = some body) :
    BodyVerifiedV2 program id body (fun _ => True) :=
  verified_of found admitted (right_at_once every)

theorem verified_among {program : Program} : ∀ (bodies : List Body) (start : DefId),
    Verified program bodies start → ∀ (steps : Nat) (body : Body),
      Trusted.MirSemantics.getElem? bodies steps = some body →
        Trusted.MirSemantics.getElem? program.bodies (start + steps) = some body →
          BodyVerifiedV2 program (start + steps) body (fun _ => True)
  | [], _, _, steps, _, inside, _ => by
    cases steps <;> exact never inside
  | first :: rest, start, every, 0, body, inside, found => by
    have parts : (Trusted.MirSemantics.getElem? program.bodies start = some first →
          BodyVerifiedV2 program start first (fun _ => True)) ∧
        Verified program rest (start + 1) := every
    have same : first = body := Option.some.inj inside
    rw [same] at parts
    exact parts.1 found
  | first :: rest, start, every, steps + 1, body, inside, found => by
    have parts : (Trusted.MirSemantics.getElem? program.bodies start = some first →
          BodyVerifiedV2 program start first (fun _ => True)) ∧
        Verified program rest (start + 1) := every
    have found_later :
        Trusted.MirSemantics.getElem? program.bodies (start + 1 + steps) = some body := by
      rw [Nat.add_right_comm start 1 steps]
      exact found
    have later := verified_among rest (start + 1) parts.2 steps body inside found_later
    rw [Nat.add_right_comm start 1 steps] at later
    exact later

theorem each_verified {program : Program} {property : Program → Prop}
    (safe : programHasUnsafeCallV2 program = false)
    (every : Verified program program.bodies 0) :
    ∀ (id : DefId) (body : Body),
      Trusted.MirSemantics.getElem? program.bodies id = some body →
        BodyVerifiedWithCallSafetyV2 program id body ⟨fun _ _ => True, property⟩ := by
  intro id body found
  have found_here :
      Trusted.MirSemantics.getElem? program.bodies (0 + id) = some body := by
    rw [Nat.zero_add]
    exact found
  have known := verified_among program.bodies 0 every id body found found_here
  rw [Nat.zero_add] at known
  unfold BodyVerifiedWithCallSafetyV2
  rw [safe]
  exact known

end Calls

end CasesInV2

end
