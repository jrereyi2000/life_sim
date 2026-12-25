//! The once-a-minute update of a person: needs, moodlets, mood, practice, and noticing emergencies.
use crate::clock::*;
use crate::defs::*;
use crate::keys::*;
use crate::person::*;
use crate::state::World;
use serde_json::json;

impl World {
    /// Work out need decay from life stage and traits. After loading, birthdays and new traits.
    pub fn refresh_person(&mut self, d: &Defs, pid: u32) {
        let p = self.pm(pid);
        for n in NEEDS {
            let def = &d.needs[n.i()];
            let mut m = def.stages.get(p.stage.id()).copied().unwrap_or(1.0);
            for t in &p.traits {
                m *= d.traits[t.i()].decay.get(&n).copied().unwrap_or(1.0);
            }
            for k in p.perks.iter().filter(|k| !k.is_none()) {
                m *= d.perks[k.i()].decay.get(&n).copied().unwrap_or(1.0);
            }
            p.rate[0][n.i()] = def.per_hour / 60.0 * m;
            p.rate[1][n.i()] = def.asleep / 60.0 * m;
        }
        p.like = vec![1.0; d.activities.len()];
        for t in &p.traits {
            for (a, v) in &d.traits[t.i()].activities {
                p.like[a.i()] *= v;
            }
        }
    }

    pub fn add_need(&mut self, pid: u32, n: Need, v: f32) {
        let x = &mut self.pm(pid).needs[n.i()];
        *x = (*x + v).clamp(0.0, 100.0);
    }

    pub fn minute(&mut self, d: &Defs, i: usize) {
        let t = self.tick;
        let p = &mut self.people.0[i];
        let pid = p.id;
        if p.dead || p.out && p.regular.is_some() {
            return;
        }
        let activity = match &p.action {
            Some(a) => {
                if p.walk.is_some() && p.lot == 0 {
                    d.k.travel
                } else {
                    d.interactions[a.order.act.i()].activity
                }
            }
            None if p.conv != 0 => d.k.talk,
            None => d.k.idle_acts,
        };
        if let Some(u) = p.time_use.get_mut(activity.i()) {
            *u += 1;
        }
        if let Some(u) = &p.up {
            if !u.looped && t >= u.t0 + u.dur {
                p.up = None;
            }
        }
        let effort = d.activities[activity.i()].effort;
        let lot = p.lot;
        let public = lot != 0 && self.lots.get(lot).is_some_and(|l| l.kind != "home");
        let p = &mut self.people.0[i];
        let r = &p.rate[p.asleep as usize];
        for n in 0..6 {
            let k = if n == Need::Rest.i() || n == Need::Clean.i() { effort } else { 1.0 };
            p.needs[n] = (p.needs[n] - r[n] * k).max(0.0);
        }
        // Out among people the day is less dull, and work has its moments.
        if !p.out && !p.asleep && p.stage > Stage::Baby {
            let duty = p.job.as_ref().is_some_and(|j| j.until != 0);
            let (fun, company) = if duty {
                (0.07, 0.08)
            } else if p.lot == 0 {
                (0.10, 0.04)
            } else if public {
                (0.16, 0.10)
            } else {
                (0.0, 0.0)
            };
            p.needs[4] = (p.needs[4] + fun).min(100.0);
            p.needs[5] = (p.needs[5] + company).min(100.0);
        }
        if p.lot == 0 && !p.out {
            // Out in the street one simply has to hold it.
            p.needs[2] = p.needs[2].max(5.0);
        }
        if p.out {
            self.out_minute(d, pid);
        } else if p.action.as_ref().is_some_and(|a| a.looping) {
            self.loop_minute(d, pid);
        }
        if self.people.0[i].conv != 0 {
            // Company is good for people, a little every minute.
            let p = &mut self.people.0[i];
            p.needs[5] = (p.needs[5] + 0.35).min(100.0);
        }
        self.bands(d, i);
        let p = &mut self.people.0[i];
        let before = p.buffs.len();
        if before > 0 {
            p.buffs.retain(|b| b.until == 0 || b.until > t);
            if p.buffs.len() != before {
                self.recount_mood(d, pid);
            }
        }
        // Slower things, spread over ten minutes.
        if (t / 10 + pid) % 10 == 0 {
            self.surroundings(d, pid);
        }
        self.body_limits(d, pid);
        if self.p(pid).dead {
            return;
        }
        if self.people.0[i].job.is_some() {
            self.job_minute(d, pid);
        }
        self.urgent(d, pid);
    }

