use std::ops::{Add, AddAssign, Index, IndexMut, Mul, MulAssign, Neg, Sub, SubAssign};
use crate::cplib::mod998::mont::{P, f};
pub use crate::cplib::mod998::mont::Fp;

#[derive(Clone, PartialEq, Eq, Default)]
pub struct Matrix {
    pub h: usize,
    pub w: usize,
    dat: Vec<Fp>,
}

impl Matrix {
    pub fn new(h: usize, w: usize, mut f: impl FnMut(usize, usize) -> Fp) -> Self {
        let mut dat = Vec::with_capacity(h * w);
        for i in 0..h {
            for j in 0..w {
                dat.push(f(i, j));
            }
        }
        Self { h, w, dat }
    }

    pub fn id(n: usize) -> Self {
        let mut dat = vec![Fp(0); n * n];
        let one = Fp::raw(1);
        for i in 0..n {
            dat[i * (n + 1)] = one;
        }
        Self { h: n, w: n, dat }
    }

    pub fn pow(&self, mut n: usize) -> Self {
        assert_eq!(self.h, self.w);
        let mut res = Self::id(self.h);
        let mut base = self.clone();
        while n != 0 {
            if n & 1 == 1 {
                res *= &base;
            }
            n >>= 1;
            if n != 0 {
                base = &base * &base;
            }
        }
        res
    }

    pub fn mul_vec(&self, v: &[Fp]) -> Vec<Fp> {
        assert_eq!(self.w, v.len());
        let mut res = Vec::with_capacity(self.h);
        for i in 0..self.h {
            let row = &self[i];
            let mut acc = 0u64;
            for j in 0..self.w {
                acc += row[j].0 as u64 * v[j].0 as u64;
                if j & 15 == 15 {
                    acc %= P as u64;
                }
            }
            res.push(Fp(f(acc % P as u64)));
        }
        res
    }

    fn rref_cols(&mut self, max_col: usize) -> Vec<usize> {
        let mut pivots = vec![];
        let mut r = 0;
        for c in 0..max_col {
            if r == self.h {
                break;
            }
            let Some(p) = (r..self.h).find(|&i| self[i][c].0 != 0) else {
                continue;
            };
            if p != r {
                for j in c..self.w {
                    let tmp = self[r][j];
                    self[r][j] = self[p][j];
                    self[p][j] = tmp;
                }
            }
            let inv = self[r][c].inv();
            self[r][c] = Fp::raw(1);
            for j in c + 1..self.w {
                self[r][j] *= inv;
            }
            for i in 0..self.h {
                if i == r || self[i][c].0 == 0 {
                    continue;
                }
                let factor = self[i][c];
                self[i][c] = Fp(0);
                let (target, pivot) = if i < r {
                    let (a, b) = self.dat.split_at_mut(r * self.w);
                    (&mut a[i * self.w..(i + 1) * self.w], &b[..self.w])
                } else {
                    let (a, b) = self.dat.split_at_mut(i * self.w);
                    (&mut b[..self.w], &a[r * self.w..(r + 1) * self.w])
                };
                for j in c + 1..self.w {
                    target[j] -= factor * pivot[j];
                }
            }
            pivots.push(c);
            r += 1;
        }
        pivots
    }

    /// 行簡約階段形 (RREF) に変形し、ピボット列のインデックス列を返す。
    pub fn rref(&mut self) -> Vec<usize> {
        self.rref_cols(self.w)
    }

    pub fn rank(&self) -> usize {
        self.clone().rref().len()
    }

    pub fn det(&self) -> Fp {
        assert_eq!(self.h, self.w);
        let n = self.h;
        let mut a = self.clone();
        let mut res = Fp::raw(1);
        for i in 0..n {
            let Some(p) = (i..n).find(|&r| a[r][i].0 != 0) else {
                return Fp(0);
            };
            if p != i {
                for j in i..n {
                    let tmp = a[i][j];
                    a[i][j] = a[p][j];
                    a[p][j] = tmp;
                }
                res = -res;
            }
            let piv = a[i][i];
            res *= piv;
            let inv = piv.inv();
            for r in i + 1..n {
                if a[r][i].0 == 0 {
                    continue;
                }
                let factor = a[r][i] * inv;
                let (top, bot) = a.dat.split_at_mut(r * n);
                let (row_i, row_r) = (&top[i * n..(i + 1) * n], &mut bot[..n]);
                for j in i + 1..n {
                    row_r[j] -= factor * row_i[j];
                }
            }
        }
        res
    }

