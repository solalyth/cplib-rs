use std::fmt::{Debug, Formatter};
use std::ops::{Index, IndexMut};

/// Bucket List (平方分割による可変長配列)
///
/// 要素を複数のバケット (`Vec<Vec<T>>`) に分割して管理するリスト。
/// 各バケットの開始位置の累積和 `off` を `Vec<u32>` で保持し、アクセスと `partition_point` を $O(\log N)$ で行う。
///
/// 1 バケットの長さが $\max(\lfloor B/2 \rfloor, 64)$（$B$ はバケット数）を超えると半分に分割する。
/// 挿入・削除コストはバケット内 `memmove`（$\propto S \cdot \mathrm{sizeof}(T)$）と `off` 加算（$\propto 4B$）の和であり、
/// 分割比 $S/B = 1/2$ で定常時に $B \approx \sqrt{2N}$、バケット長 $S \approx \sqrt{N/2}$ となる。
///
/// # 参考
///
/// - <https://github.com/tatyam-prime/SortedSet/blob/main/BucketList.py>
///
/// # 計算量
///
/// - `push`, `pop`, `get(0)`, `get(len - 1)`: amortized $O(1)$
/// - `get`, `get_mut`, `Index`, `IndexMut`, `partition_point`: $O(\log N)$
/// - `insert`, `remove`, `split`, `concat`: $O(\sqrt{N})$
///
/// # 搭載機能
///
/// - `Clone`, `Debug`, `Default`, `FromIterator`, `Index<usize>`, `IndexMut<usize>`, `IntoIterator`
#[derive(Clone)]
pub struct List<T> {
    bkt: Vec<Vec<T>>,
    off: Vec<u32>,
}

impl<T> List<T> {
    const MIN_B: usize = 64;

    pub fn new() -> Self {
        Self { bkt: vec![], off: vec![0] }
    }

    pub fn len(&self) -> usize { *self.off.last().unwrap() as usize }
    pub fn is_empty(&self) -> bool { self.len() == 0 }

    fn locate(&self, i: usize) -> Option<(usize, usize)> {
        let len = self.len();
        if len <= i { return None; }
        if i == 0 { return Some((0, 0)); }
        if i+1 == len { let b = self.bkt.len()-1; return Some((b, self.bkt[b].len()-1)); }
        let iu = i as u32;
        let b = self.off.partition_point(|&o| o <= iu) - 1;
        Some((b, (iu - self.off[b]) as usize))
    }

    fn insert_at(&mut self, b: usize, i: usize, x: T) {
        self.bkt[b].insert(i, x);
        for o in &mut self.off[b+1..] { *o += 1; }
        if (self.bkt.len()/2).max(Self::MIN_B) < self.bkt[b].len() {
            let mid = self.bkt[b].len()/2;
            let r = self.bkt[b].split_off(mid);
            let mo = self.off[b] + mid as u32;
            self.bkt.insert(b+1, r);
            self.off.insert(b+1, mo);
        }
    }

    fn remove_at(&mut self, b: usize, i: usize) -> T {
        let res = self.bkt[b].remove(i);
        for o in &mut self.off[b+1..] { *o -= 1; }
        if self.bkt[b].is_empty() { self.bkt.remove(b); self.off.remove(b+1); }
        if 16 < self.bkt.len() && self.len()*4 < self.bkt.len()*self.bkt.len() { self.rebuild(); }
        res
    }

    pub fn get(&self, i: usize) -> Option<&T> {
        let (b, idx) = self.locate(i)?;
        Some(&self.bkt[b][idx])
    }

    pub fn get_mut(&mut self, i: usize) -> Option<&mut T> {
        let (b, idx) = self.locate(i)?;
        Some(&mut self.bkt[b][idx])
    }

    /// 末尾に要素を追加する。amortized $O(1)$
    pub fn push(&mut self, x: T) {
        if self.is_empty() { self.bkt.push(vec![x]); self.off.push(1); return; }
        let b = self.bkt.len()-1;
        let i = self.bkt[b].len();
        self.insert_at(b, i, x);
    }

