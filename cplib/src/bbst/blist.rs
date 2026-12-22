use std::fmt::{Debug, Formatter};
use std::ops::{Index, IndexMut};

/// Bucket List (平方分割による可変長配列)
///
/// 要素を複数のバケット (`Vec<Vec<T>>`) に分割して管理するリスト。
/// 各バケットの開始位置の累積和 `offsets` を保持することで、アクセスと `partition_point` を $O(\log N)$ で行う。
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
/// - `Clone`, `Debug`, `Index<usize>`, `IndexMut<usize>`, `IntoIterator`
#[derive(Clone)]
pub struct List<T> {
    buckets: Vec<Vec<T>>,
    offsets: Vec<usize>,
}

impl<T> List<T> {
    const BUCKET_RATIO: usize = 16;
    const SPLIT_RATIO: usize = 24;

    pub fn new() -> Self {
        Self { buckets: vec![], offsets: vec![0] }
    }

    pub fn len(&self) -> usize { *self.offsets.last().unwrap() }
    pub fn is_empty(&self) -> bool { self.len() == 0 }

    pub fn clear(&mut self) {
        self.buckets.clear();
        self.offsets.truncate(1);
    }

    fn locate(&self, i: usize) -> Option<(usize, usize)> {
        let len = self.len();
        if i >= len { return None; }
        if i == 0 { return Some((0, 0)); }
        if i + 1 == len {
            let b = self.buckets.len() - 1;
            return Some((b, self.buckets[b].len() - 1));
        }
        let b = self.offsets.partition_point(|&o| o <= i) - 1;
        Some((b, i - self.offsets[b]))
    }

    fn insert_at(&mut self, b: usize, i: usize, x: T) {
        self.buckets[b].insert(i, x);
        for o in &mut self.offsets[b + 1..] { *o += 1; }
        if self.buckets[b].len() > self.buckets.len() * Self::SPLIT_RATIO {
            let mid = self.buckets[b].len() >> 1;
            let right = self.buckets[b].split_off(mid);
            let mid_offset = self.offsets[b] + mid;
            self.buckets.insert(b + 1, right);
            self.offsets.insert(b + 1, mid_offset);
        }
    }

    fn remove_at(&mut self, b: usize, i: usize) -> T {
        let res = self.buckets[b].remove(i);
        for o in &mut self.offsets[b + 1..] { *o -= 1; }
        if self.buckets[b].is_empty() {
            self.buckets.remove(b);
            self.offsets.remove(b + 1);
        }
        res
    }

    pub fn get(&self, i: usize) -> Option<&T> {
        let (b, idx) = self.locate(i)?;
        Some(&self.buckets[b][idx])
    }

    pub fn get_mut(&mut self, i: usize) -> Option<&mut T> {
        let (b, idx) = self.locate(i)?;
        Some(&mut self.buckets[b][idx])
    }

    /// 末尾に要素を追加する。amortized $O(1)$
    pub fn push(&mut self, x: T) {
        if self.is_empty() {
            self.buckets.push(vec![x]);
            self.offsets.push(1);
            return;
        }
        let b = self.buckets.len() - 1;
        let i = self.buckets[b].len();
        self.insert_at(b, i, x);
    }

    /// 末尾の要素を削除して返す。$O(1)$
    pub fn pop(&mut self) -> Option<T> {
        if self.is_empty() { return None; }
        let b = self.buckets.len() - 1;
        let res = self.buckets[b].pop().unwrap();
        *self.offsets.last_mut().unwrap() -= 1;
        if self.buckets[b].is_empty() {
            self.buckets.pop();
            self.offsets.pop();
        }
        Some(res)
    }

    /// `i` 番目の位置に要素を挿入する。$O(\sqrt{N})$
    ///
    /// # Panics
    ///
    /// if `i > self.len()`
    pub fn insert(&mut self, i: usize, x: T) {
        let len = self.len();
        assert!(i <= len, "insertion index (is {i}) should be <= len (is {len})");
        if i == len {
            self.push(x);
            return;
        }
        let (b, idx) = self.locate(i).unwrap();
        self.insert_at(b, idx, x);
    }

