type Int = i64;
const ABS_MAX_A: Int = 2e9 as Int;
const ABS_MAX_B: Int = 4e18 as Int;

/// 平方分割バケットによる Convex Hull Trick (最大値クエリ)
///
/// 一次関数 `f(x) = a*x + b` の集合に対して、点 `x` における最大値を求める。
/// バケットごとの最大傾き `max_a` と最大区間右端 `max_r` を別配列で持ち、
/// `BTreeSet` を使わずに傾き探索・クエリ探索をともに $O(\log N)$ で行う。
///
/// 一次関数 `(a, b)` やクエリ `x` について `-2e9 <= a, x <= 2e9, -4e18 <= b <= 4e18` であることを要請する。
///
/// # 計算量
///
/// - `add_line`: $O(\sqrt{N})$
/// - `query`: $O(\log N)$
///
/// # 参考
///
/// - [クエリが整数の Convex Hull Trick の凸判定 (noshi91)](https://noshi91.hatenablog.com/entry/2021/03/23/200810)
///
/// # 搭載機能
///
/// - `Clone`, `Debug`, `Default`
#[derive(Clone, Debug)]
pub struct ConvexHullTrick {
    bkt: Vec<Vec<Line>>,
    max_a: Vec<Int>,
    max_r: Vec<Int>,
    len: usize,
}

#[derive(Clone, Copy, Debug)]
struct Line {
    a: Int,
    b: Int,
    r: Int,
}

/// 左の直線 `l` が最大となる右端 `x` を返す（`x <= sep` なら左、`sep < x` なら右が最大）。
#[inline]
fn sep(l: (Int, Int), r: (Int, Int)) -> Int {
    debug_assert!(l.0 < r.0);
    (l.1 - r.1).div_euclid(r.0 - l.0)
}

impl ConvexHullTrick {
    const MIN_B: usize = 32;

    pub fn new() -> Self {
        Self {
            bkt: vec![vec![Line { a: 0, b: -ABS_MAX_B, r: Int::MAX }]],
            max_a: vec![0],
            max_r: vec![Int::MAX],
            len: 1,
        }
    }

    fn prev_pos(&self, b: usize, idx: usize) -> Option<(usize, usize)> {
        if 0 < idx { Some((b, idx-1)) }
        else if 0 < b { Some((b-1, self.bkt[b-1].len()-1)) }
        else { None }
    }

    fn next_pos(&self, b: usize, idx: usize) -> Option<(usize, usize)> {
        if idx+1 < self.bkt[b].len() { Some((b, idx+1)) }
        else if b+1 < self.bkt.len() { Some((b+1, 0)) }
        else { None }
    }

    fn insert_at(&mut self, b: usize, idx: usize, line: Line) {
        if idx == self.bkt[b].len() { self.max_a[b] = line.a; self.max_r[b] = line.r; }
        self.bkt[b].insert(idx, line);
        self.len += 1;
        if (self.bkt.len()/4).max(Self::MIN_B) < self.bkt[b].len() {
            let mid = self.bkt[b].len()/2;
            let r = self.bkt[b].split_off(mid);
            let llast = *self.bkt[b].last().unwrap();
            let rma = std::mem::replace(&mut self.max_a[b], llast.a);
            let rmr = std::mem::replace(&mut self.max_r[b], llast.r);
            self.bkt.insert(b+1, r);
            self.max_a.insert(b+1, rma);
            self.max_r.insert(b+1, rmr);
        }
    }

    fn remove_at(&mut self, b: usize, idx: usize) {
        self.bkt[b].remove(idx);
        self.len -= 1;
        if self.bkt[b].is_empty() {
            self.bkt.remove(b);
            self.max_a.remove(b);
            self.max_r.remove(b);
        } else if idx == self.bkt[b].len() {
            let last = *self.bkt[b].last().unwrap();
            self.max_a[b] = last.a;
            self.max_r[b] = last.r;
        }
    }

    fn rebuild(&mut self) {
        let n = self.len;
        let nb = n.div_ceil(Self::MIN_B/2).min(((n as f64)*4.0).sqrt().ceil() as usize);
        let mut iter = std::mem::take(&mut self.bkt).into_iter().flatten();
        self.max_a.clear();
        self.max_r.clear();
        for i in 0..nb {
            let cur: Vec<Line> = iter.by_ref().take(n*(i+1)/nb - n*i/nb).collect();
            let last = *cur.last().unwrap();
            self.max_a.push(last.a);
            self.max_r.push(last.r);
            self.bkt.push(cur);
        }
    }

