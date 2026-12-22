//! Suffix Array & LCP Array (Doubling + Counting Sort, O(N log N))

/// `s` の要素はすべて `1..lim` に収まること
fn sa_lcp_inner(mut s: Vec<usize>, mut lim: usize) -> (Vec<usize>, Vec<usize>) {
    s.push(0);
    let n = s.len();
    let (mut x, mut y, mut sa, mut lcp, mut ws) = (s.clone(), vec![0; n], (0..n).collect::<Vec<_>>(), vec![0; n], vec![0; n.max(lim)]);
    let (mut j, mut p, mut k) = (0, 0, 0usize);
    while p < n {
        for i in 0..j { y[i] = n - j + i; }
        p = j;
        for i in 0..n { if sa[i] >= j { y[p] = sa[i] - j; p += 1; } }
        ws[..lim].fill(0);
        for &v in &x { ws[v] += 1; }
        for i in 1..lim { ws[i] += ws[i - 1]; }
        for &yi in y.iter().rev() { ws[x[yi]] -= 1; sa[ws[x[yi]]] = yi; }
        std::mem::swap(&mut x, &mut y);
        p = 1; x[sa[0]] = 0;
        for i in 1..n {
            let (a, b) = (sa[i - 1], sa[i]);
            x[b] = if y[a] == y[b] && y[a + j] == y[b + j] { p - 1 } else { p += 1; p - 1 };
        }
        j = (j * 2).max(1); lim = p;
    }
    for i in 0..n - 1 {
        k = k.saturating_sub(1);
        while s[i + k] == s[sa[x[i] - 1] + k] { k += 1; }
        lcp[x[i]] = k;
    }
    (sa[1..].to_vec(), lcp[2.min(n)..].to_vec())
}

pub fn sa_lcp(s: &[u32]) -> (Vec<usize>, Vec<usize>) {
    let n = s.len();
    let mx = s.iter().copied().max().unwrap_or(0) as usize;
    if mx <= n.max(256) {
        sa_lcp_inner(s.iter().map(|&v| v as usize + 1).collect(), mx + 2)
    } else {
        let mut idx: Vec<usize> = (0..n).collect();
        idx.sort_unstable_by_key(|&i| s[i]);
        let (mut x, mut p) = (vec![0; n], 1);
        for i in 0..n {
            if i > 0 && s[idx[i - 1]] != s[idx[i]] { p += 1; }
            x[idx[i]] = p;
        }
        sa_lcp_inner(x, p + 1)
    }
}

pub fn sa_lcp_chars(s: &[char]) -> (Vec<usize>, Vec<usize>) {
    sa_lcp_inner(s.iter().map(|&c| c as usize).collect(), 128)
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
    fn test_sa_lcp_slow() {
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
