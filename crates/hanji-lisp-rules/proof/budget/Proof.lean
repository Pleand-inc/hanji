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

theorem walked_fits :
    symProgExecTree (entryProgForBody Captured.program 0) [] 100
      (symProgEntry 0 Captured.body_0
        [symbol .isize 0, symbol .isize 1, symbol .isize 2]) = some
      (.splitBool (.cmp .le (taken .isize 0) (taken .isize 2))
        (givesTruth false)
        (givesTest (.cmp .le (taken .isize 1)
          (.binOp .sub (taken .isize 2) (taken .isize 0))))) := by
  first | exact rfl | (conv => lhs; reduce)

theorem right_fits : Answers Captured.program 0 Captured.body_0 Spec.fitsIsRight := by
  refine three rfl rfl rfl walked_fits
    fun env used cost limit readsUsed readsCost readsLimit => ?_
  refine parts (is_at_most readsUsed readsLimit) (fun over => ?_) (fun within => ?_)
  · exact ends_with_false (says_no (over_alone over))
  · have readsRoom := reads_difference readsLimit readsUsed within
    exact ends_with_test (is_at_most readsCost readsRoom)
      (fun past => says_no (Nat.not_le_of_gt (sum_past within (Nat.lt_of_not_le past))))
      (fun inside => says_yes (sum_within within inside))

theorem walked_after :
    symProgExecTree (entryProgForBody Captured.program 1) [] 100
      (symProgEntry 1 Captured.body_1 [symbol .isize 0, symbol .isize 1]) = some
      (.splitBool (.cmp .gt (taken .isize 1)
          (.binOp .sub (literal .isize 18446744073709551615) (taken .isize 0)))
        (gives (.binOp .add (taken .isize 0) (taken .isize 1)))
        (givesNumber .isize 18446744073709551615)) := by
  first | exact rfl | (conv => lhs; reduce)

theorem right_after : Answers Captured.program 1 Captured.body_1 Spec.afterIsRight := by
  refine two rfl rfl rfl walked_after fun env used cost readsUsed readsCost => ?_
  have smallUsed : used < 18446744073709551616 := readsUsed.1
  have readsMost : Reads env (literal .isize 18446744073709551615) .isize
      18446744073709551615 := reads_literal (by decide)
  have most : used ≤ 18446744073709551615 := Nat.le_of_lt_succ smallUsed
  have readsRoom := reads_difference readsMost readsUsed most
  refine parts (is_above readsCost readsRoom) (fun within => ?_) (fun over => ?_)
  · have inside : used + cost ≤ 18446744073709551615 :=
      sum_within most (Nat.le_of_not_lt within)
    have fitting : used + cost < 18446744073709551616 := Nat.lt_succ_of_le inside
    refine ends_with (reads_sum readsUsed readsCost fitting) ?_
    dsimp only [Spec.afterIsRight]
    exact ⟨fun _ => rfl, fun past => absurd past (Nat.not_lt_of_ge inside)⟩
  · have past : 18446744073709551615 < used + cost := sum_past most over
    refine ends_with_number (by decide) ?_
    dsimp only [Spec.afterIsRight]
    exact ⟨fun fits => absurd past (Nat.not_lt_of_ge fits), fun _ => rfl⟩

theorem fits : Keeps Captured.program Spec.fits :=
  ⟨0, Captured.body_0, _, rfl, rfl, rfl, rfl, rfl, right_fits⟩

theorem after : Keeps Captured.program Spec.after :=
  ⟨1, Captured.body_1, _, rfl, rfl, rfl, rfl, rfl, right_after⟩

public theorem verify : Expected.claim :=
  ⟨rfl, rfl, rfl, rfl, rfl, rfl,
    each_verified ⟨sound_of rfl right_fits, sound_of rfl right_after, True.intro⟩, fits, after⟩

end Proof
