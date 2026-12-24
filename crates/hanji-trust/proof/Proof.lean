module
prelude
public import Expected
import Rules
import Bodies
import Cases
import Numbers

namespace Proof

open Trusted.MirAst Trusted.MirSemantics Anneal.MirWp
open Anneal.MirSymExec Anneal.MirSymExecCall Anneal.MirSymExec.SymTree
open Rules Bodies Numbers

set_option maxRecDepth 100000

theorem admitted_opening : BodyStaticAdmitted Captured.program Captured.body_0 = true := by
  decide +kernel

theorem opening_always :
    Cases.isRightAlways Captured.program 0 Captured.body_0 Spec.openingIsRight = true := by
  decide +kernel

theorem right_opening : Answers Captured.program 0 Captured.body_0
    (fun args result => Spec.openingIsRight args result = true) :=
  Cases.answers rfl admitted_opening opening_always

theorem admitted_counting : BodyStaticAdmitted Captured.program Captured.body_1 = true := by
  decide +kernel

theorem counting_always :
    Cases.isRightAlways Captured.program 1 Captured.body_1 Spec.countingIsRight = true := by
  decide +kernel

theorem right_counting : Answers Captured.program 1 Captured.body_1
    (fun args result => Spec.countingIsRight args result = true) :=
  Cases.answers rfl admitted_counting counting_always

theorem walked_place :
    symProgExecTree (entryProgForBody Captured.program 2) [] 100
      (symProgEntry 2 Captured.body_2 [symbol .i64 0, symbol .i64 1]) = some
      (.splitBool (.cmp .le (taken .i64 1) (taken .i64 0))
        (givesTest (.cmp .lt (.binOp .sub (taken .i64 1) (taken .i64 0))
          (literal .i64 7776000)))
        (givesTruth true)) := by
  first | exact rfl | (conv => lhs; reduce)

theorem right_place : Answers Captured.program 2 Captured.body_2 Spec.placeIsRight := by
  refine two rfl rfl rfl walked_place fun env signedAt now readsSignedAt readsNow => ?_
  have readsTerm : Reads env (literal .i64 7776000) .i64 7776000 := reads_literal (by decide)
  refine parts (is_at_most readsNow readsSignedAt) (fun later => ?_) (fun earlier => ?_)
  · have held : signedAt ≤ now := Nat.le_of_lt (Nat.lt_of_not_le later)
    have readsPassed := reads_difference readsNow readsSignedAt held
    exact ends_with_test (is_below readsPassed readsTerm)
      (fun ended => says_no (Nat.not_lt_of_ge (sum_within held (Nat.le_of_not_lt ended))))
      (fun lasting => says_yes (sum_past held lasting))
  · have ahead : signedAt < signedAt + 7776000 :=
      Nat.lt_of_lt_of_le (Nat.lt_succ_self signedAt)
        (Nat.add_le_add_left (by decide : 1 ≤ 7776000) signedAt)
    exact ends_with_true (says_yes (Nat.lt_of_le_of_lt earlier ahead))

theorem may_open : Keeps Captured.program Spec.mayOpen :=
  ⟨0, Captured.body_0, _, rfl, rfl, rfl, rfl, rfl, right_opening⟩

theorem approval_counts : Keeps Captured.program Spec.approvalCounts :=
  ⟨1, Captured.body_1, _, rfl, rfl, rfl, rfl, rfl, right_counting⟩

theorem place_holds : Keeps Captured.program Spec.placeHolds :=
  ⟨2, Captured.body_2, _, rfl, rfl, rfl, rfl, rfl, right_place⟩

public theorem verify : Expected.claim :=
  ⟨rfl, rfl, rfl, rfl, rfl, rfl,
    each_verified ⟨sound_of admitted_opening right_opening,
      sound_of admitted_counting right_counting, sound_of rfl right_place, True.intro⟩,
    may_open, approval_counts, place_holds⟩

end Proof
