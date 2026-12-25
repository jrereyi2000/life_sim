//! Babies and toddlers: who holds them, where they are put down, and how they lie, sleep and wait.
use crate::clock::*;
use crate::defs::*;
use crate::exec::Flow;
use crate::keys::*;
use crate::math::*;
use crate::person::*;
use crate::state::{Tried, World};
use serde_json::json;

/// What may be done with somebody small in one's arms.
const WITH_ARMS_FULL: &[&str] = &["go_here", "go_home", "go_out", "visit", "panic", "settle_small", "pick_up_small", "put_to_bed", "put_down_small"];

/// Ticks to leave it alone after so many tries in vain: 20 minutes, then 40, up to more than five hours.
fn rest_after(n: u8) -> u32 {
    200 << n.min(4) as u32
}

impl World {
    /// The small one in somebody's arms, 0 = none.
    pub fn in_arms(&self, pid: u32) -> u32 {
        self.people.iter().find(|q| q.carrier == pid && !q.dead).map(|q| q.id).unwrap_or(0)
    }

    pub fn is_care(&self, d: &Defs, act: ActKey) -> bool {
        d.act(act).activity == d.activity("care")
    }

    /// A small one waits while somebody comes to look after them.
    pub fn wait_for(&mut self, d: &Defs, q: u32, by: u32) {
        let o = self.p(q);
        if o.stage > Stage::Child || o.carrier != 0 || o.pair != 0 || o.shift.is_some() || o.y != 0.0 {
            return;
        }
        if o.stage == Stage::Child && (o.mode() != Source::Auto || o.asleep || o.conv != 0) {
            return;
        }
        if o.tended == by && o.walk.is_none() {
            return;
        }
        if !o.asleep {
            self.interrupt(d, q);
        }
        let t = self.tick;
        let p = self.pm(q);
        p.tended = by;
        p.walk = None;
        p.next = t + 10;
        self.mark_id(q);
    }

    /// Held or waiting: true while a small one has nothing to decide.
    pub fn waits(&mut self, d: &Defs, pid: u32) -> bool {
        let p = self.p(pid);
        if p.carrier != 0 {
            return true;
        }
        if p.tended == 0 {
            return false;
        }
        let by = p.tended;
        let still = self.people.get(by).is_some_and(|q| {
            q.present() && q.lot == p.lot && q.action.as_ref().is_some_and(|a| a.order.target == Target::Person(pid) && self.is_care(d, a.order.act))
        });
        if still && self.p(by).walk.is_none() && !self.p(pid).asleep && self.p(pid).posture == Posture::Stand {
            let at = self.p(by).pos();
            self.face(pid, at);
        }
        if !still {
            self.pm(pid).tended = 0;
            if self.p(pid).posture == Posture::Stand {
                self.pm(pid).anim = None;
            }
        }
        still
    }

    /// Step "lift": take the target into the arms.
    pub fn lift(&mut self, d: &Defs, pid: u32, phase: u8) -> Flow {
        let t = self.tick;
        let Some(Target::Person(b)) = self.p(pid).action.as_ref().map(|a| a.order.target) else { return Flow::Next };
        let Some(q) = self.people.get(b) else { return Flow::Fail("nobody is there".into()) };
        if q.stage > Stage::Toddler || q.carrier == pid {
            return Flow::Next;
        }
        if q.carrier != 0 {
            return Flow::Fail(format!("{} is holding {}", self.p(q.carrier).first, q.first));
        }
        let me = self.p(pid);
        if !q.present() || q.lot != me.lot || q.l != me.l || q.pos().dist(me.pos()) > 2.4 {
            return Flow::Fail("they are out of reach".into());
        }
        if self.in_arms(pid) != 0 {
            return Flow::Fail("both arms are full".into());
        }
        if phase == 0 {
            let at = q.pos();
            let high = q.slot.is_some();
            self.wait_for(d, b, pid);
            self.face(pid, at);
            let clip = d.anim(if high { "pick_up" } else { "pick_floor" });
            let dur = d.anim_ticks(clip).max(10);
            self.play(d, pid, clip, dur, false);
            self.set_phase(pid, 1);
            return Flow::Wait(t + dur);
        }
        self.hoist(d, pid, b);
        Flow::Next
    }

