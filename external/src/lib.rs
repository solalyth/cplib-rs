pub mod rational;
pub use rational::Rational;

pub use {
    // atcoder, yukicoder
    proconio::{
        input, input_interactive,
        marker::{Chars as chars, Usize1 as usize1}
    },
    itertools::{Itertools, iproduct},
    num::integer::{gcd, lcm, Roots},
    num::{Rational64, BigInt, BigRational},
    ac_library,
    
    // atcoder only
    superslice::Ext,
    rand
};
