//! Fears, which come from bad days and leave by practice; and the character of places.
use crate::defs::*;
use crate::keys::*;
use crate::state::World;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct FearDef {
    pub id: String,
    pub name: String,
    pub desc: String,
    /// Moodlets that can leave it behind, with the chance.
    pub from: BTreeMap<BuffKey, f32>,
    pub traits: BTreeMap<TraitKey, f32>,
    /// How much less (or more) they choose these by themselves.
    pub activities: BTreeMap<ActivityKey, f32>,
    pub interactions: BTreeMap<ActKey, f32>,
    /// When they do one of them all the same.
    pub moodlet: BuffKey,
    /// Getting over it: do or say something so many times.
    pub cure: Option<Goal>,
    pub cure_text: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Fear {
    pub def: FearKey,
    pub since: u32,
    pub got: u32,
}

/// The character of a lot.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LotTraitDef {
    pub id: String,
    pub name: String,
    pub desc: String,
    /// On everybody who is there.
    pub moodlet: BuffKey,
    /// Skill gain there, by skill id or "all".
    pub skills: BTreeMap<String, f32>,
    /// Chance that a line of a tone lands there, or "all".
    pub charm: BTreeMap<String, f32>,
    pub bills: Option<f32>,
    pub ghosts: Option<f32>,
    pub growth: Option<f32>,
    pub wear: Option<f32>,
    /// Added to the quality of meals and works made there.
    pub quality: f32,
}

const MOST_FEARS: usize = 2;
pub const LOT_TRAITS: usize = 3;

impl World {
    // ---- fears ----

    /// A bad moment has just happened: does it stay with them?
    pub fn maybe_fear(&mut self, d: &Defs, pid: u32, b: BuffKey) {
        let p = self.p(pid);
        if p.stage < Stage::Child || p.fears.len() >= MOST_FEARS {
            return;
        }
        for (i, f) in d.fears.iter().enumerate() {
            let Some(c) = f.from.get(&b) else { continue };
            let k = FearKey(i as u16);
            let p = self.p(pid);
            if p.fears.iter().any(|x| x.def == k) {
                continue;
            }
            let c = c * p.traits.iter().map(|t| f.traits.get(t).copied().unwrap_or(1.0)).product::<f32>();
            if self.rng.chance(c) {
                self.give_fear(d, pid, k);
                return;
            }
        }
    }

    pub fn give_fear(&mut self, d: &Defs, pid: u32, k: FearKey) {
        let f = &d.fears[k.i()];
        let since = self.tick;
        self.pm(pid).fears.push(Fear { def: k, since, got: 0 });
        self.count.add("fears");
        self.write_diary(pid, 3, format!("{}. {}", f.name, f.desc));
        let first = self.p(pid).first.clone();
        self.notice("fear", pid, format!("{first} has a new fear. {}: {}", f.name, f.cure_text));
        self.event(json!({"t": since, "k": "fear", "who": pid, "id": f.id, "name": f.name, "state": "begins"}));
    }

    /// How much less somebody wants to do what frightens them.
    pub fn dread(&self, d: &Defs, pid: u32, act: ActKey) -> f32 {
        let a = d.act(act).activity;
        self.p(pid).fears.iter().filter(|x| !x.def.is_none()).map(|x| &d.fears[x.def.i()]).map(|f| f.interactions.get(&act).or(f.activities.get(&a)).copied().unwrap_or(1.0)).product()
    }

    /// Fear of words: a cure by saying something means that saying it is hard.
    pub fn fear_of_words(&self, d: &Defs, pid: u32, tone: &str) -> f32 {
        let p = self.p(pid);
        if p.fears.iter().filter(|x| !x.def.is_none()).any(|x| matches!(&d.fears[x.def.i()].cure, Some(Goal::Say { tone: t, .. }) if t == tone)) { 0.35 } else { 1.0 }
    }

