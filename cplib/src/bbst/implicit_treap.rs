//! Implicit Treap (遅延伝搬・区間集約対応平衡二分探索木)

#![allow(unsafe_op_in_unsafe_fn)]

use std::{fmt::Debug, mem::replace, ptr::null_mut};
use crate::cplib::math::internal::rand::rng_u64;

/// Operator for [`ImplicitTreap`]
///
/// `apply` を使用しないなら `id_value`, `prod_value` のみの実装で動く。
#[allow(unused_variables)]
pub trait ImplicitTreapOp: Sized {
    const BEATS: bool = false;

    type Value: Clone;
    type Lazy: Clone;

    fn id_value() -> Self::Value;
    fn prod_value(l: &Self::Value, r: &Self::Value) -> Self::Value;

    fn id_lazy() -> Self::Lazy { unsafe { std::mem::zeroed() } }
    fn prod_lazy(lazy: &mut Self::Lazy, ad: &Self::Lazy) {}

    /// `value` に `lazy` を作用させる。
    fn act(value: &mut Self::Value, lazy: &Self::Lazy) {}

    /// `value` に `lazy` を作用させる。成功した場合は作用させて `true` を返し、失敗した場合は何もせず `false` を返すこと。
    fn act_beats(value: &mut Self::Value, lazy: &Self::Lazy) -> bool { panic!() }

    fn treap_new() -> ImplicitTreap<Self> { ImplicitTreap::new() }
    fn treap_iter(iter: impl IntoIterator<Item = Self::Value>) -> ImplicitTreap<Self> {
        ImplicitTreap::from_iter(iter)
    }
}

/// [`ImplicitTreap`] のノード
pub struct Node<Op: ImplicitTreapOp> {
    pub value: Op::Value,
    pub prod: Op::Value,
    pub lazy: Op::Lazy,
    pub pri: u64,
    pub sz: usize,
    pub l: *mut Node<Op>,
    pub r: *mut Node<Op>,
}

impl<Op: ImplicitTreapOp> Node<Op> {
    pub fn new_ptr(value: Op::Value) -> *mut Self {
        Box::into_raw(Box::new(Self {
            prod: value.clone(),
            value,
            lazy: Op::id_lazy(),
            pri: rng_u64(),
            sz: 1,
            l: null_mut(),
            r: null_mut(),
        }))
    }
}

/// Implicit Treap
///
/// `lazy` には子孫が受ける作用が入る。自身の `value` および部分木集約値 `prod` には既に作用が反映されている。
///
/// # 搭載機能
///
/// - [`Clone`], [`Debug`], [`Default`], [`FromIterator`]
pub struct ImplicitTreap<Op: ImplicitTreapOp> {
    pub root: *mut Node<Op>,
}

impl<Op: ImplicitTreapOp> ImplicitTreap<Op> {
    pub fn new() -> Self { Self { root: null_mut() } }
    pub fn len(&self) -> usize { unsafe { Self::len_node(self.root) } }

    pub fn get(&mut self, mut i: usize) -> &Op::Value {
        assert!(i < self.len());
        unsafe {
            let mut cur = self.root;
            loop {
                Self::push_node(cur);
                let left_sz = Self::len_node((*cur).l);
                if i < left_sz {
                    cur = (*cur).l;
                } else if i == left_sz {
                    return &(*cur).value;
                } else {
                    i -= left_sz + 1;
                    cur = (*cur).r;
                }
            }
        }
    }

    /// `i` 番目の要素を `x` に更新する。
    ///
    /// # Panics
    ///
    /// if not `i < self.len()`
    pub fn set(&mut self, i: usize, x: Op::Value) {
        self.set_with(i, |v| *v = x);
    }

