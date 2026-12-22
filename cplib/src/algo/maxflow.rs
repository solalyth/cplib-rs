#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Edge {
    pub from: usize,
    pub to: usize,
    pub cap: i64,
    pub flow: i64,
}

#[derive(Clone, Copy)]
struct InternalEdge {
    to: usize,
    rev: usize,
    cap: i64,
}

pub struct MaxFlow {
    n: usize,
    pos: Vec<(usize, usize)>,
    g: Vec<Vec<InternalEdge>>,
}

impl MaxFlow {
    pub fn new(n: usize) -> Self {
        Self { n, pos: vec![], g: vec![vec![]; n] }
    }

    pub fn add_edge(&mut self, from: usize, to: usize, cap: i64) -> usize {
        assert!(from < self.n && to < self.n && cap >= 0);
        let m = self.pos.len();
        let from_id = self.g[from].len();
        let to_id = self.g[to].len() + (from == to) as usize;
        self.pos.push((from, from_id));
        self.g[from].push(InternalEdge { to, rev: to_id, cap });
        self.g[to].push(InternalEdge { to: from, rev: from_id, cap: 0 });
        m
    }

    pub fn get_edge(&self, i: usize) -> Edge {
        let (from, id) = self.pos[i];
        let e = self.g[from][id];
        let re = self.g[e.to][e.rev];
        Edge { from, to: e.to, cap: e.cap + re.cap, flow: re.cap }
    }

    pub fn edges(&self) -> Vec<Edge> {
        (0..self.pos.len()).map(|i| self.get_edge(i)).collect()
    }

    pub fn change_edge(&mut self, i: usize, new_cap: i64, new_flow: i64) {
        assert!(0 <= new_flow && new_flow <= new_cap);
        let (from, id) = self.pos[i];
        let e = self.g[from][id];
        self.g[from][id].cap = new_cap - new_flow;
        self.g[e.to][e.rev].cap = new_flow;
    }

    pub fn flow(&mut self, s: usize, t: usize) -> i64 {
        self.flow_limit(s, t, i64::MAX)
    }

    pub fn flow_limit(&mut self, s: usize, t: usize, limit: i64) -> i64 {
        assert!(s < self.n && t < self.n && s != t && limit >= 0);
        let mut level = vec![!0; self.n];
        let mut iter = vec![0; self.n];
        let mut que = Vec::with_capacity(self.n);
        let mut flow = 0;

        while flow < limit {
            level.fill(!0);
            level[s] = 0;
            que.clear();
            que.push(s);
            let mut head = 0;
            while head < que.len() {
                let v = que[head];
                head += 1;
                for &e in &self.g[v] {
                    if e.cap > 0 && level[e.to] == !0 {
                        level[e.to] = level[v] + 1;
                        if e.to == t { break; }
                        que.push(e.to);
                    }
                }
            }
            if level[t] == !0 { break; }

            iter.fill(0);
            let f = Self::dfs(s, t, limit - flow, &mut self.g, &level, &mut iter);
            if f == 0 { break; }
            flow += f;
        }
        flow
    }

    fn dfs(v: usize, t: usize, mut up: i64, g: &mut [Vec<InternalEdge>], level: &[usize], iter: &mut [usize]) -> i64 {
        if v == t { return up; }
        let mut res = 0;
        while iter[v] < g[v].len() {
            let i = iter[v];
            let e = g[v][i];
            if e.cap > 0 && level[e.to] == level[v] + 1 {
                let d = Self::dfs(e.to, t, up.min(e.cap), g, level, iter);
                if d > 0 {
                    g[v][i].cap -= d;
                    g[e.to][e.rev].cap += d;
                    res += d;
                    up -= d;
                    if up == 0 { return res; }
                }
            }
            iter[v] += 1;
        }
        res
    }

    pub fn min_cut(&self, s: usize) -> Vec<bool> {
        assert!(s < self.n);
        let mut visited = vec![false; self.n];
        let mut que = Vec::with_capacity(self.n);
        visited[s] = true;
        que.push(s);
        let mut head = 0;
        while head < que.len() {
            let v = que[head];
            head += 1;
            for &e in &self.g[v] {
                if e.cap > 0 && !visited[e.to] {
                    visited[e.to] = true;
                    que.push(e.to);
                }
            }
        }
        visited
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::prelude::*;

    #[test]
    fn simple() {
        let mut mf = MaxFlow::new(4);
        assert_eq!(mf.add_edge(0, 1, 1), 0);
        assert_eq!(mf.add_edge(0, 2, 1), 1);
        assert_eq!(mf.add_edge(1, 3, 1), 2);
        assert_eq!(mf.add_edge(2, 3, 1), 3);
        assert_eq!(mf.add_edge(1, 2, 1), 4);
        assert_eq!(mf.flow(0, 3), 2);

        let cut = mf.min_cut(0);
        assert!(cut[0] && !cut[3]);
    }

    #[test]
    fn self_loop_and_change_edge() {
        let mut mf = MaxFlow::new(3);
        let e0 = mf.add_edge(0, 0, 100);
        let e1 = mf.add_edge(0, 1, 5);
        let e2 = mf.add_edge(1, 2, 3);
        assert_eq!(mf.flow(0, 2), 3);
        assert_eq!(mf.get_edge(e0), Edge { from: 0, to: 0, cap: 100, flow: 0 });
        assert_eq!(mf.get_edge(e1), Edge { from: 0, to: 1, cap: 5, flow: 3 });
        assert_eq!(mf.get_edge(e2), Edge { from: 1, to: 2, cap: 3, flow: 3 });

        mf.change_edge(e2, 10, 3);
        assert_eq!(mf.flow(0, 2), 2);
        assert_eq!(mf.get_edge(e1).flow, 5);
        assert_eq!(mf.get_edge(e2).flow, 5);
    }

    #[test]
    fn random_max_flow_min_cut() {
        let mut rng = rand::rng();
        for _ in 0..200 {
            let n = rng.random_range(2..=20);
            let m = rng.random_range(0..=80);
            let mut mf = MaxFlow::new(n);
            let mut raw = vec![];
            for _ in 0..m {
                let u = rng.random_range(0..n);
                let v = rng.random_range(0..n);
                let c = rng.random_range(0..=100);
                mf.add_edge(u, v, c);
                raw.push((u, v, c));
            }
            let s = rng.random_range(0..n);
            let mut t = rng.random_range(0..n);
            while t == s { t = rng.random_range(0..n); }

            let flow = mf.flow(s, t);
            let edges = mf.edges();

            // Flow conservation & capacity constraints
            let mut balance = vec![0i64; n];
            for (e, &(u, v, c)) in edges.iter().zip(&raw) {
                assert_eq!((e.from, e.to, e.cap), (u, v, c));
                assert!(0 <= e.flow && e.flow <= e.cap);
                balance[u] -= e.flow;
                balance[v] += e.flow;
            }
            for i in 0..n {
                if i == s {
                    assert_eq!(balance[i], -flow);
                } else if i == t {
                    assert_eq!(balance[i], flow);
                } else {
                    assert_eq!(balance[i], 0);
                }
            }

            // Max-flow min-cut theorem
            let cut = mf.min_cut(s);
            assert!(cut[s] && !cut[t]);
            let cut_cap: i64 = edges.iter().filter(|e| cut[e.from] && !cut[e.to]).map(|e| e.cap).sum();
            assert_eq!(flow, cut_cap);
        }
    }
}