    /// Effects of the running loop: needs, practice, eating, and whether to stop.
    fn loop_minute(&mut self, d: &Defs, pid: u32) {
        let t = self.tick;
        let p = self.p(pid);
        let a = p.action.as_ref().unwrap();
        let it = d.act(a.order.act);
        let Some(Op::Loop(l)) = it.ops.get(a.pc as usize) else { return };
        let obj = a.roles.first().map(|b| b.obj).unwrap_or(0);
        let k = if l.stat.is_empty() { 1.0 } else { 0.7 + self.stat(d, obj, &l.stat) * 0.07 };
        let item = a.item;
        let (lo, hi) = (a.lo, a.hi);
        let care = match (l.care, a.order.target) {
            (true, Target::Person(q)) => q,
            _ => 0,
        };
        {
            let who = if care != 0 { care } else { pid };
            let p = self.pm(who);
            for n in 0..6 {
                if l.per_hour[n] != 0.0 {
                    p.needs[n] = (p.needs[n] + l.per_hour[n] / 60.0 * k).clamp(0.0, 100.0);
                }
            }
        }
        for (s, r) in &l.skill {
            self.practise(d, pid, *s, r * (0.85 + k * 0.15));
        }
        let mut finished = false;
        if l.eat {
            finished = self.eat_minute(d, pid, item);
        }
        if !l.piece.is_empty() {
            finished |= self.piece_minute(d, pid, &l.piece);
        }
        if !l.buff.is_none() && (t / 10) % 12 == 0 {
            self.buff(d, pid, l.buff, 0, "");
        }
        let night = l.asleep && care == 0 && self.p(pid).action.as_ref().is_some_and(|a| d.act(a.order.act).id == "sleep");
        if !l.until.is_empty() && t >= lo {
            let who = if care != 0 { care } else { pid };
            finished |= l.until.iter().all(|(n, v)| self.p(who).needs[n.i()] >= *v) && !(night && self.still_night(d, who));
        }
        if finished && hi > t {
            let p = self.pm(pid);
            p.action.as_mut().unwrap().hi = t;
            p.next = p.next.min(t + 1);
        }
    }

    /// Moodlets tied to how full each need is.
    fn bands(&mut self, d: &Defs, i: usize) {
        for n in 0..6 {
            let def = &d.needs[n];
            let p = &self.people.0[i];
            let v = p.needs[n];
            let mut b = 0u8;
            // Bands are listed from mild to dire.
            for (k, x) in def.bands.iter().enumerate() {
                if v < x.below {
                    b = k as u8 + 1;
                }
            }
            if b == 0 && def.good.is_some() && v >= def.good_above {
                b = 255;
            }
            if b == p.band[n] {
                continue;
            }
            // A little slack, so a need at the edge does not flicker.
            if b == 0 && p.band[n] != 255 && v < def.bands[p.band[n] as usize - 1].below + 2.0 {
                continue;
            }
            let pid = p.id;
            let of = |b: u8| match b {
                0 => BuffKey::NONE,
                255 => def.good.unwrap_or_default(),
                k => def.bands[k as usize - 1].moodlet,
            };
            let old = of(p.band[n]);
            self.people.0[i].band[n] = b;
            if !old.is_none() {
                self.unbuff(d, pid, old);
            }
            let new = of(b);
            if !new.is_none() {
                self.buff(d, pid, new, 0, "");
            }
        }
    }

    /// Give a moodlet. `who` and `what` fill in its cause.
    pub fn buff(&mut self, d: &Defs, pid: u32, key: BuffKey, who: u32, what: &str) {
        if key.is_none() {
            return;
        }
        let t = self.tick;
        let p = self.p(pid);
        if p.dead || p.stage == Stage::Baby {
            return;
        }
        let mut key = key;
        for tr in &p.traits {
            if let Some(s) = d.traits[tr.i()].swaps.get(&key) {
                key = *s;
            }
        }
        if key.is_none() {
            return;
        }
        let def = &d.moodlets[key.i()];
        let mut n = def.strength;
        for tr in &p.traits {
            n *= d.traits[tr.i()].moods.get(&def.mood).copied().unwrap_or(1.0);
        }
        for x in self.perks(d, pid) {
            n *= x.moods.get(&d.moods[def.mood.i()].feel).copied().unwrap_or(1.0);
        }
        let until = if def.hours > 0.0 { t + (def.hours * 600.0) as u32 } else { 0 };
        let p = self.pm(pid);
        let fresh = match p.buffs.iter_mut().find(|b| b.def == key) {
            Some(b) => {
                b.until = until;
                b.n = n;
                b.who = who;
                b.what = what.into();
                false
            }
            None => {
                p.buffs.push(Buff { def: key, until, since: t, n, who, what: what.into() });
                true
            }
        };
        self.recount_mood(d, pid);
        if fresh {
            self.maybe_fear(d, pid, key);
            let why = self.buff_text(d, pid, key, who, what);
            self.event(json!({"t": t, "k": "moodlet", "who": pid, "id": def.id, "name": self.buff_name(d, key, what), "why": why, "mood": d.moods[def.mood.i()].id}));
            if def.diary > 0 && !self.note(d, pid, def.diary, &format!("buff_{}", def.id), who, what) && (who != 0 || !def.why.contains("{who}")) {
                self.write_diary(pid, def.diary, why);
            }
        }
    }

