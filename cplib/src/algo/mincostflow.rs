use std::{cmp::Reverse, collections::{BinaryHeap, VecDeque}};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Edge {
    pub from: usize,
    pub to: usize,
    pub cap: i64,
    pub flow: i64,
    pub cost: i64,
}

#[derive(Clone, Copy)]
struct InternalEdge {
    to: usize,
    rev: usize,
    cap: i64,
    cost: i64,
}

pub struct MinCostFlow {
    n: usize,
    pos: Vec<(usize, usize)>,
    g: Vec<Vec<InternalEdge>>,
    dual: Vec<i64>,
    has_neg: bool,
}

impl MinCostFlow {
    pub fn new(n: usize) -> Self {
        Self { n, pos: vec![], g: vec![vec![]; n], dual: vec![0; n], has_neg: false }
    }

    pub fn add_edge(&mut self, from: usize, to: usize, cap: i64, cost: i64) -> usize {
        assert!(from < self.n && to < self.n && cap >= 0);
        if cost + self.dual[from] - self.dual[to] < 0 {
            self.has_neg = true;
        }
        let m = self.pos.len();
        let from_id = self.g[from].len();
        let to_id = self.g[to].len() + (from == to) as usize;
        self.pos.push((from, from_id));
        self.g[from].push(InternalEdge { to, rev: to_id, cap, cost });
        self.g[to].push(InternalEdge { to: from, rev: from_id, cap: 0, cost: -cost });
        m
    }

    pub fn get_edge(&self, i: usize) -> Edge {
        let (from, id) = self.pos[i];
        let e = self.g[from][id];
        let re = self.g[e.to][e.rev];
        Edge { from, to: e.to, cap: e.cap + re.cap, flow: re.cap, cost: e.cost }
    }

    pub fn edges(&self) -> Vec<Edge> {
        (0..self.pos.len()).map(|i| self.get_edge(i)).collect()
    }

    pub fn flow(&mut self, s: usize, t: usize) -> (i64, i64) {
        self.flow_limit(s, t, i64::MAX)
    }

    pub fn flow_limit(&mut self, s: usize, t: usize, limit: i64) -> (i64, i64) {
        *self.slope_limit(s, t, limit).last().unwrap()
    }

    pub fn slope(&mut self, s: usize, t: usize) -> Vec<(i64, i64)> {
        self.slope_limit(s, t, i64::MAX)
    }

    fn init_potential(&mut self) {
        if !self.has_neg { return; }
        let mut dist = vec![0i64; self.n];
        let mut in_que = vec![true; self.n];
        let mut cnt = vec![0usize; self.n];
        let mut que: VecDeque<usize> = (0..self.n).collect();

        while let Some(u) = que.pop_front() {
            in_que[u] = false;
            for &e in &self.g[u] {
                if e.cap == 0 { continue; }
                let nd = dist[u] + e.cost + self.dual[u] - self.dual[e.to];
                if nd < dist[e.to] {
                    dist[e.to] = nd;
                    if !in_que[e.to] {
                        cnt[e.to] += 1;
                        assert!(cnt[e.to] < self.n, "negative cycle detected");
                        in_que[e.to] = true;
                        que.push_back(e.to);
                    }
                }
            }
        }
        for i in 0..self.n {
            self.dual[i] += dist[i];
        }
        self.has_neg = false;
    }

    pub fn slope_limit(&mut self, s: usize, t: usize, limit: i64) -> Vec<(i64, i64)> {
        assert!(s < self.n && t < self.n && s != t && limit >= 0);
        self.init_potential();

        let mut dist = vec![0i64; self.n];
        let mut pv = vec![0usize; self.n];
        let mut pe = vec![0usize; self.n];
        let mut vis = vec![false; self.n];
        let mut pq = BinaryHeap::new();

        let mut flow = 0i64;
        let mut cost = 0i64;
        let mut prev_cost_per_flow: Option<i64> = None;
        let mut res = vec![(0, 0)];

        while flow < limit {
            dist.fill(i64::MAX);
            vis.fill(false);
            pq.clear();
            dist[s] = 0;
            pq.push(Reverse((0i64, s)));

            while let Some(Reverse((d, v))) = pq.pop() {
                if vis[v] { continue; }
                vis[v] = true;
                if v == t { break; }
                for (i, &e) in self.g[v].iter().enumerate() {
                    if vis[e.to] || e.cap == 0 { continue; }
                    let nd = d + e.cost + self.dual[v] - self.dual[e.to];
                    if nd < dist[e.to] {
                        dist[e.to] = nd;
                        pv[e.to] = v;
                        pe[e.to] = i;
                        pq.push(Reverse((nd, e.to)));
                    }
                }
            }
            if !vis[t] { break; }

            for v in 0..self.n {
                if vis[v] {
                    self.dual[v] -= dist[t] - dist[v];
                }
            }

            let mut c = limit - flow;
            let mut v = t;
            while v != s {
                c = c.min(self.g[pv[v]][pe[v]].cap);
                v = pv[v];
            }
            let mut v = t;
            while v != s {
                let u = pv[v];
                let idx = pe[v];
                let rev = self.g[u][idx].rev;
                self.g[u][idx].cap -= c;
                self.g[v][rev].cap += c;
                v = u;
            }

            let d = self.dual[t] - self.dual[s];
            if prev_cost_per_flow == Some(d) {
                res.pop();
            }
            flow += c;
            cost += c * d;
            res.push((flow, cost));
            prev_cost_per_flow = Some(d);
        }

        res
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_and_slope() {
        let mut mcf = MinCostFlow::new(4);
        mcf.add_edge(0, 1, 2, 1);
        mcf.add_edge(0, 2, 1, 2);
        mcf.add_edge(1, 2, 1, 1);
        mcf.add_edge(1, 3, 1, 3);
        mcf.add_edge(2, 3, 2, 1);
        assert_eq!(mcf.slope(0, 3), vec![(0, 0), (2, 6), (3, 10)]);
    }

    #[test]
    fn negative_cost_dag() {
        let mut mcf = MinCostFlow::new(4);
        mcf.add_edge(0, 1, 2, -5);
        mcf.add_edge(1, 2, 1, 2);
        mcf.add_edge(1, 3, 1, 1);
        mcf.add_edge(2, 3, 2, -3);
        mcf.add_edge(0, 2, 1, 4);
        assert_eq!(mcf.flow(0, 3), (3, -9));
    }

    #[test]
    fn multi_call_and_self_loop() {
        let mut mcf = MinCostFlow::new(3);
        mcf.add_edge(0, 0, 5, 10);
        mcf.add_edge(0, 1, 3, 2);
        mcf.add_edge(1, 2, 3, 3);
        assert_eq!(mcf.flow_limit(0, 2, 2), (2, 10));
        assert_eq!(mcf.flow(0, 2), (1, 5));
        assert_eq!(mcf.get_edge(0).flow, 0);
        assert_eq!(mcf.get_edge(1).flow, 3);
    }
}