    /// 直線 `y = a*x + b` を追加する。$O(\sqrt{N})$
    ///
    /// # Panics
    ///
    /// if not `-2e9 <= a <= 2e9 && -4e18 <= b <= 4e18`
    pub fn add_line(&mut self, a: Int, b: Int) {
        assert!(a.unsigned_abs() <= ABS_MAX_A as _ && b.unsigned_abs() <= ABS_MAX_B as _);

        let mut nb = self.max_a.partition_point(|&m| m < a);
        let ni = if nb < self.bkt.len() {
            let bkt = &self.bkt[nb];
            bkt[..bkt.len()-1].partition_point(|l| l.a < a)
        } else {
            nb = self.bkt.len()-1;
            self.bkt[nb].len()
        };

        let mut del: Vec<(usize, usize)> = vec![];
        let mut cur_r = (ni < self.bkt[nb].len()).then_some((nb, ni));
        let mut cur_l = self.prev_pos(nb, ni);

        if let Some((rb, ri)) = cur_r && self.bkt[rb][ri].a == a {
            if b <= self.bkt[rb][ri].b { return; }
            del.push((rb, ri));
            cur_r = self.next_pos(rb, ri);
        } else if let Some((lb, li)) = cur_l {
            let ll = self.bkt[lb][li];
            if ll.r < sep((ll.a, ll.b), (a, b)) { return; }
        }

        let mut qr = Int::MAX;
        while let Some((rb, ri)) = cur_r {
            let rl = self.bkt[rb][ri];
            let s = sep((a, b), (rl.a, rl.b));
            if s < rl.r { qr = s; break; }
            del.push((rb, ri));
            cur_r = self.next_pos(rb, ri);
        }
        while let Some((lb, li)) = cur_l && let Some((plb, pli)) = self.prev_pos(lb, li) {
            let ll = self.bkt[lb][li];
            if self.bkt[plb][pli].r < sep((ll.a, ll.b), (a, b)) { break; }
            del.push((lb, li));
            cur_l = Some((plb, pli));
        }
        if let Some((lb, li)) = cur_l {
            let ll = self.bkt[lb][li];
            let s = sep((ll.a, ll.b), (a, b));
            if qr <= s { return; }
            self.bkt[lb][li].r = s;
            if li+1 == self.bkt[lb].len() { self.max_r[lb] = s; }
        }

        if !del.is_empty() {
            del.sort_unstable();
            let (ib, ii) = del[0];
            for &(db, di) in del[1..].iter().rev() { self.remove_at(db, di); }
            self.bkt[ib][ii] = Line { a, b, r: qr };
            if ii+1 == self.bkt[ib].len() { self.max_a[ib] = a; self.max_r[ib] = qr; }
            if 16 < self.bkt.len() && self.len*8 < self.bkt.len()*self.bkt.len() { self.rebuild(); }
        } else {
            self.insert_at(nb, ni, Line { a, b, r: qr });
        }
    }

    /// 点 `x` における最大値を返す。$O(\log N)$
    ///
    /// # Panics
    ///
    /// if not `-2e9 <= x <= 2e9`
    pub fn query(&self, x: Int) -> Int {
        assert!(x.unsigned_abs() <= ABS_MAX_A as _);
        let b = self.max_r.partition_point(|&m| m < x);
        let bkt = &self.bkt[b];
        let l = bkt[bkt[..bkt.len()-1].partition_point(|l| l.r < x)];
        l.a*x + l.b
    }
}

impl Default for ConvexHullTrick { fn default() -> Self { Self::new() } }



#[cfg(test)]
mod tests {
    use super::*;

    fn assert_invariants(cht: &ConvexHullTrick) {
        assert_eq!(cht.max_a.len(), cht.bkt.len());
        assert_eq!(cht.max_r.len(), cht.bkt.len());
        let mut cnt = 0;
        let mut prev: Option<Line> = None;
        for (i, b) in cht.bkt.iter().enumerate() {
            assert!(!b.is_empty());
            for &l in b {
                if let Some(p) = prev { assert!(p.a < l.a); assert!(p.r < l.r); }
                prev = Some(l);
                cnt += 1;
            }
            let last = *b.last().unwrap();
            assert_eq!(cht.max_a[i], last.a);
            assert_eq!(cht.max_r[i], last.r);
        }
        assert_eq!(cnt, cht.len);
        assert_eq!(prev.unwrap().r, i64::MAX);
    }

    #[test]
    fn test_cht_bucket_dominated_line() {
        let mut cht = ConvexHullTrick::new();
        for a in -10..0 { cht.add_line(a, -a*a*10); }
        cht.add_line(0, 17);
        cht.add_line(10, 0);
        cht.add_line(9, 0);
        for a in 11..30 { cht.add_line(a, -a*a); }
        assert_invariants(&cht);
        assert_eq!(cht.query(1), 17);
    }

    #[test]
    fn test_cht_bucket_random_and_shrink() {
        let mut state: u64 = 0x1234_5678_9abc_def0;
        let mut next = || {
            state ^= state<<13;
            state ^= state>>7;
            state ^= state<<17;
            state
        };

        for _ in 0..100 {
            let mut cht = ConvexHullTrick::new();
            let mut lines = vec![];
            for _ in 0..40 {
                let a = (next()%41) as i64 - 20;
                let b = (next()%201) as i64 - 100;
                cht.add_line(a, b);
                lines.push((a, b));
                assert_invariants(&cht);
                for x in -30..=30 {
                    let want = lines.iter().map(|&(a, b)| a*x + b).max().unwrap();
                    assert_eq!(cht.query(x), want);
                }
            }
        }

        // 大量追加後に 1 本でほぼ全削除されたときのバケット縮小確認
        let mut big = ConvexHullTrick::new();
        for a in 0..3000i64 { big.add_line(2*a, -a*a); }
        assert_invariants(&big);
        assert!(16 < big.bkt.len());
        big.add_line(0, 100_000_000);
        assert_invariants(&big);
        assert!(big.bkt.len() <= 16);
        assert_eq!(big.query(0), 100_000_000);
    }
}
