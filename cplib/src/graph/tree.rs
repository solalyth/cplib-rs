use crate::cplib::ds::csr::Edge;

const A: usize = 42;
const B: usize = 1<<A;

#[derive(Default)]
pub struct Tree {
    pub(crate) n: usize,
    pub(crate) root: usize,
    pub(crate) e: Edge,
    
    par: Vec<usize>,
    ord: Vec<usize>,
    
    et: Vec<u32>,
    eti: Vec<u32>,
    dep: Vec<u32>,
    st: Vec<u32>,
}

impl Tree {
    /// # Constraints
    /// 
    /// - `1 <= n < 2^21`
    pub fn new(root: usize, edge: impl IntoIterator<IntoIter = impl ExactSizeIterator<Item = (usize, usize)>>) -> Self {
        let edge = edge.into_iter();
        let n = edge.len()+1;
        assert!(1 <= n && n < 1<<A/2 && root < n);
        
        let (mut par, mut ord, mut e) = (vec![0; n], vec![], Edge { dat: vec![0; n-1], idx: vec![0; n+2] });
        for (u, v) in edge.into_iter() { par[u] += v^B; par[v] += u^B; }
        assert!(n == 1 || (0..n).all(|i| 0 < par[i]>>A));
        for i in 0..n { e.idx[i+2] = e.idx[i+1] + (par[i]>>A) - (i != root) as usize; }
        par[root] = !0;
        
        for mut i in 0..n {
            while par[i]>>A == 1 {
                let p = par[i] & (B-1);
                par[i] -= B;
                par[p] -= i^B;
                ord.push(i);
                e.internal_push(p, i);
                i = p;
            }
        }
        e.idx.pop();
        par[root] = !0; ord.push(root); ord.reverse();
        assert_eq!(ord.len(), n);
        
        Self { n, root, par, ord, e, .. Default::default() }
    }
    
    // pub fn root(&self) -> usize { self.root }
    pub fn par(&self, i: usize) -> usize { debug_assert!(i < self.n); self.par[i] }
    pub fn order(&self) -> impl '_ + DoubleEndedIterator<Item = usize> { self.ord.iter().cloned() }
    pub fn order_cp(&self) -> impl '_ + DoubleEndedIterator<Item = (usize, usize)> { self.ord.iter().skip(1).map(|&i| (i, self.par[i])) }
    
    
    
    // ---------- Euler Tour ----------
    
    // - `[in[i], out[i]] = (in[i], out[i]) = id`
    // - `(in[p], in[i]] = edges of p --> i`
    // - `[out[i], out[p]) = edges of i --> p`
    // vertex query をしたいときは `p` 側を閉区間にすればよい。
    
    pub fn calc_et(&mut self) {
        if !self.et.is_empty() { return; }
        let n = self.n;
        let (mut dfs, mut et, mut eti, mut dep) = (vec![n+self.root, self.root], vec![], vec![0u32; 2*n], vec![0u32; n]);
        while let Some(i) = dfs.pop() {
            eti[i] = et.len() as _;
            et.push(i as _);
            if i < n { for &j in &self[i] { dep[j] = dep[i]+1; dfs.extend([n+j, j]); } }
        }
        
        let lg = 1+self.n.ilog2() as usize;
        let mut st = vec![0; 2*n*(lg+1)];
        for ei in 0..2*n-1 {
            let i = et[ei] as usize;
            st[ei] = if i < n { ei as u32 } else { eti[self.par[i-n]] };
        }
        for b in 0..lg {
            let (l, r, w) = (b*2*n, (b+1)*2*n, 1<<b);
            st.copy_within(l..r, r);
            for i in r..r+2*n-w {
                st[i] = st[i].min(st[i+w]);
            }
        }
        
        (self.et, self.eti, self.dep, self.st) = (et, eti, dep, st);
    }
    
    /// idx -> ET idx
    pub fn euler(&self, i: usize) -> usize { self.eti[i] as _ }
    pub fn euler_out(&self, i: usize) -> usize { self.eti[self.n+i] as _ }
    /// ET idx -> idx
    pub fn euler_inv(&self, ei: usize) -> usize { self.et[ei] as _ }
    // pub fn euler_inv_vtx(&self, ei: usize) -> usize { let i = self.euler_inv(ei); if i < self.n {i} else {self.par(i-self.n)} }
    pub fn euler_ord(&self) -> impl '_ + DoubleEndedIterator<Item = usize> { self.et.iter().map(|&i| i as usize) }
    pub fn depth(&self, i: usize) -> usize { self.dep[i] as _ }
    pub fn size(&self, i: usize) -> usize { (self.euler_out(i)-self.euler(i)+1)/2 }
    
    /// パス `p ~~> i` に対応する ET 半開区間を返す。もし vertex query で `p` を含める場合は `l--` する。
    pub fn euler_query_down(&self, i: usize, p: usize) -> (usize, usize) { (self.euler(p)+1, self.euler(i)+1) }
    
    /// パス `i ~~> p` に対応する ET 半開区間を返す。もし vertex query で `p` を含める場合は `r++` する。
    pub fn euler_query_up(&self, i: usize, p: usize) -> (usize, usize) { (self.euler_out(i), self.euler_out(p)) }
    
