//! Bodies: walking, yielding, slots, sitting and lying down.
use crate::defs::{Defs, SlotKind};
use crate::keys::*;
use crate::math::*;
use crate::nav::Spot;
use crate::person::*;
use crate::state::World;

pub const SIT_TICKS: u32 = 16;
pub const STAND_TICKS: u32 = 13;
pub const LIE_TICKS: u32 = 40;
pub const RISE_TICKS: u32 = 35;
/// Closest that a walker comes to somebody standing.
const ELBOW: f32 = 0.42;

/// How much faster people walk in the street than indoors.
pub const STRIDE: f32 = 1.45;

/// A place to walk to.
#[derive(Clone, Copy, Debug)]
pub struct Dest {
    pub lot: u32,
    pub l: u8,
    /// Free cell centre near the goal.
    pub near: V2,
    /// Exact end, reached in a straight line from `near`.
    pub end: V2,
}

impl World {
    /// Ways to step up to a slot: (enter point, free cell beside it), all in world metres.
    pub fn slot_doors(&self, d: &Defs, obj: u32, slot: u8) -> Vec<(V2, usize)> {
        let Some(o) = self.objects.get(obj) else { return vec![] };
        let (Some(c), Some(lot)) = (self.cache(o.lot), self.lot(o.lot)) else { return vec![] };
        let org = lot.origin();
        let mut out = vec![];
        for e in o.slot_enters(d, slot as usize) {
            if let Some(cell) = c.nav.snap(o.level, e - org, 0.45) {
                out.push((e, cell));
            }
        }
        if out.is_empty() {
            let p = o.slot_pos(d, slot as usize);
            if let Some(cell) = c.nav.snap(o.level, p - org, 1.15) {
                out.push((c.nav.spot(cell).p + org, cell));
            }
        }
        out
    }

    /// Connected area a person stands in (0 when boxed in).
    pub fn area_of(&self, pid: u32) -> u16 {
        let p = self.p(pid);
        let (Some(c), Some(lot)) = (self.cache(p.lot), self.lot(p.lot)) else { return 0 };
        c.nav.snap(p.l, lot.local(p.pos()), 1.3).map(|i| c.nav.area[i]).unwrap_or(0)
    }

    /// Can this person get to this slot on the same lot?
    pub fn reachable(&self, d: &Defs, area: u16, obj: u32, slot: u8) -> bool {
        let Some(o) = self.objects.get(obj) else { return false };
        let Some(c) = self.cache(o.lot) else { return false };
        area != 0 && self.slot_doors(d, obj, slot).iter().any(|x| c.nav.area[x.1] == area)
    }

    pub fn dest_for_slot(&self, d: &Defs, pid: u32, obj: u32, slot: u8) -> Option<Dest> {
        let o = self.objects.get(obj)?;
        let c = self.cache(o.lot)?;
        let org = self.lot(o.lot)?.origin();
        let p = self.p(pid);
        let area = if p.lot == o.lot { self.area_of(pid) } else { 0 };
        let doors = self.slot_doors(d, obj, slot);
        let best = doors
            .iter()
            .filter(|x| area == 0 || c.nav.area[x.1] == area)
            .min_by(|a, b| a.0.dist2(p.pos()).total_cmp(&b.0.dist2(p.pos())))?;
        let stand = d.obj(o.def).slots[slot as usize].kind == SlotKind::Stand;
        let end = if stand && d.obj(o.def).slots[slot as usize].enter.is_empty() {
            o.slot_pos(d, slot as usize)
        } else {
            best.0
        };
        Some(Dest { lot: o.lot, l: o.level, near: c.nav.spot(best.1).p + org, end })
    }

