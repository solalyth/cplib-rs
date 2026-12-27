use std::fmt::{Debug, Formatter};
use std::ops::Index;

/// Bucket MultiMap (平方分割による重複キー対応の順序付き連想配列)
///
/// キー昇順に並んだ要素を複数のバケット (`Vec<Vec<(K, V)>>`) に分割して管理する。
/// 同一キーの要素は挿入順 (FIFO) に保持される。
/// 各バケットの最大キー `max` と開始位置の累積和 `off` (`Vec<u32>`) を別配列で保持し、
/// キー探索と順位・k 番目アクセスをともに $O(\log N)$ で行う。
///
/// 1 バケットの長さが $\max(\lfloor B/2 \rfloor, 64)$（$B$ はバケット数）を超えると半分に分割する。
/// 挿入・削除コストはバケット内 `memmove`（$\propto S \cdot \mathrm{sizeof}((K, V))$）と `off` 加算（$\propto 4B$）の和であり、
/// 分割比 $S/B = 1/2$ で定常時に $B \approx \sqrt{2N}$、バケット長 $S \approx \sqrt{N/2}$ となる。
///
/// # 計算量
///
/// - `first`, `last`: $O(1)$
/// - `contains_key`, `count`, `get`, `get_mut`, `nth`, `nth_mut`, `lower_bound`, `upper_bound`: $O(\log N)$
/// - `insert`, `remove`, `remove_nth`: $O(\sqrt{N})$
/// - `FromIterator`: $O(N \log N)$
///
/// # 搭載機能
///
/// - `Clone`, `Debug`, `Default`, `FromIterator`, `Index<usize>`, `IntoIterator`
#[derive(Clone)]
pub struct BucketMultiMap<K, V> {
    bkt: Vec<Vec<(K, V)>>,
    max: Vec<K>,
    off: Vec<u32>,
}

impl<K: Ord + Clone, V> BucketMultiMap<K, V> {
    const MIN_B: usize = 64;

    pub fn new() -> Self {
        Self { bkt: vec![], max: vec![], off: vec![0] }
    }

    pub fn len(&self) -> usize { *self.off.last().unwrap() as usize }
    pub fn is_empty(&self) -> bool { self.len() == 0 }

    fn lower_bound_pos(&self, key: &K) -> Option<(usize, usize)> {
        let b = self.max.partition_point(|m| m < key);
        if b == self.bkt.len() { return None; }
        let bkt = &self.bkt[b];
        Some((b, bkt[..bkt.len()-1].partition_point(|(k, _)| k < key)))
    }

    fn upper_bound_pos(&self, key: &K) -> Option<(usize, usize)> {
        let b = self.max.partition_point(|m| m <= key);
        if b == self.bkt.len() { return None; }
        let bkt = &self.bkt[b];
        Some((b, bkt[..bkt.len()-1].partition_point(|(k, _)| k <= key)))
    }

    fn locate(&self, i: usize) -> Option<(usize, usize)> {
        let len = self.len();
        if len <= i { return None; }
        if i == 0 { return Some((0, 0)); }
        if i+1 == len { let b = self.bkt.len()-1; return Some((b, self.bkt[b].len()-1)); }
        let iu = i as u32;
        let b = self.off.partition_point(|&o| o <= iu) - 1;
        Some((b, (iu - self.off[b]) as usize))
    }

    fn insert_at(&mut self, b: usize, idx: usize, key: K, val: V) {
        if idx == self.bkt[b].len() { self.max[b] = key.clone(); }
        self.bkt[b].insert(idx, (key, val));
        for o in &mut self.off[b+1..] { *o += 1; }
        if (self.bkt.len()/2).max(Self::MIN_B) < self.bkt[b].len() {
            let mid = self.bkt[b].len()/2;
            let r = self.bkt[b].split_off(mid);
            let lm = self.bkt[b].last().unwrap().0.clone();
            let rm = std::mem::replace(&mut self.max[b], lm);
            let mo = self.off[b] + mid as u32;
            self.bkt.insert(b+1, r);
            self.max.insert(b+1, rm);
            self.off.insert(b+1, mo);
        }
    }

    fn remove_at(&mut self, b: usize, idx: usize) -> (K, V) {
        let res = self.bkt[b].remove(idx);
        for o in &mut self.off[b+1..] { *o -= 1; }
        if self.bkt[b].is_empty() {
            self.bkt.remove(b);
            self.max.remove(b);
            self.off.remove(b+1);
        } else if idx == self.bkt[b].len() {
            self.max[b] = self.bkt[b].last().unwrap().0.clone();
        }
        if 16 < self.bkt.len() && self.len()*4 < self.bkt.len()*self.bkt.len() { self.rebuild(); }
        res
    }

