//! Splay Tree (遅延伝搬・区間集約・区間反転対応平衡二分探索木)

#![allow(unsafe_op_in_unsafe_fn)]

use std::{fmt::Debug, mem::{replace, swap}, ptr::null_mut};

/// Operator for [`SplayTree`]
///
/// `apply` を使用しないなら `id_value`, `prod_value` のみの実装で動く。
#[allow(unused_variables)]
pub trait SplayTreeOp: Sized {
    const BEATS: bool = false;

    type Value: Clone;
    /// `Lazy` が ZST (`size_of == 0`) のときは遅延伝搬を行わない仕様。
    type Lazy: Clone;

    fn id_value() -> Self::Value;
    fn prod_value(l: &Self::Value, r: &Self::Value) -> Self::Value;

    /// 区間反転時に集約値 `prod` を反転させる。可換なモノイドなら実装不要。
    fn rev_value(value: &mut Self::Value) {}

    fn id_lazy() -> Self::Lazy { unsafe { std::mem::zeroed() } }
    fn prod_lazy(lazy: &mut Self::Lazy, ad: &Self::Lazy) {}

    /// `value` に `lazy` を作用させる。
    fn act(value: &mut Self::Value, lazy: &Self::Lazy) {}

    /// `value` に `lazy` を作用させる。成功した場合は作用させて `true` を返し、失敗した場合は何もせず `false` を返すこと。
    fn act_beats(value: &mut Self::Value, lazy: &Self::Lazy) -> bool { panic!() }

    fn splay_new() -> SplayTree<Self> { SplayTree::new() }
    fn splay_iter(iter: impl IntoIterator<Item = Self::Value>) -> SplayTree<Self> {
        SplayTree::from_iter(iter)
    }
}

/// [`SplayTree`] のノード
pub struct Node<Op: SplayTreeOp> {
    pub value: Op::Value,
    pub prod: Op::Value,
    pub lazy: Op::Lazy,
    pub has_lazy: bool,
    pub rev: bool,
    pub sz: usize,
    pub p: *mut Node<Op>,
    pub l: *mut Node<Op>,
    pub r: *mut Node<Op>,
}

impl<Op: SplayTreeOp> Node<Op> {
    pub fn new_ptr(value: Op::Value) -> *mut Self {
        Box::into_raw(Box::new(Self {
            prod: value.clone(),
            value,
            lazy: Op::id_lazy(),
            has_lazy: false,
            rev: false,
            sz: 1,
            p: null_mut(),
            l: null_mut(),
            r: null_mut(),
        }))
    }
}

/// Splay Tree
///
/// `lazy`, `rev` には子孫が受ける作用が入る。自身の `value` および部分木集約値 `prod` には既に作用が反映されている。
///
/// # 搭載機能
///
/// - [`Clone`], [`Debug`], [`Default`], [`FromIterator`], [`Drop`]
pub struct SplayTree<Op: SplayTreeOp> {
    pub root: *mut Node<Op>,
}

impl<Op: SplayTreeOp> SplayTree<Op> {
    pub fn new() -> Self { Self { root: null_mut() } }
    pub fn len(&self) -> usize { unsafe { Self::len_node(self.root) } }
    pub fn is_empty(&self) -> bool { self.root.is_null() }

