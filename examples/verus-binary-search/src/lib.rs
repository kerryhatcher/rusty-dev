//! A binary search with a contract that Verus proves for every input.
//!
//! The contract has two parts. If the function returns `Some(i)`, the index is in bounds and
//! `v[i]` equals the key. If it returns `None`, the key is not in the slice. Refer to
//! `VERIFICATION.md` for the scope of the proof and the trusted assumptions.

use vstd::prelude::*;

verus! {

/// True when the slice is sorted in ascending order. This is a specification function: it
/// exists only for the proof and Verus removes it from the compiled code.
pub open spec fn sorted(v: Seq<u64>) -> bool {
    forall|i: int, j: int| 0 <= i <= j < v.len() ==> v[i] <= v[j]
}

/// Find `key` in `v`.
///
/// The caller must give a sorted slice (`requires`). The function does not check this,
/// because the check would cost as much as a linear search.
pub fn binary_search(v: &[u64], key: u64) -> (r: Option<usize>)
    requires
        sorted(v@),
    ensures
        match r {
            Some(i) => i < v.len() && v[i as int] == key,
            None => forall|i: int| 0 <= i < v.len() ==> v[i] != key,
        },
{
    let mut lo: usize = 0;
    let mut hi: usize = v.len();
    while lo < hi
        invariant
            lo <= hi <= v.len(),
            sorted(v@),
            forall|i: int| 0 <= i < lo ==> v[i] < key,
            forall|i: int| hi <= i < v.len() ==> v[i] > key,
        // The loop ends because the distance between `lo` and `hi` gets smaller in each round.
        decreases hi - lo,
    {
        let mid = lo + (hi - lo) / 2;
        if v[mid] == key {
            return Some(mid);
        } else if v[mid] < key {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    None
}

} // verus!
