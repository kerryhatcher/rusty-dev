import Aeneas
import Gate.Code.Funs
import Gate.Proofs
open Aeneas Aeneas.Std Result
open Gate

/-! The theorem statements of the verified core. A person must review every change to this
file. The proofs are in `Gate/Proofs.lean`. -/

namespace Gate.Spec

/-- The level is at most 3. Level n is reached if and only if tiers 1 to n are all full. -/
theorem level_reached_spec (l1 l2 l3 : Bool) :
    gate.level_reached l1 l2 l3 ⦃ r =>
      r.val ≤ 3 ∧
      (1 ≤ r.val ↔ l1 = true) ∧
      (2 ≤ r.val ↔ l1 = true ∧ l2 = true) ∧
      (r.val = 3 ↔ l1 = true ∧ l2 = true ∧ l3 = true) ⦄ :=
  Proofs.level_reached_proof l1 l2 l3

/-- With `fail-on = never`, no finding blocks the gate. -/
theorem blocking_never_spec (e w : U32) :
    gate.blocking gate.Threshold.Never e w ⦃ r => r.val = 0 ⦄ :=
  Proofs.blocking_never_proof e w

/-- With `fail-on = error`, the blocking count is the number of errors. -/
theorem blocking_error_spec (e w : U32) :
    gate.blocking gate.Threshold.Error e w ⦃ r => r.val = e.val ⦄ :=
  Proofs.blocking_error_proof e w

/-- With `fail-on = warn`, the blocking count is errors plus warnings, capped at `u32::MAX`.
There is no precondition. -/
theorem blocking_warn_spec (e w : U32) :
    gate.blocking gate.Threshold.Warn e w ⦃ r => r.val = min (e.val + w.val) U32.max ⦄ :=
  Proofs.blocking_warn_proof e w

/-- With `fail-on = error`, the gate passes if and only if there are no errors. -/
theorem gate_passed_error_spec (e w : U32) :
    gate.gate_passed gate.Threshold.Error e w ⦃ r => (r = true ↔ e.val = 0) ⦄ :=
  Proofs.gate_passed_error_proof e w

/-- With `fail-on = warn`, the gate passes if and only if there are no errors and no warnings. -/
theorem gate_passed_warn_spec (e w : U32) :
    gate.gate_passed gate.Threshold.Warn e w ⦃ r => (r = true ↔ e.val = 0 ∧ w.val = 0) ⦄ :=
  Proofs.gate_passed_warn_proof e w

/-- With `fail-on = never`, the gate always passes. -/
theorem gate_passed_never_spec (e w : U32) :
    gate.gate_passed gate.Threshold.Never e w ⦃ r => r = true ⦄ :=
  Proofs.gate_passed_never_proof e w

end Gate.Spec
