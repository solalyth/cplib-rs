pub use crate::cplib::geo_int::base::*;

/// 最近点対のインデックス `(i, j)`（`i != j`）を分割統治 `O(N log N)` で返す。`ps.len() >= 2` を要求する。
pub fn closest_pair(ps: &[Point]) -> (usize, usize) {
    assert!(ps.len() >= 2);
    let mut pts: Vec<(Point, usize)> = ps.iter().copied().enumerate().map(|(i, p)| (p, i)).collect();
    pts.sort_unstable_by_key(|&(p, _)| p);
    for w in pts.windows(2) {
        if w[0].0 == w[1].0 { return (w[0].1, w[1].1); }
    }

    let mut buf = vec![(Point::new(0, 0), 0); pts.len()];
    let mut strip = Vec::with_capacity(pts.len());
    let mut best = (Int::MAX, pts[0].1, pts[1].1);

    fn rec(
        pts: &mut [(Point, usize)],
        buf: &mut [(Point, usize)],
        strip: &mut Vec<(Point, usize)>,
        best: &mut (Int, usize, usize),
    ) {
        let n = pts.len();
        if n <= 1 { return; }
        let mid = n / 2;
        let mid_x = pts[mid].0.x;
        rec(&mut pts[..mid], buf, strip, best);
        rec(&mut pts[mid..], buf, strip, best);

        // y 座標順にマージ
        let (mut i, mut j, mut k) = (0, mid, 0);
        while i < mid && j < n {
            if pts[i].0.y <= pts[j].0.y { buf[k] = pts[i]; i += 1; }
            else { buf[k] = pts[j]; j += 1; }
            k += 1;
        }
        buf[k..k + (mid - i)].copy_from_slice(&pts[i..mid]);
        k += mid - i;
        buf[k..n].copy_from_slice(&pts[j..n]);
        pts.copy_from_slice(&buf[..n]);

        strip.clear();
        for &(p, idx) in pts.iter() {
            let dx = p.x - mid_x;
            if dx * dx >= best.0 { continue; }
            for &(q, jdx) in strip.iter().rev() {
                let dy = p.y - q.y;
                if dy * dy >= best.0 { break; }
                let d = (p - q).abs2();
                if d < best.0 { *best = (d, idx, jdx); }
            }
            strip.push((p, idx));
        }
    }

    rec(&mut pts, &mut buf, &mut strip, &mut best);
    (best.1, best.2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::{Rng, SeedableRng, rngs::StdRng};

    #[test]
    fn test_closest_pair_random_and_duplicate() {
        let dup = vec![Point::new(5, 5), Point::new(1, 2), Point::new(5, 5)];
        let (i, j) = closest_pair(&dup);
        assert_ne!(i, j);
        assert_eq!((dup[i] - dup[j]).abs2(), 0);

        let mut rng = StdRng::seed_from_u64(123);
        for _ in 0..100 {
            let n = rng.random_range(2..40);
            let ps: Vec<_> = (0..n).map(|_| Point::new(rng.random_range(-50..=50), rng.random_range(-50..=50))).collect();
            let (i, j) = closest_pair(&ps);
            assert_ne!(i, j);
            let got = (ps[i] - ps[j]).abs2();
            let mut exp = Int::MAX;
            for a in 0..n {
                for b in a + 1..n {
                    exp = exp.min((ps[a] - ps[b]).abs2());
                }
            }
            assert_eq!(got, exp);
        }
    }
}
