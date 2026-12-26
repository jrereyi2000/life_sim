//! Fish, vegetables and small things from the ground: what turns up, and who has seen what.
use crate::clock::*;
use crate::defs::*;
use crate::exec::Flow;
use crate::keys::*;
use crate::state::World;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct FindDef {
    pub id: String,
    /// "fish", "crop", "find" or "secret" (only from places nobody talks about)
    pub kind: String,
    pub name: String,
    pub desc: String,
    pub worth: i32,
    /// How common it is; below 1 = rare enough for the paper.
    pub weight: f32,
    /// Fishing or gardening level needed.
    pub level: u8,
    /// Only between these hours, only in these seasons.
    pub hours: Option<[f32; 2]>,
    pub seasons: Vec<String>,
    /// Kilos, for fish.
    pub size: Option<[f32; 2]>,
    /// From seed to basket, for crops kept wet.
    pub days: f32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Found {
    pub def: FindKey,
    pub n: u32,
    pub best: f32,
    pub first: u32,
}

impl World {
    fn turns_up(&self, d: &Defs, pid: u32, kind: &str, lv: u8) -> Option<Vec<f32>> {
        let luck = self.perks(d, pid).map(|x| x.luck).fold(1.0f32, f32::max);
        let (h, s) = (self.hour(), SEASONS[season(self.tick)]);
        let w: Vec<f32> = d
            .finds
            .iter()
            .map(|f| {
                let open = f.kind == kind && f.level <= lv && f.hours.is_none_or(|x| if x[0] <= x[1] { h >= x[0] && h < x[1] } else { h >= x[0] || h < x[1] }) && (f.seasons.is_empty() || f.seasons.iter().any(|x| x == s));
                if open { f.weight * if f.weight < 3.0 { luck } else { 1.0 } } else { 0.0 }
            })
            .collect();
        w.iter().any(|x| *x > 0.0).then_some(w)
    }

    /// Something for the shelf. `extra` scales what it is worth.
    fn found(&mut self, d: &Defs, pid: u32, k: FindKey, size: f32, n: u32, worth: i32) {
        let t = self.tick;
        let f = &d.finds[k.i()];
        let p = self.pm(pid);
        let (new, record) = match p.finds.iter_mut().find(|x| x.def == k) {
            Some(x) => {
                let r = size > x.best && x.n >= 3;
                x.n += n;
                x.best = x.best.max(size);
                (false, r)
            }
            None => {
                p.finds.push(Found { def: k, n, best: size, first: t });
                (true, false)
            }
        };
        let home = p.home;
        // Food goes into the larder while there is room; the first of the small things is kept.
        let mut money = 0;
        let full = self.homes.get(home).is_none_or(|h| h.pantry > 120);
        if matches!(f.kind.as_str(), "find" | "secret") {
            if !new {
                money = worth;
            }
        } else if full || f.id == "blue_roses" {
            money = worth;
        } else if let Some(h) = self.homes.get_mut(home) {
            h.pantry += worth;
        }
        if money > 0 {
            self.earn(d, pid, money, &format!("{} sold", f.name.to_lowercase()));
        }
        let kg = if size > 0.0 { if size < 1.0 { format!(", {:.0} grams", (size * 1000.0).max(5.0)) } else { format!(", {size:.1} kilos") } } else { String::new() };
        let what = format!("{}{kg}", f.name);
        let rare = f.weight < 1.0 && new;
        if new {
            self.pm(pid).sparks += if rare { 60 } else { 10 };
            self.buff(d, pid, d.buff(if rare { "rare_find" } else { "new_find" }), 0, &what);
            self.write_diary(pid, if rare { 4 } else { 1 }, format!("{what}. {}", f.desc));
        } else if record {
            self.note(d, pid, 1, "record", 0, &what);
        }
        self.count.add(&format!("found_{}", f.kind));
        self.event(json!({"t": t, "k": "find", "who": pid, "id": f.id, "kind": f.kind, "name": f.name, "size": (size * 10.0).round() / 10.0, "n": n, "new": new, "rare": rare, "record": record, "worth": worth}));
        if rare {
            let name = self.p(pid).name();
            let how = match f.kind.as_str() {
                "fish" => "has caught",
                "crop" => "has grown",
                _ => "has found",
            };
            self.news("find", pid, home, format!("{name} {how} it: {what}. {}", f.desc));
        }
        if new {
            let all = d.finds.iter().filter(|x| x.kind == f.kind).count();
            if self.p(pid).finds.iter().filter(|x| !x.def.is_none() && d.finds[x.def.i()].kind == f.kind).count() == all {
                self.pm(pid).sparks += 200;
                let first = self.p(pid).first.clone();
                self.notice("find", pid, format!("{first} has the whole set: every {}. 200 sparks.", match f.kind.as_str() { "find" => "small thing in town", "secret" => "secret worth keeping", k => k }));
            }
        }
    }

    /// The rod comes up. Result 1 = something on it.
    pub fn fish(&mut self, d: &Defs, pid: u32) -> Flow {
        let lv = self.p(pid).skill(d.skill("fishing"));
        let bite = self.rng.chance(0.42 + 0.05 * lv as f32);
        let k = if bite { self.turns_up(d, pid, "fish", lv).and_then(|w| self.rng.weighted(&w)) } else { None };
        self.pm(pid).action.as_mut().unwrap().n = k.is_some() as u8 as f32;
        if let Some(i) = k {
            let f = &d.finds[i];
            let s = f.size.unwrap_or([0.3, 1.0]);
            // Big ones are rarer; practice helps.
            let r = self.rng.f() * (0.55 + 0.045 * lv as f32);
            let size = s[0] + (s[1] - s[0]) * r;
            self.buff(d, pid, d.buff("caught_fish"), 0, "");
            let worth = (f.worth as f32 * (0.7 + r)) as i32;
            self.found(d, pid, FindKey(i as u16), size, 1, worth.max(1));
        }
        Flow::Next
    }

    pub fn search(&mut self, d: &Defs, pid: u32) -> Flow {
        let k = if self.rng.chance(0.45) { self.turns_up(d, pid, "find", 10).and_then(|w| self.rng.weighted(&w)) } else { None };
        self.pm(pid).action.as_mut().unwrap().n = k.is_some() as u8 as f32;
        if let Some(i) = k {
            self.found(d, pid, FindKey(i as u16), 0.0, 1, d.finds[i].worth);
        }
        Flow::Next
    }

    /// A place nobody talks about: first of all somebody has to notice the small door. After that, guests bring things home.
    pub fn secret(&mut self, d: &Defs, pid: u32) -> Flow {
        let door = FindKey::find(&d.names, "small_door");
        let known = self.p(pid).finds.iter().any(|x| Some(x.def) == door);
        let sharp = if self.p(pid).stage == Stage::Child || self.p(pid).has(d.trait_("curious")) || self.p(pid).has(d.trait_("dreamy")) { 1.7 } else { 1.0 };
        let k = if known {
            let inside = self.p(pid).acting().is_some_and(|a| d.act(a).id == "wait_in_hollow");
            if !inside || !self.rng.chance(0.7) {
                None
            } else {
                // What one has not got yet comes first.
                let w: Vec<f32> = d.finds.iter().enumerate().map(|(i, f)| if f.kind != "secret" || Some(FindKey(i as u16)) == door { 0.0 } else if self.p(pid).finds.iter().any(|x| x.def.i() == i) { f.weight * 0.1 } else { f.weight }).collect();
                self.rng.weighted(&w).map(|i| FindKey(i as u16))
            }
        } else {
            door.filter(|_| self.rng.chance(0.3 * sharp))
        };
        self.pm(pid).action.as_mut().unwrap().n = k.is_some() as u8 as f32;
        if let Some(k) = k {
            self.found(d, pid, k, 0.0, 1, d.finds[k.i()].worth);
        }
        Flow::Next
    }

    /// Crops somebody knows how to grow: key, and why not.
    pub fn crops(&self, d: &Defs, pid: u32) -> Vec<(FindKey, Option<String>)> {
        let lv = self.p(pid).skill(d.skill("gardening"));
        d.finds
            .iter()
            .enumerate()
            .filter(|(_, f)| f.kind == "crop")
            .map(|(i, f)| (FindKey(i as u16), (f.level > lv).then(|| format!("Needs gardening level {}", f.level))))
            .collect()
    }

    /// Seeds go into the bed: the chosen kind, or one they feel like.
    pub fn plant(&mut self, d: &Defs, pid: u32, bed: u32) -> Flow {
        let choice = self.p(pid).action.as_ref().unwrap().order.choice.clone();
        let l: Vec<FindKey> = self.crops(d, pid).into_iter().filter(|c| c.1.is_none()).map(|c| c.0).collect();
        let k = match FindKey::find(&d.names, &choice).filter(|k| l.contains(k)) {
            Some(k) => k,
            None => {
                // New kinds are tempting.
                let w: Vec<f32> = l.iter().map(|k| 1.0 + d.finds[k.i()].level as f32 * 0.4 + if self.p(pid).finds.iter().any(|x| x.def == *k) { 0.0 } else { 2.0 }).collect();
                match self.rng.weighted(&w) {
                    Some(i) => l[i],
                    None => return Flow::Fail("there are no seeds".into()),
                }
            }
        };
        // For pictures: which of the crops in data/finds.json, from 1.
        let nth = d.finds[..=k.i()].iter().filter(|f| f.kind == "crop").count() as f32;
        for (key, v) in [("crop", nth), ("planted", 1.0), ("growth", 0.02), ("stage", 1.0), ("water", 20.0), ("care", 0.0), ("ripe", 0.0)] {
            self.set_state(bed, key, v);
        }
        if let Some(o) = self.objects.get_mut(bed) {
            o.label = d.finds[k.i()].id.clone();
        }
        Flow::Next
    }

    pub fn harvest(&mut self, d: &Defs, pid: u32, bed: u32) -> Flow {
        let lv = self.p(pid).skill(d.skill("gardening")) as f32;
        let Some(o) = self.objects.get_mut(bed) else { return Flow::Next };
        let (care, weeds) = (o.get("care"), o.get("weeds"));
        let k = FindKey::find(&d.names, &std::mem::take(&mut o.label)).or_else(|| FindKey::find(&d.names, "carrots"));
        for x in ["crop", "growth", "care", "planted", "ripe", "stage"] {
            self.set_state(bed, x, 0.0);
        }
        let Some(k) = k else { return Flow::Next };
        let good = (0.7 + 0.05 * lv + 0.12 * care.min(5.0) - 0.3 * weeds) * self.rng.range(0.85, 1.2);
        self.buff(d, pid, d.buff("harvested"), 0, "");
        let n = (good * 5.0).round().max(1.0) as u32;
        self.found(d, pid, k, 0.0, n, ((d.finds[k.i()].worth as f32 * good) as i32).max(2));
        Flow::Next
    }

    /// How far a bed is, for the object panel.
    pub fn bed_json(&self, d: &Defs, o: &crate::place::Object) -> Value {
        if o.get("planted") <= 0.0 {
            return Value::Null;
        }
        let k = FindKey::find(&d.names, &o.label);
        let days = k.map(|k| d.finds[k.i()].days).unwrap_or(1.7);
        json!({"id": o.label, "name": k.map(|k| d.finds[k.i()].name.clone()), "growth": (o.get("growth") * 100.0).round() / 100.0, "ripe": o.get("ripe") > 0.0,
            "dry": o.get("water") <= 0.0, "weeds": (o.get("weeds") * 100.0).round() / 100.0, "hours_left": ((1.0 - o.get("growth")) * days * 24.0).ceil()})
    }

    pub fn q_collection(&self, d: &Defs, pid: u32) -> Result<Value, String> {
        let p = self.people.get(pid).ok_or("There is no such person")?;
        Ok(json!(d
            .finds
            .iter()
            .enumerate()
            .map(|(i, f)| {
                let x = p.finds.iter().find(|x| x.def.i() == i);
                json!({"id": f.id, "kind": f.kind, "name": x.map(|_| f.name.clone()), "desc": x.map(|_| f.desc.clone()), "n": x.map(|x| x.n).unwrap_or(0),
                    "best": x.map(|x| (x.best * 10.0).round() / 10.0).unwrap_or(0.0), "day": x.map(|x| day(x.first)), "rare": f.weight < 1.0, "level": f.level, "seasons": f.seasons})
            })
            .collect::<Vec<_>>()))
    }
}
