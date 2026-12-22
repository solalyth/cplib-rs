//! Rolling Hash
//! 
//! 法を `2^61 - 1` とするローリングハッシュ。

use std::ops::{Add, Shl, Sub};

const P: u64 = (1<<61)-1;
const MX: usize = 1<<22;
static mut B: Vec<u64> = Vec::new();
static mut BASE: u64 = 0;
static mut BASE_INV: u64 = 0;

pub fn red(v: u64) -> u64 {
    debug_assert!(v < 2*P);
    if P <= v {v-P} else {v}
}
pub fn mul(l: u64, r: u64) -> u64 {
    let x = l as u128 * r as u128;
    red(((x >> 61) + (x & P as u128)) as u64)
}
fn shl(mut h: u64, mut n: usize) -> u64 {
    if n < MX {
        #[allow(static_mut_refs)]
        unsafe {
            if B.len() <= n {
                let bln = B.len();
                let ln = (n+1).max(bln*2).min(MX);
                B.resize(ln, 0);
                for i in bln..ln { B[i] = mul(B[i-1], BASE); }
            }
            mul(h, B[n])
        }
    } else {
        let mut x = unsafe {BASE};
        while n != 0 {
            if n&1 == 1 { h = mul(h, x); }
            x = mul(x, x);
            n >>= 1;
        }
        h
    }
}



/// Rolling Hash
/// 
/// # Features
/// 
/// - `Copy, Ord, Hash, Default`
/// - `Add, Sub, Shl<usize>`
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, PartialOrd, Ord, Default)]
pub struct Hash(pub(crate) u64);

impl Hash {
    pub fn init() {
        use std::time::{SystemTime, UNIX_EPOCH};
        unsafe {
            if BASE != 0 { return; }
            let (mut x, mut y) = (SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(7) as u64, 1);
            x ^= x << 7;
            x ^= x >> 9;
            x = x%(P/2) + P/2;
            for b in (0..61).rev() {
                y = mul(y, y);
                if (P-2)>>b&1 == 1 { y = mul(y, x); }
            }
            assert!(mul(x, y) == 1);
            (BASE, BASE_INV, B) = (x, y, vec![1, x]);
        }
    }
    
    pub fn new(v: u64) -> Hash { assert!(v < P/2); Hash(v) }
    pub fn push(self, v: u64) -> Hash { (self << 1) + Hash::new(v) }
    pub fn pop(self, v: u64) -> Hash { unsafe { Hash(mul((self - Hash::new(v)).0, BASE_INV)) } }
    pub fn set(self, len: usize, i: usize, old: u64, new: u64) -> Hash {
        assert!(i < len);
        self + ((Hash::new(new) - Hash::new(old)) << (len - 1 - i))
    }
    
    pub fn accum(iter: impl IntoIterator<Item = u64>) -> Vec<Hash> {
        let (mut res, mut cur) = (vec![Hash(0)], Hash(0));
        for x in iter.into_iter() { cur = cur.push(x); res.push(cur); }
        res
    }
    pub fn accum_chars(s: &[char]) -> Vec<Hash> { Hash::accum(s.iter().map(|&c| c as u64)) }
}

impl Add for Hash { type Output = Self; fn add(self, rhs: Self) -> Self { Hash(red(self.0+rhs.0)) } }
impl Sub for Hash { type Output = Self; fn sub(self, rhs: Self) -> Self { Hash(red(P+self.0-rhs.0)) } }
impl Shl<usize> for Hash { type Output = Self; fn shl(self, n: usize) -> Self { Hash(shl(self.0, n)) } }



pub fn concat(l: (Hash, usize), r: (Hash, usize)) -> (Hash, usize) {
    ((l.0 << r.1) + r.0, l.1 + r.1)
}

pub fn repeat(mut h: (Hash, usize), mut k: usize) -> (Hash, usize) {
    let mut res = (Hash(0), 0);
    while k != 0 {
        if k & 1 == 1 { res = concat(res, h); }
        k >>= 1;
        if k != 0 { h = concat(h, h); }
    }
    res
}

pub fn get_range(h: &[Hash], l: usize, r: usize) -> Hash { assert!(l <= r && r < h.len()); h[r] - (h[l] << r-l) }

// /// 引数 `hrev` は `s` の逆順累積である。
// pub fn get_range_rev(hrev: &[Hash], mut l: usize, mut r: usize) -> Hash {
//     (l, r) = (hrev.len()-r, hrev.len()-l);
//     hrev[r] - (hrev[l] << r-l)
// }

/// `&[Hash]` として `[..=lcp]` まで一致していることを表す。すなわち、平文として `[..lcp]` まで一致している。
pub fn lcp(s: &[Hash], t: &[Hash]) -> usize {
    let (mut ok, mut ng) = (0, s.len().min(t.len()));
    while ng-ok > 1 {
        let x = (ng+ok)/2;
        if get_range(s, 0, x) == get_range(t, 0, x) { ok = x; } else { ng = x; }
    }
    ok
}

pub fn cmp(sh: &[Hash], th: &[Hash]) -> std::cmp::Ordering {
    let lcp = lcp(sh, th);
    if sh.len().min(th.len()) == lcp+1 {
        sh.len().cmp(&th.len())
    } else {
        (get_range(th, lcp, lcp+1) - get_range(sh, lcp, lcp+1)).0.cmp(&(P/2))
    }
}

fn concat_get_range(s: &[Hash], t: &[Hash], n: usize) -> Hash {
    let sl = s.len() - 1;
    assert!(n <= sl + t.len() - 1);
    if n <= sl { get_range(s, 0, n) } else { (get_range(s, 0, sl) << n - sl) + get_range(t, 0, n - sl) }
}

