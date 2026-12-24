module
prelude
public import Expected
import Rules
import Bodies
import Cases

namespace Proof

open Trusted.MirAst Trusted.MirSemantics Rules Bodies Cases

set_option maxRecDepth 100000

theorem ends : everyBodyEnds Captured.program Captured.program.bodies 0 = true := by
  decide +kernel

theorem admitted : BodyStaticAdmitted Captured.program Captured.body_0 = true := by
  decide +kernel

theorem right :
    isRightAlways Captured.program 0 Captured.body_0 Spec.allowedIsRight = true := by
  decide +kernel

theorem allowed : Keeps Captured.program Spec.allowed :=
  ⟨0, Captured.body_0, _, rfl, rfl, rfl, rfl, rfl, answers rfl admitted right⟩

public theorem verify : Expected.claim :=
  ⟨rfl, rfl, rfl, rfl, rfl, rfl, each_verified (all_sound Captured.program.bodies 0 ends),
    allowed⟩

end Proof
