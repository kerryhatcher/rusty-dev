//! The gate decision: which level a project reaches and how many findings block the gate.
//!
//! This module is the verified core of Bessemer. The Lean project in `proofs/` proves
//! properties of these functions for all inputs. Keep it to safe code with integers,
//! booleans, and plain enums, so that Charon and Aeneas can extract it. Do not add `dyn`,
//! function pointers, floats, `String`, or calls into other crates. Refer to
//! `VERIFICATION.md`.

/// When the gate fails. The engine converts `FailOn` into this type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Threshold {
    /// Fail on errors.
    Error,
    /// Fail on errors and warnings.
    Warn,
    /// Never fail.
    Never,
}

/// True when every counted rule of a tier passes.
#[must_use]
pub fn tier_full(passed: u32, total: u32) -> bool {
    passed == total
}

/// Highest level reached, from 0 to 3. Level N needs tiers 1 to N to be full.
#[must_use]
pub fn level_reached(l1: bool, l2: bool, l3: bool) -> u8 {
    if l1 {
        if l2 { if l3 { 3 } else { 2 } } else { 1 }
    } else {
        0
    }
}

/// Number of failed rules that block the gate.
#[must_use]
pub fn blocking(threshold: Threshold, errors: u32, warnings: u32) -> u32 {
    match threshold {
        Threshold::Never => 0,
        Threshold::Error => errors,
        Threshold::Warn => errors + warnings,
    }
}

/// True when the gate passes.
#[must_use]
pub fn gate_passed(threshold: Threshold, errors: u32, warnings: u32) -> bool {
    blocking(threshold, errors, warnings) == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tier_is_full_only_when_all_pass() {
        assert!(tier_full(0, 0));
        assert!(tier_full(5, 5));
        assert!(!tier_full(4, 5));
    }

    #[test]
    fn level_needs_all_lower_tiers() {
        assert_eq!(level_reached(false, true, true), 0);
        assert_eq!(level_reached(true, false, true), 1);
        assert_eq!(level_reached(true, true, false), 2);
        assert_eq!(level_reached(true, true, true), 3);
        assert_eq!(level_reached(false, false, false), 0);
    }

    #[test]
    fn blocking_counts_by_threshold() {
        assert_eq!(blocking(Threshold::Never, 3, 4), 0);
        assert_eq!(blocking(Threshold::Error, 3, 4), 3);
        assert_eq!(blocking(Threshold::Warn, 3, 4), 7);
    }

    /// The loop that `build_report` used before it called this module.
    fn old_level(full: [bool; 3]) -> u8 {
        let mut level = 0u8;
        for (i, f) in full.into_iter().enumerate() {
            if f {
                level = u8::try_from(i + 1).unwrap();
            } else {
                break;
            }
        }
        level
    }

    #[test]
    fn level_matches_the_old_loop_for_all_inputs() {
        for bits in 0..8u8 {
            let full = [bits & 1 != 0, bits & 2 != 0, bits & 4 != 0];
            assert_eq!(level_reached(full[0], full[1], full[2]), old_level(full));
        }
    }

    #[test]
    fn blocking_matches_the_old_match_for_small_inputs() {
        for e in 0..6u32 {
            for w in 0..6u32 {
                assert_eq!(blocking(Threshold::Never, e, w), 0);
                assert_eq!(blocking(Threshold::Error, e, w), e);
                assert_eq!(blocking(Threshold::Warn, e, w), e + w);
                assert_eq!(gate_passed(Threshold::Warn, e, w), e + w == 0);
            }
        }
    }

    #[test]
    fn gate_passes_when_nothing_blocks() {
        assert!(gate_passed(Threshold::Error, 0, 9));
        assert!(!gate_passed(Threshold::Warn, 0, 1));
        assert!(gate_passed(Threshold::Never, 5, 5));
    }
}
