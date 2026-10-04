use std::ops::Index;

use crate::cplib::ds::csr::Edge;

const A: usize = 42;
const B: usize = 1<<A;

#[derive(Default)]
pub struct Tree {
    n: usize,
    root: usize,
    /// `[0..n]: par, [n..2n]: ord, [2n..3n]: ord_inv(for HLD)`
    par: Vec<usize>,
    e: Edge,
    
    // Euler Tour
    et_ord: Vec<u32>,
    
    // HLD
    dep: Vec<usize>,
    head: Vec<usize>,
    st: Vec<u32>,
}

impl Tree {
    /// # Constraints
    /// 
    /// - `2 <= n < 2^21`
    pub fn new(root: usize, edge: &[(usize, usize)]) -> Self {
        let n = edge.len()+1;
        assert!(2 <= n && n < 1<<A/2);
        let (mut par, mut e, mut id) = (vec![0; 2*n], Edge { dat: vec![0; n-1], idx: vec![0; n+2] }, 2*n);
        for &(u, v) in edge { par[u] += v^B; par[v] += u^B; }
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
    pub fn order(&self) -> impl DoubleEndedIterator<Item = usize> { self.par[self.n..2*self.n].iter().cloned() }
    pub fn order_c(&self) -> impl DoubleEndedIterator<Item = usize> { self.par[self.n+1..2*self.n].iter().cloned() }
    
    pub fn depth(&self) -> Vec<usize> {
        self.order_c().fold(vec![0; self.n], |mut d, i| { d[i] = d[self.par[i]]+1; d })
    }
    
    
    
    
    
    // ---------- Euler Tour ----------
    
    // - `[in[i], out[i]] = (in[i], out[i]) = id`
    // - `(in[p], in[i]] = edges of p --> i`
    // - `[out[i], out[p]) = edges of i --> p`
    // vertex query をしたいときは `p` 側を閉区間にすればよい。
    
    pub fn calc_euler_tour(&mut self) {
        let n = self.n;
        let (mut dfs, mut f, mut id) = (vec![n+self.root, self.root], vec![0; 2*n], 0);
        while let Some(i) = dfs.pop() {
            f[id] = i as u32; id += 1;
            if i < n { for &j in &self[i] { dfs.extend([n+j, j]); } }
        }
        self.et_ord = f;
    }
    
    pub fn euler_in(&self, i: usize) -> usize { self.et_ord[i] as _ }
    pub fn euler_out(&self, i: usize) -> usize { self.et_ord[self.n+i] as _ }
    
    /// パス `p --> i` に対応する半開区間を返す。vertex query の場合は `l--` する。
    pub fn euler_query_down(&self, p: usize, i: usize) -> (usize, usize) { (self.euler_in(p)+1, self.euler_in(i)+1) }
    
    /// パス `i --> p` に対応する半開区間を返す。
    pub fn euler_query_up(&self, p: usize, i: usize) -> (usize, usize) { (self.euler_out(i), self.euler_out(p)) }
    
    /// 部分木に対応する半開区間を返す。`in[i], out[i]` を含まない場合はそれぞれ `l++, r--` する。
    pub fn euler_subtree(&self, i: usize) -> (usize, usize) { (self.euler_in(i), self.euler_out(i)+1) }
    
    
    
    
    
    // ---------- Heavy-Light Decomposition ----------
    pub fn calc_hld(&mut self) {
        let (n, root) = (self.n, self.root);
        
        let (mut sz, mut d, mut head, mut id) = (vec![1; n], vec![0; n], vec![0; n], 0);
        for i in self.order_c().rev() { sz[self.par[i]] += sz[i]; }
        for i in self.order_c() { d[i] = d[self.par[i]] + 1; }
        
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
        
        let lg = n.ilog2() as usize;
        let mut st = vec![0; n*(lg+1)];
        for i in 0..n { st[i] = par[n+i] as _; }
        for b in 0..lg {
            let (l, r, w) = (b*n, (b+1)*n, 1<<b);
            st.copy_within(l..r, r);
            for i in r..r+n-w {
                if d[st[i] as usize] > d[st[i+w] as usize] { st[i] = st[i+w]; }
            }
        }
        
        crate::epr!("par = {:?}", self.par);
        
        (self.dep, self.head, self.st) = (d, head, st);
    }
    
    pub fn lca(&self, mut i: usize, mut j: usize) -> usize {
        if i == j { return i; }
        (i, j) = (self.par[2*self.n+i], self.par[2*self.n+j]);
        if i > j { (i, j) = (j, i); }
        let b = (j-i+1).ilog2() as usize;
        let w = self.n * b;
        let (l, r) = (self.st[w+i] as usize, self.st[w+j+1-(1<<b)] as usize);
        if self.dep[l] < self.dep[r] { l } else { r }
    }
    
    pub fn hld(&self, i: usize) -> usize { self.par[self.n+i] }
    fn ord_inv(&self, i: usize) -> usize { self.par[2*self.n+i] }
    pub fn dist(&self, i: usize, j: usize) -> usize { self.dep[i] + self.dep[j] - 2*self.dep[self.lca(i, j)] }
    fn dep_delta(&self, p: usize, i: usize) -> usize { self.dep[p] - self.dep[i] }
    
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
        assert!(self.dep[p] <= self.dep[i]);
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
