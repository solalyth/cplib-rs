use std::num::Wrapping as W;

#[derive(Clone, Copy)]
pub struct Mont {
    pub p: u64,
    q: W<u64>,
    rr: u128,
}

impl Mont {
    /// Constraint: `p` is odd and `1 < p < 2^60`
    pub fn build(p: u64) -> Self {
        assert!(p%2 == 1 && p < 1<<60);
        let mut q = -W(p);
        for _ in 0..5 { q *= W(2)+W(p)*q; }
        Self { p, q: q, rr: (-W(p as u128) % W(p as _)).0 }
    }
    
    /// `xR^(-1) mod p` を返す。
    /// Constraint: `x < P * 2^64`
    pub fn f(&self, x: u128) -> u64 { self.red(self.lzf(x)) }
    pub fn lzf(&self, mut x: u128) -> u64 {
        debug_assert!(x < (self.p as u128) << 64);
        x += (self.q * W(x as _)).0 as u128 * self.p as u128;
        (x >> 64) as _
    }
    

    /// montgomery 表現に変換する。すなわち `xR mod p` を返す。
    pub fn new(&self, x: u64) -> u64 { self.f(x as u128 * self.rr) }
    
    pub fn red(&self, x: u64) -> u64 { if x < self.p {x} else {x-self.p} }

    pub fn mul(&self, x: u64, y: u64) -> u64 { self.f(x as u128 * y as u128) }
    pub fn lzmul(&self, x: u64, y: u64) -> u64 { self.lzf(x as u128 * y as u128) }

    pub fn pow(&self, mut x: u64, mut n: u64) -> u64 {
        let mut y = self.new(1);
        while n != 0 {
            if n%2 == 1 { y = self.lzmul(y, x); }
            x = self.lzmul(x, x);
            n >>= 1;
        }
        self.red(y)
    }
}
