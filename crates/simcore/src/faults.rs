//! What is wrong with a house that is allowed all the same: doors that lead nowhere, rooms and things nobody can get to.
//! A build command answers with those that it has caused.
use crate::defs::{Defs, SlotKind};
use crate::math::*;
use crate::state::World;
use serde_json::{json, Value};

/// Level, tile, words. The place tells two faults apart.
pub type Fault = (u8, [i32; 2], String);

impl World {
    pub fn faults(&self, d: &Defs, lot: u32) -> Vec<Fault> {
        let (Some(c), Some(l)) = (self.cache(lot), self.lot(lot)) else { return vec![] };
        let mut out: Vec<Fault> = vec![];
        let door = d.tag("door");
        // How far one can get: which rooms can be entered from the gate, and which are merely blocked by furniture.
        let (tw, layer) = (c.nav.w / 4, c.nav.w * c.nav.d);
        let (mut entered, mut open) = (vec![false; c.rooms.len()], vec![false; c.rooms.len()]);
        for (i, a) in c.nav.area.iter().enumerate().filter(|(_, a)| **a != 0) {
            let (lv, j) = (i / layer, i % layer);
            let r = c.room_of.get(lv).and_then(|m| m.get(j / c.nav.w / 4 * tw + j % c.nav.w / 4)).copied().unwrap_or(0) as usize;
            open[r] = true;
            entered[r] |= *a == c.main;
        }
        // A doorway counts when both sides can be reached.
        let side = |lv: u8, p: V2| c.nav.snap(lv, p, 0.6).is_some_and(|x| c.nav.area[x] == c.main);
        let mut has_door = vec![false; c.rooms.len()];
        for w in l.walls.iter().filter(|w| w.open.as_ref().is_some_and(|o| d.obj(o.def).has(door))) {
            let by = if w.dir == 0 { v2(0.0, 0.6) } else { v2(0.6, 0.0) };
            let (a, b) = (w.mid() - by, w.mid() + by);
            for p in [a, b] {
                has_door[c.room_at(w.l, p) as usize] = true;
            }
            let edge = |p: V2| p.x < 0.0 || p.z < 0.0 || p.x >= l.w as f32 || p.z >= l.d as f32;
            let at = [w.x as i32, w.z as i32];
            if edge(a) || edge(b) {
                out.push((w.l, at, "This door opens onto the edge of the plot, so nobody can use it. Try another wall.".into()));
            } else if w.l > 0 && (c.room_at(w.l, a) == 0 || c.room_at(w.l, b) == 0) {
                out.push((w.l, at, "There is no floor behind this door.".into()));
            } else if side(w.l, a) != side(w.l, b) {
                out.push((w.l, at, "Something stands in the way of this door.".into()));
            }
        }
        for (i, r) in c.rooms.iter().enumerate().skip(1).filter(|(_, r)| !r.outside) {
            if entered[i] {
                continue;
            }
            let first = c.room_of[r.level as usize].iter().position(|x| *x as usize == i).unwrap_or(0) as i32;
            let at = [first % l.w as i32, first / l.w as i32];
            let why = if r.level > 0 && !c.nav.links.iter().any(|k| c.nav.spot(k.head).l == r.level) {
                "Nobody can get up here yet: it needs stairs."
            } else if !has_door[i] {
                "This room has no door yet."
            } else if !open[i] {
                "This room is too full to walk into."
            } else {
                "Nobody can get into this room."
            };
            out.push((r.level, at, why.into()));
        }
        for k in &c.nav.links {
            let Some(o) = self.objects.get(k.obj).filter(|_| c.nav.area[k.foot] == c.main && c.nav.area[k.head] == 0) else { continue };
            let p = l.local(o.pos());
            out.push((o.level, [p.x as i32, p.z as i32], "These stairs end at a wall or in the air. Turn them, move them, or build a floor at the top.".into()));
        }
        for (id, room) in &c.objects {
            let Some(o) = self.objects.get(*id) else { continue };
            let def = d.obj(o.def);
            let slots: Vec<u8> = (0..def.slots.len() as u8).filter(|s| matches!(def.slots[*s as usize].kind, SlotKind::Stand | SlotKind::Sit | SlotKind::Lie)).collect();
            // In a closed room the room is the news.
            if !slots.is_empty() && entered[*room as usize] && !slots.iter().any(|s| self.reachable(d, c.main, *id, *s)) {
                let p = l.local(o.pos());
                out.push((o.level, [p.x as i32, p.z as i32], format!("Nobody can get to the {}.", def.name)));
            }
        }
        out
    }

    /// The faults that were not there before.
    pub fn news_of(before: &[Fault], after: Vec<Fault>) -> Vec<Value> {
        after.into_iter().filter(|f| !before.contains(f)).take(6).map(|(l, at, text)| json!({"level": l, "at": at, "text": text})).collect()
    }
}
