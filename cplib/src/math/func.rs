use crate::gcd; // from math_internal/func

/// 和が `s` である、長さ `n` の非負整数列を辞書順に返す。`res.len() == (s+n-1)! / (s! * (n-1)!)`
// pub fn partitions(n: usize, s: usize) -> Option<Vec<Vec<usize>>> {
//     if n == 0 && s != 0 { return None; }
//     if s == 0 { return Some(vec![vec![0; n]]); }
    
//     let mut cur = vec![0; n];
//     cur[n-1] = s;
//     let (mut res, mut t) = (vec![cur.clone()], n-1);
    
//     while t != 0 {
//         cur[t-1] += 1;
//         cur[n-1] = std::mem::take(&mut cur[t])-1;
//         if cur[n-1] == 0 { t -= 1; } else { t = n-1; }
//         res.push(cur.clone());
//     }
    
//     Some(res)
// }




pub fn into_ary(mut n: usize, base: usize) -> Vec<usize> {
    let mut res = vec![];
    while n != 0 { res.push(n%base); n /= base; }
    res
}

pub fn from_ary(d: &[usize], base: usize) -> usize {
    let mut res = 0;
    for &d in d.iter().rev() { res = res*base + d; }
    res
}

// pub fn digit_ary(mut n: usize, base: usize) -> usize {
//     assert!(2 <= base);
//     let mut cnt = 0;
//     while n != 0 { n /= base; cnt += 1; }
//     cnt
// }



/// 既約分数 `(x, y) == x/y` あるいは無限大 `(1, 0) == infty` を返す。ただし `x >= 0` を満たす。
/// 
/// # Panics
/// 
/// - if `(p, q) == (0, 0)`
pub fn rational(mut p: i128, mut q: i128) -> (i128, i128) {
    assert!((p, q) != (0, 0));
    if q != 0 {
        if q < 0 { (p, q) = (-p, -q); }
        let g = gcd!(p.abs(), q.abs());
        (p/g, q/g)
    } else {
        (1, 0)
    }
}

/// 傾き `p/q` の uv 直交座標系に変換する。`[qx+py, -px+qy]` を返す。必要ならば事前に [`rational`] を取ること。
pub fn into_uv([x, y]: [i128; 2], p: i128, q: i128) -> [i128; 2] {
    [q*x+p*y, q*y-p*x]
}



// pub fn mex(mut v: Vec<usize>) -> usize {
//     v.sort_unstable(); v.dedup();
//     for i in 0..v.len() { if v[i] != i { return i; } }
//     v.len()
// }



pub fn safe_binom(n: usize, mut k: usize) -> usize {
    const INF: usize = 1<<60;
    if n < k { return 0; }
    if n-k < k { k = n-k; }
    let mut r = 1usize;
    for i in 0..k {
        r = ((r as u128 * (n-i) as u128) / (i+1) as u128).min(INF as u128) as usize;
        if r == INF { return INF; }
    }
    r
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_safe_binom_cap() {
        assert_eq!(safe_binom(64, 32), 1 << 60);
        assert_eq!(safe_binom(65, 32), 1 << 60);
        assert_eq!(safe_binom(60, 30), 118_264_581_564_861_424);
    }
}
