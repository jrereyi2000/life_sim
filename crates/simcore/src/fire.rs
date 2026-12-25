//! Fires: rare, slow, loud, and never the end of a household.
use crate::defs::*;

use crate::person::*;
use crate::state::*;
use serde_json::json;

/// Most things that burn at once on one lot.
const MOST: usize = 4;
/// Ticks until the fire crew has it out.
const CREW: u32 = 300;

impl World {
    pub fn ignite(&mut self, d: &Defs, obj: u32) -> bool {
        let Some(o) = self.objects.get_mut(obj) else { return false };
        if o.fire > 0.0 {
            return false;
        }
        o.fire = 6.0;
        let lot = o.lot;
        let def = o.def;
        self.touched.insert(obj);
        self.event(json!({"t": self.tick, "k": "fire", "object": obj, "lot": lot}));
        let first = self.objects.iter().filter(|o| o.lot == lot && o.fire > 0.0).count() == 1;
        self.set_state(obj, "burning_since", self.tick as f32);
        if first {
            self.count.add("fires");
            let home = self.home_on(lot).map(|h| h.id).unwrap_or(0);
            let place = self.lot(lot).map(|l| l.name.clone()).unwrap_or_default();
            let text = format!("Fire at {place}! It started with the {}.", self.plain_name(d, def));
            self.notice_home("fire", 0, home, text.clone());
            self.news("fire", 0, home, text);
        }
        true
    }

    /// What everybody calls a thing, whatever the maker printed on it.
    pub fn plain_name(&self, d: &Defs, def: crate::keys::ObjKey) -> String {
        let o = d.obj(def);
        ["stove", "grill", "fireplace"].iter().find(|t| o.has(d.tag(t))).map(|t| t.to_string()).unwrap_or(format!("\u{201c}{}\u{201d}", o.name))
    }

    /// Something burnt on the stove: once in a while that is not the end of it.
    pub fn maybe_fire(&mut self, d: &Defs, pid: u32, stove: u32) {
        if !self.settings.fires {
            return;
        }
        let lv = self.p(pid).skill(d.skill("cooking")) as f32;
        if self.objects.get(stove).is_some_and(|o| !self.upgrades(d, o).any(|u| u.fire) && d.obj(o.def).has(d.tag("fire_risk"))) && self.rng.chance((0.11 - 0.012 * lv).max(0.01)) {
            self.ignite(d, stove);
        }
    }

    /// Once a minute while anything burns.
    pub fn fire_minute(&mut self, d: &Defs) {
        let burning: Vec<u32> = self.objects.iter().filter(|o| o.fire > 0.0).map(|o| o.id).collect();
        if burning.is_empty() {
            return;
        }
        let t = self.tick;
        let mut lots: Vec<u32> = vec![];
        for id in burning {
            let o = self.objects.get_mut(id).unwrap();
            o.fire = (o.fire + 2.6).min(100.0);
            o.dirt = (o.dirt + 4.0).min(100.0);
            let (lot, level, fire, at, age) = (o.lot, o.level, o.fire, o.pos(), t as f32 - o.get("burning_since"));
            self.touched.insert(id);
            if !lots.contains(&lot) {
                lots.push(lot);
            }
            // Whoever sits on it gets up.
            for q in self.objects.get(id).unwrap().used.clone() {
                if q != 0 && self.p(q).lot == lot && self.p(q).slot.map(|s| s.0) == Some(id) && !self.p(q).action.as_ref().is_some_and(|a| d.act(a.order.act).id == "extinguish") {
                    self.interrupt(d, q);
                }
            }
            if fire > 45.0 && self.rng.chance(0.07) && self.objects.iter().filter(|o| o.lot == lot && o.fire > 0.0).count() < MOST {
                let near = self
                    .objects
                    .iter()
                    .filter(|o| o.lot == lot && o.level == level && o.fire == 0.0 && o.id != id && d.obj(o.def).size[1] > 0.3 && !d.obj(o.def).has(d.k.tag_plumbing) && o.dist_to(d, at) < 1.3)
                    .map(|o| o.id)
                    .next();
                if let Some(n) = near {
                    self.ignite(d, n);
                }
            }
            if age > CREW as f32 {
                self.douse(d, id, 0);
            }
        }
        for lot in lots {
            if (t / 10) % 3 == 0 {
                self.alarm(d, lot);
            }
        }
    }