    pub fn unbuff(&mut self, d: &Defs, pid: u32, key: BuffKey) {
        let p = self.pm(pid);
        let n = p.buffs.len();
        let mut keys = vec![key];
        for tr in &p.traits {
            if let Some(s) = d.traits[tr.i()].swaps.get(&key) {
                keys.push(*s);
            }
        }
        p.buffs.retain(|b| !keys.contains(&b.def));
        if p.buffs.len() != n {
            self.recount_mood(d, pid);
        }
    }

    pub fn buff_text(&self, d: &Defs, pid: u32, key: BuffKey, who: u32, what: &str) -> String {
        let s = self.fill(d, pid, who, &d.moodlets[key.i()].why);
        s.replace("{what}", if what.is_empty() { "it" } else { what })
    }
    /// Its name, which may speak of the cause as well ("Good day at school").
    pub fn buff_name(&self, d: &Defs, key: BuffKey, what: &str) -> String {
        d.moodlets[key.i()].name.replace("{what}", if what.is_empty() { "work" } else { what })
    }

    /// The strongest total wins; strength 1 to 3.
    pub fn recount_mood(&mut self, d: &Defs, pid: u32) {
        let p = self.pm(pid);
        let mut sum = [0.0f32; 24];
        for b in &p.buffs {
            let m = d.moodlets[b.def.i()].mood;
            sum[m.i()] += b.n * d.moods[m.i()].weight;
        }
        let mut best = d.k.fine;
        let mut top = 1.0f32;
        for i in 0..d.moods.len() {
            if i != d.k.fine.i() && sum[i] > top {
                top = sum[i];
                best = MoodKey(i as u16);
            }
        }
        let ms = if best == d.k.fine {
            0
        } else if top >= 5.0 {
            3
        } else if top >= 2.6 {
            2
        } else {
            1
        };
        if (best, ms) != (p.mood, p.ms) {
            let changed = best != p.mood;
            p.mood = best;
            p.ms = ms;
            if changed {
                let t = self.tick;
                self.event(json!({"t": t, "k": "mood", "who": pid, "mood": d.moods[best.i()].id, "ms": ms}));
                self.want_mood(d, pid, best);
            }
        }
    }

    /// Room, weather of the soul, and trait moodlets that last while something is so.
    fn surroundings(&mut self, d: &Defs, pid: u32) {
        let p = self.p(pid);
        if p.out || p.lot == 0 || p.stage == Stage::Baby {
            return;
        }
        let asleep = p.asleep;
        let room = self.person_room(pid);
        let outside = self.outside(p.lot, room);
        let (looks, mess) = if outside { (0.0, 0.0) } else { self.room_score(d, p.lot, room) };
        let company = self
            .spots
            .iter()
            .filter(|s| s.here && s.id != pid && s.lot == p.lot && self.room_of(s.lot, s.l, s.p) == room)
            .count();
        let lovely = !outside && looks >= d.tune("room_lovely", 14.0) && mess < 2.0;
        let messy = mess >= d.tune("room_messy", 5.0);
        let facts = [
            ("outdoors", outside),
            ("indoors", !outside),
            ("crowd", company >= 3),
            ("alone", company == 0),
            ("company", company >= 1),
            ("messy_room", messy),
            ("lovely_room", lovely),
            ("night", !(6.0..22.0).contains(&hour(self.tick))),
        ];
        let base = [("lovely_room", "lovely_room", lovely), ("messy_room", "messy_room", messy)];
        for (_, b, on) in base {
            let k = d.buff(b);
            let has = p_has(self.p(pid), d, k);
            if on && !has && !asleep {
                self.buff(d, pid, k, 0, "");
            } else if !on && has {
                self.unbuff(d, pid, k);
            }
        }
        self.place_mood(d, pid);
        for tr in self.p(pid).traits.clone() {
            for (fact, b) in &d.traits[tr.i()].during {
                let on = facts.iter().any(|f| f.0 == fact && f.1);
                let has = self.p(pid).has_buff(*b);
                if on && !has && !asleep {
                    self.buff(d, pid, *b, 0, "");
                } else if !on && has {
                    self.unbuff(d, pid, *b);
                }
            }
            for w in &d.traits[tr.i()].whims {
                if !asleep && self.rng.chance(w.per_day / 100.0) {
                    self.buff(d, pid, w.moodlet, 0, "");
                }
            }
        }
    }

