// Library Checker Convolution にひたすら投げたメモ
// 
// - ひたすら `#[inline]` を書く ... 意味ない
// - 演算子系の実装にクロージャを使わない ... 意味ない
// - `red` に `if` を使わない ... 意味ない

const P: u32 = 998244353;
const N: u32 = 998244351;
const RR: u64 = 932051910;

/// Constraint: `x < P * 2^32`
pub(crate) const fn f(mut x: u64) -> u32 {
    debug_assert!(x < (P as u64)<<32);
    x += N.wrapping_mul(x as _) as u64 * P as u64;
    red((x>>32) as _)
}

/// Constraint: `x < 4599987193 = floor(P * 2^32 / RR)`
pub(crate) const fn mont(x: u64) -> u32 {
    debug_assert!(x < 4599987193);
    f(x*RR)
}
const fn red(x: u32) -> u32 { if P <= x {x-P} else {x} }
pub const fn mul(x: u32, y: u32) -> u32 { f(x as u64 * y as u64) }


#[derive(Clone, Copy, PartialOrd, Ord, PartialEq, Eq, Hash)]
pub struct Fp(u32);
type MaxInt = i64;

impl Fp {
    pub const P: usize = P as _;
    
    pub fn new(x: impl TryInto<MaxInt>) -> Fp { Fp(mont(x.try_into().ok().unwrap().rem_euclid(P as _) as _)) }
    /// Constraint: `x < 4.59e9`
    pub const fn raw(val: usize) -> Fp { Fp(mont(val as _)) }
    
    pub const fn val(self) -> u32 { f(self.0 as _) }
    pub const fn inv(self) -> Fp { self.pow((P-2) as _) }
    pub const fn pow(self, mut n: usize) -> Fp {
        let (mut x, mut y) = (self.0, mont(1));
        while n != 0 {
            if n&1 == 1 { y = mul(y, x); }
            x = mul(x, x);
            n >>= 1;
        }
        Fp(y)
    }
    // pub const fn pow_inv(self, n: usize) -> Fp { self.pow(P as usize-1-n) }
}



use std::{fmt::*, ops::*};
macro_rules! a {
    ($T:ident, $f:ident, $t:tt) => {
        impl $T for Fp { fn $f(&mut self, r: Fp) { *self = *self $t r; } }
        impl<U: TryInto<MaxInt>> $T<U> for Fp { fn $f(&mut self, r: U) { *self = *self $t Fp::new(r); } }
    };
    ($T:ident, $f:ident, $($t:tt)*) => {
        impl $T for Fp { type Output = Fp; fn $f(self, r: Fp) -> Fp { (($($t)*) as fn(Fp, Fp) -> Fp)(self, r) } }
        impl<U: TryInto<MaxInt>> $T<U> for Fp { type Output = Fp; fn $f(self, r: U) -> Fp { Fp::$f(self, Fp::new(r)) } }
    };
}
a!(Add, add, |l, r| Fp(red(l.0+r.0)));
a!(Sub, sub, |l, r| Fp(red(P+l.0-r.0)));
a!(Mul, mul, |l, r| Fp(mul(l.0, r.0)));
a!(Div, div, |l, r| l*r.inv());
a!(AddAssign, add_assign, +);
a!(SubAssign, sub_assign, -);
a!(MulAssign, mul_assign, *);
a!(DivAssign, div_assign, /);

impl Display for Fp { fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result { write!(f, "{}", self.val()) } }
impl Debug for Fp { fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result { write!(f, "{}", self.val()) } }



#[cfg(test)]
mod tests {
    use rand::{prelude::*, rng};
    use super::*;
    
    #[test]
    fn test_fp_by_rand() {
        let mut rng = rng();
        for _ in 0..1000 {
            let (x, y) = (rng.random_range(0..P as usize), rng.random_range(0..P as usize));
            assert_eq!(Fp::raw(x)+Fp::raw(y), Fp::raw(x+y));
            assert_eq!(Fp::raw(x)-Fp::raw(y), Fp::raw(P as usize+x-y));
            assert_eq!(Fp::raw(x)*Fp::raw(y), Fp::new(x*y));
            if x != 0 {
                assert_eq!(Fp::raw(x).inv() * Fp::raw(x), Fp::raw(1));
            }
        }
    }
}
