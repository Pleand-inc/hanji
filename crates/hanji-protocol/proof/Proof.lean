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

theorem walked_length :
    symProgExecTree (entryProgForBody Captured.program 0) [] 100
      (symProgEntry 0 Captured.body_0 [symbol .isize 0]) = some
      (.splitBool (.cmp .ne (taken .isize 0) (literal .isize 0))
        (givesTruth false)
        (givesTest (.cmp .le (taken .isize 0) (literal .isize 1048576)))) := by
  first | exact rfl | (conv => lhs; reduce)

theorem right_length : Answers Captured.program 0 Captured.body_0 Spec.lengthIsRight := by
  refine one rfl rfl rfl walked_length fun env named readsNamed => ?_
  have readsZero : Reads env (literal .isize 0) .isize 0 := reads_literal (by decide)
  have readsMost : Reads env (literal .isize 1048576) .isize 1048576 := reads_literal (by decide)
  refine parts (is_another readsNamed readsZero) (fun nothing => ?_) (fun something => ?_)
  · exact ends_with_false
      (says_no (fun both => nothing (fun zero => nothing_is_less zero both.1)))
  · exact ends_with_test (is_at_most readsNamed readsMost)
      (fun past => says_no (fun both => past both.2))
      (fun inside => says_yes (And.intro (something_of something) inside))

theorem walked_drawer :
    symProgExecTree (entryProgForBody Captured.program 1) [] 100
      (symProgEntry 1 Captured.body_1 [symbol .i16 0, symbol .i16 1]) = some
      (.splitBool (.cmp .lt (taken .i16 1) (literal .i16 2))
        (.splitBool (.cmp .eq (taken .i16 0) (literal .i16 0))
          (.splitBool (.cmp .ge (taken .i16 0) (taken .i16 1))
            (gives (taken .i16 0))
            (gives (.binOp .sub (taken .i16 1) (literal .i16 1))))
          (givesNumber .i16 1))
        (givesNumber .i16 0)) := by
  first | exact rfl | (conv => lhs; reduce)

theorem right_drawer : Answers Captured.program 1 Captured.body_1 Spec.drawerIsRight := by
  refine two rfl rfl rfl walked_drawer fun env share rowsOfTheTab readsShare readsRows => ?_
  have readsZero : Reads env (literal .i16 0) .i16 0 := reads_literal (by decide)
  have readsOne : Reads env (literal .i16 1) .i16 1 := reads_literal (by decide)
  have readsTwo : Reads env (literal .i16 2) .i16 2 := reads_literal (by decide)
  refine parts (is_below readsRows readsTwo) (fun shared => ?_) (fun whole => ?_)
  · have two_rows : 2 ≤ rowsOfTheTab := Nat.le_of_not_lt shared
    have past_one : 1 < rowsOfTheTab := Nat.lt_of_lt_of_le (by decide : 1 < 2) two_rows
    have one_row : 1 ≤ rowsOfTheTab := Nat.le_of_lt past_one
    refine parts (is_equal readsShare readsZero) (fun something => ?_) (fun nothing => ?_)
    · have least : 1 ≤ share := something_of something
      refine parts (is_at_least readsShare readsRows) (fun inside => ?_) (fun past => ?_)
      · have below : share < rowsOfTheTab := Nat.lt_of_not_le inside
        refine ends_with readsShare ?_
        dsimp only [Spec.drawerIsRight]
        exact ⟨Nat.le_of_lt below, fun few => absurd few shared, fun _ => And.intro least below,
          fun _ _ => rfl⟩
      · refine ends_with (reads_difference readsRows readsOne one_row) ?_
        dsimp only [Spec.drawerIsRight]
        exact ⟨Nat.sub_le rowsOfTheTab 1, fun few => absurd few shared,
          fun _ => And.intro (Nat.le_sub_of_add_le two_rows) (Nat.sub_lt one_row (by decide)),
          fun _ less => absurd past (Nat.not_le_of_gt less)⟩
    · refine ends_with_number (by decide) ?_
      dsimp only [Spec.drawerIsRight]
      exact ⟨one_row, fun few => absurd few shared,
        fun _ => And.intro (Nat.le_refl 1) past_one,
        fun some _ => (nothing_is_less nothing some).elim⟩
  · refine ends_with_number (by decide) ?_
    dsimp only [Spec.drawerIsRight]
    exact ⟨Nat.zero_le rowsOfTheTab, fun _ => rfl,
      fun enough => absurd whole (Nat.not_lt_of_ge enough),
      fun some less =>
        absurd whole (Nat.not_lt_of_ge (Nat.succ_le_of_lt (Nat.lt_of_le_of_lt some less)))⟩

theorem is_a_length : Keeps Captured.program Spec.isALength :=
  ⟨0, Captured.body_0, _, rfl, rfl, rfl, rfl, rfl, right_length⟩

theorem rows_of_a_drawer : Keeps Captured.program Spec.rowsOfADrawer :=
  ⟨1, Captured.body_1, _, rfl, rfl, rfl, rfl, rfl, right_drawer⟩

public theorem verify : Expected.claim :=
  ⟨rfl, rfl, rfl, rfl, rfl, rfl,
    each_verified ⟨sound_of rfl right_length, sound_of rfl right_drawer, True.intro⟩,
    is_a_length, rows_of_a_drawer⟩

end Proof
