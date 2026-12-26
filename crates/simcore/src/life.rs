//! The long arc: birthdays, couples having children, adoption, death, grief, who inherits, who lives where.
use crate::math::V2;
use crate::defs::*;
use crate::keys::*;
use crate::person::*;
use crate::place::Object;
use crate::state::*;
use serde_json::{json, Value};

impl World {
    fn age_rate(&self) -> f32 {
        let base = match self.settings.lifespan.as_str() {
            "short" => 2.0,
            "long" => 0.35,
            "off" => 0.0,
            _ => 1.0,
        };
        base * self.settings.ageing
    }

    /// Once a day: ageing, babies due, illness of old age.
    pub fn day_life(&mut self, d: &Defs) {
        let rate = self.age_rate();
        for pid in self.people.iter().filter(|p| !p.dead && p.regular.is_none()).map(|p| p.id).collect::<Vec<_>>() {
            let p = self.pm(pid);
            // Whoever waits for the candles does not race past them, however fast the years go.
            p.age += if p.cake { rate.min(1.0) } else { rate };
            if p.stage != Stage::Elder && !p.cake {
                p.age = p.age.min(d.stages[p.stage as usize].days + 1.0);
            }
            let (stage, age, span) = (p.stage, p.age, p.lifespan);
            if stage == Stage::Elder {
                if age >= span && rate > 0.0 && self.settings.death {
                    self.start_dying(d, pid, "old age");
                } else if age >= span - 1.0 && rate > 0.0 {
                    let s = format!("{} is feeling very old and rather peaceful.", self.p(pid).first);
                    self.notice("danger", pid, s);
                }
            } else if age >= d.stages[stage as usize].days && rate > 0.0 && !self.p(pid).cake {
                // The candles wait for the evening.
                self.pm(pid).cake = true;
                self.event(json!({"t": self.tick, "k": "birthday_due", "who": pid}));
            }
        }
    }

    /// Move on to the next stage of life.
    pub fn birthday(&mut self, d: &Defs, pid: u32) {
        let Some(next) = self.p(pid).stage.next() else { return };
        let span = d.stages[Stage::Elder as usize].days + self.rng.range(-4.0, 8.0);
        let p = self.pm(pid);
        let was_baby = p.stage == Stage::Baby;
        let small = p.stage <= Stage::Toddler;
        p.stage = next;
        p.cake = false;
        p.age = 0.0;
        p.lifespan = span;
        if was_baby {
            p.next = 0;
        }
        if small && (was_baby || self.p(pid).carrier != 0) && !self.p(pid).out {
            self.stand_small(d, pid);
        }
        // Growing up shapes character.
        let want = d.stages[next as usize].traits;
        while self.p(pid).traits.len() < want {
            let Some(t) = self.random_trait(d, &self.p(pid).traits.clone()) else { break };
            self.pm(pid).traits.push(t);
        }
        self.refresh_person(d, pid);
        self.enrol(d, pid);
        let name = d.stages[next as usize].name.to_lowercase();
        let name = if name.starts_with(['a', 'e']) { format!("an {name}") } else { format!("a {name}") };
        let first = self.p(pid).first.clone();
        self.notice("birthday", pid, format!("Happy birthday, {first}! Now {name}."));
        self.note(d, pid, 4, "birthday", 0, &name);
        self.buff(d, pid, d.buff("birthday"), 0, "");
        self.event(json!({"t": self.tick, "k": "birthday", "who": pid, "stage": next.id()}));
        self.mark_id(pid);
    }

    pub fn random_trait(&mut self, d: &Defs, have: &[TraitKey]) -> Option<TraitKey> {
        for _ in 0..60 {
            let k = TraitKey(self.rng.below(d.traits.len()) as u16);
            if !have.contains(&k) && !have.iter().any(|h| d.traits[h.i()].excludes.contains(&k)) {
                return Some(k);
            }
        }
        None
    }

    /// Eight is the most, and a child on its way has its place already.
    pub fn full_house(&self, home: u32) -> bool {
        self.crowd(home) >= 8
    }
    pub fn crowd(&self, home: u32) -> usize {
        self.homes.get(home).map_or(0, |h| h.members.len() + h.members.iter().filter(|m| self.p(**m).due != 0).count())
    }