    /// 末尾の要素を削除して返す。amortized $O(1)$
    pub fn pop(&mut self) -> Option<T> {
        if self.is_empty() { return None; }
        let b = self.bkt.len()-1;
        let res = self.bkt[b].pop().unwrap();
        *self.off.last_mut().unwrap() -= 1;
        if self.bkt[b].is_empty() { self.bkt.pop(); self.off.pop(); }
        if 16 < self.bkt.len() && self.len()*4 < self.bkt.len()*self.bkt.len() { self.rebuild(); }
        Some(res)
    }

    /// `i` 番目の位置に要素を挿入する。$O(\sqrt{N})$
    ///
    /// # Panics
    ///
    /// if not `i <= self.len()`
    pub fn insert(&mut self, i: usize, x: T) {
        let len = self.len();
        assert!(i <= len);
        if i == len { self.push(x); return; }
        let (b, idx) = self.locate(i).unwrap();
        self.insert_at(b, idx, x);
    }

    /// `i` 番目の要素を削除して返す。$O(\sqrt{N})$
    ///
    /// # Panics
    ///
    /// if not `i < self.len()`
    pub fn remove(&mut self, i: usize) -> T {
        let (b, idx) = self.locate(i).unwrap();
        self.remove_at(b, idx)
    }

    /// リスト全体を反転する。$O(N)$
    pub fn reverse(&mut self) {
        self.bkt.reverse();
        for b in &mut self.bkt { b.reverse(); }
        self.rebuild_off();
    }

    /// `pred` が `true` から `false` に切り替わる最初の位置を返す。$O(\log N)$
    pub fn partition_point(&self, mut pred: impl FnMut(&T) -> bool) -> usize {
        let b = self.bkt.partition_point(|b| pred(b.last().unwrap()));
        if b == self.bkt.len() { return self.len(); }
        let bkt = &self.bkt[b];
        self.off[b] as usize + bkt[..bkt.len()-1].partition_point(pred)
    }

    /// `at` 以降を切り離して新しい [`List`] として返す。$O(\sqrt{N})$
    ///
    /// # Panics
    ///
    /// if not `at <= self.len()`
    pub fn split(&mut self, at: usize) -> Self {
        let len = self.len();
        assert!(at <= len);
        if at == 0 { return std::mem::replace(self, Self::new()); }
        if at == len { return Self::new(); }
        let (b, idx) = self.locate(at).unwrap();
        let au = at as u32;
        if idx == 0 {
            let rb = self.bkt.split_off(b);
            let mut ro = self.off.split_off(b);
            self.off.push(au);
            for o in &mut ro { *o -= au; }
            Self { bkt: rb, off: ro }
        } else {
            let mr = self.bkt[b].split_off(idx);
            let mut rb = Vec::with_capacity(self.bkt.len()-b);
            rb.push(mr);
            rb.extend(self.bkt.drain(b+1..));

            let mut ro = Vec::with_capacity(self.off.len()-b);
            ro.push(0);
            ro.extend(self.off.drain(b+1..).map(|o| o-au));
            self.off.push(au);

            Self { bkt: rb, off: ro }
        }
    }

    /// `other` を末尾に連結する。amortized $O(\sqrt{N + M})$
    pub fn concat(&mut self, other: Self) {
        if other.is_empty() { return; }
        if self.is_empty() { *self = other; return; }
        let n0 = self.len();
        let n0u = n0 as u32;
        let n = n0 + other.len();
        let nb = self.bkt.len() + other.bkt.len();
        if self.bkt.last().unwrap().len() + other.bkt[0].len() <= (nb/2).max(Self::MIN_B) {
            let mut it = other.bkt.into_iter();
            self.bkt.last_mut().unwrap().extend(it.next().unwrap());
            self.bkt.extend(it);
            self.off.pop();
            self.off.extend(other.off.into_iter().skip(1).map(|o| o+n0u));
        } else {
            self.bkt.extend(other.bkt);
            self.off.extend(other.off.into_iter().skip(1).map(|o| o+n0u));
        }
        if 16 < self.bkt.len() && n*4 < self.bkt.len()*self.bkt.len() { self.rebuild(); }
    }

