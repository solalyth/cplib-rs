/// Union Find (union by size, path compression)
/// 
/// # 搭載機能
/// 
/// - `Clone`, `Debug`
pub struct UnionFind {
    par: Vec<usize>,
    size: Vec<usize>,
}

impl UnionFind {
    pub fn new(len: usize) -> Self {
        UnionFind { par: (0..len).collect(), size: vec![1; len] }
    }
    
    pub fn clear(&mut self) {
        for i in 0..self.len() {
            self.par[i] = i;
            self.size[i] = 1;
        }
    }
    
    pub fn len(&self) -> usize { self.par.len() }
    
    pub fn leader(&mut self, i: usize) -> usize {
        loop {
            let p = self.par[i];
            let g = self.par[p];
            if p == g { return g; }
            self.par[i] = g;
        }
    }
    
    pub fn size(&mut self, mut i: usize) -> usize { i = self.leader(i); self.size[i] }
    pub fn is_same(&mut self, i: usize, j: usize) -> bool { self.leader(i) == self.leader(j) }
    
    /// 辺を追加する。返り値 `(new, old)` はそれぞれの leader である。
    /// 
    /// - 新たにマージされたとき `(new, old)`
    /// - 元々連結であったとき `(new, !0)`
    /// 
    /// 操作前について `size[old] <= size[new]` が保証される。
    pub fn merge(&mut self, i: usize, j: usize) -> (usize, usize) {
        let (mut old, mut new) = (self.leader(i), self.leader(j));
        if old == new { return (old, !0); }
        if !(self.size[old] <= self.size[new]) { (old, new) = (new, old); }
        self.par[old] = new;
        self.size[new] += self.size[old];
        (new, old)
    }
    
    /// `res[i] = { j | leader(j) == i }`
    pub fn groups(&mut self) -> Vec<Vec<usize>> {
        let mut res = vec![vec![]; self.len()];
        for i in 0..self.len() { res[self.leader(i)].push(i); }
        res
    }
    
    pub fn leaders(&self) -> Vec<usize> {
        (0..self.len()).filter(|&i| self.par[i] == i).collect()
    }
}

impl Clone for UnionFind {
    fn clone(&self) -> Self {
        Self { par: self.par.clone(), size: self.size.clone() }
    }
}

use std::fmt::*;
impl Debug for UnionFind {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let mut s = String::new();
        for g in self.clone().groups() { if !g.is_empty() { s += &format!("{g:?}, "); } }
        if s.len() >= 2 {
            write!(f, "[ {} ]", &s[..s.len()-2])
        } else {
            write!(f, "[ ]")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_unionfind() {
        let mut uf = UnionFind::new(5);
        assert_eq!(uf.len(), 5);
        assert!(!uf.is_same(0, 1));
        assert_eq!(uf.size(0), 1);

        let (new, old) = uf.merge(0, 1);
        assert_eq!((new, old), (1, 0));
        assert!(uf.is_same(0, 1));
        assert_eq!(uf.size(0), 2);
        assert_eq!(uf.size(1), 2);

        let (new, old) = uf.merge(0, 1);
        assert_eq!((new, old), (1, !0));

        let (new, old) = uf.merge(2, 1);
        assert_eq!((new, old), (1, 2));
        assert_eq!(uf.size(2), 3);

        assert_eq!(uf.leaders(), vec![1, 3, 4]);
        let groups = uf.groups();
        assert_eq!(groups[1], vec![0, 1, 2]);
        assert_eq!(groups[3], vec![3]);
        assert_eq!(groups[4], vec![4]);

        uf.clear();
        assert!(!uf.is_same(0, 1));
        assert_eq!(uf.leaders(), vec![0, 1, 2, 3, 4]);

        let empty = UnionFind::new(0);
        assert_eq!(format!("{empty:?}"), "[ ]");
    }
}
