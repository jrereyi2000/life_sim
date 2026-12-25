//! The sidewalk graph between lots.
use crate::math::*;
use crate::person::Way;
use crate::state::Street;

/// Metres on foot at either end of a bus ride, and the shortest trip worth a bus.
const HOP: f32 = 13.0;
const FAR: f32 = 48.0;
/// Metres per second on the bus, and the ticks one waits for it.
pub const BUS: f32 = 14.0;
pub const BUS_WAIT: u32 = 30;

/// Long ways are not walked: from a little after the start to a little before the end of the street part, take the bus.
pub fn ride(street: &mut Vec<Way>) {
    let total: f32 = street.windows(2).map(|w| w[0].p().dist(w[1].p())).sum();
    if total < FAR {
        return;
    }
    let mut out = vec![street[0]];
    let mut at = 0.0;
    for w in street.windows(2) {
        let (a, b) = (w[0].p(), w[1].p());
        let len = a.dist(b);
        for stop in [HOP, total - HOP] {
            if stop > at + 0.01 && stop < at + len - 0.01 {
                let mut x = Way::at(a.lerp(b, (stop - at) / len), 0, 0);
                x.bus = stop > HOP + 0.01;
                out.push(x);
            }
        }
        at += len;
        let mut x = *w.last().unwrap();
        x.bus = at > HOP + 0.01 && at < total - HOP;
        out.push(x);
    }
    *street = out;
}

impl Street {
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
