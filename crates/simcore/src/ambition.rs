//! What somebody wants from life: an ambition in steps, a lasting gift at its end, and a small shop for sparks.
use crate::defs::*;
use crate::keys::*;
use crate::state::{Bond, World};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AmbitionDef {
    pub id: String,
    pub name: String,
    pub desc: String,
    pub ages: Vec<Stage>,
    /// How likely people with a trait are to choose it.
    #[serde(default)]
    pub traits: BTreeMap<TraitKey, f32>,
    /// The gift for finishing it.
    pub perk: PerkKey,
    /// Things for it that neighbours buy when they have none.
    #[serde(default)]
    pub tools: Vec<ObjKey>,
    pub tiers: Vec<StepDef>,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StepDef {
    pub name: String,
    pub sparks: u32,
    pub goals: Vec<StepGoal>,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StepGoal {
    pub text: String,
    pub goal: Goal,
}

/// A lasting advantage (or, with `once`, something that happens at once).
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PerkDef {
    pub id: String,
    pub name: String,
    pub desc: String,
    /// In sparks; 0 = cannot be bought, only earned.
    pub cost: u32,
    pub once: bool,
    /// Who among the neighbours would buy it.
    pub traits: BTreeMap<TraitKey, f32>,
    /// Need decay multipliers.
    pub decay: BTreeMap<Need, f32>,
    /// Skill gain by skill id, or "all".
    pub skills: BTreeMap<String, f32>,
    /// Strength of moodlets by the feel of their mood ("good", "bad", "even").
    pub moods: BTreeMap<String, f32>,
    /// Added to the chance that a line of this tone lands, or "all".
    pub charm: BTreeMap<String, f32>,
    pub earn: Option<f32>,
    pub bills: Option<f32>,
    pub burn: Option<f32>,
    /// Added to daily work performance.
    pub work: f32,
    /// Added to the quality of meals and works.
    pub quality: f32,
    /// How much more often rare things turn up.
    pub luck: f32,
    pub now: Gift,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Gift {
    pub needs: f32,
    pub clear_bad: bool,
    pub moodlet: BuffKey,
    pub money: i32,
    pub younger: f32,
    pub new_trait: bool,
}

/// How far somebody has come with one ambition.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Life {
    pub def: AmbitionKey,
    /// Steps finished; as many as there are = done.
    pub tier: u8,
    /// Per goal of the current step.
    pub got: Vec<u32>,
}

impl World {
    pub fn perks<'a>(&'a self, d: &'a Defs, pid: u32) -> impl Iterator<Item = &'a PerkDef> {
        self.p(pid).perks.iter().filter(|k| !k.is_none()).map(|k| &d.perks[k.i()])
    }

    /// The step somebody is working on.
    pub fn step_of<'a>(&self, d: &'a Defs, pid: u32) -> Option<&'a StepDef> {
        let l = self.p(pid).lives.last()?;
        d.ambitions.get(l.def.i())?.tiers.get(l.tier as usize)
    }

    /// Goals of the current step that are not reached yet.
    pub fn open_goals<'a>(&'a self, d: &'a Defs, pid: u32) -> impl Iterator<Item = &'a Goal> {
        let got = self.p(pid).lives.last().map(|l| l.got.as_slice()).unwrap_or(&[]);
        self.step_of(d, pid).into_iter().flat_map(|s| s.goals.iter()).enumerate().filter(|(i, g)| got.get(*i).copied().unwrap_or(0) < g.goal.need()).map(|x| &x.1.goal)
    }

    /// Goals that are a state of affairs, not something counted as it happens.
    fn stands_at(&self, d: &Defs, pid: u32, g: &Goal) -> Option<u32> {
        let p = self.p(pid);
        Some(match g {
            Goal::Level { skill, .. } => p.skill(*skill) as u32,
            Goal::Savings { .. } => self.homes.get(p.home).map(|h| h.funds.max(0) as u32).unwrap_or(0),
            Goal::Friends { value, .. } => self.rels.iter().filter(|r| (r.a == pid || r.b == pid) && r.friend >= *value).count() as u32,
            Goal::Rank { .. } => p.job.as_ref().filter(|j| d.careers[j.career.i()].kind != "school").map(|j| j.rank as u32 + 1).unwrap_or(0),
            Goal::Children { .. } => p.children.iter().map(|c| 1 + self.people.get(*c).map(|c| c.children.len()).unwrap_or(0)).sum::<usize>() as u32,
            Goal::Partner { married } => (p.partner != 0 && (!married || self.rel(pid, p.partner).is_some_and(|r| r.bond == Bond::Married))) as u32,
            Goal::Collect { what, .. } => p.finds.iter().filter(|x| !x.def.is_none() && (what.is_empty() || d.finds[x.def.i()].kind == *what)).count() as u32,
            _ => return None,
        })
    }

    /// Everybody grown enough picks something to live for; the player may choose another at any time.
    pub fn choose_ambition(&mut self, d: &Defs, pid: u32) {
        let p = self.p(pid);
        let w: Vec<f32> = d
            .ambitions
            .iter()
            .enumerate()
            .map(|(i, a)| {
                if !a.ages.contains(&p.stage) || p.lives.iter().any(|l| l.def.i() == i) {
                    return 0.0;
                }
                p.traits.iter().fold(1.0, |x, t| x * a.traits.get(t).copied().unwrap_or(1.0))
            })
            .collect();
        if let Some(i) = self.rng.weighted(&w) {
            self.take_up(d, pid, AmbitionKey(i as u16));
        }
    }

    fn take_up(&mut self, d: &Defs, pid: u32, k: AmbitionKey) {
        let p = self.pm(pid);
        // The current one is the last in the list; the others keep their progress.
        match p.lives.iter().position(|l| l.def == k) {
            Some(i) => {
                let l = p.lives.remove(i);
                p.lives.push(l);
            }
            None => p.lives.push(Life { def: k, tier: 0, got: vec![0; d.ambitions[k.i()].tiers[0].goals.len()] }),
        }
    }

    pub fn set_ambition(&mut self, d: &Defs, pid: u32, id: &str) -> Result<(), String> {
        let k = AmbitionKey::find(&d.names, id).ok_or("There is no such ambition")?;
        let a = &d.ambitions[k.i()];
        let p = self.p(pid);
        if !a.ages.contains(&p.stage) {
            return Err(format!("{} is not at the right age for that", p.first));
        }
        if p.lives.iter().any(|l| l.def == k && l.tier as usize >= a.tiers.len()) {
            return Err(format!("{} has already done that", p.first));
        }
        self.take_up(d, pid, k);
        self.ambition_check(d, pid);
        Ok(())
    }

    /// Something happened that may count for the current step.
    pub fn ambition_count(&mut self, d: &Defs, pid: u32, test: &impl Fn(&Goal) -> Option<u32>) {
        let Some(s) = self.step_of(d, pid) else { return };
        let mut hit = false;
        for (i, g) in s.goals.iter().enumerate() {
            if let Some(n) = test(&g.goal) {
                if let Some(x) = self.pm(pid).lives.last_mut().unwrap().got.get_mut(i) {
                    hit |= *x < g.goal.need() && *x + n >= g.goal.need();
                    *x += n;
                }
            }
        }
        if hit {
            self.ambition_check(d, pid);
        }
    }

    /// Is the current step finished? Also called once in a while for the goals nobody announces.
    pub fn ambition_check(&mut self, d: &Defs, pid: u32) {
        while let Some(s) = self.step_of(d, pid) {
            for (i, g) in s.goals.iter().enumerate() {
                if let Some(n) = self.stands_at(d, pid, &g.goal) {
                    let l = self.pm(pid).lives.last_mut().unwrap();
                    l.got.resize(s.goals.len(), 0);
                    l.got[i] = n;
                }
            }
            let l = self.p(pid).lives.last().unwrap();
            if !s.goals.iter().zip(&l.got).all(|(g, n)| *n >= g.goal.need()) {
                return;
            }
            let k = l.def;
            let a = &d.ambitions[k.i()];
            let tier = l.tier as usize + 1;
            let done = tier >= a.tiers.len();
            let p = self.pm(pid);
            p.sparks += s.sparks;
            let l = p.lives.last_mut().unwrap();
            l.tier = tier as u8;
            l.got = vec![0; a.tiers.get(tier).map(|t| t.goals.len()).unwrap_or(0)];
            self.count.add(if done { "ambitions_done" } else { "ambition_steps" });
            let first = self.p(pid).first.clone();
            self.event(json!({"t": self.tick, "k": "ambition", "who": pid, "id": a.id, "name": a.name, "step": s.name, "tier": tier, "tiers": a.tiers.len(), "sparks": s.sparks, "done": done}));
            if !done {
                self.buff(d, pid, d.buff("dream_step"), 0, &s.name);
                self.write_diary(pid, 3, format!("\"{}\". That part is done. I had to sit down for a moment.", s.name));
                self.notice("ambition", pid, format!("{first} is a step nearer to \"{}\": {}.", a.name, s.name));
                continue;
            }
            self.buff(d, pid, d.buff("dream_done"), 0, &a.name);
            self.give_perk(d, pid, a.perk);
            self.proud_kin(d, pid, &a.name);
            let gift = d.perks[a.perk.i()].name.clone();
            self.notice("ambition", pid, format!("{first} has done it: \"{}\". From now on: {gift}.", a.name));
            let (name, home) = (self.p(pid).name(), self.p(pid).home);
            self.news("ambition", pid, home, format!("{name} has got what {} always wanted: \"{}\".", self.p(pid).relation_words().0, a.name));
            return;
        }
    }

    pub fn give_perk(&mut self, d: &Defs, pid: u32, k: PerkKey) {
        if !k.is_none() && !self.p(pid).perks.contains(&k) {
            self.pm(pid).perks.push(k);
            self.refresh_person(d, pid);
        }
    }

    pub fn buy_perk(&mut self, d: &Defs, pid: u32, id: &str, drop: &str) -> Result<Value, String> {
        let k = PerkKey::find(&d.names, id).ok_or("There is nothing like that for sparks")?;
        self.perk_open(d, pid, k)?;
        let x = &d.perks[k.i()];
        let mut answer = json!({"ok": true});
        if x.now.new_trait {
            let p = self.p(pid);
            let old = if drop.is_empty() { p.traits.first().copied().ok_or("They have no trait to give up")? } else { TraitKey::find(&d.names, drop).filter(|t| p.traits.contains(t)).ok_or("They do not have that trait")? };
            let all = p.traits.clone();
            let at = all.iter().position(|t| *t == old).unwrap();
            let rest: Vec<TraitKey> = all.iter().copied().filter(|t| *t != old).collect();
            let mut new = None;
            for _ in 0..20 {
                new = self.random_trait(d, &rest).filter(|t| *t != old);
                if new.is_some() {
                    break;
                }
            }
            let new = new.ok_or("Nothing fits")?;
            self.pm(pid).traits[at] = new;
            self.write_diary(pid, 3, format!("I used to be {}. Now I am {}. It fits better round the shoulders.", d.traits[old.i()].name.to_lowercase(), d.traits[new.i()].name.to_lowercase()));
            answer["gave_up"] = json!(d.traits[old.i()].id);
            answer["trait"] = json!(d.traits[new.i()].id);
        }
        let g = &x.now;
        let p = self.pm(pid);
        p.sparks -= x.cost;
        if g.needs > 0.0 {
            for n in &mut p.needs {
                *n = n.max(g.needs);
            }
        }
        if g.younger > 0.0 {
            if p.stage == Stage::Elder {
                p.lifespan += g.younger;
            } else {
                p.age = (p.age - g.younger).max(0.0);
            }
            p.cake = false;
        }
        if g.clear_bad {
            p.buffs.retain(|b| b.until == 0 || d.moods[d.moodlets[b.def.i()].mood.i()].feel != "bad");
        }
        if g.money != 0 {
            let home = self.p(pid).home;
            self.money(home, g.money, "an envelope");
        }
        self.buff(d, pid, g.moodlet, 0, "");
        self.recount_mood(d, pid);
        if !x.once {
            self.give_perk(d, pid, k);
        }
        self.refresh_person(d, pid);
        self.count.add("perks_bought");
        self.event(json!({"t": self.tick, "k": "perk", "who": pid, "id": x.id, "name": x.name}));
        Ok(answer)
    }

    fn perk_open(&self, d: &Defs, pid: u32, k: PerkKey) -> Result<(), String> {
        let (p, x) = (self.p(pid), &d.perks[k.i()]);
        if x.cost == 0 {
            return Err("Only an ambition fulfilled gives that".into());
        }
        if p.perks.contains(&k) {
            return Err(format!("{} has that already", p.first));
        }
        if p.stage.small() {
            return Err(format!("{} is too small", p.first));
        }
        if p.sparks < x.cost {
            return Err(format!("{} sparks are missing", x.cost - p.sparks));
        }
        Ok(())
    }

    /// Once a day: goals nobody announces, a new ambition where there is none, and neighbours spending their sparks.
    pub fn day_ambitions(&mut self, d: &Defs) {
        for pid in self.people.iter().filter(|p| !p.dead && !p.stage.small()).map(|p| p.id).collect::<Vec<_>>() {
            self.ambition_check(d, pid);
            let p = self.p(pid);
            let mine = p.home == self.settings.active;
            let over = match p.lives.last() {
                None => true,
                // Outgrown, or fulfilled some time ago.
                Some(l) => !d.ambitions.get(l.def.i()).is_some_and(|a| a.ages.contains(&p.stage)) || self.step_of(d, pid).is_none() && !mine && self.rng.chance(0.3),
            };
            if over {
                self.choose_ambition(d, pid);
            }
            if mine || self.p(pid).sparks < 250 || !self.rng.chance(0.2) {
                continue;
            }
            let w: Vec<f32> = (0..d.perks.len())
                .map(|i| {
                    let x = &d.perks[i];
                    if x.once || self.perk_open(d, pid, PerkKey(i as u16)).is_err() {
                        return 0.0;
                    }
                    self.p(pid).traits.iter().fold(1.0, |w, t| w * x.traits.get(t).copied().unwrap_or(1.0))
                })
                .collect();
            if let Some(i) = self.rng.weighted(&w) {
                let _ = self.buy_perk(d, pid, &d.perks[i].id, "");
            }
        }
    }

    pub fn q_ambitions(&self, d: &Defs, pid: u32) -> Result<Value, String> {
        let p = self.people.get(pid).ok_or("There is no such person")?;
        let perk = |k: PerkKey| {
            let x = &d.perks[k.i()];
            json!({"id": x.id, "name": x.name, "desc": x.desc})
        };
        let list: Vec<Value> = d
            .ambitions
            .iter()
            .enumerate()
            .filter(|(i, a)| a.ages.contains(&p.stage) || p.lives.iter().any(|l| l.def.i() == *i))
            .map(|(i, a)| {
                let l = p.lives.iter().find(|l| l.def.i() == i);
                let at = l.map(|l| l.tier as usize).unwrap_or(0);
                let steps: Vec<Value> = a
                    .tiers
                    .iter()
                    .enumerate()
                    .map(|(n, s)| {
                        let goals: Vec<Value> = s
                            .goals
                            .iter()
                            .enumerate()
                            .map(|(j, g)| {
                                let need = g.goal.need();
                                let got = if n < at { need } else { self.stands_at(d, pid, &g.goal).unwrap_or_else(|| if n == at { l.and_then(|l| l.got.get(j).copied()).unwrap_or(0) } else { 0 }).min(need) };
                                json!({"text": g.text, "got": got, "need": need, "done": got >= need})
                            })
                            .collect();
                        json!({"name": s.name, "sparks": s.sparks, "done": n < at, "goals": goals})
                    })
                    .collect();
                json!({"id": a.id, "name": a.name, "desc": a.desc, "step": at, "done": at >= a.tiers.len(), "steps": steps, "perk": perk(a.perk)})
            })
            .collect();
        let shop: Vec<Value> = d
            .perks
            .iter()
            .enumerate()
            .filter(|(_, x)| x.cost > 0)
            .map(|(i, x)| {
                let why = self.perk_open(d, pid, PerkKey(i as u16)).err();
                json!({"id": x.id, "name": x.name, "desc": x.desc, "cost": x.cost, "once": x.once, "have": p.perks.contains(&PerkKey(i as u16)), "enabled": why.is_none(), "why": why})
            })
            .collect();
        Ok(json!({"person": pid, "sparks": p.sparks, "current": p.lives.last().map(|l| d.ambitions[l.def.i()].id.clone()), "list": list,
            "perks": p.perks.iter().map(|k| perk(*k)).collect::<Vec<_>>(), "shop": shop}))
    }
}
