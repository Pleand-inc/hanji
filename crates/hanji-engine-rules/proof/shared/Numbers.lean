module
prelude
public import Init.Conv
public import Rules
public import Bodies
public import Anneal.InitLemmas
public import Anneal.MirWp
public import Anneal.MirTotal.Ops
public import Anneal.MirSymExec
public import Anneal.MirSymExecCall
public import Anneal.MirSymExec.SymTree

@[expose] public section

namespace Numbers

open Trusted.MirAst Trusted.MirSemantics Rules Bodies
open Anneal.InitLemmas Anneal.MirWp Anneal.MirTotal
open Anneal.MirSymExec Anneal.MirSymExecCall Anneal.MirSymExec.SymTree

def taken (width : IntWidth) (place : Nat) : SymScalar := .var place width false

def literal (width : IntWidth) (value : Nat) : SymScalar :=
  .lit ⟨width, false, BitVec.ofNat 128 value⟩

def symbol (width : IntWidth) (place : Nat) : SymVal := .scalar (taken width place)

def gives (expression : SymScalar) : SymPathTree := .ret (.scalar expression) []

def givesNumber (width : IntWidth) (value : Nat) : SymPathTree := .ret (.conc (number width value)) []

def givesTest (test : SymBool) : SymPathTree := .ret (.bool test) []

def givesTruth (truth : Bool) : SymPathTree := .ret (.conc (.bool truth)) []

def pick : List Val → SymEnv
  | [], _ => .unit
  | first :: _, 0 => first
  | _ :: rest, place + 1 => pick rest place

def Reads (env : SymEnv) (expression : SymScalar) (width : IntWidth) (value : Nat) : Prop :=
  value < intWidthModulus width ∧
    expression.eval env = ⟨width, false, BitVec.ofNat 128 value⟩

noncomputable def Holds (program : Program) (env : SymEnv) (isRight : List Nat → Nat → Prop)
    (read : List Nat) (tree : SymPathTree) : Prop :=
  SymTreeHolds program env (fun result => isRight read (reading result)) tree

theorem fits_the_width {width : IntWidth} {value : Nat} (small : value < intWidthModulus width) :
    (BitVec.ofNat 128 value).toNat < intWidthModulus width := by
  rw [bits_of small]
  exact small

theorem mod_of {value modulus : Nat} (small : value < modulus) : Nat.mod value modulus = value :=
  Nat.mod_eq_of_lt small

theorem decoded {width : IntWidth} {value : Nat} (small : value < intWidthModulus width) :
    decodeScalar ⟨width, false, BitVec.ofNat 128 value⟩ = Int.ofNat value := by
  rw [decodeScalar_unsigned_of_lt (fits_the_width small), bits_of small]

theorem decided {asked known : Prop} {_ : Decidable asked} {_ : Decidable known}
    (same : asked ↔ known) : decide asked = decide known := by
  cases Decidable.em asked with
  | inl so => exact (decide_eq_true so).trans (decide_eq_true (same.mp so)).symm
  | inr so =>
    have notKnown : ¬ known := fun other => so (same.mpr other)
    exact (decide_eq_false so).trans (decide_eq_false notKnown).symm

section Counts

variable {part more total value times : Nat} {asked : Prop}

theorem whole (within : part ≤ total) : part + (total - part) = total :=
  (Nat.add_comm part (total - part)).trans (Nat.sub_add_cancel within)

theorem sum_within (within : part ≤ total) (inside : more ≤ total - part) : part + more ≤ total :=
  Nat.le_trans (Nat.add_le_add_left inside part) (Nat.le_of_eq (whole within))

theorem sum_below (within : part ≤ total) (below : more < total - part) : part + more < total :=
  Nat.lt_of_lt_of_le (Nat.add_lt_add_left below part) (Nat.le_of_eq (whole within))

theorem sum_reaches (within : part ≤ total) (reached : total - part ≤ more) :
    total ≤ part + more :=
  Nat.le_trans (Nat.le_of_eq (whole within).symm) (Nat.add_le_add_left reached part)

