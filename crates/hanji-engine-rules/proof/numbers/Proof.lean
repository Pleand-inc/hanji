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

def grown : SymPathTree :=
  gives (.binOp .add (.binOp .mul (taken .i16 0) (literal .i16 10)) (taken .i16 1))

theorem walked_parameter :
    symProgExecTree (entryProgForBody Captured.program 0) [] 100
      (symProgEntry 0 Captured.body_0 [symbol .i16 0, symbol .i16 1]) = some
      (.splitBool (.cmp .gt (taken .i16 1) (literal .i16 9))
        (.splitBool (.cmp .le (taken .i16 0) (literal .i16 6552))
          (.splitBool (.cmp .eq (taken .i16 0) (literal .i16 6553))
            (givesNumber .i16 65535)
            (.splitBool (.cmp .le (taken .i16 1) (literal .i16 5))
              (givesNumber .i16 65535)
              grown))
          grown)
        (gives (taken .i16 0))) := by
  first | exact rfl | (conv => lhs; reduce)

theorem right_parameter :
    Answers Captured.program 0 Captured.body_0 Spec.parameterIsRight := by
  refine two rfl rfl rfl walked_parameter fun env value digit readsValue readsDigit => ?_
  have smallValue : value < 65536 := readsValue.1
  have smallDigit : digit < 65536 := readsDigit.1
  have readsNine : Reads env (literal .i16 9) .i16 9 := reads_literal (by decide)
  have readsTen : Reads env (literal .i16 10) .i16 10 := reads_literal (by decide)
  have readsFive : Reads env (literal .i16 5) .i16 5 := reads_literal (by decide)
  have readsEvery : Reads env (literal .i16 6552) .i16 6552 := reads_literal (by decide)
  have readsLast : Reads env (literal .i16 6553) .i16 6553 := reads_literal (by decide)
  have grows : value * 10 + digit < 65536 → digit ≤ 9 →
      Holds (entryProgForBody Captured.program 0) env Spec.parameterIsRight [value, digit]
        grown := by
    intro fitting isDigit
    have fittingTens : value * 10 < 65536 :=
      Nat.lt_of_le_of_lt (Nat.le_add_right (value * 10) digit) fitting
    have inside : value * 10 + digit ≤ 65535 := Nat.le_of_lt_succ fitting
    have ten : value ≤ value * 10 := at_least_itself (by decide)
    refine ends_with
      (reads_sum (reads_product readsValue readsTen fittingTens) readsDigit fitting) ?_
    dsimp only [Spec.parameterIsRight]
    exact ⟨Nat.le_trans ten (Nat.le_add_right (value * 10) digit), inside,
      fun noDigit => absurd isDigit (Nat.not_le_of_gt noDigit), fun _ _ => rfl,
      fun _ over => absurd over (Nat.not_lt_of_ge inside)⟩
  have stays : 65535 < value * 10 + digit → digit ≤ 9 →
      Spec.parameterIsRight [value, digit] 65535 := by
    intro over isDigit
    dsimp only [Spec.parameterIsRight]
    exact ⟨Nat.le_of_lt_succ smallValue, Nat.le_refl 65535,
      fun noDigit => absurd isDigit (Nat.not_le_of_gt noDigit),
      fun _ fitting => absurd over (Nat.not_lt_of_ge fitting), fun _ _ => rfl⟩
  refine parts (is_above readsDigit readsNine) (fun isAboveNot => ?_) (fun isNoDigit => ?_)
  · have isDigit : digit ≤ 9 := Nat.le_of_not_lt isAboveNot
    refine parts (is_at_most readsValue readsEvery) (fun above => ?_) (fun within => ?_)
    · have past : 6553 ≤ value := Nat.succ_le_of_lt (Nat.lt_of_not_le above)
      refine parts (is_equal readsValue readsLast) (fun another => ?_) (fun last => ?_)
      · have further : 6553 < value := Nat.lt_of_le_of_ne past (fun same => another same.symm)
        have tens : 6554 * 10 ≤ value * 10 := Nat.mul_le_mul_right 10 (Nat.succ_le_of_lt further)
        have over : 65535 < value * 10 + digit :=
          Nat.lt_of_lt_of_le (by decide : 65535 < 6554 * 10)
            (Nat.le_trans tens (Nat.le_add_right (value * 10) digit))
        exact ends_with_number (by decide) (stays over isDigit)
      · refine parts (is_at_most readsDigit readsFive) (fun over => ?_) (fun under => ?_)
        · have six : 6 ≤ digit := Nat.succ_le_of_lt (Nat.lt_of_not_le over)
          have past_the_last : 65535 < value * 10 + digit := by
            rw [last]
            exact Nat.lt_of_lt_of_le (by decide : 65535 < 6553 * 10 + 6)
              (Nat.add_le_add_left six (6553 * 10))
          exact ends_with_number (by decide) (stays past_the_last isDigit)
        · have fitting : value * 10 + digit < 65536 := by
            rw [last]
            exact Nat.lt_of_le_of_lt (Nat.add_le_add_left under (6553 * 10))
              (by decide : 6553 * 10 + 5 < 65536)
          exact grows fitting isDigit
    · have fitting : value * 10 + digit < 65536 :=
        Nat.lt_of_le_of_lt (Nat.add_le_add (Nat.mul_le_mul_right 10 within) isDigit)
          (by decide : 6552 * 10 + 9 < 65536)
      exact grows fitting isDigit
  · refine ends_with readsValue ?_
    dsimp only [Spec.parameterIsRight]
    exact ⟨Nat.le_refl value, Nat.le_of_lt_succ smallValue, fun _ => rfl,
      fun isDigit _ => absurd isDigit (Nat.not_le_of_gt isNoDigit),
      fun isDigit _ => absurd isDigit (Nat.not_le_of_gt isNoDigit)⟩

