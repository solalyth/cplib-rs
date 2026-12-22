//! Dynamic Li Chao Tree

/// 1次関数 `f(x) = a * x + b` の集合に対して、直線・線分の追加および点 `x` における最小値・最大値クエリを処理する。
///
/// 定義域 `[l, r)` を動的に分割するため、座標圧縮なしで負の座標や広範囲 (`[-10^18, 10^18)` など) を扱える。
/// 内部の評価値比較には `i128` を用いるため、端点での `a * x + b` の中間オーバーフローは起きない。
///
/// - 直線追加 (`add_line`): `O(log W)`
/// - 線分追加 (`add_segment`): `O(log^2 W)`
/// - 点クエリ (`query`, `query_line`): `O(log W)`
///
/// (`W = r - l`)
///
/// # 搭載機能
///
/// - [`Clone`], [`Debug`]
#[derive(Clone, Debug)]
pub struct DynLiChaoTree {
    pool: Vec<Node>,
    l: i64,
    r: i64,
    is_min: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Line {
    a: i64,
    b: i64,
}

impl Line {
    #[inline]
    fn eval(self, x: i64) -> i128 {
        self.a as i128 * x as i128 + self.b as i128
    }
}

#[derive(Clone, Debug)]
struct Node {
    line: Option<Line>,
    ch: [usize; 2],
}

impl Node {
    #[inline]
    fn new() -> Self {
        Self { line: None, ch: [!0, !0] }
    }
}

#[inline]
fn midpoint(l: i64, r: i64) -> i64 {
    ((l as i128 + r as i128) >> 1) as i64
}

impl DynLiChaoTree {
    /// 定義域 `[l, r)` の最小値クエリ用 Dynamic Li Chao Tree を構築する。
    ///
    /// # Panics
    ///
    /// `l >= r` のときパニックする。
    pub fn new(l: i64, r: i64) -> Self {
        Self::with_mode(l, r, true)
    }

    /// 定義域 `[l, r)` の最小値クエリ用 Dynamic Li Chao Tree を構築する。
    ///
    /// # Panics
    ///
    /// `l >= r` のときパニックする。
    pub fn new_min(l: i64, r: i64) -> Self {
        Self::with_mode(l, r, true)
    }

    /// 定義域 `[l, r)` の最大値クエリ用 Dynamic Li Chao Tree を構築する。
    ///
    /// # Panics
    ///
    /// `l >= r` のときパニックする。
    pub fn new_max(l: i64, r: i64) -> Self {
        Self::with_mode(l, r, false)
    }

    fn with_mode(l: i64, r: i64, is_min: bool) -> Self {
        assert!(l < r);
        Self { pool: vec![Node::new()], l, r, is_min }
    }

    /// 定義域 `[l, r)` を返す。
    pub fn domain(&self) -> (i64, i64) {
        (self.l, self.r)
    }

    /// 確保されているノード数を返す。
    pub fn len(&self) -> usize {
        self.pool.len()
    }

    /// 追加された直線・線分をすべて削除し、初期状態に戻す。
    pub fn clear(&mut self) {
        self.pool.truncate(1);
        self.pool[0] = Node::new();
    }

    /// 直線 `y = a * x + b` を定義域全体 `[l, r)` に追加する。
    pub fn add_line(&mut self, a: i64, b: i64) {
        self.add_line_at(0, self.l, self.r, Line { a, b });
    }

    /// 線分 `y = a * x + b` を区間 `[ql, qr)` (`[self.l, self.r)` との共通部分) に追加する。
    pub fn add_segment(&mut self, ql: i64, qr: i64, a: i64, b: i64) {
        let ql = ql.max(self.l);
        let qr = qr.min(self.r);
        if ql >= qr { return; }
        self.add_segment_at(0, self.l, self.r, ql, qr, Line { a, b });
    }

    /// 点 `x` における最小値 (または最大値) を返す。
    ///
    /// `x` が定義域外、または `x` を覆う直線・線分が 1 つもない場合は `None` を返す。
    pub fn query(&self, x: i64) -> Option<i64> {
        self.query_line(x).map(|(v, _)| v)
    }

    /// 点 `x` における最小値 (または最大値) と、それを達成する直線 `(a, b)` を返す。
    ///
    /// `x` が定義域外、または `x` を覆う直線・線分が 1 つもない場合は `None` を返す。
    pub fn query_line(&self, x: i64) -> Option<(i64, (i64, i64))> {
        if x < self.l || self.r <= x { return None; }
        let mut p = 0;
        let (mut l, mut r) = (self.l, self.r);
        let mut best: Option<(i128, Line)> = None;

        while p != !0 {
            if let Some(line) = self.pool[p].line {
                let v = line.eval(x);
                if best.is_none_or(|(bv, _)| self.is_better_val(v, bv)) {
                    best = Some((v, line));
                }
            }
            if l + 1 == r { break; }
            let mid = midpoint(l, r);
            if x < mid {
                r = mid;
                p = self.pool[p].ch[0];
            } else {
                l = mid;
                p = self.pool[p].ch[1];
            }
        }

        best.map(|(v, line)| {
            debug_assert!(i64::MIN as i128 <= v && v <= i64::MAX as i128);
            (v as i64, (line.a, line.b))
        })
    }

