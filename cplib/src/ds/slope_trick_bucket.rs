use crate::cplib::bbst::bucket_map::BucketMap;

/// Slope Trick (`BucketMap` による重み付き区分線形凸関数の管理)
///
/// 傾き変化点とその重み（傾き変化量）を 2 つの [`BucketMap`] で管理する。
/// [`BinaryHeap`](std::collections::BinaryHeap) 版と異なり、大きな重み `w` を持つ
/// $w \cdot \max(a - x, 0)$ や $w \cdot |x - a|$ を 1 回の操作で追加できる。
///
/// # 計算量
///
/// - `min`, `argmin_range`, `add_all`, `shift`, `shift_min`, `clear_left`, `clear_right`: $O(1)$
/// - `add_a_minus_x`, `add_x_minus_a`, `add_abs`: amortized $O(\sqrt{N})$
/// - `merge`: amortized $O(\min(|A|, |B|) \sqrt{\max(|A|, |B|)})$
/// - `eval`: $O(N)$
///
/// # 搭載機能
///
/// - `Clone`, `Debug`, `Default`
#[derive(Clone, Debug, Default)]
pub struct SlopeTrick {
    min_f: i64,
    l: BucketMap<i64, i64>,
    r: BucketMap<i64, i64>,
    add_l: i64,
    add_r: i64,
}

impl SlopeTrick {
    pub fn new() -> Self { Self::default() }

    fn top_l(&self) -> Option<i64> { self.l.last().map(|(&v, _)| v+self.add_l) }
    fn top_r(&self) -> Option<i64> { self.r.first().map(|(&v, _)| v+self.add_r) }

    fn push_l(&mut self, a: i64, w: i64) {
        if w == 0 { return; }
        let k = a-self.add_l;
        if let Some(v) = self.l.get_mut(&k) { *v += w; } else { self.l.insert(k, w); }
    }

    fn push_r(&mut self, a: i64, w: i64) {
        if w == 0 { return; }
        let k = a-self.add_r;
        if let Some(v) = self.r.get_mut(&k) { *v += w; } else { self.r.insert(k, w); }
    }

    /// 最小値 $\min_x f(x)$ を返す。$O(1)$
    pub fn min(&self) -> i64 { self.min_f }

    /// 最小値を取る区間 $[L, R]$ を返す（`None` は $-\infty$ / $+\infty$）。$O(1)$
    pub fn argmin_range(&self) -> (Option<i64>, Option<i64>) { (self.top_l(), self.top_r()) }

    /// 定数加算: $f(x) \leftarrow f(x) + a$。$O(1)$
    pub fn add_all(&mut self, a: i64) { self.min_f += a; }

    /// $f(x) \leftarrow f(x) + w \cdot \max(a - x, 0)$。amortized $O(\sqrt{N})$
    ///
    /// # Panics
    ///
    /// if not `0 <= w`
    pub fn add_a_minus_x(&mut self, a: i64, mut w: i64) {
        assert!(0 <= w);
        if w == 0 { return; }
        let w0 = w;
        while 0 < w {
            let Some((&rq, &rw)) = self.r.first() else { break; };
            let r0 = rq+self.add_r;
            if a <= r0 { break; }
            let take = w.min(rw);
            self.min_f += (a-r0)*take;
            w -= take;
            if take == rw { self.r.remove_nth(0); } else { *self.r.nth_mut(0).unwrap().1 -= take; }
            self.push_l(r0, take);
        }
        self.push_r(a, w0-w);
        self.push_l(a, w);
    }

    /// $f(x) \leftarrow f(x) + w \cdot \max(x - a, 0)$。amortized $O(\sqrt{N})$
    ///
    /// # Panics
    ///
    /// if not `0 <= w`
    pub fn add_x_minus_a(&mut self, a: i64, mut w: i64) {
        assert!(0 <= w);
        if w == 0 { return; }
        let w0 = w;
        while 0 < w {
            let Some((&lp, &lw)) = self.l.last() else { break; };
            let l0 = lp+self.add_l;
            if l0 <= a { break; }
            let take = w.min(lw);
            self.min_f += (l0-a)*take;
            w -= take;
            let last = self.l.len()-1;
            if take == lw { self.l.remove_nth(last); } else { *self.l.nth_mut(last).unwrap().1 -= take; }
            self.push_r(l0, take);
        }
        self.push_l(a, w0-w);
        self.push_r(a, w);
    }

    /// $f(x) \leftarrow f(x) + w \cdot |x - a|$。amortized $O(\sqrt{N})$
    ///
    /// # Panics
    ///
    /// if not `0 <= w`
    pub fn add_abs(&mut self, a: i64, w: i64) {
        self.add_a_minus_x(a, w);
        self.add_x_minus_a(a, w);
    }

    /// 累積最小値（右側を平坦化）: $f(x) \leftarrow \min_{y \le x} f(y)$。$O(1)$
    pub fn clear_right(&mut self) { self.r = BucketMap::new(); self.add_r = 0; }

    /// 右からの累積最小値（左側を平坦化）: $f(x) \leftarrow \min_{x \le y} f(y)$。$O(1)$
    pub fn clear_left(&mut self) { self.l = BucketMap::new(); self.add_l = 0; }

