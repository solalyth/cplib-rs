use std::ops::Index;

use crate::cplib::ds::csr::Edge;

const A: usize = 42;
const B: usize = 1<<A;

pub struct Tree {
    n: usize,
    root: usize,
    par: Vec<usize>,
    order: Vec<usize>,
    e: Edge,
}

impl Tree {
    /// # Constraints
    /// 
    /// - `n < 2^21`
    pub fn new(root: usize, edge: &[(usize, usize)]) -> Self {
        let n = edge.len()+1;
        assert!(n < 1<<A/2);
        let (mut par, mut order, mut e) = (vec![0; n], Vec::with_capacity(n), Edge { dat: vec![0; n-1], idx: vec![0; n+2] });
        for &(u, v) in edge { par[u] += v^B; par[v] += u^B; }
        for i in 0..n { e.idx[i+2] = e.idx[i+1] + (par[i]>>A) - (i != root) as usize; }
        par[root] = !0;
        
        for mut i in 0..n {
            while par[i]>>A == 1 {
                let p = par[i] & (B-1);
                par[i] -= B;
                par[p] -= i^B;
                order.push(i);
                e.internal_push(p, i);
                i = p;
            }
        }
        e.idx.pop();
        order.push(root);
        order.reverse();
        
        par[root] = !0;
        Self { n, root, par, order, e }
    }
    
    pub fn root(&self) -> usize { self.root }
    pub fn par(&self, i: usize) -> usize { self.par[i] }
    pub fn order(&self) -> impl DoubleEndedIterator<Item = usize> { self.order.iter().cloned() }
    pub fn order_c(&self) -> impl DoubleEndedIterator<Item = usize> { self.order[1..].iter().cloned() }
    
    pub fn depth(&self) -> Vec<usize> {
        self.order_c().fold(vec![0; self.n], |mut d, i| { d[i] = d[self.par[i]]+1; d })
    }
    
    pub fn hl_sort(&mut self) {
        let mut s = vec![1; self.n];
        for i in self.order_c().rev() { s[self.par[i]] += s[i]; }
        for i in 0..self.n { self.e[i].sort_unstable_by_key(|&j| s[j]); }
    }
}

impl Index<usize> for Tree { type Output = [usize]; fn index(&self, i: usize) -> &Self::Output { &self.e[i] } }





/// - `[in[i], out[i]] = (in[i], out[i]) = id`
/// - `(in[p], in[i]] = edges of p --> i`
/// - `[out[i], out[p]) = edges of i --> p`
/// 
/// vertex query をしたいときは `p` 側を閉区間にすればよい。
pub struct EulerTour {
    n: usize,
    /// index -> euler
    f: Vec<usize>,
}

impl EulerTour {
    pub fn new(t: &Tree) -> Self {
        let n = t.n;
        let (mut dfs, mut f, mut k) = (vec![n+t.root, t.root], vec![0; 2*n], 0);
        while let Some(i) = dfs.pop() {
            f[k] = i; k += 1;
            if i < n { for &j in &t[i] { dfs.extend([n+j, j]); } }
        }
        Self { n, f }
    }
    
    pub fn ei(&self, i: usize) -> usize { self.f[i] }
    
    /// `p --> i` edge query 半開区間を返す。vertex query の場合は `l--` する。
    pub fn query(&self, p: usize, i: usize) -> (usize, usize) { (self.f[p]+1, self.f[i]+1) }
    
    // /// `i --> p` edge query 半開区間を返す。vertex query の場合は `r++` する。
    // pub fn query_up(&self, p: usize, i: usize) -> (usize, usize) { (self.ie[i+self.n]+1, self.ie[p+self.n]+1) }
    
    pub fn subtree(&self, i: usize) -> (usize, usize) { (self.f[i], self.f[i+self.n]) }
}
