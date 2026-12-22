//! Suffix Tree (SA-IS + LCP + Monotonic Stack, O(N))

use std::ops::Index;
use crate::cplib::{ds::csr::Edge, graph::tree::Tree, seq::sa_lcp::sa_lcp};

pub struct SuffixTree {
    s: Vec<u32>,
    sa: Vec<usize>,
    par: Vec<usize>,
    children: Edge,
    str_depth: Vec<usize>,
    edge_range: Vec<(usize, usize)>,
    sa_range: Vec<(usize, usize)>,
    suffix_id: Vec<usize>,
    leaf_node: Vec<usize>,
    ord: Vec<usize>,
}

impl SuffixTree {
    /// 配列 `s` の Suffix Tree を `O(N)` (文字種が大きい場合は `O(N log N)`) で構築する。
    ///
    /// 末尾に暗黙の最小番兵 `$` があるものとして全 `N` 個の suffix が葉になるが、
    /// `str_depth` や `edge_range` には `$` を含めない (`0..=N` の範囲に収まる)。
    pub fn new(s: &[u32]) -> Self {
        let s = s.to_vec();
        let n = s.len();
        if n == 0 {
            return Self {
                s,
                sa: vec![],
                par: vec![!0],
                children: Edge { dat: vec![], idx: vec![0, 0] },
                str_depth: vec![0],
                edge_range: vec![(0, 0)],
                sa_range: vec![(0, 0)],
                suffix_id: vec![!0],
                leaf_node: vec![],
                ord: vec![0],
            };
        }

        let (sa, lcp) = sa_lcp(&s);
        let mut par = Vec::with_capacity(2 * n);
        let mut str_depth = Vec::with_capacity(2 * n);
        let mut sa_l = Vec::with_capacity(2 * n);
        let mut sa_r = Vec::with_capacity(2 * n);
        let mut suffix_id = Vec::with_capacity(2 * n);
        let mut leaf_node = vec![0; n];

        // Root node 0
        par.push(!0);
        str_depth.push(0);
        sa_l.push(0);
        sa_r.push(n);
        suffix_id.push(!0);

        let mut stk = vec![0usize];
        for i in 0..n {
            let h = if i == 0 { 0 } else { lcp[i - 1] };
            let mut last_pop = !0;
            while let Some(&top) = stk.last() {
                if str_depth[top] > h || (str_depth[top] == h && suffix_id[top] != !0) {
                    stk.pop();
                    sa_r[top] = i;
                    last_pop = top;
                } else {
                    break;
                }
            }
            let top = *stk.last().unwrap();
            let p = if str_depth[top] < h {
                let mid = par.len();
                par.push(top);
                str_depth.push(h);
                sa_l.push(sa_l[last_pop]);
                sa_r.push(0);
                suffix_id.push(!0);
                par[last_pop] = mid;
                stk.push(mid);
                mid
            } else {
                top
            };

            let k = sa[i];
            let leaf = par.len();
            par.push(p);
            str_depth.push(n - k);
            sa_l.push(i);
            sa_r.push(i + 1);
            suffix_id.push(k);
            leaf_node[k] = leaf;
            stk.push(leaf);
        }
        while let Some(u) = stk.pop() {
            sa_r[u] = n;
        }

        let m = par.len();
        let mut edge_range = vec![(0, 0); m];
        let mut sa_range = vec![(0, 0); m];
        for v in 0..m {
            sa_range[v] = (sa_l[v], sa_r[v]);
            if v > 0 {
                let k = sa[sa_l[v]];
                edge_range[v] = (k + str_depth[par[v]], k + str_depth[v]);
            }
        }

        // Build CSR children in lexicographical (node creation) order
        let mut idx = vec![0usize; m + 2];
        for v in 1..m {
            idx[par[v] + 2] += 1;
        }
        for v in 0..=m {
            idx[v + 1] += idx[v];
        }
        let mut dat = vec![0usize; idx.pop().unwrap()];
        for v in 1..m {
            let p = par[v];
            dat[idx[p + 1]] = v;
            idx[p + 1] += 1;
        }
        let children = Edge { dat, idx };

        // DFS pre-order
        let mut ord = Vec::with_capacity(m);
        let mut dfs = vec![0usize];
        while let Some(v) = dfs.pop() {
            ord.push(v);
            dfs.extend(children[v].iter().rev());
        }

        Self { s, sa, par, children, str_depth, edge_range, sa_range, suffix_id, leaf_node, ord }
    }

    /// ASCII 文字列 `s` から Suffix Tree を構築する。
    pub fn from_chars(s: &[char]) -> Self {
        let u: Vec<u32> = s.iter().map(|&c| c as u32).collect();
        Self::new(&u)
    }

    pub fn len(&self) -> usize { self.par.len() }
    pub fn str_len(&self) -> usize { self.s.len() }
    pub fn par(&self, v: usize) -> usize { self.par[v] }
    pub fn children(&self, v: usize) -> &[usize] { &self.children[v] }
    pub fn str_depth(&self, v: usize) -> usize { self.str_depth[v] }
    pub fn edge_range(&self, v: usize) -> (usize, usize) { self.edge_range[v] }
    pub fn edge_slice(&self, v: usize) -> &[u32] {
        let (l, r) = self.edge_range[v];
        &self.s[l..r]
    }
    pub fn edge_len(&self, v: usize) -> usize {
        let (l, r) = self.edge_range[v];
        r - l
    }
    pub fn sa(&self) -> &[usize] { &self.sa }
    pub fn sa_range(&self, v: usize) -> (usize, usize) { self.sa_range[v] }
    pub fn count_node(&self, v: usize) -> usize { self.sa_range[v].1 - self.sa_range[v].0 }
    pub fn suffix_id(&self, v: usize) -> usize { self.suffix_id[v] }
    pub fn is_leaf(&self, v: usize) -> bool { self.suffix_id[v] != !0 }
    pub fn leaf_node(&self, k: usize) -> usize { self.leaf_node[k] }
    pub fn order(&self) -> &[usize] { &self.ord }