    fn rebuild(&mut self) {
        let n = self.len();
        let nb = (n / (Self::MIN_B/2)).min(((n as f64)*2.0).sqrt().ceil() as usize).max(1);
        let mut it = std::mem::take(&mut self.bkt).into_iter().flatten();
        self.bkt = Vec::with_capacity(nb);
        self.max = Vec::with_capacity(nb);
        self.off.clear();
        self.off.push(0);
        let mut acc = 0u32;
        for i in 0..nb {
            let len = n*(i+1)/nb - n*i/nb;
            let cur: Vec<(K, V)> = it.by_ref().take(len).collect();
            self.max.push(cur.last().unwrap().0.clone());
            acc += cur.len() as u32;
            self.off.push(acc);
            self.bkt.push(cur);
        }
    }

    pub fn contains_key(&self, key: &K) -> bool { self.get(key).is_some() }

    /// `key` と等しい要素の個数を返す。$O(\log N)$
    pub fn count(&self, key: &K) -> usize {
        let Some((b, idx)) = self.lower_bound_pos(key) else { return 0; };
        if &self.bkt[b][idx].0 != key { return 0; }
        if key < &self.max[b] { return self.bkt[b][idx..].partition_point(|(k, _)| k <= key); }
        self.upper_bound(key) - (self.off[b] as usize + idx)
    }

    /// `key` に対応する最初の要素の値を返す。$O(\log N)$
    pub fn get(&self, key: &K) -> Option<&V> {
        let (b, idx) = self.lower_bound_pos(key)?;
        let (k, v) = &self.bkt[b][idx];
        (k == key).then_some(v)
    }

    /// `key` に対応する最初の要素の可変参照を返す。$O(\log N)$
    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        let (b, idx) = self.lower_bound_pos(key)?;
        let (k, v) = &mut self.bkt[b][idx];
        (k == key).then_some(v)
    }

    /// キーと値を挿入する（同一キーが既にある場合はその後ろに追加）。$O(\sqrt{N})$
    pub fn insert(&mut self, key: K, val: V) {
        if let Some((b, idx)) = self.upper_bound_pos(&key) { self.insert_at(b, idx, key, val); return; }
        if self.is_empty() {
            self.max.push(key.clone());
            self.bkt.push(vec![(key, val)]);
            self.off.push(1);
            return;
        }
        let b = self.bkt.len()-1;
        let idx = self.bkt[b].len();
        self.insert_at(b, idx, key, val);
    }

    /// `key` に対応する最初の要素を 1 つ削除して値を返す。$O(\sqrt{N})$
    pub fn remove(&mut self, key: &K) -> Option<V> {
        let (b, idx) = self.lower_bound_pos(key)?;
        if self.bkt[b][idx].0 != *key { return None; }
        Some(self.remove_at(b, idx).1)
    }

    pub fn first(&self) -> Option<(&K, &V)> {
        let (k, v) = self.bkt.first()?.first()?;
        Some((k, v))
    }

    pub fn last(&self) -> Option<(&K, &V)> {
        let (k, v) = self.bkt.last()?.last()?;
        Some((k, v))
    }

    /// 0-indexed で `i` 番目の `(key, val)` を返す。$O(\log N)$
    pub fn nth(&self, i: usize) -> Option<(&K, &V)> {
        let (b, idx) = self.locate(i)?;
        let (k, v) = &self.bkt[b][idx];
        Some((k, v))
    }

    /// 0-indexed で `i` 番目の `(key, &mut val)` を返す。$O(\log N)$
    pub fn nth_mut(&mut self, i: usize) -> Option<(&K, &mut V)> {
        let (b, idx) = self.locate(i)?;
        let (k, v) = &mut self.bkt[b][idx];
        Some((k, v))
    }

    /// 0-indexed で `i` 番目の要素を削除して `(key, val)` を返す。$O(\sqrt{N})$
    ///
    /// # Panics
    ///
    /// if not `i < self.len()`
    pub fn remove_nth(&mut self, i: usize) -> (K, V) {
        let (b, idx) = self.locate(i).unwrap();
        self.remove_at(b, idx)
    }

    /// `key` 以上の最小要素のインデックス（`key` 未満の要素数）を返す。$O(\log N)$
    pub fn lower_bound(&self, key: &K) -> usize {
        self.lower_bound_pos(key).map_or(self.len(), |(b, idx)| self.off[b] as usize + idx)
    }

    /// `key` より大きい最小要素のインデックス（`key` 以下の要素数）を返す。$O(\log N)$
    pub fn upper_bound(&self, key: &K) -> usize {
        self.upper_bound_pos(key).map_or(self.len(), |(b, idx)| self.off[b] as usize + idx)
    }

    pub fn iter(&self) -> impl DoubleEndedIterator<Item = (&K, &V)> {
        self.bkt.iter().flatten().map(|(k, v)| (k, v))
    }

    pub fn iter_mut(&mut self) -> impl DoubleEndedIterator<Item = (&K, &mut V)> {
        self.bkt.iter_mut().flatten().map(|(k, v)| (&*k, v))
    }
}

