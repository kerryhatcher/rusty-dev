//! Ordinary tests on the same source that Verus proves. The proof covers every sorted input.
//! These tests show that the compiled code (without the proof code) runs as the contract says,
//! including the edge cases.

use verus_binary_search::binary_search;

#[test]
fn finds_every_element_of_small_sorted_slices() {
    // All sorted slices of length 0 to 6 over the values 0 to 3.
    for len in 0..=6usize {
        let mut v = vec![0u64; len];
        loop {
            if v.windows(2).all(|w| w[0] <= w[1]) {
                for key in 0..=4u64 {
                    match binary_search(&v, key) {
                        Some(i) => assert_eq!(v[i], key, "{v:?} {key}"),
                        None => assert!(!v.contains(&key), "{v:?} {key}"),
                    }
                }
            }
            // Next slice in counting order.
            let mut pos = 0;
            while pos < len && v[pos] == 3 {
                v[pos] = 0;
                pos += 1;
            }
            if pos == len {
                break;
            }
            v[pos] += 1;
        }
    }
}

#[test]
fn empty_slice_has_no_key() {
    assert_eq!(binary_search(&[], 7), None);
}

#[test]
fn extreme_values() {
    let v = [0, 1, u64::MAX - 1, u64::MAX];
    for (i, key) in v.iter().enumerate() {
        assert_eq!(binary_search(&v, *key), Some(i));
    }
    assert_eq!(binary_search(&v, 2), None);
}

#[test]
fn duplicates_return_one_matching_index() {
    let v = [1, 2, 2, 2, 3];
    let i = binary_search(&v, 2).expect("2 is in the slice");
    assert_eq!(v[i], 2);
}