    fn rebuild(&mut self) {
        let n = self.len();
        let nb = (n / (Self::MIN_B/2)).min(((n as f64)*2.0).sqrt().ceil() as usize).max(1);
        let mut it = std::mem::take(&mut self.bkt).into_iter().flatten();
        self.bkt = Vec::with_capacity(nb);
        for i in 0..nb {
            let len = n*(i+1)/nb - n*i/nb;
            self.bkt.push(it.by_ref().take(len).collect());
        }
        self.rebuild_off();
    }

    fn rebuild_off(&mut self) {
        self.off.clear();
        self.off.push(0);
        let mut acc = 0u32;
        for b in &self.bkt {
            acc += b.len() as u32;
            self.off.push(acc);
        }
    }

    pub fn iter(&self) -> std::iter::Flatten<std::slice::Iter<'_, Vec<T>>> {
        self.bkt.iter().flatten()
    }

    pub fn iter_mut(&mut self) -> std::iter::Flatten<std::slice::IterMut<'_, Vec<T>>> {
        self.bkt.iter_mut().flatten()
    }
}

impl<T> Default for List<T> {
    fn default() -> Self { Self::new() }
}

impl<T> FromIterator<T> for List<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let v: Vec<T> = iter.into_iter().collect();
        if v.is_empty() { return Self::new(); }
        let n = v.len();
        let nb = (n / (Self::MIN_B/2)).min(((n as f64)*2.0).sqrt().ceil() as usize).max(1);
        let mut bkt = Vec::with_capacity(nb);
        let mut off = Vec::with_capacity(nb+1);
        off.push(0);
        let mut it = v.into_iter();
        let mut acc = 0u32;
        for i in 0..nb {
            let len = n*(i+1)/nb - n*i/nb;
            let cur: Vec<T> = it.by_ref().take(len).collect();
            acc += cur.len() as u32;
            off.push(acc);
            bkt.push(cur);
        }
        Self { bkt, off }
    }
}

impl<T> Index<usize> for List<T> {
    type Output = T;
    fn index(&self, i: usize) -> &Self::Output { self.get(i).unwrap() }
}

impl<T> IndexMut<usize> for List<T> {
    fn index_mut(&mut self, i: usize) -> &mut Self::Output { self.get_mut(i).unwrap() }
}

impl<T> IntoIterator for List<T> {
    type Item = T;
    type IntoIter = std::iter::Flatten<std::vec::IntoIter<Vec<T>>>;
    fn into_iter(self) -> Self::IntoIter { self.bkt.into_iter().flatten() }
}

impl<'a, T> IntoIterator for &'a List<T> {
    type Item = &'a T;
    type IntoIter = std::iter::Flatten<std::slice::Iter<'a, Vec<T>>>;
    fn into_iter(self) -> Self::IntoIter { self.iter() }
}

impl<'a, T> IntoIterator for &'a mut List<T> {
    type Item = &'a mut T;
    type IntoIter = std::iter::Flatten<std::slice::IterMut<'a, Vec<T>>>;
    fn into_iter(self) -> Self::IntoIter { self.iter_mut() }
}

impl<T: Debug> Debug for List<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}



#[cfg(test)]
mod tests {
    use super::*;

    fn assert_invariants<T>(list: &List<T>) {
        assert_eq!(list.off.len(), list.bkt.len()+1);
        assert_eq!(list.off[0], 0);
        let mut acc = 0u32;
        for (i, b) in list.bkt.iter().enumerate() {
            assert!(!b.is_empty());
            acc += b.len() as u32;
            assert_eq!(list.off[i+1], acc);
        }
    }

