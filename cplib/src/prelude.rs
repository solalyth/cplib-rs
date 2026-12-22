pub use std::{
    collections::{VecDeque, HashMap, HashSet, BTreeMap, BTreeSet, BinaryHeap},
    cmp::{Ordering, Reverse},
    mem::{replace, take},
    iter::repeat_n,
};

pub use crate::cplib::{
    *,
    LOCAL,
    ds::{segtree::*, csr::Edge},
    math::modtable::O,
    algo::func::*,
    traits::prelude::*,
    util::output::{out, end},
};
