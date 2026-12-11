import Aeneas
import Gate.Code.Funs
open Aeneas Aeneas.Std Result
open Gate

namespace Gate.Proofs

theorem level_reached_proof (l1 l2 l3 : Bool) :
    gate.level_reached l1 l2 l3 ⦃ r =>
      r.val ≤ 3 ∧
      (1 ≤ r.val ↔ l1 = true) ∧
      (2 ≤ r.val ↔ l1 = true ∧ l2 = true) ∧
      (r.val = 3 ↔ l1 = true ∧ l2 = true ∧ l3 = true) ⦄ := by
  cases l1 <;> cases l2 <;> cases l3 <;> simp [gate.level_reached, WP.spec_ok]

theorem blocking_never_proof (e w : U32) :
    gate.blocking gate.Threshold.Never e w ⦃ r => r.val = 0 ⦄ := by
  simp [gate.blocking, WP.spec_ok]

theorem blocking_error_proof (e w : U32) :
    gate.blocking gate.Threshold.Error e w ⦃ r => r.val = e.val ⦄ := by
  simp [gate.blocking, WP.spec_ok]

/-- The Aeneas model of `u32::saturating_add`: the sum, capped at `u32::MAX`. The model is part
of the trusted base (the Aeneas model of the standard library). -/
theorem saturating_add_val (e w : U32) :
    (core.num.U32.saturating_add e w).val = min (e.val + w.val) U32.max := by
  simp only [core.num.U32.saturating_add, UScalar.saturating_add]
  have hmax : (UScalar.max UScalarTy.U32 : Nat) = U32.max := UScalar.max_UScalarTy_U32_eq
  have hbits : (2 : Nat) ^ UScalarTy.U32.numBits = 4294967296 := by
    simp [UScalarTy.numBits]
  have hlt : min (UScalar.max UScalarTy.U32) (e.val + w.val) < 2 ^ UScalarTy.U32.numBits := by
    rw [hbits, hmax, U32.max_eq]
    omega
  change (BitVec.ofNat UScalarTy.U32.numBits (min (UScalar.max UScalarTy.U32) (e.val + w.val))).toNat = _
  rw [BitVec.toNat_ofNat, Nat.mod_eq_of_lt hlt, hmax, min_comm]

theorem blocking_warn_proof (e w : U32) :
    gate.blocking gate.Threshold.Warn e w ⦃ r => r.val = min (e.val + w.val) U32.max ⦄ := by
  unfold gate.blocking
  simp only [WP.spec_ok]
  exact saturating_add_val e w

theorem gate_passed_error_proof (e w : U32) :
    gate.gate_passed gate.Threshold.Error e w ⦃ r => (r = true ↔ e.val = 0) ⦄ := by
  simp only [gate.gate_passed, gate.blocking]
  simp [WP.spec_ok]
  constructor
  · intro h
    simp [h]
  · intro h
    scalar_tac

theorem gate_passed_never_proof (e w : U32) :
    gate.gate_passed gate.Threshold.Never e w ⦃ r => r = true ⦄ := by
  simp [gate.gate_passed, gate.blocking, WP.spec_ok]

theorem gate_passed_warn_proof (e w : U32) :
    gate.gate_passed gate.Threshold.Warn e w ⦃ r => (r = true ↔ e.val = 0 ∧ w.val = 0) ⦄ := by
  simp only [gate.gate_passed, gate.blocking]
  simp [WP.spec_ok]
  have hv := saturating_add_val e w
  have hm := U32.max_eq
  constructor
  · intro h
    rw [h] at hv
    simp at hv
    omega
  · rintro ⟨h1, h2⟩
    apply UScalar.eq_of_val_eq
    rw [hv, h1, h2]
    simp

end Gate.Proofs
