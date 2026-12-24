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

theorem walked_count :
    symProgExecTree (entryProgForBody Captured.program 0) [] 100
      (symProgEntry 0 Captured.body_0 [symbol .i16 0, symbol .i16 1]) = some
      (.splitBool (.cmp .ge (taken .i16 0) (taken .i16 1))
        (.splitBool (.cmp .eq (taken .i16 0) (literal .i16 0))
          (gives (taken .i16 0))
          (givesNumber .i16 1))
        (gives (taken .i16 1))) := by
  first | exact rfl | (conv => lhs; reduce)

theorem right_count : Answers Captured.program 0 Captured.body_0 Spec.countIsRight := by
  refine two rfl rfl rfl walked_count fun env asked limit readsAsked readsLimit => ?_
  have smallAsked : asked < 65536 := readsAsked.1
  have smallLimit : limit < 65536 := readsLimit.1
  have readsZero : Reads env (literal .i16 0) .i16 0 := reads_literal (by decide)
  refine parts (is_at_least readsAsked readsLimit) (fun below => ?_) (fun reached => ?_)
  · have under : asked < limit := Nat.lt_of_not_le below
    refine parts (is_equal readsAsked readsZero) (fun asks => ?_) (fun asksNothing => ?_)
    · refine ends_with readsAsked ?_
      dsimp only [Spec.countIsRight]
      exact ⟨Nat.le_of_lt under, fun nothing _ => absurd nothing asks, fun _ _ => rfl,
        fun reached => absurd reached below⟩
    · refine ends_with_number (by decide) ?_
      dsimp only [Spec.countIsRight]
      exact ⟨Nat.lt_of_le_of_lt (Nat.zero_le asked) under, fun _ _ => rfl,
        fun something _ => (nothing_is_less asksNothing something).elim,
        fun reached => absurd reached below⟩
  · refine ends_with readsLimit ?_
    dsimp only [Spec.countIsRight]
    exact ⟨Nat.le_refl limit,
      fun nothing some => (nothing_is_less nothing (Nat.le_trans some reached)).elim,
      fun _ inside => Nat.le_antisymm reached inside, fun _ => rfl⟩

theorem bounded_count : Keeps Captured.program Spec.boundedCount :=
  ⟨0, Captured.body_0, _, rfl, rfl, rfl, rfl, rfl, right_count⟩

public theorem verify : Expected.claim :=
  ⟨rfl, rfl, rfl, rfl, rfl, rfl, each_verified ⟨sound_of rfl right_count, True.intro⟩,
    bounded_count⟩

end Proof