    /// ノード `v` から先頭文字 `c` で遷移できる子ノードを二分探索で返す。
    pub fn child(&self, v: usize, c: u32) -> Option<usize> {
        let ch = &self.children[v];
        if ch.is_empty() { return None; }
        let start = usize::from(self.edge_len(ch[0]) == 0);
        let slice = &ch[start..];
        let idx = slice.binary_search_by_key(&c, |&u| self.s[self.edge_range[u].0]).ok()?;
        Some(slice[idx])
    }

    /// パターン `pat` を根から辿り、`Some((v, offset))` を返す。
    ///
    /// `pat` は `v` の親から `v` へ向かう辺の `offset` 文字目で一致する。
    /// `pat` が空の場合は `Some((0, 0))` を返す。
    pub fn find(&self, pat: &[u32]) -> Option<(usize, usize)> {
        if pat.is_empty() { return Some((0, 0)); }
        let mut v = 0;
        let mut i = 0;
        while i < pat.len() {
            let c = self.child(v, pat[i])?;
            let edge = self.edge_slice(c);
            let m = edge.len().min(pat.len() - i);
            if pat[i..i + m] != edge[..m] { return None; }
            if pat.len() - i <= edge.len() {
                return Some((c, pat.len() - i));
            }
            i += edge.len();
            v = c;
        }
        unreachable!()
    }

    /// 非空パターン `pat` の出現回数を返す (`pat` が空のときは `str_len()`)。
    pub fn count(&self, pat: &[u32]) -> usize {
        self.find(pat).map_or(0, |(v, _)| self.count_node(v))
    }

    /// 異なる非空部分文字列の個数を返す。
    pub fn distinct_substrings(&self) -> usize {
        (1..self.len()).map(|v| self.edge_len(v)).sum()
    }

    /// `graph::tree::Tree` へ変換する。
    pub fn to_tree(&self) -> Tree {
        Tree::new(0, (1..self.len()).map(|v| (self.par[v], v)))
    }
}

impl Index<usize> for SuffixTree {
    type Output = [usize];
    fn index(&self, v: usize) -> &Self::Output { &self.children[v] }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn empty_and_single() {
        let st0 = SuffixTree::new(&[]);
        assert_eq!(st0.len(), 1);
        assert_eq!(st0.distinct_substrings(), 0);
        assert_eq!(st0.find(&[1]), None);
        let mut t0 = st0.to_tree();
        t0.calc_et();
        assert_eq!(t0.size(0), 1);

        let st1 = SuffixTree::from_chars(&['a']);
        assert_eq!(st1.len(), 2);
        assert_eq!(st1.distinct_substrings(), 1);
        assert_eq!(st1.count(&['a' as u32]), 1);
        assert_eq!(st1.count(&['b' as u32]), 0);
    }

    #[test]
    fn exhaustive_ternary() {
        for n in 0..=6 {
            let mut p = 1;
            for _ in 0..n { p *= 3; }
            for mask in 0..p {
                let mut x = mask;
                let mut s = Vec::with_capacity(n);
                for _ in 0..n {
                    s.push((x % 3) as u32);
                    x /= 3;
                }
                let st = SuffixTree::new(&s);

                // Count all non-empty substrings naively
                let mut occ: HashMap<Vec<u32>, usize> = HashMap::new();
                for l in 0..n {
                    for r in l + 1..=n {
                        *occ.entry(s[l..r].to_vec()).or_insert(0) += 1;
                    }
                }
                assert_eq!(st.distinct_substrings(), occ.len());

                // Check find & count for all substrings and non-existing strings
                for (sub, &cnt) in &occ {
                    assert_eq!(st.count(sub), cnt);
                }
                assert_eq!(st.count(&[99]), 0);

                // Verify tree structure, edge slices, sa_range, and DFS order
                assert_eq!(st.order().len(), st.len());
                for &v in st.order() {
                    if v > 0 {
                        let p = st.par(v);
                        assert_eq!(st.str_depth(v) - st.str_depth(p), st.edge_len(v));
                    }
                    let (l, r) = st.sa_range(v);
                    if st.is_leaf(v) {
                        assert_eq!(r - l, 1);
                        assert_eq!(st.leaf_node(st.suffix_id(v)), v);
                        assert_eq!(st.sa()[l], st.suffix_id(v));
                    } else if v > 0 {
                        assert!(st[v].len() >= 2);
                    }
                }
            }
        }
    }

    #[test]
    fn to_tree_lca_matches_lcp() {
        let chars: Vec<char> = "abracadabra".chars().collect();
        let st = SuffixTree::from_chars(&chars);
        let mut tree = st.to_tree();
        tree.calc_et();
        for i in 0..chars.len() {
            for j in 0..chars.len() {
                let u = st.leaf_node(i);
                let v = st.leaf_node(j);
                let lca = tree.lca(u, v);
                let naive_lcp = chars[i..].iter().zip(&chars[j..]).take_while(|(a, b)| a == b).count();
                assert_eq!(st.str_depth(lca), naive_lcp);
            }
        }
    }
}
