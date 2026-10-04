pub use std::{
    collections::{VecDeque, HashMap, HashSet, BTreeMap, BTreeSet, BinaryHeap},
    cmp::{Ordering, Reverse},
    mem::{replace, take}
};

pub use crate::cplib::{
    *,
    LOCAL,
    ds::{segtree::*, csr::Edge},
    math::{modtable::O, lpf_sieve::LpfSieve},
    algo::func::*,
    traits::prelude::*,
    util::output::{out, end},
};
