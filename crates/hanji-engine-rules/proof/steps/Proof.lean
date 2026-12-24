module
prelude
public import Expected
import Rules
import RulesInV2
import CasesInV2

namespace Proof

open Trusted.MirAst Trusted.MirSemantics Rules CasesInV2

set_option maxRecDepth 100000

theorem safe : programHasUnsafeCallV2 Captured.program = false := by
  decide +kernel

theorem admitted_next : BodyStaticAdmittedV2 Captured.program Captured.body_0 = true := by
  decide +kernel

theorem right_next_in : ∀ part, part < 12 →
    isRightIn Captured.program 0 Captured.body_0 Spec.nextStateIsRight 12 part = true
  | 0, _ => by decide +kernel
  | 1, _ => by decide +kernel
  | 2, _ => by decide +kernel
  | 3, _ => by decide +kernel
  | 4, _ => by decide +kernel
  | 5, _ => by decide +kernel
  | 6, _ => by decide +kernel
  | 7, _ => by decide +kernel
  | 8, _ => by decide +kernel
  | 9, _ => by decide +kernel
  | 10, _ => by decide +kernel
  | 11, _ => by decide +kernel
  | _ + 12, below => not_past below

theorem right_next : IsRight Captured.program 0 Captured.body_0 Spec.nextStateIsRight :=
  right_in_parts 12 (Nat.succ_pos 11) right_next_in

theorem admitted_action : BodyStaticAdmittedV2 Captured.program Captured.body_1 = true := by
  decide +kernel

theorem right_action_in : ∀ part, part < 12 →
    isRightIn Captured.program 1 Captured.body_1 Spec.actionIsRight 12 part = true
  | 0, _ => by decide +kernel
  | 1, _ => by decide +kernel
  | 2, _ => by decide +kernel
  | 3, _ => by decide +kernel
  | 4, _ => by decide +kernel
  | 5, _ => by decide +kernel
  | 6, _ => by decide +kernel
  | 7, _ => by decide +kernel
  | 8, _ => by decide +kernel
  | 9, _ => by decide +kernel
  | 10, _ => by decide +kernel
  | 11, _ => by decide +kernel
  | _ + 12, below => not_past below

theorem right_action : IsRight Captured.program 1 Captured.body_1 Spec.actionIsRight :=
  right_in_parts 12 (Nat.succ_pos 11) right_action_in

theorem verified : Verified Captured.program Captured.program.bodies 0 := by
  refine And.intro (fun found => verified_of found admitted_next right_next) ?_
  refine And.intro (fun found => verified_of found admitted_action right_action) ?_
  refine And.intro (ends (by decide +kernel) (by decide +kernel)) ?_
  refine And.intro (ends (by decide +kernel) (by decide +kernel)) ?_
  refine And.intro (ends (by decide +kernel) (by decide +kernel)) ?_
  refine And.intro (ends (by decide +kernel) (by decide +kernel)) ?_
  refine And.intro (ends (by decide +kernel) (by decide +kernel)) ?_
  refine And.intro (ends (by decide +kernel) (by decide +kernel)) ?_
  refine And.intro (ends (by decide +kernel) (by decide +kernel)) ?_
  refine And.intro (ends (by decide +kernel) (by decide +kernel)) ?_
  refine And.intro (ends (by decide +kernel) (by decide +kernel)) ?_
  refine And.intro (ends (by decide +kernel) (by decide +kernel)) ?_
  refine And.intro (ends (by decide +kernel) (by decide +kernel)) ?_
  refine And.intro (ends (by decide +kernel) (by decide +kernel)) ?_
  refine And.intro (ends (by decide +kernel) (by decide +kernel)) ?_
  refine And.intro (ends (by decide +kernel) (by decide +kernel)) ?_
  refine And.intro (ends (by decide +kernel) (by decide +kernel)) ?_
  refine And.intro (ends (by decide +kernel) (by decide +kernel)) ?_
  refine And.intro (ends (by decide +kernel) (by decide +kernel)) ?_
  refine And.intro (ends (by decide +kernel) (by decide +kernel)) ?_
  refine And.intro (ends (by decide +kernel) (by decide +kernel)) ?_
  refine And.intro (ends (by decide +kernel) (by decide +kernel)) ?_
  exact True.intro

theorem next_state : RulesInV2.Keeps Captured.program Spec.nextState :=
  ⟨0, Captured.body_0, _, rfl, rfl, rfl, rfl, rfl, answers rfl admitted_next right_next⟩

theorem action_of : RulesInV2.Keeps Captured.program Spec.actionOf :=
  ⟨1, Captured.body_1, _, rfl, rfl, rfl, rfl, rfl, answers rfl admitted_action right_action⟩

public theorem verify : Expected.claim :=
  ⟨rfl, rfl, rfl, rfl, rfl, rfl, each_verified safe verified, next_state, action_of⟩

end Proof