theorem sum_past (within : part ≤ total) (past : total - part < more) : total < part + more :=
  Nat.lt_of_le_of_lt (Nat.le_of_eq (whole within).symm) (Nat.add_lt_add_left past part)

theorem over_alone (over : ¬ part ≤ total) : ¬ part + more ≤ total :=
  fun both => over (Nat.le_trans (Nat.le_add_right part more) both)

theorem at_least_itself (once : 1 ≤ times) : value ≤ value * times :=
  Nat.le_trans (Nat.le_of_eq (Nat.mul_one value).symm) (Nat.mul_le_mul_left value once)

theorem nothing_is_less (nothing : value = 0) (something : 1 ≤ value) : False := by
  rw [nothing] at something
  exact Nat.not_succ_le_zero 0 something

theorem something_of : ∀ {count : Nat}, ¬ count = 0 → 1 ≤ count
  | 0, other => absurd rfl other
  | count + 1, _ => Nat.succ_le_succ (Nat.zero_le count)

theorem says_yes (so : asked) : (1 : Nat) = 1 ↔ asked := ⟨fun _ => so, fun _ => rfl⟩

theorem says_no (other : ¬ asked) : (0 : Nat) = 1 ↔ asked :=
  ⟨fun same => absurd same (by decide), fun so => absurd so other⟩

end Counts

section Expressions

variable {env : SymEnv} {width : IntWidth} {left right : SymScalar} {first second : Nat}

theorem reads_taken {place : Nat} (small : first < intWidthModulus width)
    (known : env place = number width first) : Reads env (taken width place) width first := by
  refine ⟨small, ?_⟩
  dsimp only [taken, SymScalar.eval]
  rw [known]
  dsimp only [number]
  rw [truncateBitsComp_eq, truncateBits_of_toNat_lt (fits_the_width small)]

theorem reads_literal (small : first < intWidthModulus width) :
    Reads env (literal width first) width first := by
  refine ⟨small, ?_⟩
  dsimp only [literal, SymScalar.eval]
  rw [truncateBitsComp_eq, truncateBits_of_toNat_lt (fits_the_width small)]

theorem reads_sum (l : Reads env left width first) (r : Reads env right width second)
    (small : first + second < intWidthModulus width) :
    Reads env (.binOp .add left right) width (first + second) := by
  refine ⟨small, ?_⟩
  dsimp only [SymScalar.eval]
  rw [l.2, r.2, evalBinOpComp_eq,
    evalBinOp_add_unsigned_eq width (fits_the_width l.1) (fits_the_width r.1)]
  dsimp only
  rw [bits_of l.1, bits_of r.1, mod_of small]

theorem reads_difference (l : Reads env left width first) (r : Reads env right width second)
    (fits : second ≤ first) :
    Reads env (.binOp .sub left right) width (first - second) := by
  have small : first - second < intWidthModulus width :=
    Nat.lt_of_le_of_lt (Nat.sub_le first second) l.1
  have around : Nat.mod (first + (intWidthModulus width - second)) (intWidthModulus width) =
      first - second := by
    have same : first + (intWidthModulus width - second) =
        (first - second) + intWidthModulus width := by
      have back : (first - second) + second = first := Nat.sub_add_cancel fits
      have filled : second + (intWidthModulus width - second) = intWidthModulus width :=
        whole (Nat.le_of_lt r.1)
      have joined := Nat.add_assoc (first - second) second (intWidthModulus width - second)
      rw [back, filled] at joined
      exact joined
    rw [same]
    exact (Nat.add_mod_right (first - second) (intWidthModulus width)).trans (mod_of small)
  refine ⟨small, ?_⟩
  dsimp only [SymScalar.eval]
  rw [l.2, r.2, evalBinOpComp_eq,
    evalBinOp_sub_unsigned_eq width (fits_the_width l.1) (fits_the_width r.1)]
  dsimp only
  rw [bits_of l.1, bits_of r.1, around]

