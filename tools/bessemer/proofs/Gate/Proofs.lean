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

theorem blocking_warn_proof (e w : U32) (h : e.val + w.val ≤ U32.max) :
    gate.blocking gate.Threshold.Warn e w ⦃ r => r.val = e.val + w.val ⦄ := by
  unfold gate.blocking
  step*

theorem gate_passed_error_proof (e w : U32) :
    gate.gate_passed gate.Threshold.Error e w ⦃ r => (r = true ↔ e.val = 0) ⦄ := by
  simp only [gate.gate_passed, gate.blocking]
  simp [WP.spec_ok]
  constructor
  · intro h
    simp [h]
  · intro h
    scalar_tac

end Gate.Proofs