impl<K: Ord + Clone, V> Default for BucketMultiMap<K, V> {
    fn default() -> Self { Self::new() }
}

impl<K: Ord + Clone, V> FromIterator<(K, V)> for BucketMultiMap<K, V> {
    fn from_iter<I: IntoIterator<Item = (K, V)>>(iter: I) -> Self {
        let mut v: Vec<(K, V)> = iter.into_iter().collect();
        if v.is_empty() { return Self::new(); }
        v.sort_by(|a, b| a.0.cmp(&b.0));

        let n = v.len();
        let nb = (n / (Self::MIN_B/2)).min(((n as f64)*2.0).sqrt().ceil() as usize).max(1);
        let mut bkt = Vec::with_capacity(nb);
        let mut max = Vec::with_capacity(nb);
        let mut off = Vec::with_capacity(nb+1);
        off.push(0);
        let mut it = v.into_iter();
        let mut acc = 0u32;
        for i in 0..nb {
            let len = n*(i+1)/nb - n*i/nb;
            let cur: Vec<(K, V)> = it.by_ref().take(len).collect();
            max.push(cur.last().unwrap().0.clone());
            acc += cur.len() as u32;
            off.push(acc);
            bkt.push(cur);
        }
        Self { bkt, max, off }
    }
}

impl<K, V> IntoIterator for BucketMultiMap<K, V> {
    type Item = (K, V);
    type IntoIter = std::iter::Flatten<std::vec::IntoIter<Vec<(K, V)>>>;
    fn into_iter(self) -> Self::IntoIter { self.bkt.into_iter().flatten() }
}

impl<'a, K, V> IntoIterator for &'a BucketMultiMap<K, V> {
    type Item = &'a (K, V);
    type IntoIter = std::iter::Flatten<std::slice::Iter<'a, Vec<(K, V)>>>;
    fn into_iter(self) -> Self::IntoIter { self.bkt.iter().flatten() }
}

impl<K: Ord + Clone, V> Index<usize> for BucketMultiMap<K, V> {
    type Output = (K, V);
    fn index(&self, i: usize) -> &Self::Output {
        let (b, idx) = self.locate(i).unwrap();
        &self.bkt[b][idx]
    }
}

impl<K: Ord + Clone + Debug, V: Debug> Debug for BucketMultiMap<K, V> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}



