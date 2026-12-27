//! # Memo
//! 
//! - ピックの定理 ... 2*面積 = 2*内部の格子点 + 境界の格子点 - 2

use std::ops::{Add, Mul, Neg, Sub};
use std::fmt;
use crate::gcd;

/// 二乗オーダーが計算可能な整数型
pub type Int = i64;

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Point { pub x: Int, pub y: Int }

impl Point {
    pub const fn new(x: Int, y: Int) -> Self { Self { x, y } }
    
    pub fn orig(self) -> bool { self == Point::new(0, 0) }
    /// 反時計回りに `[+, -, -, +]` の符号。
    pub fn dot(self, p: Self) -> Int { self.x*p.x + self.y*p.y }
    /// 反時計回りに `[+, +, -, -]` の符号。
    pub fn cross(self, p: Self) -> Int { self.x*p.y - self.y*p.x }
    pub fn abs2(self) -> Int { self.x.pow(2) + self.y.pow(2) }
    pub fn abs(self) -> f64 { ((self.x as f64).powi(2) + (self.y as f64).powi(2)).sqrt() }
    pub fn rot90(mut self, mut n: i64) -> Self {
        n = n.rem_euclid(4);
        if n%2 == 1 { self = Point::new(-self.y, self.x); }
        if n/2 == 1 { self = Point::new(-self.x, -self.y); }
        self
    }
    // pub fn matrix(self, arr: [[Int; 2]; 2]) -> Self {
    //     Point::new(self.x * arr[0][0] + self.y * arr[0][1], self.x * arr[1][0] + self.y * arr[1][1])
    // }
    
    /// 始線 `OS` としたときの `cmp arg(P) arg(Q)` を返す
    pub fn arg(self, p: Self, q: Self) -> std::cmp::Ordering {
        assert!(!self.orig() && !p.orig() && !q.orig());
        let (mut cp, mut cq) = (self.cross(p).signum(), self.cross(q).signum());
        if cp == 0 && self.dot(p) > 0 { cp = 2; }
        if cq == 0 && self.dot(q) > 0 { cq = 2; }
        cq.cmp(&cp).then(q.cross(p).cmp(&0))
    }
    
    /// `[0, 2π)` の偏角ソート。長さは区別しない。
    /// 
    /// # Panics
    /// 
    /// - if `p == (0, 0)` or `q == (0, 0)`
    /// 
    /// # References
    /// 
    /// - https://ngtkana.hatenablog.com/entry/2021/11/13/202103
    pub fn argcmp0(p: &Self, q: &Self) -> std::cmp::Ordering {
        assert!(!p.orig() && !q.orig());
        ((p.y, p.x) < (0, 0)).cmp(&((q.y, q.x) < (0, 0))).then(0.cmp(&p.cross(*q)))
    }
    
    /// `PQ` に対する `PR` の向き。時計, 直線上, 反時計の順番に `(-1, 0, 1)` を返す。
    pub fn ccw(self: Self, q: Self, r: Self) -> Int {
        assert!(self != q);
        (q-self).cross(r-self).signum()
    }
}

impl Add for Point { type Output = Self; fn add(self, r: Self) -> Self::Output { Point::new(self.x+r.x, self.y+r.y) } }
impl Sub for Point { type Output = Self; fn sub(self, r: Self) -> Self::Output { Point::new(self.x-r.x, self.y-r.y) } }
impl Neg for Point { type Output = Self; fn neg(self) -> Self::Output { Point::new(-self.x, -self.y) } }
impl<T: Into<Int>> Mul<T> for Point { type Output = Self; fn mul(self, r: T) -> Self::Output { let r = r.into(); Point::new(self.x*r, self.y*r) } }
impl fmt::Debug for Point { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "({}, {})", self.x, self.y) } }

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub struct Line { pub a: Int, pub b: Int, pub c: Int }

impl Line {
    pub fn new(a: Int, b: Int, c: Int) -> Self { Line { a, b, c } }
    /// `p -> q` を通る直線。進行方向の左側で `eval(r) > 0`（`p.ccw(q, r)` と同符号）。
    pub fn from_point(p: Point, q: Point) -> Self {
        Line { a: p.y-q.y, b: q.x-p.x, c: p.x*q.y - p.y*q.x }
    }
    pub fn eval(self, p: Point) -> Int { self.a*p.x + self.b*p.y + self.c }
    pub fn normalize(self) -> Self {
        let g = gcd!(self.a.abs(), self.b.abs(), self.c.abs());
        if g == 0 { return self; }
        let (a, b, c) = (self.a/g, self.b/g, self.c/g);
        if (a, b, c) < (0, 0, 0) { Line::new(-a, -b, -c) } else { Line::new(a, b, c) }
    }
    
