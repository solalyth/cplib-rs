use std::ops::Index;

use crate::cplib::ds::csr::Edge;

const A: usize = 42;
const B: usize = 1<<A;

#[derive(Default)]
pub struct Tree {
    n: usize,
    root: usize,
    e: Edge,
    
    /// `[0..n]: par, [n..2n]: ord, [2n..3n]: ord_inv(for HLD)`
    par: Vec<usize>,
    
    /// `[0..2n]: et-ord, [2n..4n]: et-ordinv, [4n..5n]: depth`
    et: Vec<u32>,
    
    /// Sparse Table
    st: Vec<u32>,
    
    // HLD
    head: Vec<usize>,
}

impl Tree {
    /// # Constraints
    /// 
    /// - `2 <= n < 2^21`
    pub fn new(root: usize, edge: impl IntoIterator<IntoIter = impl ExactSizeIterator<Item = (usize, usize)>>) -> Self {
        let edge = edge.into_iter();
        let n = edge.len()+1;
        assert!(2 <= n && n < 1<<A/2);
        
        let mut par = vec![0; 2*n];
        for (u, v) in edge.into_iter() { par[u] += v^B; par[v] += u^B; }
        
        let (mut e, mut id) = (Edge { dat: vec![0; n-1], idx: vec![0; n+2] }, 2*n);
        for i in 0..n { e.idx[i+2] = e.idx[i+1] + (par[i]>>A) - (i != root) as usize; }
        par[root] = !0;
        
        for mut i in 0..n {
            while par[i]>>A == 1 {
                let p = par[i] & (B-1);
                par[i] -= B;
                par[p] -= i^B;
                id -= 1; par[id] = i;
                e.internal_push(p, i);
                i = p;
            }
        }
        e.idx.pop();
        (par[root], par[n]) = (!0, root);
        
        Self { n, root, par, e, .. Default::default() }
    }
    
    // pub fn root(&self) -> usize { self.root }
    pub fn par(&self, i: usize) -> usize { debug_assert!(i < self.n); self.par[i] }
    pub fn order(&self) -> impl '_ + DoubleEndedIterator<Item = usize> { self.par[self.n..2*self.n].iter().cloned() }
    pub fn order_c(&self) -> impl '_ + DoubleEndedIterator<Item = usize> { self.par[self.n+1..2*self.n].iter().cloned() }
    pub fn order_cp(&self) -> impl '_ + DoubleEndedIterator<Item = (usize, usize)> { self.par[self.n+1..2*self.n].iter().map(|&i| (i, self.par[i])) }
    
    
    
    
    // ---------- Euler Tour ----------
    
    // - `[in[i], out[i]] = (in[i], out[i]) = id`
    // - `(in[p], in[i]] = edges of p --> i`
    // - `[out[i], out[p]) = edges of i --> p`
    // vertex query をしたいときは `p` 側を閉区間にすればよい。
    
    pub fn calc_euler_tour(&mut self) {
        if !self.et.is_empty() { return; }
        let n = self.n;
        let (mut dfs, mut et, mut id) = (vec![n+self.root, self.root], vec![0; 5*n], 0);
        while let Some(i) = dfs.pop() {
            et[id] = i as _; et[2*n+i] = id as _; id += 1;
            if i < n { for &j in &self[i] { dfs.extend([n+j, j]); } }
        }
        for (c, p) in self.order_cp() { et[4*n+c] = et[4*n+p]+1; }
        self.et = et;
    }
    
    pub fn euler(&self, i: usize) -> usize { debug_assert!(i < 2*self.n); self.et[i] as _ }
    pub fn euler_out(&self, i: usize) -> usize { debug_assert!(i < self.n); self.et[self.n+i] as _ }
    pub fn euler_inv(&self, i: usize) -> usize { self.et[2*self.n+i] as _ }
    pub fn euler_order(&self) -> impl '_ + DoubleEndedIterator<Item = usize> { self.et[0..2*self.n].iter().map(|&i| i as usize) }
    pub fn depth(&self, i: usize) -> usize { debug_assert!(i < self.n); self.et[4*self.n+i] as _ }
    
    /// パス `p --> i` に対応する半開区間を返す。vertex query の場合は `l--` する。
    pub fn euler_query_down(&self, p: usize, i: usize) -> (usize, usize) { (self.euler(p)+1, self.euler(i)+1) }
    