    pub fn inv(&self) -> Option<Self> {
        assert_eq!(self.h, self.w);
        let n = self.h;
        let mut aug = Self::new(n, 2 * n, |i, j| {
            if j < n {
                self[i][j]
            } else if j - n == i {
                Fp::raw(1)
            } else {
                Fp(0)
            }
        });
        let pivots = aug.rref_cols(n);
        if pivots.len() != n {
            return None;
        }
        Some(Self::new(n, n, |i, j| aug[i][n + j]))
    }

    /// `Ax = b` を解き、解が存在すれば `Some((特解, 核の基底))` を返す。
    pub fn linear_equation(&self, b: &[Fp]) -> Option<(Vec<Fp>, Vec<Vec<Fp>>)> {
        assert_eq!(self.h, b.len());
        let mut aug = Self::new(self.h, self.w + 1, |i, j| {
            if j < self.w { self[i][j] } else { b[i] }
        });
        let pivots = aug.rref_cols(self.w);
        let rank = pivots.len();
        for i in rank..self.h {
            if aug[i][self.w].0 != 0 {
                return None;
            }
        }

        let mut x = vec![Fp(0); self.w];
        let mut is_pivot = vec![false; self.w];
        for (r, &c) in pivots.iter().enumerate() {
            x[c] = aug[r][self.w];
            is_pivot[c] = true;
        }

        let mut basis = vec![];
        for fcol in 0..self.w {
            if is_pivot[fcol] {
                continue;
            }
            let mut v = vec![Fp(0); self.w];
            v[fcol] = Fp::raw(1);
            for (r, &pcol) in pivots.iter().enumerate() {
                if pcol < fcol {
                    v[pcol] = -aug[r][fcol];
                }
            }
            basis.push(v);
        }

        Some((x, basis))
    }
}

impl Index<usize> for Matrix {
    type Output = [Fp];
    fn index(&self, i: usize) -> &Self::Output {
        debug_assert!(i < self.h);
        &self.dat[i * self.w..(i + 1) * self.w]
    }
}

impl IndexMut<usize> for Matrix {
    fn index_mut(&mut self, i: usize) -> &mut Self::Output {
        debug_assert!(i < self.h);
        &mut self.dat[i * self.w..(i + 1) * self.w]
    }
}

impl std::fmt::Debug for Matrix {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Matrix({}x{}) [", self.h, self.w)?;
        for i in 0..self.h {
            writeln!(f, "  {:?}", &self[i])?;
        }
        write!(f, "]")
    }
}

impl Neg for &Matrix {
    type Output = Matrix;
    fn neg(self) -> Matrix {
        Matrix {
            h: self.h,
            w: self.w,
            dat: self.dat.iter().map(|&x| -x).collect(),
        }
    }
}

impl Neg for Matrix {
    type Output = Matrix;
    fn neg(mut self) -> Matrix {
        for x in &mut self.dat {
            *x = -*x;
        }
        self
    }
}

impl AddAssign<&Matrix> for Matrix {
    fn add_assign(&mut self, rhs: &Matrix) {
        assert_eq!((self.h, self.w), (rhs.h, rhs.w));
        for (a, &b) in self.dat.iter_mut().zip(&rhs.dat) {
            *a += b;
        }
    }
}

impl AddAssign for Matrix {
    fn add_assign(&mut self, rhs: Matrix) {
        *self += &rhs;
    }
}

impl SubAssign<&Matrix> for Matrix {
    fn sub_assign(&mut self, rhs: &Matrix) {
        assert_eq!((self.h, self.w), (rhs.h, rhs.w));
        for (a, &b) in self.dat.iter_mut().zip(&rhs.dat) {
            *a -= b;
        }
    }
}

impl SubAssign for Matrix {
    fn sub_assign(&mut self, rhs: Matrix) {
        *self -= &rhs;
    }
}

impl Mul<&Matrix> for &Matrix {
    type Output = Matrix;
    fn mul(self, rhs: &Matrix) -> Matrix {
        assert_eq!(self.w, rhs.h);
        let (h, m, w) = (self.h, self.w, rhs.w);
        let mut res = Matrix::new(h, w, |_, _| Fp(0));
        if h == 0 || w == 0 || m == 0 {
            return res;
        }
        let mut buf = vec![0u64; w];
        for i in 0..h {
            buf.fill(0);
            let mut cnt = 0;
            for k in 0..m {
                let aik = self[i][k].0 as u64;
                if aik != 0 {
                    let brow = &rhs[k];
                    for j in 0..w {
                        buf[j] += aik * brow[j].0 as u64;
                    }
                    cnt += 1;
                    if cnt == 16 {
                        cnt = 0;
                        for x in &mut buf {
                            *x %= P as u64;
                        }
                    }
                }
            }
            let crow = &mut res[i];
            for j in 0..w {
                crow[j] = Fp(f(buf[j] % P as u64));
            }
        }
        res
    }
}

