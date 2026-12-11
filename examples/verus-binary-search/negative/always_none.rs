// This file must FAIL verification. It has the contract of `binary_search`, but the body
// returns `None` without a search. Verus cannot prove the `None` branch of the contract
// when the key is in the slice, so it reports "postcondition not satisfied".
// CI checks that `verus negative/always_none.rs` fails with that message.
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
    None
}

fn main() {}

} // verus!
