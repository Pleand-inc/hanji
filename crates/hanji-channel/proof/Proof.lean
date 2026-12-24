module
prelude
public import Expected
import Rules
import Bodies
import Numbers

namespace Proof

open Trusted.MirAst Trusted.MirSemantics Anneal.MirWp
open Anneal.MirSymExec Anneal.MirSymExecCall Anneal.MirSymExec.SymTree
open Rules Bodies Numbers

set_option maxRecDepth 100000

theorem walked_wait :
    symProgExecTree (entryProgForBody Captured.program 0) [] 100
      (symProgEntry 0 Captured.body_0 [symbol .i32 0, .bool (.var 1)]) = some
      (.splitBool (.var 1)
        (.splitBool (.cmp .lt (taken .i32 0) (literal .i32 1))
          (.splitBool (.cmp .ge (taken .i32 0) (literal .i32 30))
            (gives (.binOp .mul (taken .i32 0) (literal .i32 2)))
            (givesNumber .i32 60))
          (givesNumber .i32 1))
        (givesNumber .i32 1)) := by
  first | exact rfl | (conv => lhs; reduce)

theorem right_wait : Answers Captured.program 0 Captured.body_0 Spec.waitIsRight := by
  refine number_and_flag rfl rfl rfl walked_wait fun env before isSetBack readsBefore told => ?_
  have readsOne : Reads env (literal .i32 1) .i32 1 := reads_literal (by decide)
  have readsTwo : Reads env (literal .i32 2) .i32 2 := reads_literal (by decide)
  have readsHalf : Reads env (literal .i32 30) .i32 30 := reads_literal (by decide)
  refine parts_at_a_flag told (fun lowered => ?_) (fun raised => ?_)
  · have flag : bit isSetBack = 0 := congrArg bit lowered
    have notRaised : ¬ bit isSetBack = 1 := fun one => absurd (flag.symm.trans one) (by decide)
    refine parts (is_below readsBefore readsOne) (fun waited => ?_) (fun nothing => ?_)
    · have something : 1 ≤ before := Nat.le_of_not_lt waited
      refine parts (is_at_least readsBefore readsHalf) (fun under => ?_) (fun over => ?_)
      · have doubled : before * 2 ≤ 60 :=
          Nat.le_trans (Nat.mul_le_mul_right 2 (Nat.le_of_lt (Nat.lt_of_not_le under)))
            (by decide : 30 * 2 ≤ 60)
        have fitting : before * 2 < 4294967296 :=
          Nat.lt_of_le_of_lt doubled (by decide : 60 < 4294967296)
        have twice : before ≤ before * 2 := at_least_itself (by decide)
        refine ends_with (reads_product readsBefore readsTwo fitting) ?_
        dsimp only [Spec.waitIsRight]
        exact ⟨Nat.le_trans something twice, doubled, fun set => absurd set notRaised,
          fun _ nothing => (nothing_is_less nothing something).elim, fun _ _ _ => rfl,
          fun _ past => absurd past (Nat.not_lt_of_ge doubled)⟩
      · have sixty : 60 ≤ before * 2 :=
          Nat.le_trans (by decide : 60 ≤ 30 * 2) (Nat.mul_le_mul_right 2 over)
        refine ends_with_number (by decide) ?_
        dsimp only [Spec.waitIsRight]
        exact ⟨by decide, Nat.le_refl 60, fun set => absurd set notRaised,
          fun _ nothing => (nothing_is_less nothing something).elim,
          fun _ _ fits => Nat.le_antisymm sixty fits, fun _ _ => rfl⟩
    · have doubled : before * 2 ≤ 60 :=
        Nat.le_trans (Nat.mul_le_mul_right 2 (Nat.le_of_lt nothing)) (by decide : 1 * 2 ≤ 60)
      refine ends_with_number (by decide) ?_
      dsimp only [Spec.waitIsRight]
      exact ⟨Nat.le_refl 1, by decide, fun _ => rfl, fun _ _ => rfl,
        fun _ something _ => absurd nothing (Nat.not_lt_of_ge something),
        fun _ past => absurd past (Nat.not_lt_of_ge doubled)⟩
  · have flag : bit isSetBack = 1 := congrArg bit raised
    have notLowered : ¬ bit isSetBack = 0 := fun zero => absurd (flag.symm.trans zero) (by decide)
    refine ends_with_number (by decide) ?_
    dsimp only [Spec.waitIsRight]
    exact ⟨Nat.le_refl 1, by decide, fun _ => rfl, fun _ _ => rfl,
      fun low _ _ => absurd low notLowered, fun low _ => absurd low notLowered⟩

theorem walked_sending :
    symProgExecTree (entryProgForBody Captured.program 1) [] 100
      (symProgEntry 1 Captured.body_1 [symbol .isize 0, symbol .isize 1]) = some
      (.splitBool (.cmp .le (taken .isize 0) (literal .isize 262144))
        (givesTruth false)
        (givesTest (.cmp .le (taken .isize 1)
          (.binOp .sub (literal .isize 262144) (taken .isize 0))))) := by
  first | exact rfl | (conv => lhs; reduce)

theorem right_sending : Answers Captured.program 1 Captured.body_1 Spec.sendingIsRight := by
  refine two rfl rfl rfl walked_sending fun env onTheWay length readsOnTheWay readsLength => ?_
  have readsMost : Reads env (literal .isize 262144) .isize 262144 := reads_literal (by decide)
  refine parts (is_at_most readsOnTheWay readsMost) (fun over => ?_) (fun within => ?_)
  · exact ends_with_false (says_no (over_alone over))
  · have readsRoom := reads_difference readsMost readsOnTheWay within
    exact ends_with_test (is_at_most readsLength readsRoom)
      (fun past => says_no (Nat.not_le_of_gt (sum_past within (Nat.lt_of_not_le past))))
      (fun inside => says_yes (sum_within within inside))

theorem longest_wait : Keeps Captured.program Spec.longestWait :=
  ⟨0, Captured.body_0, _, rfl, rfl, rfl, rfl, rfl, right_wait⟩

theorem may_send : Keeps Captured.program Spec.maySend :=
  ⟨1, Captured.body_1, _, rfl, rfl, rfl, rfl, rfl, right_sending⟩

public theorem verify : Expected.claim :=
  ⟨rfl, rfl, rfl, rfl, rfl, rfl,
    each_verified ⟨sound_of rfl right_wait, sound_of rfl right_sending, True.intro⟩,
    longest_wait, may_send⟩

end Proof