    /// `i` 番目の要素に関数 `f` を適用して更新する。
    ///
    /// # Panics
    ///
    /// if not `i < self.len()`
    pub fn set_with<T>(&mut self, mut i: usize, f: impl FnOnce(&mut Op::Value) -> T) -> T {
        assert!(i < self.len());
        unsafe {
            let mut path = vec![];
            let mut cur = self.root;
            let res = loop {
                Self::push_node(cur);
                path.push(cur);
                let left_sz = Self::len_node((*cur).l);
                if i < left_sz {
                    cur = (*cur).l;
                } else if i == left_sz {
                    break f(&mut (*cur).value);
                } else {
                    i -= left_sz + 1;
                    cur = (*cur).r;
                }
            };
            while let Some(p) = path.pop() { Self::update_node(p); }
            res
        }
    }

    /// `i` 番目の位置に `x` を挿入する。
    ///
    /// # Panics
    ///
    /// if not `i <= self.len()`
    pub fn insert(&mut self, i: usize, x: Op::Value) {
        assert!(i <= self.len());
        unsafe {
            let (l, r) = Self::split_node(self.root, i);
            let m = Node::new_ptr(x);
            self.root = Self::merge_node(Self::merge_node(l, m), r);
        }
    }
    
    /// `i` 番目の要素を削除して返す。
    ///
    /// # Panics
    ///
    /// if not `i < self.len()`
    pub fn remove(&mut self, i: usize) -> Op::Value {
        assert!(i < self.len());
        unsafe {
            let (l, mr) = Self::split_node(self.root, i);
            let (m, r) = Self::split_node(mr, 1);
            self.root = Self::merge_node(l, r);
            Box::from_raw(m).value
        }
    }

    /// `at` 番目で木を分割し、`[0, at)` を `self` に残し、`[at, len)` を返す。
    ///
    /// # Panics
    ///
    /// if not `at <= self.len()`
    pub fn split(&mut self, at: usize) -> Self {
        assert!(at <= self.len());
        unsafe {
            let (l, r) = Self::split_node(self.root, at);
            self.root = l;
            Self { root: r }
        }
    }

    /// `self` の末尾に別の木 `other` を結合する。
    pub fn merge(&mut self, other: Self) {
        unsafe { self.root = Self::merge_node(self.root, other.root); }
    }

    /// 半開区間 `[l, r)` の集約値を返す。
    pub fn fold(&mut self, l: usize, mut r: usize) -> Op::Value {
        r = r.min(self.len());
        if l >= r { return Op::id_value(); }
        unsafe { Self::fold_node(self.root, l, r) }
    }

    /// 半開区間 `[l, r)` に `lazy` を作用させる。
    pub fn apply(&mut self, l: usize, mut r: usize, lazy: Op::Lazy) {
        r = r.min(self.len());
        if l >= r { return; }
        unsafe {
            let (lm, right) = Self::split_node(self.root, r);
            let (left, mid) = Self::split_node(lm, l);
            Self::node_apply(mid, &lazy);
            self.root = Self::merge_node(Self::merge_node(left, mid), right);
        }
    }

    /// `[f(l..r), f(l..r+1)] == [true, false]` である `r` を一つ返す。
    /// ただし `f(l..l) == true`, `f(l..len+1) == false` かつ `f` は単調であるとする（非単調の場合は未定義動作）。
    ///
    /// # Panics
    ///
    /// if not `l <= self.len()`
    pub fn max_right(&mut self, l: usize, f: impl Fn(&Op::Value) -> bool) -> usize {
        let len = self.len();
        assert!(l <= len);
        if l == len { return len; }
        unsafe {
            let (left, mid) = Self::split_node(self.root, l);
            let res = if f(&(*mid).prod) {
                len
            } else {
                let mut cur = mid;
                let mut val = Op::id_value();
                let mut idx = l;
                loop {
                    Self::push_node(cur);
                    if !(*cur).l.is_null() {
                        let tmp = Op::prod_value(&val, &(*(*cur).l).prod);
                        if !f(&tmp) {
                            cur = (*cur).l;
                            continue;
                        }
                        val = tmp;
                        idx += (*(*cur).l).sz;
                    }
                    let tmp = Op::prod_value(&val, &(*cur).value);
                    if !f(&tmp) {
                        break idx;
                    }
                    val = tmp;
                    idx += 1;
                    cur = (*cur).r;
                }
            };
            self.root = Self::merge_node(left, mid);
            res
        }
    }