    /// Into the arms, at once.
    pub fn hoist(&mut self, d: &Defs, pid: u32, b: u32) {
        let asleep = self.p(b).stage == Stage::Baby && self.p(b).asleep;
        self.end_action(d, b, false);
        self.leave_conv(d, b);
        self.release_slot(b);
        let (lot, l, x, z, yaw) = {
            let p = self.p(pid);
            (p.lot, p.l, p.x, p.z, p.yaw)
        };
        let t = self.tick;
        let q = self.pm(b);
        (q.lot, q.l, q.x, q.z, q.yaw, q.y) = (lot, l, x, z, yaw, 0.0);
        q.carrier = pid;
        q.tended = 0;
        q.asleep = asleep;
        q.posture = Posture::Stand;
        (q.shift, q.walk, q.anim, q.up, q.look) = (None, None, None, None, None);
        q.next = t + 10;
        self.pm(pid).anim = None;
        self.mark_id(b);
        self.event(json!({"t": t, "k": "lifted", "who": b, "by": pid}));
    }

    /// Time for a crib or a bed? Not for somebody wide awake, whatever the clock says.
    pub fn sleepy_time(&self, b: u32) -> bool {
        let q = self.p(b);
        let h = self.hour();
        q.asleep || q.needs[1] < 40.0 || !(6.5..19.5).contains(&h) && q.needs[1] < 82.0
    }

    /// Caring, cleaning and mending are done for a reason; called for again soon after, they did not help.
    pub fn remember_try(&mut self, d: &Defs, act: ActKey, target: u32, started: u32) {
        let kind = d.activities[d.act(act).activity.i()].id.as_str();
        if target == 0 || !matches!(kind, "care" | "clean" | "repair") {
            return;
        }
        let t = self.tick;
        // Long enough ago to count as a new occasion.
        self.tried.retain(|x| t - x.t < 7_200 || x.act == act && x.target == target);
        match self.tried.iter_mut().find(|x| x.act == act && x.target == target) {
            Some(x) => {
                x.n = if started.saturating_sub(x.t) < 1_800 + rest_after(x.n) { (x.n + 1).min(4) } else { 0 };
                x.t = t;
            }
            None => self.tried.push(Tried { act, target, t, n: 0 }),
        }
    }

    /// Was this done a moment ago, by whomever, and is it too soon to try again? Each time in vain the wait doubles.
    /// Hunger does not wait that long.
    pub fn just_did(&self, act: ActKey, target: u32, urgent: bool) -> bool {
        self.tried.iter().any(|x| x.act == act && x.target == target && self.tick - x.t < rest_after(if urgent { 0 } else { x.n }))
    }

    /// Step "seek_cot": find the crib or bed for the one in the arms and bind it to a role. Result 1 = found, 0 = a rug will do.
    pub fn seek_cot(&mut self, d: &Defs, pid: u32, role: &str) -> Flow {
        let b = self.in_arms(pid);
        let a = self.p(pid).action.as_ref().unwrap();
        let bed = d.act(a.order.act).id == "put_to_bed";
        let ix = d.act(a.order.act).role_list.iter().position(|r| r.0 == role).map(|i| i + 1).unwrap_or(0);
        let found = if b != 0 && (bed || self.sleepy_time(b)) { self.cot_for(d, pid, b) } else { None };
        let a = self.pm(pid).action.as_mut().unwrap();
        a.n = found.is_some() as u8 as f32;
        if let (Some(f), Some(r)) = (found, a.roles.get_mut(ix)) {
            *r = f;
        }
        Flow::Next
    }