impl MulAssign<&Matrix> for Matrix {
    fn mul_assign(&mut self, rhs: &Matrix) {
        *self = &*self * rhs;
    }
}

impl MulAssign for Matrix {
    fn mul_assign(&mut self, rhs: Matrix) {
        *self = &*self * &rhs;
    }
}

impl MulAssign<Fp> for Matrix {
    fn mul_assign(&mut self, rhs: Fp) {
        for x in &mut self.dat {
            *x *= rhs;
        }
    }
}

impl Mul<Fp> for &Matrix {
    type Output = Matrix;
    fn mul(self, rhs: Fp) -> Matrix {
        let mut res = self.clone();
        res *= rhs;
        res
    }
}

impl Mul<Fp> for Matrix {
    type Output = Matrix;
    fn mul(mut self, rhs: Fp) -> Matrix {
        self *= rhs;
        self
    }
}

impl Mul<&Matrix> for Fp {
    type Output = Matrix;
    fn mul(self, rhs: &Matrix) -> Matrix {
        rhs * self
    }
}

impl Mul<Matrix> for Fp {
    type Output = Matrix;
    fn mul(self, rhs: Matrix) -> Matrix {
        rhs * self
    }
}

macro_rules! impl_binop_variants {
    ($Trait:ident, $method:ident, $AssignMethod:ident) => {
        impl $Trait<&Matrix> for Matrix {
            type Output = Matrix;
            fn $method(mut self, rhs: &Matrix) -> Matrix {
                self.$AssignMethod(rhs);
                self
            }
        }
        impl $Trait<Matrix> for &Matrix {
            type Output = Matrix;
            fn $method(self, rhs: Matrix) -> Matrix {
                self.$method(&rhs)
            }
        }
        impl $Trait for Matrix {
            type Output = Matrix;
            fn $method(self, rhs: Matrix) -> Matrix {
                self.$method(&rhs)
            }
        }
    };
}

impl Add<&Matrix> for &Matrix {
    type Output = Matrix;
    fn add(self, rhs: &Matrix) -> Matrix {
        let mut res = self.clone();
        res += rhs;
        res
    }
}

impl Sub<&Matrix> for &Matrix {
    type Output = Matrix;
    fn sub(self, rhs: &Matrix) -> Matrix {
        let mut res = self.clone();
        res -= rhs;
        res
    }
}

impl_binop_variants!(Add, add, add_assign);
impl_binop_variants!(Sub, sub, sub_assign);

