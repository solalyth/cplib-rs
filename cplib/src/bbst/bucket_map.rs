use std::borrow::Borrow;
use std::fmt::{Debug, Formatter};
use std::ops::Index;

/// Bucket Map (平方分割による順序付き連想配列)
///
/// ソート列をバケットに分割して管理する。定常時、バケット数 $B$ およびバケット長 $S$ は $B \approx \sqrt{2N},~ S \approx \sqrt{N/2}$ となる。
///
/// # バケット維持ルール
///
/// 1. `insert_at`: バケット長 $S$ が $\max(\lfloor B/2 \rfloor, 64)$ を超えたら 2 つに分割する。
/// 2. `rebuild`: 削除で $16 < B$ かつ $4N < B^2$（平均長 $< B/4$）になったら作り直す。
///
/// # 計算量
///
/// - `first`, `last`: $O(1)$
/// - `contains_key`, `get/get_mut`, `nth/nth_mut`, `Index`, `lower_bound`, `upper_bound`, `partition_point`: $O(\log N)$
/// - `insert`, `remove`, `remove_nth`: $O(\sqrt{N})$
/// - `FromIterator`: $O(N \log N)$
///
/// # 搭載機能
///
/// - `Clone`, `Debug`, `Default`, `FromIterator`, `Index<&K>`, `IntoIterator`
#[derive(Clone)]
pub struct BucketMap<K, V> {
    bkt: Vec<Vec<(K, V)>>,
    max: Vec<K>,
    off: Vec<u32>,
}

impl<K: Ord + Clone, V> BucketMap<K, V> {
    const MIN_B: usize = 64;

    pub fn new() -> Self {
        Self { bkt: vec![], max: vec![], off: vec![0] }
    }

    pub fn len(&self) -> usize { *self.off.last().unwrap() as _ }
    pub fn is_empty(&self) -> bool { self.len() == 0 }

    fn partition_point_pos(&self, mut pred: impl FnMut(&K) -> bool) -> Option<(usize, usize)> {
        let b = self.max.partition_point(|m| pred(m));
        if b == self.bkt.len() { return None; }
        let bkt = &self.bkt[b];
        Some((b, bkt[..bkt.len()-1].partition_point(|(k, _)| pred(k))))
    }

    fn locate(&self, i: usize) -> Option<(usize, usize)> {
        let len = self.len();
        if len <= i { return None; }
        if i == 0 { return Some((0, 0)); }
        if i+1 == len { let b = self.bkt.len()-1; return Some((b, self.bkt[b].len()-1)); }
        let iu = i as u32;
        let b = self.off.partition_point(|&o| o <= iu)-1;
        Some((b, (iu - self.off[b]) as _))
    }

    fn insert_at(&mut self, b: usize, idx: usize, key: K, val: V) {
        if idx == self.bkt[b].len() { self.max[b] = key.clone(); }
        self.bkt[b].insert(idx, (key, val));
        for x in &mut self.off[b+1..] { *x += 1; }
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
        let nb = n.div_ceil(Self::MIN_B/2).min(((n as f64)*2.0).sqrt().ceil() as usize);
        let mut iter = std::mem::take(&mut self.bkt).into_iter().flatten();
        self.max.clear();
        self.off.clear();
        self.off.push(0);
        let mut m = 0u32;
        for i in 0..nb {
            let cur: Vec<(K, V)> = iter.by_ref().take(n*(i+1)/nb - n*i/nb).collect();
            self.max.push(cur.last().unwrap().0.clone());
            m += cur.len() as u32;
            self.off.push(m);
            self.bkt.push(cur);
        }
    }

    pub fn contains_key(&self, key: impl Borrow<K>) -> bool { self.get(key).is_some() }

    pub fn get(&self, key: impl Borrow<K>) -> Option<&V> {
        let key = key.borrow();
        let (b, idx) = self.partition_point_pos(|k| k < key)?;
        let (k, v) = &self.bkt[b][idx];
        (k == key).then_some(v)
    }

    pub fn get_mut(&mut self, key: impl Borrow<K>) -> Option<&mut V> {
        let key = key.borrow();
        let (b, idx) = self.partition_point_pos(|k| k < key)?;
        let (k, v) = &mut self.bkt[b][idx];
        (k == key).then_some(v)
    }

    /// キーと値を挿入する。既にキーが存在する場合は値を上書きし、古い値を返す。$O(\sqrt{N})$
    pub fn insert(&mut self, key: K, val: V) -> Option<V> {
        if let Some((b, idx)) = self.partition_point_pos(|k| k < &key) {
            if self.bkt[b][idx].0 == key { return Some(std::mem::replace(&mut self.bkt[b][idx].1, val)); }
            self.insert_at(b, idx, key, val);
            return None;
        }
        if self.is_empty() { self.max.push(key.clone()); self.bkt.push(vec![(key, val)]); self.off.push(1); return None; }
        let b = self.bkt.len()-1;
        self.insert_at(b, self.bkt[b].len(), key, val);
        None
    }