theorem reads_product (l : Reads env left width first) (r : Reads env right width second)
    (small : first * second < intWidthModulus width) :
    Reads env (.binOp .mul left right) width (first * second) := by
  refine ⟨small, ?_⟩
  dsimp only [SymScalar.eval]
  rw [l.2, r.2, evalBinOpComp_eq,
    evalBinOp_mul_unsigned_eq width (fits_the_width l.1) (fits_the_width r.1)]
  dsimp only
  rw [bits_of l.1, bits_of r.1, mod_of small]

theorem is_below (l : Reads env left width first) (r : Reads env right width second) :
    SymBool.eval env (.cmp .lt left right) = decide (first < second) := by
  dsimp only [SymBool.eval]
  rw [l.2, r.2, evalBinOpComp_eq, (evalBinOp_cmp_eq width false _ _).2.2.1, decoded l.1,
    decoded r.1]
  exact decided (int_ofNat_lt_iff first second)

theorem is_at_most (l : Reads env left width first) (r : Reads env right width second) :
    SymBool.eval env (.cmp .le left right) = decide (first ≤ second) := by
  dsimp only [SymBool.eval]
  rw [l.2, r.2, evalBinOpComp_eq, (evalBinOp_cmp_eq width false _ _).2.2.2.1, decoded l.1,
    decoded r.1]
  exact decided (int_ofNat_le_iff first second)

theorem is_above (l : Reads env left width first) (r : Reads env right width second) :
    SymBool.eval env (.cmp .gt left right) = decide (second < first) := by
  dsimp only [SymBool.eval]
  rw [l.2, r.2, evalBinOpComp_eq, (evalBinOp_cmp_eq width false _ _).2.2.2.2.1, decoded l.1,
    decoded r.1]
  exact decided (int_ofNat_lt_iff second first)

theorem is_at_least (l : Reads env left width first) (r : Reads env right width second) :
    SymBool.eval env (.cmp .ge left right) = decide (second ≤ first) := by
  dsimp only [SymBool.eval]
  rw [l.2, r.2, evalBinOpComp_eq, (evalBinOp_cmp_eq width false _ _).2.2.2.2.2, decoded l.1,
    decoded r.1]
  exact decided (int_ofNat_le_iff second first)

theorem same_integer (first second : Nat) :
    (Int.ofNat first == Int.ofNat second) = decide (first = second) := by
  cases Decidable.em (first = second) with
  | inl same =>
    subst same
    exact (beq_self_eq_true (Int.ofNat first)).trans (decide_eq_true (rfl : first = first)).symm
  | inr same =>
    rw [decide_eq_false same]
    cases equal : (Int.ofNat first == Int.ofNat second) with
    | false => rfl
    | true => exact absurd (Int.ofNat.inj (eq_of_beq equal)) same

theorem is_equal (l : Reads env left width first) (r : Reads env right width second) :
    SymBool.eval env (.cmp .eq left right) = decide (first = second) := by
  dsimp only [SymBool.eval]
  rw [l.2, r.2, evalBinOpComp_eq, (evalBinOp_cmp_eq width false _ _).1, decoded l.1, decoded r.1]
  exact same_integer first second

theorem is_another (l : Reads env left width first) (r : Reads env right width second) :
    SymBool.eval env (.cmp .ne left right) = decide (¬ first = second) := by
  dsimp only [SymBool.eval]
  rw [l.2, r.2, evalBinOpComp_eq, (evalBinOp_cmp_eq width false _ _).2.1, decoded l.1,
    decoded r.1]
  dsimp only [bne]
  rw [same_integer]
  cases Decidable.em (first = second) with
  | inl same =>
    have not_another : ¬ ¬ first = second := fun other => other same
    exact (congrArg Bool.not (decide_eq_true same)).trans (decide_eq_false not_another).symm
  | inr same =>
    exact (congrArg Bool.not (decide_eq_false same)).trans (decide_eq_true same).symm