    /// `[f(l-1..r), f(l..r)] == [false, true]` である `l` を 1 つ返す。
    /// ただし `f(-1..r) == false`, `f(r..r) == true` かつ `f` は単調であるとする（非単調の場合は未定義動作）。
    ///
    /// # Panics
    ///
    /// if not `r <= self.len()`
    pub fn min_left(&mut self, r: usize, f: impl Fn(&Op::Value) -> bool) -> usize {
        assert!(r <= self.len());
        if r == 0 { return 0; }
        unsafe {
            let (mid, right) = Self::split_node(self.root, r);
            let res = if f(&(*mid).prod) {
                0
            } else {
                let mut cur = mid;
                let mut val = Op::id_value();
                let mut idx = r;
                loop {
                    Self::push_node(cur);
                    if !(*cur).r.is_null() {
                        let tmp = Op::prod_value(&(*(*cur).r).prod, &val);
                        if !f(&tmp) {
                            cur = (*cur).r;
                            continue;
                        }
                        val = tmp;
                        idx -= (*(*cur).r).sz;
                    }
                    let tmp = Op::prod_value(&(*cur).value, &val);
                    if !f(&tmp) {
                        break idx;
                    }
                    val = tmp;
                    idx -= 1;
                    cur = (*cur).l;
                }
            };
            self.root = Self::merge_node(mid, right);
            res
        }
    }

    /// 全要素の遅延を伝搬し、`Vec` として返す。
    pub fn to_vec(&mut self) -> Vec<Op::Value> {
        let mut res = Vec::with_capacity(self.len());
        unsafe fn collect<Op: ImplicitTreapOp>(ptr: *mut Node<Op>, out: &mut Vec<Op::Value>) {
            if ptr.is_null() { return; }
            ImplicitTreap::<Op>::push_node(ptr);
            collect((*ptr).l, out);
            out.push((*ptr).value.clone());
            collect((*ptr).r, out);
        }
        unsafe { collect(self.root, &mut res) };
        res
    }

    // -------------------------------------------------------------------------
    // 内部の生ポインタ操作
    // -------------------------------------------------------------------------

    pub unsafe fn len_node(ptr: *const Node<Op>) -> usize {
        if ptr.is_null() { 0 } else { (*ptr).sz }
    }

    /// `ptr` に `lazy` を作用させる。
    pub unsafe fn node_apply(ptr: *mut Node<Op>, lazy: &Op::Lazy) {
        if ptr.is_null() { return; }
        let node = &mut *ptr;
        Op::prod_lazy(&mut node.lazy, lazy);
        if !Op::BEATS {
            Op::act(&mut node.value, lazy);
            Op::act(&mut node.prod, lazy);
        } else {
            if !Op::act_beats(&mut node.value, lazy) {
                Op::act(&mut node.value, lazy);
            }
            if !Op::act_beats(&mut node.prod, lazy) {
                Self::push_node(ptr);
                Self::update_node(ptr);
            }
        }
    }

    /// `ptr` の子に `lazy` を作用・伝搬させる。
    pub unsafe fn push_node(ptr: *mut Node<Op>) {
        if std::mem::size_of::<Op::Lazy>() == 0 || ptr.is_null() { return; }
        let node = &mut *ptr;
        let lazy = replace(&mut node.lazy, Op::id_lazy());
        if !node.l.is_null() { Self::node_apply(node.l, &lazy); }
        if !node.r.is_null() { Self::node_apply(node.r, &lazy); }
    }

    /// `ptr` のサイズと集約値を子から再計算する。
    pub unsafe fn update_node(ptr: *mut Node<Op>) {
        let node = &mut *ptr;
        let mut sz = 1;
        let mut prod = if node.l.is_null() {
            node.value.clone()
        } else {
            sz += (*node.l).sz;
            Op::prod_value(&(*node.l).prod, &node.value)
        };
        if !node.r.is_null() {
            sz += (*node.r).sz;
            prod = Op::prod_value(&prod, &(*node.r).prod);
        }
        node.sz = sz;
        node.prod = prod;
    }

