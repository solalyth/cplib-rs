use crate::cplib::ds::csr::Edge;

pub struct Data<'a> {
    pub root: usize,
    pub par: &'a Vec<usize>,
    pub vl: &'a Vec<usize>,
    pub dead: &'a Vec<bool>,
}

pub fn centroid_decomp(edge: &Edge, root_flg: bool, mut f: impl FnMut(Data<'_>)) {
    let n = edge.idx_len();
    let (mut sz, mut stk, mut par, mut dead, mut vl) = (vec![0; n], vec![], vec![0; n], vec![false; n], vec![]);
    while dead.iter().any(|e| !*e) {
        par.fill(!0);
        for s in 0..n {
            if dead[s] || par[s] != !0 { continue; }
            vl.clear();
            stk.extend([!s, s]);
            while let Some(i) = stk.pop() {
                if i < !i {
                    vl.push(i);
                    sz[i] = 1;
                    for &j in &edge[i] {
                        if dead[j] || j == par[i] { continue; }
                        par[j] = i;
                        stk.extend([!j, j]);
                    }
                } else {
                    if par[!i] != !0 { sz[par[!i]] += sz[!i]; }
                }
            }
            let mut r = s;
            while let Some(&xr) = edge[r].iter().find(|&&xr| !dead[xr] && xr != par[r] && sz[s] < sz[xr]*2) { r = xr; }
            
            if root_flg { dead[r] = true; }
            f(Data { root: r, par: &par, vl: &vl, dead: &dead });
            dead[r] = true;
        }
    }
}