    /// Two grown-ups decide to have a child: a pregnancy if that is possible for them, else adoption.
    pub fn try_for_baby(&mut self, d: &Defs, a: u32, b: u32) {
        if !self.both_grown(a, b) || self.kinship(a, b).is_some() {
            return;
        }
        let home = self.p(a).home;
        if self.p(b).home != home || self.homes.get(home).is_none() || self.full_house(home) {
            return;
        }
        if self.p(a).due != 0 || self.p(b).due != 0 {
            return;
        }
        // The town keeps to a size; the player's own household may grow as it likes.
        if self.population() >= 36 && !self.played(home) && self.lots.len() > 3 || !self.lives_on(home) {
            return;
        }
        let (pa, pb) = (self.p(a).pronoun.clone(), self.p(b).pronoun.clone());
        let carrier = match (pa.as_str(), pb.as_str()) {
            ("she", "he") => a,
            ("he", "she") => b,
            _ => 0,
        };
        let days = d.tune("pregnancy_days", 3.0);
        let who = if carrier != 0 { carrier } else { a };
        if self.p(who).stage == Stage::Elder && carrier != 0 {
            return;
        }
        let other = if who == a { b } else { a };
        let due = self.tick + (days * 14_400.0) as u32;
        let p = self.pm(who);
        p.due = due;
        p.other_parent = other;
        let (n, m) = (self.p(who).first.clone(), self.p(other).first.clone());
        let text = if carrier != 0 {
            format!("{n} and {m} are expecting a baby!")
        } else {
            format!("{n} and {m} have been approved to adopt!")
        };
        self.notice("baby", who, text);
        for x in [who, other] {
            self.buff(d, x, d.buff("expecting"), if x == who { other } else { who }, "");
            self.note(d, x, 5, "expecting", 0, "");
        }
    }

    /// Called every minute for people with a due date.
    pub fn check_due(&mut self, d: &Defs, pid: u32) {
        let p = self.p(pid);
        if p.due == 0 || self.tick < p.due || p.out || p.asleep {
            return;
        }
        let other = p.other_parent;
        let q = self.pm(pid);
        q.due = 0;
        q.other_parent = 0;
        let adopted = q.adopting.is_some();
        let id = match q.adopting.take() {
            Some(st) => self.welcome_child(d, pid, other, st),
            None => self.make_child(d, pid, other),
        };
        let (n, baby) = (self.p(pid).first.clone(), self.p(id).first.clone());
        self.count.births += 1;
        self.notice("baby", id, format!("{n}'s family has a new member: {baby}!"));
        for x in [pid, other] {
            if x != 0 && self.people.get(x).is_some_and(|p| !p.dead) {
                self.buff(d, x, d.buff(if adopted { "new_child" } else { "new_baby" }), id, "");
                self.note(d, x, 5, if adopted { "adopted" } else { "born" }, 0, &baby);
            }
        }
        self.event(json!({"t": self.tick, "k": "born", "who": id, "parents": [pid, other], "adopted": adopted}));
    }

    /// Somebody else's child until this morning.
    fn welcome_child(&mut self, d: &Defs, a: u32, b: u32, stage: Stage) -> u32 {
        let last = self.p(a).last.clone();
        let mut p = self.random_person(d, stage, &last);
        p.parents = [a, b].iter().copied().filter(|x| *x != 0).collect();
        let home = self.p(a).home;
        let id = self.settle_in(d, p, home);
        for x in [a, b] {
            if x != 0 {
                self.pm(x).children.push(id);
                self.rel_mut(x, id).friend = 25.0;
            }
        }
        self.rev += 1;
        id
    }