    /// `i` 番目の要素を削除して返す。$O(\sqrt{N})$
    ///
    /// # Panics
    ///
    /// if `i >= self.len()`
    pub fn remove(&mut self, i: usize) -> T {
        let (b, idx) = self.locate(i)
            .unwrap_or_else(|| panic!("removal index (is {i}) should be < len (is {})", self.len()));
        self.remove_at(b, idx)
    }

    /// リスト全体を反転する。$O(N)$
    pub fn reverse(&mut self) {
        self.buckets.reverse();
        for bucket in &mut self.buckets {
            bucket.reverse();
        }
        self.rebuild_offsets();
    }

    /// `pred` が `true` から `false` に切り替わる最初の位置を返す。$O(\log N)$
    pub fn partition_point(&self, mut pred: impl FnMut(&T) -> bool) -> usize {
        let b = self.buckets.partition_point(|bucket| pred(bucket.last().unwrap()));
        if b == self.buckets.len() {
            return self.len();
        }
        let bucket = &self.buckets[b];
        self.offsets[b] + bucket[..bucket.len() - 1].partition_point(pred)
    }

    /// `at` 以降を切り離して新しい [`List`] として返す。$O(\sqrt{N})$
    ///
    /// # Panics
    ///
    /// if `at > self.len()`
    pub fn split(&mut self, at: usize) -> Self {
        let len = self.len();
        assert!(at <= len, "split index (is {at}) should be <= len (is {len})");
        if at == 0 {
            return std::mem::replace(self, Self::new());
        }
        if at == len {
            return Self::new();
        }
        let (b, idx) = self.locate(at).unwrap();
        if idx == 0 {
            let right_buckets = self.buckets.split_off(b);
            let mut right_offsets = self.offsets.split_off(b);
            self.offsets.push(at);
            for o in &mut right_offsets { *o -= at; }
            Self { buckets: right_buckets, offsets: right_offsets }
        } else {
            let mid_right = self.buckets[b].split_off(idx);
            let mut right_buckets = Vec::with_capacity(self.buckets.len() - b);
            right_buckets.push(mid_right);
            right_buckets.extend(self.buckets.drain(b + 1..));

            let mut right_offsets = Vec::with_capacity(self.offsets.len() - b);
            right_offsets.push(0);
            right_offsets.extend(self.offsets.drain(b + 1..).map(|o| o - at));
            self.offsets.push(at);

            Self { buckets: right_buckets, offsets: right_offsets }
        }
    }

    /// `other` を末尾に連結する。amortized $O(\sqrt{N + M})$
    pub fn concat(&mut self, other: Self) {
        if other.is_empty() { return; }
        if self.is_empty() {
            *self = other;
            return;
        }
        let old_len = self.len();
        let new_size = old_len + other.len();
        let new_nb = self.buckets.len() + other.buckets.len();
        if self.buckets.last().unwrap().len() + other.buckets[0].len() <= new_nb * Self::SPLIT_RATIO {
            let mut it = other.buckets.into_iter();
            self.buckets.last_mut().unwrap().extend(it.next().unwrap());
            self.buckets.extend(it);
            self.offsets.pop();
            self.offsets.extend(other.offsets.into_iter().skip(1).map(|o| o + old_len));
        } else {
            self.buckets.extend(other.buckets);
            self.offsets.extend(other.offsets.into_iter().skip(1).map(|o| o + old_len));
        }
        if self.buckets.len() > 16 && self.buckets.len() * self.buckets.len() > new_size {
            self.rebuild();
        }
    }

    fn rebuild(&mut self) {
        let n = self.len();
        if n == 0 {
            self.clear();
            return;
        }
        let num_bucket = ((n as f64 / Self::BUCKET_RATIO as f64).sqrt().ceil() as usize).max(1);
        let mut it = std::mem::take(&mut self.buckets).into_iter().flatten();
        self.buckets = Vec::with_capacity(num_bucket);
        for i in 0..num_bucket {
            let len = n * (i + 1) / num_bucket - n * i / num_bucket;
            self.buckets.push(it.by_ref().take(len).collect());
        }
        self.rebuild_offsets();
    }