theorem walked_forward :
    symProgExecTree (entryProgForBody Captured.program 1) [] 100
      (symProgEntry 1 Captured.body_1 [symbol .i16 0, symbol .i16 1, symbol .i16 2]) = some
      (.splitBool (.cmp .ge (taken .i16 0) (taken .i16 2))
        (.splitBool (.cmp .ge (taken .i16 1) (.binOp .sub (taken .i16 2) (taken .i16 0)))
          (gives (.binOp .add (taken .i16 0) (taken .i16 1)))
          (gives (taken .i16 2)))
        (gives (taken .i16 2))) := by
  first | exact rfl | (conv => lhs; reduce)

theorem right_forward : Answers Captured.program 1 Captured.body_1 Spec.forwardIsRight := by
  refine three rfl rfl rfl walked_forward
    fun env place count last readsPlace readsCount readsLast => ?_
  have smallLast : last < 65536 := readsLast.1
  refine parts (is_at_least readsPlace readsLast) (fun before => ?_) (fun reached => ?_)
  · have within : place ≤ last := Nat.le_of_lt (Nat.lt_of_not_le before)
    have readsRoom := reads_difference readsLast readsPlace within
    refine parts (is_at_least readsCount readsRoom) (fun inside => ?_) (fun past => ?_)
    · have below : place + count < last := sum_below within (Nat.lt_of_not_le inside)
      have fitting : place + count < 65536 := Nat.lt_trans below smallLast
      refine ends_with (reads_sum readsPlace readsCount fitting) ?_
      dsimp only [Spec.forwardIsRight]
      exact ⟨Nat.le_of_lt below, fun _ => rfl,
        fun over => absurd over (Nat.not_lt_of_ge (Nat.le_of_lt below))⟩
    · have reaches : last ≤ place + count := sum_reaches within past
      refine ends_with readsLast ?_
      dsimp only [Spec.forwardIsRight]
      exact ⟨Nat.le_refl last, fun fits => Nat.le_antisymm reaches fits, fun _ => rfl⟩
  · have reaches : last ≤ place + count := Nat.le_trans reached (Nat.le_add_right place count)
    refine ends_with readsLast ?_
    dsimp only [Spec.forwardIsRight]
    exact ⟨Nat.le_refl last, fun fits => Nat.le_antisymm reaches fits, fun _ => rfl⟩

theorem walked_back :
    symProgExecTree (entryProgForBody Captured.program 2) [] 100
      (symProgEntry 2 Captured.body_2 [symbol .i16 0, symbol .i16 1, symbol .i16 2]) = some
      (.splitBool (.cmp .le (taken .i16 0) (taken .i16 2))
        (.splitBool (.cmp .ge (taken .i16 1) (.binOp .sub (taken .i16 0) (taken .i16 2)))
          (gives (.binOp .sub (taken .i16 0) (taken .i16 1)))
          (gives (taken .i16 2)))
        (gives (taken .i16 2))) := by
  first | exact rfl | (conv => lhs; reduce)

