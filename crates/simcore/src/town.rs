//! The sidewalk graph between lots.
use crate::math::*;
use crate::person::Way;
use crate::state::Street;

impl Street {
    /// Where the bus out of town stops, nearest to a point.
    pub fn stop(&self, near: V2) -> Option<V2> {
        self.stops.iter().map(|s| v2(s[0], s[1])).min_by(|a, b| a.dist2(near).total_cmp(&b.dist2(near)))
    }
    fn nearest(&self, p: V2) -> Option<usize> {
        (0..self.nodes.len()).min_by(|a, b| self.at(*a).dist2(p).total_cmp(&self.at(*b).dist2(p)))
    }
    fn at(&self, i: usize) -> V2 {
        v2(self.nodes[i][0], self.nodes[i][1])
    }

    /// Append street corners from one gate to another, keeping to the right so people pass each other.
    pub fn route(&self, from: V2, to: V2, out: &mut Vec<Way>) {
        let (Some(a), Some(b)) = (self.nearest(from), self.nearest(to)) else {
            return;
        };
        let n = self.nodes.len();
        let mut dist = vec![f32::MAX; n];
        let mut prev = vec![usize::MAX; n];
        let mut done = vec![false; n];
        dist[a] = 0.0;
        for _ in 0..n {
            let Some(u) = (0..n).filter(|i| !done[*i] && dist[*i] < f32::MAX).min_by(|x, y| dist[*x].total_cmp(&dist[*y]))
            else {
                break;
            };
            if u == b {
                break;
            }
            done[u] = true;
            for e in &self.edges {
                let (x, y) = (e[0] as usize, e[1] as usize);
                let v = if x == u {
                    y
                } else if y == u {
                    x
                } else {
                    continue;
                };
                let nd = dist[u] + self.at(u).dist(self.at(v));
                if nd < dist[v] {
                    dist[v] = nd;
                    prev[v] = u;
                }
            }
        }
        let mut pts = vec![];
        let mut i = b;
        while i != usize::MAX {
            pts.push(self.at(i));
            if i == a {
                break;
            }
            i = prev[i];
        }
        pts.reverse();
        let mut last = from;
        for p in pts {
            let dir = (p - last).norm();
            let side = v2(-dir.z, dir.x) * 0.35;
            let q = p + side;
            out.push(Way::at(q, 0, 0));
            last = p;
        }
    }
}
