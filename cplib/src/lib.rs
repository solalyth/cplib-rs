// #[allow(unused_imports)]
pub(crate) use crate as cplib;

pub const LOCAL: bool = true;



pub mod prelude;


pub mod algo {
    pub mod rolling_hash;
    pub mod lcs;
    
    pub mod func;
    
    pub mod lis;
    
    pub mod smawk;
    pub mod monotone_minima;
    pub mod maxflow;
    pub mod mincostflow;
    pub mod mincostflow_scaling;
    
    // pub mod seq;
}


pub mod bbst {
    pub mod implicit_treap;
    pub mod splay_tree;
    pub mod bucket_list;
    pub mod bucket_map;
    pub mod bucket_multimap;
    pub mod bucket_set;
    pub mod bucket_multiset;
}


pub mod seq {
    pub mod sa_lcp;
    pub mod sa_lcp_slow;
    pub mod suffix_tree;
}


pub mod const_fp {
    pub mod fp;
    pub mod fps998;
}


pub mod ds {
    pub mod unionfind;
    pub mod unionfind_potential;
    pub mod unionfind_rollback;
    pub mod csr;
    pub mod segtree;
    
    pub mod trie;
    pub mod binary_trie;
    pub mod persistent_segtree;
    
    
    // pub mod foldable_deque;
    // pub mod sparse_segtree;
    pub mod convex_hull_trick_deque;
    pub mod convex_hull_trick_set;
    pub mod convex_hull_trick_bucket;
    pub mod dyn_lichao_tree;
    pub mod slope_trick;
    pub mod slope_trick_bucket;
    pub mod disjoint_sparse_table;
    
    // pub mod wavelet_matrix;
    pub mod bitset;
    
    // pub mod rolling_hash_deque;
    // pub mod priority_queue;
}

pub mod ds_sub {
    pub mod foldable_deque;
}


// pub mod geo_float {
//     pub mod base;
// }

pub mod geo_int {
    pub mod base;
    pub mod convex_hull;
    pub mod polygon;
    pub mod closest_pair;
}


pub mod graph {
    pub mod tree_old;
    pub mod tree;
    pub mod hld;
    // pub mod euler_tour;
    
    pub mod scc;
    pub mod centroid;
    pub mod cartesian_tree;
    
}



pub mod math {
    pub mod internal {
        pub mod func;
        pub mod rand;
        pub mod montgomery64;
    }
    
    pub mod lpf_sieve;
    pub mod func;
    pub mod modtable;
    
    pub mod quotient_list;
    pub mod xor_convolution;
    pub mod minplus_convolution;
    
    pub mod digit_decomp;
    pub mod binom_sum;
    
    pub mod quadratic;
    pub mod fast_factorize;
}


pub mod misc {
}

pub mod mod998 {
    pub mod mont;
    pub mod fps;
    pub mod table;
    pub mod matrix;
}


pub mod traits {
    pub mod prelude {
        pub use super::{
            grid::*,
            char_util::*,
            iter_util::*,
            int_util::*,
            vec_util::*,
        };
    }
    
    pub mod grid;
    pub mod char_util;
    pub mod iter_util;
    pub mod int_util;
    pub mod vec_util;
}


pub mod util {
    pub mod input;
    pub mod output;
    pub mod fastio;
    pub mod macros;
    pub mod func;
    pub mod debug;
    
    pub mod global;
    
    pub mod order;
    pub mod clock;
}
