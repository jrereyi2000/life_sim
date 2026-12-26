//! The front door: one `Sim` owns the definitions and the world. The C interface, the CLI and the tests use only this.
use crate::command::Command;
use crate::defs::Defs;
use crate::keys::{take_missing, with_names};
use crate::state::{World, SAVE_VERSION};
use serde_json::{json, Value};
use std::sync::Arc;

pub struct Sim {
    pub d: Arc<Defs>,
    pub w: World,
    /// Objects the reader of snapshots has not seen yet: everything, once.
    pub fresh: bool,
}

impl Sim {
    /// A new game from the data bundle's "world".
    pub fn new(bundle: &str, seed: u64) -> Result<Sim, String> {
        let d = Defs::from_bundle_str(bundle)?;
        Sim::start(Arc::new(d), seed)
    }

    pub fn start(d: Arc<Defs>, seed: u64) -> Result<Sim, String> {
        if d.world.is_null() {
            return Err("the bundle has no \"world\"".into());
        }
        let mut w = World::from_file(&d, &d.world, seed)?;
        w.fill_bus(&d);
        w.listen = true;
        Ok(Sim { d, w, fresh: true })
    }

    pub fn load(bundle: &str, save: &str) -> Result<Sim, String> {
        let d = Defs::from_bundle_str(bundle)?;
        Sim::resume(Arc::new(d), save)
    }

    pub fn resume(d: Arc<Defs>, save: &str) -> Result<Sim, String> {
        let head: Value = serde_json::from_str(save).map_err(|e| short(format!("the save file is damaged: {e}")))?;
        let v = head.get("version").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
        if v > SAVE_VERSION {
            return Err("the save file comes from a newer version of the game".into());
        }
        crate::sane::moments(&head).map_err(|e| short(format!("the save file is damaged: {e}")))?;
        take_missing();
        let mut w: World = with_names(&d.names, || serde_json::from_value(head)).map_err(|e| short(format!("the save file is damaged: {e}")))?;
        // Things that no longer exist in the data are dropped, not fatal.
        take_missing();
        w.mend(&d);
        if let Some(why) = w.nonsense(&d) {
            return Err(short(format!("the save file is damaged: {why}")));
        }
        w.rebuild(&d);
        for id in w.people.iter().map(|p| p.id).collect::<Vec<_>>() {
            w.refresh_person(&d, id);
        }
        w.listen = true;
        Ok(Sim { d, w, fresh: true })
    }

    pub fn step(&mut self, ticks: u32) {
        let d = self.d.clone();
        self.w.step(&d, ticks);
    }

    /// Run a command given as JSON. Ok(answer) or Err(sentence for the player).
    pub fn command(&mut self, json: &str) -> Result<Value, String> {
        let d = self.d.clone();
        with_names(&d.names, || {
            take_missing();
            let v: Value = serde_json::from_str(json).map_err(|e| format!("bad command: {e}"))?;
            crate::sane::check(&v)?;
            let c: Command = serde_json::from_value(v).map_err(|e| short(format!("bad command: {e}")))?;
            if let Some(m) = take_missing().first() {
                return Err(m.clone());
            }
            self.w.warnings.clear();
            // A refused order leaves no trace, not even in the dice.
            let (rng, next) = (self.w.rng.clone(), self.w.next_id);
            let mut out = match self.w.run(&d, c) {
                Ok(v) => v,
                Err(e) => {
                    (self.w.rng, self.w.next_id) = (rng, next);
                    return Err(e);
                }
            };
            self.w.shelter(&d);
            let l = std::mem::take(&mut self.w.warnings);
            if let (false, Some(o)) = (l.is_empty(), out.as_object_mut()) {
                o.insert("warnings".into(), l.into());
            }
            Ok(out)
        })
    }

    pub fn query(&mut self, json: &str) -> Result<Value, String> {
        let d = self.d.clone();
        let q: Value = serde_json::from_str(json).map_err(|e| format!("bad query: {e}"))?;
        crate::sane::check(&q)?;
        with_names(&d.names, || {
            take_missing();
            self.w.answer(&d, &q)
        })
    }

