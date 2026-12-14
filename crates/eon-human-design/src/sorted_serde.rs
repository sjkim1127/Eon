//! Serializers that write hash collections in sorted order.
//!
//! `HashMap` / `HashSet` iteration order changes from run to run, so serializing
//! them directly makes identical input produce different JSON.

use serde::{Serialize, Serializer};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

pub(crate) fn map<S, K, V>(map: &HashMap<K, V>, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
    K: Ord + Serialize,
    V: Serialize,
{
    map.iter().collect::<BTreeMap<_, _>>().serialize(serializer)
}

pub(crate) fn set<S, T>(set: &HashSet<T>, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
    T: Ord + Serialize,
{
    set.iter().collect::<BTreeSet<_>>().serialize(serializer)
}