    pub fn get(&mut self, i: usize) -> &Op::Value {
        assert!(i < self.len());
        unsafe {
            self.root = Self::kth_node(self.root, i);
            &(*self.root).value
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
    pub fn set_with<T>(&mut self, i: usize, f: impl FnOnce(&mut Op::Value) -> T) -> T {
        assert!(i < self.len());
        unsafe {
            self.root = Self::kth_node(self.root, i);
            let res = f(&mut (*self.root).value);
            Self::update_node(self.root);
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
            (*m).l = l;
            (*m).r = r;
            if !l.is_null() { (*l).p = m; }
            if !r.is_null() { (*r).p = m; }
            Self::update_node(m);
            self.root = m;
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
            let m = Self::kth_node(self.root, i);
            let l = (*m).l;
            let r = (*m).r;
            if !l.is_null() { (*l).p = null_mut(); }
            if !r.is_null() { (*r).p = null_mut(); }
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
    pub fn merge(&mut self, mut other: Self) {
        let r = replace(&mut other.root, null_mut());
        unsafe { self.root = Self::merge_node(self.root, r); }
    }

    /// 半開区間 `[l, r)` の集約値を返す。
    pub fn fold(&mut self, l: usize, mut r: usize) -> Op::Value {
        r = r.min(self.len());
        if l >= r { return Op::id_value(); }
        unsafe { self.with_range(l, r, false, |mid| (*mid).prod.clone()) }
    }

    /// 半開区間 `[l, r)` に `lazy` を作用させる。
    pub fn apply(&mut self, l: usize, mut r: usize, lazy: Op::Lazy) {
        r = r.min(self.len());
        if l >= r { return; }
        unsafe { self.with_range(l, r, true, |mid| Self::node_apply(mid, &lazy)) }
    }

    /// 半開区間 `[l, r)` を反転させる。
    pub fn reverse(&mut self, l: usize, mut r: usize) {
        r = r.min(self.len());
        if l >= r { return; }
        unsafe { self.with_range(l, r, true, |mid| Self::node_reverse(mid)) }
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
            let (res, mid) = if f(&(*mid).prod) {
                (len, mid)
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
                        break;
                    }
                    val = tmp;
                    idx += 1;
                    cur = (*cur).r;
                }
                Self::splay_pushed(cur);
                (idx, cur)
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
            let (res, mid) = if f(&(*mid).prod) {
                (0, mid)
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
                        break;
                    }
                    val = tmp;
                    idx -= 1;
                    cur = (*cur).l;
                }
                Self::splay_pushed(cur);
                (idx, cur)
            };
            self.root = Self::merge_node(mid, right);
            res
        }
    }

    /// 全要素の遅延を伝搬し、`Vec` として返す。
    pub fn to_vec(&mut self) -> Vec<Op::Value> {
        let mut res = Vec::with_capacity(self.len());
        unsafe {
            let mut stk = vec![];
            let mut cur = self.root;
            while !cur.is_null() || !stk.is_empty() {
                while !cur.is_null() {
                    Self::push_node(cur);
                    stk.push(cur);
                    cur = (*cur).l;
                }
                let node = stk.pop().unwrap();
                res.push((*node).value.clone());
                cur = (*node).r;
            }
        }
        res
    }

    // -------------------------------------------------------------------------
    // 内部の生ポインタ操作
    // -------------------------------------------------------------------------

    pub unsafe fn len_node(ptr: *const Node<Op>) -> usize {
        if ptr.is_null() { 0 } else { (*ptr).sz }
    }

    /// `ptr` の部分木を反転させる。
    pub unsafe fn node_reverse(ptr: *mut Node<Op>) {
        if ptr.is_null() { return; }
        let node = &mut *ptr;
        node.rev ^= true;
        swap(&mut node.l, &mut node.r);
        Op::rev_value(&mut node.prod);
    }

