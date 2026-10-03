use std::ops::Index;

use crate::cplib::ds::csr::Edge;

pub struct Tree {
    root: usize,
    par: Vec<usize>,
    order: Vec<usize>,
    e: Edge
}

impl Tree {
    pub fn new(root: usize, edge: &[(usize, usize)]) -> Self {
        let n = edge.len()+1;
        let mut deg = vec![0; n]; // xor linked tree では deg
        let (mut par, mut order, mut e) = (vec![0; n], vec![], Edge { dat: vec![!0; n-1], idx: vec![0; n+2] });
        for &(u, v) in edge { deg[u] += 1; deg[v] += 1; par[u] ^= v; par[v] ^= u; }
        deg[root] += 1;
        for i in 0..n { e.idx[i+2] = e.idx[i+1] + deg[i] - 1; }
        deg[root] = !0;
        
        for mut i in 0..n {
            while deg[i] == 1 {
                let p = par[i];
                deg[i] = !0;
                deg[p] -= 1;
                par[p] ^= i;
                order.push(i);
                e.internal_push(p, i);
                i = p;
            }
        }
        e.idx.pop();
        order.push(root);
        order.reverse();
        
        par[root] = !0;
        Self { root, par, order, e }
    }
    
    pub fn root(&self) -> usize { self.root }
    pub fn par(&self, i: usize) -> usize { self.par[i] }
    pub fn order(&self) -> impl DoubleEndedIterator<Item = &usize> { self.order.iter() }
}

impl Index<usize> for Tree { type Output = [usize]; fn index(&self, i: usize) -> &Self::Output { &self.e[i] } }
