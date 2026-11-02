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