end Expressions

section Trees

variable {program : Program} {env : SymEnv} {isRight : List Nat → Nat → Prop} {read : List Nat}

theorem parts {test : SymBool} {asked : Prop} [Decidable asked] {no yes : SymPathTree}
    (told : test.eval env = decide asked) (whenNot : ¬ asked → Holds program env isRight read no)
    (whenSo : asked → Holds program env isRight read yes) :
    Holds program env isRight read (.splitBool test no yes) := by
  show (test.eval env = false → Holds program env isRight read no) ∧
    (test.eval env = true → Holds program env isRight read yes)
  exact And.intro
    (fun answer => whenNot (of_decide_eq_false (told.symm.trans answer)))
    (fun answer => whenSo (of_decide_eq_true (told.symm.trans answer)))

theorem parts_at_a_flag {test : SymBool} {flag : Bool} {no yes : SymPathTree}
    (told : test.eval env = flag) (whenNot : flag = false → Holds program env isRight read no)
    (whenSo : flag = true → Holds program env isRight read yes) :
    Holds program env isRight read (.splitBool test no yes) := by
  show (test.eval env = false → Holds program env isRight read no) ∧
    (test.eval env = true → Holds program env isRight read yes)
  exact And.intro (fun answer => whenNot (told.symm.trans answer))
    (fun answer => whenSo (told.symm.trans answer))

theorem ends_with {expression : SymScalar} {width : IntWidth} {value : Nat}
    (reads : Reads env expression width value) (right : isRight read value) :
    Holds program env isRight read (gives expression) := by
  show condsHold env [] = true ∧ isRight read (expression.eval env).bits.toNat
  rw [reads.2]
  refine And.intro rfl ?_
  show isRight read (BitVec.ofNat 128 value).toNat
  rw [bits_of reads.1]
  exact right

theorem ends_with_number {width : IntWidth} {value : Nat}
    (small : value < intWidthModulus width) (right : isRight read value) :
    Holds program env isRight read (givesNumber width value) := by
  show condsHold env [] = true ∧ isRight read (BitVec.ofNat 128 value).toNat
  rw [bits_of small]
  exact And.intro rfl right

theorem ends_with_test {test : SymBool} {asked : Prop} [Decidable asked]
    (told : test.eval env = decide asked) (whenNot : ¬ asked → isRight read 0)
    (whenSo : asked → isRight read 1) : Holds program env isRight read (givesTest test) := by
  show condsHold env [] = true ∧ isRight read (bit (test.eval env))
  rw [told]
  refine And.intro rfl ?_
  cases Decidable.em asked with
  | inl so =>
    rw [decide_eq_true so]
    exact whenSo so
  | inr so =>
    rw [decide_eq_false so]
    exact whenNot so

theorem ends_with_false (right : isRight read 0) :
    Holds program env isRight read (givesTruth false) := by
  show condsHold env [] = true ∧ isRight read (bit false)
  exact And.intro rfl right

theorem ends_with_true (right : isRight read 1) :
    Holds program env isRight read (givesTruth true) := by
  show condsHold env [] = true ∧ isRight read (bit true)
  exact And.intro rfl right

end Trees

section Calls

variable {program : Program} {id : DefId} {body : Body} {isRight : List Nat → Nat → Prop}
  {fuel : Nat} {tree : SymPathTree} {width : IntWidth}

