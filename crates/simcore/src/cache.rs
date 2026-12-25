//! Things worked out from a lot's walls and objects: walking grid, rooms, lookup by tag. Rebuilt after edits.
use crate::defs::{Defs, On};
use crate::keys::*;
use crate::math::*;
use crate::nav::Nav;
use crate::place::{Lot, Object};

#[derive(Debug, Clone, Default)]
pub struct Room {
    pub level: u8,
    pub tiles: u32,
    pub outside: bool,
}

#[derive(Default)]
pub struct LotCache {
    pub lot: u32,
    pub nav: Nav,
    /// The connected area that leads to the gate.
    pub main: u16,
    /// Room index per level and tile.
    pub room_of: Vec<Vec<u16>>,
    pub rooms: Vec<Room>,
    /// Objects on the lot, in id order, with their room.
    pub objects: Vec<(u32, u16)>,
    pub by_tag: Vec<(Tag, Vec<u32>)>,
    /// Everything that can be done with objects here.
    pub offers: Vec<(ActKey, u32)>,
    /// Surface points taken by small objects: parent, surface, point.
    pub perched: Vec<(u32, u8, u8)>,
    /// The front door: a point outside it and one inside, in lot metres.
    pub door: Option<(V2, V2)>,
}

impl LotCache {
    pub fn build(d: &Defs, lot: &Lot, objects: &[&Object]) -> LotCache {
        let mut c = LotCache { lot: lot.id, nav: Nav::build(d, lot, objects), ..Default::default() };
        c.main = c.nav.snap(0, v2(lot.gate[0], lot.gate[1]), 1.5).map(|i| c.nav.area[i]).unwrap_or(0);
        c.find_rooms(lot);
        c.door = c.front_door(d, lot);
        for o in objects {
            let room = c.room_at(o.level, o.pos() - lot.origin());
            c.objects.push((o.id, room));
            if o.parent != 0 {
                c.perched.push((o.parent, o.point[0], o.point[1]));
            }
            for t in &d.obj(o.def).tags {
                match c.by_tag.binary_search_by(|x| x.0.cmp(t)) {
                    Ok(i) => c.by_tag[i].1.push(o.id),
                    Err(i) => c.by_tag.insert(i, (*t, vec![o.id])),
                }
                for a in &d.by_tag[t.i()] {
                    if matches!(d.act(*a).on, On::Tag(_)) && !c.offers.contains(&(*a, o.id)) {
                        c.offers.push((*a, o.id));
                    }
                }
            }
        }
        c
    }

    /// The door between outside and a room that is nearest to the gate.
    fn front_door(&self, d: &Defs, lot: &Lot) -> Option<(V2, V2)> {
        let gate = v2(lot.gate[0], lot.gate[1]);
        let mut best: Option<(f32, V2, V2)> = None;
        for w in lot.walls.iter().filter(|w| w.l == 0) {
            let Some(o) = &w.open else { continue };
            if !d.obj(o.def).has(d.tag("door")) {
                continue;
            }
            let side = if w.dir == 0 { v2(0.0, 1.0) } else { v2(1.0, 0.0) };
            let (a, b) = (w.mid() - side, w.mid() + side);
            let out = |p: V2| self.rooms.get(self.room_at(0, p) as usize).is_none_or(|r| r.outside);
            let (o, i) = match (out(a), out(b)) {
                (true, false) => (a, b),
                (false, true) => (b, a),
                _ => continue,
            };
            let far = o.dist2(gate);
            if self.nav.snap(0, o, 0.8).is_some_and(|c| self.nav.area[c] == self.main) && best.is_none_or(|x| far < x.0) {
                best = Some((far, o, i));
            }
        }
        best.map(|x| (x.1, x.2))
    }

    pub fn tagged(&self, t: Tag) -> &[u32] {
        match self.by_tag.binary_search_by(|x| x.0.cmp(&t)) {
            Ok(i) => &self.by_tag[i].1,
            Err(_) => &[],
        }
    }

    pub fn room_at(&self, level: u8, local: V2) -> u16 {
        if local.x < 0.0 || local.z < 0.0 {
            return 0;
        }
        let (x, z) = (local.x as usize, local.z as usize);
        let w = self.nav.w / 4;
        if x >= w {
            return 0;
        }
        self.room_of.get(level as usize).and_then(|r| r.get(z * w + x)).copied().unwrap_or(0)
    }

    /// Flood fill over tiles; every wall edge, door or not, parts two rooms. Room 0 is "nowhere".
    fn find_rooms(&mut self, lot: &Lot) {
        let (w, d) = (lot.w as i32, lot.d as i32);
        self.rooms = vec![Room { outside: true, ..Default::default() }];
        for l in 0..lot.levels {
            let mut map = vec![0u16; (w * d) as usize];
            for s in 0..(w * d) as usize {
                if map[s] != 0 || (l > 0 && lot.floors[l as usize][s] == 0) {
                    continue;
                }
                let id = self.rooms.len() as u16;
                let mut room = Room { level: l, tiles: 0, outside: false };
                let mut stack = vec![s];
                map[s] = id;
                while let Some(i) = stack.pop() {
                    room.tiles += 1;
                    let (x, z) = (i as i32 % w, i as i32 / w);
                    let edges = [
                        (x - 1, z, 1, x, z),
                        (x + 1, z, 1, x + 1, z),
                        (x, z - 1, 0, x, z),
                        (x, z + 1, 0, x, z + 1),
                    ];
                    for (nx, nz, dir, ex, ez) in edges {
                        if lot.wall(l, dir, ex as u16, ez as u16).is_some() {
                            continue;
                        }
                        if nx < 0 || nz < 0 || nx >= w || nz >= d {
                            room.outside |= l == 0;
                            continue;
                        }
                        let j = (nz * w + nx) as usize;
                        if map[j] == 0 && (l == 0 || lot.floors[l as usize][j] != 0) {
                            map[j] = id;
                            stack.push(j);
                        }
                    }
                }
                self.rooms.push(room);
            }
            self.room_of.push(map);
        }
    }
}