    /// Plan a walk. False when there is no way.
    pub fn walk_to(&mut self, d: &Defs, pid: u32, dest: Dest) -> bool {
        let p = self.p(pid);
        if p.stage == crate::defs::Stage::Baby || p.carrier != 0 {
            return false;
        }
        let from = Way::at(p.pos(), p.l, p.lot);
        let mut path = vec![];
        // Step out of a shower or off a treadmill the way one got in.
        if let (Some((o, s)), Posture::Stand) = (p.slot, p.posture) {
            if let Some(ob) = self.objects.get(o) {
                let def = &d.obj(ob.def).slots[s as usize];
                if def.kind == SlotKind::Stand && !def.enter.is_empty() {
                    if let Some((e, _)) = self.slot_doors(d, o, s).first() {
                        path.push(Way::at(*e, p.l, p.lot));
                    }
                }
            }
        }
        let start = path.last().copied().unwrap_or(from);
        let ok = if start.lot == dest.lot && start.lot != 0 {
            self.lot_path(start, dest.l, dest.near, &mut path, pid)
        } else {
            self.town_path(start, dest, &mut path, pid)
        };
        if !ok {
            self.count.failed_paths += 1;
            return false;
        }
        path.push(Way::at(dest.end, dest.l, dest.lot));
        let speed = self.pace(d, pid);
        let p = self.pm(pid);
        p.walk = Some(Walk { path, i: 0, speed, ..Default::default() });
        self.mark_id(pid);
        true
    }

    /// Path inside one lot, appended to `out` without the start point.
    fn lot_path(&mut self, from: Way, l: u8, to: V2, out: &mut Vec<Way>, pid: u32) -> bool {
        let Some(org) = self.lot(from.lot).map(|x| x.origin()) else { return false };
        let crowd: Vec<Spot> = self
            .spots
            .iter()
            .filter(|s| s.here && s.lot == from.lot && s.id != pid && !s.moving)
            .map(|s| Spot { l: s.l, p: s.p - org })
            .collect();
        let Some(ci) = self.cache.iter().position(|c| c.lot == from.lot) else { return false };
        let nav = &self.cache[ci].nav;
        let Some(a) = nav.snap(from.l, from.p() - org, 1.3) else { return false };
        // Something may stand right in the gate (old saves): then one squeezes past.
        let gate = self.lot(from.lot).is_some_and(|x| x.gates.iter().chain([&x.gate]).any(|g| v2(g[0], g[1]).dist2(to - org) < 0.01));
        let Some(b) = nav.snap(l, to - org, if gate { 1.5 } else { 0.6 }) else { return false };
        let Some(pts) = nav.path(&mut self.scratch, a, b, &crowd) else { return false };
        for (i, s) in pts.iter().enumerate() {
            // The first cell is where they already are, unless they must first step clear of furniture.
            if i == 0 && pts.len() > 1 && nav.clear_line(s.l, from.p() - org, pts[1].p) && pts[1].l == s.l {
                continue;
            }
            let w = s.p + org;
            out.push(Way::at(w, s.l, from.lot));
        }
        true
    }

    /// Lot path, then sidewalk, then lot path.
    fn town_path(&mut self, from: Way, dest: Dest, out: &mut Vec<Way>, pid: u32) -> bool {
        let mut at = from.p();
        let end = self.lot(dest.lot).map(|l| l.gate_world()).unwrap_or(dest.near);
        if from.lot != 0 {
            let gate = match self.lot(from.lot) {
                Some(l) => l.gate_to(end),
                None => return false,
            };
            if !self.lot_path(from, 0, gate, out, pid) {
                return false;
            }
            at = gate;
        }
        let goal = if dest.lot != 0 {
            match self.lot(dest.lot) {
                Some(l) => l.gate_to(at),
                None => return false,
            }
        } else {
            dest.near
        };
        let mut street = vec![Way::at(at, 0, 0)];
        self.street.route(at, goal, &mut street);
        street.push(Way::at(goal, 0, 0));
        out.extend(street);
        if dest.lot != 0 {
            out.push(Way::at(goal, 0, dest.lot));
            return self.lot_path(Way::at(goal, 0, dest.lot), dest.l, dest.near, out, pid);
        }
        true
    }

    pub fn pace(&self, d: &Defs, pid: u32) -> f32 {
        let p = self.p(pid);
        let mut v = d.stages[p.stage as usize].walk;
        let feel = d.moods.get(p.mood.i()).map(|m| m.id.as_str()).unwrap_or("");
        v *= match feel {
            "sad" => 0.84,
            "lively" | "angry" => 1.12,
            _ => 1.0,
        };
        if p.due != 0 {
            v *= 0.85;
        }
        if p.needs[1] < 12.0 {
            v *= 0.85;
        }
        if p.mode() == Source::Duty && p.job.as_ref().is_some_and(|j| j.until != 0) {
            v = v.max(1.5);
        }
        if p.acting().is_some_and(|a| Some(a) == d.act_named("answer_door")) {
            v = v.max(1.7);
        }
        if p.pace > 0.0 {
            v = v.min(p.pace);
        }
        v
    }

