use std::fmt::{Debug, Formatter};
use std::ops::Index;

/// Bucket Set (平方分割による順序付き集合)
///
/// 昇順に並んだ要素を複数のバケット (`Vec<Vec<T>>`) に分割して管理する。
/// 各バケットの最大値 `max` と開始位置の累積和 `off` (`Vec<u32>`) を別配列で保持し、
/// 要素探索と順位・k 番目アクセスをともに $O(\log N)$ で行う。
///
/// 1 バケットの長さが $\max(\lfloor B/2 \rfloor, 64)$（$B$ はバケット数）を超えると半分に分割する。
/// 挿入・削除コストはバケット内 `memmove`（$\propto S \cdot \mathrm{sizeof}(T)$）と `off` 加算（$\propto 4B$）の和であり、
/// 分割比 $S/B = 1/2$ で定常時に $B \approx \sqrt{2N}$、バケット長 $S \approx \sqrt{N/2}$ となる。
///
/// # バケット維持ルール
///
/// 1. **分割 (`insert_at`)**：バケット長 $S$ が $\max(\lfloor B/2 \rfloor, 64)$ を超えたら半分に分割する（下限 64 は序盤の細分化防止）。
/// 2. **空バケット削除 (`remove_at`)**：要素数 0 になったバケットは即削除し、全バケット非空を保つ。
/// 3. **再構築 (`rebuild`)**：削除で $16 < B$ かつ $4N < B^2$（平均長 $< B/4$）になったら均等に $B \approx \sqrt{2N}$ 個へ作り直す。
///
/// # 計算量
///
/// - `first`, `last`: $O(1)$
/// - `contains`, `nth`, `lower_bound`, `upper_bound`: $O(\log N)$
/// - `insert`, `remove`, `remove_nth`: $O(\sqrt{N})$
/// - `merge`: $O(\min(|A|, |B|) \sqrt{\max(|A|, |B|)})$
/// - `FromIterator`: $O(N \log N)$
///
/// # 搭載機能
///
/// - `Clone`, `Debug`, `Default`, `FromIterator`, `Index<usize>`, `IntoIterator`
#[derive(Clone)]
pub struct BucketSet<T> {
    bkt: Vec<Vec<T>>,
    max: Vec<T>,
    off: Vec<u32>,
}

impl<T: Ord + Clone> BucketSet<T> {
    const MIN_B: usize = 64;

    pub fn new() -> Self {
        Self { bkt: vec![], max: vec![], off: vec![0] }
    }

    pub fn len(&self) -> usize { *self.off.last().unwrap() as _ }
    pub fn is_empty(&self) -> bool { self.len() == 0 }