    /// A free crib for a baby, their own or any free bed for a toddler, with the place to stand at it.
    pub fn cot_for(&self, d: &Defs, pid: u32, b: u32) -> Option<Bound> {
        let p = self.p(pid);
        let baby = self.p(b).stage == Stage::Baby;
        let c = self.cache(p.lot)?;
        let area = self.area_of(pid);
        let mut best: Option<(f32, Bound)> = None;
        for id in c.tagged(d.tag(if baby { "crib" } else { "sleepable" })) {
            let Some(o) = self.objects.get(*id) else { continue };
            let Some(lie) = o.slot_by(d, "lie").into_iter().find(|s| o.used[*s] == 0) else { continue };
            if o.fire > 0.0 || o.used.iter().any(|u| *u != 0 && !baby) {
                continue;
            }
            let mut score = o.pos().dist(p.pos()) + if o.level != p.l { 8.0 } else { 0.0 };
            if !baby {
                if o.owners.contains(&b) {
                    score -= 60.0;
                } else if !o.owners.is_empty() {
                    score += 60.0;
                }
                if d.obj(o.def).has(d.k.tag_child_only) {
                    score -= 10.0;
                }
            }
            let stand = o.slot_by(d, "stand").first().copied();
            let ok = match stand {
                Some(s) => o.used[s] == 0 && self.reachable(d, area, *id, s as u8),
                None => self.reachable(d, area, *id, lie as u8),
            };
            if ok && best.is_none_or(|x| score < x.0) {
                best = Some((score, Bound { obj: *id, slot: stand.map(|s| s as u8).unwrap_or(255) }));
            }
        }
        best.map(|x| x.1)
    }

    /// Step "carry_to": with the small one to a rug in this room, or right here.
    pub fn carry_to(&mut self, d: &Defs, pid: u32, phase: u8) -> Flow {
        if phase != 0 || self.in_arms(pid) == 0 {
            return Flow::Next;
        }
        let p = self.p(pid);
        let (lot, l, at) = (p.lot, p.l, p.pos());
        let rug = d.tag("rug");
        let room = self.room_of(lot, l, at);
        let spots: Vec<V2> = self
            .cache(lot)
            .map(|c| c.tagged(rug).to_vec())
            .unwrap_or_default()
            .iter()
            .filter_map(|o| self.objects.get(*o))
            .filter(|o| o.level == l && o.pos().dist(at) < 9.0 && (self.room_of(lot, l, o.pos()) == room || o.pos().dist(at) < 5.0))
            .flat_map(|o| [v2(0.0, 0.0), v2(0.5, 0.0), v2(-0.5, 0.0), v2(0.0, 0.5), v2(0.0, -0.5)].map(|v| o.at(v)))
            .collect();
        let step = v2(0.0, 0.45);
        for q in spots {
            // The baby goes on the rug, the knees beside it.
            let near = q + if self.standable(lot, l, q + step, pid) { step } else { v2(0.0, -0.45) };
            if self.standable(lot, l, q, pid) && self.standable(lot, l, near, pid) && !self.wall_between(lot, l, q, near) {
                let dest = crate::body::Dest { lot, l, near, end: near };
                if self.walk_to(d, pid, dest) {
                    self.release_slot(pid);
                    self.set_phase(pid, 1);
                    return Flow::Walk;
                }
            }
        }
        Flow::Next
    }

