//! What clever hands do to a fridge: upgrades, and what the socket does to clumsy ones.
use crate::defs::*;
use crate::exec::Flow;
use crate::keys::*;
use crate::place::Object;
use crate::state::World;
use serde::Deserialize;
use serde_json::json;

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct UpgradeDef {
    pub id: String,
    pub name: String,
    pub desc: String,
    pub tags: Vec<Tag>,
    /// Repair skill needed.
    pub level: u8,
    /// Multipliers on wear and dirt.
    pub wear: Option<f32>,
    pub dirt: Option<f32>,
    /// Added to every quality of the thing.
    pub stat: f32,
    /// No bills for it.
    pub bills: bool,
    pub fire: bool,
}

/// State key of an upgrade on an object.
fn key(u: &UpgradeDef) -> String {
    format!("up_{}", u.id)
}

impl World {
    pub fn upgrades<'a>(&self, d: &'a Defs, o: &'a Object) -> impl Iterator<Item = &'a UpgradeDef> {
        // Most things have none; that is quick to see.
        let any = o.get("upgraded") > 0.0;
        d.upgrades.iter().filter(move |u| any && o.get(&key(u)) > 0.0)
    }

    /// What could be done to it, and why not.
    pub fn upgrade_choices(&self, d: &Defs, pid: u32, obj: u32) -> Vec<(usize, Option<String>)> {
        let Some(o) = self.objects.get(obj) else { return vec![] };
        let lv = self.p(pid).skill(d.skill("repair"));
        let has = self.upgrades(d, o).count();
        // One at level 4, two at 6, three at 8.
        let most = (lv.saturating_sub(2) / 2) as usize;
        d.upgrades
            .iter()
            .enumerate()
            .filter(|(_, u)| u.tags.iter().any(|t| d.obj(o.def).has(*t)))
            .map(|(i, u)| {
                let why = if o.get(&key(u)) > 0.0 {
                    Some("Done already".to_string())
                } else if u.level > lv {
                    Some(format!("Needs repair level {}", u.level))
                } else if has >= most {
                    Some(format!("Needs repair level {} for one more", has * 2 + 4))
                } else {
                    None
                };
                (i, why)
            })
            .collect()
    }

    pub fn upgrade(&mut self, d: &Defs, pid: u32, obj: u32) -> Flow {
        let choice = self.p(pid).action.as_ref().unwrap().order.choice.clone();
        let l: Vec<usize> = self.upgrade_choices(d, pid, obj).into_iter().filter(|x| x.1.is_none()).map(|x| x.0).collect();
        let pick = match l.iter().find(|i| d.upgrades[**i].id == choice) {
            Some(i) => *i,
            None => match self.rng.pick(&l) {
                Some(i) => *i,
                None => return Flow::Fail("it is as good as it gets".into()),
            },
        };
        let u = &d.upgrades[pick];
        let n = self.objects.get(obj).map(|o| o.get("upgraded")).unwrap_or(0.0);
        self.set_state(obj, &key(u), 1.0);
        self.set_state(obj, "upgraded", n + 1.0);
        self.touched.insert(obj);
        let name = self.objects.get(obj).map(|o| d.obj(o.def).name.clone()).unwrap_or_default();
        self.count.add("upgrades");
        self.write_diary(pid, 2, format!("{name}: {}. Nobody asked. Everybody will thank me.", u.name.to_lowercase()));
        self.event(json!({"t": self.tick, "k": "upgrade", "who": pid, "object": obj, "id": u.id, "name": u.name}));
        Flow::Next
    }

    /// A repair that went wrong. On a plug, that can bite; twice in a day it can kill.
    pub fn zap(&mut self, d: &Defs, pid: u32, obj: u32) -> Flow {
        let live = self.objects.get(obj).is_some_and(|o| d.obj(o.def).has(d.k.tag_electric) || d.obj(o.def).has(d.k.tag_appliance)) && self.home_of(pid).is_none_or(|h| h.power);
        let lv = self.p(pid).skill(d.skill("repair")) as f32;
        let p = (0.16 - 0.02 * lv + if self.p(pid).has(d.trait_("clumsy")) { 0.1 } else { 0.0 }).max(0.0);
        if !live || !self.rng.chance(p) {
            return Flow::Next;
        }
        let k = d.buff("zapped");
        let again = self.p(pid).has_buff(k);
        self.buff(d, pid, k, 0, "");
        let n = &mut self.pm(pid).needs;
        n[Need::Clean.i()] = (n[Need::Clean.i()] - 35.0).max(0.0);
        self.count.add("zaps");
        self.emote(d, pid, "startle");
        self.event(json!({"t": self.tick, "k": "zap", "who": pid, "object": obj}));
        let first = self.p(pid).first.clone();
        if again && self.settings.death && self.p(pid).stage.grown() {
            self.notice("danger", pid, format!("{first} has touched the wrong wire twice in one day."));
            self.start_dying(d, pid, "an electric shock");
        } else {
            self.notice("danger", pid, format!("{first} got a shock. Better leave the plugs alone for today."));
        }
        Flow::Next
    }
}