    /// A baby with a face from both parents.
    fn make_child(&mut self, d: &Defs, a: u32, b: u32) -> u32 {
        let pro = if self.rng.chance(0.5) { "she" } else { "he" };
        let list = if pro == "she" { &d.people_names.she } else { &d.people_names.he };
        let first = self.fresh_name(list, "Sam");
        let la = self.p(a).appearance.clone();
        let lb = self.people.get(b).map(|p| p.appearance.clone()).unwrap_or(Value::Null);
        let looks = self.blend(&la, &lb);
        let id = self.new_id();
        let pa = self.p(a);
        let (lot, l, at, home, last) = (pa.lot, pa.l, pa.pos(), pa.home, pa.last.clone());
        let mut p = Person {
            id,
            first,
            last,
            pronoun: pro.into(),
            home,
            stage: Stage::Baby,
            appearance: looks,
            outfit: "everyday".into(),
            lot,
            l,
            x: at.x,
            z: at.z,
            needs: [70.0, 80.0, 90.0, 90.0, 80.0, 80.0],
            autonomy: 255,
            mood: d.k.fine,
            parents: [a, b].iter().copied().filter(|x| *x != 0).collect(),
            carrier: a,
            next: self.tick + 10,
            ..Default::default()
        };
        // One trait echoes a parent; the rest is theirs to find.
        let from = if b != 0 && self.rng.chance(0.5) { b } else { a };
        if let Some(t) = self.p(from).traits.clone().first() {
            if !d.traits[t.i()].excludes.is_empty() || self.rng.chance(0.7) {
                p.traits.push(*t);
            }
        }
        p.likes = vec![if self.rng.chance(0.88) == (pro == "she") { "he".into() } else { "she".into() }];
        self.add_person(d, p);
        for x in [a, b] {
            if let Some(q) = self.people.get_mut(x) {
                q.children.push(id);
            }
            if x != 0 {
                let r = self.rel_mut(x, id);
                r.friend = 45.0;
            }
        }
        let h = self.homes.get_mut(home);
        if let Some(h) = h {
            h.members.push(id);
        }
        // The first arms are the parent's; a crib comes next.
        if !self.p(a).present() || self.p(a).lot == 0 || self.p(a).pair != 0 {
            self.lay_baby(d, a);
        }
        id
    }

    /// Mix two opaque appearance blocks: numbers between the parents, everything else from one of them.
    fn blend(&mut self, a: &Value, b: &Value) -> Value {
        match (a, b) {
            (Value::Object(x), Value::Object(y)) => {
                let mut out = serde_json::Map::new();
                for (k, v) in x {
                    let w = y.get(k).unwrap_or(v);
                    out.insert(k.clone(), self.blend(v, w));
                }
                Value::Object(out)
            }
            (Value::Number(x), Value::Number(y)) => {
                let (x, y) = (x.as_f64().unwrap_or(0.0) as f32, y.as_f64().unwrap_or(0.0) as f32);
                let t = self.rng.range(0.15, 0.85);
                let v = x + (y - x) * t + self.rng.range(-0.03, 0.03);
                json!((v * 1000.0).floor() / 1000.0)
            }
            (Value::Null, y) => y.clone(),
            (x, Value::Null) => x.clone(),
            (x, y) => {
                if self.rng.chance(0.5) {
                    x.clone()
                } else {
                    y.clone()
                }
            }
        }
    }

    /// Put a finished person record into the world.
    pub fn add_person(&mut self, d: &Defs, mut p: Person) {
        p.time_use = vec![0; d.activities.len()];
        p.skills.resize(d.skills.len(), 0.0);
        let id = p.id;
        self.people.insert(p);
        self.spots.clear();
        for i in 0..self.people.0.len() {
            self.spots.push(Whereabouts::default());
            self.mark(i);
        }
        self.refresh_person(d, id);
    }

