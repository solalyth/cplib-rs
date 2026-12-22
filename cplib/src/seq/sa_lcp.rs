//! Suffix Array & LCP Array (SA-IS, Kasai's algorithm)

/// `s` の Suffix Array と LCP Array を `O(N)` (文字種が大きい場合は座標圧縮により `O(N log N)`) で計算する。
///
/// - `sa`: 長さ `N` の順列。`s[sa[0]..] < s[sa[1]..] < ... < s[sa[N-1]..]`
/// - `lcp`: 長さ `N - 1` (ただし `N == 0` のときは `0`)。`lcp[i] = lcp(s[sa[i]..], s[sa[i+1]..])`
pub fn sa_lcp(s: &[u32]) -> (Vec<usize>, Vec<usize>) {
    let n = s.len();
    if n == 0 {
        return (vec![], vec![]);
    }
    let mx = *s.iter().max().unwrap() as usize;
    let sa = if mx <= n.max(256) {
        let s_usize: Vec<usize> = s.iter().map(|&x| x as usize).collect();
        sa_is(&s_usize, mx)
    } else {
        let mut idx: Vec<usize> = (0..n).collect();
        idx.sort_unstable_by_key(|&i| s[i]);
        let mut s_comp = vec![0; n];
        let mut cur = 0;
        for i in 0..n {
            if i > 0 && s[idx[i - 1]] != s[idx[i]] {
                cur += 1;
            }
            s_comp[idx[i]] = cur;
        }
        sa_is(&s_comp, cur)
    };
    let lcp = calc_lcp(s, &sa);
    (sa, lcp)
}

/// ASCII 文字列 `s` の Suffix Array と LCP Array を `O(N)` で計算する。
pub fn sa_lcp_chars(s: &[char]) -> (Vec<usize>, Vec<usize>) {
    let n = s.len();
    if n == 0 {
        return (vec![], vec![]);
    }
    let s_usize: Vec<usize> = s.iter().map(|&c| {
        debug_assert!(c.is_ascii());
        c as usize
    }).collect();
    let sa = sa_is(&s_usize, 127);
    let lcp = calc_lcp(s, &sa);
    (sa, lcp)
}

fn calc_lcp<T: PartialEq>(s: &[T], sa: &[usize]) -> Vec<usize> {
    let n = s.len();
    if n <= 1 {
        return vec![];
    }
    let mut rnk = vec![0; n];
    for i in 0..n {
        rnk[sa[i]] = i;
    }
    let mut lcp = vec![0; n - 1];
    let mut h = 0usize;
    for i in 0..n {
        h = h.saturating_sub(1);
        if rnk[i] == 0 {
            continue;
        }
        let j = sa[rnk[i] - 1];
        while i + h < n && j + h < n && s[i + h] == s[j + h] {
            h += 1;
        }
        lcp[rnk[i] - 1] = h;
    }
    lcp
}