    /// `other` の全ての直線・線分を `self` にマージする。
    ///
    /// # Panics
    ///
    /// `self` と `other` の定義域または min/max 設定が異なる場合パニックする。
    pub fn merge(&mut self, mut other: Self) {
        assert_eq!((self.l, self.r, self.is_min), (other.l, other.r, other.is_min));
        if self.pool.len() < other.pool.len() {
            std::mem::swap(self, &mut other);
        }
        self.merge_node(0, self.l, self.r, &other, 0);
    }

    #[inline]
    fn is_better_val(&self, lhs: i128, rhs: i128) -> bool {
        if self.is_min { lhs < rhs } else { lhs > rhs }
    }

    #[inline]
    fn is_better(&self, lhs: Line, rhs: Line, x: i64) -> bool {
        self.is_better_val(lhs.eval(x), rhs.eval(x))
    }

    #[inline]
    fn ensure_child(&mut self, p: usize, side: usize) -> usize {
        if self.pool[p].ch[side] == !0 {
            let idx = self.pool.len();
            self.pool.push(Node::new());
            self.pool[p].ch[side] = idx;
        }
        self.pool[p].ch[side]
    }

    fn add_line_at(&mut self, mut p: usize, mut l: i64, mut r: i64, mut line: Line) {
        loop {
            let Some(mut cur) = self.pool[p].line else {
                self.pool[p].line = Some(line);
                return;
            };
            if l + 1 == r {
                if self.is_better(line, cur, l) {
                    self.pool[p].line = Some(line);
                }
                return;
            }
            let mid = midpoint(l, r);
            if self.is_better(line, cur, mid) {
                self.pool[p].line = Some(line);
                std::mem::swap(&mut line, &mut cur);
            }
            if self.is_better(line, cur, l) {
                p = self.ensure_child(p, 0);
                r = mid;
            } else if self.is_better(line, cur, r - 1) {
                p = self.ensure_child(p, 1);
                l = mid;
            } else {
                return;
            }
        }
    }

    fn add_segment_at(&mut self, p: usize, l: i64, r: i64, ql: i64, qr: i64, line: Line) {
        if ql <= l && r <= qr {
            self.add_line_at(p, l, r, line);
            return;
        }
        if let Some(cur) = self.pool[p].line {
            if !self.is_better(line, cur, ql.max(l)) && !self.is_better(line, cur, qr.min(r) - 1) {
                return;
            }
        }
        let mid = midpoint(l, r);
        if ql < mid {
            let ch = self.ensure_child(p, 0);
            self.add_segment_at(ch, l, mid, ql, qr, line);
        }
        if mid < qr {
            let ch = self.ensure_child(p, 1);
            self.add_segment_at(ch, mid, r, ql, qr, line);
        }
    }

    fn copy_subtree(&mut self, other: &Self, pb: usize) -> usize {
        let idx = self.pool.len();
        self.pool.push(Node { line: other.pool[pb].line, ch: [!0, !0] });
        for side in 0..2 {
            let cb = other.pool[pb].ch[side];
            if cb != !0 {
                let ca = self.copy_subtree(other, cb);
                self.pool[idx].ch[side] = ca;
            }
        }
        idx
    }