    /// What happens when meters run dry.
    fn body_limits(&mut self, d: &Defs, pid: u32) {
        let p = self.p(pid);
        if p.stage == Stage::Baby || p.out {
            if p.needs[0] <= 0.0 && p.stage == Stage::Baby {
                self.hunger(d, pid);
            }
            return;
        }
        if p.needs[Need::Bathroom.i()] <= 0.0 {
            let (lot, l, q) = (p.lot, p.l, p.pos());
            let small = p.stage == Stage::Toddler;
            self.count.accidents += 1;
            let p = self.pm(pid);
            p.needs[Need::Bathroom.i()] = 100.0;
            p.needs[Need::Clean.i()] = (p.needs[Need::Clean.i()] - 60.0).max(0.0);
            if !small {
                if lot != 0 {
                    let loc = crate::place::ItemLoc::Floor { lot, level: l, x: q.x, z: q.z };
                    self.make_item(d, d.item_key("puddle"), loc, lot, pid);
                }
                self.buff(d, pid, d.buff("accident"), 0, "");
                self.note(d, pid, 2, "accident", 0, "");
                let text = format!("{} waited too long for the bathroom.", self.p(pid).first);
                self.notice("accident", pid, text);
                for q in self.audience(pid, "room") {
                    self.buff(d, q, d.buff("saw_accident"), pid, "");
                }
            }
        }
        let p = self.p(pid);
        if p.needs[Need::Rest.i()] <= 0.0 && !p.asleep && p.stage != Stage::Baby {
            let nap = d.act_named("collapse");
            let cur = p.acting();
            if cur != nap && !cur.is_some_and(|c| d.act(c).activity == d.activity("sleep") && p.posture == Posture::Lie) {
                // Once is enough: what they are doing may take a while to stop.
                if let Some(k) = nap.filter(|k| !self.p(pid).queue.iter().any(|o| o.act == *k)) {
                    self.interrupt(d, pid);
                    let id = self.new_id();
                    self.pm(pid).queue.insert(0, Order { id, act: k, source: Source::Duty, ..Default::default() });
                    self.note(d, pid, 2, "fell_asleep", 0, "");
                }
            }
        }
        if self.p(pid).needs[Need::Food.i()] <= 0.0 {
            self.hunger(d, pid);
        } else if self.p(pid).starving > 0.0 {
            let p = self.pm(pid);
            p.starving = (p.starving - 1.0 / 60.0 * 4.0).max(0.0);
        }
    }

    fn hunger(&mut self, d: &Defs, pid: u32) {
        let limit = d.tune("starve_hours", 36.0);
        let p = self.pm(pid);
        let was = p.starving;
        p.starving += 1.0 / 60.0;
        let now = p.starving;
        for (h, text) in [(6.0, "is weak with hunger."), (limit * 0.66, "is starving. This is an emergency.")] {
            if was < h && now >= h {
                let s = format!("{} {}", self.p(pid).first, text);
                self.notice("danger", pid, s);
            }
        }
        if now >= limit {
            if self.settings.death && self.p(pid).stage > Stage::Toddler {
                self.start_dying(d, pid, "hunger");
            } else {
                // Somebody brings soup. Nobody asks who.
                self.count.rescues += 1;
                let p = self.pm(pid);
                p.starving = 0.0;
                p.needs[0] = 60.0;
                let s = format!("A neighbour left a pot of soup for {}.", self.p(pid).first);
                self.notice("rescue", pid, s);
            }
        }
    }

