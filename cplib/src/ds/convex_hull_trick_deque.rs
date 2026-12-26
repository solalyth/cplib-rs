use std::collections::VecDeque;


/// 最大値を取る区間の区切れを返す。すなわち、`x in (-inf, sep]` ならば左が最大で、`(sep, inf)` ならば右が最大である。
fn sep(l: (i64, i64), r: (i64, i64)) -> i64 {
    debug_assert!(l.0 < r.0);
    (l.1 - r.1).div_euclid(r.0 - l.0)
}



/// 一次関数の集合に対して、点 `x` における最大値を求めることができる。
/// 
/// - 直線追加 (push_front/push_back): amortized `O(1)`
/// - point max クエリ: `O(log N)`
/// 
/// # Reference
/// 
/// - [クエリが整数の Convex Hull Trick の凸判定 (noshi91)](https://noshi91.hatenablog.com/entry/2021/03/23/200810)
#[derive(Debug)]
pub struct ConvexHullTrick {
    dat: VecDeque<(i64, i64)>,
}

impl ConvexHullTrick {
    pub fn new() -> Self {
        Self { dat: VecDeque::new() }
    }
    
    /// `a` は末尾の傾き以上である必要がある。
    pub fn push_back(&mut self, a: i64, b: i64) {
        if let Some(r) = self.dat.back() {
            assert!(r.0 <= a);
            if r.0 == a {
                if b <= r.1 { return; } else { self.dat.pop_back(); }
            }
        }
        
        while self.dat.len() >= 2 {
            let l = self.dat[self.dat.len()-2];
            let r = self.dat[self.dat.len()-1];
            if sep(l, r) < sep(r, (a, b)) { break; }
            self.dat.pop_back();
        }
        self.dat.push_back((a, b));
    }
    
    pub fn push_front(&mut self, a: i64, b: i64) {
        if let Some(l) = self.dat.front() {
            assert!(a <= l.0);
            if l.0 == a {
                if b <= l.1 { return; } else { self.dat.pop_front(); }
            }
        }
        
        while self.dat.len() >= 2 {
            let m = self.dat[0];
            let r = self.dat[1];
            if sep((a, b), m) < sep(m, r) { break; }
            self.dat.pop_front();
        }
        self.dat.push_front((a, b));
    }
    
    pub fn query(&self, x: i64) -> i64 {
        let (mut ok, mut ng) = (0, self.dat.len());
        while ng-ok > 1 {
            let i = (ok+ng)/2;
            if x <= sep(self.dat[i-1], self.dat[i]) { ng = i; } else { ok = i; }
        }
        let (a, b) = self.dat[ok];
        a*x + b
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
            let mut lines: Vec<(i64, i64)> = (0..25)
                .map(|_| (rng.random_range(-20..=20), rng.random_range(-100..=100)))
                .collect();
            lines.sort_by_key(|l| l.0);
            let mut back = ConvexHullTrick::new();
            for &(a, b) in &lines { back.push_back(a, b); }
            let mut front = ConvexHullTrick::new();
            for &(a, b) in lines.iter().rev() { front.push_front(a, b); }
            for x in -30..=30 {
                let want = lines.iter().map(|&(a, b)| a * x + b).max().unwrap();
                assert_eq!(back.query(x), want);
                assert_eq!(front.query(x), want);
            }
        }
    }
}