theorem answer {args : List Val} {symbols : List SymVal} {read : List Nat} (env : SymEnv)
    (found : Trusted.MirSemantics.getElem? program.bodies id = some body)
    (admitted : BodyStaticAdmitted program body = true)
    (walked : symProgExecTree (entryProgForBody program id) [] fuel
      (symProgEntry id body symbols) = some tree)
    (valid : ValidEntryArgs body args) (same : symbols.map (SymVal.eval env) = args)
    (known : args.map reading = read)
    (holds : Holds (entryProgForBody program id) env isRight read tree) :
    (¬ Diverges (entryProgForBody program id) { args := args }) ∧
    SatisfiesPost (entryProgForBody program id) { args := args }
      (fun outcome => ∃ result : Val,
        outcome = TerminalOut.returned ⟨result, ⟨[]⟩⟩ ∧
          isRight (args.map reading) (reading result)) ∧
    ∃ outcome : TerminalOut,
      Behavior (entryProgForBody program id) { args := args } outcome := by
  have validHere : ValidEntryArgs body (symbols.map (SymVal.eval env)) := by
    rw [same]
    exact valid
  have said := symProgExecTree_entry_behavior found admitted env validHere walked holds
  try dsimp only at said
  rw [same] at said
  rw [known]
  let ⟨_, ends, every, result, behaves, _⟩ := said
  exact ⟨ends, every, _, behaves⟩

theorem next_number {args : List Val} {types : List MirTy}
    (valid : checkArgsMatch args (.int width false :: types) = true) :
    ∃ value rest, value < intWidthModulus width ∧ args = number width value :: rest ∧
      checkArgsMatch rest types = true := by
  let ⟨first, rest, same, validFirst, validRest⟩ := checkArgsMatch_cons_iff.mp valid
  let ⟨value, small, known⟩ := number_of validFirst
  exact ⟨value, rest, small, by rw [same, known], validRest⟩

theorem symbol_of {env : SymEnv} {place value : Nat}
    (reads : Reads env (taken width place) width value) :
    SymVal.eval env (symbol width place) = number width value :=
  congrArg Val.scalar reads.2

theorem reading_of {value : Nat} (small : value < intWidthModulus width) :
    reading (number width value) = value := bits_of small

theorem one (found : Trusted.MirSemantics.getElem? program.bodies id = some body)
    (admitted : BodyStaticAdmitted program body = true)
    (takes : takenBy body = [.int width false])
    (walked : symProgExecTree (entryProgForBody program id) [] fuel
      (symProgEntry id body [symbol width 0]) = some tree)
    (holds : ∀ env first, Reads env (taken width 0) width first →
      Holds (entryProgForBody program id) env isRight [first] tree) :
    Answers program id body isRight := by
  intro args valid
  have matched : checkArgsMatch args [.int width false] = true := by
    rw [← takes]
    exact valid
  let ⟨first, rest, small, same, nothing⟩ := next_number matched
  have empty := checkArgsMatch_nil_iff.mp nothing
  subst empty
  subst same
  have reads := reads_taken (env := pick [number width first]) (place := 0) small rfl
  refine answer _ found admitted walked valid ?_ ?_ (holds _ first reads)
  · dsimp only [List.map]
    rw [symbol_of reads]
  · dsimp only [List.map]
    rw [reading_of small]

theorem two (found : Trusted.MirSemantics.getElem? program.bodies id = some body)
    (admitted : BodyStaticAdmitted program body = true)
    (takes : takenBy body = [.int width false, .int width false])
    (walked : symProgExecTree (entryProgForBody program id) [] fuel
      (symProgEntry id body [symbol width 0, symbol width 1]) = some tree)
    (holds : ∀ env first second, Reads env (taken width 0) width first →
      Reads env (taken width 1) width second →
      Holds (entryProgForBody program id) env isRight [first, second] tree) :
    Answers program id body isRight := by
  intro args valid
  have matched : checkArgsMatch args [.int width false, .int width false] = true := by
    rw [← takes]
    exact valid
  let ⟨first, rest, smallFirst, sameFirst, afterFirst⟩ := next_number matched
  let ⟨second, last, smallSecond, sameSecond, nothing⟩ := next_number afterFirst
  have empty := checkArgsMatch_nil_iff.mp nothing
  subst empty
  subst sameSecond
  subst sameFirst
  have readsFirst := reads_taken (env := pick [number width first, number width second])
    (place := 0) smallFirst rfl
  have readsSecond := reads_taken (env := pick [number width first, number width second])
    (place := 1) smallSecond rfl
  refine answer _ found admitted walked valid ?_ ?_ (holds _ first second readsFirst readsSecond)
  · dsimp only [List.map]
    rw [symbol_of readsFirst, symbol_of readsSecond]
  · dsimp only [List.map]
    rw [reading_of smallFirst, reading_of smallSecond]

