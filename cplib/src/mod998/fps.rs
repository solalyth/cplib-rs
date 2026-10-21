use crate::mod998::mont::Fp;

pub fn fft(f: &mut [Fp], log: u32) {
    let n = 1<<log;
    assert_eq!(f.len(), n);
    for d in (0..log).rev() {
        let h = 1<<d;
        let r = Fp::raw(3).pow(Fp::P-1 >> d+1);
        for f in f.chunks_exact_mut(2*h) {
            let mut w = Fp::raw(1);
            for i in 0..h {
                let (u, v) = (f[i], f[i+h]);
                (f[i], f[i+h]) = (u+v, (u-v)*w);
                w *= r;
            }
        }
    }
}

pub fn ifft(f: &mut [Fp], log: u32) {
    let n = 1<<log;
    assert_eq!(f.len(), n);
    for d in 0..log {
        let h = 1<<d;
        let r = Fp::raw(3).pow((Fp::P - 1) - (Fp::P-1 >> d+1));
        for f in f.chunks_exact_mut(2*h) {
            let mut w = Fp::raw(1);
            for i in 0..h {
                let (u, v) = (f[i], f[i+h]*w);
                (f[i], f[i+h]) = (u+v, u-v);
                w *= r;
            }
        }
    }
    let inv_n = Fp::raw(n).inv();
    for x in f.iter_mut() { *x *= inv_n; }
}

pub trait FPS {
    fn mul(&self, rhs: &Self) -> Vec<Fp>;
    // fn inv(&self, n: usize) -> Vec<Fp>;
    // fn log(&self, n: usize) -> Vec<Fp>;
    // fn exp(&self, n: usize) -> Vec<Fp>;
}

impl<T: AsRef<[Fp]>> FPS for T {
    fn mul(&self, rhs: &Self) -> Vec<Fp> {
        let (mut f, mut g) = (self.as_ref().to_vec(), rhs.as_ref().to_vec());
        let n = f.len()+g.len()-1;
        let log = (n-1).max(1).ilog2()+1;
        f.resize(1<<log, Fp::raw(0));
        g.resize(1<<log, Fp::raw(0));
        fft(&mut f, log); fft(&mut g, log);
        for i in 0..1<<log { f[i] *= g[i]; }
        ifft(&mut f, log);
        f.truncate(n);
        f
    }
    // fn inv(&self, n: usize) -> Vec<Fp> { inv(self.as_ref(), n) }
    // fn log(&self, n: usize) -> Vec<Fp> { log(self.as_ref(), n) }
    // fn exp(&self, n: usize) -> Vec<Fp> { exp(self.as_ref(), n) }
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_mul() {
        let a = [1, 2, 3, 4];
        let b = [5, 6, 7, 8, 9];
        let c = [5, 16, 34, 60, 70, 70, 59, 36];
        let a = a.iter().map(|&x| Fp::raw(x)).collect::<Vec<_>>();
        let b = b.iter().map(|&x| Fp::raw(x)).collect::<Vec<_>>();
        let c = c.iter().map(|&x| Fp::raw(x)).collect::<Vec<_>>();
        assert_eq!(a.mul(&b), c);
    }
}
