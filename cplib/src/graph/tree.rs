use std::ops::Index;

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
    /// - `2 <= n < 2^21`
    pub fn new(root: usize, edge: impl IntoIterator<IntoIter = impl ExactSizeIterator<Item = (usize, usize)>>) -> Self {
        let edge = edge.into_iter();
        let n = edge.len()+1;
        assert!(2 <= n && n < 1<<A/2);
        
        let (mut par, mut ord, mut e) = (vec![0; n], vec![], Edge { dat: vec![0; n-1], idx: vec![0; n+2] });
        for (u, v) in edge.into_iter() { par[u] += v^B; par[v] += u^B; }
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
        
        Self { n, root, par, e, .. Default::default() }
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
        let (mut dfs, mut et, mut eti, mut dep) = (vec![n+self.root, self.root], vec![], vec![0; 2*n], vec![0; n]);
        while let Some(i) = dfs.pop() {
            eti[i] = et.len() as _;
            et.push(i as _);
            if i < n { for &j in &self[i] { dep[j] = dep[i]+1; dfs.extend([n+j, j]); } }
        }
        
        let lg = 1+self.n.ilog2() as usize;
        let mut st = vec![0; 2*n*(lg+1)];
        for ei in 0..2*n-1 {
            let i = self.euler_inv(ei);
            st[ei] = if i < n { ei } else { self.euler_inv(self.par[i-n]) } as _;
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
    pub fn euler_ord(&self) -> impl '_ + DoubleEndedIterator<Item = usize> { self.et.iter().map(|&i| i as usize) }
    pub fn depth(&self, i: usize) -> usize { self.dep[i] as _ }
    
    /// パス `p ~~> i` に対応する ET 半開区間を返す。もし vertex query で `p` を含める場合は `l--` する。
    pub fn euler_query_down(&self, p: usize, i: usize) -> (usize, usize) { (self.euler(p)+1, self.euler(i)+1) }
    
    /// パス `i ~~> p` に対応する ET 半開区間を返す。もし vertex query で `p` を含める場合は `r++` する。
    pub fn euler_query_up(&self, p: usize, i: usize) -> (usize, usize) { (self.euler_out(i), self.euler_out(p)) }
    
    /// 部分木に対応する半開区間を返す。`in[i], out[i]` を含まない場合はそれぞれ `l++, r--` する。
    pub fn euler_subtree(&self, i: usize) -> (usize, usize) { (self.euler(i), self.euler_out(i)+1) }
    
    pub fn sz(&self, i: usize) -> usize { (self.euler_out(i)-self.euler(i)+1)/2 }
    
    pub fn lca(&self, mut i: usize, mut j: usize) -> usize {
        if i == j { return i; }
        (i, j) = (self.euler(i), self.euler(j));
        if i > j { (i, j) = (j, i); }
        let b = (j-i+1).ilog2() as usize;
        let w = 2*self.n*b;
        self.euler_inv(self.st[w+i].min(self.st[w+j+1-(1<<b)]) as _)
    }
}

impl Index<usize> for Tree { type Output = [usize]; fn index(&self, i: usize) -> &Self::Output { &self.e[i] } }










#[cfg(test)]
mod tests {
    use super::*;
    use rand::prelude::*;
    use itertools::Itertools;
    
    #[test]
    fn tree_all() {
        const T: usize = 1000;
        const N: usize = 100;
        
        let mut rng = rand::rng();
        
        for _ in 0..T {
            let mut p = (0..N).collect_vec(); p.shuffle(&mut rng);
            let mut par = vec![!0; N]; for i in 1..N { par[i] = rng.random_range(0..i); }
            let e = (1..N).map(|i| (p[i], par[p[i]])).collect_vec();
            let mut tree = Tree::new(p[0], e); tree.calc_et();
            
            // par
            for i in 0..N {
                assert_eq!(tree.par(p[i]), par[p[i]]);
            }
        }
    }
}