    /// Everybody on the lot notices. One goes for the extinguisher, the rest go outside or wave their arms.
    fn alarm(&mut self, d: &Defs, lot: u32) {
        self.event(json!({"t": self.tick, "k": "alarm", "lot": lot}));
        let fires: Vec<u32> = self.objects.iter().filter(|o| o.lot == lot && o.fire > 0.0).map(|o| o.id).collect();
        let (Some(put), Some(panic)) = (d.act_named("extinguish"), d.act_named("panic")) else { return };
        for f in fires {
            let taken = |o: &Order| o.act == put && o.target == Target::Object(f);
            if self.people.iter().any(|q| q.action.as_ref().is_some_and(|a| taken(&a.order)) || q.queue.iter().any(taken)) {
                continue;
            }
            let at = self.objects.get(f).unwrap().pos();
            let mut best: Option<(f32, u32)> = None;
            for s in self.spots.iter().filter(|s| s.here && s.lot == lot) {
                let p = self.p(s.id);
                if p.stage < Stage::Teen || p.pair != 0 || p.dying != 0 || p.shift.is_some() || self.autonomy_of(s.id) == 0 || p.acting() == Some(put) {
                    continue;
                }
                let brave = if p.has(d.trait_("bold")) { -6.0 } else if p.has(d.trait_("anxious")) || p.has(d.trait_("shy")) { 8.0 } else { 0.0 };
                let far = s.p.dist(at) + brave;
                if best.is_none_or(|b| far < b.0) {
                    best = Some((far, s.id));
                }
            }
            if let Some((_, q)) = best {
                self.order_now(d, q, put, Target::Object(f), Source::Duty);
            }
        }
        for q in self.spots.iter().filter(|s| s.here && s.lot == lot).map(|s| s.id).collect::<Vec<_>>() {
            let p = self.p(q);
            let act = p.acting();
            if p.stage == Stage::Baby || act == Some(put) || act == Some(panic) || p.queue.iter().any(|o| o.act == put || o.act == panic) || p.pair != 0 || p.walk.is_some() || p.dying != 0 || p.shift.is_some() {
                continue;
            }
            if self.autonomy_of(q) == 0 && !p.asleep {
                continue;
            }
            self.buff(d, q, d.buff("fire_fright"), 0, "");
            self.order_now(d, q, panic, Target::None, Source::Duty);
        }
    }

    /// Out. What burnt long enough does not work any more, but it is still there.
    pub fn douse(&mut self, d: &Defs, obj: u32, by: u32) {
        let Some(o) = self.objects.get_mut(obj) else { return };
        if o.fire <= 0.0 {
            return;
        }
        let (lot, fire) = (o.lot, o.fire);
        o.fire = 0.0;
        o.dirt = (o.dirt + 40.0).min(100.0);
        o.state.remove("burning_since");
        if fire > 40.0 {
            o.broken = true;
        }
        self.touched.insert(obj);
        self.event(json!({"t": self.tick, "k": "fire_out", "object": obj, "lot": lot, "by": by}));
        if by == 0 {
            self.count.add("fire_crew");
            let home = self.home_on(lot).map(|h| h.id).unwrap_or(0);
            if !self.objects.iter().any(|o| o.lot == lot && o.fire > 0.0) {
                self.notice_home("fire", 0, home, "The fire crew has put it out. They also ate the biscuits.".into());
            }
        } else {
            self.count.add("fires_put_out");
            self.buff(d, by, d.buff("hero"), 0, "");
        }
    }
}
