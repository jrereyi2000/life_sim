//! Lots, walls, placed objects and loose items.
use crate::defs::{Defs, Place, SlotKind};
use crate::keys::*;
use crate::math::*;
use crate::table::HasId;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

pub const STOREY: f32 = 3.0;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Opening {
    pub def: ObjKey,
    #[serde(default)]
    pub swatch: String,
    #[serde(default)]
    pub flip: bool,
}

/// One metre of wall on a tile edge. dir 0 runs along x from (x,z) to (x+1,z); dir 1 runs along z from (x,z) to (x,z+1).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Wall {
    pub l: u8,
    pub dir: u8,
    pub x: u16,
    pub z: u16,
    /// Paint on the side of smaller z/x, then of larger z/x.
    pub paint: [SurfKey; 2],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub open: Option<Opening>,
}
impl Wall {
    pub fn key(&self) -> (u8, u8, u16, u16) {
        (self.l, self.dir, self.z, self.x)
    }
    pub fn mid(&self) -> V2 {
        if self.dir == 0 {
            v2(self.x as f32 + 0.5, self.z as f32)
        } else {
            v2(self.x as f32, self.z as f32 + 0.5)
        }
    }
    pub fn ends(&self) -> (V2, V2) {
        let a = v2(self.x as f32, self.z as f32);
        (a, if self.dir == 0 { a + v2(1.0, 0.0) } else { a + v2(0.0, 1.0) })
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Lot {
    pub id: u32,
    pub name: String,
    /// "home", or a venue kind such as "cafe"
    pub kind: String,
    pub x: f32,
    pub z: f32,
    pub w: u16,
    pub d: u16,
    pub levels: u8,
    /// Where the path meets the sidewalk, in lot metres.
    pub gate: [f32; 2],
    pub walls: Vec<Wall>,
    /// Per level, one palette index per tile (0 = no floor / grass).
    pub floors: Vec<Vec<u8>>,
    pub palette: Vec<SurfKey>,
    #[serde(default)]
    pub roof: Value,
    /// Land price.
    #[serde(default)]
    pub land: i32,
    /// Quarter turns from its blueprint, and which blueprint that was.
    #[serde(default)]
    pub turn: u8,
    #[serde(default)]
    pub blueprint: String,
    /// Where the town buries its dead, in lot metres [x, z, w, d].
    #[serde(default)]
    pub graves: [f32; 4],
    /// Its character: up to three.
    #[serde(default)]
    pub traits: Vec<LotTraitKey>,
    /// Further ways in besides `gate`.
    #[serde(default)]
    pub gates: Vec<[f32; 2]>,
    /// Ponds nobody walks through: ellipses [x, z, half width, half depth].
    #[serde(default)]
    pub water: Vec<[f32; 4]>,
}
impl HasId for Lot {
    fn id(&self) -> u32 {
        self.id
    }
}
impl Lot {
    pub fn origin(&self) -> V2 {
        v2(self.x, self.z)
    }
    pub fn gate_world(&self) -> V2 {
        self.origin() + v2(self.gate[0], self.gate[1])
    }
    /// The way in closest to a place in town.
    pub fn gate_to(&self, p: V2) -> V2 {
        let o = self.origin();
        self.gates.iter().map(|g| o + v2(g[0], g[1])).fold(self.gate_world(), |a, b| if b.dist2(p) < a.dist2(p) { b } else { a })
    }
    pub fn local(&self, p: V2) -> V2 {
        p - self.origin()
    }
    pub fn wall_ix(&self, l: u8, dir: u8, x: u16, z: u16) -> Result<usize, usize> {
        self.walls.binary_search_by(|w| w.key().cmp(&(l, dir, z, x)))
    }
    pub fn wall(&self, l: u8, dir: u8, x: u16, z: u16) -> Option<&Wall> {
        self.wall_ix(l, dir, x, z).ok().map(|i| &self.walls[i])
    }
    pub fn put_wall(&mut self, w: Wall) {
        match self.wall_ix(w.l, w.dir, w.x, w.z) {
            Ok(i) => self.walls[i] = w,
            Err(i) => self.walls.insert(i, w),
        }
    }
    pub fn floor_at(&self, l: u8, x: i32, z: i32) -> u8 {
        if x < 0 || z < 0 || x >= self.w as i32 || z >= self.d as i32 {
            return 0;
        }
        self.floors.get(l as usize).and_then(|f| f.get(z as usize * self.w as usize + x as usize)).copied().unwrap_or(0)
    }
    pub fn palette_ix(&mut self, s: SurfKey) -> u8 {
        if self.palette.is_empty() {
            self.palette.push(SurfKey::NONE);
        }
        if let Some(i) = self.palette.iter().position(|p| *p == s) {
            return i as u8;
        }
        self.palette.push(s);
        (self.palette.len() - 1) as u8
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Object {
    pub id: u32,
    pub def: ObjKey,
    pub lot: u32,
    pub level: u8,
    /// World metres.
    pub x: f32,
    pub z: f32,
    /// Height of the model's base above its level.
    #[serde(default)]
    pub y: f32,
    pub rot: u8,
    pub swatch: String,
    /// The object it sits on, with surface and point index.
    #[serde(default)]
    pub parent: u32,
    #[serde(default)]
    pub point: [u8; 2],
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub state: BTreeMap<String, f32>,
    #[serde(default)]
    pub dirt: f32,
    #[serde(default)]
    pub wear: f32,
    #[serde(default)]
    pub broken: bool,
    #[serde(default)]
    pub fire: f32,
    /// Person holding each slot, 0 = free.
    pub used: Vec<u32>,
    /// Whose bed (or favourite easel) this is.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub owners: Vec<u32>,
    /// Title of a painting, kind of plant, name on a grave.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub label: String,
}
impl HasId for Object {
    fn id(&self) -> u32 {
        self.id
    }
}
impl Object {
    pub fn pos(&self) -> V2 {
        v2(self.x, self.z)
    }
    pub fn yaw(&self) -> f32 {
        self.rot as f32 * PI / 4.0
    }
    pub fn at(&self, local: V2) -> V2 {
        self.pos() + rotate(self.rot, local)
    }
    pub fn get(&self, key: &str) -> f32 {
        self.state.get(key).copied().unwrap_or(0.0)
    }
    pub fn slot_pos(&self, d: &Defs, i: usize) -> V2 {
        self.at(d.obj(self.def).slots[i].p())
    }
    pub fn slot_yaw(&self, d: &Defs, i: usize) -> f32 {
        wrap(self.yaw() + d.obj(self.def).slots[i].yaw * PI / 180.0)
    }
    /// World points from which a slot can be taken.
    pub fn slot_enters(&self, d: &Defs, i: usize) -> Vec<V2> {
        let s = &d.obj(self.def).slots[i];
        if s.enter.is_empty() {
            vec![self.at(s.p())]
        } else {
            s.enter.iter().map(|e| self.at(v2(e[0], e[1]))).collect()
        }
    }
    pub fn surface_point(&self, d: &Defs, s: usize, p: usize) -> Option<(V2, f32)> {
        let q = d.obj(self.def).surfaces.get(s)?.points.get(p)?;
        Some((self.at(v2(q[0], q[2])), self.y + q[1]))
    }
    /// Is this world point inside the footprint grown by `grow`?
    pub fn covers(&self, d: &Defs, p: V2, grow: f32) -> bool {
        self.dist_to(d, p) <= grow
    }
    /// Distance from a world point to the footprint.
    pub fn dist_to(&self, d: &Defs, p: V2) -> f32 {
        let h = d.obj(self.def).half();
        let q = unrotate(self.rot, p - self.pos());
        v2((q.x.abs() - h.x).max(0.0), (q.z.abs() - h.z).max(0.0)).len()
    }
    pub fn corners(&self, d: &Defs, shrink: f32) -> [V2; 4] {
        let h = d.obj(self.def).half();
        let (x, z) = ((h.x - shrink).max(0.01), (h.z - shrink).max(0.01));
        [self.at(v2(x, z)), self.at(v2(-x, z)), self.at(v2(-x, -z)), self.at(v2(x, -z))]
    }
    pub fn floor_kind(&self, d: &Defs) -> Place {
        d.obj(self.def).place
    }
    pub fn slot_by(&self, d: &Defs, want: &str) -> Vec<usize> {
        d.obj(self.def)
            .slots
            .iter()
            .enumerate()
            .filter(|(_, s)| {
                want.is_empty()
                    || s.id == want
                    || matches!((want, s.kind), ("stand", SlotKind::Stand) | ("sit", SlotKind::Sit) | ("lie", SlotKind::Lie))
            })
            .map(|(i, _)| i)
            .collect()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ItemLoc {
    Hand(u32),
    /// object, surface, point
    On(u32, u8, u8),
    /// Inside a fridge or dishwasher.
    In(u32),
    Floor { lot: u32, level: u8, x: f32, z: f32 },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Item {
    pub id: u32,
    pub def: ItemKey,
    pub loc: ItemLoc,
    pub lot: u32,
    /// 0..100
    #[serde(default)]
    pub quality: f32,
    /// Share of the portion still there, 0..1.
    #[serde(default)]
    pub left: f32,
    #[serde(default)]
    pub recipe: RecipeKey,
    pub made: u32,
    /// Tick at which food goes off; 0 = never.
    #[serde(default)]
    pub spoils: u32,
    #[serde(default)]
    pub by: u32,
    #[serde(default)]
    pub count: u8,
    /// Person about to use it.
    #[serde(default)]
    pub claim: u32,
}
impl HasId for Item {
    fn id(&self) -> u32 {
        self.id
    }
}
