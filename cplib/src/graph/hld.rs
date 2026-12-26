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
            inv[i] = ord.len(); ord.push(i);
            
            if !tree[i].is_empty() {
                for k in 1..tree[i].len() {
                    if tree.size(tree[i][0]) < tree.size(tree[i][k]) { tree.e[i].swap(0, k); }
                }
                head[tree[i][0]] = head[i];
            }
            dfs.extend(tree[i].iter().rev());
        }
        
        Self { tree, head, ord, inv }
    }
    
    pub fn ord(&self) -> impl DoubleEndedIterator<Item = usize> { self.ord.iter().cloned() }
    pub fn inv(&self, i: usize) -> usize { self.inv[i] }
    
    pub fn hld_query(&self, mut i: usize, p: usize, pflg: bool) -> impl Iterator<Item = (usize, usize)> {
        std::iter::from_fn(move || {
            if i == !0 { return None; }
            let (hi, mut _res) = (self.head[i], (0, 0));
            if self.head[p] != hi {
                _res = (self.inv[hi], self.inv[i]+1);
                i = self.tree.par(hi);
            } else {
                _res = (self.inv[p] + !pflg as usize, self.inv[i]+1);
                i = !0;
                if _res.0 == _res.1 { return None; }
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
    
    pub fn jump(&self, mut i: usize, j: usize, mut n: usize) -> usize {
        debug_assert!(n <= self.tree.dist(i, j));
        let lca = self.tree.lca(i, j);
        if self.tree.depth(i)-self.tree.depth(lca) < n { (i, n) = (j, self.tree.depth(i)+self.tree.depth(j)-self.tree.depth(lca)*2-n); }
        loop {
            let h = self.head[i];
            let (hx, ix) = (self.inv[h], self.inv[i]);
            if n <= ix-hx { return self.ord[ix-n]; }
            (i, n) = (self.tree.par(h), n-(ix-hx+1));
        }
    }
}



#[cfg(test)]
mod tests {
    use super::*;
    use rand::prelude::*;
    use itertools::Itertools;

    #[test]
    #[allow(non_snake_case)]
    fn hld_all() {
        const TESTCASE: usize = 300;
        let mut rng = rand::rng();

        for t in 0..TESTCASE {
            let N = if t == 0 { 1 } else { rng.random_range(2..50) };
            let mut P = (0..N).collect_vec();
            P.shuffle(&mut rng);
            let mut E = vec![];
            let mut nai_E = vec![vec![]; N];
            for i in 1..N {
                let p = P[rng.random_range(0..i)];
                nai_E[p].push(P[i]);
                nai_E[P[i]].push(p);
                if rng.random_bool(0.5) { E.push((P[i], p)); } else { E.push((p, P[i])); }
            }
            let root = P[0];
            let T = Tree::new(root, E);
            let hld = HLD::new(T);

            // ord / inv bijection & heavy path head check
            let mut seen = vec![false; N];
            for (idx, &v) in hld.ord.iter().enumerate() {
                assert!(!seen[v]);
                seen[v] = true;
                assert_eq!(hld.inv(v), idx);
            }
            for i in 0..N {
                if !hld.tree[i].is_empty() {
                    let heavy = hld.tree[i][0];
                    assert_eq!(hld.head[heavy], hld.head[i]);
                    assert_eq!(hld.inv[heavy], hld.inv[i] + 1);
                }
            }

            // jump & hld_query_path vs naive BFS
            let X = (0..N).map(|_| rng.random_range(0..1u64 << 63)).collect_vec();
            for s in 0..N {
                let mut par = vec![!0; N];
                let mut q = std::collections::VecDeque::from([s]);
                par[s] = s;
                while let Some(u) = q.pop_front() {
                    for &v in &nai_E[u] {
                        if par[v] == !0 {
                            par[v] = u;
                            q.push_back(v);
                        }
                    }
                }

                for g in 0..N {
                    let mut path = vec![];
                    let mut cur = g;
                    while cur != s {
                        path.push(cur);
                        cur = par[cur];
                    }
                    path.push(s);
                    path.reverse();

                    for (step, &expected) in path.iter().enumerate() {
                        assert_eq!(hld.jump(s, g, step), expected);
                    }

                    let expected_xor: u64 = path.iter().map(|&v| X[v]).fold(0, |a, b| a ^ b);
                    let mut got_xor = 0;
                    for (l, r) in hld.hld_query_path(s, g) {
                        for idx in l..r {
                            got_xor ^= X[hld.ord[idx]];
                        }
                    }
                    assert_eq!(got_xor, expected_xor);
                }
            }
        }
    }
}