    /// パス `i --> p` に対応する半開区間を返す。
    pub fn euler_query_up(&self, p: usize, i: usize) -> (usize, usize) { (self.euler_out(i), self.euler_out(p)) }
    
    /// 部分木に対応する半開区間を返す。`in[i], out[i]` を含まない場合はそれぞれ `l++, r--` する。
    pub fn euler_subtree(&self, i: usize) -> (usize, usize) { (self.euler(i), self.euler_out(i)+1) }
    
    pub fn subtree_size(&self, i: usize) -> usize { (self.euler_out(i)-self.euler(i)+1)/2 }
    
    
    // ---------- LCA ----------
    pub fn calc_lca(&mut self) {
        if !self.st.is_empty() { return; }
        self.calc_euler_tour();
        let (n, lg) = (self.n, (2*self.n).ilog2() as usize);
        let mut st = vec![0; 2*n*(lg+1)];
        for ei in 0..2*n-1 {
            let i = self.euler(ei);
            st[ei] = if i < n { ei } else { self.euler_inv(self.par[i-n]) } as _;
        }
        for b in 0..lg {
            let (l, r, w) = (b*2*n, (b+1)*2*n, 1<<b);
            st.copy_within(l..r, r);
            for i in r..r+2*n-w {
                st[i] = st[i].min(st[i+w]);
            }
        }
        self.st = st;
    }
    
    pub fn lca(&self, mut i: usize, mut j: usize) -> usize {
        if i == j { return i; }
        (i, j) = (self.euler_inv(i), self.euler_inv(j));
        if i > j { (i, j) = (j, i); }
        let b = (j-i+1).ilog2() as usize;
        let w = 2*self.n*b;
        let res = self.euler(self.st[w+i].min(self.st[w+j+1-(1<<b)]) as _);
        res
    }
    
    // ---------- Heavy-Light Decomposition ----------
    pub fn calc_hld(&mut self) {
        let (n, root) = (self.n, self.root);
        
        let (mut sz, mut head, mut id) = (vec![1; n], vec![0; n], 0);
        for i in self.order_c().rev() { sz[self.par[i]] += sz[i]; }
        
        let Tree { par, e, .. } = self;
        par.resize(3*n, 0);
        
        let mut stk = vec![root];
        head[root] = root;
        while let Some(i) = stk.pop() {
            par[n+id] = i; par[n+n+i] = id; id += 1;
            for k in (0..e[i].len()).rev() {
                if sz[e[i][0]] < sz[e[i][k]] { e[i].swap(0, k); }
                let j = e[i][k];
                head[j] = if k == 0 { head[i] } else { j };
                stk.push(j);
            }
        }
        
        self.head = head;
    }
    
    
    pub fn hld(&self, i: usize) -> usize { self.par[self.n+i] }
    fn ord_inv(&self, i: usize) -> usize { self.par[2*self.n+i] }
    pub fn dist(&self, i: usize, j: usize) -> usize { self.depth(i) + self.depth(j) - 2*self.depth(self.lca(i, j)) }
    fn dep_delta(&self, p: usize, i: usize) -> usize { self.depth(i) - self.depth(p) }
    
    pub fn kth_par(&self, mut i: usize, mut k: usize) -> Option<usize> {
        while i != !0 {
            let h = self.head[i];
            if k <= self.dep_delta(h, i) { return Some(self.par[self.n+self.ord_inv(i)-k]); }
            k -= self.dep_delta(h, i) + 1;
            i = self.par[h];
        }
        None
    }
    
    /// パス `i --> p` に対応する半開区間の列を返す。頂点 `p` を含む場合は最後を `l--` する。
    pub fn hld_query_up(&self, p: usize, mut i: usize) -> Vec<(usize, usize)> {
        assert!(self.depth(p) <= self.depth(i));
        let mut res = vec![];
        loop {
            let h = self.head[i];
            if self.head[p] == h { res.push((self.ord_inv(p)+1, self.ord_inv(i)+1)); break; }
            res.push((self.ord_inv(h), self.ord_inv(i)+1));
            i = self.par[h];
        }
        
        res
    }
    
    /// パス `p --> i` に対応する半開区間の列を返す。頂点 `p` を含む場合は最初を `l--` する。
    pub fn hld_query_down(&self, p: usize, i: usize) -> Vec<(usize, usize)> {
        let mut res = self.hld_query_up(p, i); res.reverse(); res
    }
}

impl Index<usize> for Tree { type Output = [usize]; fn index(&self, i: usize) -> &Self::Output { &self.e[i] } }
