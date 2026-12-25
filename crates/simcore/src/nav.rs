//! Walking grids: 0.25 m cells per lot and level, A* and string pulling. All positions here are lot-local.
use crate::defs::Defs;
use crate::math::*;
use crate::place::{Lot, Object};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub const CELL: f32 = 0.25;
pub const BODY: f32 = 0.20;
const WALL_GROW: f32 = 0.28;
pub const BLOCKED: u8 = 1;
pub const DOORWAY: u8 = 4;
/// Next to something: walkable, but a little dearer, so paths keep off furniture.
pub const NEAR: u8 = 8;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub l: u8,
    pub p: V2,
}

/// A stairs link: cells at the foot and the head, and the object.
#[derive(Clone, Debug)]
pub struct Link {
    pub foot: usize,
    pub head: usize,
    pub obj: u32,
}

#[derive(Default, Debug)]
pub struct Nav {
    pub w: usize,
    pub d: usize,
    pub levels: usize,
    pub cells: Vec<u8>,
    /// Connected area of every cell, 0 = blocked.
    pub area: Vec<u16>,
    pub links: Vec<Link>,
    tiles_w: usize,
    /// Dense walls: 0 none, 1 wall, 2 door. Index [level][dir][z][x]
    walls: Vec<u8>,
}

/// Reusable search memory.
#[derive(Default)]
pub struct Scratch {
    gen: u32,
    seen: Vec<u32>,
    g: Vec<u32>,
    from: Vec<u32>,
    heap: BinaryHeap<Reverse<(u32, u32)>>,
    pub searches: u64,
}

impl Nav {
    pub fn build(d: &Defs, lot: &Lot, objects: &[&Object]) -> Nav {
        let (w, dd, levels) = (lot.w as usize * 4, lot.d as usize * 4, lot.levels.max(1) as usize);
        let layer = w * dd;
        let tw = lot.w as usize + 1;
        let td = lot.d as usize + 1;
        let mut n = Nav {
            w,
            d: dd,
            levels,
            cells: vec![0; layer * levels],
            area: vec![0; layer * levels],
            links: vec![],
            tiles_w: tw,
            walls: vec![0; tw * td * 2 * levels],
        };
        // Upper floors exist only where there is a floor.
        for l in 1..levels {
            for z in 0..dd {
                for x in 0..w {
                    if lot.floor_at(l as u8, (x / 4) as i32, (z / 4) as i32) == 0 {
                        n.cells[l * layer + z * w + x] = BLOCKED;
                    }
                }
            }
        }
        for wall in &lot.walls {
            let l = wall.l as usize;
            if l >= levels {
                continue;
            }
            let door = wall.open.as_ref().is_some_and(|o| d.obj(o.def).has(d.tag("door")));
            let k = n.wall_ix(l, wall.dir as usize, wall.x as usize, wall.z as usize);
            n.walls[k] = if door { 2 } else { 1 };
            let (a, b) = wall.ends();
            if door {
                let dir = b - a;
                n.block_segment(l, a, a + dir * 0.09);
                n.block_segment(l, b - dir * 0.09, b);
                let m = wall.mid();
                n.paint(l, m, 0.55, |_, p| p.dist(m) < 0.55, DOORWAY);
            } else {
                n.block_segment(l, a, b);
            }
        }
        let origin = lot.origin();
        for e in &lot.water {
            let dry = |p: V2| objects.iter().any(|o| d.obj(o.def).walk && o.covers(d, p + origin, 0.0));
            n.paint(0, v2(e[0], e[1]), e[2].max(e[3]) + 0.3, |_, p| {
                let (x, z) = ((p.x - e[0]) / (e[2] + BODY), (p.z - e[1]) / (e[3] + BODY));
                x * x + z * z < 1.0 && !dry(p)
            }, BLOCKED);
        }
        for o in objects {
            let def = d.obj(o.def);
            if let Some(s) = &def.stairs {
                // Solid below; a hole in the floor above.
                let r = def.half().len() + 0.5;
                let c = o.pos() - origin;
                for l in [o.level as usize, o.level as usize + 1] {
                    if l < levels {
                        n.paint(l, c, r, |_, p| o.covers(d, p + origin, BODY), BLOCKED);
                    }
                }
                let foot = o.at(v2(s.bottom[0], s.bottom[1])) - origin;
                let head = o.at(v2(s.top[0], s.top[1])) - origin;
                if (o.level as usize) + 1 < levels {
                    if let (Some(f), Some(h)) = (n.cell(o.level, foot), n.cell(o.level + 1, head)) {
                        n.links.push(Link { foot: f, head: h, obj: o.id });
                    }
                }
                continue;
            }
            if !def.blocks() || o.level as usize >= levels {
                continue;
            }
            let r = def.half().len() + BODY;
            n.paint(o.level as usize, o.pos() - origin, r, |_, p| o.covers(d, p + origin, BODY), BLOCKED);
        }
        n.finish();
        n
    }

