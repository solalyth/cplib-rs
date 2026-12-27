use std::ops::Deref;
use crate::gcd;

pub use crate::cplib::geo_int::base::*;

/// 単純多角形（基本は反時計回り前提）。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Polygon(pub Vec<Point>);

impl Deref for Polygon {
    type Target = [Point];
    fn deref(&self) -> &[Point] { &self.0 }
}

impl Polygon {
    /// 符号付き面積の 2 倍（反時計回りで正、時計回りで負）。
    pub fn area2(&self) -> Int {
        let n = self.0.len();
        if n < 3 { return 0; }
        (0..n).map(|i| self.0[i].cross(self.0[(i + 1) % n])).sum()
    }

    /// 反時計回りの凸多角形か判定する（共線辺を許容）。
    pub fn is_convex(&self) -> bool {
        let n = self.0.len();
        if n < 3 { return true; }
        (0..n).all(|i| (self.0[(i + 1) % n] - self.0[i]).cross(self.0[(i + 2) % n] - self.0[(i + 1) % n]) >= 0)
    }

    /// 点の包含判定を `O(N)` で行う。外: `-1`, 境界上: `0`, 内部: `1`。
    pub fn contains(&self, p: Point) -> Int {
        let n = self.0.len();
        let mut inside = false;
        for i in 0..n {
            let mut a = self.0[i] - p;
            let mut b = self.0[(i + 1) % n] - p;
            if a.cross(b) == 0 && a.dot(b) <= 0 { return 0; }
            if a.y > b.y { std::mem::swap(&mut a, &mut b); }
            if a.y <= 0 && 0 < b.y && a.cross(b) > 0 { inside = !inside; }
        }
        if inside { 1 } else { -1 }
    }

    /// 境界上の格子点数を返す。
    pub fn boundary_points(&self) -> Int {
        let n = self.0.len();
        if n <= 1 { return n as Int; }
        if n == 2 {
            let d = self.0[1] - self.0[0];
            return gcd!(d.x.abs(), d.y.abs()) + 1;
        }
        (0..n).map(|i| {
            let d = self.0[(i + 1) % n] - self.0[i];
            gcd!(d.x.abs(), d.y.abs())
        }).sum()
    }

    /// 内部（境界を除く）の格子点数をピックの定理で返す。
    pub fn interior_points(&self) -> Int {
        if self.0.len() < 3 { return 0; }
        (self.area2().abs() - self.boundary_points() + 2) / 2
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_polygon_non_convex_and_pick() {
        // L-shaped non-convex polygon
        let poly = Polygon(vec![
            Point::new(0, 0),
            Point::new(4, 0),
            Point::new(4, 2),
            Point::new(2, 2),
            Point::new(2, 4),
            Point::new(0, 4),
        ]);
        assert_eq!(poly.area2(), 24);
        assert!(!poly.is_convex());

        let (mut inside, mut boundary) = (0, 0);
        for x in -1..=5 {
            for y in -1..=5 {
                match poly.contains(Point::new(x, y)) {
                    1 => inside += 1,
                    0 => boundary += 1,
                    _ => {}
                }
            }
        }
        assert_eq!(poly.boundary_points(), boundary);
        assert_eq!(poly.interior_points(), inside);
    }
}