#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{BTreeMap, VecDeque};

    fn assert_invariants<K: Ord + Debug, V>(map: &BucketMultiMap<K, V>) {
        assert_eq!(map.max.len(), map.bkt.len());
        assert_eq!(map.off.len(), map.bkt.len()+1);
        assert_eq!(map.off[0], 0);
        let mut acc = 0u32;
        let mut prev: Option<&K> = None;
        for (i, b) in map.bkt.iter().enumerate() {
            assert!(!b.is_empty());
            for (k, _) in b {
                if let Some(p) = prev { assert!(p <= k); }
                prev = Some(k);
            }
            assert_eq!(&map.max[i], &b.last().unwrap().0);
            acc += b.len() as u32;
            assert_eq!(map.off[i+1], acc);
        }
    }

    #[test]
    fn test_basic_and_cross_bucket_duplicates() {
        let mut map = BucketMultiMap::new();
        assert!(map.is_empty());
        assert_eq!(map.count(&1), 0);
        assert_eq!(map.remove(&1), None);

        // 同一キーを MIN_B 以上入れてバケット跨ぎ重複を発生させる
        for i in 0..200 { map.insert(10, i); }
        map.insert(5, -1);
        map.insert(20, 999);
        assert_invariants(&map);
        assert!(2 <= map.bkt.len());

        assert_eq!(map.len(), 202);
        assert_eq!(map.count(&5), 1);
        assert_eq!(map.count(&10), 200);
        assert_eq!(map.count(&15), 0);
        assert_eq!(map.count(&20), 1);
        assert_eq!(map.lower_bound(&10), 1);
        assert_eq!(map.upper_bound(&10), 201);
        assert_eq!(map[0], (5, -1));
        assert_eq!(map[1], (10, 0));
        assert_eq!(map.get(&10), Some(&0));
        assert_eq!(map.remove(&10), Some(0));
        assert_eq!(map.remove(&10), Some(1));
        assert_eq!(map.count(&10), 198);
        assert_invariants(&map);

        let built: BucketMultiMap<i32, i32> = [(2, 1), (1, 10), (2, 2), (1, 20)].into_iter().collect();
        assert_invariants(&built);
        assert_eq!(built.iter().map(|(&k, &v)| (k, v)).collect::<Vec<_>>(), vec![(1, 10), (1, 20), (2, 1), (2, 2)]);
    }

    #[test]
    fn test_random_against_btreemap_vecdeque() {
        let mut state: u64 = 0x517c_c1b7_2722_0a95;
        let mut next = || {
            state ^= state<<13;
            state ^= state>>7;
            state ^= state<<17;
            state as usize
        };

        let mut bm = BucketMultiMap::new();
        let mut bt: BTreeMap<i32, VecDeque<usize>> = BTreeMap::new();
        let mut total = 0usize;

        for step in 0..8000 {
            let k = (next()%120) as i32;
            match next()%7 {
                0 | 1 => {
                    bm.insert(k, step);
                    bt.entry(k).or_default().push_back(step);
                    total += 1;
                }
                2 => {
                    let mut empty = false;
                    let exp = bt.get_mut(&k).and_then(|q| { let v = q.pop_front(); empty = q.is_empty(); v });
                    if empty { bt.remove(&k); }
                    if exp.is_some() { total -= 1; }
                    assert_eq!(bm.remove(&k), exp);
                }
                3 if 0 < total => {
                    let i = next()%total;
                    let flat: Vec<(i32, usize)> = bt.iter().flat_map(|(&kk, q)| q.iter().map(move |&vv| (kk, vv))).collect();
                    let (ek, ev) = flat[i];
                    assert_eq!(bm.nth(i), Some((&ek, &ev)));
                    assert_eq!(bm.remove_nth(i), (ek, ev));
                    let pos = i - bt.range(..ek).map(|(_, q)| q.len()).sum::<usize>();
                    let q = bt.get_mut(&ek).unwrap();
                    q.remove(pos);
                    if q.is_empty() { bt.remove(&ek); }
                    total -= 1;
                }
                4 => {
                    assert_eq!(bm.get(&k), bt.get(&k).and_then(|q| q.front()));
                    assert_eq!(bm.count(&k), bt.get(&k).map_or(0, |q| q.len()));
                }
                5 => {
                    assert_eq!(bm.lower_bound(&k), bt.range(..k).map(|(_, q)| q.len()).sum::<usize>());
                    assert_eq!(bm.upper_bound(&k), bt.range(..=k).map(|(_, q)| q.len()).sum::<usize>());
                }
                6 if 0 < total => {
                    if let Some(v) = bm.get_mut(&k) { *v += 1; *bt.get_mut(&k).unwrap().front_mut().unwrap() += 1; }
                }
                _ => {}
            }
            assert_eq!(bm.len(), total);
            if step%300 == 0 {
                assert_invariants(&bm);
                let flat: Vec<(i32, usize)> = bt.iter().flat_map(|(&kk, q)| q.iter().map(move |&vv| (kk, vv))).collect();
                assert_eq!(bm.iter().map(|(&kk, &vv)| (kk, vv)).collect::<Vec<_>>(), flat);
                assert_eq!(bm.iter().rev().map(|(&kk, &vv)| (kk, vv)).collect::<Vec<_>>(), flat.into_iter().rev().collect::<Vec<_>>());
            }
        }
        assert_invariants(&bm);

        let mut big: BucketMultiMap<i32, i32> = (0..3000).map(|x| (x, x)).collect();
        for x in (0..3000).filter(|x| x%60 != 0) { assert_eq!(big.remove(&x), Some(x)); }
        assert_invariants(&big);
        assert!(big.bkt.len() <= 16);
    }
}
