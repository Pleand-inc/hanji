module
prelude
public import Rules
public import Anneal.InitLemmas
public import Anneal.MirWp

@[expose] public section

namespace Bodies

open Trusted.MirAst Trusted.MirSemantics Rules Anneal.InitLemmas Anneal.MirWp

def number (width : IntWidth) (value : Nat) : Val :=
  .scalar ⟨width, false, BitVec.ofNat 128 value⟩

theorem bits_of {width : IntWidth} {value : Nat} (small : value < intWidthModulus width) :
    (BitVec.ofNat 128 value).toNat = value :=
  bv_toNat_ofNat_of_lt (Nat.lt_of_lt_of_le small (intWidthModulus_le_pow_128 width))

theorem number_of {width : IntWidth} {value : Val}
    (valid : checkVal value (.int width false) = true) :
    ∃ read, read < intWidthModulus width ∧ value = number width read := by
  let ⟨bits, same, kept⟩ := checkVal_int_iff.mp valid
  have read : bits.toNat = Nat.mod bits.toNat (intWidthModulus width) := by
    rw [← toNat_truncateBits width bits, kept]
  have small : bits.toNat < intWidthModulus width := by
    rw [read]
    exact Nat.mod_lt _ (intWidth_modulus_pos width)
  have whole : bits = BitVec.ofNat 128 bits.toNat :=
    bitVec_eq_of_toNat_eq (bits_of small).symm
  refine ⟨bits.toNat, small, ?_⟩
  rw [same]
  exact congrArg (fun known => Val.scalar ⟨width, false, known⟩) whole

noncomputable def Sound (program : Program) (id : DefId) (body : Body) : Prop :=
  Trusted.MirSemantics.getElem? program.bodies id = some body →
    BodyVerified program id body (fun _ => True)

noncomputable def AllSound (program : Program) : List Body → DefId → Prop
  | [], _ => True
  | body :: rest, id => Sound program id body ∧ AllSound program rest (id + 1)

theorem sound_of {program : Program} {id : DefId} {body : Body}
    {isRight : List Nat → Nat → Prop} (admitted : BodyStaticAdmitted program body = true)
    (answers : Answers program id body isRight) : Sound program id body :=
  fun found => ⟨found, admitted, fun args valid _ => (answers args valid).2.1.1⟩

theorem sound_from {program : Program} : ∀ (bodies : List Body) (start : DefId),
    AllSound program bodies start → ∀ (steps : Nat) (body : Body),
      Trusted.MirSemantics.getElem? bodies steps = some body →
        Sound program (start + steps) body
  | [], _, _, steps, _, found => by
    cases steps <;> cases found
  | first :: _, start, sound, 0, body, found => by
    have parts : Sound program start first ∧ AllSound program _ (start + 1) := sound
    have same : first = body := Option.some.inj found
    rw [← same]
    exact parts.1
  | first :: rest, start, sound, steps + 1, body, found => by
    have parts : Sound program start first ∧ AllSound program rest (start + 1) := sound
    have later := sound_from rest (start + 1) parts.2 steps body found
    rw [Nat.add_right_comm start 1 steps] at later
    exact later

theorem each_verified {program : Program} (sound : AllSound program program.bodies 0) :
    ∀ (id : DefId) (body : Body),
      Trusted.MirSemantics.getElem? program.bodies id = some body →
        BodyVerified program id body (fun _ => True) := by
  intro id body found
  have known := sound_from program.bodies 0 sound id body found
  rw [Nat.zero_add] at known
  exact known found

end Bodies

end
