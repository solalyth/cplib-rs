use crate::cplib::mod998::mont::P;
pub use crate::cplib::mod998::mont::Fp;

static mut INV: Vec<Fp> = vec![];
static mut F: Vec<Fp> = vec![];
static mut FINV: Vec<Fp> = vec![];

/// usage: `a!($n: expr, $x: expr)`
/// 
/// `calc($n)` を呼び出して `unsafe{$x}` を計算する。
macro_rules! a { ($n:expr, $x:expr) => {{ O.calc($n); unsafe { let t = $x; debug_assert!(t.0 < P); t } }} }

pub const O: _O = _O;

pub struct _O;
#[allow(non_snake_case, static_mut_refs)]
impl _O {
    pub fn calc(&self, mut n: usize) {
        unsafe {
            if F.is_empty() {
                (INV, F, FINV) = (
                    vec![Fp(0), Fp::raw(1)],
                    vec![Fp::raw(1), Fp::raw(1)],
                    vec![Fp::raw(1), Fp::raw(1)],
                );
            }
            let len = F.len();
            if n < len { return; }
            assert!(n < P as usize);
            n = (n.max(len * 2) + 1).min(P as usize);

            for i in len..n {
                INV.push(-INV[P as usize % i] * Fp::raw((P as usize / i) as u32));
                F.push(F[i - 1] * Fp::raw(i as u32));
                FINV.push(FINV[i - 1] * INV[i]);
            }
        }
    }

    pub fn P(&self, n: usize, k: usize) -> Fp {
        if n < k { Fp(0) } else { a!(n, F[n] * FINV[n - k]) }
    }

    pub fn C(&self, n: usize, k: usize) -> Fp {
        if n < k { Fp(0) } else { a!(n, F[n] * FINV[k] * FINV[n - k]) }
    }

    pub fn M(&self, x: usize, y: usize) -> Fp { self.C(x + y, x) }

    pub fn MC(&self, k: &[usize]) -> Fp {
        let s = k.iter().sum::<usize>();
        a!(s, k.iter().fold(F[s], |t, &k| t * FINV[k]))
    }

    /// `n` 個のボールを `col` 色に塗る方法は重複組合せ `H(col, n) = [x^n] (1-x)^{-col}` と等しい。
    pub fn color(&self, n: usize, col: usize) -> Fp {
        if n == 0 { Fp::raw(1) } else { self.C(col + n - 1, n) }
    }

    /// `(0, 0) -> (a, b)` (always `y <= x + k`)
    pub fn grid_line(&self, a: usize, b: usize, k: i64) -> Fp {
        if !(0 <= k && b as i64 <= a as i64 + k) { return Fp(0); }
        self.C(a + b, a) - self.C(a + b, (a as i64 + k + 1) as usize)
    }

    pub fn F(&self, n: usize) -> Fp { a!(n, F[n]) }
    pub fn FINV(&self, n: usize) -> Fp { a!(n, FINV[n]) }
    pub fn INV(&self, n: usize) -> Fp { a!(n, INV[n]) }
    pub const fn MOD(&self) -> usize { P as usize }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::modtable::O as OldO;
    use rand::{prelude::*, rng};

    #[test]
    fn test_table_basic() {
        assert_eq!(O.MOD(), 998244353);
        assert_eq!(O.F(0).val(), 1);
        assert_eq!(O.FINV(0).val(), 1);
        assert_eq!(O.INV(0).val(), 0);
        assert_eq!(O.F(5).val(), 120);
        assert_eq!(O.C(5, 2).val(), 10);
        assert_eq!(O.C(3, 5).val(), 0);
        assert_eq!(O.P(5, 2).val(), 20);
        assert_eq!(O.P(3, 5).val(), 0);
        assert_eq!(O.M(2, 3).val(), 10);
        assert_eq!(O.MC(&[2, 3, 1]).val(), 60);
        assert_eq!(O.MC(&[]).val(), 1);
        assert_eq!(O.color(0, 0).val(), 1);
        assert_eq!(O.color(3, 0).val(), 0);
        assert_eq!(O.color(3, 4).val(), 20);
        assert_eq!(O.grid_line(3, 3, 0).val(), 5);
        assert_eq!(O.grid_line(2, 3, 0).val(), 0);
        assert_eq!(O.grid_line(2, 3, -1).val(), 0);

        for i in 1..=200 {
            assert_eq!((Fp::raw(i as u32) * O.INV(i)).val(), 1);
            assert_eq!((O.F(i) * O.FINV(i)).val(), 1);
        }
    }

    #[test]
    fn test_table_matches_modtable() {
        let _g = crate::math::modtable::TEST_LOCK.lock().unwrap();
        OldO.set(P as usize);
        let mut rng = rng();
        for _ in 0..1000 {
            let n = rng.random_range(0..=500);
            let k = rng.random_range(0..=500);
            assert_eq!(O.F(n).val() as usize, OldO.F(n));
            assert_eq!(O.FINV(n).val() as usize, OldO.FINV(n));
            assert_eq!(O.INV(n).val() as usize, OldO.INV(n));
            assert_eq!(O.P(n, k).val() as usize, OldO.P(n, k));
            assert_eq!(O.C(n, k).val() as usize, OldO.C(n, k));
            assert_eq!(O.M(n, k).val() as usize, OldO.M(n, k));
            assert_eq!(O.color(n, k).val() as usize, OldO.color(n, k));

            let gk = rng.random_range(-5..=20);
            assert_eq!(O.grid_line(n, k, gk).val() as usize, OldO.grid_line(n, k, gk));

            let m = rng.random_range(0..=8);
            let ks: Vec<usize> = (0..m).map(|_| rng.random_range(0..=50)).collect();
            assert_eq!(O.MC(&ks).val() as usize, OldO.MC(&ks));
        }
    }
}
