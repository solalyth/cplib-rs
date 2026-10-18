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
    
    pub fn new(v: u64) -> Hash { assert!(v+1 < P/2); Hash(v+1) }
    pub fn push(self, v: u64) -> Hash { (self << 1) + Hash::new(v) }
    // pub fn pop(self, v: u64) -> Hash { unsafe { Hash(mul(P+self.0-v, BASE_INV)) } }
    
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
        if s[x] == t[x] { ok = x; } else { ng = x; }
    }
    ok
}

pub fn cmp(sh: &[Hash], th: &[Hash]) -> std::cmp::Ordering {
    let lcp = lcp(sh, th);
    if sh.len().min(th.len()) == lcp+1 {
        sh.len().cmp(&th.len())
    } else {
        (th[lcp+1]-sh[lcp+1]).0.cmp(&(P/2))
    }
}

fn concat_get_range(s: &[Hash], t: &[Hash], n: usize) -> Hash {
    let sl = s.len() - 1;
    assert!(n <= sl + t.len() - 1);
    if n <= sl { s[n] } else { (s[sl] << n - sl) + t[n - sl] }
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
}
