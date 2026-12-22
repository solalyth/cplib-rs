// f64::EPSIRON/2 = 2^{-53} = 1e-16
const EPS: f64 = 1e-6;

#[derive(Clone, Copy)]
pub struct Quad {
    pub a: f64,
    pub b: f64,
    pub c: f64
}

impl Quad {
    pub fn new(a: f64, b: f64, c: f64) -> Self {
        Self { a, b, c }
    }
    
    /// - `2Mx^2 * 1e-16` 程度の絶対誤差を持つ。
    pub fn calc(self, x: f64) -> f64 { self.a.mul_add(x, self.b).mul_add(x, self.c) }
    pub fn vertex(self) -> f64 { -self.b/2.0/self.a }
    
    pub fn solve(mut self) -> Vec<f64> {
        let Self { mut a, mut b, mut c } = self;
        if a == 0.0 { return vec![-c/b]; }
        if a < 0.0 { (a, b, c) = (-a, -b, -c); self = Self { a, b, c }; }
        let mut d = b*b - 4.0*a*c;
        
        let mut res = vec![];
        if -EPS < d {
            d = d.max(0.0).sqrt();
            let x0 = (-b - b.signum()*d) / (2.0*a);
            let x1 = c / (a*x0);
            res = vec![x0, x1];
            if x1 < x0 { res.swap(0, 1); }
        }
        res
    }
}
