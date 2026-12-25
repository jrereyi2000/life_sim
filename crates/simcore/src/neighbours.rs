//! The town going on without the player: newcomers, the paper, and the furniture people buy for themselves.
use crate::clock::*;
use crate::defs::*;
use crate::keys::*;
use crate::place::ItemLoc;
use crate::math::*;
use crate::state::*;
use serde_json::{json, Value};

impl World {
    /// A line in the town paper.
    pub fn news(&mut self, kind: &str, who: u32, home: u32, text: String) {
        self.event(json!({"t": self.tick, "k": "news", "kind": kind, "who": who, "home": home, "text": text}));
        self.paper.push(Notice { t: self.tick, kind: kind.into(), text, who, home });
        if self.paper.len() > 200 {
            self.paper.remove(0);
        }
    }

    /// Ten o'clock: a van in front of an empty house.
    pub fn newcomers(&mut self, d: &Defs) {
        if !self.settings.neighbours || self.lots.len() < 4 || day(self.tick) < 2 {
            return;
        }
        let n = self.population();
        let empty = self.vacant_lots();
        if empty.is_empty() && n < 28 && self.rng.chance(0.5) {
            self.lodger(d);
        }
        if empty.is_empty() || n >= 32 {
            return;
        }
        let p = if n < 22 { 1.0 } else if n < 27 { 0.6 } else { 0.22 };
        if !self.rng.chance(p) {
            return;
        }
        let lot = *self.rng.pick(&empty).unwrap();
        let funds = self.rng.range(1_800.0, 9_000.0) as i32;
        let home = self.random_household(d, lot, funds);
        self.rev += 1;
        self.count.add("newcomers");
        let h = self.homes.get(home).unwrap();
        let (name, members, place) = (h.name.clone(), h.members.clone(), self.lot(lot).map(|l| l.name.clone()).unwrap_or_default());
        self.event(json!({"t": self.tick, "k": "moved_in", "home": home, "lot": lot}));
        let who = members.first().copied().unwrap_or(0);
        for m in &members {
            self.write_diary(*m, 4, format!("First day at {place}. The kettle is in one of forty boxes."));
        }
        let count = match members.len() {
            1 => "one person and too many boxes".to_string(),
            n => format!("{n} people and one van"),
        };
        self.news("moved", who, home, format!("New in town: the {name} household at {place}, {count}."));
        self.furnish(d, home);
    }

    /// No empty house, but a quiet one with a spare room: somebody young moves in.
    fn lodger(&mut self, d: &Defs) {
        let homes: Vec<u32> = self
            .homes
            .iter()
            .filter(|h| h.lot != 0 && !self.played(h.id) && h.members.len() <= 2 && h.funds > 600)
            .filter(|h| h.members.iter().all(|m| self.p(*m).stage.grown() && self.p(*m).dying == 0))
            .map(|h| h.id)
            .collect();
        let Some(home) = self.rng.pick(&homes).copied() else { return };
        let last = self.rng.pick(&d.people_names.last).cloned().unwrap_or("Moss".into());
        let p = self.random_person(d, Stage::YoungAdult, &last);
        let id = self.settle_in(d, p, home);
        let host = self.homes.get(home).unwrap().members[0];
        self.rel_mut(host, id).friend = 15.0;
        self.rev += 1;
        self.count.add("lodgers");
        let lot = self.home_lot(id);
        let (name, first) = (self.homes.get(home).unwrap().name.clone(), self.p(id).first.clone());
        self.event(json!({"t": self.tick, "k": "moved_in", "home": home, "lot": lot, "who": id}));
        self.write_diary(id, 4, "I have rented a room. It came with a chair and an opinion about the bathroom.".into());
        self.news("moved", id, home, format!("{first} {last} has taken the spare room at the {name} place."));
        self.furnish(d, home);
    }