    #[test]
    fn test_basic() {
        let mut list = List::new();
        assert!(list.is_empty());
        assert_eq!(list.pop(), None);
        assert_invariants(&list);

        list.push(10);
        list.push(30);
        list.insert(1, 20);
        list.insert(0, 5);
        list.insert(4, 40);
        assert_invariants(&list);
        assert_eq!(list.iter().copied().collect::<Vec<_>>(), vec![5, 10, 20, 30, 40]);
        assert_eq!(list.get(0), Some(&5));
        assert_eq!(list.get(list.len()-1), Some(&40));
        assert_eq!(list[2], 20);
        assert_eq!(list.partition_point(|&x| x < 5), 0);
        assert_eq!(list.partition_point(|&x| x < 20), 2);
        assert_eq!(list.partition_point(|&x| x <= 20), 3);
        assert_eq!(list.partition_point(|&x| x <= 40), 5);

        list[2] = 25;
        assert_eq!(list[2], 25);
        assert_eq!(list.remove(1), 10);
        assert_eq!(list.pop(), Some(40));
        assert_invariants(&list);
        assert_eq!(list.iter().copied().collect::<Vec<_>>(), vec![5, 25, 30]);

        list.reverse();
        assert_invariants(&list);
        assert_eq!(list.iter().copied().collect::<Vec<_>>(), vec![30, 25, 5]);
        assert_eq!(format!("{list:?}"), "[30, 25, 5]");
    }

    #[test]
    fn test_random_against_vec() {
        let mut state: u64 = 0x1234_5678_9abc_def0;
        let mut next = || {
            state ^= state<<13;
            state ^= state>>7;
            state ^= state<<17;
            state as usize
        };

        let mut bl = List::new();
        let mut v = Vec::new();
        for x in 0..200 { bl.push(x); v.push(x); }

        for step in 0..5000 {
            match next()%6 {
                0 => { bl.push(step); v.push(step); }
                1 => { let i = next()%(v.len()+1); bl.insert(i, step); v.insert(i, step); }
                2 if !v.is_empty() => { let i = next()%v.len(); assert_eq!(bl.remove(i), v.remove(i)); }
                3 => { assert_eq!(bl.pop(), v.pop()); }
                4 if !v.is_empty() => { let i = next()%v.len(); bl[i] = step; v[i] = step; }
                5 if step%200 == 0 => { bl.reverse(); v.reverse(); }
                _ => {}
            }
            assert_eq!(bl.len(), v.len());
            if step%100 == 0 {
                assert_invariants(&bl);
                assert_eq!(bl.iter().copied().collect::<Vec<_>>(), v);
                assert_eq!(bl.iter().rev().copied().collect::<Vec<_>>(), v.iter().rev().copied().collect::<Vec<_>>());
            }
        }
        assert_invariants(&bl);
        assert_eq!(bl.iter().copied().collect::<Vec<_>>(), v);
    }

    #[test]
    fn test_partition_point_split_concat() {
        let mut state: u64 = 0xfedc_ba98_7654_3210;
        let mut next = || {
            state ^= state<<13;
            state ^= state>>7;
            state ^= state<<17;
            state as usize
        };

        let mut bl = List::new();
        let mut v = Vec::new();
        for i in 0..500 { bl.push(i*2); v.push(i*2); }
        assert_invariants(&bl);
        for q in 0..1005 {
            assert_eq!(bl.partition_point(|&x| x < q), v.partition_point(|&x| x < q));
        }

        for _ in 0..1000 {
            let at = next()%(v.len()+1);
            let rbl = bl.split(at);
            let rv = v.split_off(at);
            assert_invariants(&bl);
            assert_invariants(&rbl);
            assert_eq!(bl.len(), v.len());
            assert_eq!(rbl.len(), rv.len());

            if next()%2 == 0 {
                bl.concat(rbl); v.extend(rv);
            } else {
                let mut nbl = rbl; nbl.concat(bl); bl = nbl;
                let mut nv = rv; nv.extend(v); v = nv;
            }
            assert_invariants(&bl);
        }
        assert_eq!(bl.iter().copied().collect::<Vec<_>>(), v);

        let mut small = List::new();
        for i in 0..1000 {
            let mut one = List::new();
            one.push(i);
            small.concat(one);
            assert_invariants(&small);
        }
        assert_eq!(small.iter().copied().collect::<Vec<_>>(), (0..1000).collect::<Vec<_>>());
        assert!(small.bkt.len() <= 64);

        let mut built: List<usize> = (0..3000).collect();
        assert_invariants(&built);
        assert!(List::<usize>::default().is_empty());
        while 50 < built.len() { built.remove(built.len()/2); }
        assert_invariants(&built);
        assert!(built.bkt.len() <= 16);
    }
}