    /// Metres per second in the street: people step out there, short of running.
    pub fn street_speed(v: f32) -> f32 {
        if v > 1.6 { v } else { (v * STRIDE).min(1.95) }
    }

    /// Game minutes from one lot to another on foot. `to` 0 = to the bus out of town.
    pub fn trip_minutes(&self, from: u32, to: u32) -> i32 {
        let Some(a) = self.lot(from).map(|l| l.gate_world()) else { return 0 };
        let b = match to {
            0 => self.street.stop(a),
            _ => self.lot(to).map(|l| l.gate_world()),
        };
        let Some(b) = b else { return 0 };
        (((a.x - b.x).abs() + (a.z - b.z).abs()) / 1.75) as i32
    }

    /// A place in the queue at the bus stop nearest to them.
    pub fn bus_queue(&mut self, pid: u32) -> Option<Dest> {
        let s = self.street.stop(self.p(pid).pos())?;
        let end = s + v2(self.rng.range(-2.0, 2.0), self.rng.range(-0.4, 0.4));
        Some(Dest { lot: 0, l: 0, near: s, end })
    }

    /// The bus takes somebody out of town, from where they stand.
    pub fn board(&mut self, pid: u32) {
        let p = self.pm(pid);
        p.out = true;
        let (lot, x, z) = (p.lot, p.x, p.z);
        if lot == 0 {
            self.event(serde_json::json!({"t": self.tick, "k": "bus", "who": pid, "to": "out", "at": [x, z]}));
        }
        self.mark_id(pid);
    }

    /// And brings them back; from the stop they walk home.
    pub fn alight(&mut self, d: &Defs, pid: u32) {
        let gate = self.lot(self.home_lot(pid)).map(|l| l.gate_world()).filter(|_| !self.street.stops.is_empty());
        let away = self.lodging(pid) || self.p(pid).stage == crate::defs::Stage::Baby;
        let Some(gate) = gate.filter(|_| !away) else { return self.come_back(d, pid) };
        self.arrive_by_bus(pid, gate);
        if let Some(act) = d.act_named("go_home") {
            let id = self.new_id();
            self.pm(pid).queue.insert(0, crate::person::Order { id, act, source: Source::Duty, ..Default::default() });
        }
    }

    /// Off the bus, at the stop nearest to where they are going.
    pub fn arrive_by_bus(&mut self, pid: u32, near: V2) {
        let s = self.street.stop(near).unwrap_or(near) + v2(self.rng.range(-2.0, 2.0), self.rng.range(-0.4, 0.4));
        let p = self.pm(pid);
        p.out = false;
        p.outfit = "everyday".into();
        (p.lot, p.l, p.x, p.z) = (0, 0, s.x, s.z);
        self.mark_id(pid);
        self.event(serde_json::json!({"t": self.tick, "k": "bus", "who": pid, "to": "home", "at": [s.x, s.z]}));
    }

