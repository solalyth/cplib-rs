pub use crate::cplib::geo_int::base::*;

/// y 座標が大きい部分の凸包を構築する。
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

/// `lower -> upper` の順に反時計回り
/// `res.front == res.back` の可能性がある
pub fn circular_hull(mut ps: Vec<Point>) -> Vec<Point> {
    ps.sort_unstable();
    let mut lh = lower_hull(ps.clone());
    let uh = upper_hull(ps);
    if lh.last() == uh.last() { lh.pop(); }
    lh.extend(uh.into_iter().rev());
    lh
}
