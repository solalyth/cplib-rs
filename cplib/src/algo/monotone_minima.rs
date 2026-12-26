const INF: i64 = i64::MAX;

/// `f` が monotone であることを仮定して `ans[i] = min_{j} f(i, j)` を求める。
/// `(i, j)` のスライド回数は `O((H+W) log H)` 回。
/// `O(H + W log H))` time
pub fn monotone_minima(h: usize, w: usize, mut f: impl FnMut(usize, usize) -> i64) -> Vec<(i64, usize)> {
    assert!(0 < w);
    let mut ans = vec![(0, 0); h];
    let mut dfs = vec![(0, h, 0, w)];
    while let Some((il, ir, jl, jr)) = dfs.pop() {
        if il >= ir { continue; }
        let m = (il+ir)/2;
        let t = (jl..jr).map(|j| (f(m, j), j)).min().unwrap();
        ans[m] = t;
        dfs.push((m+1, ir, t.1, jr));
        dfs.push((il, m, jl, t.1+1));
    }
    ans
}

/// `b` が下に凸であることを仮定して min-plus convolution を求める。
/// `O((N + M) log(N + M))` time
pub fn minplus_conv(a: &[i64], b: &[i64]) -> Vec<i64> {
    minplus_conv2(a, b).into_iter().map(|t| t.0).collect()
}

pub fn minplus_conv2(a: &[i64], b: &[i64]) -> Vec<(i64, usize)> {
    let n = a.len();
    let m = b.len();
    assert!(n != 0 && m != 0);
    assert!(b.windows(3).all(|w| 2*w[1] <= w[0]+w[2]));
    monotone_minima(n+m-1, n, |k, i| { let j = k.wrapping_sub(i); if j < m {a[i]+b[j]} else {INF} })
}

/// `b` が上に凸（凹）であることを仮定して min-plus convolution を求める。
/// `O((N + M) log^2(N + M))` time
pub fn minplus_conv_concave(a: &[i64], b: &[i64]) -> Vec<i64> {
    minplus_conv_concave2(a, b).into_iter().map(|t| t.0).collect()
}

pub fn minplus_conv_concave2(a: &[i64], b: &[i64]) -> Vec<(i64, usize)> {
    let n = a.len();
    let m = b.len();
    assert!(n != 0 && m != 0);
    assert!(b.windows(3).all(|w| w[0]+w[2] <= 2*w[1]));
    let mut ans = vec![(INF, 0); n+m-1];
    let mut run_rect = |kl: usize, kr: usize, il: usize, ir: usize| {
        if kl >= kr || il >= ir { return; }
        let res = monotone_minima(kr-kl, ir-il, |r_idx, c_idx| {
            let k = kl + r_idx;
            let i = ir - 1 - c_idx;
            a[i] + b[k-i]
        });
        for (r_idx, &(v, c_idx)) in res.iter().enumerate() {
            let k = kl + r_idx;
            let i = ir - 1 - c_idx;
            ans[k] = ans[k].min((v, i));
        }
    };
    if n-1 < m { run_rect(n-1, m, 0, n); }
    let mut dfs = vec![(0, n)];
    while let Some((l, r)) = dfs.pop() {
        if r-l <= 1 { continue; }
        let mid = (l+r)/2;
        run_rect(mid-1, (r-1).min(l+m), l, mid);
        run_rect((r-1).max(l+m), (mid+m).min(n+m-1), mid, r);
        dfs.push((l, mid));
        dfs.push((mid, r));
    }
    ans
}

/// `g(i, j) := f(i, j, dp[i])` が totally monotone であることを仮定して `dp[j] = min_{i<j} f(i, j, dp[i])` を求める。
/// `(i, j)` のスライド回数は `O(N log^2 N)` 回。
/// `O(N log^2 N)` time
pub fn monge_dp(n: usize, mut f: impl FnMut(usize, usize, i64) -> i64) -> Vec<(i64, usize)> {
    let mut dp = vec![(INF, 0); n]; dp[0] = (0, 0);
    let mut dfs = vec![(0, n)];
    while let Some((l, mut r)) = dfs.pop() {
        if r < !r {
            if r-l <= 1 { continue; }
            dfs.push(((l+r)/2, r));
            dfs.push((l, !r));
            dfs.push((l, (l+r)/2));
        } else {
            r = !r;
            let m = (l+r)/2;
            let res = monotone_minima(r-m, m-l, |i, j| f(l+j, m+i, dp[l+j].0));
            for (i, &(v, c)) in res.iter().enumerate() {
                dp[m+i] = dp[m+i].min((v, l + c));
            }
        }
    }
    dp
}

/// `g(i, j) := f(i, j, dp[i])` が totally monotone であることを仮定して `dp[j] = min_{i<j} f(i, j, dp[i])` を求める。
/// `O(N log N)` time
pub fn simple_larsch_dp(n: usize, mut f: impl FnMut(usize, usize, i64) -> i64) -> Vec<(i64, usize)> {
    let mut dp = vec![(INF, 0); n]; dp[0] = (0, 0);
    if 1 < n { dp[n-1] = (f(0, n-1, dp[0].0), 0); }
    let mut dfs = vec![(0, n-1)];
    while let Some((l, mut r)) = dfs.pop() {
        if r < !r {
            if r-l <= 1 { continue; }
            let m = (l+r)/2;
            for i in dp[l].1..=dp[r].1 { dp[m] = dp[m].min((f(i, m, dp[i].0), i)); }
            dfs.push((m, r));
            dfs.push((l, !r));
            dfs.push((l, m));
        } else {
            r = !r;
            let m = (l+r)/2;
            for i in l+1..=m { dp[r] = dp[r].min((f(i, r, dp[i].0), i)); }
        }
    }
    dp
}