    /// One tick of walking for the person at index `i`.
    pub fn walk_tick(&mut self, d: &Defs, i: usize) {
        let me = self.spots[i];
        let tick = self.tick;
        let p = &mut self.people.0[i];
        let Some(w) = &mut p.walk else { return };
        let Some(next) = w.path.get(w.i).copied() else {
            self.arrive(i);
            return;
        };
        let here = me.p;
        // Out in the street people step out.
        let mut left = 0.1 * if me.lot == 0 { World::street_speed(w.speed) } else { w.speed };
        let goal = next.p();
        let gap = here.dist(goal);
        let step = if gap <= left { goal } else { here + (goal - here) * (left / gap) };

        // Somebody in the way?
        if me.lot != 0 && next.l == p.l && tick >= w.squeeze {
            let mut block = None;
            for s in &self.spots {
                if s.lot == me.lot && s.l == me.l && s.here && s.id != me.id {
                    let r = if s.moving { 0.5 } else { ELBOW };
                    let d1 = s.p.dist2(step);
                    if d1 < r * r && d1 < s.p.dist2(here) - 1e-5 {
                        block = Some((s.id, s.moving));
                        break;
                    }
                }
            }
            if let Some((who, moving)) = block {
                self.blocked(d, me.id, who, moving);
                return;
            }
            if w.wait > 0 {
                w.wait -= 1;
            }
        }

        let p = &mut self.people.0[i];
        let w = p.walk.as_mut().unwrap();
        let mut pos = here;
        let mut dir = v2(0.0, 0.0);
        loop {
            let Some(n) = w.path.get(w.i).copied() else { break };
            if n.l != p.l {
                // Stairs: the pair of points spans the flight; climb at a steady pace.
                let total = pos.dist(n.p()).max(0.5) + 1.6;
                let part = left / total;
                let up = if n.l > p.l { 1.0 } else { -1.0 };
                let whole = crate::place::STOREY;
                p.y += up * whole * part;
                dir = n.p() - pos;
                let done = (p.y.abs() / whole).min(1.0);
                let prev = (done - part).max(0.0);
                pos = pos.lerp(n.p(), clamp01(part / (1.0 - prev).max(1e-3)));
                if done >= 0.999 {
                    p.l = n.l;
                    p.y = 0.0;
                    pos = n.p();
                    w.i += 1;
                }
                break;
            }
            let gap = pos.dist(n.p());
            if gap > 1e-4 {
                dir = n.p() - pos;
            }
            if gap <= left {
                pos = n.p();
                left -= gap;
                p.lot = n.lot;
                w.i += 1;
                if left <= 0.0 {
                    break;
                }
            } else {
                pos = pos + (n.p() - pos) * (left / gap);
                break;
            }
        }
        if dir.len() > 1e-4 {
            let want = yaw_of(dir);
            p.yaw = wrap(p.yaw + wrap(want - p.yaw).clamp(-0.7, 0.7));
        }
        p.x = pos.x;
        p.z = pos.z;
        let done = w.i >= w.path.len();
        let s = &mut self.spots[i];
        s.p = pos;
        s.l = p.l;
        s.lot = p.lot;
        if done {
            self.arrive(i);
        }
    }

    fn arrive(&mut self, i: usize) {
        let t = self.tick;
        let p = &mut self.people.0[i];
        p.walk = None;
        p.pace = 0.0;
        p.next = t;
        self.spots[i].moving = false;
    }

    /// Getting past somebody: wait, walk around, ask them to move, squeeze by.
    fn blocked(&mut self, d: &Defs, me: u32, who: u32, moving: bool) {
        self.count.waits += 1;
        let tick = self.tick;
        let patience = if moving {
            if me < who {
                4
            } else {
                12
            }
        } else {
            2
        };
        let p = self.pm(me);
        let w = p.walk.as_mut().unwrap();
        w.wait += 1;
        if w.wait < patience {
            return;
        }
        w.wait = 0;
        w.stuck += 1;
        match w.stuck {
            1 => {
                self.count.detours += 1;
                self.repath(me);
            }
            2 => {
                self.count.nudges += 1;
                self.nudge(d, who, me);
            }
            _ => {
                self.count.squeezes += 1;
                let p = self.pm(me);
                let w = p.walk.as_mut().unwrap();
                w.squeeze = tick + 14;
                w.stuck = 1;
            }
        }
    }

    /// Plan again from here to the end of the current lot's stretch, around people.
    fn repath(&mut self, pid: u32) {
        let p = self.p(pid);
        let Some(w) = &p.walk else { return };
        let from = Way::at(p.pos(), p.l, p.lot);
        let mut k = w.i;
        while k + 1 < w.path.len() && w.path[k + 1].lot == p.lot {
            k += 1;
        }
        // Keep the exact last point; aim for the corner before it.
        let aim = if k > w.i { k - 1 } else { k };
        let goal = w.path[aim];
        let rest: Vec<Way> = w.path[aim..].to_vec();
        let mut path = vec![];
        if self.lot_path(from, goal.l, goal.p(), &mut path, pid) {
            path.extend(rest);
            let p = self.pm(pid);
            let w = p.walk.as_mut().unwrap();
            w.path = path;
            w.i = 0;
        }
    }