    /// `root` を `[0, at)` と `[at, sz)` に分割してそれぞれの根を返す。
    pub unsafe fn split_node(root: *mut Node<Op>, at: usize) -> (*mut Node<Op>, *mut Node<Op>) {
        if root.is_null() { return (null_mut(), null_mut()); }
        if at == 0 { return (null_mut(), root); }
        if at >= (*root).sz { return (root, null_mut()); }
        Self::push_node(root);
        let left_sz = Self::len_node((*root).l);
        if at <= left_sz {
            let (l, r) = Self::split_node((*root).l, at);
            (*root).l = r;
            Self::update_node(root);
            (l, root)
        } else {
            let (l, r) = Self::split_node((*root).r, at - left_sz - 1);
            (*root).r = l;
            Self::update_node(root);
            (root, r)
        }
    }

    /// 2 つの木 `l` と `r` をマージして新しい根を返す。
    pub unsafe fn merge_node(l: *mut Node<Op>, r: *mut Node<Op>) -> *mut Node<Op> {
        if l.is_null() { return r; } else if r.is_null() { return l; }
        if (*l).pri > (*r).pri {
            Self::push_node(l);
            (*l).r = Self::merge_node((*l).r, r);
            Self::update_node(l);
            l
        } else {
            Self::push_node(r);
            (*r).l = Self::merge_node(l, (*r).l);
            Self::update_node(r);
            r
        }
    }

    unsafe fn fold_node(ptr: *mut Node<Op>, l: usize, r: usize) -> Op::Value {
        if l == 0 && r == (*ptr).sz {
            return (*ptr).prod.clone();
        }
        Self::push_node(ptr);
        let left_sz = Self::len_node((*ptr).l);
        if r <= left_sz {
            Self::fold_node((*ptr).l, l, r)
        } else if l > left_sz {
            Self::fold_node((*ptr).r, l - left_sz - 1, r - left_sz - 1)
        } else {
            let mut res = (*ptr).value.clone();
            if l < left_sz {
                res = Op::prod_value(&Self::fold_node((*ptr).l, l, left_sz), &res);
            }
            if left_sz + 1 < r {
                res = Op::prod_value(&res, &Self::fold_node((*ptr).r, 0, r - left_sz - 1));
            }
            res
        }
    }

    unsafe fn clone_node(ptr: *const Node<Op>) -> *mut Node<Op> {
        if ptr.is_null() { return null_mut(); }
        let l = Self::clone_node((*ptr).l);
        let r = Self::clone_node((*ptr).r);
        Box::into_raw(Box::new(Node {
            value: (*ptr).value.clone(),
            prod: (*ptr).prod.clone(),
            lazy: (*ptr).lazy.clone(),
            pri: (*ptr).pri,
            sz: (*ptr).sz,
            l,
            r,
        }))
    }
}

impl<Op: ImplicitTreapOp> Clone for ImplicitTreap<Op> {
    fn clone(&self) -> Self {
        Self { root: unsafe { Self::clone_node(self.root) } }
    }
}

impl<Op: ImplicitTreapOp> FromIterator<Op::Value> for ImplicitTreap<Op> {
    fn from_iter<T: IntoIterator<Item = Op::Value>>(iter: T) -> Self {
        let mut t = Self::new();
        for v in iter { t.insert(t.len(), v); }
        t
    }
}

