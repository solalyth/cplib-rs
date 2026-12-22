//! 書かせてみただけ

/// SMAWK Algorithm
/// `h x w` の Totally Monotone 行列の各行の最適列インデックスを O(h + w) で求める。
///
/// `select(i, j, k)`: 行 `i` において、列 `j` よりも列 `k` (ただし j < k) の方が
/// 優れている（最小化なら A[i][j] > A[i][k]）ときに `true` を返すクロージャ。
pub fn smawk(h: usize, w: usize, mut select: impl FnMut(usize, usize, usize) -> bool) -> Vec<usize> {
    if h == 0 || w == 0 {
        return vec![];
    }
    let mut rows: Vec<usize> = (0..h).collect();
    let mut cols: Vec<usize> = (0..w).collect();
    let mut ans = vec![0; h];
    smawk_inner(&mut rows, &mut cols, &mut ans, &mut select);
    ans
}

fn smawk_inner<F>(rows: &mut [usize], cols: &mut [usize], ans: &mut [usize], select: &mut F) where F: FnMut(usize, usize, usize) -> bool, {
    let h = rows.len();
    if h == 0 {
        return;
    }

    // 1. REDUCE step: 列数を高々 h 個に絞る (in-place stack)
    let mut top = 0;
    for i in 0..cols.len() {
        let c = cols[i];
        while top > 0 && select(rows[top - 1], cols[top - 1], c) {
            top -= 1;
        }
        if top < h {
            cols[top] = c;
            top += 1;
        }
    }
    let cols = &mut cols[..top];

    // 2. INTERPOLATE step: 奇数番目(1-indexedで偶数番目)の行を取り出して再帰
    let mut odd_rows = Vec::with_capacity(h / 2);
    for i in (1..h).step_by(2) {
        odd_rows.push(rows[i]);
    }
    let mut odd_cols = cols.to_vec();
    smawk_inner(&mut odd_rows, &mut odd_cols, ans, select);

    // 3. 偶数番目の行の最適列を、前後の奇数行の結果に挟まれた範囲から線形探索で求める
    let mut c_idx = 0;
    for i in (0..h).step_by(2) {
        let r = rows[i];
        let limit = if i + 1 < h {
            ans[rows[i + 1]]
        } else {
            *cols.last().unwrap()
        };
        let mut best_c = cols[c_idx];
        while cols[c_idx] < limit {
            c_idx += 1;
            let next_c = cols[c_idx];
            if select(r, best_c, next_c) {
                best_c = next_c;
            }
        }
        ans[r] = best_c;
    }
}

/// 通常の2次元配列コスト `cost(i, j)` から最小値を取る列を求めるラッパー
pub fn smawk_min<T: PartialOrd, C: FnMut(usize, usize) -> T>(
    h: usize,
    w: usize,
    mut cost: C,
) -> Vec<usize> {
    smawk(h, w, |i, j, k| cost(i, j) > cost(i, k))
}

/// 分割統治 + SMAWK によるオンライン Monge DP
/// dp[i] = min_{0 <= j < i} (dp[j] + w(j, i))  (for 1 <= i < n)
/// を O(n log n) 時間、O(n) 空間で計算する。
///
/// - `n`: 状態数 (0 から n-1 まで)
/// - `init`: dp[0] の初期値
/// - `cost(j, i, dp_j)`: 遷移コスト dp[j] + w(j, i) を返す関数 (0 <= j < i < n)
/// - 戻り値: `(dp, argmin)` のペア
pub fn online_monge_dp<T, C>(n: usize, init: T, mut cost: C) -> (Vec<T>, Vec<usize>)
where
    T: Copy + PartialOrd,
    C: FnMut(usize, usize, T) -> T,
{
    assert!(n > 0);
    let mut dp = vec![init; n];
    let mut best_from = vec![0; n];
    let mut has_val = vec![false; n];
    has_val[0] = true;

    fn dfs<T, C>(
        l: usize,
        r: usize,
        dp: &mut [T],
        best_from: &mut [usize],
        has_val: &mut [bool],
        cost: &mut C,
    ) where
        T: Copy + PartialOrd,
        C: FnMut(usize, usize, T) -> T,
    {
        if r - l <= 1 {
            return;
        }
        let m = (l + r) >> 1;
        dfs(l, m, dp, best_from, has_val, cost);

        let h = r - m;
        let w = m - l;
        // 行 i (実際のインデックス m + i) に対する、列 j (実際のインデックス l + j) からの最適遷移を SMAWK で一括計算
        let best_cols = smawk(h, w, |i, j, k| {
            let row = m + i;
            let col1 = l + j;
            let col2 = l + k;
            cost(col1, row, dp[col1]) > cost(col2, row, dp[col2])
        });

        for (i, &c) in best_cols.iter().enumerate() {
            let row = m + i;
            let col = l + c;
            let val = cost(col, row, dp[col]);
            if !has_val[row] || val < dp[row] {
                dp[row] = val;
                best_from[row] = col;
                has_val[row] = true;
            }
        }

        dfs(m, r, dp, best_from, has_val, cost);
    }

    dfs(0, n, &mut dp, &mut best_from, &mut has_val, &mut cost);
    (dp, best_from)
}
