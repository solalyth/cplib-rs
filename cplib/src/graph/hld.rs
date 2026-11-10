use crate::cplib::graph::tree::Tree;

pub struct HLD {
    pub tree: Tree,
    head: Vec<usize>,
    ord: Vec<usize>,
    /// idx -> ord idx
    inv: Vec<usize>,
}

impl HLD {
    pub fn new(mut tree: Tree) -> Self {
        tree.calc_et();
        let n = tree.n;
        let mut head = vec![!0; n];
        
        let mut ord = vec![];
        let mut inv = vec![0; n];
        let mut dfs = vec![tree.root];
        
        while let Some(i) = dfs.pop() {
            if head[i] == !0 { head[i] = i; }
            inv[ord.len()] = i; ord.push(i);
            
            for k in 0..tree[i].len() {
                if tree.sz(tree[i][0]) < tree.sz(tree[i][k]) { tree.e[i].swap(0, k); }
            }
            dfs.extend(tree[i].iter().rev());
        }
        
        Self { tree, head, ord, inv }
    }
    
    pub fn ord(&self) -> impl DoubleEndedIterator<Item = usize> { self.ord.iter().cloned() }
    
    pub fn hld_query(&self, mut i: usize, p: usize, pflg: bool) -> impl Iterator<Item = (usize, usize)> {
        std::iter::from_fn(move || {
            let (hi, mut _res) = (self.head[i], (0, 0));
            if self.head[p] != hi {
                _res = (self.inv[hi], self.inv[i]+1);
                i = self.tree.par(hi);
            } else {
                _res = (self.inv[p] + !pflg as usize, self.inv[i]+1);
                if _res.0 == _res.1 { return None; }
                i = p;
            }
            Some(_res)
        })
    }
    
    pub fn hld_query_path(&self, i: usize, j: usize) -> Vec<(usize, usize)> {
        let lca = self.tree.lca(i, j);
        let [mut l, r]: [Vec<(usize, usize)>; 2] = [self.hld_query(i, lca, true).collect(), self.hld_query(j, lca, false).collect()];
        l.extend(r.into_iter().rev());
        l
    }
}
