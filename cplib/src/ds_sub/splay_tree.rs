#![allow(unsafe_op_in_unsafe_fn)]

use std::{marker::PhantomData, ptr::null_mut};

/// Splay 木に載せるデータ構造・演算
pub trait SplayOp: Sized {
    type V: Copy;

    /// 単位元
    fn id_value() -> Self::V;

    /// 左右の子の値 `l`, `r` をもとに自身 `m` の集約値などを更新する。
    fn update(l: Self::V, m: &mut Self::V, r: Self::V);
}

/// Splay 木のノード
pub struct Node<Op: SplayOp> {
    pub value: Op::V,
    pub sz: usize,
    pub p: *mut Node<Op>,
    pub l: *mut Node<Op>,
    pub r: *mut Node<Op>,
}

fn new_node<Op: SplayOp>(value: Op::V) -> *mut Node<Op> {
    Box::into_raw(Box::new(Node { value, sz: 1, p: null_mut(), l: null_mut(), r: null_mut() }))
}

/// Splay 木の各種操作を提供するゼロサイズ構造体
pub struct Splay<Op: SplayOp>(PhantomData<fn() -> Op>);

impl<Op: SplayOp> Splay<Op> {
    pub fn new() -> *mut Node<Op> { null_mut() }

    /// 部分木のサイズを返す。
    pub fn len(root: *const Node<Op>) -> usize {
        if root.is_null() { 0 } else { unsafe { (*root).sz } }
    }

    /// 部分木が空かどうかを返す。
    pub fn is_empty(root: *const Node<Op>) -> bool {
        root.is_null()
    }

    /// ノードの `sz` と集約値を再計算する。
    unsafe fn update_node(ptr: *mut Node<Op>) {
        let node = &mut *ptr;
        node.sz = 1 + Self::len(node.l) + Self::len(node.r);
        let l_val = if node.l.is_null() {
            Op::id_value()
        } else {
            (*node.l).value
        };
        let r_val = if node.r.is_null() {
            Op::id_value()
        } else {
            (*node.r).value
        };
        Op::update(l_val, &mut node.value, r_val);
    }

    /// ノード `x` を親と回転させる。
    pub unsafe fn rotate(x: *mut Node<Op>) {
        let p = (*x).p;
        let g = (*p).p;
        let is_r = (*p).r == x;
        let b = if is_r { (*x).l } else { (*x).r };

        if is_r {
            (*p).r = b;
            (*x).l = p;
        } else {
            (*p).l = b;
            (*x).r = p;
        }
        if !b.is_null() {
            (*b).p = p;
        }
        (*p).p = x;
        (*x).p = g;

        if !g.is_null() {
            if (*g).l == p {
                (*g).l = x;
            } else {
                (*g).r = x;
            }
        }

        Self::update_node(p);
        Self::update_node(x);
    }

    /// ノード `x` を根になるよう splay 操作を行う。
    pub unsafe fn splay(x: *mut Node<Op>) {
        while !(*x).p.is_null() {
            let p = (*x).p;
            let g = (*p).p;
            if g.is_null() {
                Self::rotate(x);
            } else {
                let is_r_p = (*p).r == x;
                let is_r_g = (*g).r == p;
                if is_r_p == is_r_g {
                    // Zig-zig
                    Self::rotate(p);
                    Self::rotate(x);
                } else {
                    // Zig-zag
                    Self::rotate(x);
                    Self::rotate(x);
                }
            }
        }
    }

    /// `idx` 番目のノードを探し、根に splay して返す。
    pub unsafe fn find_by_index(mut cur: *mut Node<Op>, mut idx: usize) -> *mut Node<Op> {
        assert!(idx < (*cur).sz, "Index out of bounds");
        loop {
            let left_sz = Self::len((*cur).l);
            if idx < left_sz {
                cur = (*cur).l;
            } else if idx == left_sz {
                Self::splay(cur);
                return cur;
            } else {
                idx -= left_sz + 1;
                cur = (*cur).r;
            }
        }
    }