    /// Step "set_down": into the crib or bed bound to the role, or on the floor in front.
    pub fn set_down(&mut self, d: &Defs, pid: u32, role: &str, phase: u8) -> Flow {
        let t = self.tick;
        let b = self.in_arms(pid);
        if b == 0 {
            return Flow::Next;
        }
        let a = self.p(pid).action.as_ref().unwrap();
        let ix = d.act(a.order.act).role_list.iter().position(|r| r.0 == role).map(|i| i + 1).unwrap_or(99);
        let cot = a.roles.get(ix).copied().filter(|r| r.obj != 0).map(|r| r.obj).unwrap_or(0);
        let near = self.objects.get(cot).is_some_and(|o| o.lot == self.p(pid).lot && o.dist_to(d, self.p(pid).pos()) < 1.4);
        let cot = if near { cot } else { 0 };
        if phase == 0 {
            if let Some(o) = self.objects.get(cot) {
                let at = o.pos();
                self.face(pid, at);
            }
            let clip = d.anim(if cot != 0 { "put_down" } else { "pick_floor" });
            let dur = d.anim_ticks(clip).max(10);
            self.play(d, pid, clip, dur, false);
            self.set_phase(pid, 1);
            return Flow::Wait(t + dur);
        }
        self.put_small(d, pid, b, cot);
        Flow::Next
    }

    fn put_small(&mut self, d: &Defs, pid: u32, b: u32, cot: u32) {
        let t = self.tick;
        let baby = self.p(b).stage == Stage::Baby;
        if cot != 0 && self.lie_in(d, b, cot) {
            if !baby {
                // Tucked in: the rest is up to them.
                if let Some(act) = d.act_named(if self.sleepy_time(b) { "sleep" } else { "nap" }) {
                    let id = self.new_id();
                    let q = self.pm(b);
                    q.queue.retain(|o| o.source != Source::Auto && o.act != act);
                    q.queue.insert(0, Order { id, act, target: Target::Object(cot), source: Source::Auto, ..Default::default() });
                }
            }
        } else {
            let p = self.p(pid);
            let (lot, l, at, yaw) = (p.lot, p.l, p.pos(), p.yaw);
            let mut spot = at;
            for k in [0.0, 0.7, -0.7, 1.4, -1.4, 2.2, -2.2] {
                let q = at + forward(yaw + k) * 0.48;
                if self.standable(lot, l, q, pid) && !self.wall_between(lot, l, q, at) {
                    spot = q;
                    break;
                }
            }
            if spot == at {
                if let Some(x) = self.free_spot_near(pid, 0.4, 1.8, None) {
                    spot = x.end;
                }
            }
            let q = self.pm(b);
            (q.carrier, q.lot, q.l, q.x, q.z, q.yaw) = (0, lot, l, spot.x, spot.z, yaw + PI * 0.5);
            q.posture = if baby { Posture::Lie } else { Posture::Stand };
        }
        let q = self.pm(b);
        q.carrier = 0;
        q.tended = 0;
        q.next = t + 5;
        self.mark_id(b);
        self.event(json!({"t": t, "k": "put_down", "who": b, "by": pid, "in": cot}));
    }

    /// Lie down in a free lying place of an object. False when there is none.
    fn lie_in(&mut self, d: &Defs, b: u32, obj: u32) -> bool {
        let Some(o) = self.objects.get(obj) else { return false };
        let Some(s) = o.slot_by(d, "lie").into_iter().find(|s| o.used[*s] == 0 || o.used[*s] == b) else { return false };
        let (pos, yaw, lot, l) = (o.slot_pos(d, s), o.slot_yaw(d, s), o.lot, o.level);
        self.release_slot(b);
        if !self.reserve(b, obj, s as u8) {
            return false;
        }
        let q = self.pm(b);
        (q.carrier, q.lot, q.l, q.x, q.z, q.yaw, q.y) = (0, lot, l, pos.x, pos.z, yaw, 0.0);
        q.slot = Some((obj, s as u8));
        q.posture = Posture::Lie;
        (q.walk, q.shift, q.anim) = (None, None, None);
        self.mark_id(b);
        true
    }

    /// Whatever happens, the small one ends up safe: in a crib nearby, or on the floor.
    pub fn lay_baby(&mut self, d: &Defs, pid: u32) {
        let b = self.in_arms(pid);
        if b != 0 {
            self.put_small(d, pid, b, 0);
            if self.p(b).lot == 0 || !self.p(b).present() {
                self.bring_home(d, b);
            }
        }
    }

