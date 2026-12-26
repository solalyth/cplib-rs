const MASK: usize = (1<<16)-1;

/// Least Prime Factor を持つ線形篩
/// 
/// # References
/// 
/// - [線形篩で遊ぼう - rsk0315](https://rsk0315.hatenablog.com/entry/2024/08/25/194341)
pub struct LpfSieve {
    primes: Vec<usize>,
    /// `table[n]` = (`n/p^e: u32`, `e: u16`, `p: u16`)
    table: Vec<usize>,
}

impl LpfSieve {
    /// `max = 2^32` くらいまで可能。
    pub fn new(mut max: usize) -> Self {
        max = max.max(10);
        let mut primes = vec![];
        let mut table = vec![0; max+1];
        
        for i in 2..=max {
            let lpf = if table[i] == 0 {
                primes.push(i);
                // (1, 1, 0)
                table[i] = (1<<32) + (1<<16);
                i
            } else {
                table[i] & MASK
            };
            for &p in &primes {
                if !(p <= lpf && i*p <= max) { break; }
                // lpf(i) == p => (table[i], table[i]+1, p)
                // lpf(i) != p => (i, 1, p)
                table[i*p] = if lpf == p { table[i] + (1<<16) | p } else { (i<<32) + (1<<16) + p };
            }
        }
        
        Self { primes, table }
    }
    
    fn max(&self) -> usize { self.table.len()-1 }
    pub fn primes(&self) -> &[usize] { &self.primes }
    pub fn is_prime(&self, n: usize) -> bool {
        assert!(1 <= n && n <= self.max().saturating_mul(self.max()));
        if n <= self.max() { return 2 <= n && self.table[n] & MASK == 0; }
        for &p in &self.primes {
            if n < p * p { break; }
            if n % p == 0 { return false; }
        }
        true
    }
    
    /// `(p, e, n/p^e)` を返す。
    /// 
    /// # Panics
    /// 
    /// - if not `n in [2, max]`
    fn data(&self, n: usize) -> (usize, usize, usize) {
        debug_assert!(2 <= n);
        if self.table[n] & MASK == 0 {
            (n, 1, 1)
        } else {
            (self.table[n] & MASK, self.table[n]>>16 & MASK, self.table[n]>>32)
        }
    }
    
    /// `n` による `(p, exp)` の列について `|res| f(&mut res, p, exp)` で fold した値を返す。
    /// 
    /// # Panics
    /// 
    /// - if not `n in [1, max]`
    pub fn fold<T>(&self, mut n: usize, mut init: T, mut vpe: impl FnMut(&mut T, usize, usize)) -> T {
        assert!(n != 0);
        while n != 1 {
            let (lpf, exp, nx) = self.data(n);
            vpe(&mut init, lpf, exp);
            n = nx;
        }
        init
    }
    
    /// 正整数 `n` を素因数分解した結果 `(p, exp)` の列を返す。`factorize(1) == []` である。
    /// 
    /// `n <= max` であるときは前計算した lpf テーブルで計算する。`n <= max^2` であるときは試し割りで計算する。
    /// 
    /// # Panics
    /// 
    /// - if not `n in [1, max^2]`
    pub fn fact(&self, mut n: usize) -> Vec<(usize, usize)> {
        assert!(1 <= n && n <= self.max().pow(2));
        if n <= self.max() {
            self.fold(n, vec![], |v, p, e| { v.push((p, e)); })
        } else {
            let mut res = vec![];
            for &p in &self.primes {
                let mut cnt = 0;
                while n%p == 0 { cnt += 1; n /= p; }
                if cnt != 0 { res.push((p, cnt)); }
                if n < p*p { break; }
            }
            if n != 1 { res.push((n, 1)); }
            res
        }
    }
    
    /// not sorted
    pub fn divisors(&self, n: usize) -> Vec<usize> {
        let mut res = vec![1];
        for (p, e) in self.fact(n) {
            for i in 0..res.len() {
                let mut k = res[i];
                for _ in 0..e { k *= p; res.push(k); }
            }
        }
        res
    }
    
    /// Euler's totient function `φ(i)` の `..=n` までのテーブルを計算する。ただし `totient[0] == 0` となっている。
    pub fn totient(&self, n: usize) -> Vec<usize> {
        let mut res = vec![0; n+1];
        if 1 <= n { res[1] = 1; }
        for i in 2..=n {
            let (lpf, exp, _nx) = self.data(i);
            res[i] = res[i/lpf] * if exp == 1 { lpf-1 } else { lpf };
        }
        res
    }
    
    /// Mobius function `μ(i)` の `..=n` までのテーブルを計算する。ただし `mobius[0] == 0` となっている。
    pub fn mobius(&self, n: usize) -> Vec<i64> {
        let mut res = vec![0; n+1];
        if 1 <= n { res[1] = 1; }
        for i in 2..=n {
            let (_, exp, nx) = self.data(i);
            if exp == 1 { res[i] = -res[nx]; }
        }
        res
    }
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lpf_sieve_is_prime_and_zero() {
        let s = LpfSieve::new(20);
        assert_eq!(s.totient(0), vec![0]);
        assert_eq!(s.mobius(0), vec![0]);
        for n in 1..=400 {
            let want = 2 <= n && (2..n).all(|d| n % d != 0);
            assert_eq!(s.is_prime(n), want, "n={n}");
        }
    }
}
