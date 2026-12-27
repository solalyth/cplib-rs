use std::cmp::Ordering;
use std::ops::Deref;

pub use crate::cplib::geo_int::base::*;

pub fn upper_hull(mut ps: Vec<Point>) -> Vec<Point> {
    ps.sort_unstable();
    let mut k = 0;
    for i in 0..ps.len() {
        if 1 <= k && ps[k-1].x == ps[i].x { k -= 1; }
        while 2 <= k && 0 <= ps[k-2].ccw(ps[k-1], ps[i]) { k -= 1; }
        ps[k] = ps[i];
        k += 1;
    }
    ps.truncate(k);
    ps
}

pub fn lower_hull(mut ps: Vec<Point>) -> Vec<Point> {
    ps.sort_unstable();
    let mut k = 0;
    for i in 0..ps.len() {
        if 1 <= k && ps[k-1].x == ps[i].x { continue; }
        while 2 <= k && ps[k-2].ccw(ps[k-1], ps[i]) <= 0 { k -= 1; }
        ps[k] = ps[i];
        k += 1;
    }
    ps.truncate(k);
    ps
}

/// 厳密凸包（辺上の共線点を除く）を `(x, y)` 最小点スタートの反時計回りで返す。
pub fn circular_hull(mut ps: Vec<Point>) -> Vec<Point> {
    ps.sort_unstable();
    let mut lh = lower_hull(ps.clone());
    let uh = upper_hull(ps);
    if lh.last() == uh.last() { lh.pop(); }
    lh.extend(uh.into_iter().rev());
    if lh.len() >= 2 && lh.first() == lh.last() { lh.pop(); }
    lh
}

/// `(-90°, 270°]` の偏角順比較（`(x, y)` 最小点スタートの CCW 凸多角形の辺順に一致）。
fn edge_cmp(l: Point, r: Point) -> Ordering {
    ((r.x, r.y) > (0, 0)).cmp(&((l.x, l.y) > (0, 0))).then(0.cmp(&l.cross(r)))
}

/// 厳密凸多角形（反時計回り・共線辺/重複点なし・先頭は `(x, y)` 最小点、`0..=2` 点の退化ケースも許容）。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ConvexPolygon(Vec<Point>);

impl Deref for ConvexPolygon {
    type Target = [Point];
    fn deref(&self) -> &[Point] { &self.0 }
}

impl ConvexPolygon {
    pub fn into_vec(self) -> Vec<Point> { self.0 }

    /// 任意の点集合から厳密凸包を構築する。
    pub fn from_points(ps: Vec<Point>) -> Self {
        Self(circular_hull(ps))
    }

    /// 既に厳密凸・反時計回りの点列を検証し、`(x, y)` 最小点が先頭になるよう回転して構築する。
    pub fn from_ccw(mut ps: Vec<Point>) -> Self {
        let n = ps.len();
        if n >= 2 {
            let min_i = (0..n).min_by_key(|&i| ps[i]).unwrap();
            ps.rotate_left(min_i);
            if n == 2 {
                assert!(ps[0] != ps[1]);
            } else {
                let e = |i: usize| ps[(i + 1) % n] - ps[i];
                for i in 0..n {
                    assert!(e(i).cross(e((i + 1) % n)) > 0);
                }
                for i in 0..n - 1 {
                    assert!(edge_cmp(e(i), e(i + 1)).is_lt());
                }
            }
        }
        Self(ps)
    }

