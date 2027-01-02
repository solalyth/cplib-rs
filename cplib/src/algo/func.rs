pub fn next_permutation<T: Ord>(v: &mut [T]) -> bool {
   let Some(i) = v.windows(2).rposition(|w| w[0] < w[1]) else { return false; };
   let j = v.iter().rposition(|e| e > &v[i]).unwrap();
   v.swap(i, j);
   v[i+1..].reverse();
   true
}

pub fn prev_permutation<T: Ord>(v: &mut [T]) -> bool {
   let Some(i) = v.windows(2).rposition(|w| w[0] > w[1]) else { return false; };
   let j = v.iter().rposition(|e| e < &v[i]).unwrap();
   v.swap(i, j);
   v[i+1..].reverse();
   true
}

pub fn minmax<T: PartialOrd>(x: T, y: T) -> (T, T) { if x < y {(x, y)} else {(y, x)} }

pub fn run_length<T: PartialEq>(iter: impl IntoIterator<Item = T>) -> Vec<(T, usize, usize)> {
    iter.into_iter().enumerate().fold(vec![], |mut v, (i, t)| {
        if let Some(r) = v.last_mut() && t == r.0 { r.2 += 1; } else { v.push((t, i, i+1)); }
        v
    })
}



#[macro_export]
/// `high` に対して `2*high - 2` が表現可能か気を付ける。
macro_rules! binary_search {
    ($low:expr, $high:expr) => {{
        let (l, h) = ($low, $high);
        if 1 < h.wrapping_sub(l) { Some(h.wrapping_add(l)/2) } else { None }
    }}
}



#[cfg(test)]
mod tests {
    #[test]
    fn test_binary_search_neg1_usize() {
        for n in 0..=10usize {
            for target in 0..=n {
                let (mut ok, mut ng) = (!0usize, n);
                while let Some(m) = crate::binary_search!(ok, ng) {
                    if m < target { ok = m; } else { ng = m; }
                }
                assert_eq!(ng, target);
            }
        }
    }

    #[test]
    fn test_run_length() {
        assert_eq!(super::run_length(Vec::<i32>::new()), vec![]);
        assert_eq!(super::run_length([1, 1, 2, 3, 3, 3, 1]), vec![(1, 0, 2), (2, 2, 3), (3, 3, 6), (1, 6, 7)]);
    }
}