    fn merge_node(&mut self, pa: usize, l: i64, r: i64, other: &Self, pb: usize) {
        if let Some(line) = other.pool[pb].line {
            self.add_line_at(pa, l, r, line);
        }
        if l + 1 == r { return; }
        let mid = midpoint(l, r);
        let bounds = [(l, mid), (mid, r)];
        for (side, &(nl, nr)) in bounds.iter().enumerate() {
            let cb = other.pool[pb].ch[side];
            if cb == !0 { continue; }
            if self.pool[pa].ch[side] == !0 {
                let ca = self.copy_subtree(other, cb);
                self.pool[pa].ch[side] = ca;
            } else {
                let ca = self.pool[pa].ch[side];
                self.merge_node(ca, nl, nr, other, cb);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::{RngExt, SeedableRng};

    #[test]
    fn test_basic_min_max() {
        let mut lct_min = DynLiChaoTree::new(-10, 11);
        let mut lct_max = DynLiChaoTree::new_max(-10, 11);
        assert_eq!(lct_min.query(0), None);
        assert_eq!(lct_min.query(-11), None);
        assert_eq!(lct_min.query(11), None);

        let lines = [(2, 3), (-1, 5), (0, 2), (4, -10)];
        for &(a, b) in &lines {
            lct_min.add_line(a, b);
            lct_max.add_line(a, b);
        }

        for x in -10..=10 {
            let expected_min = lines.iter().map(|&(a, b)| a * x + b).min().unwrap();
            let expected_max = lines.iter().map(|&(a, b)| a * x + b).max().unwrap();
            assert_eq!(lct_min.query(x), Some(expected_min));
            assert_eq!(lct_max.query(x), Some(expected_max));

            let (v, (a, b)) = lct_min.query_line(x).unwrap();
            assert_eq!(v, expected_min);
            assert_eq!(a * x + b, expected_min);
        }

        lct_min.clear();
        assert_eq!(lct_min.len(), 1);
        assert_eq!(lct_min.query(0), None);
    }

    #[test]
    fn test_segments_and_ties() {
        let mut lct = DynLiChaoTree::new_min(-20, 20);
        // 交点がちょうど整数かつ区間端に来るケースを含む
        lct.add_segment(-10, 5, 1, 0);
        lct.add_segment(-5, 10, -1, 0);
        lct.add_segment(0, 15, 0, -2);
        lct.add_segment(100, 200, 1, 1); // 定義域外
        lct.add_segment(3, 3, 0, -100); // 空区間

        let segs = [(-10, 5, 1i64, 0i64), (-5, 10, -1, 0), (0, 15, 0, -2)];
        for x in -20..20 {
            let expected = segs
                .iter()
                .filter(|&&(l, r, _, _)| l <= x && x < r)
                .map(|&(_, _, a, b)| a * x + b)
                .min();
            assert_eq!(lct.query(x), expected, "x = {x}");
        }
    }

    #[test]
    fn test_large_coordinates_no_overflow() {
        let mut lct = DynLiChaoTree::new(-1_000_000_000_000_000_000, 1_000_000_000_000_000_001);
        lct.add_line(1_000_000_000, 0);
        lct.add_line(-1_000_000_000, 10);
        lct.add_segment(-100, 100, 0, -5_000_000_000);

        assert_eq!(lct.query(0), Some(-5_000_000_000));
        assert_eq!(lct.query(100), Some(-99_999_999_990));
        assert_eq!(lct.query(-100), Some(-100_000_000_000));
    }

    #[test]
    fn test_random_differential_min_and_max() {
        let mut rng = rand::rngs::StdRng::seed_from_u64(42);
        for &is_min in &[true, false] {
            let (dl, dr) = (-80i64, 81i64);
            let mut lct = if is_min {
                DynLiChaoTree::new_min(dl, dr)
            } else {
                DynLiChaoTree::new_max(dl, dr)
            };
            let mut naive: Vec<Option<i64>> = vec![None; (dr - dl) as usize];

            for _ in 0..300 {
                if rng.random_bool(0.3) {
                    let a = rng.random_range(-50..=50);
                    let b = rng.random_range(-1000..=1000);
                    lct.add_line(a, b);
                    for x in dl..dr {
                        let v = a * x + b;
                        let slot = &mut naive[(x - dl) as usize];
                        *slot = Some(match *slot {
                            None => v,
                            Some(cur) => if is_min { cur.min(v) } else { cur.max(v) },
                        });
                    }
                } else {
                    let mut ql = rng.random_range(dl - 10..=dr + 10);
                    let mut qr = rng.random_range(dl - 10..=dr + 10);
                    if ql > qr { std::mem::swap(&mut ql, &mut qr); }
                    let a = rng.random_range(-50..=50);
                    let b = rng.random_range(-1000..=1000);
                    lct.add_segment(ql, qr, a, b);
                    for x in ql.max(dl)..qr.min(dr) {
                        let v = a * x + b;
                        let slot = &mut naive[(x - dl) as usize];
                        *slot = Some(match *slot {
                            None => v,
                            Some(cur) => if is_min { cur.min(v) } else { cur.max(v) },
                        });
                    }
                }

                for x in dl..dr {
                    assert_eq!(lct.query(x), naive[(x - dl) as usize]);
                }
            }
        }
    }

    #[test]
    fn test_merge() {
        let mut rng = rand::rngs::StdRng::seed_from_u64(12345);
        let (dl, dr) = (-64i64, 64i64);
        let mut a = DynLiChaoTree::new_min(dl, dr);
        let mut b = DynLiChaoTree::new_min(dl, dr);
        let mut naive = vec![None::<i64>; (dr - dl) as usize];

        for i in 0..80 {
            let mut ql = rng.random_range(dl..=dr);
            let mut qr = rng.random_range(dl..=dr);
            if ql > qr { std::mem::swap(&mut ql, &mut qr); }
            let slope = rng.random_range(-30..=30);
            let intercept = rng.random_range(-500..=500);
            if i % 2 == 0 {
                a.add_segment(ql, qr, slope, intercept);
            } else {
                b.add_segment(ql, qr, slope, intercept);
            }
            for x in ql..qr {
                let v = slope * x + intercept;
                let slot = &mut naive[(x - dl) as usize];
                *slot = Some(slot.map_or(v, |c| c.min(v)));
            }
        }

        a.merge(b);
        for x in dl..dr {
            assert_eq!(a.query(x), naive[(x - dl) as usize]);
        }
    }
}