    /// A small one appears at home: babies in a crib or on the floor of a room, toddlers on their feet.
    pub fn bring_home(&mut self, d: &Defs, b: u32) {
        let lot = self.home_lot(b);
        if self.lot(lot).is_none() {
            return;
        }
        self.release_slot(b);
        let baby = self.p(b).stage == Stage::Baby;
        let q = self.pm(b);
        (q.carrier, q.out, q.tended, q.y) = (0, false, 0, 0.0);
        (q.walk, q.shift, q.anim) = (None, None, None);
        q.posture = if baby { Posture::Lie } else { Posture::Stand };
        if baby {
            let cribs = self.cache(lot).map(|c| c.tagged(d.tag("crib")).to_vec()).unwrap_or_default();
            if cribs.iter().any(|c| self.lie_in(d, b, *c)) {
                return;
            }
        }
        if let Some(x) = self.random_spot(lot, Some(true)).or_else(|| self.random_spot(lot, None)) {
            let q = self.pm(b);
            (q.lot, q.l, q.x, q.z) = (lot, x.l, x.end.x, x.end.z);
        }
        self.mark_id(b);
    }

    /// Grown out of the crib: on their own feet on free floor.
    pub fn stand_small(&mut self, d: &Defs, b: u32) {
        let by = self.p(b).carrier;
        if by != 0 {
            self.lay_baby(d, by);
        }
        self.release_slot(b);
        let (lot, l, at) = (self.p(b).lot, self.p(b).l, self.p(b).pos());
        let spot = if self.standable(lot, l, at, b) { None } else { self.stand_by(0, lot, l, at, 2.4).map(|x| x.end) };
        let q = self.pm(b);
        if let Some(s) = spot {
            (q.x, q.z) = (s.x, s.z);
        }
        (q.posture, q.shift, q.asleep, q.carrier, q.tended) = (Posture::Stand, None, false, 0, 0);
        self.mark_id(b);
    }

    /// Every tick: who is carried goes where the arms go.
    pub fn carry_tick(&mut self, d: &Defs) {
        for i in 0..self.people.0.len() {
            let (b, by, dead) = {
                let p = &self.people.0[i];
                (p.id, p.carrier, p.dead)
            };
            if by == 0 || dead {
                continue;
            }
            match self.people.get(by) {
                Some(q) if q.present() => {
                    let (lot, l, x, z, y, yaw) = (q.lot, q.l, q.x, q.z, q.y, q.yaw);
                    let p = &mut self.people.0[i];
                    let moved = (p.x, p.z, p.lot, p.l) != (x, z, lot, l);
                    (p.lot, p.l, p.x, p.z, p.y, p.yaw) = (lot, l, x, z, y, yaw);
                    if moved {
                        self.mark(i);
                    }
                }
                _ => {
                    // Whoever held them is gone.
                    self.bring_home(d, b);
                }
            }
        }
    }

    /// Once a minute for a baby: they lie, they sleep, they wake.
    pub fn baby_minute(&mut self, d: &Defs, pid: u32) {
        let h = self.hour();
        let p = self.p(pid);
        if p.stage != Stage::Baby || p.out || p.dead {
            return;
        }
        let night = !(6.0..19.0).contains(&h);
        let loud = p.needs[0] < 22.0 || p.needs[2] < 14.0;
        let mut asleep = p.asleep;
        if asleep && (loud || p.needs[1] >= 98.0 && !night) {
            asleep = false;
        } else if !asleep && !loud && (p.needs[1] < 30.0 || night && p.needs[1] < 92.0) {
            asleep = p.tended == 0;
        }
        let held = p.carrier != 0;
        let p = self.pm(pid);
        p.asleep = asleep;
        if asleep {
            p.needs[1] = (p.needs[1] + 0.32).min(100.0);
        }
        if !held {
            p.posture = Posture::Lie;
            p.shift = None;
            if p.walk.take().is_some() {
                p.y = 0.0;
                self.mark_id(pid);
            }
        }
        if held || (self.tick / TICKS_PER_MIN + pid) % 10 != 0 {
            return;
        }
        let p = self.p(pid);
        if p.lot != self.home_lot(pid) || p.lot == 0 {
            return;
        }
        if p.asleep && p.slot.is_none() {
            let crib = self.cache(p.lot).is_some_and(|c| c.tagged(d.tag("crib")).iter().any(|o| self.objects.get(*o).is_some_and(|o| o.used.iter().all(|u| *u == 0))));
            if crib {
                self.call_carer(d, pid, "put_to_bed");
            }
        }
    }

