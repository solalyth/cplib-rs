use std::collections::VecDeque;

type Int = i64;
const ABS_MAX_A: Int = 2e9 as Int;
const ABS_MAX_B: Int = 4e18 as Int;

/// `l.0 < m.0 < r.0` のとき、`m` が `l`, `r` に覆われずに必要なら `true` を返す。
#[inline]
fn check(l: (Int, Int), m: (Int, Int), r: (Int, Int)) -> bool {
    debug_assert!(l.0 < m.0 && m.0 < r.0);
    i128::from(l.1-m.1)*i128::from(r.0-m.0) < i128::from(m.1-r.1)*i128::from(m.0-l.0)
}



/// VecDeque による Convex Hull Trick (最大値クエリ)
///
/// 一次関数 `(a, b)` やクエリ `x` について `-2e9 <= a, x <= 2e9, -4e18 <= b <= 4e18` であることを要請する。
///
/// # 計算量
///
/// - `push_front`, `push_back`: amortized $O(1)$
/// - `query`: $O(\log N)$
///
/// # 搭載機能
///
/// - `Clone`, `Debug`, `Default`
#[derive(Clone, Debug, Default)]
pub struct ConvexHullTrick {
    dat: VecDeque<(Int, Int)>,
}

impl ConvexHullTrick {
    pub fn new() -> Self { Self { dat: VecDeque::new() } }

    /// 末尾に直線 `y = a*x + b` を追加する（`a` は末尾の傾き以上）。
    ///
    /// # Panics
    ///
    /// if not `-2e9 <= a <= 2e9 && -4e18 <= b <= 4e18` and `self.dat.back().is_none_or(|r| r.0 <= a)`
    pub fn push_back(&mut self, a: Int, b: Int) {
        assert!(a.unsigned_abs() <= ABS_MAX_A as _ && b.unsigned_abs() <= ABS_MAX_B as _);
        if let Some(&(ra, rb)) = self.dat.back() {
            assert!(ra <= a);
            if ra == a { if b <= rb { return; } else { self.dat.pop_back(); } }
        }
        while 2 <= self.dat.len() && !check(self.dat[self.dat.len()-2], self.dat[self.dat.len()-1], (a, b)) {
            self.dat.pop_back();
        }
        self.dat.push_back((a, b));
    }

    /// 先頭に直線 `y = a*x + b` を追加する（`a` は先頭の傾き以下）。
    ///
    /// # Panics
    ///
    /// if not `-2e9 <= a <= 2e9 && -4e18 <= b <= 4e18` and `self.dat.front().is_none_or(|l| a <= l.0)`
    pub fn push_front(&mut self, a: Int, b: Int) {
        assert!(a.unsigned_abs() <= ABS_MAX_A as _ && b.unsigned_abs() <= ABS_MAX_B as _);
        if let Some(&(la, lb)) = self.dat.front() {
            assert!(a <= la);
            if la == a { if b <= lb { return; } else { self.dat.pop_front(); } }
        }
        while 2 <= self.dat.len() && !check((a, b), self.dat[0], self.dat[1]) {
            self.dat.pop_front();
        }
        self.dat.push_front((a, b));
    }

    /// 点 `x` における最大値を返す。$O(\log N)$
    ///
    /// # Panics
    ///
    /// if not `!self.dat.is_empty() && -2e9 <= x <= 2e9`
    pub fn query(&self, x: Int) -> Int {
        assert!(!self.dat.is_empty() && x.unsigned_abs() <= ABS_MAX_A as _);
        let eval = |(a, b): (Int, Int)| a*x + b;
        let (s1, s2) = self.dat.as_slices();
        let s = if let (Some(&l), Some(&r)) = (s1.last(), s2.first()) && eval(l) < eval(r) { s2 } else { s1 };
        let (mut base, mut len) = (0, s.len());
        while 1 < len {
            let half = len/2;
            let mid = base + half;
            if eval(s[mid-1]) < eval(s[mid]) { base = mid; }
            len -= half;
        }
        eval(s[base])
    }
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cht_deque_query_and_push_front() {
        let mut cht = ConvexHullTrick::new();
        cht.push_back(0, 3);
        cht.push_back(2, 0);
        assert_eq!(cht.query(1), 3);

        let mut cht2 = ConvexHullTrick::new();
        cht2.push_front(2, 0);
        cht2.push_front(1, 0);
        cht2.push_front(0, 10);
        assert_eq!(cht2.query(0), 10);
        assert_eq!(cht2.query(10), 20);
    }

    #[test]
    fn test_cht_deque_random() {
        use rand::{Rng, SeedableRng};
        let mut rng = rand::rngs::StdRng::seed_from_u64(1);
        for _ in 0..100 {
            let mut lines: Vec<(Int, Int)> = (0..25)
                .map(|_| (rng.random_range(-20..=20), rng.random_range(-100..=100)))
                .collect();
            lines.sort_by_key(|l| l.0);
            let mut back = ConvexHullTrick::new();
            for &(a, b) in &lines { back.push_back(a, b); }
            let mut front = ConvexHullTrick::new();
            for &(a, b) in lines.iter().rev() { front.push_front(a, b); }
            let mut both = ConvexHullTrick::new();
            let mid = lines.len()/2;
            for &(a, b) in &lines[mid..] { both.push_back(a, b); }
            for &(a, b) in lines[..mid].iter().rev() { both.push_front(a, b); }
            for x in -30..=30 {
                let want = lines.iter().map(|&(a, b)| a*x + b).max().unwrap();
                assert_eq!(back.query(x), want);
                assert_eq!(front.query(x), want);
                assert_eq!(both.query(x), want);
            }
        }
    }
}