impl<Op: ImplicitTreapOp> Debug for ImplicitTreap<Op> where Op::Value: Debug {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.clone().to_vec())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct RangeAddRangeSum;
    impl ImplicitTreapOp for RangeAddRangeSum {
        type Value = (i64, i64); // (sum, len)
        type Lazy = i64;

        fn id_value() -> Self::Value {
            (0, 0)
        }
        fn prod_value(l: &Self::Value, r: &Self::Value) -> Self::Value {
            (l.0 + r.0, l.1 + r.1)
        }
        fn id_lazy() -> Self::Lazy {
            0
        }
        fn prod_lazy(lazy: &mut Self::Lazy, ad: &Self::Lazy) {
            *lazy += *ad;
        }
        fn act(value: &mut Self::Value, lazy: &Self::Lazy) {
            value.0 += *lazy * value.1;
        }
    }

    struct NonCommutativeAffine;
    impl ImplicitTreapOp for NonCommutativeAffine {
        type Value = (i64, i64); // f(x) = a * x + b
        type Lazy = ();

        fn id_value() -> Self::Value {
            (1, 0)
        }
        fn prod_value(l: &Self::Value, r: &Self::Value) -> Self::Value {
            // r(l(x)) = r.0 * (l.0 * x + l.1) + r.1
            (r.0 * l.0, r.0 * l.1 + r.1)
        }
    }

    #[test]
    fn test_basic_ops() {
        let mut treap = RangeAddRangeSum::treap_new();
        assert_eq!(treap.len(), 0);

        treap.insert(0, (10, 1));
        treap.insert(1, (20, 1));
        treap.insert(1, (15, 1));
        // [10, 15, 20]
        assert_eq!(treap.len(), 3);
        assert_eq!(*treap.get(0), (10, 1));
        assert_eq!(*treap.get(1), (15, 1));
        assert_eq!(*treap.get(2), (20, 1));

        assert_eq!(treap.fold(0, 3), (45, 3));
        assert_eq!(treap.fold(1, 3), (35, 2));

        treap.apply(0, 2, 5);
        // [15, 20, 20]
        assert_eq!(*treap.get(0), (15, 1));
        assert_eq!(*treap.get(1), (20, 1));
        assert_eq!(*treap.get(2), (20, 1));
        assert_eq!(treap.fold(0, 3), (55, 3));

        let removed = treap.remove(1);
        assert_eq!(removed, (20, 1));
        // [15, 20]
        assert_eq!(treap.len(), 2);
        assert_eq!(treap.fold(0, 2), (35, 2));
    }

    #[test]
    fn test_non_commutative_and_split_merge() {
        let mut treap = NonCommutativeAffine::treap_iter(vec![(2, 1), (3, 2), (4, 3), (5, 4)]);
        assert_eq!(treap.len(), 4);

        let expected = NonCommutativeAffine::prod_value(
            &NonCommutativeAffine::prod_value(&(2, 1), &(3, 2)),
            &NonCommutativeAffine::prod_value(&(4, 3), &(5, 4)),
        );
        assert_eq!(treap.fold(0, 4), expected);

        let right = treap.split(2);
        assert_eq!(treap.len(), 2);
        assert_eq!(right.len(), 2);
        assert_eq!(treap.fold(0, 2), NonCommutativeAffine::prod_value(&(2, 1), &(3, 2)));
        let mut right = right;
        assert_eq!(right.fold(0, 2), NonCommutativeAffine::prod_value(&(4, 3), &(5, 4)));

        treap.merge(right);
        assert_eq!(treap.len(), 4);
        assert_eq!(treap.fold(0, 4), expected);
    }

    #[test]
    fn test_max_right_min_left() {
        let mut treap = RangeAddRangeSum::treap_iter((1..=10).map(|x| (x, 1)));
        // [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]
        // prefix sums from index 2 (val=3):
        // r=2: 0
        // r=3: 3
        // r=4: 3+4=7
        // r=5: 3+4+5=12
        assert_eq!(treap.max_right(2, |&(s, _)| s <= 10), 4);
        assert_eq!(treap.max_right(2, |&(s, _)| s <= 12), 5);
        assert_eq!(treap.max_right(2, |&(s, _)| s <= 100), 10);

        // suffix sums to index 5 (elements 1, 2, 3, 4, 5):
        // l=5: 0
        // l=4: 5
        // l=3: 4+5=9
        // l=2: 3+4+5=12
        assert_eq!(treap.min_left(5, |&(s, _)| s <= 10), 3);
        assert_eq!(treap.min_left(5, |&(s, _)| s <= 12), 2);
        assert_eq!(treap.min_left(5, |&(s, _)| s <= 100), 0);
    }
}
