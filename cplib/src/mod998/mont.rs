// Library Checker Convolution にひたすら投げたメモ
// 
// - ひたすら `#[inline]` を書く ... 意味ない
// - 演算子系の実装にクロージャを使わない ... 意味ない
// - `red` に `if` を使わない ... 意味ない



pub const P: u32 = 998244353;
const Q: u32 = 998244351;
const RR: u64 = 932051910;

/// Constraint: `x < P * 2^32`
pub(crate) const fn f(x: u64) -> u32 { red(lzf(x)) }
const fn lzf(mut x: u64) -> u32 {
    debug_assert!(x < (P as u64)<<32);
    x += Q.wrapping_mul(x as _) as u64 * P as u64;
    (x>>32) as _
}

/// Constraint: `x < 2^32` (正確には `x < P * 2^32 / RR`)
pub(crate) const fn mont(x: u64) -> u32 {
    debug_assert!(x < 1<<32);
    f(x*RR)
}
const fn red(x: u32) -> u32 { if P <= x {x-P} else {x} }
pub const fn mul(x: u32, y: u32) -> u32 { f(x as u64 * y as u64) }



/// `PartialOrd` / `Ord` は Montgomery 内部表現の比較（大小比較ではなく `BTreeMap` 等のキー用）。
#[derive(Clone, Copy, PartialOrd, Ord, PartialEq, Eq, Hash, Default)]
pub struct Fp(pub u32);
type MaxInt = i64;

static mut INV: Vec<Fp> = vec![];

impl Fp {
    pub fn new(x: impl TryInto<MaxInt>) -> Fp { Fp(mont(x.try_into().ok().unwrap().rem_euclid(P as _) as _)) }
    /// `u32` で表せる範囲なら受理可能。
    pub const fn raw(val: u32) -> Fp { Fp(mont(val as _)) }
    
    pub const fn val(self) -> u32 { f(self.0 as _) }
    pub const fn inv(self) -> Fp { self.pow((P-2) as _) }
    pub const fn pow(self, mut n: usize) -> Fp {
        let (mut x, mut y) = (self.0 as u64, mont(1));
        while n != 0 {
            if n&1 == 1 { y = lzf(x*y as u64); }
            x = lzf(x*x) as _;
            n >>= 1;
        }
        Fp(red(y))
    }
    // pub const fn pow_inv(self, n: usize) -> Fp { self.pow(P as usize-1-n) }
    
    /// `INV[n]` を返す。
    pub fn _inv(n: usize) -> Fp { assert!(n != 0); unsafe {INV[n]} }
    
    /// `INV[..n]` を計算する。
    #[allow(static_mut_refs)]
    pub fn _calc(n: usize) { unsafe {
        if n <= INV.len() { return; }
        assert!(n <= P as usize);
        let mut m = n.max(INV.len()*2).min(P as usize - 1);
        if INV.is_empty() { INV = vec![Fp(0), Fp::raw(1)]; m = m.max(1000); }
        for i in INV.len()..=m {
            let t = -INV[P as usize % i] * Fp::raw((P as usize / i) as _);
            INV.push(t);
        }
    } }
}



// implement Add, Sub, Mul, Div, and their Assign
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

impl Neg for Fp { type Output = Fp; fn neg(self) -> Fp { Fp(red(P-self.0)) } }
impl Display for Fp { fn fmt(&self, f: &mut Formatter<'_>) -> Result { write!(f, "{}", self.val()) } }
impl Debug for Fp { fn fmt(&self, f: &mut Formatter<'_>) -> Result { write!(f, "{}", self.val()) } }



#[cfg(test)]
mod tests {
    use rand::{prelude::*, rng};
    use super::*;
    
    #[test]
    fn test_fp_by_rand() {
        let mut rng = rng();
        for _ in 0..10000 {
            let (x, y) = (rng.random_range(0..P), rng.random_range(0..P));
            let (mx, my) = (Fp::raw(x), Fp::raw(y));
            
            assert_eq!((mx+my).val(), (x+y)%P);
            assert_eq!((mx-my).val(), (x+P-y)%P);
            assert_eq!((mx*my).val() as u64, x as u64 * y as u64 % P as u64);
            if x != 0 {
                assert_eq!((mx * mx.inv()).val(), 1);
            }
        }
    }
}
