use std::fmt::Debug;

/// Operator for [`PersistentSegtree`]
#[allow(unused_variables)]
pub trait PersistentSegtreeOp: Sized {
    type Value: Clone + Debug;
    type Lazy: Clone;
    
    /// `Value` の単位元を返す。
    fn id_value() -> Self::Value;
    
    /// `Value` の積を返す。
    fn prod_value(lhs: &Self::Value, rhs: &Self::Value) -> Self::Value;
    
    /// `value` に `lazy` を作用させる。
    fn act_value(value: &mut Self::Value, lazy: &Self::Lazy) {}
    
    /// `lazy` の上から `ad` を合成させる。
    fn prod_lazy(lazy: &mut Self::Lazy, ad: &Self::Lazy) {}
    
    fn segtree_new(len: usize) -> PersistentSegtree<Self> { PersistentSegtree::new(len) }
}



type Node<Op> = (<Op as PersistentSegtreeOp>::Value, Option<<Op as PersistentSegtreeOp>::Lazy>, [usize; 2]);

pub struct PersistentSegtree<Op: PersistentSegtreeOp> {
    pool: Vec<Node<Op>>,
    depth: usize
}

impl<Op: PersistentSegtreeOp> PersistentSegtree<Op> {
    pub fn new(len: usize) -> Self {
        let depth = (len.max(2)-1).ilog2() as usize + 2;
        PersistentSegtree { pool: vec![], depth }
    }
    
    pub fn inner(&self) -> &Vec<Node<Op>> { &self.pool }
    pub fn len(&self) -> usize { 1 << self.depth-1 }
    
    /// `lazy[idx]` を子に伝搬させる。
    pub fn push(&mut self, idx: usize) {
        if let Some(lazy) = self.pool[idx].1.take() {
            for i in 0..2 {
                let mut t = self.pool[self.pool[idx].2[i]].clone();
                Op::act_value(&mut t.0, &lazy);
                if let Some(l) = &mut t.1 { Op::prod_lazy(l, &lazy); } else { t.1 = Some(lazy.clone()); }
                self.pool[idx].2[i] = self.pool.len();
                self.pool.push(t);
            }
        }
    }
    
    pub fn update(&mut self, idx: usize) {
        let [l, r] = self.pool[idx].2;
        self.pool[idx].0 = Op::prod_value(&self.pool[l].0, &self.pool[r].0);
    }
    
    pub fn extend(&mut self, iter: impl ExactSizeIterator<Item = Op::Value>) -> usize {
        assert!(iter.len() <= self.len());
        let rt = self.pool.len();
        for _ in 0..1<<self.depth { self.pool.push((Op::id_value(), None, [!0, !0])); }
        let p = &mut self.pool[rt..];
        for (i, v) in iter.enumerate() { p[(1<<self.depth-1)+i].0 = v; }
        for i in (1..1<<self.depth-1).rev() {
            p[i].0 = Op::prod_value(&p[2*i].0, &p[2*i+1].0);
            p[i].2 = [rt+2*i, rt+2*i+1];
        }
        rt+1
    }
    
    pub fn get(&mut self, mut root: usize, idx: usize) -> &Op::Value {
        assert!(idx < self.len());
        for d in (0..self.depth-1).rev() {
            self.push(root);
            root = self.pool[root].2[idx>>d & 1];
        }
        &self.pool[root].0
    }
    
    fn _set(&mut self, p: usize, idx: usize, d: usize, f: impl FnOnce(&mut Op::Value)) -> usize {
        if d == 0 {
            let mut t = self.pool[p].clone();
            f(&mut t.0);
            self.pool.push(t);
            return self.pool.len() - 1;
        }
        self.push(p);
        let mut t = self.pool[p].clone();
        let dir = idx >> (d - 1) & 1;
        t.2[dir] = self._set(t.2[dir], idx, d - 1, f);
        let rt = self.pool.len();
        self.pool.push(t);
        self.update(rt);
        rt
    }

    pub fn set(&mut self, root: usize, idx: usize, f: impl FnOnce(&mut Op::Value)) -> usize {
        assert!(idx < self.len());
        self._set(root, idx, self.depth - 1, f)
    }
    
    fn _fold(&mut self, root: usize, l: usize, r: usize, d: usize) -> Op::Value {
        if (l, r) == (0, 1<<d) { return self.pool[root].0.clone(); }
        self.push(root);
        let [cl, cr] = self.pool[root].2;
        let m = 1<<(d-1);
        
        if r <= m {
            self._fold(cl, l, r, d-1)
        } else if m <= l {
            self._fold(cr, l-m, r-m, d-1)
        } else {
            Op::prod_value(&self._fold(cl, l, m, d-1), &self._fold(cr, 0, r-m, d-1))
        }
    }
    
    pub fn fold(&mut self, root: usize, l: usize, mut r: usize) -> Op::Value {
        r = r.min(self.len());
        if r <= l { return Op::id_value(); }
        self._fold(root, l, r, self.depth-1)
    }
    
    fn _apply(&mut self, p: usize, l: usize, r: usize, d: usize, lazy: &Op::Lazy) -> usize {
        if (l, r) == (0, 1<<d) {
            let mut t = self.pool[p].clone();
            Op::act_value(&mut t.0, lazy);
            if let Some(l) = &mut t.1 { Op::prod_lazy(l, lazy); } else { t.1 = Some(lazy.clone()); }
            self.pool.push(t);
            self.pool.len()-1
        } else {
            self.push(p);
            let mut t = self.pool[p].clone();
            let [cl, cr] = self.pool[p].2;
            let m = 1<<d-1;
            if l < m {
                t.2[0] = self._apply(cl, l, r.min(m), d-1, lazy);
            }
            if m < r {
                t.2[1] = self._apply(cr, l.max(m)-m, r-m, d-1, lazy);
            }
            let rt = self.pool.len();
            self.pool.push(t);
            self.update(rt);
            rt
        }
    }
    
    pub fn apply(&mut self, root: usize, l: usize, mut r: usize, lazy: Op::Lazy) -> usize {
        r = r.min(self.len());
        if r <= l { return root; }
        self._apply(root, l, r, self.depth-1, &lazy)
    }
}



#[cfg(test)]
mod tests {
    use super::*;

    struct RangeAddSum;
    impl PersistentSegtreeOp for RangeAddSum {
        type Value = (i64, i64);
        type Lazy = i64;
        fn id_value() -> Self::Value { (0, 0) }
        fn prod_value(l: &Self::Value, r: &Self::Value) -> Self::Value { (l.0 + r.0, l.1 + r.1) }
        fn act_value(v: &mut Self::Value, f: &Self::Lazy) { v.0 += v.1 * f; }
        fn prod_lazy(l: &mut Self::Lazy, r: &Self::Lazy) { *l += r; }
    }

    #[test]
    fn test_set_after_apply() {
        let mut seg = RangeAddSum::segtree_new(4);
        let r0 = seg.extend([(0, 1); 4].into_iter());
        let r1 = seg.apply(r0, 0, 4, 1);
        let r2 = seg.set(r1, 0, |v| v.0 += 10);
        assert_eq!(seg.fold(r0, 0, 4).0, 0);
        assert_eq!(seg.fold(r1, 0, 4).0, 4);
        assert_eq!(seg.fold(r2, 0, 4).0, 14);
        assert_eq!(seg.get(r2, 0).0, 11);
    }
}