    /// `root` を `[0, at)` と `[at, sz)` に分割してそれぞれの根を返す。
    pub unsafe fn split_at(root: *mut Node<Op>, at: usize) -> (*mut Node<Op>, *mut Node<Op>) {
        if root.is_null() || at == 0 {
            return (null_mut(), root);
        }
        let total = (*root).sz;
        assert!(at <= total, "Split index out of bounds");
        if at == total {
            return (root, null_mut());
        }
        let r_root = Self::find_by_index(root, at);
        let l_root = (*r_root).l;
        (*r_root).l = null_mut();
        if !l_root.is_null() {
            (*l_root).p = null_mut();
        }
        Self::update_node(r_root);
        (l_root, r_root)
    }

    /// 2 つの木 `l` と `r` をマージして新しい根を返す。
    unsafe fn merge_trees(l: *mut Node<Op>, r: *mut Node<Op>) -> *mut Node<Op> {
        if l.is_null() {
            return r;
        }
        if r.is_null() {
            return l;
        }
        let l_root = Self::find_by_index(l, (*l).sz - 1);
        (*l_root).r = r;
        (*r).p = l_root;
        Self::update_node(l_root);
        l_root
    }

    /// `idx` 番目の要素を取得する。
    pub fn get(root: &mut *mut Node<Op>, idx: usize) -> Option<Op::V> {
        if idx >= Self::len(*root) {
            return None;
        }
        *root = unsafe { Self::find_by_index(*root, idx) };
        Some(unsafe { (**root).value })
    }

    /// `idx` 番目の要素に関数 `f` を適用して更新する。
    pub fn set<R>(root: &mut *mut Node<Op>, idx: usize, f: impl FnOnce(&mut Op::V) -> R) -> Option<R> {
        if idx >= Self::len(*root) {
            return None;
        }
        *root = unsafe { Self::find_by_index(*root, idx) };
        let res = f(unsafe { &mut (**root).value });
        unsafe { Self::update_node(*root) };
        Some(res)
    }

    /// `idx` 番目の位置に `value` を挿入する。
    pub fn insert(root: &mut *mut Node<Op>, idx: usize, value: Op::V) {
        assert!(idx <= Self::len(*root), "Insertion index out of bounds");
        let node = new_node(value);
        unsafe {
            let (l, r) = Self::split_at(*root, idx);
            let l_node = Self::merge_trees(l, node);
            *root = Self::merge_trees(l_node, r);
        }
    }

    /// `idx` 番目の要素を削除して返す。
    pub fn remove(root: &mut *mut Node<Op>, idx: usize) -> Op::V {
        assert!(idx < Self::len(*root), "Removal index out of bounds");
        unsafe {
            let (l, mr) = Self::split_at(*root, idx);
            let (m, r) = Self::split_at(mr, 1);
            *root = Self::merge_trees(l, r);
            (*m).value
        }
    }

    /// `at` 番目で木を分割し、`[0, at)` を `*root` に残し、`[at, len)` の根を返す。
    pub fn split(root: &mut *mut Node<Op>, at: usize) -> *mut Node<Op> {
        assert!(at <= Self::len(*root), "Split index out of bounds");
        let (l, r) = unsafe { Self::split_at(*root, at) };
        *root = l;
        r
    }

    /// `*root` の末尾に別の木 `other` を結合する。
    pub fn merge(root: &mut *mut Node<Op>, other: *mut Node<Op>) {
        *root = unsafe { Self::merge_trees(*root, other) };
    }

    /// 半開区間 `[l, r)` の集約値を取得する。
    /// 範囲外の値は `[0, len)` 内に収められ、`l >= r` の場合は `Op::id_value()` を返す。
    pub fn fold(root: &mut *mut Node<Op>, l: usize, r: usize) -> Op::V {
        let len = Self::len(*root);
        let l = l.min(len);
        let r = r.min(len);
        if l >= r {
            return Op::id_value();
        }

        unsafe {
            let (lm, right) = Self::split_at(*root, r);
            let (left, mid) = Self::split_at(lm, l);
            let res = (*mid).value;
            let lm = Self::merge_trees(left, mid);
            *root = Self::merge_trees(lm, right);
            res
        }
    }

