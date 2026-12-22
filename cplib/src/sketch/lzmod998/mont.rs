//! Lazy Montgomery reduction
//! 
//! fps で計測したところ 0.9 倍くらいにはなるが……

pub const P: u32 = 998244353;
const Q: u32 = 998244351;
const RR: u64 = 932051910;

/// Constraint: `x < P * 2^32`
pub(crate) const fn f(mut x: u64) -> u32 {
    debug_assert!(x < (P as u64)<<32);
    x += Q.wrapping_mul(x as _) as u64 * P as u64;
    (x>>32) as _
}

/// Constraint: `x < 4599987193 = floor(P * 2^32 / RR)`
pub(crate) const fn mont(x: u64) -> u32 {
    debug_assert!(x < 4599987193);
    f(x*RR)
}
const fn red(x: u32, p: u32) -> u32 { if p <= x {x-p} else {x} }
pub const fn mul(x: u32, y: u32) -> u32 { f(x as u64 * y as u64) }



#[derive(Clone, Copy)]
pub struct Fp(pub u32);
type MaxInt = i64;

static mut INV: Vec<Fp> = vec![];

impl Fp {
    pub fn new(x: impl TryInto<MaxInt>) -> Fp { Fp(mont(x.try_into().ok().unwrap().rem_euclid(P as _) as _)) }
    /// `u32` で表せる範囲なら受理可能。
    pub const fn raw(val: u32) -> Fp { Fp(mont(val as _)) }
    
    pub const fn val(self) -> u32 { red(f(self.0 as _), P) }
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
    
    /// `INV[n]` を返す。
    #[allow(static_mut_refs)]
    pub fn _inv(n: usize) -> Fp { assert!(n != 0); unsafe {INV[n]} }
    
    /// `INV[..n]` を計算する。
    #[allow(static_mut_refs)]
    pub fn _calc(n: usize) { unsafe {
        if n <= INV.len() { return; }
        let mut m = n.max(INV.len()*2);
        if INV.is_empty() { INV = vec![Fp(0), Fp::raw(1)]; m = m.max(1000); }
        for i in INV.len()..=m {
            let t = -INV[P as usize % i] * Fp::raw((P as usize / i) as _);
            INV.push(t);
        }
    } }
}



// implement Add, Sub, Mul, Div, and their Assign
use std::{cmp::Ordering, fmt::*, hash::*, ops::*};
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
a!(Add, add, |l, r| Fp(red(l.0+r.0, 2*P)));
a!(Sub, sub, |l, r| Fp(red(2*P+l.0-r.0, 2*P)));
a!(Mul, mul, |l, r| Fp(mul(l.0, r.0)));
a!(Div, div, |l, r| l*r.inv());
a!(AddAssign, add_assign, +);
a!(SubAssign, sub_assign, -);
a!(MulAssign, mul_assign, *);
a!(DivAssign, div_assign, /);

impl Neg for Fp { type Output = Fp; fn neg(self) -> Fp { Fp(red(2*P-self.0, 2*P)) } }
impl PartialEq for Fp { fn eq(&self, r: &Self) -> bool { red(self.0, P) == red(r.0, P) } }
impl Eq for Fp {}
impl PartialOrd for Fp { fn partial_cmp(&self, r: &Self) -> Option<Ordering> { Some(self.cmp(r)) } }
impl Ord for Fp { fn cmp(&self, r: &Self) -> Ordering { red(self.0, P).cmp(&red(r.0, P)) } }
impl Hash for Fp { fn hash<H: Hasher>(&self, state: &mut H) { red(self.0, P).hash(state) } }
impl Display for Fp { fn fmt(&self, f: &mut Formatter<'_>) -> Result { write!(f, "{}", self.val()) } }
impl Debug for Fp { fn fmt(&self, f: &mut Formatter<'_>) -> Result { write!(f, "{}", self.val()) } }



#[cfg(test)]
mod tests {
    use rand::{prelude::*, rng};
    use super::*;
    
    #[test]
    fn test_fp_by_rand() {
        let mut rng = rng();
        for _ in 0..1000 {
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