    /// Ask an idle person to step aside.
    pub fn nudge(&mut self, d: &Defs, who: u32, by: u32) {
        let p = self.p(who);
        if p.walk.is_some() || p.posture != Posture::Stand || p.shift.is_some() || p.pair != 0 {
            return;
        }
        let idle = p.action.is_none();
        let chatting = p.conv != 0 && p.action.as_ref().is_some_and(|a| !d.act(a.order.act).hidden);
        if !idle || chatting {
            return;
        }
        let from = self.p(by).pos();
        if let Some(dest) = self.free_spot_near(who, 0.7, 2.2, Some(from)) {
            self.release_slot(who);
            self.walk_to(d, who, dest);
        }
    }

    /// A free standing place in the same room, at least `lo` and at most `hi` metres away, not in a doorway.
    pub fn free_spot_near(&mut self, pid: u32, lo: f32, hi: f32, away: Option<V2>) -> Option<Dest> {
        let p = self.p(pid);
        let (lot, l, pos) = (p.lot, p.l, p.pos());
        let room = self.room_of(lot, l, pos);
        let mut best: Option<(f32, V2)> = None;
        for _ in 0..14 {
            let a = self.rng.range(-PI, PI);
            let r = self.rng.range(lo, hi);
            let q = pos + forward(a) * r;
            if self.room_of(lot, l, q) != room || !self.standable(lot, l, q, pid) {
                continue;
            }
            let score = away.map(|w| q.dist(w)).unwrap_or(0.0) + self.rng.f() * 0.5;
            if best.is_none_or(|b| score > b.0) {
                best = Some((score, q));
            }
        }
        best.map(|(_, q)| Dest { lot, l, near: q, end: q })
    }

    /// Free floor, no doorway, nobody and no busy slot there.
    pub fn standable(&self, lot: u32, l: u8, p: V2, pid: u32) -> bool {
        let (Some(c), Some(lo)) = (self.cache(lot), self.lot(lot)) else { return false };
        let q = p - lo.origin();
        c.nav.free(l, q)
            && !c.nav.doorway(l, q)
            && !self.spots.iter().any(|s| s.here && s.id != pid && s.lot == lot && s.l == l && s.p.dist2(p) < 0.36)
            && !self.people.iter().any(|o| {
                o.id != pid
                    && o.lot == lot
                    && o.walk.as_ref().and_then(|w| w.path.last()).is_some_and(|e| e.l == l && e.p().dist2(p) < 0.36)
            })
    }

    pub fn reserve(&mut self, pid: u32, obj: u32, slot: u8) -> bool {
        if slot == 255 {
            return true;
        }
        match self.objects.get_mut(obj).and_then(|o| o.used.get_mut(slot as usize)) {
            Some(u) if *u == 0 || *u == pid => {
                *u = pid;
                true
            }
            _ => false,
        }
    }
    pub fn unreserve(&mut self, pid: u32, obj: u32, slot: u8) {
        if let Some(u) = self.objects.get_mut(obj).and_then(|o| o.used.get_mut(slot as usize)) {
            if *u == pid {
                *u = 0;
            }
        }
    }
    /// Give up the slot one is in (the body is already out of it).
    pub fn release_slot(&mut self, pid: u32) {
        if let Some((o, s)) = self.pm(pid).slot.take() {
            self.unreserve(pid, o, s);
        }
    }