    /// 単調な述語 `pred` に対して `pred(&val) == true` を満たす個数（境界インデックス）を返す。
    pub fn partition_point(root: &mut *mut Node<Op>, mut pred: impl FnMut(&Op::V) -> bool) -> usize {
        if root.is_null() {
            return 0;
        }
        let mut cur = *root;
        let mut res = 0;
        let mut last = cur;
        while !cur.is_null() {
            last = cur;
            unsafe {
                if pred(&(*cur).value) {
                    res += Self::len((*cur).l) + 1;
                    cur = (*cur).r;
                } else {
                    cur = (*cur).l;
                }
            }
        }
        unsafe { Self::splay(last) };
        *root = last;
        res
    }

    /// イテレータから平衡な木を $O(N)$ で構築して返す。
    pub fn from_iter(iter: impl IntoIterator<Item = Op::V>) -> *mut Node<Op> {
        let v: Vec<Op::V> = iter.into_iter().collect();
        if v.is_empty() {
            return null_mut();
        }

        unsafe fn build<Op: SplayOp>(slice: &mut [Option<Op::V>]) -> *mut Node<Op> {
            if slice.is_empty() {
                return null_mut();
            }
            let mid = slice.len() / 2;
            let val = slice[mid].take().unwrap();
            let left = build::<Op>(&mut slice[..mid]);
            let right = build::<Op>(&mut slice[mid + 1..]);
            let node = Box::into_raw(Box::new(Node {
                value: val,
                sz: 1,
                p: null_mut(),
                l: left,
                r: right,
            }));
            if !left.is_null() {
                (*left).p = node;
            }
            if !right.is_null() {
                (*right).p = node;
            }
            Splay::<Op>::update_node(node);
            node
        }

        let mut opt_v: Vec<Option<Op::V>> = v.into_iter().map(Some).collect();
        unsafe { build::<Op>(&mut opt_v) }
    }

    /// 木をディープコピーして新しい根を返す。
    pub fn clone_tree(root: *const Node<Op>) -> *mut Node<Op> {
        unsafe fn clone_node<Op: SplayOp>(ptr: *const Node<Op>) -> *mut Node<Op> {
            if ptr.is_null() {
                return null_mut();
            }
            let l = clone_node((*ptr).l);
            let r = clone_node((*ptr).r);
            let node = Box::into_raw(Box::new(Node {
                value: (*ptr).value,
                sz: (*ptr).sz,
                p: null_mut(),
                l,
                r,
            }));
            if !l.is_null() {
                (*l).p = node;
            }
            if !r.is_null() {
                (*r).p = node;
            }
            Splay::<Op>::update_node(node);
            node
        }
        unsafe { clone_node(root) }
    }
}

