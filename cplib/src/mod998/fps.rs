//! 形式的冪級数を扱うライブラリ
//! SIMD や Radix-4 FFT などの高速化をちょっぴり試したけど速くならなかった。

pub use crate::mod998::mont::Fp;

// index 22 is a dummy slot read only on the final chunk of len == 1<<23, after which r is unused
const R: [Fp; 23] = [Fp::raw(911660635), Fp::raw(509520358), Fp::raw(369330050), Fp::raw(332049552), Fp::raw(983190778), Fp::raw(123842337), Fp::raw(238493703), Fp::raw(975955924), Fp::raw(603855026), Fp::raw(856644456), Fp::raw(131300601), Fp::raw(842657263), Fp::raw(730768835), Fp::raw(942482514), Fp::raw(806263778), Fp::raw(151565301), Fp::raw(510815449), Fp::raw(503497456), Fp::raw(743006876), Fp::raw(741047443), Fp::raw(56250497), Fp::raw(867605899), Fp::raw(1)];
const IR: [Fp; 23] = [Fp::raw(86583718), Fp::raw(372528824), Fp::raw(373294451), Fp::raw(645684063), Fp::raw(112220581), Fp::raw(692852209), Fp::raw(155456985), Fp::raw(797128860), Fp::raw(90816748), Fp::raw(860285882), Fp::raw(927414960), Fp::raw(354738543), Fp::raw(109331171), Fp::raw(293255632), Fp::raw(535113200), Fp::raw(308540755), Fp::raw(121186627), Fp::raw(608385704), Fp::raw(438932459), Fp::raw(359477183), Fp::raw(824071951), Fp::raw(103369235), Fp::raw(1)];

pub fn pre(mut f: Vec<Fp>, n: usize) -> Vec<Fp> { f.resize(n, Fp(0)); f }
pub fn id(n: usize) -> Vec<Fp> { pre(vec![Fp::raw(1)], n) }

fn fft(f: &mut [Fp]) {
    assert!(f.len().is_power_of_two() && f.len() <= 1<<23);
    for d in (0..f.len().ilog2()).rev() {
        let h = 1<<d;
        let mut r = Fp::raw(1);
        for (s, ch) in f.chunks_exact_mut(2*h).enumerate() {
            for i in 0..h {
                let (u, v) = (ch[i], ch[i+h]*r);
                (ch[i], ch[i+h]) = (u+v, u-v);
            }
            r *= R[s.trailing_ones() as usize];
        }
    }
}

fn ifft(f: &mut [Fp]) {
    assert!(f.len().is_power_of_two() && f.len() <= 1<<23);
    for d in 0..f.len().ilog2() {
        let h = 1<<d;
        let mut r = Fp::raw(1);
        for (s, ch) in f.chunks_exact_mut(2*h).enumerate() {
            let (lo, hi) = ch.split_at_mut(h);
            for (x, y) in lo.iter_mut().zip(hi.iter_mut()) {
                let (u, v) = (*x, *y);
                (*x, *y) = (u+v, (u-v)*r);
            }
            r *= IR[s.trailing_ones() as usize];
        }
    }
    let inv_n = Fp::raw(f.len() as _).inv();
    for x in f { *x *= inv_n; }
}

// pub fn fft_x2(f: &mut Vec<Fp>) {
//     let l = f.len();
//     let (mut r, z) = (Fp::raw(1), Fp::raw(3).pow((P-1) as usize/2/l));
//     f.resize(l*2, Fp(0));
//     for i in 0..l { f[l+i] = f[i]; }
//     ifft(&mut f[l..]);
//     for i in 0..l { f[l+i] *= r; r *= z; }
//     fft(&mut f[l..]);
// }


/// `f * g` を計算する。長さ `min(|f|+|g|-1, deg)` の多項式を返す。
/// Constraint: `f.len() != 0 && g.len() != 0`
pub fn mul(mut f: Vec<Fp>, g: &[Fp], deg: usize) -> Vec<Fp> {
    assert!(f.len() != 0 && g.len() != 0);
    let d = f.len()+g.len()-1;
    let n = d.next_power_of_two();
    f = pre(f, n+n);
    f[n..n+g.len()].copy_from_slice(g);
    fft(&mut f[..n]); fft(&mut f[n..]);
    for i in 0..n { f[i] = f[i] * f[n+i]; }
    ifft(&mut f[..n]);
    pre(f, d.min(deg).max(1))
}