    pub fn die(&mut self, d: &Defs, pid: u32, cause: &str) {
        let t = self.tick;
        if self.p(pid).dead {
            return;
        }
        self.end_action(d, pid, false);
        self.leave_conv(d, pid);
        self.release_slot(pid);
        self.lay_baby(d, pid);
        *self.count.deaths.entry(cause.to_string()).or_insert(0) += 1;
        let lot = self.home_lot(pid);
        let p = self.pm(pid);
        p.dead = true;
        p.died = t;
        p.cause = cause.into();
        p.queue.clear();
        p.walk = None;
        p.shift = None;
        p.out = false;
        p.buffs.clear();
        p.job = None;
        p.due = 0;
        p.dying = 0;
        p.party = 0;
        p.guest = None;
        let partner = std::mem::take(&mut p.partner);
        let name = p.name();
        let first = p.first.clone();
        self.mark_id(pid);
        self.event(json!({"t": t, "k": "died", "who": pid, "cause": cause}));
        self.notice("death", pid, format!("{name} has died of {cause}."));
        if partner != 0 {
            self.pm(partner).partner = 0;
        }
        // Grief, by closeness.
        let near: Vec<(u32, f32)> = self
            .rels
            .iter()
            .filter(|r| r.a == pid || r.b == pid)
            .map(|r| (if r.a == pid { r.b } else { r.a }, r.friend + r.romance.max(0.0)))
            .collect();
        for (q, love) in near {
            if self.people.get(q).is_none_or(|p| p.dead) {
                continue;
            }
            let kin = self.is_kin(q, pid) || q == partner;
            if kin || love > 45.0 {
                self.feel(d, q, pid, d.feeling("grieving"), "");
                self.note(d, q, 5, "gone", 0, &first);
            } else if love > 10.0 {
                self.buff(d, q, d.buff("sad_news"), pid, "");
            }
        }
        self.inherit(d, pid);
        self.bury(d, pid, lot);
        // The household carries on; children without a grown-up go to the closest one there is.
        let home = self.p(pid).home;
        if let Some(h) = self.homes.get_mut(home) {
            h.members.retain(|m| *m != pid);
            let left = h.members.clone();
            if !left.is_empty() && !left.iter().any(|m| self.p(*m).stage >= Stage::Teen) {
                for kid in left {
                    self.find_guardian(d, kid);
                }
            }
        }
        for o in self.objects.iter_mut() {
            o.owners.retain(|w| *w != pid);
        }
        if home != 0 && home == self.settings.active && self.homes.get(home).is_some_and(|h| h.members.is_empty()) {
            let name = self.homes.get(home).unwrap().name.clone();
            self.event(json!({"t": t, "k": "house_empty", "home": home, "name": name}));
            self.notice("death", pid, format!("Nobody is left of the {name} household. The town goes on; another household can be looked after."));
        }
    }

    pub fn bury(&mut self, d: &Defs, pid: u32, lot: u32) {
        let Some(k) = ObjKey::find(&d.names, "gravestone") else {
            return;
        };
        // The town's own ground, if it has one; else the garden, their own when it happened in the street.
        let plot = self.plot(d);
        let lot = if lot != 0 {
            lot
        } else {
            self.home_of(pid)
                .map(|h| h.lot)
                .filter(|l| *l != 0)
                .or(self.lots.iter().next().map(|l| l.id))
                .unwrap_or(0)
        };
        let lot = plot.map(|p| p.0).unwrap_or(lot);
        let (id, label) = (self.new_id(), self.p(pid).name());
        if let Some((_, at)) = plot {
            self.set_stone(d, id, k, lot, at, &label);
        } else {
            // In a garden, a stone keeps clear of doors and of the gate, and shuts nobody in or out.
            let door = d.tag("door");
            let Some(l) = self.lot(lot) else { return };
            let mut ways = vec![l.gate_world()];
            ways.extend(
                l.walls
                    .iter()
                    .filter(|w| w.open.as_ref().is_some_and(|o| d.obj(o.def).has(door)))
                    .map(|w| l.origin() + w.mid()),
            );
            let before = self.faults(d, lot);
            let mut done = false;
            for _ in 0..30 {
                let Some(at) = self
                    .random_spot(lot, Some(false))
                    .filter(|x| x.l == 0)
                    .map(|x| x.end)
                else {
                    continue;
                };
                let clear = |o: &Object| {
                    o.lot != lot
                        || o.level != 0
                        || o.dist_to(d, at) > 0.9
                        || d.obj(o.def).size[1] < 0.1
                };
                if ways.iter().any(|w| w.dist(at) < 2.0) || !self.objects.iter().all(clear) {
                    continue;
                }
                self.set_stone(d, id, k, lot, at, &label);
                done = self.faults(d, lot).iter().all(|f| before.contains(f));
                if done {
                    break;
                }
                self.objects.remove(id);
                self.rebuild_lot(d, lot);
            }
            if !done {
                return;
            }
        }
        self.set_state(id, "person", pid as f32);
        let noon = (self.tick / 14_400 + 1) * 14_400 + 11 * 600;
        self.rites.push((noon, id, pid));
        self.rev += 1;
    }