    fn wall_ix(&self, l: usize, dir: usize, x: usize, z: usize) -> usize {
        let layer = self.walls.len() / self.levels;
        l * layer + dir * layer / 2 + z * self.tiles_w + x
    }

    /// Set `flag` on cells near `c` that satisfy the test.
    fn paint(&mut self, l: usize, c: V2, r: f32, test: impl Fn(usize, V2) -> bool, flag: u8) {
        let x0 = (((c.x - r) / CELL).floor().max(0.0)) as usize;
        let z0 = (((c.z - r) / CELL).floor().max(0.0)) as usize;
        let x1 = (((c.x + r) / CELL).floor().max(0.0) as usize).min(self.w - 1);
        let z1 = (((c.z + r) / CELL).floor().max(0.0) as usize).min(self.d - 1);
        for z in z0..=z1 {
            for x in x0..=x1 {
                let i = l * self.w * self.d + z * self.w + x;
                if test(i, centre(x, z)) {
                    self.cells[i] |= flag;
                }
            }
        }
    }

    fn block_segment(&mut self, l: usize, a: V2, b: V2) {
        let c = a.lerp(b, 0.5);
        let r = a.dist(b) / 2.0 + WALL_GROW;
        self.paint(l, c, r, |_, p| seg_dist(p, a, b) < WALL_GROW, BLOCKED);
    }