// -----------------------------------------------------------------------------
// テスト
// -----------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    struct SimpleOp;
    impl SplayOp for SimpleOp {
        type V = i32;
        fn id_value() -> Self::V {
            0
        }
        fn update(_l: Self::V, _m: &mut Self::V, _r: Self::V) {}
    }

    #[test]
    fn test_basic_crud() {
        let mut root: *mut Node<SimpleOp> = null_mut();
        assert!(Splay::<SimpleOp>::is_empty(root));
        assert_eq!(Splay::<SimpleOp>::len(root), 0);

        Splay::<SimpleOp>::insert(&mut root, 0, 10);
        Splay::<SimpleOp>::insert(&mut root, 1, 20);
        Splay::<SimpleOp>::insert(&mut root, 0, 5);
        // [5, 10, 20]
        assert_eq!(Splay::<SimpleOp>::len(root), 3);
        assert_eq!(Splay::<SimpleOp>::get(&mut root, 0), Some(5));
        assert_eq!(Splay::<SimpleOp>::get(&mut root, 1), Some(10));
        assert_eq!(Splay::<SimpleOp>::get(&mut root, 2), Some(20));

        Splay::<SimpleOp>::insert(&mut root, 1, 7);
        // [5, 7, 10, 20]
        assert_eq!(Splay::<SimpleOp>::remove(&mut root, 2), 10);
        // [5, 7, 20]
        assert_eq!(Splay::<SimpleOp>::get(&mut root, 0), Some(5));
        assert_eq!(Splay::<SimpleOp>::get(&mut root, 1), Some(7));
        assert_eq!(Splay::<SimpleOp>::get(&mut root, 2), Some(20));
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    struct SumVal {
        val: i64,
        sum: i64,
    }

    struct SumOp;
    impl SplayOp for SumOp {
        type V = SumVal;
        fn id_value() -> Self::V {
            SumVal { val: 0, sum: 0 }
        }
        fn update(l: Self::V, m: &mut Self::V, r: Self::V) {
            m.sum = m.val + l.sum + r.sum;
        }
    }

    #[test]
    fn test_interval_sum() {
        let mut root = Splay::<SumOp>::from_iter((1..=10).map(|x| SumVal { val: x, sum: x }));

        assert_eq!(Splay::<SumOp>::len(root), 10);
        assert_eq!(Splay::<SumOp>::fold(&mut root, 0, 10).sum, 55);
        assert_eq!(Splay::<SumOp>::fold(&mut root, 0, 5).sum, 15);
        assert_eq!(Splay::<SumOp>::fold(&mut root, 4, 7).sum, 5 + 6 + 7);
        assert_eq!(Splay::<SumOp>::fold(&mut root, 0, 100).sum, 55); // はみ出た場合
        assert_eq!(Splay::<SumOp>::fold(&mut root, 5, 5).sum, 0); // 空区間

        // Update via set
        Splay::<SumOp>::set(&mut root, 0, |v| v.val = 10);
        assert_eq!(Splay::<SumOp>::fold(&mut root, 0, 10).sum, 64);

        Splay::<SumOp>::set(&mut root, 0, |v| v.val = 1);
        assert_eq!(Splay::<SumOp>::fold(&mut root, 0, 10).sum, 55);
    }

    #[test]
    fn test_split_and_merge() {
        let mut root = Splay::<SimpleOp>::from_iter(0..10);
        let right = Splay::<SimpleOp>::split(&mut root, 4);
        assert_eq!(Splay::<SimpleOp>::len(root), 4);
        assert_eq!(Splay::<SimpleOp>::len(right), 6);

        Splay::<SimpleOp>::merge(&mut root, right);
        assert_eq!(Splay::<SimpleOp>::len(root), 10);
        for i in 0..10 {
            assert_eq!(Splay::<SimpleOp>::get(&mut root, i), Some(i as i32));
        }
    }

    #[test]
    fn test_clone() {
        let mut root = Splay::<SimpleOp>::from_iter(0..10);
        let mut cloned = Splay::<SimpleOp>::clone_tree(root);
        assert_eq!(Splay::<SimpleOp>::len(root), Splay::<SimpleOp>::len(cloned));
        for i in 0..10 {
            assert_eq!(Splay::<SimpleOp>::get(&mut root, i), Splay::<SimpleOp>::get(&mut cloned, i));
        }
    }

    #[test]
    fn test_partition_point() {
        let mut root = Splay::<SimpleOp>::from_iter(vec![2, 4, 6, 8, 10]);
        assert_eq!(Splay::<SimpleOp>::partition_point(&mut root, |&v| v < 6), 2);
        assert_eq!(Splay::<SimpleOp>::partition_point(&mut root, |&v| v < 1), 0);
        assert_eq!(Splay::<SimpleOp>::partition_point(&mut root, |&v| v < 11), 5);
    }
}