/// `1/f` を計算する。長さ `deg` の多項式を返す。
/// Constraint: `f[0] != 0` and `deg != 0`
pub fn inv(f: &[Fp], deg: usize) -> Vec<Fp> {
    assert!(f[0] != Fp(0) && deg != 0);
    let mut res = pre(vec![f[0].inv()], deg);
    for d in 1.. {
        let n = 1<<d;
        if deg <= n/2 { break; }
        let (mut p, mut q) = (vec![Fp(0); n], vec![Fp(0); n]);
        for i in 0..n.min(f.len()) { p[i] = f[i]; }
        for i in 0..n/2 { q[i] = res[i]; }
        fft(&mut p); fft(&mut q);
        for i in 0..n { p[i] *= q[i]; }
        ifft(&mut p);
        for i in 0..n/2 { p[i] = Fp(0); }
        fft(&mut p);
        for i in 0..n { p[i] *= q[i]; }
        ifft(&mut p);
        for i in n/2..n.min(deg) { res[i] = -p[i]; }
    }
    res
}

/// 微分を計算する。長さ `|f|` の多項式を返す。
/// Constraint: `f.len() != 0`
pub fn differential(mut f: Vec<Fp>) -> Vec<Fp> {
    assert!(f.len() != 0);
    for i in 1..f.len() { f[i-1] = f[i] * Fp::raw(i as u32); }
    *f.last_mut().unwrap() = Fp(0);
    f
}

/// 積分を計算する。長さ `|f|+1` の多項式を返す。
pub fn integral(mut f: Vec<Fp>) -> Vec<Fp> {
    f.push(Fp(0));
    Fp::_calc(f.len());
    for i in (1..f.len()).rev() { f[i] = f[i-1] * Fp::_inv(i); }
    f[0] = Fp(0);
    f
}

/// `log f` を計算する。長さ `deg` の多項式を返す。
/// Constraint: `f[0] == 1` and `deg != 0`
pub fn log(f: Vec<Fp>, deg: usize) -> Vec<Fp> {
    assert!(f[0].val() == 1);
    if deg <= 1 { return vec![Fp(0); deg]; }
    let g = inv(&f, deg-1);
    integral(mul(differential(pre(f, deg)), &g, deg-1))
}

/// `exp f` を計算する。長さ `deg` の多項式を返す。
/// Constraint: `f[0] == 0` and `deg != 0`
pub fn exp(f: &[Fp], deg: usize) -> Vec<Fp> {
    assert!(deg != 0);
    if f.is_empty() { return id(deg); }
    assert!(f[0] == Fp(0));
    
    let mut b = vec![Fp::raw(1), *f.get(1).unwrap_or(&Fp(0))];
    let mut c = vec![Fp::raw(1)];
    let mut z2 = vec![Fp::raw(1); 2];
    
    while b.len() < deg {
        let m = b.len();
        
        // 1. y = b (サイズ 2m に拡張して NTT)
        let mut y = b.clone();
        y.resize(2*m, Fp(0));
        fft(&mut y);
        
        // 2. 逆元 c の更新 (c_m -> c_2m)
        let z1 = z2;
        let mut z = vec![Fp(0); m];
        for i in 0..m { z[i] = y[i] * z1[i]; }
        ifft(&mut z);
        for i in 0..m/2 { z[i] = Fp(0); }
        fft(&mut z);
        for i in 0..m { z[i] = -z[i] * z1[i]; }
        ifft(&mut z);
        
        c.extend_from_slice(&z[m/2..m]);
        z2 = c.clone();
        z2.resize(2*m, Fp(0));
        fft(&mut z2);
        
        // 3. 微分方程式の残差計算と b の更新 (b_m -> b_2m)
        let mut x = f[..f.len().min(m)].to_vec();
        x.resize(m, Fp(0));
        // integral(x)
        // assert!(!x.is_empty()) ?
        if !x.is_empty() {
            for i in 0..x.len() { x[i] *= Fp::raw(i as u32); }
            x.remove(0);
        }
        x.push(Fp(0));
        fft(&mut x);
        
        for i in 0..m { x[i] *= y[i]; }
        ifft(&mut x);
        
        let b_diff = differential(b.clone());
        for i in 0..x.len().min(b_diff.len()) { x[i] -= b_diff[i]; }
        
        x.resize(2*m, Fp(0));
        for i in (0..m-1).rev() { (x[i], x[m+i]) = (Fp(0), x[i]); }
        fft(&mut x);
        
        for i in 0..2*m { x[i] *= z2[i]; }
        ifft(&mut x);
        x.pop(); // integral 前の調整
        
        // integral(x)
        x.insert(0, Fp(0));
        Fp::_calc(x.len());
        for i in 1..x.len() { x[i] *= Fp::_inv(i); }
        
        for i in m..f.len().min(2*m) { x[i] += f[i]; }
        x[..m].fill(Fp(0));
        fft(&mut x);
        
        for i in 0..2*m { x[i] *= y[i]; }
        ifft(&mut x);
        
        b.extend_from_slice(&x[m..2*m]);
    }
    
    b.truncate(deg);
    b
}