    /// キーに対応する要素を削除して値を返す。$O(\sqrt{N})$
    pub fn remove(&mut self, key: impl Borrow<K>) -> Option<V> {
        let key = key.borrow();
        if let Some((b, idx)) = self.partition_point_pos(|k| k < key) && self.bkt[b][idx].0 == *key { return Some(self.remove_at(b, idx).1); }
        None
    }

    pub fn first(&self) -> Option<(&K, &V)> { self.bkt.first()?.first().map(|(k, v)| (k, v)) }
    pub fn last(&self) -> Option<(&K, &V)> { self.bkt.last()?.last().map(|(k, v)| (k, v)) }
    pub fn nth(&self, i: usize) -> Option<(&K, &V)> { let (b, idx) = self.locate(i)?; let (k, v) = &self.bkt[b][idx]; Some((k, v)) }
    pub fn nth_mut(&mut self, i: usize) -> Option<(&K, &mut V)> { let (b, idx) = self.locate(i)?; let (k, v) = &mut self.bkt[b][idx]; Some((k, v)) }

    /// `i` 番目の要素を削除して `(key, val)` を返す。$O(\sqrt{N})$
    ///
    /// # Panics
    ///
    /// if not `i < self.len()`
    pub fn remove_nth(&mut self, i: usize) -> (K, V) { let (b, idx) = self.locate(i).unwrap(); self.remove_at(b, idx) }

    /// `key` 以上の最小要素のインデックス（`key` 未満の要素数）を返す。$O(\log N)$
    pub fn lower_bound(&self, key: impl Borrow<K>) -> usize { let key = key.borrow(); self.partition_point(|k| k < key) }

    /// `key` より大きい最小要素のインデックス（`key` 以下の要素数）を返す。$O(\log N)$
    pub fn upper_bound(&self, key: impl Borrow<K>) -> usize { let key = key.borrow(); self.partition_point(|k| k <= key) }

    /// `pred` が `true` から `false` に切り替わる最初の位置を返す。$O(\log N)$
    pub fn partition_point(&self, pred: impl FnMut(&K) -> bool) -> usize {
        self.partition_point_pos(pred).map_or(self.len(), |(b, idx)| self.off[b] as usize + idx)
    }

    pub fn iter(&self) -> impl DoubleEndedIterator<Item = (&K, &V)> { self.bkt.iter().flatten().map(|(k, v)| (k, v)) }
    pub fn iter_mut(&mut self) -> impl DoubleEndedIterator<Item = (&K, &mut V)> { self.bkt.iter_mut().flatten().map(|(k, v)| (&*k, v)) }
}

impl<K: Ord + Clone, V> Default for BucketMap<K, V> { fn default() -> Self { Self::new() } }

impl<K: Ord + Clone, V> FromIterator<(K, V)> for BucketMap<K, V> {
    fn from_iter<I: IntoIterator<Item = (K, V)>>(iter: I) -> Self {
        let mut v: Vec<(K, V)> = iter.into_iter().collect();
        v.sort_by(|a, b| a.0.cmp(&b.0));
        // 重複キーは後の値を採用する (BTreeMap::from_iter と同じ)
        v.dedup_by(|a, b| a.0 == b.0 && { std::mem::swap(&mut a.1, &mut b.1); true });
        let mut res = Self::new();
        res.off.push(v.len() as _);
        res.bkt.push(v);
        res.rebuild();
        res
    }
}

impl<K, V> IntoIterator for BucketMap<K, V> { type Item = (K, V); type IntoIter = std::iter::Flatten<std::vec::IntoIter<Vec<(K, V)>>>; fn into_iter(self) -> Self::IntoIter { self.bkt.into_iter().flatten() } }
impl<K: Ord + Clone, V> Index<&K> for BucketMap<K, V> { type Output = V; fn index(&self, key: &K) -> &Self::Output { self.get(key).unwrap() } }
impl<K: Ord + Clone + Debug, V: Debug> Debug for BucketMap<K, V> { fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result { f.debug_map().entries(self.iter()).finish() } }