    fn finish(&mut self) {
        let (w, d) = (self.w as i32, self.d as i32);
        let layer = self.w * self.d;
        for l in 0..self.levels {
            for z in 0..d {
                for x in 0..w {
                    let i = l * layer + (z * w + x) as usize;
                    if self.cells[i] & BLOCKED != 0 {
                        continue;
                    }
                    let near = [(-1, 0), (1, 0), (0, -1), (0, 1)].iter().any(|(dx, dz)| {
                        let (nx, nz) = (x + dx, z + dz);
                        nx >= 0
                            && nz >= 0
                            && nx < w
                            && nz < d
                            && self.cells[l * layer + (nz * w + nx) as usize] & BLOCKED != 0
                    });
                    if near {
                        self.cells[i] |= NEAR;
                    }
                }
            }
        }
        // Connected areas.
        let mut next = 0u16;
        let mut stack = vec![];
        for s in 0..self.cells.len() {
            if self.cells[s] & BLOCKED != 0 || self.area[s] != 0 {
                continue;
            }
            next += 1;
            self.area[s] = next;
            stack.push(s);
            while let Some(i) = stack.pop() {
                let base = i / layer * layer;
                let (x, z) = ((i % layer % self.w) as i32, (i % layer / self.w) as i32);
                for (dx, dz) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                    let (nx, nz) = (x + dx, z + dz);
                    if nx < 0 || nz < 0 || nx >= w || nz >= d {
                        continue;
                    }
                    let j = base + (nz * w + nx) as usize;
                    if self.cells[j] & BLOCKED == 0 && self.area[j] == 0 {
                        self.area[j] = next;
                        stack.push(j);
                    }
                }
                for k in 0..self.links.len() {
                    let (f, h) = (self.links[k].foot, self.links[k].head);
                    let j = if i == f {
                        h
                    } else if i == h {
                        f
                    } else {
                        continue;
                    };
                    if self.cells[j] & BLOCKED == 0 && self.area[j] == 0 {
                        self.area[j] = next;
                        stack.push(j);
                    }
                }
            }
        }
    }

    pub fn cell(&self, l: u8, p: V2) -> Option<usize> {
        if p.x < 0.0 || p.z < 0.0 || l as usize >= self.levels {
            return None;
        }
        let (x, z) = ((p.x / CELL) as usize, (p.z / CELL) as usize);
        (x < self.w && z < self.d).then(|| l as usize * self.w * self.d + z * self.w + x)
    }
    pub fn spot(&self, cell: usize) -> Spot {
        let layer = self.w * self.d;
        let i = cell % layer;
        Spot { l: (cell / layer) as u8, p: centre(i % self.w, i / self.w) }
    }
    pub fn free(&self, l: u8, p: V2) -> bool {
        self.cell(l, p).is_some_and(|c| self.cells[c] & BLOCKED == 0)
    }
    pub fn doorway(&self, l: u8, p: V2) -> bool {
        self.cell(l, p).is_some_and(|c| self.cells[c] & DOORWAY != 0)
    }

    /// Does the straight line cross a wall (doors count as open)?
    pub fn crosses_wall(&self, l: u8, a: V2, b: V2) -> bool {
        if l as usize >= self.levels {
            return true;
        }
        let n = (a.dist(b) / 0.06).floor() as usize + 1;
        let (mut px, mut pz) = (a.x.floor(), a.z.floor());
        for i in 1..=n {
            let p = a.lerp(b, i as f32 / n as f32);
            let (x, z) = (p.x.floor(), p.z.floor());
            if x < 0.0 || z < 0.0 || x >= (self.tiles_w - 1) as f32 || z * 4.0 >= self.d as f32 {
                return true;
            }
            if x != px && self.walls[self.wall_ix(l as usize, 1, x.max(px) as usize, z as usize)] == 1 {
                return true;
            }
            if z != pz && self.walls[self.wall_ix(l as usize, 0, x as usize, z.max(pz) as usize)] == 1 {
                return true;
            }
            (px, pz) = (x, z);
        }
        false
    }

    /// Nearest free cell to a point from which one can step to it without passing through a wall.
    pub fn snap(&self, l: u8, p: V2, reach: f32) -> Option<usize> {
        self.snap_in(l, p, reach, 0)
    }
    /// Nearest free cell, in one connected area unless that is 0.
    pub fn snap_in(&self, l: u8, p: V2, reach: f32, area: u16) -> Option<usize> {
        let r = (reach / CELL) as i32 + 1;
        let (cx, cz) = ((p.x / CELL).floor() as i32, (p.z / CELL).floor() as i32);
        let mut best: Option<(f32, usize)> = None;
        if l as usize >= self.levels {
            return None;
        }
        for z in (cz - r).max(0)..=(cz + r).min(self.d as i32 - 1) {
            for x in (cx - r).max(0)..=(cx + r).min(self.w as i32 - 1) {
                let i = l as usize * self.w * self.d + z as usize * self.w + x as usize;
                if self.cells[i] & BLOCKED != 0 || (area != 0 && self.area[i] != area) {
                    continue;
                }
                let c = centre(x as usize, z as usize);
                let dist = c.dist2(p);
                if dist <= reach * reach && best.is_none_or(|b| dist < b.0) && !self.crosses_wall(l, c, p) {
                    best = Some((dist, i));
                }
            }
        }
        best.map(|b| b.1)
    }

    pub fn clear_line(&self, l: u8, a: V2, b: V2) -> bool {
        let n = (a.dist(b) / 0.08) as usize + 1;
        (0..=n).all(|i| self.free(l, a.lerp(b, i as f32 / n as f32)))
    }

    /// Cheapest path between two cells. `crowd` are standing people to walk around. Returns corner points after pulling
    /// the string; a level change is a pair of points with different `l`.
    pub fn path(&self, sc: &mut Scratch, from: usize, to: usize, crowd: &[Spot]) -> Option<Vec<Spot>> {
        if self.area[from] == 0 || self.area[from] != self.area[to] {
            return None;
        }
        let layer = self.w * self.d;
        if sc.seen.len() < self.cells.len() {
            sc.seen.resize(self.cells.len(), 0);
            sc.g.resize(self.cells.len(), 0);
            sc.from.resize(self.cells.len(), 0);
        }
        sc.gen = sc.gen.wrapping_add(1);
        if sc.gen == 0 {
            sc.seen.iter_mut().for_each(|s| *s = 0);
            sc.gen = 1;
        }
        sc.searches += 1;
        let gen = sc.gen;
        sc.heap.clear();
        let (tl, tx, tz) = (to / layer, to % layer % self.w, to % layer / self.w);
        let h = |i: usize| -> u32 {
            if i / layer != tl {
                return 0;
            }
            let dx = (i % layer % self.w).abs_diff(tx) as u32;
            let dz = (i % layer / self.w).abs_diff(tz) as u32;
            10 * dx.max(dz) + 4 * dx.min(dz)
        };
        let crowd_cost = |i: usize| -> u32 {
            if crowd.is_empty() {
                return 0;
            }
            let s = self.spot(i);
            let mut c = 0;
            for q in crowd {
                if q.l == s.l {
                    let d2 = q.p.dist2(s.p);
                    if d2 < 0.16 {
                        c += 160;
                    } else if d2 < 0.36 {
                        c += 25;
                    }
                }
            }
            c
        };
        sc.seen[from] = gen;
        sc.g[from] = 0;
        sc.from[from] = from as u32;
        sc.heap.push(Reverse((h(from), from as u32)));
        let mut found = false;
        while let Some(Reverse((f, i))) = sc.heap.pop() {
            let i = i as usize;
            if i == to {
                found = true;
                break;
            }
            let g = sc.g[i];
            if f > g + h(i) {
                continue;
            }
            let base = i / layer * layer;
            let (x, z) = ((i % layer % self.w) as i32, (i % layer / self.w) as i32);
            let open = |dx: i32, dz: i32| -> Option<usize> {
                let (nx, nz) = (x + dx, z + dz);
                if nx < 0 || nz < 0 || nx >= self.w as i32 || nz >= self.d as i32 {
                    return None;
                }
                let j = base + nz as usize * self.w + nx as usize;
                (self.cells[j] & BLOCKED == 0).then_some(j)
            };
            let mut relax = |j: usize, cost: u32| {
                let ng = g + cost + if self.cells[j] & NEAR != 0 { 5 } else { 0 } + crowd_cost(j);
                if sc.seen[j] != gen || ng < sc.g[j] {
                    sc.seen[j] = gen;
                    sc.g[j] = ng;
                    sc.from[j] = i as u32;
                    sc.heap.push(Reverse((ng + h(j), j as u32)));
                }
            };
            for (dx, dz) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                if let Some(j) = open(dx, dz) {
                    relax(j, 10);
                }
            }
            for (dx, dz) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
                if let Some(j) = open(dx, dz) {
                    if open(dx, 0).is_some() && open(0, dz).is_some() {
                        relax(j, 14);
                    }
                }
            }
            for k in &self.links {
                if i == k.foot {
                    relax(k.head, 190);
                } else if i == k.head {
                    relax(k.foot, 190);
                }
            }
        }
        if !found {
            return None;
        }
        let mut cells = vec![to];
        let mut i = to;
        while i != from {
            i = sc.from[i] as usize;
            cells.push(i);
        }
        cells.reverse();
        Some(self.pull(&cells, crowd))
    }

    /// Greedy string pulling within each level.
    fn pull(&self, cells: &[usize], crowd: &[Spot]) -> Vec<Spot> {
        let pts: Vec<Spot> = cells.iter().map(|c| self.spot(*c)).collect();
        let near_people = |a: V2, b: V2, l: u8| crowd.iter().any(|q| q.l == l && seg_dist(q.p, a, b) < 0.42);
        let mut out = vec![pts[0]];
        let mut i = 0;
        while i + 1 < pts.len() {
            if pts[i + 1].l != pts[i].l {
                out.push(pts[i + 1]);
                i += 1;
                continue;
            }
            let mut j = i + 1;
            // Look ahead with growing strides, then settle; bounded so long paths stay cheap.
            let mut best = j;
            while j < pts.len() && pts[j].l == pts[i].l && j - i <= 60 {
                if self.clear_line(pts[i].l, pts[i].p, pts[j].p) && !near_people(pts[i].p, pts[j].p, pts[i].l) {
                    best = j;
                } else if j > best + 8 {
                    break;
                }
                j += 1 + (j - i) / 6;
            }
            out.push(pts[best]);
            i = best;
        }
        out
    }
}

fn centre(x: usize, z: usize) -> V2 {
    v2((x as f32 + 0.5) * CELL, (z as f32 + 0.5) * CELL)
}

/// Distance from p to the segment a-b.
pub fn seg_dist(p: V2, a: V2, b: V2) -> f32 {
    let ab = b - a;
    let l2 = ab.dot(ab);
    if l2 < 1e-9 {
        return p.dist(a);
    }
    let t = clamp01((p - a).dot(ab) / l2);
    p.dist(a + ab * t)
}