    /// Start getting out of a seat or bed. Returns the tick at which they stand, or None if standing already.
    pub fn rise(&mut self, d: &Defs, pid: u32) -> Option<u32> {
        let p = self.p(pid);
        if p.posture == Posture::Stand {
            return None;
        }
        let dur = if p.posture == Posture::Lie { RISE_TICKS } else { STAND_TICKS };
        let mut out = p.pos();
        let mut yaw = p.yaw;
        if let Some((o, s)) = p.slot {
            let doors = self.slot_doors(d, o, s);
            let free = |v: V2| !self.spots.iter().any(|q| q.here && q.id != pid && q.lot == p.lot && q.p.dist2(v) < 0.2);
            // Not into the pocket between desk and wall.
            let main = self.cache(p.lot).map(|c| c.main).unwrap_or(0);
            let leads = |cell: usize| self.cache(p.lot).is_some_and(|c| c.nav.area[cell] == main);
            let pick = doors.iter().find(|x| leads(x.1) && free(x.0)).or(doors.iter().find(|x| leads(x.1)));
            if let Some(e) = pick.or(doors.iter().find(|x| free(x.0))).or(doors.first()) {
                out = e.0;
            }
            if let Some(ob) = self.objects.get(o) {
                if out.dist(ob.pos()) > 0.2 {
                    yaw = if p.posture == Posture::Lie { yaw_of(out - ob.pos()) } else { ob.slot_yaw(d, s as usize) };
                }
            }
        }
        let t = self.tick;
        let p = self.pm(pid);
        p.shift = Some(Shift { to: Posture::Stand, t0: t, dur });
        p.asleep = false;
        p.anim = None;
        p.x = out.x;
        p.z = out.z;
        p.yaw = yaw;
        self.mark_id(pid);
        Some(t + dur)
    }

    /// Start sitting or lying down in a slot one stands beside.
    pub fn settle(&mut self, d: &Defs, pid: u32, obj: u32, slot: u8) -> Option<u32> {
        let o = self.objects.get(obj)?;
        let kind = d.obj(o.def).slots[slot as usize].kind;
        let (pos, yaw) = (o.slot_pos(d, slot as usize), o.slot_yaw(d, slot as usize));
        let t = self.tick;
        let p = self.pm(pid);
        p.slot = Some((obj, slot));
        p.yaw = yaw;
        p.x = pos.x;
        p.z = pos.z;
        p.anim = None;
        let r = match kind {
            SlotKind::Stand => None,
            SlotKind::Sit => {
                p.shift = Some(Shift { to: Posture::Sit, t0: t, dur: SIT_TICKS });
                Some(t + SIT_TICKS)
            }
            SlotKind::Lie => {
                p.shift = Some(Shift { to: Posture::Lie, t0: t, dur: LIE_TICKS });
                Some(t + LIE_TICKS)
            }
        };
        self.mark_id(pid);
        r
    }

    /// Last resort: put somebody on the nearest free floor (or at the gate).
    pub fn rescue(&mut self, d: &Defs, pid: u32) {
        self.count.teleports += 1;
        self.release_slot(pid);
        let p = self.p(pid);
        let (lot, l, pos) = (p.lot, p.l, p.pos());
        let (Some(c), Some(lo)) = (self.cache(lot), self.lot(lot)) else { return };
        let org = lo.origin();
        let gate = lo.gate_world();
        let gate_area = c.nav.snap(0, gate - org, 1.0).map(|i| c.nav.area[i]).unwrap_or(0);
        let mut to = (0u8, gate);
        if let Some(i) = c.nav.snap(l, pos - org, 2.5) {
            if c.nav.area[i] == gate_area || gate_area == 0 {
                to = (l, c.nav.spot(i).p + org);
            }
        }
        let t = self.tick;
        let p = self.pm(pid);
        p.l = to.0;
        p.x = to.1.x;
        p.z = to.1.z;
        p.y = 0.0;
        p.walk = None;
        p.shift = None;
        p.posture = Posture::Stand;
        p.next = t + 5;
        self.mark_id(pid);
        let _ = d;
    }

    pub fn face(&mut self, pid: u32, at: V2) {
        let p = self.pm(pid);
        let v = at - p.pos();
        if v.len() > 0.05 {
            p.yaw = yaw_of(v);
        }
    }

    pub fn play(&mut self, d: &Defs, pid: u32, id: AnimKey, dur: u32, looped: bool) {
        let t = self.tick;
        let slot = self.p(pid).slot;
        let p = self.pm(pid);
        let clip = d.anim_ticks(id);
        p.anim = Some(Playing {
            id,
            t0: t,
            dur: if looped { clip } else { dur },
            looped,
            obj: slot.map(|s| s.0).unwrap_or(0),
            slot: slot.map(|s| s.1).unwrap_or(0),
        });
    }
}