    /// What must come before the next thing in the queue: putting down whoever is in the arms, or picking up whoever would be left behind.
    pub fn small_first(&mut self, d: &Defs, pid: u32) -> Option<Order> {
        let p = self.p(pid);
        if !p.stage.grown() || p.home == 0 {
            return None;
        }
        let next = p.queue.first().map(|o| (o.act, o.target));
        let name = next.map(|n| d.act(n.0).id.as_str()).unwrap_or("");
        let b = self.in_arms(pid);
        let id = |w: &mut World| w.new_id();
        if b != 0 {
            let same = next.is_some_and(|n| n.1 == Target::Person(b) && self.is_care(d, n.0));
            if same || WITH_ARMS_FULL.contains(&name) || self.p(pid).lot == 0 {
                return None;
            }
            let act = d.act_named("settle_small")?;
            return Some(Order { id: id(self), act, target: Target::Person(b), source: Source::Duty, ..Default::default() });
        }
        if !matches!(name, "go_home" | "go_out") || p.lot == 0 || p.lot == self.home_lot(pid) {
            return None;
        }
        let mates = self.homes.get(p.home)?.members.clone();
        let here = |w: &World, m: u32| w.p(m).present() && w.p(m).lot == w.p(pid).lot;
        if mates.iter().any(|m| *m != pid && self.p(*m).stage >= Stage::Teen && here(self, *m) && self.p(*m).acting() != d.k.go_home) {
            return None;
        }
        let small = *mates.iter().find(|m| self.p(**m).stage == Stage::Baby && here(self, **m) && self.p(**m).carrier == 0)?;
        let act = d.act_named("pick_up_small")?;
        let target = Target::Person(small);
        if self.p(pid).avoid.iter().any(|a| a.0 == act && a.1 == small && a.2 > self.tick) {
            return None;
        }
        Some(Order { id: id(self), act, target, source: Source::Duty, ..Default::default() })
    }

    /// The baby needs somebody: whoever is free, or else the best rested, gets up.
    pub fn call_carer(&mut self, d: &Defs, baby: u32, what: &str) {
        let Some(act) = d.act_named(what) else { return };
        if what == "put_to_bed" && self.just_did(act, baby, false) {
            return;
        }
        let b = self.p(baby);
        let Some(h) = self.homes.get(b.home) else { return };
        let mut best: Option<(f32, u32)> = None;
        for m in &h.members {
            let q = self.p(*m);
            if !q.stage.grown() || !q.present() || q.lot != b.lot || self.autonomy_of(*m) == 0 || q.dying != 0 || q.pair != 0 {
                continue;
            }
            if q.action.as_ref().is_some_and(|a| a.order.act == act && a.order.target == Target::Person(baby)) || q.queue.iter().any(|o| o.act == act) {
                return;
            }
            if q.action.is_some() && q.mode() != Source::Auto {
                continue;
            }
            if what == "put_to_bed" && q.asleep {
                continue;
            }
            let score = q.needs[1] + if q.asleep { 0.0 } else { 100.0 };
            if best.is_none_or(|x| score > x.0) {
                best = Some((score, *m));
            }
        }
        if let Some((_, m)) = best {
            if self.p(m).asleep {
                self.buff(d, m, d.buff("groggy"), 0, "");
            }
            self.order_now(d, m, act, Target::Person(baby), Source::Duty);
        }
    }
}