    /// `ptr` に `lazy` を作用させる。
    pub unsafe fn node_apply(ptr: *mut Node<Op>, lazy: &Op::Lazy) {
        if ptr.is_null() { return; }
        let node = &mut *ptr;
        Op::prod_lazy(&mut node.lazy, lazy);
        node.has_lazy = true;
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

    /// `ptr` の子に `rev` と `lazy` を作用・伝搬させる。
    pub unsafe fn push_node(ptr: *mut Node<Op>) {
        if ptr.is_null() { return; }
        let node = &mut *ptr;
        if node.rev {
            node.rev = false;
            if !node.l.is_null() { Self::node_reverse(node.l); }
            if !node.r.is_null() { Self::node_reverse(node.r); }
        }
        if std::mem::size_of::<Op::Lazy>() != 0 && node.has_lazy {
            node.has_lazy = false;
            let lazy = replace(&mut node.lazy, Op::id_lazy());
            if !node.l.is_null() { Self::node_apply(node.l, &lazy); }
            if !node.r.is_null() { Self::node_apply(node.r, &lazy); }
        }
    }

    /// 根から `ptr` までの経路上の遅延をトップダウンに伝搬させる。
    pub unsafe fn push_from_root(mut ptr: *mut Node<Op>) {
        let mut path = vec![];
        while !ptr.is_null() {
            path.push(ptr);
            ptr = (*ptr).p;
        }
        while let Some(u) = path.pop() {
            Self::push_node(u);
        }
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

    /// ノード `x` を親と回転させる（`g`, `p`, `x` は伝搬済みであること）。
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
        if !b.is_null() { (*b).p = p; }
        (*p).p = x;
        (*x).p = g;

        if !g.is_null() {
            if (*g).l == p { (*g).l = x; } else { (*g).r = x; }
        }

        Self::update_node(p);
        Self::update_node(x);
    }

    /// 祖先および自身が伝搬済みのノード `x` を根まで splay する。
    unsafe fn splay_pushed(x: *mut Node<Op>) {
        while !(*x).p.is_null() {
            let p = (*x).p;
            let g = (*p).p;
            if g.is_null() {
                Self::rotate(x);
            } else if ((*p).r == x) == ((*g).r == p) {
                Self::rotate(p);
                Self::rotate(x);
            } else {
                Self::rotate(x);
                Self::rotate(x);
            }
        }
    }

    /// ノード `x` を根になるよう splay する。
    pub unsafe fn splay(x: *mut Node<Op>) {
        if x.is_null() { return; }
        Self::push_from_root(x);
        Self::splay_pushed(x);
    }

    /// `k` 番目のノードを探し、根に splay して返す。
    pub unsafe fn kth_node(mut cur: *mut Node<Op>, mut k: usize) -> *mut Node<Op> {
        debug_assert!(!cur.is_null() && k < (*cur).sz);
        loop {
            Self::push_node(cur);
            let left_sz = Self::len_node((*cur).l);
            if k < left_sz {
                cur = (*cur).l;
            } else if k == left_sz {
                Self::splay_pushed(cur);
                return cur;
            } else {
                k -= left_sz + 1;
                cur = (*cur).r;
            }
        }
    }

    /// `root` を `[0, at)` と `[at, sz)` に分割してそれぞれの根を返す。
    pub unsafe fn split_node(root: *mut Node<Op>, at: usize) -> (*mut Node<Op>, *mut Node<Op>) {
        if root.is_null() || at == 0 { return (null_mut(), root); }
        if at >= (*root).sz { return (root, null_mut()); }
        let r = Self::kth_node(root, at);
        let l = (*r).l;
        (*r).l = null_mut();
        if !l.is_null() { (*l).p = null_mut(); }
        Self::update_node(r);
        (l, r)
    }

    /// 2 つの木 `l` と `r` をマージして新しい根を返す。
    pub unsafe fn merge_node(l: *mut Node<Op>, r: *mut Node<Op>) -> *mut Node<Op> {
        if l.is_null() { return r; } else if r.is_null() { return l; }
        let l = Self::kth_node(l, (*l).sz - 1);
        (*l).r = r;
        (*r).p = l;
        Self::update_node(l);
        l
    }

    unsafe fn with_range<R>(&mut self, l: usize, r: usize, mutate: bool, f: impl FnOnce(*mut Node<Op>) -> R) -> R {
        let len = self.len();
        if l == 0 && r == len {
            f(self.root)
        } else if l == 0 {
            self.root = Self::kth_node(self.root, r);
            let res = f((*self.root).l);
            if mutate { Self::update_node(self.root); }
            res
        } else if r == len {
            self.root = Self::kth_node(self.root, l - 1);
            let res = f((*self.root).r);
            if mutate { Self::update_node(self.root); }
            res
        } else {
            self.root = Self::kth_node(self.root, l - 1);
            let right = (*self.root).r;
            (*right).p = null_mut();
            let right = Self::kth_node(right, r - l);
            (*self.root).r = right;
            (*right).p = self.root;
            let res = f((*right).l);
            if mutate {
                Self::update_node(right);
                Self::update_node(self.root);
            }
            res
        }
    }

    unsafe fn clone_node(root: *const Node<Op>) -> *mut Node<Op> {
        if root.is_null() { return null_mut(); }
        let copy_one = |src: *const Node<Op>, p: *mut Node<Op>| {
            Box::into_raw(Box::new(Node {
                value: (*src).value.clone(),
                prod: (*src).prod.clone(),
                lazy: (*src).lazy.clone(),
                has_lazy: (*src).has_lazy,
                rev: (*src).rev,
                sz: (*src).sz,
                p,
                l: null_mut(),
                r: null_mut(),
            }))
        };
        let new_root = copy_one(root, null_mut());
        let mut stk = vec![(root, new_root)];
        while let Some((src, dst)) = stk.pop() {
            if !(*src).l.is_null() {
                let dl = copy_one((*src).l, dst);
                (*dst).l = dl;
                stk.push(((*src).l, dl));
            }
            if !(*src).r.is_null() {
                let dr = copy_one((*src).r, dst);
                (*dst).r = dr;
                stk.push(((*src).r, dr));
            }
        }
        new_root
    }
}

impl<Op: SplayTreeOp> Default for SplayTree<Op> {
    fn default() -> Self { Self::new() }
}

impl<Op: SplayTreeOp> Clone for SplayTree<Op> {
    fn clone(&self) -> Self {
        Self { root: unsafe { Self::clone_node(self.root) } }
    }
}

impl<Op: SplayTreeOp> FromIterator<Op::Value> for SplayTree<Op> {
    fn from_iter<T: IntoIterator<Item = Op::Value>>(iter: T) -> Self {
        let mut v: Vec<Option<Op::Value>> = iter.into_iter().map(Some).collect();
        unsafe fn build<Op: SplayTreeOp>(slice: &mut [Option<Op::Value>]) -> *mut Node<Op> {
            if slice.is_empty() { return null_mut(); }
            let mid = slice.len() / 2;
            let node = Node::new_ptr(slice[mid].take().unwrap());
            let l = build::<Op>(&mut slice[..mid]);
            let r = build::<Op>(&mut slice[mid + 1..]);
            (*node).l = l;
            (*node).r = r;
            if !l.is_null() { (*l).p = node; }
            if !r.is_null() { (*r).p = node; }
            SplayTree::<Op>::update_node(node);
            node
        }
        Self { root: unsafe { build::<Op>(&mut v) } }
    }
}

impl<Op: SplayTreeOp> Debug for SplayTree<Op> where Op::Value: Debug {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.clone().to_vec())
    }
}

