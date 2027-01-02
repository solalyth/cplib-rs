/// 半開区間 `[l, r)` で下に凸な `f` の最小値 `(x, f(x))` をフィボナッチ探索で求める。
///
/// # Panics
/// if not `l < r`
pub fn fibonacci_search<T: Ord>(l: i64, r: i64, mut f: impl FnMut(i64) -> T) -> (i64, T) {
    assert!(l < r);
    if l+1 == r { return (l, f(l)); }
    let (mut a, mut b) = (1, 2);
    while a+b <= r-l { (a, b) = (b, a+b); }
    let mut s = l-1;
    let (mut c, mut d) = (s+a, s+b);
    let mut fc = f(c);
    let mut fd = (d < r).then(|| f(d));
    loop {
        if fd.as_ref().is_none_or(|v| &fc <= v) {
            (a, b) = (b-a, a);
            if b == 1 { return (c, fc); }
            (d, fd) = (c, Some(fc));
            c = s+a;
            fc = f(c);
        } else {
            s = c;
            (a, b) = (b-a, a);
            if b == 1 { return (d, fd.unwrap()); }
            (c, fc) = (d, fd.unwrap());
            d = s+b;
            fd = (d < r).then(|| f(d));
        }
    }
}

/// 閉区間 `[l, r]` で下に凸な `f` の最小値 `(x, f(x))` を黄金分割探索で求める。
///
/// # Panics
/// if not `l <= r`
pub fn golden_section_search(mut l: f64, mut r: f64, iter: usize, mut f: impl FnMut(f64) -> f64) -> (f64, f64) {
    assert!(l <= r);
    const INV_PHI: f64 = 0.6180339887498949;
    const INV_PHI2: f64 = 0.3819660112501051;
    let mut c = l + (r-l)*INV_PHI2;
    let mut d = l + (r-l)*INV_PHI;
    let (mut fc, mut fd) = (f(c), f(d));
    for _ in 0..iter {
        if fc <= fd {
            (r, d, fd) = (d, c, fc);
            c = l + (r-l)*INV_PHI2;
            fc = f(c);
        } else {
            (l, c, fc) = (c, d, fd);
            d = l + (r-l)*INV_PHI;
            fd = f(d);
        }
    }
    let m = (l+r)*0.5;
    (m, f(m))
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fibonacci_search() {
        for n in 1..=30i64 {
            for target in 0..n {
                let mut cnt = 0;
                let res = fibonacci_search(-5, -5+n, |x| { cnt += 1; (x - (-5+target)).abs() });
                assert_eq!(res, (-5+target, 0));
                assert!(cnt <= 9);
            }
        }
        assert_eq!(fibonacci_search(0, 5, |x| [5, 2, 2, 2, 5][x as usize]), (1, 2));
        let lim = 1i64 << 60;
        let mut cnt = 0;
        let res = fibonacci_search(-lim, lim, |x| { cnt += 1; (x - 123456789).abs() });
        assert_eq!(res, (123456789, 0));
        assert!(cnt <= 90);
    }

    #[test]
    fn test_golden_section_search() {
        let (x, fx) = golden_section_search(-10.0, 10.0, 100, |x| (x-1.25)*(x-1.25) + 3.0);
        assert!((x - 1.25).abs() < 1e-7);
        assert!((fx - 3.0).abs() < 1e-12);
        let (x, fx) = golden_section_search(-10.0, 10.0, 100, |x| (x-1.25).abs() + 3.0);
        assert!((x - 1.25).abs() < 1e-12);
        assert!((fx - 3.0).abs() < 1e-12);
        assert_eq!(golden_section_search(2.0, 2.0, 10, |x| x*x), (2.0, 4.0));
    }
}
