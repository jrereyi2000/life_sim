//! The ceremony: where it is held, who stands where, who watches from a bench, and the day off that goes with it.
use crate::clock::*;
use crate::defs::*;
use crate::exec::Flow;
use crate::body::Dest;
use crate::math::*;
use crate::party::Party;
use crate::person::*;
use crate::state::{Bond, World};

/// From the middle of the couple to each of them.
const HALF: f32 = 0.45;
/// How far away a bench still belongs to the ceremony.
const NEAR: f32 = 9.0;

impl World {
    /// The best place on a lot for two people to stand in front of others: roomy, away from toilets, swings and
    /// gates; by the stage or the benches if there are any. The second value points along the couple.
    /// It is worked out anew when asked, so nothing has to be kept; people in the way do not change it.
    pub fn altar(&self, d: &Defs, lot: u32) -> Option<(V2, V2)> {
        let (l, c) = (self.lot(lot)?, self.cache(lot)?);
        let org = l.origin();
        // Things on this floor: where, how much they draw the couple, how near is too near.
        let mic = d.tag("microphone");
        let (toilet, bench) = (d.tag("toilet"), d.tag("bench"));
        let mut stage = vec![];
        let mut benches = vec![];
        let mut avoid = vec![];
        for id in c.objects.iter().map(|o| o.0) {
            let Some(o) = self.objects.get(id).filter(|o| o.level == 0) else { continue };
            let (def, at) = (d.obj(o.def), o.pos() - org);
            if def.has(mic) {
                stage.push(at);
            } else if def.has(bench) {
                benches.push((at, forward(o.yaw())));
            } else if def.has(toilet) {
                avoid.push((at, 6.0));
            } else if !def.slots.is_empty() {
                avoid.push((at, 1.8));
            }
        }
        avoid.extend(l.gates.iter().chain([&l.gate]).map(|g| (v2(g[0], g[1]), 3.0)));
        let ring: Vec<V2> = (0..24).map(|i| forward(i as f32 * PI / 4.0) * [1.0, 1.7, 2.4][i / 8]).collect();
        let step = if l.w > 30 { 1.0 } else { 0.5 };
        let mut best: Option<(f32, V2, V2)> = None;
        for iz in 0..(l.d as f32 / step) as usize {
            for ix in 0..(l.w as f32 / step) as usize {
                let p = v2((ix as f32 + 0.5) * step, (iz as f32 + 0.5) * step);
                let room = c.room_at(0, p);
                let ok = |q: V2| c.nav.free(0, q) && !c.nav.doorway(0, q) && c.room_at(0, q) == room && c.nav.cell(0, q).is_some_and(|i| c.nav.area[i] == c.main);
                if room == 0 || !ok(p) {
                    continue;
                }
                let mut score = ring.iter().filter(|r| ok(p + **r)).count() as f32;
                score -= avoid.iter().filter(|a| a.0.dist(p) < a.1).count() as f32 * 8.0;
                if self.outside(lot, room) {
                    score += 2.0;
                }
                if stage.iter().any(|s| (1.2..2.6).contains(&s.dist(p))) {
                    score += 10.0;
                }
                // Benches that look this way; the couple stands across their view.
                let mut view = V2::default();
                for (at, face) in &benches {
                    let to = p - *at;
                    if (1.8..NEAR).contains(&to.len()) && to.norm().dot(*face) > 0.6 {
                        score += 2.0;
                        view = view + *face;
                    }
                }
                let along = if view.len() > 0.1 { view.norm() } else { v2(0.0, 1.0) };
                let axis = v2(along.z, -along.x);
                if ok(p + axis * HALF) && ok(p - axis * HALF) && best.is_none_or(|b| score > b.0 + 0.01) {
                    best = Some((score, p, axis));
                }
            }
        }
        best.map(|b| (b.1 + org, b.2))
    }

    /// Nobody works on the day they marry or see friends marry, if the two would get in each other's way.
    pub fn wedding_leave(&self, d: &Defs, pid: u32) -> bool {
        let Some(j) = &self.p(pid).job else { return false };
        let hours = self.hours_of(d, j).0;
        self.parties.iter().filter(|p| p.kind == "wedding" && p.state < 2 && (p.host == pid || p.guests.contains(&pid))).any(|p| {
            let midnight = day(self.tick) * TICKS_PER_DAY;
            let end = if hours[1] < hours[0] { hours[1] + 24.0 } else { hours[1] };
            let at = |h: f32| midnight + (h * TICKS_PER_HOUR as f32) as u32;
            at(hours[0]) < p.end && at(end) + 900 > p.start
        })
    }

    /// Step "up_front": both walk to their places and wait for each other. Phases: 0 rise, 1 walk, 2 wait.
    pub fn up_front(&mut self, d: &Defs, pid: u32, phase: u8) -> Flow {
        let t = self.tick;
        let a = self.p(pid).action.as_ref().unwrap();
        let (Target::Person(q), since) = (a.order.target, a.started) else { return Flow::Next };
        // Without guests and a plan nobody walks up anywhere: they go to each other.
        let Some(host) = self.parties.get(self.p(pid).party).filter(|p| p.kind == "wedding").map(|p| p.host == pid) else { return Flow::Next };
        let lot = self.p(pid).lot;
        match phase {
            0 => {
                if let Some(end) = self.rise(d, pid) {
                    self.set_phase(pid, 1);
                    return Flow::Wait(end);
                }
                self.up_front(d, pid, 1)
            }
            1 => {
                let Some((mid, axis)) = self.altar(d, lot) else { return Flow::Next };
                let mine = mid + axis * if host { HALF } else { -HALF };
                let dest = if self.standable(lot, 0, mine, pid) { Some(Dest { lot, l: 0, near: mine, end: mine }) } else { self.stand_by(pid, lot, 0, mine, 0.6) };
                match dest {
                    Some(x) if self.walk_to(d, pid, x) => {
                        self.release_slot(pid);
                        self.set_phase(pid, 2);
                        Flow::Walk
                    }
                    _ => Flow::Fail("there is no way".into()),
                }
            }
            _ => {
                let o = self.p(q);
                let there = o.present() && o.lot == lot && o.l == 0 && o.walk.is_none() && o.posture == Posture::Stand && o.pos().dist(self.p(pid).pos()) < 1.6;
                if o.lot == lot {
                    self.pm(pid).yaw = yaw_of(self.p(q).pos() - self.p(pid).pos());
                }
                if there {
                    Flow::Next
                } else if t > since + 450 {
                    Flow::Fail("they are not coming".into())
                } else {
                    Flow::Wait(t + 5)
                }
            }
        }
    }

