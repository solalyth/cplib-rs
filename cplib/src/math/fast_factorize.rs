use crate::gcd; // from math/internal/func.rs
use crate::cplib::math::internal::montgomery64::Mont;

/// Miller-Rabin
pub fn is_prime(n: u64) -> bool {
    assert!(n != 0);
    if n < 2 || n%2 == 0 { return n == 2; }
    
    let mt = Mont::build(n);
    let (m1, s) = (mt.new((n-1) as _), (n-1).trailing_zeros());
    let a: &[u64] = if n < 4759123141 {
        &[2, 7, 61]
    } else {
        &[2, 325, 9375, 28178, 450775, 9780504, 1795265022]
    };
    
    'a: for &a in a {
        if n <= a { break; }
        let mut y = mt.pow(mt.new(a), n-1>>s);
        if y == mt.new(1) { continue; }
        for _ in 0..s {
            if y == m1 || y == m1 + mt.p { continue 'a; }
            y = mt.lzmul(y, y);
        }
        return false;
    }
    true
}

/// Pollard's rho + Richard Brent's cycle detection
fn pollard_rho(n: u64) -> u64 {
    if n%2 == 0 { return 2; }
    if is_prime(n) { return n; }

    let mt = Mont::build(n);

    for c in (1..).map(|c| mt.new(c)) {
        let f = |x| mt.red(mt.mul(x, x) + c);
        let (mut x, mut y, mut ys, mut q, mut g, mut r) = (0, mt.new(0x244353), 0, mt.new(1), 1, 1);
        
        while g == 1 {
            x = y;
            for _ in 0..r { y = f(y); }
            let mut k = 0;
            while k < r && g == 1 {
                ys = y;
                for _ in 0..128.min(r-k) {
                    y = f(y);
                    q = mt.mul(q, x.abs_diff(y));
                }
                g = gcd!(mt.f(q as _), n);
                k += 128;
            }
            r <<= 1;
        }
        if g == n {
            loop {
                ys = f(ys);
                g = gcd!(mt.f(x.abs_diff(ys) as _), n);
                if g > 1 { break; }
            }
        }
        if g < n { return g; }
    }
    panic!()
}

/// Constraint: `1 <= n < 2^60`
pub fn factorize(n: u64) -> Vec<u64> {
    assert!(n != 0);
    let (mut res, mut stk) = (vec![], vec![n]);
    if n <= 1 { return res; }
    while let Some(x) = stk.pop() {
        if x == 1 { continue; }
        let d = pollard_rho(x);
        if d == x { res.push(d); } else { stk.extend([d, x/d]); }
    }
    res
}

/// Constraint: `1 <= n < 2^60`
pub fn factorize_pe(n: u64) -> Vec<(u64, usize)> {
    let mut fs = factorize(n);
    fs.sort_unstable();
    let mut res: Vec<(u64, usize)> = vec![];
    for p in fs {
        if let Some(last) = res.last_mut().filter(|e| e.0 == p) { last.1 += 1; } else { res.push((p, 1)); }
    }
    res
}





#[cfg(test)]
mod tests {
    use super::*;
    
    /// `is_prime` が正しいと仮定して `factorize` の結果が正しいか判定する。
    fn check_factorize(n: u64) {
        let mut factors = factorize(n);
        factors.sort_unstable();
        if n <= 1 { assert!(factors.is_empty()); return; }
        
        // 1. すべての要素が素数であること
        assert!(factors.iter().all(|&p| is_prime(p)));
        // 2. 積が元の n に一致すること
        assert!(n == factors.iter().fold(1u64, |acc, &p| acc.wrapping_mul(p)));
    }
    
    #[test]
    fn small() {
        for n in 1..=10000 {
            // naive
            let mut nai_p = vec![];
            let mut x = n;
            for p in 2..=n {
                while x%p == 0 { nai_p.push(p); x /= p; }
                if x == 1 { break; }
            }
            
            assert_eq!(nai_p.len() == 1, is_prime(n));
            let mut p = factorize(n); p.sort();
            assert!(nai_p == p);

            let pe = factorize_pe(n);
            assert!(pe.windows(2).all(|w| w[0].0 < w[1].0));
            let mut expanded = vec![];
            for (pr, e) in pe {
                assert!(e >= 1);
                expanded.extend(std::iter::repeat_n(pr, e));
            }
            assert_eq!(expanded, nai_p);
        }
    }
    
    #[test]
    fn big_run_check() {
        for n in (1<<60)-5000..1<<60 { check_factorize(n); }
    }
}
