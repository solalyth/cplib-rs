/// 区間 `0..r` を `(L, B)` のペアの列に変換する。下位 `B` bit 以外は `L` と一致する。`B == 0` の場合に注意。
pub fn decomp_prefix(r: usize) -> Vec<(usize, usize)> {
    let (mut res, mut l) = (vec![], 0);
    let lim = (usize::BITS - r.leading_zeros()) as usize;
    for b in (0..lim).rev() {
        if r>>b&1 == 1 { res.push((l, b)); l += 1<<b; }
    }
    res
}

/// 区間 `l..r` を `(L, B)` のペアの列に変換する。下位 `B` bit 以外は `L` と一致する。`B == 0` の場合に注意。
pub fn decomp_range(mut l: usize, r: usize) -> Vec<(usize, usize)> {
    let mut res = vec![];
    if r <= l { return res; }
    let lim = (usize::BITS - (r - l).leading_zeros()) as usize;
    for b in 0..lim {
        if r - l < 1<<b { break; }
        if l>>b & 1 == 1 { res.push((l, b)); l += 1<<b; }
    }
    let lim = (usize::BITS - (r - l).leading_zeros()) as usize;
    for b in (0..lim).rev() {
        if 1<<b <= r - l { res.push((l, b)); l += 1<<b; }
        if l == r { break; }
    }
    res
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decomp_range_64bit() {
        assert_eq!(decomp_prefix(0), vec![]);
        assert_eq!(decomp_range(5, 5), vec![]);
        assert_eq!(decomp_range(0, 1usize << 63), vec![(0, 63)]);

        for (l, r) in [(0, usize::MAX), (1, 1usize << 63), (3, 19), ((1usize << 63) - 5, (1usize << 63) + 7)] {
            let v = decomp_range(l, r);
            let mut cur = l;
            for (bl, b) in v {
                assert_eq!(bl, cur);
                assert_eq!(bl & ((1usize << b) - 1), 0);
                cur += 1usize << b;
            }
            assert_eq!(cur, r);
        }
    }
}