    /// What a household is short of, most urgent first: (tag, how many are missing, thing to buy).
    fn shortages(&self, d: &Defs, home: u32) -> Vec<(&'static str, ObjKey)> {
        let h = self.homes.get(home).unwrap();
        let Some(c) = self.cache(h.lot) else { return vec![] };
        let rich = h.funds > 6_000;
        let find = |id: &str| ObjKey::find(&d.names, id).unwrap_or_default();
        let working = |tag: &str| c.tagged(d.tag(tag)).iter().filter(|o| self.objects.get(**o).is_some_and(|o| !o.broken || o.wear < 9_000.0)).count();
        let mut out = vec![];
        let (mut sleepers, mut babies) = (0usize, 0usize);
        for m in &h.members {
            let p = self.p(*m);
            if p.stage == Stage::Baby {
                babies += 1;
            } else if !(p.partner != 0 && p.partner > p.id && h.members.contains(&p.partner)) {
                sleepers += 1;
            }
        }
        let kids = h.members.iter().filter(|m| matches!(self.p(**m).stage, Stage::Toddler | Stage::Child)).count();
        let small = c.tagged(d.tag("sleepable")).iter().filter(|o| self.objects.get(**o).is_some_and(|o| d.obj(o.def).has(d.k.tag_child_only))).count();
        let big = working("sleepable") - small;
        if big + small.min(kids) < sleepers {
            out.push(("sleepable", if kids > small && big + small >= sleepers - kids { find("bed_child") } else { find("bed_single") }));
        }
        if working("crib") < babies {
            out.push(("crib", find("crib")));
        }
        for (tag, cheap, dear) in [("toilet", "toilet_basic", "toilet_deluxe"), ("fridge", "fridge_basic", "fridge_family"), ("stove", "stove_basic", "stove_chef"), ("shower", "shower_basic", "shower_rain")] {
            if working(tag) == 0 && !(tag == "shower" && working("bathtub") > 0) {
                out.push((tag, find(if rich { dear } else { cheap })));
            }
        }
        // Then, with money to spare, the tools for what they live for.
        if out.is_empty() && h.funds > 2_000 {
            for m in &h.members {
                if self.step_of(d, *m).is_none() {
                    continue;
                }
                for t in &d.ambitions[self.p(*m).lives.last().unwrap().def.i()].tools {
                    let o = d.obj(*t);
                    if h.funds > o.price * 3 && c.tagged(o.tags[0]).is_empty() {
                        out.push(("tool", *t));
                    }
                }
            }
        }
        out
    }

    /// Buy what is missing, one thing a day, and swap what stayed broken for new.
    pub fn furnish(&mut self, d: &Defs, home: u32) {
        let Some(h) = self.homes.get(home) else { return };
        let lot = h.lot;
        if lot == 0 {
            return;
        }
        // Broken for good: a new one in the same place.
        let worn: Vec<(u32, ObjKey)> = self.objects.iter().filter(|o| o.lot == lot && o.broken && o.used.iter().all(|u| *u == 0)).map(|o| (o.id, o.def)).collect();
        for (o, def) in worn {
            let price = d.obj(def).price;
            let days = self.objects.get(o).map(|x| x.get("broken_days")).unwrap_or(0.0) + 1.0;
            self.set_state(o, "broken_days", days);
            if days >= 2.0 && self.homes.get(home).unwrap().funds > price + 150 && self.money(home, -price, &d.obj(def).name.to_lowercase()) {
                let x = self.objects.get_mut(o).unwrap();
                (x.broken, x.wear, x.dirt, x.fire) = (false, 0.0, 0.0, 0.0);
                x.state.remove("broken_days");
                self.touched.insert(o);
                self.count.add("replaced");
                self.event(json!({"t": self.tick, "k": "fixed", "who": 0, "object": o}));
            }
        }
        self.fill_shortages(d, home);
    }

    fn fill_shortages(&mut self, d: &Defs, home: u32) {
        let lot = self.homes.get(home).map(|h| h.lot).unwrap_or(0);
        if lot == 0 {
            return;
        }
        let t = self.tick;
        self.homes.get_mut(home).unwrap().no_room.retain(|x| x.1 > t);
        let full: Vec<ObjKey> = self.homes.get(home).unwrap().no_room.iter().map(|x| x.0).collect();
        for (_, def) in self.shortages(d, home).into_iter().filter(|x| !x.1.is_none() && !full.contains(&x.1)).take(1) {
            let price = d.obj(def).price;
            if self.homes.get(home).unwrap().funds < price + 60 {
                continue;
            }
            if self.put_somewhere(d, lot, def).is_some() {
                self.money(home, -price, &d.obj(def).name.to_lowercase());
                self.count.add("furniture");
            } else {
                self.count.add("no_room");
                // Tried again every few days at once for beds, much later for a piano.
                let wait = if d.obj(def).has(d.tag("sleepable")) || d.obj(def).has(d.tag("crib")) { 600 } else { 6 * TICKS_PER_DAY };
                self.homes.get_mut(home).unwrap().no_room.push((def, t + wait));
            }
        }
    }