    fn set_stone(&mut self, d: &Defs, id: u32, def: ObjKey, lot: u32, at: V2, label: &str) {
        self.objects.insert(Object {
            id,
            def,
            lot,
            x: at.x,
            z: at.z,
            swatch: "stone".into(),
            used: vec![0; d.obj(def).slots.len()],
            label: label.into(),
            ..Default::default()
        });
        self.rebuild_lot(d, lot);
    }

    fn find_guardian(&mut self, d: &Defs, kid: u32) {
        let from = self.p(kid).home;
        let mut best: Option<(f32, u32)> = None;
        for q in self.people.iter() {
            if q.dead || !q.stage.grown() || q.home == from || q.home == 0 {
                continue;
            }
            if self.homes.get(q.home).is_none_or(|h| self.full_house(h.id) || h.lot == 0) {
                continue;
            }
            let s = self.friend(kid, q.id) + if self.is_kin(kid, q.id) { 200.0 } else { 0.0 };
            if best.is_none_or(|b| s > b.0) {
                best = Some((s, q.home));
            }
        }
        if let Some((_, h)) = best {
            self.move_person(d, kid, h);
            let s = format!("{} has gone to live with the {} household.", self.p(kid).first, self.homes.get(h).unwrap().name);
            self.notice("family", kid, s);
        }
    }

    /// Change household. The body walks over (or starts there, if away).
    pub fn move_person(&mut self, d: &Defs, pid: u32, home: u32) {
        let old = self.p(pid).home;
        if old == home || self.homes.get(home).is_none() {
            return;
        }
        if let Some(h) = self.homes.get_mut(old) {
            h.members.retain(|m| *m != pid);
        }
        self.homes.get_mut(home).unwrap().members.push(pid);
        self.pm(pid).home = home;
        for o in self.objects.iter_mut() {
            o.owners.retain(|w| *w != pid);
        }
        // Whoever moves out last brings the savings along.
        let last = self.homes.get(old).is_some_and(|h| h.members.is_empty());
        if last && self.settings.active == old {
            // The player stays with their people.
            self.settings.active = home;
            self.event(json!({"t": self.tick, "k": "active", "home": home}));
        }
        if last {
            let funds = self.homes.get(old).unwrap().funds;
            if funds > 0 {
                self.money(old, -funds, "taken along");
                self.money(home, funds, "savings brought along");
            }
        }
        if self.p(pid).stage == Stage::Baby {
            let lot = self.homes.get(home).unwrap().lot;
            if self.lot(lot).is_some() {
                self.bring_home(d, pid);
            }
        } else if self.p(pid).lot != self.home_lot(pid) && !self.p(pid).out {
            self.send_home(d, pid);
        }
        self.event(json!({"t": self.tick, "k": "moved", "who": pid, "home": home}));
    }

    /// A couple shares a roof: the smaller household joins the bigger one, bringing its children.
    pub fn move_together(&mut self, d: &Defs, a: u32, b: u32) {
        let (ha, hb) = (self.p(a).home, self.p(b).home);
        if ha == hb {
            return;
        }
        if self.guarded(a) || self.guarded(b) {
            self.ask_where(d, a, b);
            return;
        }
        let size = |w: &World, h: u32| w.homes.get(h).map(|h| h.members.len()).unwrap_or(0);
        let (stay, go) = if size(self, ha) >= size(self, hb) { (a, b) } else { (b, a) };
        let _ = self.join_home(d, go, stay);
    }

    /// `go` moves in with `stay`, bringing their own children.
    pub fn join_home(&mut self, d: &Defs, go: u32, stay: u32) -> Result<(), String> {
        let (to, from) = (self.p(stay).home, self.p(go).home);
        if to == from {
            return Err("They live together already".into());
        }
        let kids: Vec<u32> = self
            .homes
            .get(from)
            .map(|h| h.members.iter().copied().filter(|m| self.p(*m).parents.contains(&go) && !self.p(*m).stage.grown()).collect())
            .unwrap_or_default();
        if self.homes.get(to).is_none() || self.crowd(to) + 1 + kids.len() + (self.p(go).due != 0) as usize > 8 {
            return Err("The house is full: eight is the most".into());
        }
        self.move_person(d, go, to);
        for k in kids {
            self.move_person(d, k, to);
        }
        let (n, m) = (self.p(go).first.clone(), self.p(stay).first.clone());
        self.notice("family", go, format!("{n} has moved in with {m}."));
        Ok(())
    }
}