    /// 部分木に対応する半開区間を返す。`in[i], out[i]` を含まない場合はそれぞれ `l++, r--` する。
    pub fn euler_subtree(&self, i: usize) -> (usize, usize) { (self.euler(i), self.euler_out(i)+1) }
    
    
    pub fn lca(&self, mut i: usize, mut j: usize) -> usize {
        if i == j { return i; }
        (i, j) = (self.euler(i), self.euler(j));
        if i > j { (i, j) = (j, i); }
        let b = (j-i+1).ilog2() as usize;
        let w = 2*self.n*b;
        self.euler_inv(self.st[w+i].min(self.st[w+j+1-(1<<b)]) as _)
    }
    
    pub fn dist(&self, i: usize, j: usize) -> usize {
        self.depth(i) + self.depth(j) - self.depth(self.lca(i, j))*2
    }
}

impl std::ops::Index<usize> for Tree { type Output = [usize]; fn index(&self, i: usize) -> &Self::Output { &self.e[i] } }










#[cfg(test)]
mod tests {
    use super::*;
    use rand::prelude::*;
    use itertools::Itertools;
    
    #[test]
    #[allow(non_snake_case)]
    fn tree_all() {
        const TESTCASE: usize = 1000;
        
        let mut rng = rand::rng();
        
        for t in 0..TESTCASE {
            let N = if t == 0 { 1 } else { rng.random_range(1..100) };
            let mut P = (0..N).collect_vec(); P.shuffle(&mut rng);
            let mut E = vec![];
            let mut nai_par = vec![!0; N];
            let mut nai_E = vec![vec![]; N];
            for i in 1..N {
                let p = P[rng.random_range(0..i)];
                nai_par[P[i]] = p;
                nai_E[p].push(P[i]);
                nai_E[P[i]].push(p);
                if rng.random_bool(0.5) { E.push((P[i], p)); } else { E.push((p, P[i])); }
            }
            let root = P[0];
            let mut T = Tree::new(root, E); T.calc_et();
            
            // tree.par, tree.e
            {
                for i in 0..N { assert!(T.par(i) == nai_par[i]); }
                
                let mut child_count = 0;
                for u in 0..N {
                    child_count += T[u].len();
                    for &v in &T[u] { assert!(T.par(v) == u); }
                }
                assert!(child_count == N-1);
            }
            
            // tree.ord
            {
                let ord = T.order().collect_vec();
                let mut ordinv = vec![0; N];
                for i in 0..N { ordinv[ord[i]] = i; }
                
                for i in 0..N {
                    if i == root { assert!(ordinv[root] == 0); continue; }
                    assert!(ordinv[T.par(i)] < ordinv[i]);
                }
            }
            
            // depth, size
            {
                for i in 0..N {
                    if i == root {
                        assert!(T.depth(i) == 0);
                    } else {
                        assert!(T.depth(i) == T.depth(T.par(i)) + 1);
                    }
                }
                let mut sz = vec![1; N];
                for (c, p) in T.order_cp().rev() { sz[p] += sz[c]; }
                for i in 0..N { assert!(T.size(i) == sz[i]); }
            }
            
            // ET (vertex path query)
            {
                let X = (0..N).map(|_| rng.random_range(0..1u64<<63)).collect_vec();
                let mut S = vec![0];
                for ei in 0..2*N {
                    let i = T.euler_inv(ei);
                    S.push(S[ei] ^ if i < N {X[i]} else {X[i-N]});
                }
                
                for s in 0..N {
                    let mut seen = vec![false; N]; seen[s] = true;
                    let mut dp = vec![0; N];
                    let mut dfs = vec![s];
                    while let Some(i) = dfs.pop() {
                        seen[i] = true; dp[i] ^= X[i];
                        for &j in &nai_E[i] {
                            if seen[j] { continue; }
                            seen[j] = true;
                            dp[j] = dp[i];
                            dfs.push(j);
                        }
                    }
                    
                    for i in 0..N {
                        let lca = T.lca(s, i);
                        let mut t = X[lca];
                        for (l, r) in [T.euler_query_down(s, lca), T.euler_query_up(i, lca)] {
                            assert!(l <= r);
                            t ^= S[r] ^ S[l];
                        }
                        assert!(dp[i] == t);
                    }
                }
            }
            
            // lca
            {
                let mut dp = vec![vec![!0; N]; N];
                fn dfs(i: usize, j: usize, t: &Tree, dp: &mut Vec<Vec<usize>>) {
                    if dp[i][j] != !0 { return; }
                    if i == j {
                        dp[i][j] = i;
                    } else if t.depth(i) <= t.depth(j) {
                        dfs(i, t.par(j), t, dp);
                        dp[i][j] = dp[i][t.par(j)];
                    } else {
                        dfs(t.par(i), j, t, dp);
                        dp[i][j] = dp[t.par(i)][j];
                    }
                }
                for i in 0..N {
                    for j in 0..N {
                        dfs(i, j, &T, &mut dp);
                        assert!(T.lca(i, j) == dp[i][j]);
                    }
                }
            }
        }
    }

    #[test]
    #[should_panic]
    fn tree_rejects_disconnected_cycle() {
        let _ = Tree::new(3, [(0, 1), (1, 2), (2, 0), (3, 4)]);
    }
}