    /// 平行移動: $f(x) \leftarrow f(x - a)$。$O(1)$
    pub fn shift(&mut self, a: i64) { self.add_l += a; self.add_r += a; }

    /// スライド最小値: $f(x) \leftarrow \min_{x-b \le y \le x-a} f(y)$。$O(1)$
    ///
    /// # Panics
    ///
    /// if not `a <= b`
    pub fn shift_min(&mut self, a: i64, b: i64) {
        assert!(a <= b);
        self.add_l += a;
        self.add_r += b;
    }

    /// 点 `x` での関数値 $f(x)$ を返す。$O(N)$
    pub fn eval(&self, x: i64) -> i64 {
        let mut res = self.min_f;
        for (&p, &w) in self.l.iter() { res += (p+self.add_l-x).max(0)*w; }
        for (&q, &w) in self.r.iter() { res += (x-(q+self.add_r)).max(0)*w; }
        res
    }

    /// 関数の和: $f(x) \leftarrow f(x) + g(x)$（マージテク）。
    pub fn merge(&mut self, mut other: Self) {
        if self.l.len()+self.r.len() < other.l.len()+other.r.len() { std::mem::swap(self, &mut other); }
        self.min_f += other.min_f;
        for (p, w) in other.l { self.add_a_minus_x(p+other.add_l, w); }
        for (q, w) in other.r { self.add_x_minus_a(q+other.add_r, w); }
    }
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_weighted_basic() {
        let mut st = SlopeTrick::new();
        assert_eq!(st.min(), 0);
        assert_eq!(st.argmin_range(), (None, None));

        st.add_abs(10, 3);
        st.add_abs(20, 5);
        assert_eq!(st.min(), 30);
        assert_eq!(st.argmin_range(), (Some(20), Some(20)));
        assert_eq!(st.eval(10), 50);
        assert_eq!(st.eval(20), 30);
        assert_eq!(st.eval(25), 70);

        st.shift_min(-2, 3);
        assert_eq!(st.argmin_range(), (Some(18), Some(23)));
        assert_eq!(st.eval(18), 30);
        assert_eq!(st.eval(23), 30);
        assert_eq!(st.eval(17), 32);
        assert_eq!(st.eval(24), 38);

        // 大きな重みでも 1 回で処理できる
        let mut big = SlopeTrick::new();
        big.add_x_minus_a(0, 1_000_000_000);
        big.add_a_minus_x(10, 1_000_000_000);
        assert_eq!(big.min(), 10_000_000_000);
        assert_eq!(big.argmin_range(), (Some(0), Some(10)));
    }

    #[test]
    fn test_random_against_naive() {
        let mut state: u64 = 0x517c_c1b7_2722_0a95;
        let mut next = || {
            state ^= state<<13;
            state ^= state>>7;
            state ^= state<<17;
            state
        };

        const LO: i64 = -120;
        const HI: i64 = 120;
        const W: usize = (HI-LO+1) as usize;
        let idx = |x: i64| (x-LO) as usize;

        for _ in 0..40 {
            let mut st = SlopeTrick::new();
            let mut f = vec![0i64; W];

            for _ in 0..40 {
                let w = (next()%6) as i64;
                match next()%8 {
                    0 => {
                        let a = (next()%21) as i64 - 10;
                        st.add_all(a);
                        for v in &mut f { *v += a; }
                    }
                    1 => {
                        let a = (next()%41) as i64 - 20;
                        st.add_a_minus_x(a, w);
                        for x in LO..=HI { f[idx(x)] += (a-x).max(0)*w; }
                    }
                    2 => {
                        let a = (next()%41) as i64 - 20;
                        st.add_x_minus_a(a, w);
                        for x in LO..=HI { f[idx(x)] += (x-a).max(0)*w; }
                    }
                    3 => {
                        let a = (next()%41) as i64 - 20;
                        st.add_abs(a, w);
                        for x in LO..=HI { f[idx(x)] += (x-a).abs()*w; }
                    }
                    4 => {
                        st.clear_right();
                        for i in 1..W { f[i] = f[i].min(f[i-1]); }
                    }
                    5 => {
                        st.clear_left();
                        for i in (0..W-1).rev() { f[i] = f[i].min(f[i+1]); }
                    }
                    6 => {
                        let a = (next()%5) as i64 - 2;
                        let b = a + (next()%5) as i64;
                        st.shift_min(a, b);
                        let mut nf = vec![i64::MAX; W];
                        for x in LO..=HI {
                            let yl = (x-b).clamp(LO, HI);
                            let yr = (x-a).clamp(LO, HI);
                            for y in yl..=yr { nf[idx(x)] = nf[idx(x)].min(f[idx(y)]); }
                        }
                        f = nf;
                    }
                    _ => {
                        let mut other = SlopeTrick::new();
                        let mut g = vec![0i64; W];
                        for _ in 0..5 {
                            let a = (next()%41) as i64 - 20;
                            let ww = (next()%5) as i64;
                            other.add_abs(a, ww);
                            for x in LO..=HI { g[idx(x)] += (x-a).abs()*ww; }
                        }
                        st.merge(other);
                        for i in 0..W { f[i] += g[i]; }
                    }
                }
                for x in -30..=30 { assert_eq!(st.eval(x), f[idx(x)]); }
                assert_eq!(st.min(), *f.iter().min().unwrap());
            }
        }
    }
}
