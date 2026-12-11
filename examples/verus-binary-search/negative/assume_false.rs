// This file passes `verus negative/assume_false.rs` but FAILS with `--no-cheating`.
// The body returns `None` and uses `assume(false)` to make the proof succeed. An `assume`
// is a trusted assumption that nobody checks. The no-cheating mode rejects it.
// CI checks both runs.
use vstd::prelude::*;

verus! {

pub open spec fn sorted(v: Seq<u64>) -> bool {
    forall|i: int, j: int| 0 <= i <= j < v.len() ==> v[i] <= v[j]
}

pub fn binary_search(v: &[u64], key: u64) -> (r: Option<usize>)
    requires
        sorted(v@),
    ensures
        match r {
            Some(i) => i < v.len() && v[i as int] == key,
            None => forall|i: int| 0 <= i < v.len() ==> v[i] != key,
        },
{
    assume(false);
    None
}

fn main() {}

} // verus!
