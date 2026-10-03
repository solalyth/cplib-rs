use crate::cplib::ds::csr::Edge;

pub fn centroids(edge: &Edge, dead: &Vec<bool>) -> Vec<usize> {
    let n = edge.idx_len();
    let (mut sz, mut stk, mut par, mut res) = (vec![1; n], vec![], vec![!0; n], vec![]);
    for s in 0..n {
        if dead[s] || par[s] != !0 { continue; }
        stk.extend([!s, s]);
        while let Some(u) = stk.pop() {
            if u < !u {
                for &v in &edge[u] {
                    if dead[v] || v == par[u] { continue; }
                    par[v] = u;
                    stk.extend([!v, v]);
                }
            } else {
                if par[!u] != !0 { sz[par[!u]] += sz[!u]; }
            }
        }
        let mut r = s;
        while let Some(&u) = edge[r].iter().find(|&&u| !dead[u] && u != par[r] && sz[s] < sz[u]*2) { r = u; }
        res.push(r);
    }
    
    res
}


#[derive(Debug)]
pub struct Data<'a> {
    pub root: usize,
    pub clear: bool,
    pub dead: &'a Vec<bool>,
}

pub fn centroid_decomp(edge: &Edge, root_flg: bool, mut f: impl FnMut(Data<'_>)) {
    let n = edge.idx_len();
    let (mut sz, mut stk, mut par, mut dead, mut flg) = (vec![0; n], vec![], vec![0; n], vec![false; n], true);
    while flg {
        par.fill(!0);
        for s in 0..n {
            if dead[s] || par[s] != !0 { continue; }
            stk.extend([!s, s]);
            while let Some(i) = stk.pop() {
                if i < !i {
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
            f(Data { root: r, clear: flg, dead: &dead });
            flg = false;
            dead[r] = true;
        }
        flg ^= true;
    }
}