#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn assert_invariants<K: Ord + Debug, V>(map: &BucketMap<K, V>) {
        assert_eq!(map.max.len(), map.bkt.len());
        assert_eq!(map.off.len(), map.bkt.len()+1);
        assert_eq!(map.off[0], 0);
        let mut acc = 0u32;
        let mut prev: Option<&K> = None;
        for (i, b) in map.bkt.iter().enumerate() {
            assert!(!b.is_empty());
            for (k, _) in b {
                if let Some(p) = prev { assert!(p < k); }
                prev = Some(k);
            }
            assert_eq!(&map.max[i], &b.last().unwrap().0);
            acc += b.len() as u32;
            assert_eq!(map.off[i+1], acc);
        }
    }

    #[test]
    fn test_basic_and_from_iter() {
        let mut map = BucketMap::new();
        assert!(map.is_empty());
        assert_eq!(map.first(), None);
        assert_eq!(map.last(), None);
        assert_eq!(map.get(&1), None);
        assert_eq!(map.remove(&1), None);
        assert_eq!(map.lower_bound(&1), 0);
        assert_eq!(map.upper_bound(&1), 0);

        assert_eq!(map.insert(20, "b"), None);
        assert_eq!(map.insert(10, "a"), None);
        assert_eq!(map.insert(30, "c"), None);
        assert_eq!(map.insert(20, "B"), Some("b"));
        assert_invariants(&map);

        assert_eq!(map.len(), 3);
        assert_eq!(map.first(), Some((&10, &"a")));
        assert_eq!(map.last(), Some((&30, &"c")));
        assert_eq!(map.get(&20), Some(&"B"));
        assert_eq!(map[&20], "B");
        assert_eq!(map.nth(1), Some((&20, &"B")));
        *map.nth_mut(1).unwrap().1 = "BB";
        assert_eq!(map.get(&20), Some(&"BB"));
        assert_eq!(map.lower_bound(10), 0);
        assert_eq!(map.lower_bound(&15), 1);
        assert_eq!(map.lower_bound(20), 1);
        assert_eq!(map.lower_bound(&30), 2);
        assert_eq!(map.lower_bound(31), 3);
        assert_eq!(map.upper_bound(20), 2);
        assert_eq!(map.upper_bound(&30), 3);
        assert_eq!(map.get(20), Some(&"BB"));
        assert_eq!(map.remove(20), Some("BB"));
        assert_eq!(map.remove_nth(0), (10, "a"));
        assert_eq!(map.remove_nth(0), (30, "c"));
        assert!(map.is_empty());
        assert_invariants(&map);

        assert_invariants(&std::iter::empty::<(i32, i32)>().collect::<BucketMap<_, _>>());
        assert!(BucketMap::<i32, i32>::default().is_empty());
        let mut built: BucketMap<i32, i32> = [(3, 1), (1, 10), (3, 2), (2, 20), (1, 30)].into_iter().collect();
        assert_invariants(&built);
        assert_eq!(built.iter().map(|(&k, &v)| (k, v)).collect::<Vec<_>>(), vec![(1, 30), (2, 20), (3, 2)]);
        assert_eq!(format!("{built:?}"), "{1: 30, 2: 20, 3: 2}");
        for (_, v) in built.iter_mut() { *v += 1; }
        assert_eq!(built.into_iter().collect::<Vec<_>>(), vec![(1, 31), (2, 21), (3, 3)]);
    }

    #[test]
    fn test_random_against_btreemap() {
        let mut state: u64 = 0x1234_5678_9abc_def0;
        let mut next = || {
            state ^= state<<13;
            state ^= state>>7;
            state ^= state<<17;
            state as usize
        };

        let mut bm = BucketMap::new();
        let mut bt = BTreeMap::new();

        for step in 0..8000 {
            let k = (next()%1000) as i32;
            match next()%7 {
                0 | 1 => assert_eq!(bm.insert(k, step), bt.insert(k, step)),
                2 => assert_eq!(bm.remove(&k), bt.remove(&k)),
                3 if !bt.is_empty() => {
                    let i = next()%bt.len();
                    let (&ek, &ev) = bt.iter().nth(i).unwrap();
                    assert_eq!(bm.nth(i), Some((&ek, &ev)));
                    assert_eq!(bm.remove_nth(i), (ek, ev));
                    bt.remove(&ek);
                }
                4 => {
                    assert_eq!(bm.get(&k), bt.get(&k));
                    assert_eq!(bm.contains_key(&k), bt.contains_key(&k));
                }
                5 => {
                    assert_eq!(bm.lower_bound(&k), bt.range(..k).count());
                    assert_eq!(bm.upper_bound(&k), bt.range(..=k).count());
                    assert_eq!(bm.partition_point(|&kk| kk < k), bt.range(..k).count());
                }
                6 if !bt.is_empty() => {
                    if let Some(v) = bm.get_mut(&k) { *v += 1; *bt.get_mut(&k).unwrap() += 1; }
                }
                _ => {}
            }
            assert_eq!(bm.len(), bt.len());
            if step%250 == 0 {
                assert_invariants(&bm);
                assert_eq!(bm.first(), bt.first_key_value());
                assert_eq!(bm.last(), bt.last_key_value());
                assert!(bm.iter().eq(bt.iter()));
                assert!(bm.iter().rev().eq(bt.iter().rev()));
            }
        }
        assert_invariants(&bm);
        assert!(bm.iter().eq(bt.iter()));

        let mut big: BucketMap<i32, i32> = (0..3000).map(|x| (x, x)).collect();
        for x in (0..3000).filter(|x| x%60 != 0) { assert_eq!(big.remove(&x), Some(x)); }
        assert_invariants(&big);
        assert!(big.bkt.len() <= 16);
    }
}
