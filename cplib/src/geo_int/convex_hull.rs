//! TODO: いつか設計から見直す（`minkowski_sum` は `x[0]`/`y[0]` が `(x, y)` 最小点であることを前提としており、平行辺のマージも行わない）。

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

/// `lower -> upper (3412)` の順に反時計回りなのだが、最左点が 2 に居る可能性がある。
pub fn circular_hull(mut ps: Vec<Point>) -> Vec<Point> {
    ps.sort_unstable();
    let mut lh = lower_hull(ps.clone());
    let uh = upper_hull(ps);
    if lh.last() == uh.last() { lh.pop(); }
    lh.extend(uh.into_iter().rev());
    if lh.len() >= 2 && lh.first() == lh.last() { lh.pop(); }
    lh
}

// pub fn polygon_rotate(mut x: Vec<Point>, p: Point) -> Vec<Point> {
//     x.push(x[0]);
//     for i in 1..x.len()-1 {
//         if p.arg(x[i]-x[i-1], x[i+1]-x[i]).is_lt() {
//             x.pop();
//             x.rotate_left(i);
//             return x;
//         }
//     }
//     x.pop(); x
// }

pub fn minkowski_sum(mut x: Vec<Point>, mut y: Vec<Point>) -> Vec<Point> {
    if x.len() > y.len() { (x, y) = (y, x); }
    if x.len() == 0 { return vec![]; }
    if x.len() == 1 { for y in &mut y { *y = *y+x[0]; } return y; }
    
    let mut p = x[0]+y[0];
    let mut d = vec![];
    x.push(x[0]); y.push(y[0]);
    for w in x.windows(2).chain(y.windows(2)) { d.push(w[1]-w[0]); }
    // sort by (-90, 270]
    d.sort_unstable_by(|l, r| ((r.x, r.y) > (0, 0)).cmp(&((l.x, l.y) > (0, 0))).then(0.cmp(&l.cross(*r))));
    let mut res = vec![];
    for d in d { res.push(p); p = p+d; }
    res
}
