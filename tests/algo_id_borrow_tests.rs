//! `AlgoId: Borrow<str>` lets maps keyed on `AlgoId` be probed with `&str`.

use proptest::prelude::*;
use std::collections::hash_map::DefaultHasher;
use std::collections::{BTreeMap, HashMap};
use std::hash::{Hash, Hasher};
use tantra_core::AlgoId;

fn hash_of<T: Hash + ?Sized>(v: &T) -> u64 {
    let mut h = DefaultHasher::new();
    v.hash(&mut h);
    h.finish()
}

#[test]
fn hashmap_lookup_by_str() {
    let mut m: HashMap<AlgoId, u8> = HashMap::new();
    m.insert(AlgoId::new("algo-1"), 7);
    assert_eq!(m.get("algo-1"), Some(&7));
    assert_eq!(m.get("algo-2"), None);
}

#[test]
fn btreemap_lookup_by_str() {
    let mut m: BTreeMap<AlgoId, u8> = BTreeMap::new();
    m.insert(AlgoId::new("algo-1"), 7);
    assert_eq!(m.get("algo-1"), Some(&7));
    assert_eq!(m.get("algo-2"), None);
}

proptest! {
    #[test]
    fn hash_agrees_with_str(s in ".{0,40}") {
        prop_assert_eq!(hash_of(&AlgoId::new(s.clone())), hash_of(s.as_str()));
    }
}
