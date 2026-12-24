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

theorem walked_input :
    symProgExecTree (entryProgForBody Captured.program 0) [] 100
      (symProgEntry 0 Captured.body_0 [symbol .isize 0, symbol .isize 1]) = some
      (.splitBool (.cmp .le (taken .isize 0) (literal .isize 4194304))
        (givesTruth false)
        (givesTest (.cmp .le (taken .isize 1)
          (.binOp .sub (literal .isize 4194304) (taken .isize 0))))) := by
  first | exact rfl | (conv => lhs; reduce)

theorem right_input : Answers Captured.program 0 Captured.body_0 Spec.inputIsRight := by
  refine two rfl rfl rfl walked_input fun env waiting more readsWaiting readsMore => ?_
  have readsMost : Reads env (literal .isize 4194304) .isize 4194304 := reads_literal (by decide)
  refine parts (is_at_most readsWaiting readsMost) (fun over => ?_) (fun within => ?_)
  · exact ends_with_false (says_no (over_alone over))
  · have readsRoom := reads_difference readsMost readsWaiting within
    exact ends_with_test (is_at_most readsMore readsRoom)
      (fun past => says_no (Nat.not_le_of_gt (sum_past within (Nat.lt_of_not_le past))))
      (fun inside => says_yes (sum_within within inside))

theorem walked_place :
    symProgExecTree (entryProgForBody Captured.program 1) [] 100
      (symProgEntry 1 Captured.body_1 [symbol .isize 0, symbol .isize 1]) = some
      (.splitBool (.cmp .ne (taken .isize 0) (literal .isize 0))
        (givesTruth false)
        (givesTest (.cmp .le (taken .isize 0) (taken .isize 1)))) := by
  first | exact rfl | (conv => lhs; reduce)

theorem right_place : Answers Captured.program 1 Captured.body_1 Spec.placeIsRight := by
  refine two rfl rfl rfl walked_place fun env placeFrom1 tabs readsPlace readsTabs => ?_
  have readsZero : Reads env (literal .isize 0) .isize 0 := reads_literal (by decide)
  refine parts (is_another readsPlace readsZero) (fun nothing => ?_) (fun something => ?_)
  · exact ends_with_false
      (says_no (fun both => nothing (fun zero => nothing_is_less zero both.1)))
  · exact ends_with_test (is_at_most readsPlace readsTabs)
      (fun past => says_no (fun both => past both.2))
      (fun inside => says_yes (And.intro (something_of something) inside))

theorem input_fits : Keeps Captured.program Spec.inputFits :=
  ⟨0, Captured.body_0, _, rfl, rfl, rfl, rfl, rfl, right_input⟩

theorem is_a_place : Keeps Captured.program Spec.isAPlace :=
  ⟨1, Captured.body_1, _, rfl, rfl, rfl, rfl, rfl, right_place⟩

public theorem verify : Expected.claim :=
  ⟨rfl, rfl, rfl, rfl, rfl, rfl,
    each_verified ⟨sound_of rfl right_input, sound_of rfl right_place, True.intro⟩,
    input_fits, is_a_place⟩

end Proof