    fn rebuild_offsets(&mut self) {
        self.offsets.clear();
        self.offsets.push(0);
        let mut acc = 0;
        for bucket in &self.buckets {
            acc += bucket.len();
            self.offsets.push(acc);
        }
    }

    pub fn iter(&self) -> std::iter::Flatten<std::slice::Iter<'_, Vec<T>>> {
        self.buckets.iter().flatten()
    }

    pub fn iter_mut(&mut self) -> std::iter::Flatten<std::slice::IterMut<'_, Vec<T>>> {
        self.buckets.iter_mut().flatten()
    }
}

impl<T> Index<usize> for List<T> {
    type Output = T;
    fn index(&self, i: usize) -> &Self::Output {
        self.get(i).unwrap_or_else(|| panic!("index out of bounds: the len is {} but the index is {i}", self.len()))
    }
}

impl<T> IndexMut<usize> for List<T> {
    fn index_mut(&mut self, i: usize) -> &mut Self::Output {
        let len = self.len();
        self.get_mut(i).unwrap_or_else(|| panic!("index out of bounds: the len is {len} but the index is {i}"))
    }
}

impl<T> IntoIterator for List<T> {
    type Item = T;
    type IntoIter = std::iter::Flatten<std::vec::IntoIter<Vec<T>>>;
    fn into_iter(self) -> Self::IntoIter { self.buckets.into_iter().flatten() }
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
        assert_eq!(list.offsets.len(), list.buckets.len() + 1);
        assert_eq!(list.offsets[0], 0);
        let mut acc = 0;
        for (i, b) in list.buckets.iter().enumerate() {
            assert!(!b.is_empty());
            acc += b.len();
            assert_eq!(list.offsets[i + 1], acc);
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
        assert_eq!(list.get(list.len() - 1), Some(&40));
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
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state as usize
        };

        let mut bl = List::new();
        let mut v = Vec::new();
        for x in 0..200 {
            bl.push(x);
            v.push(x);
        }

        for step in 0..5000 {
            let op = next() % 6;
            match op {
                0 => {
                    let x = step;
                    bl.push(x);
                    v.push(x);
                }
                1 => {
                    let i = next() % (v.len() + 1);
                    let x = step;
                    bl.insert(i, x);
                    v.insert(i, x);
                }
                2 if !v.is_empty() => {
                    let i = next() % v.len();
                    assert_eq!(bl.remove(i), v.remove(i));
                }
                3 => {
                    assert_eq!(bl.pop(), v.pop());
                }
                4 if !v.is_empty() => {
                    let i = next() % v.len();
                    bl[i] = step;
                    v[i] = step;
                }
                5 if step % 200 == 0 => {
                    bl.reverse();
                    v.reverse();
                }
                _ => {}
            }
            assert_eq!(bl.len(), v.len());
            if step % 100 == 0 {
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
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state as usize
        };

        let mut bl = List::new();
        let mut v = Vec::new();
        for i in 0..500 {
            let val = i * 2;
            bl.push(val);
            v.push(val);
        }
        assert_invariants(&bl);
        for q in 0..1005 {
            assert_eq!(bl.partition_point(|&x| x < q), v.partition_point(|&x| x < q));
        }

        for _ in 0..1000 {
            let at = next() % (v.len() + 1);
            let right_bl = bl.split(at);
            let right_v = v.split_off(at);
            assert_invariants(&bl);
            assert_invariants(&right_bl);
            assert_eq!(bl.len(), v.len());
            assert_eq!(right_bl.len(), right_v.len());

            if next() % 2 == 0 {
                bl.concat(right_bl);
                v.extend(right_v);
            } else {
                let mut new_bl = right_bl;
                new_bl.concat(bl);
                bl = new_bl;
                let mut new_v = right_v;
                new_v.extend(v);
                v = new_v;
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
        assert!(small.buckets.len() <= 64);
    }
}