impl Mul<Matrix> for &Matrix {
    type Output = Matrix;
    fn mul(self, rhs: Matrix) -> Matrix {
        self * &rhs
    }
}
impl Mul<&Matrix> for Matrix {
    type Output = Matrix;
    fn mul(self, rhs: &Matrix) -> Matrix {
        &self * rhs
    }
}
impl Mul for Matrix {
    type Output = Matrix;
    fn mul(self, rhs: Matrix) -> Matrix {
        &self * &rhs
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::{prelude::*, rng};

    fn rand_mat(rng: &mut impl Rng, h: usize, w: usize) -> Matrix {
        Matrix::new(h, w, |_, _| Fp::raw(rng.random_range(0..P)))
    }

    #[test]
    fn test_ops() {
        let mut rng = rng();
        let a = rand_mat(&mut rng, 5, 7);
        let b = rand_mat(&mut rng, 5, 7);
        let c = Fp::raw(123456);

        let sum = &a + &b;
        let diff = &a - &b;
        let scaled = c * &a;
        assert_eq!(&a * c, scaled);
        assert_eq!(&sum - &b, a);
        assert_eq!(&diff + &b, a);
        assert_eq!(-(&a) + &a, Matrix::new(5, 7, |_, _| Fp(0)));

        let mut mut_a = a.clone();
        mut_a += &b;
        assert_eq!(mut_a, sum);
        mut_a -= b;
        assert_eq!(mut_a, a);
        mut_a *= c;
        assert_eq!(mut_a, scaled);
    }

    #[test]
    fn test_mul_pow_vec() {
        let mut rng = rng();
        for _ in 0..100 {
            let (h, m, w) = (
                rng.random_range(0..=40),
                rng.random_range(0..=40),
                rng.random_range(0..=40),
            );
            let a = rand_mat(&mut rng, h, m);
            let b = rand_mat(&mut rng, m, w);
            let c = &a * &b;
            let mut expected = Matrix::new(h, w, |_, _| Fp(0));
            for i in 0..h {
                for k in 0..m {
                    for j in 0..w {
                        expected[i][j] += a[i][k] * b[k][j];
                    }
                }
            }
            assert_eq!(c, expected);

            let v: Vec<Fp> = (0..m).map(|_| Fp::raw(rng.random_range(0..P))).collect();
            let got_v = a.mul_vec(&v);
            let mut exp_v = vec![Fp(0); h];
            for i in 0..h {
                for j in 0..m {
                    exp_v[i] += a[i][j] * v[j];
                }
            }
            assert_eq!(got_v, exp_v);
        }

        // pow
        let a = rand_mat(&mut rng, 8, 8);
        assert_eq!(a.pow(0), Matrix::id(8));
        assert_eq!(a.pow(1), a);
        assert_eq!(a.pow(5), &(&(&(&a * &a) * &a) * &a) * &a);
    }

    #[test]
    fn test_det_inv_rank() {
        let mut rng = rng();
        // 0x0 edge case
        let z = Matrix::new(0, 0, |_, _| Fp(0));
        assert_eq!(z.det(), Fp::raw(1));
        assert_eq!(z.inv(), Some(z.clone()));
        assert_eq!(z.rank(), 0);

        // Known 3x3 det & inv
        let m = Matrix::new(3, 3, |i, j| {
            Fp::new([[1, 2, 3], [0, 1, 4], [5, 6, 0]][i][j])
        });
        assert_eq!(m.det(), Fp::raw(1));
        let minv = m.inv().unwrap();
        assert_eq!(&m * &minv, Matrix::id(3));
        assert_eq!(&minv * &m, Matrix::id(3));

        // Random invertible / singular matrices
        for n in 1..=12 {
            for _ in 0..20 {
                let a = rand_mat(&mut rng, n, n);
                if let Some(ai) = a.inv() {
                    assert_eq!(&a * &ai, Matrix::id(n));
                    assert_eq!(&ai * &a, Matrix::id(n));
                    assert_ne!(a.det(), Fp(0));
                    assert_eq!(a.rank(), n);
                    assert_eq!(a.det() * ai.det(), Fp::raw(1));
                } else {
                    assert_eq!(a.det(), Fp(0));
                    assert!(a.rank() < n);
                }

                // Force singular by duplicating a row
                if n >= 2 {
                    let mut s = a.clone();
                    for j in 0..n {
                        s[1][j] = s[0][j];
                    }
                    assert_eq!(s.det(), Fp(0));
                    assert!(s.inv().is_none());
                    assert!(s.rank() < n);
                }
            }
        }
    }

    #[test]
    fn test_linear_equation() {
        let mut rng = rng();
        for _ in 0..200 {
            let h = rng.random_range(0..=10);
            let w = rng.random_range(0..=10);
            // Create rank-deficient or general matrix
            let mut a = rand_mat(&mut rng, h, w);
            if h >= 2 && rng.random_bool(0.5) {
                let c = Fp::raw(rng.random_range(0..P));
                for j in 0..w {
                    let v = a[0][j] * c;
                    a[1][j] = v;
                }
            }
            let x_true: Vec<Fp> = (0..w).map(|_| Fp::raw(rng.random_range(0..P))).collect();
            let b_solvable = a.mul_vec(&x_true);

            let (x0, basis) = a.linear_equation(&b_solvable).unwrap();
            assert_eq!(a.mul_vec(&x0), b_solvable);
            assert_eq!(a.rank() + basis.len(), w);
            for v in &basis {
                assert_eq!(a.mul_vec(v), vec![Fp(0); h]);
            }
            // Linear combination of x0 and basis is also a solution
            let mut x_comb = x0.clone();
            for v in &basis {
                let coeff = Fp::raw(rng.random_range(0..P));
                for j in 0..w {
                    x_comb[j] += coeff * v[j];
                }
            }
            assert_eq!(a.mul_vec(&x_comb), b_solvable);

            // Check random b consistency
            let b_rand: Vec<Fp> = (0..h).map(|_| Fp::raw(rng.random_range(0..P))).collect();
            if let Some((xr, br)) = a.linear_equation(&b_rand) {
                assert_eq!(a.mul_vec(&xr), b_rand);
                assert_eq!(br.len(), basis.len());
            }
        }
    }
}