    /// Find a sensible free place for a thing: against a wall, in a room of its kind, blocking nothing.
    pub fn put_somewhere(&mut self, d: &Defs, lot: u32, def: ObjKey) -> Option<u32> {
        let l = self.lot(lot)?;
        let (w, dd, levels, org) = (l.w as i32, l.d as i32, l.levels, l.origin());
        let half = d.obj(def).half();
        let garden = d.obj(def).has(d.tag("outdoor"));
        let kin: Vec<Tag> = d.obj(def).tags.iter().copied().filter(|t| *t != d.k.tag_child_only).collect();
        let c = self.cache(lot)?;
        // Rooms that already hold something alike come first; for a crib, any bedroom.
        let mut like: Vec<u16> = vec![];
        for (o, room) in &c.objects {
            let od = d.obj(self.objects.get(*o).unwrap().def);
            if kin.iter().any(|t| od.has(*t)) || (d.obj(def).has(d.tag("crib")) && od.has(d.tag("sleepable"))) {
                like.push(*room);
            }
        }
        let before = self.useful_slots(d, lot);
        let mut spots: Vec<(f32, u8, V2, u8)> = vec![];
        for lv in 0..levels {
            for i in 0..w * 2 {
                for j in 0..dd * 2 {
                    let q = v2(i as f32 * 0.5 + 0.25, j as f32 * 0.5 + 0.25);
                    let room = self.room_of(lot, lv, org + q);
                    if room == 0 || self.outside(lot, room) != garden || !self.cache(lot).unwrap().nav.free(lv, q) {
                        continue;
                    }
                    let base = if like.contains(&room) { 0.0 } else { 10.0 };
                    for k in 0..4u8 {
                        // Backs belong to walls.
                        let back = rotate(k * 2, v2(0.0, -half.z - 0.45));
                        let wall = self.cache(lot).unwrap().nav.crosses_wall(lv, q, q + back);
                        spots.push((base + if wall { 0.0 } else { 4.0 } + self.rng.f(), lv, q, k * 2));
                    }
                }
            }
        }
        spots.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut tries = 0;
        for (_, lv, q, rot) in spots {
            let at = org + q;
            // Nudge towards the wall behind.
            let mut ok = None;
            for step in [0.35f32, 0.25, 0.12, 0.0] {
                let p = at + rotate(rot, v2(0.0, -step));
                if self.fit(d, lot, def, lv, p.x, p.z, rot, 0).is_ok() {
                    ok = Some(p);
                    break;
                }
            }
            let Some(p) = ok else { continue };
            tries += 1;
            if tries > 6 {
                return None;
            }
            let Ok((_, ids)) = self.place(d, lot, def, lv, p.x, p.z, rot, "") else { continue };
            self.rebuild_lot(d, lot);
            let after = self.useful_slots(d, lot);
            let own = self.objects.get(ids[0]).map(|o| (0..o.used.len()).filter(|s| self.slot_ok(d, lot, o.id, *s as u8)).count()).unwrap_or(0);
            let need = d.obj(def).slots.len().min(1);
            if after >= before + own && own >= need {
                self.rev += 1;
                return Some(ids[0]);
            }
            self.objects.remove(ids[0]);
            self.rebuild_lot(d, lot);
        }
        None
    }

    fn slot_ok(&self, d: &Defs, lot: u32, obj: u32, slot: u8) -> bool {
        let main = self.cache(lot).map(|c| c.main).unwrap_or(0);
        self.reachable(d, main, obj, slot)
    }
    /// How many slots on a lot can be got to from the gate.
    fn useful_slots(&self, d: &Defs, lot: u32) -> usize {
        self.objects.iter().filter(|o| o.lot == lot).map(|o| (0..o.used.len()).filter(|s| self.slot_ok(d, lot, o.id, *s as u8)).count()).sum()
    }

    /// Once a minute early in the morning: one household after the other looks at what it lacks.
    pub fn shop_minute(&mut self, d: &Defs) {
        let k = (minute(self.tick) as usize).wrapping_sub(361);
        let l: Vec<u32> = self.homes.iter().filter(|h| h.lot != 0 && !h.members.is_empty()).map(|h| h.id).collect();
        if let Some(home) = l.get(k % l.len().max(1)).copied() {
            if self.played(home) || !self.settings.neighbours {
                return;
            }
            // Trying places is slow work, so a few at a time, several rounds each morning.
            if k < l.len() {
                self.furnish(d, home);
            } else {
                self.fill_shortages(d, home);
            }
        }
    }