    /// Step "take_seats": the guests find a bench that looks at the couple, or stand round. Waits until they have.
    pub fn take_seats(&mut self, d: &Defs, pid: u32, phase: u8) -> Flow {
        let t = self.tick;
        let (Some(sit), Some(stand)) = (d.act_named("watch_vows"), d.act_named("stand_by_vows")) else { return Flow::Next };
        let guests = self.wedding_guests(d, pid);
        if phase > 0 {
            let coming = guests.iter().any(|q| {
                let g = self.p(*q);
                g.walk.is_some() && (g.acting() == Some(sit) || g.acting() == Some(stand)) || g.queue.iter().any(|o| o.act == sit || o.act == stand)
            });
            // Ten minutes at most; somebody is always late.
            if !coming || phase >= 20 {
                return Flow::Next;
            }
            self.set_phase(pid, phase + 1);
            return Flow::Wait(t + 5);
        }
        let me = self.p(pid).pos();
        let lot = self.p(pid).lot;
        let mut seats: Vec<(f32, u32)> = vec![];
        for id in self.cache(lot).map(|c| c.tagged(d.tag("bench")).to_vec()).unwrap_or_default() {
            let Some(o) = self.objects.get(id).filter(|o| o.level == 0) else { continue };
            let to = me - o.pos();
            if (1.8..NEAR).contains(&to.len()) && to.norm().dot(forward(o.yaw())) > 0.5 {
                // Whoever sits there and belongs to the party gets up and sits down again.
                let free = o.used.iter().filter(|u| **u == 0 || guests.contains(u)).count();
                seats.extend((0..free).map(|_| (to.len(), id)));
            }
        }
        seats.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let mut seats = seats.into_iter();
        self.say(d, pid, 0, "gather", "together");
        for q in guests {
            let (act, target) = match seats.next() {
                Some((_, id)) => (sit, Target::Object(id)),
                None => (stand, Target::Person(pid)),
            };
            self.order_now(d, q, act, target, Source::Duty);
        }
        self.set_phase(pid, 1);
        Flow::Wait(t + 30)
    }

    /// Those at the wedding who are free to watch, the closest family of the host first.
    fn wedding_guests(&self, d: &Defs, pid: u32) -> Vec<u32> {
        let (party, lot, home) = (self.p(pid).party, self.p(pid).lot, self.p(pid).home);
        let mut l: Vec<u32> = self
            .others_here(pid)
            .into_iter()
            .filter(|q| {
                let o = self.p(*q);
                let free = !o.asleep && !o.stage.small() && o.lot == lot && o.pair == 0 && o.dying == 0 && self.autonomy_of(*q) > 0 && !matches!(o.mode(), Source::Player | Source::Mind);
                let busy = o.action.as_ref().is_some_and(|a| d.act(a.order.act).private) || o.guest.as_ref().is_some_and(|g| g.state != 2);
                *q != self.p(pid).partner && free && !busy && (party != 0 && o.party == party || o.home == home)
            })
            .collect();
        l.sort_by_key(|q| (self.p(*q).home != home, *q));
        l
    }

    /// Send both to their places. True when there is nothing to do (any more).
    pub fn party_vows(&mut self, d: &Defs, p: &Party) -> bool {
        let (a, b) = (p.host, self.p(p.host).partner);
        if b == 0 || self.rel(a, b).is_none_or(|r| r.bond != Bond::Engaged) {
            return true;
        }
        let ready = |q: u32| {
            let x = self.p(q);
            x.present() && x.lot == p.lot && !x.asleep && x.pair == 0 && x.guest.as_ref().is_none_or(|g| g.state == 2)
        };
        let (Some(vow), Some(wait)) = (d.act_named("take_vows"), d.act_named("await_vows")) else { return true };
        if !ready(a) || !ready(b) {
            return false;
        }
        for (q, act, other) in [(a, vow, b), (b, wait, a)] {
            if self.p(q).acting() != Some(act) && !self.p(q).queue.iter().any(|o| o.act == act) {
                self.order_now(d, q, act, Target::Person(other), Source::Duty);
            }
        }
        false
    }

    /// Best clothes for everybody who sets off to a wedding.
    pub fn dress_up(&mut self, pid: u32) {
        let p = self.pm(pid);
        if p.outfit == "everyday" && p.regular.is_none() {
            p.outfit = "formal".into();
        }
    }
    /// Out of them again, once at home.
    pub fn undress(&mut self, pid: u32) {
        let home = self.home_lot(pid);
        let p = self.pm(pid);
        if p.outfit == "formal" && p.lot == home && p.action.as_ref().is_none_or(|a| a.outfit.is_none()) {
            p.outfit = "everyday".into();
        }
    }
}