    /// 2 つの凸多角形のミンコフスキー和を `O(N + M)` で計算する（平行辺はマージする）。
    pub fn minkowski_sum(&self, other: &Self) -> Self {
        let (n, m) = (self.0.len(), other.0.len());
        if n == 0 || m == 0 { return Self(vec![]); }
        if n == 1 { return Self(other.0.iter().map(|&p| p + self.0[0]).collect()); }
        if m == 1 { return Self(self.0.iter().map(|&p| p + other.0[0]).collect()); }

        let ea = |i: usize| self.0[(i + 1) % n] - self.0[i];
        let eb = |j: usize| other.0[(j + 1) % m] - other.0[j];
        let (mut i, mut j) = (0, 0);
        let mut cur = self.0[0] + other.0[0];
        let mut res = Vec::with_capacity(n + m);
        while i < n || j < m {
            res.push(cur);
            let ord = if i == n {
                Ordering::Greater
            } else if j == m {
                Ordering::Less
            } else {
                edge_cmp(ea(i), eb(j))
            };
            if ord != Ordering::Greater { cur = cur + ea(i); i += 1; }
            if ord != Ordering::Less { cur = cur + eb(j); j += 1; }
        }
        Self(res)
    }

    /// 点の包含判定を `O(log N)` で行う。外: `-1`, 境界上: `0`, 内部: `1`。
    pub fn contains(&self, p: Point) -> Int {
        let n = self.0.len();
        if n == 0 { return -1; }
        if n == 1 { return if self.0[0] == p { 0 } else { -1 }; }
        if n == 2 { return if Segment(self.0[0], self.0[1]).contains(p) { 0 } else { -1 }; }

        let o = self.0[0];
        let c1 = o.ccw(self.0[1], p);
        let c2 = o.ccw(self.0[n - 1], p);
        if c1 < 0 || c2 > 0 { return -1; }
        if c1 == 0 { return if Segment(o, self.0[1]).contains(p) { 0 } else { -1 }; }
        if c2 == 0 { return if Segment(o, self.0[n - 1]).contains(p) { 0 } else { -1 }; }

        let (mut l, mut r) = (1, n - 1);
        while r - l > 1 {
            let m = (l + r) / 2;
            if o.ccw(self.0[m], p) >= 0 { l = m; } else { r = m; }
        }
        self.0[l].ccw(self.0[l + 1], p)
    }

    /// キャリパー法で最遠点対のインデックス `(i, j)` を `O(N)` で返す。`len >= 2` を要求する。
    pub fn farthest_pair(&self) -> (usize, usize) {
        let n = self.0.len();
        assert!(n >= 2);
        if n == 2 { return (0, 1); }

        let (mut best_d, mut best) = (-1, (0, 1));
        let mut upd = |i: usize, j: usize| {
            let d = (self.0[i] - self.0[j]).abs2();
            if d > best_d { best_d = d; best = (i, j); }
        };
        let mut j = 1;
        for i in 0..n {
            let ni = (i + 1) % n;
            let edge = self.0[ni] - self.0[i];
            upd(i, j);
            while edge.cross(self.0[(j + 1) % n] - self.0[j]) > 0 {
                j = (j + 1) % n;
                upd(i, j);
            }
            upd(ni, j);
        }
        best
    }