    pub fn snapshot(&mut self) -> String {
        let d = self.d.clone();
        let all = std::mem::take(&mut self.fresh);
        self.w.snapshot(&d, all)
    }

    pub fn events(&mut self) -> Vec<Value> {
        std::mem::take(&mut self.w.events)
    }

    /// A save worth keeping: refused when the world holds something that cannot be true, so a good file is never overwritten with a bad one.
    pub fn save_checked(&self) -> Result<String, String> {
        match self.w.nonsense(&self.d) {
            Some(why) => Err(format!("The game cannot be saved: {why}")),
            None => Ok(self.save()),
        }
    }

    pub fn save(&self) -> String {
        with_names(&self.d.names, || serde_json::to_string(&self.w)).unwrap_or_else(|e| json!({"error": e.to_string()}).to_string())
    }

    /// Fingerprint of everything that is saved.
    pub fn hash(&self) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for b in self.save().as_bytes() {
            h = (h ^ *b as u64).wrapping_mul(0x0000_0100_0000_01b3);
        }
        h
    }
}

impl World {
    /// After loading with changed data: forget what refers to definitions that are gone.
    fn mend(&mut self, d: &Defs) {
        self.objects.0.retain(|o| !o.def.is_none());
        self.items.0.retain(|i| !i.def.is_none());
        for l in self.lots.iter_mut() {
            for w in &mut l.walls {
                if w.open.as_ref().is_some_and(|o| o.def.is_none()) {
                    w.open = None;
                }
            }
        }
        for o in self.objects.iter_mut() {
            o.used.resize(d.obj(o.def).slots.len(), 0);
        }
        self.tried.retain(|x| !x.act.is_none());
        for p in self.people.iter_mut() {
            p.traits.retain(|t| !t.is_none());
            p.buffs.retain(|b| !b.def.is_none());
            p.wants.retain(|w| !w.def.is_none());
            p.queue.retain(|o| !o.act.is_none());
            p.recent.retain(|r| !r.act.is_none() && !r.activity.is_none());
            p.unfinished.retain(|u| !u.0.is_none());
            p.avoid.retain(|u| !u.0.is_none());
            p.turn_ons.retain(|t| !t.is_none());
            p.turn_offs.retain(|t| !t.is_none());
            p.perks.retain(|t| !t.is_none());
            p.finds.retain(|t| !t.def.is_none());
            p.fears.retain(|t| !t.def.is_none());
            p.lives.retain(|t| !t.def.is_none());
            if p.job.as_ref().is_some_and(|j| j.career.is_none()) {
                p.job = None;
            }
            // Careers and ambitions may have grown shorter.
            if let Some(j) = &mut p.job {
                let c = &d.careers[j.career.i()];
                j.rank = j.rank.min(c.ranks.len() - 1);
                j.shift = j.shift.min(c.shifts.len().max(1) as u8 - 1);
            }
            for l in &mut p.lives {
                let tiers = &d.ambitions[l.def.i()].tiers;
                l.tier = l.tier.min(tiers.len() as u8);
                l.got.resize(tiers.get(l.tier as usize).map_or(0, |t| t.goals.len()), 0);
            }
            if p.mood.is_none() {
                p.mood = d.k.fine;
            }
            if p.anim.as_ref().is_some_and(|a| a.id.is_none()) {
                p.anim = None;
            }
            if p.up.as_ref().is_some_and(|a| a.id.is_none()) {
                p.up = None;
            }
            let gone = p.action.as_ref().is_some_and(|a| a.order.act.is_none());
            if gone {
                p.action = None;
                p.next = 0;
            }
        }
        for r in &mut self.rels {
            r.feelings.retain(|f| !f.def.is_none());
            r.recent.retain(|x| !x.0.is_none());
        }
    }
}

/// An answer is one sentence, not a list of everything there is, nor the caller's own letter read back.
fn short(e: String) -> String {
    let e = e.split(", expected one of").next().unwrap_or("").to_string();
    if e.chars().count() <= 200 { e } else { e.chars().take(200).collect::<String>() + "..." }
}
