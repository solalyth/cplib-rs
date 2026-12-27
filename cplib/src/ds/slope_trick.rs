use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Slope Trick (区分線形凸関数の管理)
///
/// 傾きが整数の区分線形凸関数 $f(x)$ を、最小値 `min_f` と傾き変化点の 2 つのヒープで管理する。
///
/// # 計算量
///
/// - `min`, `argmin_range`, `add_all`, `shift`, `shift_min`, `clear_left`, `clear_right`: $O(1)$
/// - `add_a_minus_x`, `add_x_minus_a`, `add_abs`: $O(\log N)$
/// - `merge`: $O(\min(|A|, |B|) \log(|A| + |B|))$
/// - `eval`: $O(N)$
///
/// # 搭載機能
///
/// - `Clone`, `Debug`, `Default`
#[derive(Clone, Debug, Default)]
pub struct SlopeTrick {
    min_f: i64,
    l: BinaryHeap<i64>,
    r: BinaryHeap<Reverse<i64>>,
    add_l: i64,
    add_r: i64,
}

impl SlopeTrick {
    pub fn new() -> Self { Self::default() }

    fn top_l(&self) -> Option<i64> { self.l.peek().map(|&v| v+self.add_l) }
    fn top_r(&self) -> Option<i64> { self.r.peek().map(|&Reverse(v)| v+self.add_r) }
    fn push_l(&mut self, a: i64) { self.l.push(a-self.add_l); }
    fn push_r(&mut self, a: i64) { self.r.push(Reverse(a-self.add_r)); }
    fn pop_l(&mut self) -> Option<i64> { self.l.pop().map(|v| v+self.add_l) }
    fn pop_r(&mut self) -> Option<i64> { self.r.pop().map(|Reverse(v)| v+self.add_r) }

    /// 最小値 $\min_x f(x)$ を返す。$O(1)$
    pub fn min(&self) -> i64 { self.min_f }

    /// 最小値を取る区間 $[L, R]$ を返す（`None` は $-\infty$ / $+\infty$）。$O(1)$
    pub fn argmin_range(&self) -> (Option<i64>, Option<i64>) { (self.top_l(), self.top_r()) }

    /// 定数加算: $f(x) \leftarrow f(x) + a$。$O(1)$
    pub fn add_all(&mut self, a: i64) { self.min_f += a; }

    /// $f(x) \leftarrow f(x) + \max(a - x, 0)$。$O(\log N)$
    pub fn add_a_minus_x(&mut self, a: i64) {
        if let Some(r0) = self.top_r() && r0 < a {
            self.min_f += a-r0;
            self.push_r(a);
            let x = self.pop_r().unwrap();
            self.push_l(x);
        } else {
            self.push_l(a);
        }
    }

    /// $f(x) \leftarrow f(x) + \max(x - a, 0)$。$O(\log N)$
    pub fn add_x_minus_a(&mut self, a: i64) {
        if let Some(l0) = self.top_l() && a < l0 {
            self.min_f += l0-a;
            self.push_l(a);
            let x = self.pop_l().unwrap();
            self.push_r(x);
        } else {
            self.push_r(a);
        }
    }

    /// $f(x) \leftarrow f(x) + |x - a|$。$O(\log N)$
    pub fn add_abs(&mut self, a: i64) {
        self.add_a_minus_x(a);
        self.add_x_minus_a(a);
    }

    /// 累積最小値（右側を平坦化）: $f(x) \leftarrow \min_{y \le x} f(y)$。$O(1)$
    pub fn clear_right(&mut self) { self.r.clear(); self.add_r = 0; }

    /// 右からの累積最小値（左側を平坦化）: $f(x) \leftarrow \min_{x \le y} f(y)$。$O(1)$
    pub fn clear_left(&mut self) { self.l.clear(); self.add_l = 0; }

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
        for &p in &self.l { res += (p+self.add_l-x).max(0); }
        for &Reverse(q) in &self.r { res += (x-(q+self.add_r)).max(0); }
        res
    }

    /// 関数の和: $f(x) \leftarrow f(x) + g(x)$（マージテク）。
    pub fn merge(&mut self, mut other: Self) {
        if self.l.len()+self.r.len() < other.l.len()+other.r.len() { std::mem::swap(self, &mut other); }
        self.min_f += other.min_f;
        for p in other.l { self.add_a_minus_x(p+other.add_l); }
        for Reverse(q) in other.r { self.add_x_minus_a(q+other.add_r); }
    }
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic() {
        let mut st = SlopeTrick::new();
        assert_eq!(st.min(), 0);
        assert_eq!(st.argmin_range(), (None, None));

        st.add_abs(10);
        st.add_abs(20);
        assert_eq!(st.min(), 10);
        assert_eq!(st.argmin_range(), (Some(10), Some(20)));
        assert_eq!(st.eval(0), 30);
        assert_eq!(st.eval(15), 10);
        assert_eq!(st.eval(25), 20);

        st.shift_min(-2, 3);
        assert_eq!(st.argmin_range(), (Some(8), Some(23)));
        assert_eq!(st.eval(8), 10);
        assert_eq!(st.eval(23), 10);
        assert_eq!(st.eval(7), 12);
        assert_eq!(st.eval(24), 12);

        st.clear_right();
        assert_eq!(st.argmin_range(), (Some(8), None));
        assert_eq!(st.eval(100), 10);
    }

    #[test]
    fn test_random_against_naive() {
        let mut state: u64 = 0x1234_5678_9abc_def0;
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
                match next()%8 {
                    0 => {
                        let a = (next()%21) as i64 - 10;
                        st.add_all(a);
                        for v in &mut f { *v += a; }
                    }
                    1 => {
                        let a = (next()%41) as i64 - 20;
                        st.add_a_minus_x(a);
                        for x in LO..=HI { f[idx(x)] += (a-x).max(0); }
                    }
                    2 => {
                        let a = (next()%41) as i64 - 20;
                        st.add_x_minus_a(a);
                        for x in LO..=HI { f[idx(x)] += (x-a).max(0); }
                    }
                    3 => {
                        let a = (next()%41) as i64 - 20;
                        st.add_abs(a);
                        for x in LO..=HI { f[idx(x)] += (x-a).abs(); }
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
                            other.add_abs(a);
                            for x in LO..=HI { g[idx(x)] += (x-a).abs(); }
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