impl<Op: SplayTreeOp> Drop for SplayTree<Op> {
    fn drop(&mut self) {
        unsafe {
            let mut cur = self.root;
            while !cur.is_null() {
                if !(*cur).l.is_null() {
                    let l = (*cur).l;
                    (*cur).l = (*l).r;
                    (*l).r = cur;
                    cur = l;
                } else {
                    let r = (*cur).r;
                    drop(Box::from_raw(cur));
                    cur = r;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::prelude::*;

    struct RangeAddRangeSum;
    impl SplayTreeOp for RangeAddRangeSum {
        type Value = (i64, i64); // (sum, len)
        type Lazy = i64;

        fn id_value() -> Self::Value { (0, 0) }
        fn prod_value(l: &Self::Value, r: &Self::Value) -> Self::Value { (l.0 + r.0, l.1 + r.1) }
        fn id_lazy() -> Self::Lazy { 0 }
        fn prod_lazy(lazy: &mut Self::Lazy, ad: &Self::Lazy) { *lazy += *ad; }
        fn act(value: &mut Self::Value, lazy: &Self::Lazy) { value.0 += *lazy * value.1; }
    }

    struct NonCommutativeAffine;
    impl SplayTreeOp for NonCommutativeAffine {
        // ((a, b), (ra, rb)): forward and reversed composition
        type Value = ((i64, i64), (i64, i64));
        type Lazy = ();

        fn id_value() -> Self::Value { ((1, 0), (1, 0)) }
        fn prod_value(l: &Self::Value, r: &Self::Value) -> Self::Value {
            let comp = |f: (i64, i64), g: (i64, i64)| (g.0 * f.0, g.0 * f.1 + g.1);
            (comp(l.0, r.0), comp(r.1, l.1))
        }
        fn rev_value(value: &mut Self::Value) { swap(&mut value.0, &mut value.1); }
    }

    const INF: i64 = 1 << 60;
    #[derive(Clone, Debug, PartialEq, Eq)]
    struct BeatsVal {
        sum: i64,
        max1: i64,
        max2: i64,
        cnt: i64,
    }
    impl BeatsVal {
        fn single(v: i64) -> Self { Self { sum: v, max1: v, max2: -INF, cnt: 1 } }
    }
    struct RangeChminRangeSum;
    impl SplayTreeOp for RangeChminRangeSum {
        const BEATS: bool = true;
        type Value = BeatsVal;
        type Lazy = i64;

        fn id_value() -> Self::Value { BeatsVal { sum: 0, max1: -INF, max2: -INF, cnt: 0 } }
        fn prod_value(l: &Self::Value, r: &Self::Value) -> Self::Value {
            let sum = l.sum + r.sum;
            if l.max1 == r.max1 {
                BeatsVal { sum, max1: l.max1, max2: l.max2.max(r.max2), cnt: l.cnt + r.cnt }
            } else if l.max1 > r.max1 {
                BeatsVal { sum, max1: l.max1, max2: l.max2.max(r.max1), cnt: l.cnt }
            } else {
                BeatsVal { sum, max1: r.max1, max2: l.max1.max(r.max2), cnt: r.cnt }
            }
        }
        fn id_lazy() -> Self::Lazy { INF }
        fn prod_lazy(lazy: &mut Self::Lazy, ad: &Self::Lazy) { *lazy = (*lazy).min(*ad); }
        fn act(value: &mut Self::Value, lazy: &Self::Lazy) {
            if *lazy < value.max1 {
                value.sum -= (value.max1 - *lazy) * value.cnt;
                value.max1 = *lazy;
            }
        }
        fn act_beats(value: &mut Self::Value, lazy: &Self::Lazy) -> bool {
            if *lazy >= value.max1 {
                true
            } else if *lazy > value.max2 {
                value.sum -= (value.max1 - *lazy) * value.cnt;
                value.max1 = *lazy;
                true
            } else {
                false
            }
        }
    }

    #[test]
    fn test_basic_ops() {
        let mut st = RangeAddRangeSum::splay_new();
        assert!(st.is_empty());
        assert_eq!(st.len(), 0);

        st.insert(0, (10, 1));
        st.insert(1, (20, 1));
        st.insert(1, (15, 1));
        // [10, 15, 20]
        assert_eq!(st.len(), 3);
        assert_eq!(*st.get(0), (10, 1));
        assert_eq!(*st.get(1), (15, 1));
        assert_eq!(*st.get(2), (20, 1));

        assert_eq!(st.fold(0, 3), (45, 3));
        assert_eq!(st.fold(1, 3), (35, 2));

        st.apply(0, 2, 5);
        // [15, 20, 20]
        assert_eq!(*st.get(0), (15, 1));
        assert_eq!(*st.get(1), (20, 1));
        assert_eq!(*st.get(2), (20, 1));
        assert_eq!(st.fold(0, 3), (55, 3));

        st.set(1, (30, 1));
        assert_eq!(st.fold(0, 3), (65, 3));

        let removed = st.remove(1);
        assert_eq!(removed, (30, 1));
        // [15, 20]
        assert_eq!(st.len(), 2);
        assert_eq!(st.fold(0, 2), (35, 2));
    }

    #[test]
    fn test_non_commutative_split_merge_reverse() {
        let mk = |f: (i64, i64)| (f, f);
        let init = vec![(2, 1), (3, 2), (4, 3), (5, 4)];
        let mut st = NonCommutativeAffine::splay_iter(init.iter().copied().map(mk));
        assert_eq!(st.len(), 4);

        let expected = NonCommutativeAffine::prod_value(
            &NonCommutativeAffine::prod_value(&mk((2, 1)), &mk((3, 2))),
            &NonCommutativeAffine::prod_value(&mk((4, 3)), &mk((5, 4))),
        );
        assert_eq!(st.fold(0, 4), expected);

        let mut right = st.split(2);
        assert_eq!(st.len(), 2);
        assert_eq!(right.len(), 2);
        assert_eq!(st.fold(0, 2), NonCommutativeAffine::prod_value(&mk((2, 1)), &mk((3, 2))));
        assert_eq!(right.fold(0, 2), NonCommutativeAffine::prod_value(&mk((4, 3)), &mk((5, 4))));

        st.merge(right);
        assert_eq!(st.len(), 4);
        assert_eq!(st.fold(0, 4), expected);

        st.reverse(1, 4);
        // [(2, 1), (5, 4), (4, 3), (3, 2)]
        let rev_expected = NonCommutativeAffine::prod_value(
            &NonCommutativeAffine::prod_value(&mk((2, 1)), &mk((5, 4))),
            &NonCommutativeAffine::prod_value(&mk((4, 3)), &mk((3, 2))),
        );
        assert_eq!(st.fold(0, 4), rev_expected);
        assert_eq!(st.to_vec(), vec![mk((2, 1)), mk((5, 4)), mk((4, 3)), mk((3, 2))]);
    }

    #[test]
    fn test_max_right_min_left() {
        let mut st = RangeAddRangeSum::splay_iter((1..=10).map(|x| (x, 1)));
        assert_eq!(st.max_right(2, |&(s, _)| s <= 10), 4);
        assert_eq!(st.max_right(2, |&(s, _)| s <= 12), 5);
        assert_eq!(st.max_right(2, |&(s, _)| s <= 100), 10);

        assert_eq!(st.min_left(5, |&(s, _)| s <= 10), 3);
        assert_eq!(st.min_left(5, |&(s, _)| s <= 12), 2);
        assert_eq!(st.min_left(5, |&(s, _)| s <= 100), 0);

        st.reverse(0, 10);
        // [10, 9, 8, 7, 6, 5, 4, 3, 2, 1]
        assert_eq!(st.max_right(1, |&(s, _)| s <= 17), 3); // 9 + 8 = 17
        assert_eq!(st.min_left(8, |&(s, _)| s <= 12), 5);  // 5 + 4 + 3 = 12
    }

    #[test]
    fn test_random_stress() {
        let mut rng = StdRng::seed_from_u64(42);
        let mut st = RangeAddRangeSum::splay_new();
        let mut naive: Vec<i64> = vec![];

        for _ in 0..2000 {
            let n = naive.len();
            assert_eq!(st.len(), n);
            let op = rng.random_range(0..9);
            match op {
                0 => {
                    // insert
                    let i = rng.random_range(0..=n);
                    let v = rng.random_range(1..=50);
                    st.insert(i, (v, 1));
                    naive.insert(i, v);
                }
                1 if n > 0 => {
                    // remove
                    let i = rng.random_range(0..n);
                    assert_eq!(st.remove(i).0, naive.remove(i));
                }
                2 if n > 0 => {
                    // get / set
                    let i = rng.random_range(0..n);
                    assert_eq!(st.get(i).0, naive[i]);
                    let v = rng.random_range(1..=50);
                    st.set(i, (v, 1));
                    naive[i] = v;
                }
                3 => {
                    // fold
                    let l = rng.random_range(0..=n);
                    let r = rng.random_range(l..=n);
                    let expected: i64 = naive[l..r].iter().sum();
                    assert_eq!(st.fold(l, r), (expected, (r - l) as i64));
                }
                4 => {
                    // apply
                    let l = rng.random_range(0..=n);
                    let r = rng.random_range(l..=n);
                    let ad = rng.random_range(0..=20);
                    st.apply(l, r, ad);
                    for x in &mut naive[l..r] { *x += ad; }
                }
                5 => {
                    // reverse
                    let l = rng.random_range(0..=n);
                    let r = rng.random_range(l..=n);
                    st.reverse(l, r);
                    naive[l..r].reverse();
                }
                6 => {
                    // split & merge
                    let at = rng.random_range(0..=n);
                    let right = st.split(at);
                    let mut left = st;
                    left.merge(right);
                    st = left;
                }
                7 => {
                    // max_right (all values positive)
                    let l = rng.random_range(0..=n);
                    let lim = rng.random_range(0..=200);
                    let mut acc = 0;
                    let mut exp = l;
                    while exp < n && acc + naive[exp] <= lim {
                        acc += naive[exp];
                        exp += 1;
                    }
                    assert_eq!(st.max_right(l, |&(s, _)| s <= lim), exp);
                }
                8 => {
                    // min_left (all values positive)
                    let r = rng.random_range(0..=n);
                    let lim = rng.random_range(0..=200);
                    let mut acc = 0;
                    let mut exp = r;
                    while exp > 0 && acc + naive[exp - 1] <= lim {
                        exp -= 1;
                        acc += naive[exp];
                    }
                    assert_eq!(st.min_left(r, |&(s, _)| s <= lim), exp);
                }
                _ => {}
            }
        }
        let cloned = st.clone();
        assert_eq!(st.to_vec().into_iter().map(|x| x.0).collect::<Vec<_>>(), naive);
        assert_eq!(cloned.clone().to_vec().into_iter().map(|x| x.0).collect::<Vec<_>>(), naive);
    }

    #[test]
    fn test_beats_chmin_and_reverse() {
        let mut rng = StdRng::seed_from_u64(123);
        let mut naive: Vec<i64> = (0..50).map(|_| rng.random_range(-100..=100)).collect();
        let mut st = RangeChminRangeSum::splay_iter(naive.iter().copied().map(BeatsVal::single));

        for _ in 0..1000 {
            let n = naive.len();
            let l = rng.random_range(0..=n);
            let r = rng.random_range(l..=n);
            match rng.random_range(0..4) {
                0 => {
                    let x = rng.random_range(-100..=100);
                    st.apply(l, r, x);
                    for v in &mut naive[l..r] { *v = (*v).min(x); }
                }
                1 => {
                    st.reverse(l, r);
                    naive[l..r].reverse();
                }
                2 => {
                    let exp: i64 = naive[l..r].iter().sum();
                    assert_eq!(st.fold(l, r).sum, exp);
                }
                _ => {
                    let i = rng.random_range(0..=n);
                    let v = rng.random_range(-100..=100);
                    st.insert(i, BeatsVal::single(v));
                    naive.insert(i, v);
                    if naive.len() > 80 {
                        let j = rng.random_range(0..naive.len());
                        assert_eq!(st.remove(j).sum, naive.remove(j));
                    }
                }
            }
        }
        assert_eq!(st.to_vec().into_iter().map(|v| v.sum).collect::<Vec<_>>(), naive);
    }
}
