//! # Memo
//! 
//! - ピックの定理 ... 2*三角形の面積 = 2*内部の格子点 + 境界の格子点 - 1

use std::ops::{Add, Mul, Sub};
use std::fmt;

/// 二乗オーダーが計算可能な整数型
type Int = i64;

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
impl<T: Into<Int>> Mul<T> for Point { type Output = Self; fn mul(self, r: T) -> Self::Output { let r = r.into(); Point::new(self.x*r, self.y*r) } }
impl fmt::Debug for Point { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "({}, {})", self.x, self.y) } }

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub struct Line { pub a: Int, pub b: Int, pub c: Int }

impl Line {
    pub fn new(a: Int, b: Int, c: Int) -> Self { Line { a, b, c } }
    pub fn from_point(p: Point, q: Point) -> Self {
        Line { a: q.y-p.y, b: p.x-q.x, c: p.y*q.x - p.x*q.y }
    }
    
    pub fn is_parallel(self, l: Line) -> bool { self.a*l.b == self.b*l.a }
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
        let f = Point::ccw(self.0, self.1, s.0) * Point::ccw(self.0, self.1, s.1) <= 0;
        let g = Point::ccw(s.0, s.1, self.0) * Point::ccw(s.0, s.1, self.1) <= 0;
        f && g
    }
    
    pub fn is_parallel(self, s: Segment) -> bool {
        self.dir().cross(s.dir()) == 0
    }
}