    /// Doing it all the same: a racing heart, and one step less afraid.
    pub fn face_fear(&mut self, d: &Defs, pid: u32, act: ActKey) {
        if self.p(pid).fears.is_empty() || self.dread(d, pid, act) >= 1.0 {
            return;
        }
        let a = d.act(act).activity;
        let l: Vec<BuffKey> = self.p(pid).fears.iter().filter(|x| !x.def.is_none()).map(|x| &d.fears[x.def.i()]).filter(|f| f.interactions.contains_key(&act) || f.activities.contains_key(&a)).map(|f| f.moodlet).collect();
        for b in l {
            self.buff(d, pid, b, 0, "");
        }
    }

    pub fn fear_count(&mut self, d: &Defs, pid: u32, test: &impl Fn(&Goal) -> Option<u32>) {
        if self.p(pid).fears.is_empty() {
            return;
        }
        let mut over = vec![];
        for x in &mut self.pm(pid).fears {
            let Some(g) = d.fears.get(x.def.i()).and_then(|f| f.cure.as_ref()) else { continue };
            if let Some(n) = test(g) {
                x.got += n;
                if x.got >= g.need() {
                    over.push(x.def);
                }
            }
        }
        for k in over {
            self.pm(pid).fears.retain(|x| x.def != k);
            self.pm(pid).sparks += 80;
            let f = &d.fears[k.i()];
            self.buff(d, pid, d.buff("fear_beaten"), 0, &f.name.to_lowercase());
            self.count.add("fears_beaten");
            self.write_diary(pid, 4, format!("{}? Not any more. I even hummed.", f.name));
            let first = self.p(pid).first.clone();
            self.notice("fear", pid, format!("{first} is over it: {}. 80 sparks.", f.name.to_lowercase()));
            self.event(json!({"t": self.tick, "k": "fear", "who": pid, "id": f.id, "name": f.name, "state": "over"}));
        }
    }

    pub fn fears_json(&self, d: &Defs, pid: u32) -> Value {
        json!(self
            .p(pid)
            .fears
            .iter()
            .filter(|x| !x.def.is_none())
            .map(|x| {
                let f = &d.fears[x.def.i()];
                json!({"id": f.id, "name": f.name, "desc": f.desc, "cure": f.cure_text, "got": x.got, "need": f.cure.as_ref().map(|g| g.need()).unwrap_or(1)})
            })
            .collect::<Vec<_>>())
    }

    // ---- the character of places ----

    pub fn lot_traits<'a>(&'a self, d: &'a Defs, lot: u32) -> impl Iterator<Item = &'a LotTraitDef> {
        self.lots.get(lot).into_iter().flat_map(|l| l.traits.iter()).filter(|k| !k.is_none()).map(|k| &d.lot_traits[k.i()])
    }

    pub fn set_lot_traits(&mut self, d: &Defs, lot: u32, traits: &[String]) -> Result<(), String> {
        if traits.len() > LOT_TRAITS {
            return Err(format!("{LOT_TRAITS} at most"));
        }
        let mut l = vec![];
        for t in traits {
            let k = LotTraitKey::find(&d.names, t).ok_or(format!("There is no lot trait called \"{t}\""))?;
            if !l.contains(&k) {
                l.push(k);
            }
        }
        self.lots.get_mut(lot).ok_or("There is no such lot")?.traits = l;
        self.rev += 1;
        Ok(())
    }

    /// The mood of the place, for as long as they are there.
    pub fn place_mood(&mut self, d: &Defs, pid: u32) {
        let (lot, asleep) = (self.p(pid).lot, self.p(pid).asleep);
        for (i, t) in d.lot_traits.iter().enumerate() {
            if t.moodlet.is_none() {
                continue;
            }
            let on = self.lots.get(lot).is_some_and(|l| l.traits.contains(&LotTraitKey(i as u16)));
            let has = self.p(pid).has_buff(t.moodlet);
            if on && !has && !asleep {
                self.buff(d, pid, t.moodlet, 0, "");
            } else if !on && has {
                self.unbuff(d, pid, t.moodlet);
            }
        }
    }

    pub fn q_lot_traits(&self, d: &Defs) -> Value {
        json!(d.lot_traits.iter().map(|t| json!({"id": t.id, "name": t.name, "desc": t.desc})).collect::<Vec<_>>())
    }
}
