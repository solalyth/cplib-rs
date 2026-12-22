/// Rollback Union Find (union by size)
/// 
/// 経路圧縮は行わず、Union by Size のみを行う。
/// 
/// # 搭載機能
/// 
/// - `Clone`, `Debug`
pub struct RollbackUnionFind {
    par: Vec<usize>,
    size: Vec<usize>,
    hist: Vec<(usize, usize)>, // (new, old) を記録、マージされなかった場合は (!0, !0)
}

impl RollbackUnionFind {
    pub fn new(len: usize) -> Self {
        RollbackUnionFind {
            par: (0..len).collect(),
            size: vec![1; len],
            hist: vec![]
        }
    }
    
    pub fn clear(&mut self) {
        for i in 0..self.len() {
            self.par[i] = i;
            self.size[i] = 1;
        }
        self.hist.clear();
    }
    
    pub fn len(&self) -> usize { self.par.len() }
    
    pub fn leader(&self, mut i: usize) -> usize {
        while self.par[i] != i { i = self.par[i]; } i
    }
    
    pub fn size(&self, i: usize) -> usize {
        self.size[self.leader(i)]
    }
    
    pub fn is_same(&self, i: usize, j: usize) -> bool {
        self.leader(i) == self.leader(j)
    }
    
    /// 辺を追加する。返り値 `(new, old)` はそれぞれの leader である。
    /// 
    /// - 新たにマージされたとき `(new, old)`
    /// - 元々連結であったとき `(new, !0)`
    /// 
    /// 操作前について `size[old] <= size[new]` が保証される。
    pub fn merge(&mut self, i: usize, j: usize) -> (usize, usize) {
        let mut old = self.leader(i);
        let mut new = self.leader(j);
        
        if old == new {
            self.hist.push((!0, !0));
            return (old, !0);
        }
        
        if self.size[old] > self.size[new] {
            (old, new) = (new, old);
        }
        
        self.hist.push((new, old));
        self.par[old] = new;
        self.size[new] += self.size[old];
        
        (new, old)
    }
    
    /// 1回の merge 操作を取り消す。
    pub fn undo(&mut self) {
        let (new, old) = self.hist.pop().unwrap();
        if new != !0 && old != !0 {
            self.size[new] -= self.size[old];
            self.par[old] = old;
        }
    }
    
    /// 指定した状態まで操作を取り消す。
    pub fn rollback(&mut self, state: usize) {
        assert!(state <= self.hist.len());
        while self.hist.len() > state {
            self.undo();
        }
    }
    
    /// `res[i] = { j | leader(j) == i }`
    pub fn groups(&self) -> Vec<Vec<usize>> {
        let mut res = vec![vec![]; self.len()];
        for i in 0..self.len() { res[self.leader(i)].push(i); }
        res
    }
    
    pub fn leaders(&self) -> Vec<usize> {
        (0..self.len()).filter(|&i| self.par[i] == i).collect()
    }
}

impl Clone for RollbackUnionFind {
    fn clone(&self) -> Self {
        Self {
            par: self.par.clone(),
            size: self.size.clone(),
            hist: self.hist.clone()
        }
    }
}

use std::fmt::*;
impl Debug for RollbackUnionFind {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let mut s = String::new();
        for g in self.groups() {
            if !g.is_empty() { s += &format!("{g:?}, "); }
        }
        if s.len() >= 2 {
            write!(f, "[ {} ]", &s[..s.len()-2])
        } else {
            write!(f, "[ ]")
        }
    }
}