pub fn concat_cmp(s: &[Hash], t: &[Hash]) -> std::cmp::Ordering {
    // st.cmp(ts)
    let tot = (s.len() - 1) + (t.len() - 1);
    let (mut ok, mut ng) = (0, tot + 1);
    while ng - ok > 1 {
        let x = (ng + ok) / 2;
        let st = concat_get_range(s, t, x);
        let ts = concat_get_range(t, s, x);
        if st == ts { ok = x; } else { ng = x; }
    }
    if ok == tot { std::cmp::Ordering::Equal } else { (concat_get_range(t, s, ok+1) - concat_get_range(s, t, ok+1)).0.cmp(&(P/2)) }
}




#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;
    
    static TEST_LOCK: Mutex<()> = Mutex::new(());
    const LEN: usize = 6;

    fn gen_all_binary_strings() -> Vec<Vec<u64>> {
        let mut strings = Vec::new();
        for len in 0..=LEN {
            for mask in 0..(1 << len) {
                let mut s = Vec::with_capacity(len);
                for i in 0..len {
                    s.push(((mask >> i) & 1) as u64);
                }
                strings.push(s);
            }
        }
        strings
    }

    #[test]
    fn test_cmp() {
        let _guard = TEST_LOCK.lock().unwrap();
        Hash::init();
        let strings = gen_all_binary_strings();
        let hashes: Vec<Vec<Hash>> = strings
            .iter()
            .map(|s| Hash::accum(s.iter().copied()))
            .collect();

        for (i, s1) in strings.iter().enumerate() {
            for (j, s2) in strings.iter().enumerate() {
                let expected = s1.cmp(s2);
                let actual = cmp(&hashes[i], &hashes[j]);
                assert_eq!(actual, expected);
            }
        }
    }

    #[test]
    fn test_concat_cmp() {
        let _guard = TEST_LOCK.lock().unwrap();
        Hash::init();
        let strings = gen_all_binary_strings();
        let hashes: Vec<Vec<Hash>> = strings
            .iter()
            .map(|s| Hash::accum(s.iter().copied()))
            .collect();

        for (i, s1) in strings.iter().enumerate() {
            for (j, s2) in strings.iter().enumerate() {
                let mut st = s1.clone();
                st.extend_from_slice(s2);
                let mut ts = s2.clone();
                ts.extend_from_slice(s1);

                let expected = st.cmp(&ts);
                let actual = concat_cmp(&hashes[i], &hashes[j]);
                assert_eq!(actual, expected);
            }
        }
    }

    #[test]
    fn test_pop() {
        let _guard = TEST_LOCK.lock().unwrap();
        Hash::init();
        let vals = [0, 1, 42, 0, P / 2 - 1, 100, 0];
        let acc = Hash::accum(vals);
        let mut h = *acc.last().unwrap();
        for (i, &v) in vals.iter().enumerate().rev() {
            h = h.pop(v);
            assert_eq!(h, acc[i]);
        }
    }

    #[test]
    fn test_set() {
        let _guard = TEST_LOCK.lock().unwrap();
        Hash::init();
        let base = vec![0, 5, 10, 0, P / 2 - 1];
        let h = *Hash::accum(base.iter().copied()).last().unwrap();
        let candidates = [0, 1, 5, 10, 999, P / 2 - 1];
        for i in 0..base.len() {
            for &nv in &candidates {
                let mut modified = base.clone();
                modified[i] = nv;
                let expected = *Hash::accum(modified).last().unwrap();
                let actual = h.set(base.len(), i, base[i], nv);
                assert_eq!(actual, expected);
            }
        }
    }

    #[test]
    fn test_repeat() {
        let _guard = TEST_LOCK.lock().unwrap();
        Hash::init();
        let patterns: &[&[u64]] = &[&[], &[0], &[1], &[0, 1, 0, 2]];
        for &pat in patterns {
            let h = (*Hash::accum(pat.iter().copied()).last().unwrap(), pat.len());
            for k in 0..=10 {
                let mut repeated = Vec::with_capacity(pat.len() * k);
                for _ in 0..k {
                    repeated.extend_from_slice(pat);
                }
                let expected = (*Hash::accum(repeated).last().unwrap(), pat.len() * k);
                assert_eq!(repeat(h, k), expected);
            }
        }
    }

    #[test]
    fn test_slice_lcp_cmp_concat_cmp() {
        let _guard = TEST_LOCK.lock().unwrap();
        Hash::init();
        let s = vec![0, 1, 0, 0, 1, 1, 0, 1];
        let sh = Hash::accum(s.iter().copied());
        let n = s.len();
        for l1 in 0..=n {
            for r1 in l1..=n {
                for l2 in 0..=n {
                    for r2 in l2..=n {
                        let a = &s[l1..r1];
                        let b = &s[l2..r2];
                        let ah = &sh[l1..=r1];
                        let bh = &sh[l2..=r2];

                        let expected_lcp = a.iter().zip(b.iter()).take_while(|(x, y)| x == y).count();
                        assert_eq!(lcp(ah, bh), expected_lcp);
                        assert_eq!(cmp(ah, bh), a.cmp(b));

                        let mut ab = a.to_vec();
                        ab.extend_from_slice(b);
                        let mut ba = b.to_vec();
                        ba.extend_from_slice(a);
                        assert_eq!(concat_cmp(ah, bh), ab.cmp(&ba));
                    }
                }
            }
        }
    }
}
