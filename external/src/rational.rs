use std::{
    fmt::*,
    iter::{Product, Sum},
    ops::*,
    str::FromStr,
};
use num::{BigInt, BigRational, One, ToPrimitive, Zero};

const P: u64 = 998244353;

fn mod_p(x: &BigInt) -> u64 {
    let p = BigInt::from(P);
    let r = ((x % &p) + &p) % &p;
    r.to_u64().unwrap()
}

fn mod_pow(mut a: u64, mut e: u64) -> u64 {
    let mut y = 1u64;
    while e != 0 {
        if e & 1 == 1 { y = y * a % P; }
        a = a * a % P;
        e >>= 1;
    }
    y
}

/// `ac_library::ModInt998244353` および `mod998::mont::Fp` を置き換えて使うためのデバッグ用有理数型。
///
/// 内部に [`BigRational`] を持つため `Copy` ではない点に注意。
/// `Display` / `Debug` では既約分数（例: `3/2`, `-5`）を表示する。
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Rational(pub BigRational);

impl Default for Rational {
    fn default() -> Self { Self(BigRational::zero()) }
}

impl Rational {
    pub fn new(x: impl Into<BigInt>) -> Self { Self(BigRational::from_integer(x.into())) }
    pub fn from_ratio(numer: impl Into<BigInt>, denom: impl Into<BigInt>) -> Self {
        Self(BigRational::new(numer.into(), denom.into()))
    }
    pub fn raw(val: u32) -> Self { Self::new(val) }
    pub const fn modulus() -> u32 { P as u32 }

    /// `mod 998244353` での値を返す。分母が `998244353` の倍数のとき panic する。
    pub fn val(&self) -> u32 {
        let num = mod_p(self.0.numer());
        let den = mod_p(self.0.denom());
        assert!(den != 0, "denominator is divisible by {P}: {}", self.0);
        (num * mod_pow(den, P - 2) % P) as u32
    }

    pub fn inv(&self) -> Self { Self(self.0.recip()) }

    pub fn pow(&self, n: impl TryInto<i32>) -> Self {
        Self(self.0.pow(n.try_into().ok().unwrap()))
    }

    pub fn _inv(n: usize) -> Self {
        assert!(n != 0);
        Self(BigRational::new(BigInt::one(), BigInt::from(n)))
    }

    pub fn _calc(_n: usize) {}
}

macro_rules! impl_from_int {
    ($($t:ty),*) => {
        $(
            impl From<$t> for Rational {
                fn from(x: $t) -> Self { Self::new(x) }
            }
        )*
    };
}
impl_from_int!(i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, BigInt);

impl From<BigRational> for Rational {
    fn from(r: BigRational) -> Self { Self(r) }
}

impl FromStr for Rational {
    type Err = <BigRational as FromStr>::Err;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        BigRational::from_str(s).map(Self)
    }
}

macro_rules! impl_ops {
    ($Trait:ident, $method:ident, $AssignTrait:ident, $assign_method:ident, $op:tt) => {
        impl $Trait for Rational {
            type Output = Self;
            fn $method(self, r: Self) -> Self { Self(self.0 $op r.0) }
        }
        impl $Trait<&Rational> for Rational {
            type Output = Self;
            fn $method(self, r: &Self) -> Self { Self(self.0 $op &r.0) }
        }
        impl $Trait<Rational> for &Rational {
            type Output = Rational;
            fn $method(self, r: Rational) -> Rational { Rational(&self.0 $op r.0) }
        }
        impl $Trait<&Rational> for &Rational {
            type Output = Rational;
            fn $method(self, r: &Rational) -> Rational { Rational(&self.0 $op &r.0) }
        }
        impl<U: Into<BigInt>> $Trait<U> for Rational {
            type Output = Self;
            fn $method(self, r: U) -> Self { Self(self.0 $op BigRational::from_integer(r.into())) }
        }
        impl<U: Into<BigInt>> $Trait<U> for &Rational {
            type Output = Rational;
            fn $method(self, r: U) -> Rational { Rational(&self.0 $op BigRational::from_integer(r.into())) }
        }

        impl $AssignTrait for Rational {
            fn $assign_method(&mut self, r: Self) { self.0.$assign_method(r.0); }
        }
        impl $AssignTrait<&Rational> for Rational {
            fn $assign_method(&mut self, r: &Self) { self.0.$assign_method(&r.0); }
        }
        impl<U: Into<BigInt>> $AssignTrait<U> for Rational {
            fn $assign_method(&mut self, r: U) { self.0.$assign_method(BigRational::from_integer(r.into())); }
        }
    };
}

impl_ops!(Add, add, AddAssign, add_assign, +);
impl_ops!(Sub, sub, SubAssign, sub_assign, -);
impl_ops!(Mul, mul, MulAssign, mul_assign, *);
impl_ops!(Div, div, DivAssign, div_assign, /);

impl Neg for Rational {
    type Output = Self;
    fn neg(self) -> Self { Self(-self.0) }
}
impl Neg for &Rational {
    type Output = Rational;
    fn neg(self) -> Rational { Rational(-&self.0) }
}

impl Sum for Rational {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::default(), |acc, x| acc + x)
    }
}
impl<'a> Sum<&'a Self> for Rational {
    fn sum<I: Iterator<Item = &'a Self>>(iter: I) -> Self {
        iter.fold(Self::default(), |acc, x| acc + x)
    }
}
impl Product for Rational {
    fn product<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::new(1), |acc, x| acc * x)
    }
}
impl<'a> Product<&'a Self> for Rational {
    fn product<I: Iterator<Item = &'a Self>>(iter: I) -> Self {
        iter.fold(Self::new(1), |acc, x| acc * x)
    }
}

impl Display for Rational {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result { write!(f, "{}", self.0) }
}
impl Debug for Rational {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result { write!(f, "{}", self.0) }
}



#[cfg(test)]
mod tests {
    use super::*;
    use ac_library::ModInt998244353 as Fp;

    #[test]
    fn test_rational_ops() {
        let a = Rational::new(3);
        let b = Rational::raw(2);
        let c = &a / &b;
        assert_eq!(format!("{c}"), "3/2");
        assert_eq!(format!("{c:?}"), "3/2");
        assert_eq!(c.val(), (Fp::new(3) / Fp::new(2)).val());

        let mut x = Rational::from(5);
        x += 2;
        x -= Rational::from_ratio(1, 3);
        x *= &b;
        x /= 4;
        assert_eq!(format!("{x}"), "10/3");
        assert_eq!(x.val(), ((Fp::new(5) + Fp::new(2) - Fp::new(1) / Fp::new(3)) * Fp::new(2) / Fp::new(4)).val());

        assert_eq!(c.pow(3u64), Rational::from_ratio(27, 8));
        assert_eq!(c.pow(3usize), Rational::from_ratio(27, 8));
        assert_eq!(c.inv(), Rational::from_ratio(2, 3));
        assert_eq!(Rational::_inv(5), Rational::from_ratio(1, 5));

        let v = vec![Rational::new(1), Rational::from_ratio(1, 2), Rational::from_ratio(1, 3)];
        assert_eq!(v.iter().sum::<Rational>(), Rational::from_ratio(11, 6));
        assert_eq!(v.iter().product::<Rational>(), Rational::from_ratio(1, 6));
        assert_eq!("-7/4".parse::<Rational>().unwrap(), Rational::from_ratio(-7, 4));
    }
}