    pub fn q_town(&self, d: &Defs) -> Value {
        let venues: Vec<Value> = self.lots.iter().filter(|l| l.kind != "home").map(|l| self.q_venue(d, l.id, false)).collect();
        json!({"name": self.name, "clock": hhmm(self.tick), "population": self.population(),
            "homes": self.homes.iter().filter(|h| h.lot != 0).count(), "empty_lots": self.vacant_lots(), "venues": venues})
    }
    pub fn q_news(&self, since: u32) -> Value {
        json!(self.paper.iter().filter(|n| n.t >= since).map(|n| json!({"t": n.t, "day": day(n.t), "kind": n.kind, "who": n.who, "home": n.home, "text": n.text})).collect::<Vec<_>>())
    }
}

impl World {
    /// Three in the morning: now and then a fox goes through somebody's bin and leaves the rest by the front door.
    pub fn fox(&mut self, d: &Defs) {
        for home in self.homes.iter().filter(|h| h.lot != 0 && !h.members.is_empty()).map(|h| h.id).collect::<Vec<_>>() {
            let h = self.homes.get(home).unwrap();
            let (lot, members) = (h.lot, h.members.clone());
            let Some(c) = self.cache(lot) else { continue };
            let (Some((step, _)), Some(_)) = (c.door, c.tagged(d.tag("trash")).first()) else { continue };
            // It comes for the smell.
            let smell = self.items.iter().filter(|i| i.lot == lot && d.item(i.def).mess >= 1.0).count();
            if !self.rng.chance(d.tune("fox", 0.02) * (1.0 + smell.min(6) as f32 * 0.3)) {
                continue;
            }
            let org = self.lot(lot).unwrap().origin();
            // Around the step; what would land behind a wall is tried again on another side.
            let mut i = 0;
            for turn in 0..9 {
                if i == 3 {
                    break;
                }
                let at = step + crate::math::forward(turn as f32 * 2.1 + self.rng.f()) * (0.8 + self.rng.f());
                let spot = self.cache(lot).and_then(|c| {
                    let p = c.nav.spot(c.nav.snap_in(0, at, 1.4, c.main)?).p;
                    c.rooms.get(c.room_at(0, p) as usize).is_none_or(|r| r.outside).then_some(p + org)
                });
                if let Some(q) = spot {
                    self.make_item(d, d.item_key(if i == 2 { "newspaper" } else { "food_rotten" }), ItemLoc::Floor { lot, level: 0, x: q.x, z: q.z }, lot, 0);
                    i += 1;
                }
            }
            self.count.add("fox");
            let grown: Vec<u32> = members.iter().copied().filter(|m| self.p(*m).lot == lot && self.p(*m).stage >= Stage::Child).collect();
            for m in &grown {
                self.buff(d, *m, d.buff("fox_bins"), 0, "");
            }
            if let Some(m) = self.rng.pick(&grown).copied() {
                self.note(d, m, 4, "fox", 0, "");
                self.notice("accident", m, "A fox has been at the bins. Breakfast is on the front step, and it is not yours.".into());
            }
        }
    }

    /// Days go wrong in small ways. Once an hour; the moodlets are those whose id starts with "mishap_".
    pub fn mishaps(&mut self, d: &Defs) {
        let list: Vec<BuffKey> = d.moodlets.iter().enumerate().filter(|(_, m)| m.id.starts_with("mishap_")).map(|(i, _)| BuffKey(i as u16)).collect();
        if list.is_empty() || !(7.0..21.0).contains(&self.hour()) {
            return;
        }
        for pid in self.people.iter().filter(|p| !p.dead && !p.asleep && p.stage >= Stage::Child && p.regular.is_none()).map(|p| p.id).collect::<Vec<_>>() {
            let p = self.p(pid);
            let mut rate = 0.012;
            for (t, k) in [("clumsy", 2.0), ("anxious", 1.6), ("gloomy", 1.6), ("forgetful", 1.5), ("cheerful", 0.5), ("easygoing", 0.6)] {
                if p.has(d.trait_(t)) {
                    rate *= k;
                }
            }
            if self.rng.chance(rate) {
                let k = *self.rng.pick(&list).unwrap();
                self.buff(d, pid, k, 0, "");
                self.count.add("mishaps");
            } else if self.rng.chance(0.0012) {
                self.buff(d, pid, d.buff("unwell"), 0, "");
            }
        }
    }
}