theorem three (found : Trusted.MirSemantics.getElem? program.bodies id = some body)
    (admitted : BodyStaticAdmitted program body = true)
    (takes : takenBy body = [.int width false, .int width false, .int width false])
    (walked : symProgExecTree (entryProgForBody program id) [] fuel
      (symProgEntry id body [symbol width 0, symbol width 1, symbol width 2]) = some tree)
    (holds : ∀ env first second third, Reads env (taken width 0) width first →
      Reads env (taken width 1) width second → Reads env (taken width 2) width third →
      Holds (entryProgForBody program id) env isRight [first, second, third] tree) :
    Answers program id body isRight := by
  intro args valid
  have matched : checkArgsMatch args
      [.int width false, .int width false, .int width false] = true := by
    rw [← takes]
    exact valid
  let ⟨first, rest, smallFirst, sameFirst, afterFirst⟩ := next_number matched
  let ⟨second, more, smallSecond, sameSecond, afterSecond⟩ := next_number afterFirst
  let ⟨third, last, smallThird, sameThird, nothing⟩ := next_number afterSecond
  have empty := checkArgsMatch_nil_iff.mp nothing
  subst empty
  subst sameThird
  subst sameSecond
  subst sameFirst
  have readsFirst := reads_taken
    (env := pick [number width first, number width second, number width third])
    (place := 0) smallFirst rfl
  have readsSecond := reads_taken
    (env := pick [number width first, number width second, number width third])
    (place := 1) smallSecond rfl
  have readsThird := reads_taken
    (env := pick [number width first, number width second, number width third])
    (place := 2) smallThird rfl
  refine answer _ found admitted walked valid ?_ ?_
    (holds _ first second third readsFirst readsSecond readsThird)
  · dsimp only [List.map]
    rw [symbol_of readsFirst, symbol_of readsSecond, symbol_of readsThird]
  · dsimp only [List.map]
    rw [reading_of smallFirst, reading_of smallSecond, reading_of smallThird]

theorem number_and_flag (found : Trusted.MirSemantics.getElem? program.bodies id = some body)
    (admitted : BodyStaticAdmitted program body = true)
    (takes : takenBy body = [.int width false, .bool])
    (walked : symProgExecTree (entryProgForBody program id) [] fuel
      (symProgEntry id body [symbol width 0, .bool (.var 1)]) = some tree)
    (holds : ∀ env first flag, Reads env (taken width 0) width first →
      SymBool.eval env (.var 1) = flag →
      Holds (entryProgForBody program id) env isRight [first, bit flag] tree) :
    Answers program id body isRight := by
  intro args valid
  have matched : checkArgsMatch args [.int width false, .bool] = true := by
    rw [← takes]
    exact valid
  let ⟨first, rest, small, sameFirst, afterFirst⟩ := next_number matched
  let ⟨second, last, sameSecond, validSecond, nothing⟩ := checkArgsMatch_cons_iff.mp afterFirst
  let ⟨flag, known⟩ := checkVal_bool_iff.mp validSecond
  have empty := checkArgsMatch_nil_iff.mp nothing
  subst empty
  subst known
  subst sameSecond
  subst sameFirst
  have reads := reads_taken (env := pick [number width first, .bool flag]) (place := 0) small rfl
  have told : SymBool.eval (pick [number width first, .bool flag]) (.var 1) = flag := rfl
  refine answer _ found admitted walked valid ?_ ?_ (holds _ first flag reads told)
  · dsimp only [List.map]
    rw [symbol_of reads] <;> rfl
  · dsimp only [List.map]
    rw [reading_of small] <;> rfl

end Calls

end Numbers

end