fn sa_is(s: &[usize], upper: usize) -> Vec<usize> {
    let n = s.len();
    match n {
        0 => return vec![],
        1 => return vec![0],
        2 => return if s[0] < s[1] { vec![0, 1] } else { vec![1, 0] },
        _ => {}
    }

    let mut sa = vec![!0; n];
    let mut ls = vec![false; n];
    for i in (0..n - 1).rev() {
        ls[i] = if s[i] == s[i + 1] { ls[i + 1] } else { s[i] < s[i + 1] };
    }
    let mut sum_l = vec![0; upper + 1];
    let mut sum_s = vec![0; upper + 1];
    for i in 0..n {
        if !ls[i] {
            sum_s[s[i]] += 1;
        } else {
            sum_l[s[i] + 1] += 1;
        }
    }
    for i in 0..=upper {
        sum_s[i] += sum_l[i];
        if i < upper {
            sum_l[i + 1] += sum_s[i];
        }
    }

    let induce = |sa: &mut [usize], lms: &[usize]| {
        sa.fill(!0);
        let mut buf = sum_s.clone();
        for &d in lms {
            if d == n {
                continue;
            }
            let old = buf[s[d]];
            buf[s[d]] += 1;
            sa[old] = d;
        }
        buf.copy_from_slice(&sum_l);
        let old = buf[s[n - 1]];
        buf[s[n - 1]] += 1;
        sa[old] = n - 1;
        for i in 0..n {
            let v = sa[i];
            if v >= 1 && v != !0 && !ls[v - 1] {
                let old = buf[s[v - 1]];
                buf[s[v - 1]] += 1;
                sa[old] = v - 1;
            }
        }
        buf.copy_from_slice(&sum_l);
        for i in (0..n).rev() {
            let v = sa[i];
            if v >= 1 && v != !0 && ls[v - 1] {
                buf[s[v - 1] + 1] -= 1;
                sa[buf[s[v - 1] + 1]] = v - 1;
            }
        }
    };

    let mut lms_map = vec![!0; n + 1];
    let mut m = 0;
    for i in 1..n {
        if !ls[i - 1] && ls[i] {
            lms_map[i] = m;
            m += 1;
        }
    }
    let mut lms = Vec::with_capacity(m);
    for i in 1..n {
        if !ls[i - 1] && ls[i] {
            lms.push(i);
        }
    }

    induce(&mut sa, &lms);

    if m > 0 {
        let mut sorted_lms = Vec::with_capacity(m);
        for &v in &sa {
            if lms_map[v] != !0 {
                sorted_lms.push(v);
            }
        }
        let mut rec_s = vec![0; m];
        let mut rec_upper = 0;
        rec_s[lms_map[sorted_lms[0]]] = 0;
        for i in 1..m {
            let mut l = sorted_lms[i - 1];
            let mut r = sorted_lms[i];
            let end_l = if lms_map[l] + 1 < m { lms[lms_map[l] + 1] } else { n };
            let end_r = if lms_map[r] + 1 < m { lms[lms_map[r] + 1] } else { n };
            let same = if end_l - l != end_r - r {
                false
            } else {
                while l < end_l {
                    if s[l] != s[r] {
                        break;
                    }
                    l += 1;
                    r += 1;
                }
                l != n && s[l] == s[r]
            };
            if !same {
                rec_upper += 1;
            }
            rec_s[lms_map[sorted_lms[i]]] = rec_upper;
        }

        let rec_sa = sa_is(&rec_s, rec_upper);

        for i in 0..m {
            sorted_lms[i] = lms[rec_sa[i]];
        }
        induce(&mut sa, &sorted_lms);
    }
    sa
}

#[cfg(test)]
mod tests {
    use super::*;

    fn naive_sa_lcp<T: Ord>(s: &[T]) -> (Vec<usize>, Vec<usize>) {
        let n = s.len();
        let mut sa: Vec<usize> = (0..n).collect();
        sa.sort_by_key(|&i| &s[i..]);
        let mut lcp = Vec::with_capacity(n.saturating_sub(1));
        for i in 0..n.saturating_sub(1) {
            let a = &s[sa[i]..];
            let b = &s[sa[i + 1]..];
            let l = a.iter().zip(b.iter()).take_while(|(x, y)| x == y).count();
            lcp.push(l);
        }
        (sa, lcp)
    }

    #[test]
    fn test_sa_lcp() {
        for n in 0..=6 {
            let mut p = 1;
            for _ in 0..n { p *= 3; }
            for mask in 0..p {
                let mut x = mask;
                let mut s = Vec::with_capacity(n);
                for _ in 0..n {
                    s.push((x % 3) as u32);
                    x /= 3;
                }
                assert_eq!(sa_lcp(&s), naive_sa_lcp(&s));
                let s_large: Vec<u32> = s.iter().map(|&v| v * 1000 + 500).collect();
                assert_eq!(sa_lcp(&s_large), naive_sa_lcp(&s_large));
                let s_chars: Vec<char> = s.iter().map(|&v| (b'a' + v as u8) as char).collect();
                assert_eq!(sa_lcp_chars(&s_chars), naive_sa_lcp(&s_chars));
            }
        }
    }
}