    /// Drop what one is doing when the body will not wait.
    fn urgent(&mut self, d: &Defs, pid: u32) {
        let t = self.tick;
        let p = self.p(pid);
        if p.out || p.urged > t || p.shift.is_some() || p.pair != 0 || p.stage.small() {
            return;
        }
        let Some(a) = &p.action else { return };
        let a_source = a.order.source;
        let (bath, food, rest) = match a.order.source {
            Source::Player | Source::Mind => (4.0, 2.0, 1.0),
            Source::Duty => (14.0, 4.0, 1.0),
            Source::Auto => (15.0, 12.0, 6.0),
        };
        let need = if p.needs[2] < bath {
            Need::Bathroom
        } else if p.needs[0] < food {
            Need::Food
        } else if p.needs[1] < rest && !p.asleep {
            Need::Rest
        } else {
            return;
        };
        let serves = |k: ActKey| {
            let it = d.act(k);
            it.auto.as_ref().is_some_and(|x| x.offers.get(&need).copied().unwrap_or(0.0) > 0.0)
                || it.ops.iter().any(|o| matches!(o, Op::Loop(l) if l.per_hour[need.i()] > 0.0 || (l.eat && need == Need::Food)))
                || it.group == "cook" && need == Need::Food
                || it.id == "collapse"
        };
        if serves(a.order.act) || p.queue.first().is_some_and(|o| serves(o.act)) {
            return;
        }
        // One emergency at a time: whoever runs between the kitchen and the bathroom reaches neither.
        let other = NEEDS.iter().any(|n| {
            *n != need && *n as usize <= 2 && p.needs[n.i()] < 32.0 && d.act(a.order.act).auto.as_ref().is_some_and(|x| x.offers.get(n).copied().unwrap_or(0.0) >= 20.0)
        });
        if other && a_source == Source::Auto && !(need == Need::Food && p.starving > 12.0) {
            return;
        }
        if self.autonomy_of(pid) == 0 {
            return;
        }
        self.pm(pid).urged = t + 200;
        if let Some(o) = self.best_for(d, pid, need) {
            self.interrupt(d, pid);
            self.pm(pid).queue.insert(0, o);
            return;
        }
        // Nothing here for it: home, then.
        let p = self.p(pid);
        let away = p.lot != 0 && p.home != 0 && self.home_lot(pid) != p.lot;
        if away && a_source != Source::Duty && p.acting() != d.k.go_home {
            if let Some(act) = d.k.go_home {
                self.interrupt(d, pid);
                let id = self.new_id();
                self.pm(pid).queue.insert(0, Order { id, act, source: Source::Auto, ..Default::default() });
            }
        }
    }

    pub fn practise(&mut self, d: &Defs, pid: u32, s: SkillKey, minutes: f32) {
        if s.is_none() {
            return;
        }
        let p = self.p(pid);
        let id = &d.skills[s.i()].id;
        let mood = &d.moods[p.mood.i()];
        let mut k = mood.skills.get(id).or(mood.skills.get("all")).copied().unwrap_or(1.0);
        for t in &p.traits {
            k *= d.traits[t.i()].skills.get(&s).copied().unwrap_or(1.0);
        }
        for x in self.perks(d, pid) {
            k *= x.skills.get(id).or(x.skills.get("all")).copied().unwrap_or(1.0);
        }
        for x in self.lot_traits(d, p.lot) {
            k *= x.skills.get(id).or(x.skills.get("all")).copied().unwrap_or(1.0);
        }
        if p.stage == Stage::Child {
            k *= 0.6;
        }
        let was = p.skill(s);
        let p = self.pm(pid);
        p.skills[s.i()] += minutes * k;
        let now = p.skill(s);
        if now > was {
            let name = &d.skills[s.i()].name;
            let gain = d.skills[s.i()].unlocks.get(now as usize - 1).cloned().unwrap_or_default();
            self.event(json!({"t": self.tick, "k": "skill", "who": pid, "skill": id, "level": now, "unlock": gain}));
            let text = format!("{} reached {} level {}. {}", self.p(pid).first, name, now, gain);
            self.notice("skill", pid, text);
            self.buff(d, pid, d.buff("skill_up"), 0, &name.to_lowercase());
            let id = d.skills[s.i()].id.clone();
            let key = if now >= 7 { "skill_master".into() } else if now % 2 == 1 { format!("skill_{id}") } else { "skill".into() };
            self.note(d, pid, 1 + now / 5, &key, 0, &name.to_lowercase());
            self.want_learn(d, pid, s);
        }
    }
}

fn p_has(p: &Person, d: &Defs, k: BuffKey) -> bool {
    p.has_buff(k) || p.traits.iter().any(|t| d.traits[t.i()].swaps.get(&k).is_some_and(|s| p.has_buff(*s)))
}