theorem right_back : Answers Captured.program 2 Captured.body_2 Spec.backIsRight := by
  refine three rfl rfl rfl walked_back
    fun env place count first readsPlace readsCount readsFirst => ?_
  refine parts (is_at_most readsPlace readsFirst) (fun behind => ?_) (fun reached => ?_)
  · have within : first ≤ place := Nat.le_of_lt (Nat.lt_of_not_le behind)
    have readsRoom := reads_difference readsPlace readsFirst within
    refine parts (is_at_least readsCount readsRoom) (fun inside => ?_) (fun past => ?_)
    · have below : first + count < place := sum_below within (Nat.lt_of_not_le inside)
      have held : count ≤ place :=
        Nat.le_trans (Nat.le_add_left count first) (Nat.le_of_lt below)
      refine ends_with (reads_difference readsPlace readsCount held) ?_
      dsimp only [Spec.backIsRight]
      exact ⟨Nat.le_sub_of_add_le (Nat.le_of_lt below), fun _ => Nat.sub_add_cancel held,
        fun over => absurd over (Nat.not_lt_of_ge (Nat.le_of_lt below))⟩
    · have reaches : place ≤ first + count := sum_reaches within past
      refine ends_with readsFirst ?_
      dsimp only [Spec.backIsRight]
      exact ⟨Nat.le_refl first, fun fits => Nat.le_antisymm fits reaches, fun _ => rfl⟩
  · have reaches : place ≤ first + count := Nat.le_trans reached (Nat.le_add_right first count)
    refine ends_with readsFirst ?_
    dsimp only [Spec.backIsRight]
    exact ⟨Nat.le_refl first, fun fits => Nat.le_antisymm fits reaches, fun _ => rfl⟩

theorem walked_fits :
    symProgExecTree (entryProgForBody Captured.program 3) [] 100
      (symProgEntry 3 Captured.body_3
        [symbol .isize 0, symbol .isize 1, symbol .isize 2]) = some
      (.splitBool (.cmp .le (taken .isize 0) (taken .isize 2))
        (givesTruth false)
        (givesTest (.cmp .le (taken .isize 1)
          (.binOp .sub (taken .isize 2) (taken .isize 0))))) := by
  first | exact rfl | (conv => lhs; reduce)

theorem right_fits : Answers Captured.program 3 Captured.body_3 Spec.fitsIsRight := by
  refine three rfl rfl rfl walked_fits
    fun env held added limit readsHeld readsAdded readsLimit => ?_
  refine parts (is_at_most readsHeld readsLimit) (fun over => ?_) (fun within => ?_)
  · exact ends_with_false (says_no (over_alone over))
  · have readsRoom := reads_difference readsLimit readsHeld within
    exact ends_with_test (is_at_most readsAdded readsRoom)
      (fun past => says_no (Nat.not_le_of_gt (sum_past within (Nat.lt_of_not_le past))))
      (fun inside => says_yes (sum_within within inside))

theorem walked_changed :
    symProgExecTree (entryProgForBody Captured.program 4) [] 100
      (symProgEntry 4 Captured.body_4 [symbol .i64 0, symbol .i64 1, symbol .i64 2]) = some
      (.splitBool (.cmp .gt (taken .i64 0) (taken .i64 1))
        (givesTest (.cmp .gt (taken .i64 1) (taken .i64 2)))
        (givesTruth true)) := by
  first | exact rfl | (conv => lhs; reduce)

theorem right_changed : Answers Captured.program 4 Captured.body_4 Spec.changedIsRight := by
  refine three rfl rfl rfl walked_changed
    fun env row reader present readsRow readsReader readsPresent => ?_
  refine parts (is_above readsRow readsReader) (fun older => ?_) (fun newer => ?_)
  · exact ends_with_test (is_above readsReader readsPresent)
      (fun behind => says_no (fun either => either.elim older behind))
      (fun ahead => says_yes (Or.inr ahead))
  · exact ends_with_true (says_yes (Or.inl newer))

theorem refuses_a_digit_past_the_limit : ¬ Spec.parameterIsRight [6553, 9] 3 :=
  fun kept => absurd kept.1 (by decide)

theorem refuses_a_movement_past_the_edge : ¬ Spec.forwardIsRight [0, 80, 79] 80 :=
  fun kept => absurd kept.1 (by decide)

theorem all_kept :
    Keeps Captured.program Spec.parameterAfter ∧
      Keeps Captured.program Spec.forwardWithin ∧
      Keeps Captured.program Spec.backWithin ∧
      Keeps Captured.program Spec.fits ∧
      Keeps Captured.program Spec.changedSince :=
  ⟨⟨0, Captured.body_0, _, rfl, rfl, rfl, rfl, rfl, right_parameter⟩,
    ⟨1, Captured.body_1, _, rfl, rfl, rfl, rfl, rfl, right_forward⟩,
    ⟨2, Captured.body_2, _, rfl, rfl, rfl, rfl, rfl, right_back⟩,
    ⟨3, Captured.body_3, _, rfl, rfl, rfl, rfl, rfl, right_fits⟩,
    ⟨4, Captured.body_4, _, rfl, rfl, rfl, rfl, rfl, right_changed⟩⟩

public theorem verify : Expected.claim :=
  ⟨rfl, rfl, rfl, rfl, rfl, rfl,
    each_verified ⟨sound_of rfl right_parameter, sound_of rfl right_forward,
      sound_of rfl right_back, sound_of rfl right_fits, sound_of rfl right_changed, True.intro⟩,
    all_kept⟩

end Proof