// memo: N=5e5 ... 300ms
/// Constraint: `f[0] == 0` and `deg != 0`
pub fn exp_slow(f: &[Fp], deg: usize) -> Vec<Fp> {
    assert!(deg != 0);
    if f.is_empty() { return id(deg); }
    assert!(f[0].val() == 0);
    
    let mut res = vec![Fp::raw(1)];
    while res.len() < deg {
        let n = (res.len()*2).min(deg);
        let lg = log(res.clone(), n);
        let mut p = id(n);
        for i in 0..n { p[i] -= lg[i]; }
        for i in 0..n.min(f.len()) { p[i] += f[i]; }
        res = mul(res, &p, n);
    }
    res
}

pub fn pow(f: &[Fp], k: usize, deg: usize) -> Vec<Fp> {
    if k == 0 { return id(deg); }
    let l = (0..f.len()).find(|&i| f[i] != Fp(0)).unwrap_or(1<<32);
    let lk = l.saturating_mul(k);
    let mut res = vec![Fp(0); deg];
    if lk < deg {
        let mut g = f[l..].to_vec();
        
        // <==> for x in &mut g { *x *= f[l].inv(); }
        let t = f[l].inv();
        for x in &mut g { *x *= t; }
        
        g = log(g, deg-lk);
        
        // <==> for x in &mut g { *x *= k; }
        let t = Fp::new(k);
        for x in &mut g { *x *= t; }
        
        g = exp(&g, deg-lk);
        // <==> for x in &mut g { *x *= f[l].pow(k); }
        let t = f[l].pow(k as _);
        for x in &mut g { *x *= t; }
        
        for i in 0..deg-lk { res[lk+i] = g[i]; }
    }
    res
}





#[cfg(test)]
mod tests {
    use super::*;
    use crate::mod998::mont::P;
    use rand::{rng, prelude::*};
    
    #[test]
    fn test_fps_mul() {
        let mut rng = rng();
        for _ in 0..1000 {
            let len_f = rng.random_range(1..=8);
            let len_g = rng.random_range(1..=8);
            let f: Vec<Fp> = (0..len_f).map(|_| Fp::new(rng.random_range(0..P))).collect();
            let g: Vec<Fp> = (0..len_g).map(|_| Fp::new(rng.random_range(0..P))).collect();
            let mut fg = vec![Fp::new(0); len_f+len_g-1];
            for i in 0..len_f { for j in 0..len_g { fg[i+j] += f[i]*g[j]; } }
            assert_eq!(mul(f, &g, !0), fg);
        }
    }
    
    #[test]
    fn test_fps_log() {
        let mut rng = rng();
        for _ in 0..1000 {
            let len = rng.random_range(1..=8);
            let deg = rng.random_range(1..=8);
            let mut f: Vec<Fp> = (0..len).map(|_| Fp::raw(rng.random_range(0..P))).collect(); f[0] = Fp::raw(1);
            
            let mut nai = vec![Fp(0); deg];
            {
                let mut g = f.clone(); g[0] -= 1;
                for x in &mut g { *x *= -1; }
                
                let mut h = pre(vec![Fp::raw(1)], deg);
                for d in 1..deg {
                    h = mul(h, &g, deg);
                    for i in 0..deg { nai[i] += h[i] * Fp::raw(d as _).inv(); }
                }
                
                for i in 0..deg { nai[i] *= -1; }
            }
            
            assert_eq!(log(f.clone(), deg), nai, "f = {f:?}, deg = {deg}");
        }
    }
    
    #[test]
    fn test_fps_exp() {
        let mut rng = rng();
        for _ in 0..1000 {
            let len = rng.random_range(1..=8);
            let deg = rng.random_range(1..=8);
            let mut f: Vec<Fp> = (0..len).map(|_| Fp::raw(rng.random_range(0..P))).collect(); f[0] = Fp(0);
            
            let mut nai = vec![Fp::raw(0); deg]; nai[0] += 1;
            {
                let mut h = pre(vec![Fp::raw(1)], deg);
                let mut coef = Fp::raw(1);
                for d in 1..deg {
                    coef *= Fp::raw(d as _).inv();
                    h = mul(h, &f, deg);
                    for i in 0..deg { nai[i] += h[i]*coef; }
                }
            }
            
            assert_eq!(exp(&f, deg), nai, "f = {f:?}, deg = {deg}");
        }
    }

    #[test]
    fn test_fps_exp_inv_table_boundary() {
        let _ = integral(vec![Fp(0); 16381]);
        let res = exp(&[Fp(0), Fp::raw(1)], 16384);
        assert_eq!(res[0].val(), 1);
        assert_eq!(res[1].val(), 1);
    }

    #[test]
    fn test_fft_max_size_table_len() {
        assert_eq!(R.len(), 23);
        assert_eq!(IR.len(), 23);
    }

    #[test]
    #[ignore] // ~24s in debug; already verified against R[22] OOB
    fn test_fft_max_size() {
        let mut f = vec![Fp(0); 1 << 23];
        f[0] = Fp::raw(1);
        fft(&mut f);
        ifft(&mut f);
        assert_eq!(f[0].val(), 1);
    }
}
