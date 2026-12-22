use std::{cmp::Reverse, collections::BinaryHeap};
use crate::cplib::algo::maxflow::MaxFlow;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Edge {
    pub from: usize,
    pub to: usize,
    pub lower: i64,
    pub upper: i64,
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

pub struct MinCostFlowScaling {
    n: usize,
    b: Vec<i128>,
    p: Vec<i128>,
    pos: Vec<(usize, usize, i64)>,
    g: Vec<Vec<InternalEdge>>,
}

impl MinCostFlowScaling {
    pub fn new(n: usize) -> Self {
        Self { n, b: vec![0; n], p: vec![0; n], pos: vec![], g: vec![vec![]; n] }
    }

    pub fn add_supply(&mut self, v: usize, amount: i64) {
        assert!(v < self.n);
        self.b[v] += amount as i128;
    }

    pub fn add_demand(&mut self, v: usize, amount: i64) {
        assert!(v < self.n);
        self.b[v] -= amount as i128;
    }

    pub fn add_edge(&mut self, from: usize, to: usize, cap: i64, cost: i64) -> usize {
        self.add_edge_bounded(from, to, 0, cap, cost)
    }

    pub fn add_edge_bounded(&mut self, from: usize, to: usize, lower: i64, upper: i64, cost: i64) -> usize {
        assert!(from < self.n && to < self.n && lower <= upper);
        self.b[from] -= lower as i128;
        self.b[to] += lower as i128;
        let m = self.pos.len();
        let from_id = self.g[from].len();
        let to_id = self.g[to].len() + (from == to) as usize;
        self.pos.push((from, from_id, lower));
        self.g[from].push(InternalEdge { to, rev: to_id, cap: upper - lower, cost });
        self.g[to].push(InternalEdge { to: from, rev: from_id, cap: 0, cost: -cost });
        m
    }

    pub fn get_edge(&self, i: usize) -> Edge {
        let (from, id, lower) = self.pos[i];
        let e = self.g[from][id];
        let re = self.g[e.to][e.rev];
        Edge {
            from,
            to: e.to,
            lower,
            upper: lower + e.cap + re.cap,
            flow: lower + re.cap,
            cost: e.cost,
        }
    }

    pub fn edges(&self) -> Vec<Edge> {
        (0..self.pos.len()).map(|i| self.get_edge(i)).collect()
    }

    pub fn potentials(&self) -> &[i128] {
        &self.p
    }

    pub fn solve(&mut self) -> Option<i128> {
        if self.b.iter().sum::<i128>() != 0 {
            return None;
        }
        let max_cap = self.g.iter().flatten().map(|e| e.cap).max().unwrap_or(0);
        if max_cap == 0 {
            return if self.b.iter().all(|&x| x == 0) {
                Some(self.total_cost())
            } else {
                None
            };
        }

        let mut delta = 1i64 << (63 - max_cap.leading_zeros());
        let mut dist = vec![0i128; self.n];
        let mut pv = vec![0usize; self.n];
        let mut pe = vec![0usize; self.n];
        let mut root = vec![0usize; self.n];
        let mut pq = BinaryHeap::new();

        while delta >= 1 {
            // Saturate all residual edges with cap >= delta and reduced cost < 0
            for u in 0..self.n {
                for i in 0..self.g[u].len() {
                    let e = self.g[u][i];
                    if e.cap >= delta && (e.cost as i128) + self.p[u] - self.p[e.to] < 0 {
                        let d = e.cap;
                        self.g[u][i].cap = 0;
                        self.g[e.to][e.rev].cap += d;
                        self.b[u] -= d as i128;
                        self.b[e.to] += d as i128;
                    }
                }
            }

            let delta128 = delta as i128;
            loop {
                dist.fill(i128::MAX);
                pq.clear();
                for v in 0..self.n {
                    if self.b[v] >= delta128 {
                        dist[v] = 0;
                        root[v] = v;
                        pq.push(Reverse((0i128, v)));
                    }
                }
                if pq.is_empty() { break; }

                let mut sink = None;
                while let Some(Reverse((d, v))) = pq.pop() {
                    if d > dist[v] { continue; }
                    if self.b[v] <= -delta128 {
                        sink = Some(v);
                        break;
                    }
                    for (i, &e) in self.g[v].iter().enumerate() {
                        if e.cap < delta { continue; }
                        let nd = d + (e.cost as i128) + self.p[v] - self.p[e.to];
                        if nd < dist[e.to] {
                            dist[e.to] = nd;
                            pv[e.to] = v;
                            pe[e.to] = i;
                            root[e.to] = root[v];
                            pq.push(Reverse((nd, e.to)));
                        }
                    }
                }

                let Some(t) = sink else { break; };
                let d_t = dist[t];
                for v in 0..self.n {
                    self.p[v] += dist[v].min(d_t);
                }

                let s = root[t];
                let mut f = i64::MAX;
                let mut v = t;
                while v != s {
                    f = f.min(self.g[pv[v]][pe[v]].cap);
                    v = pv[v];
                }
                let f = self.b[s].min(-self.b[t]).min(f as i128) as i64;
                let mut v = t;
                while v != s {
                    let u = pv[v];
                    let idx = pe[v];
                    let rev = self.g[u][idx].rev;
                    self.g[u][idx].cap -= f;
                    self.g[v][rev].cap += f;
                    v = u;
                }
                self.b[s] -= f as i128;
                self.b[t] += f as i128;
            }

            delta >>= 1;
        }

        if self.b.iter().any(|&x| x != 0) {
            None
        } else {
            Some(self.total_cost())
        }
    }

    pub fn flow(&mut self, s: usize, t: usize) -> (i64, i64) {
        self.flow_limit(s, t, i64::MAX)
    }

    pub fn flow_limit(&mut self, s: usize, t: usize, limit: i64) -> (i64, i64) {
        assert!(s < self.n && t < self.n && s != t && limit >= 0);
        let mut mf = MaxFlow::new(self.n);
        for u in 0..self.n {
            for &e in &self.g[u] {
                if e.cap > 0 {
                    mf.add_edge(u, e.to, e.cap);
                }
            }
        }
        let f = mf.flow_limit(s, t, limit);
        self.add_supply(s, f);
        self.add_demand(t, f);
        let cost = self.solve().expect("infeasible flow");
        (f, cost as i64)
    }

    fn total_cost(&self) -> i128 {
        self.pos.iter().map(|&(from, id, lower)| {
            let e = self.g[from][id];
            let re = self.g[e.to][e.rev];
            ((lower + re.cap) as i128) * (e.cost as i128)
        }).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cplib::algo::mincostflow::MinCostFlow;
    use rand::prelude::*;

    #[test]
    fn b_flow_lower_upper_and_neg_cycle() {
        // Feasibility with lower bounds & negative cycle circulation
        let mut mcf = MinCostFlowScaling::new(3);
        mcf.add_edge_bounded(0, 1, 1, 3, -4);
        mcf.add_edge_bounded(1, 2, 0, 3, 1);
        mcf.add_edge_bounded(2, 0, 0, 3, 1); // negative cycle 0->1->2->0 of cost -2, cap 3
        let cost = mcf.solve().unwrap();
        assert_eq!(cost, -6);
        for e in mcf.edges() {
            assert_eq!(e.flow, 3);
        }
    }

    #[test]
    fn infeasible_b_flow() {
        let mut mcf = MinCostFlowScaling::new(2);
        mcf.add_supply(0, 5);
        mcf.add_demand(1, 5);
        mcf.add_edge(0, 1, 4, 1);
        assert_eq!(mcf.solve(), None);
    }

    #[test]
    fn compare_with_primal_dual_non_negative() {
        let mut rng = rand::rng();
        for _ in 0..200 {
            let n = rng.random_range(2..=15);
            let m = rng.random_range(0..=50);
            let mut pd = MinCostFlow::new(n);
            let mut cs = MinCostFlowScaling::new(n);
            for _ in 0..m {
                let u = rng.random_range(0..n);
                let v = rng.random_range(0..n);
                let cap = rng.random_range(0..=50);
                let cost = rng.random_range(0..=100);
                pd.add_edge(u, v, cap, cost);
                cs.add_edge(u, v, cap, cost);
            }
            let s = rng.random_range(0..n);
            let mut t = rng.random_range(0..n);
            while t == s { t = rng.random_range(0..n); }
            let limit = rng.random_range(0..=100);

            assert_eq!(pd.flow_limit(s, t, limit), cs.flow_limit(s, t, limit));
        }
    }

    #[test]
    fn compare_with_primal_dual_negative_dag() {
        let mut rng = rand::rng();
        for _ in 0..200 {
            let n = rng.random_range(2..=15);
            let m = rng.random_range(0..=50);
            let mut pd = MinCostFlow::new(n);
            let mut cs = MinCostFlowScaling::new(n);
            for _ in 0..m {
                let mut u = rng.random_range(0..n);
                let mut v = rng.random_range(0..n);
                if u > v { std::mem::swap(&mut u, &mut v); }
                let cap = rng.random_range(0..=50);
                let cost = if u == v { rng.random_range(0..=50) } else { rng.random_range(-50..=50) };
                pd.add_edge(u, v, cap, cost);
                cs.add_edge(u, v, cap, cost);
            }
            let s = 0;
            let t = n - 1;
            let limit = rng.random_range(0..=100);

            assert_eq!(pd.flow_limit(s, t, limit), cs.flow_limit(s, t, limit));
        }
    }
}