    fn lower_bound_pos(&self, x: &T) -> Option<(usize, usize)> {
        let b = self.max.partition_point(|m| m < x);
        if b == self.bkt.len() { return None; }
        let bkt = &self.bkt[b];
        Some((b, bkt[..bkt.len()-1].partition_point(|v| v < x)))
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

    fn insert_at(&mut self, b: usize, idx: usize, x: T) {
        if idx == self.bkt[b].len() { self.max[b] = x.clone(); }
        self.bkt[b].insert(idx, x);
        for x in &mut self.off[b+1..] { *x += 1; }
        if (self.bkt.len()/2).max(Self::MIN_B) < self.bkt[b].len() {
            let mid = self.bkt[b].len()/2;
            let r = self.bkt[b].split_off(mid);
            let lm = self.bkt[b].last().unwrap().clone();
            let rm = std::mem::replace(&mut self.max[b], lm);
            let mo = self.off[b] + mid as u32;
            self.bkt.insert(b+1, r);
            self.max.insert(b+1, rm);
            self.off.insert(b+1, mo);
        }
    }

    fn remove_at(&mut self, b: usize, idx: usize) -> T {
        let res = self.bkt[b].remove(idx);
        for o in &mut self.off[b+1..] { *o -= 1; }
        if self.bkt[b].is_empty() {
            self.bkt.remove(b);
            self.max.remove(b);
            self.off.remove(b+1);
        } else if idx == self.bkt[b].len() {
            self.max[b] = self.bkt[b].last().unwrap().clone();
        }
        if 16 < self.bkt.len() && self.len()*4 < self.bkt.len()*self.bkt.len() { self.rebuild(); }
        res
    }

    fn rebuild(&mut self) {
        let n = self.len();
        let nb = n.div_ceil(Self::MIN_B/2).min(((n as f64)*2.0).sqrt().ceil() as usize);
        let mut iter = std::mem::take(&mut self.bkt).into_iter().flatten();
        self.bkt = Vec::with_capacity(nb);
        self.max.clear();
        self.off.clear();
        self.off.push(0);
        let mut m = 0u32;
        for i in 0..nb {
            let cur: Vec<T> = iter.by_ref().take(n*(i+1)/nb - n*i/nb).collect();
            self.max.push(cur.last().unwrap().clone());
            m += cur.len() as u32;
            self.off.push(m);
            self.bkt.push(cur);
        }
    }

    pub fn contains(&self, x: &T) -> bool {
        let Some((b, idx)) = self.lower_bound_pos(x) else { return false; };
        &self.bkt[b][idx] == x
    }

    /// 要素を挿入する。新規追加された場合は `true` を返す。$O(\sqrt{N})$
    pub fn insert(&mut self, x: T) -> bool {
        if let Some((b, idx)) = self.lower_bound_pos(&x) {
            if self.bkt[b][idx] == x { return false; }
            self.insert_at(b, idx, x);
            return true;
        }
        if self.is_empty() {
            self.max.push(x.clone());
            self.bkt.push(vec![x]);
            self.off.push(1);
            return true;
        }
        let b = self.bkt.len()-1;
        self.insert_at(b, self.bkt[b].len(), x);
        true
    }

    /// 要素を削除する。存在した場合は `true` を返す。$O(\sqrt{N})$
    pub fn remove(&mut self, x: &T) -> bool {
        let Some((b, idx)) = self.lower_bound_pos(x) else { return false; };
        if &self.bkt[b][idx] != x { return false; }
        self.remove_at(b, idx);
        true
    }

    /// `other` の要素をすべて統合する（小さい方を大きい方にマージ）。
    pub fn merge(&mut self, mut other: Self) {
        if self.len() < other.len() { std::mem::swap(self, &mut other); }
        for x in other { self.insert(x); }
    }

    pub fn first(&self) -> Option<&T> { self.bkt.first()?.first() }
    pub fn last(&self) -> Option<&T> { self.bkt.last()?.last() }

    /// 0-indexed で `i` 番目の要素を返す。$O(\log N)$
    pub fn nth(&self, i: usize) -> Option<&T> {
        let (b, idx) = self.locate(i)?;
        Some(&self.bkt[b][idx])
    }

    /// 0-indexed で `i` 番目の要素を削除して返す。$O(\sqrt{N})$
    ///
    /// # Panics
    ///
    /// if not `i < self.len()`
    pub fn remove_nth(&mut self, i: usize) -> T {
        let (b, idx) = self.locate(i).unwrap();
        self.remove_at(b, idx)
    }

    /// `x` 以上の最小要素のインデックス（`x` 未満の要素数）を返す。$O(\log N)$
    pub fn lower_bound(&self, x: &T) -> usize {
        self.lower_bound_pos(x).map_or(self.len(), |(b, idx)| self.off[b] as usize + idx)
    }

    /// `x` より大きい最小要素のインデックス（`x` 以下の要素数）を返す。$O(\log N)$
    pub fn upper_bound(&self, x: &T) -> usize {
        let b = self.max.partition_point(|m| m <= x);
        if b == self.bkt.len() { return self.len(); }
        let bkt = &self.bkt[b];
        self.off[b] as usize + bkt[..bkt.len()-1].partition_point(|v| v <= x)
    }

    pub fn iter(&self) -> std::iter::Flatten<std::slice::Iter<'_, Vec<T>>> {
        self.bkt.iter().flatten()
    }
}

impl<T: Ord + Clone> Default for BucketSet<T> { fn default() -> Self { Self::new() } }

impl<T: Ord + Clone> FromIterator<T> for BucketSet<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut v: Vec<T> = iter.into_iter().collect();
        v.sort();
        v.dedup();

        let n = v.len();
        let nb = n.div_ceil(Self::MIN_B/2).min(((n as f64)*2.0).sqrt().ceil() as usize);
        let mut bkt = Vec::with_capacity(nb);
        let mut max = Vec::with_capacity(nb);
        let mut off = Vec::with_capacity(nb+1);
        off.push(0);
        let mut iter = v.into_iter();
        let mut m = 0u32;
        for i in 0..nb {
            let cur: Vec<T> = iter.by_ref().take(n*(i+1)/nb - n*i/nb).collect();
            max.push(cur.last().unwrap().clone());
            m += cur.len() as u32;
            off.push(m);
            bkt.push(cur);
        }
        Self { bkt, max, off }
    }
}

