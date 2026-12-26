static mut P: usize = 998244353;
static mut INV: Vec<usize> = vec![];
static mut F: Vec<usize> = vec![];
static mut FINV: Vec<usize> = vec![];

/// usage: `a!($n: expr, $x: expr)`
/// 
/// `calc($n)` を呼び出して `unsafe{$x}` を計算する。
macro_rules! a { ($n:expr, $x:expr) => {{ O.calc($n); unsafe { let t = $x; debug_assert!(t < P); t } }} }

pub const O: _O = _O;

pub struct _O;
#[allow(non_snake_case, static_mut_refs)]
impl _O {
    pub fn set(&self, p: usize) {
        assert!(2 <= p);
        unsafe {
            if p == P { return; }
            (P, INV, F, FINV) = (p, vec![0, 1], vec![1, 1], vec![1, 1]);
        }
        self.calc(100.min(p-1));
    }
    
    pub fn calc(&self, mut n: usize) {
        unsafe {
            if F.len() == 0 { (INV, F, FINV) = (vec![0, 1], vec![1, 1], vec![1, 1]); }
            let len = F.len();
            if n < len { return; }
            assert!(n < P);
            n = (n.max(len*2)+1).min(P);
            
            for i in len..n {
                INV.push(P - (P/i*INV[P%i] % P));
                F.push(F[i-1]*i % P);
                FINV.push(FINV[i-1]*INV[i] % P);
            }
        }
    }
    
    pub fn P(&self, n: usize, k: usize) -> usize {
        if n < k { 0 } else { a!(n, F[n]*FINV[n-k]%P) }
    }
    
    pub fn C(&self, n: usize, k: usize) -> usize {
        if n < k { 0 } else { a!(n, F[n]*FINV[k]%P*FINV[n-k]%P) }
    }
    
    pub fn M(&self, x: usize, y: usize) -> usize { self.C(x+y, x) }
    
    pub fn MC(&self, k: &[usize]) -> usize {
        let s = k.iter().sum::<usize>();
        a!(s, k.iter().fold(F[s], |t, &k| t*FINV[k]%P))
    }
    
    /// `n` 個のボールを `col` 色に塗る方法は重複組合せ `H(col, n) = [x^n] (1-x)^{-col}` と等しい。
    pub fn color(&self, n: usize, col: usize) -> usize {
        if n == 0 { 1 } else { O.C(col+n-1, n) }
    }
    
    /// `(0, 0) -> (a, b)` (always `y <= x + k`)
    pub fn grid_line(&self, a: usize, b: usize, k: i64) -> usize {
        if !(0 <= k && b as i64 <= a as i64 + k) { return 0; }
        (self.C(a+b, a) + unsafe {P} - self.C(a+b, (a as i64 + k + 1) as usize)) % unsafe {P}
    }
    
    // pub fn C_naive(&self, n: usize, mut k: usize) -> usize {
    //     if n < k { return 0; }
    //     k = k.min(n-k);
    //     _O::calc(k);
    //     unsafe {
    //         let mut t = FINV[k];
    //         for i in n-k+1..=n { t = t*i % P; }
    //         t
    //     }
    // }
    
    pub fn F(&self, n: usize) -> usize { a!(n, F[n]) }
    pub fn FINV(&self, n: usize) -> usize { a!(n, FINV[n]) }
    pub fn INV(&self, n: usize) -> usize { a!(n, INV[n]) }
    pub fn MOD(&self) -> usize { unsafe { P } }
}



#[cfg(test)]
pub(crate) static TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_modtable_grid_line_and_small_p() {
        let _g = TEST_LOCK.lock().unwrap();
        O.set(998244353);
        assert_eq!(O.grid_line(3, 3, 0), 5);

        O.set(151);
        let _ = O.C(110, 5);
        assert_eq!(O.C(150, 150), 1);
        assert!(O.INV(150) < 151);
        O.set(998244353);
    }
}
