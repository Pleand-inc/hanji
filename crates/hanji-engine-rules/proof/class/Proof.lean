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

theorem admitted : BodyStaticAdmittedV2 Captured.program Captured.body_0 = true := by
  decide +kernel

theorem right_in : ∀ part, part < 16 →
    isRightIn Captured.program 0 Captured.body_0 Spec.classIsRight 16 part = true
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
  | 12, _ => by decide +kernel
  | 13, _ => by decide +kernel
  | 14, _ => by decide +kernel
  | 15, _ => by decide +kernel
  | _ + 16, below => not_past below

theorem right : IsRight Captured.program 0 Captured.body_0 Spec.classIsRight :=
  right_in_parts 16 (Nat.succ_pos 15) right_in

theorem verified : Verified Captured.program Captured.program.bodies 0 :=
  And.intro (fun found => verified_of found admitted right) True.intro

theorem class_of : RulesInV2.Keeps Captured.program Spec.classOf :=
  ⟨0, Captured.body_0, _, rfl, rfl, rfl, rfl, rfl, answers rfl admitted right⟩

public theorem verify : Expected.claim :=
  ⟨rfl, rfl, rfl, rfl, rfl, rfl, each_verified safe verified, class_of⟩

end Proof