impl<T> IntoIterator for BucketSet<T> { type Item = T; type IntoIter = std::iter::Flatten<std::vec::IntoIter<Vec<T>>>; fn into_iter(self) -> Self::IntoIter { self.bkt.into_iter().flatten() } }
impl<T: Ord + Clone> Index<usize> for BucketSet<T> { type Output = T; fn index(&self, i: usize) -> &Self::Output { self.nth(i).unwrap() } }
impl<T: Ord + Clone + Debug> Debug for BucketSet<T> { fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result { f.debug_set().entries(self.iter()).finish() } }



#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn assert_invariants<T: Ord + Debug>(set: &BucketSet<T>) {
        assert_eq!(set.max.len(), set.bkt.len());
        assert_eq!(set.off.len(), set.bkt.len()+1);
        assert_eq!(set.off[0], 0);
        let mut acc = 0u32;
        let mut prev: Option<&T> = None;
        for (i, b) in set.bkt.iter().enumerate() {
            assert!(!b.is_empty());
            for x in b {
                if let Some(p) = prev { assert!(p < x); }
                prev = Some(x);
            }
            assert_eq!(&set.max[i], b.last().unwrap());
            acc += b.len() as u32;
            assert_eq!(set.off[i+1], acc);
        }
    }

    #[test]
    fn test_basic_and_merge() {
        assert_invariants(&std::iter::empty::<i32>().collect::<BucketSet<_>>());
        assert!(BucketSet::<i32>::default().is_empty());
        let mut a: BucketSet<i32> = [3, 1, 4, 1, 5].into_iter().collect();
        let b: BucketSet<i32> = (0..200).map(|x| x*2).collect();
        assert_invariants(&a);
        assert_invariants(&b);
        assert_eq!(format!("{a:?}"), "{1, 3, 4, 5}");

        a.merge(b);
        a.merge(BucketSet::new());
        a.merge([1, 5, 399].into_iter().collect());
        assert_invariants(&a);
        assert_eq!(a.len(), 204);
        assert_eq!(a.first(), Some(&0));
        assert_eq!(a.last(), Some(&399));
        assert_eq!(a.lower_bound(&5), 5);
        assert_eq!(a.upper_bound(&5), 6);
        assert_eq!(a[5], 5);
        assert_eq!(a.remove_nth(0), 0);
        assert!(a.remove(&5));
        assert!(!a.remove(&5));
        assert_invariants(&a);
        assert_eq!(a.iter().rev().copied().collect::<Vec<_>>(), a.clone().into_iter().rev().collect::<Vec<_>>());
    }

    #[test]
    fn test_random_against_btreeset() {
        let mut state: u64 = 0x1234_5678_9abc_def0;
        let mut next = || {
            state ^= state<<13;
            state ^= state>>7;
            state ^= state<<17;
            state as usize
        };

        let mut bs = BucketSet::new();
        let mut bt = BTreeSet::new();
        for step in 0..6000 {
            let k = (next()%1000) as i32;
            match next()%6 {
                0 | 1 => assert_eq!(bs.insert(k), bt.insert(k)),
                2 => assert_eq!(bs.remove(&k), bt.remove(&k)),
                3 if !bt.is_empty() => {
                    let i = next()%bt.len();
                    let &ek = bt.iter().nth(i).unwrap();
                    assert_eq!(bs.nth(i), Some(&ek));
                    assert_eq!(bs.remove_nth(i), ek);
                    bt.remove(&ek);
                }
                4 => assert_eq!(bs.contains(&k), bt.contains(&k)),
                _ => {
                    assert_eq!(bs.lower_bound(&k), bt.range(..k).count());
                    assert_eq!(bs.upper_bound(&k), bt.range(..=k).count());
                }
            }
            assert_eq!(bs.len(), bt.len());
            if step%300 == 0 {
                assert_invariants(&bs);
                assert!(bs.iter().eq(bt.iter()));
            }
        }
        assert_invariants(&bs);
        assert!(bs.iter().eq(bt.iter()));

        let mut big: BucketSet<i32> = (0..3000).collect();
        for x in (0..3000).filter(|x| x%60 != 0) { assert!(big.remove(&x)); }
        assert_invariants(&big);
        assert!(big.bkt.len() <= 16);
    }
}