    pub fn is_parallel(self, l: Line) -> bool { self.a*l.b == self.b*l.a }
    /// 2 直線の交点 `(p, d)`（実際の座標は `p / d`, `0 < d`）を返す。
    ///
    /// 中間値・戻り値の分子は座標の大きさ `X` に対して最大 `O(X^3)`（`4 * X^3` 程度）になるため、`Int = i64` では `|x|, |y| <= 1e6` 程度を前提とする。
    pub fn cross_point(self, l: Line) -> Option<(Point, Int)> {
        if self.is_parallel(l) { return None; }
        let mut d = self.a*l.b - self.b*l.a;
        let mut p = Point::new(self.b*l.c - self.c*l.b, self.c*l.a - self.a*l.c);
        if d < 0 { d *= -1; p = p * -1; }
        Some((p, d))
    }
}


#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub struct Segment(pub Point, pub Point);

impl Segment {
    pub fn into_line(self) -> Line { Line::from_point(self.0, self.1) }
    pub fn dir(self) -> Point { self.1 - self.0 }
    
    pub fn is_intersect(self, s: Segment) -> bool {
        let bbox = self.0.x.min(self.1.x) <= s.0.x.max(s.1.x)
            && s.0.x.min(s.1.x) <= self.0.x.max(self.1.x)
            && self.0.y.min(self.1.y) <= s.0.y.max(s.1.y)
            && s.0.y.min(s.1.y) <= self.0.y.max(self.1.y);
        if !bbox { return false; }
        let ccw = |a: Point, b: Point, c: Point| (b - a).cross(c - a).signum();
        let f = ccw(self.0, self.1, s.0) * ccw(self.0, self.1, s.1) <= 0;
        let g = ccw(s.0, s.1, self.0) * ccw(s.0, s.1, self.1) <= 0;
        f && g
    }
    
    pub fn is_parallel(self, s: Segment) -> bool {
        self.dir().cross(s.dir()) == 0
    }

    pub fn contains(self, p: Point) -> bool {
        (self.1 - self.0).cross(p - self.0) == 0 && (self.0 - p).dot(self.1 - p) <= 0
    }
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_segment_intersect_collinear_and_degenerate() {
        let s1 = Segment(Point::new(0, 0), Point::new(1, 0));
        let s2 = Segment(Point::new(2, 0), Point::new(3, 0));
        assert!(!s1.is_intersect(s2));

        let s3 = Segment(Point::new(1, 0), Point::new(3, 0));
        assert!(s1.is_intersect(s3));

        let p_on = Segment(Point::new(1, 0), Point::new(1, 0));
        assert!(p_on.is_intersect(s1));
        assert!(!p_on.is_intersect(s2));
    }

    #[test]
    fn test_line_cross_point() {
        let l1 = Line::from_point(Point::new(0, 0), Point::new(100_000, 1));
        let l2 = Line::from_point(Point::new(100_000, 0), Point::new(0, 100_000));
        let (p, d) = l1.cross_point(l2).unwrap();
        assert!(0 < d);
        assert_eq!(l1.a as i128 * p.x as i128 + l1.b as i128 * p.y as i128 + l1.c as i128 * d as i128, 0);
        assert_eq!(l2.a as i128 * p.x as i128 + l2.b as i128 * p.y as i128 + l2.c as i128 * d as i128, 0);
    }

    #[test]
    fn test_line_sign_normalize_and_segment_contains() {
        let p = Point::new(0, 0);
        let q = Point::new(2, 0);
        let l = Line::from_point(p, q);
        assert_eq!(l.eval(Point::new(1, 3)).signum(), p.ccw(q, Point::new(1, 3)));
        assert_eq!(l.eval(Point::new(1, -3)).signum(), p.ccw(q, Point::new(1, -3)));
        assert_eq!(l.normalize(), Line::from_point(q, p).normalize());

        let s = Segment(p, q);
        assert!(s.contains(Point::new(0, 0)));
        assert!(s.contains(Point::new(1, 0)));
        assert!(!s.contains(Point::new(3, 0)));
        assert!(!s.contains(Point::new(1, 1)));
        assert!(Segment(p, p).contains(p));
        assert!(!Segment(p, p).contains(q));
    }
}