    /// 厳密に外部にある点 `p` から凸多角形への `(右接点, 左接点)` のインデックスを `O(log N)` で返す。
    ///
    /// 全頂点 `v` に対して `p.ccw(self[r], v) >= 0` かつ `p.ccw(self[l], v) <= 0` を満たす（共線時は `p` に近い頂点を優先）。
    pub fn tangents(&self, p: Point) -> (usize, usize) {
        let n = self.0.len();
        assert!(n >= 1 && self.contains(p) < 0);
        if n == 1 { return (0, 0); }
        if n == 2 {
            return match p.ccw(self.0[0], self.0[1]) {
                1 => (0, 1),
                -1 => (1, 0),
                _ => if (self.0[0] - p).abs2() < (self.0[1] - p).abs2() { (0, 0) } else { (1, 1) },
            };
        }

        let extremum = |sign: Int| -> usize {
            let gt = |a: usize, b: usize| {
                let c = p.ccw(self.0[b], self.0[a]) * sign;
                c > 0 || (c == 0 && (self.0[a] - p).abs2() < (self.0[b] - p).abs2())
            };
            if gt(0, 1) && gt(0, n - 1) { return 0; }
            let (mut l, mut r) = (1, n);
            let up0 = gt(1, 0);
            while l < r {
                let m = (l + r) / 2;
                let dm = gt((m + 1) % n, m);
                if if up0 { dm && gt(m, 0) } else { dm || gt(0, m) } { l = m + 1; } else { r = m; }
            }
            l
        };
        (extremum(-1), extremum(1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cplib::geo_int::polygon::Polygon;
    use rand::{Rng, SeedableRng, rngs::StdRng};

    #[test]
    fn test_convex_polygon_degenerate_and_minkowski() {
        let empty = ConvexPolygon::from_points(vec![]);
        let single = ConvexPolygon::from_points(vec![Point::new(2, 3), Point::new(2, 3)]);
        let seg1 = ConvexPolygon::from_points(vec![Point::new(0, 0), Point::new(2, 0), Point::new(1, 0)]);
        let seg2 = ConvexPolygon::from_points(vec![Point::new(0, 0), Point::new(3, 0)]);
        let seg3 = ConvexPolygon::from_points(vec![Point::new(0, 0), Point::new(0, 4)]);

        assert!(empty.minkowski_sum(&seg1).is_empty());
        assert_eq!(&*single.minkowski_sum(&seg1), &[Point::new(2, 3), Point::new(4, 3)]);
        assert_eq!(&*seg1.minkowski_sum(&seg2), &[Point::new(0, 0), Point::new(5, 0)]);
        assert_eq!(
            &*seg1.minkowski_sum(&seg3),
            &[Point::new(0, 0), Point::new(2, 0), Point::new(2, 4), Point::new(0, 4)]
        );
    }

    #[test]
    fn test_random_convex_operations() {
        let mut rng = StdRng::seed_from_u64(42);
        for _ in 0..100 {
            let n = rng.random_range(1..20);
            let m = rng.random_range(1..20);
            let pa: Vec<_> = (0..n).map(|_| Point::new(rng.random_range(-10..=10), rng.random_range(-10..=10))).collect();
            let pb: Vec<_> = (0..m).map(|_| Point::new(rng.random_range(-10..=10), rng.random_range(-10..=10))).collect();
            let a = ConvexPolygon::from_points(pa.clone());
            let b = ConvexPolygon::from_points(pb.clone());

            // from_ccw roundtrip with arbitrary rotation
            if !a.is_empty() {
                let mut rot = a.to_vec();
                let k = rng.random_range(0..rot.len());
                rot.rotate_left(k);
                assert_eq!(ConvexPolygon::from_ccw(rot), a);
            }

            // minkowski_sum vs brute force convex hull of pairwise sums
            let mut sums = Vec::with_capacity(pa.len() * pb.len());
            for &x in &pa { for &y in &pb { sums.push(x + y); } }
            assert_eq!(a.minkowski_sum(&b), ConvexPolygon::from_points(sums));

            // contains O(log N) vs Polygon::contains O(N)
            let poly = Polygon(a.to_vec());
            for _ in 0..30 {
                let q = Point::new(rng.random_range(-12..=12), rng.random_range(-12..=12));
                assert_eq!(a.contains(q), poly.contains(q));
                if a.contains(q) < 0 {
                    let (r, l) = a.tangents(q);
                    for &v in a.iter() {
                        assert!(q.ccw(a[r], v) >= 0);
                        assert!(q.ccw(a[l], v) <= 0);
                    }
                }
            }

            // farthest_pair vs O(N^2)
            if a.len() >= 2 {
                let (i, j) = a.farthest_pair();
                let got = (a[i] - a[j]).abs2();
                let mut exp = 0;
                for x in 0..a.len() {
                    for y in x + 1..a.len() {
                        exp = exp.max((a[x] - a[y]).abs2());
                    }
                }
                assert_eq!(got, exp);
            }
        }
    }
}
