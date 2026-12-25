//! Files people pass around: casts (whole groups with histories), households and lots.
use crate::clock::TICKS_PER_DAY;
use crate::defs::*;
use crate::keys::*;
use crate::state::*;
use crate::worldfile::*;
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::BTreeMap;

/// A group of people to add to a town: data/casts/*.json or a file from outside.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CastFile {
    pub id: String,
    pub name: String,
    pub about: String,
    pub households: Vec<HomeFile>,
    /// Ties across the homes; a name that is not in the cast is looked for in the town.
    pub ties: Vec<TownTie>,
    pub news: Vec<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct HomeShare {
    kind: String,
    version: u32,
    #[serde(flatten)]
    home: HomeFile,
}

fn read<T: DeserializeOwned>(v: &Value, what: &str) -> Result<T, String> {
    take_missing();
    let f = serde_json::from_value(v.clone()).map_err(|e| format!("This is not a {what} file the game can read ({e})").replace("unknown field", "it has a field nobody knows,").replace("invalid type", "wrong kind of value"))?;
    match take_missing().first() {
        Some(m) => Err(format!("This {what} file asks for something this game does not have: {m}")),
        None => Ok(f),
    }
}

/// A file from outside may leave things out or name places at the end of the world.
pub(crate) fn sound(f: &LotFile) -> Result<(), String> {
    let odd = |what: &str| Err(format!("This lot file is damaged: {what}"));
    let near = |x: &i32| (-500..=500).contains(x);
    let flat = |x: &f32| x.is_finite() && x.abs() < 500.0;
    if f.objects.iter().any(|o| o.def.is_none()) || f.openings.iter().any(|o| o.def.is_none()) {
        return odd("a thing without a name");
    }
    if !f.walls.iter().flat_map(|w| w.from.iter().chain(&w.to)).chain(f.openings.iter().flat_map(|o| &o.at)).chain(f.floors.iter().flat_map(|x| &x.rect)).all(near) || !f.objects.iter().flat_map(|o| &o.at).all(flat) || f.size.iter().any(|n| *n > 400) {
        return odd("parts of the house are far away");
    }
    if f.objects.iter().any(|o| o.state.values().any(|v| !v.is_finite() || v.abs() > 1.0e6)) {
        return odd("a thing in an impossible state");
    }
    if f.walls.len() > 4_000 || f.objects.len() > 2_000 || f.floors.len() > 40_000 {
        return odd("there is far too much in it");
    }
    Ok(())
}

impl World {
    pub fn q_casts(&self, d: &Defs) -> Value {
        json!(d
            .casts
            .iter()
            .map(|c| {
                let homes: Vec<Value> = c["households"].as_array().into_iter().flatten().map(|h| {
                    json!({"name": h["name"], "people": h["people"].as_array().into_iter().flatten().map(|p| json!({"first": p["first"], "last": p["last"], "stage": p["stage"], "about": p["about"]})).collect::<Vec<_>>()})
                }).collect();
                json!({"id": c["id"], "name": c["name"], "about": c["about"], "people": homes.iter().map(|h| h["people"].as_array().unwrap().len()).sum::<usize>(), "homes": homes})
            })
            .collect::<Vec<_>>())
    }
    pub fn q_blueprints(&self, d: &Defs) -> Value {
        json!(d.lots.iter().map(|l| json!({"id": l["id"], "name": l["name"], "about": l["about"], "kind": l["kind"], "size": l["size"], "levels": l["levels"]})).collect::<Vec<_>>())
    }

    /// Everybody in a cast moves into the empty homes of the town (or those named in `homes`: household name -> lot).
    /// Households for which there is no home are left out and named in the answer.
    pub fn import_cast(&mut self, d: &Defs, cast: &str, file: Option<Value>, homes: &BTreeMap<String, u32>) -> Result<Value, String> {
        let v = match file {
            Some(v) if !v.is_null() => v,
            _ => d.casts.iter().find(|c| c["id"] == cast).cloned().ok_or(format!("There is no cast called \"{cast}\""))?,
        };
        let f: CastFile = read(&v, "cast")?;
        if f.households.is_empty() {
            return Err("There is nobody in that file".into());
        }
        let mut free = self.vacant_lots();
        free.retain(|l| !homes.values().any(|x| x == l));
        let mut plan = vec![];
        let mut left_out = vec![];
        let mut taken = vec![];
        for h in &f.households {
            if h.people.is_empty() || h.people.len() > 8 {
                return Err(format!("The {} household needs between one and eight people", h.name));
            }
            let lot = match homes.get(&h.name).copied().filter(|l| *l != 0) {
                Some(l) => {
                    self.vacant(l)?;
                    if taken.contains(&l) {
                        return Err("Two households cannot share a front door".into());
                    }
                    l
                }
                None if free.is_empty() => {
                    left_out.push(h.name.clone());
                    continue;
                }
                None => free.remove(0),
            };
            taken.push(lot);
            plan.push((h, lot));
        }
        if plan.is_empty() {
            return Err("No home in town is free. Somebody has to move out first".into());
        }
        let mut keys: BTreeMap<String, u32> = BTreeMap::new();
        for p in self.people.iter().filter(|p| !p.dead) {
            keys.insert(p.name(), p.id);
        }
        let notes = std::mem::take(&mut self.notices);
        let mut out = vec![];
        for (h, lot) in plan {
            let id = self.add_home(d, h, lot)?;
            let members = self.homes.get(id).unwrap().members.clone();
            for (x, p) in h.people.iter().zip(&members) {
                keys.insert(x.first.to_lowercase(), *p);
                keys.insert(format!("{} {}", x.first, x.last), *p);
                if !x.key.is_empty() {
                    keys.insert(x.key.clone(), *p);
                }
            }
            self.event(json!({"t": self.tick, "k": "moved_in", "home": id, "lot": lot}));
            let place = self.lot(lot).map(|l| l.name.clone()).unwrap_or_default();
            self.news("moved", members[0], id, format!("New in town: the {} household at {place}.", h.name));
            out.push(json!({"name": h.name, "home": id, "lot": lot, "people": members}));
            self.furnish(d, id);
        }
        self.notices = notes;
        for t in &f.ties {
            if t.between.iter().all(|k| keys.contains_key(k)) {
                self.add_tie(d, t, &keys)?;
            }
        }
        for n in &f.news {
            self.news("town", 0, 0, n.clone());
        }
        self.rev += 1;
        Ok(json!({"homes": out, "left_out": left_out}))
    }

    /// Ties inside one household, by number in the list.
    pub fn add_ties(&mut self, name: &str, ids: &[u32], ties: &[TieFile]) -> Result<(), String> {
        for t in ties {
            let (Some(a), Some(b)) = (ids.get(t.between[0]).copied(), ids.get(t.between[1]).copied()) else {
                return Err(format!("Household \"{name}\": a tie names a person who is not there"));
            };
            if a == b {
                continue;
            }
            let couple = matches!(t.bond, Bond::Dating | Bond::Engaged | Bond::Married);
            if (t.romance > 0.0 || t.bond != Bond::None) && !self.both_grown(a, b) {
                return Err(format!("Household \"{name}\": love is for grown-ups"));
            }
            if couple && [a, b].iter().any(|x| self.p(*x).partner != 0) {
                return Err(format!("Household \"{name}\": one partner at a time"));
            }
            let r = self.rel_mut(a, b);
            (r.friend, r.romance, r.bond) = (t.friend.clamp(-100.0, 100.0), t.romance.clamp(-100.0, 100.0), t.bond);
            r.kissed = couple;
            if couple {
                self.pm(a).partner = b;
                self.pm(b).partner = a;
            }
            if t.parent && self.kinship(a, b).is_none() {
                self.pm(b).parents.push(a);
                self.pm(a).children.push(b);
            }
        }
        Ok(())
    }

    fn person_file(&self, d: &Defs, pid: u32) -> Value {
        let p = self.p(pid);
        let skills: BTreeMap<String, u8> = (0..d.skills.len()).map(|i| (d.skills[i].id.clone(), p.skill(SkillKey(i as u16)))).filter(|x| x.1 > 0).collect();
        let mut v = json!({"first": p.first, "last": p.last, "pronoun": p.pronoun, "stage": p.stage, "age": p.age, "traits": p.traits, "skills": skills,
            "likes": p.likes, "turn_ons": p.turn_ons, "turn_offs": p.turn_offs, "appearance": p.appearance,
            "ambition": p.lives.last().map(|l| l.def).unwrap_or_default(), "perks": p.perks, "sparks": p.sparks,
            "diary": p.diary.iter().map(|e| json!([(self.tick - e.t.min(self.tick)) as f32 / TICKS_PER_DAY as f32, e.w, e.text])).collect::<Vec<_>>()});
        if let Some(j) = p.job.as_ref().filter(|j| d.careers[j.career.i()].kind != "school") {
            v["career"] = json!(d.careers[j.career.i()].id);
            v["rank"] = json!(j.rank);
        }
        v
    }

    pub fn export_household(&self, d: &Defs, home: u32) -> Result<Value, String> {
        let h = self.homes.get(home).ok_or("There is no such household")?;
        let people: Vec<Value> = h.members.iter().map(|m| self.person_file(d, *m)).collect();
        let mut ties = vec![];
        for (i, a) in h.members.iter().enumerate() {
            for (j, b) in h.members.iter().enumerate() {
                let parent = self.p(*b).parents.contains(a);
                if i == j || (i > j && !parent) || (i < j && self.p(*a).parents.contains(b)) {
                    continue;
                }
                let Some(r) = self.rel(*a, *b) else { continue };
                ties.push(json!({"between": [i, j], "friend": r.friend.round(), "romance": r.romance.round(), "bond": r.bond, "parent": parent}));
            }
        }
        Ok(json!({"kind": "alderwick_household", "version": 1, "name": h.name, "funds": h.funds, "people": people, "ties": ties}))
    }

    pub fn import_household(&mut self, d: &Defs, file: &Value, lot: u32) -> Result<Value, String> {
        let f: HomeShare = read(file, "household")?;
        let h = f.home;
        if h.people.is_empty() || h.people.len() > 8 {
            return Err("There should be between one and eight people in the file".into());
        }
        let lot = if lot == 0 { *self.vacant_lots().first().ok_or("No home in town is free. Somebody has to move out first")? } else { lot };
        self.vacant(lot)?;
        let id = self.add_home(d, &h, lot)?;
        self.rev += 1;
        self.event(json!({"t": self.tick, "k": "moved_in", "home": id, "lot": lot}));
        Ok(json!({"home": id, "lot": lot, "people": self.homes.get(id).unwrap().members}))
    }

    pub fn export_lot(&self, d: &Defs, lot: u32) -> Result<Value, String> {
        let l = self.lot(lot).ok_or("There is no such lot")?;
        let mut walls = vec![];
        let mut openings = vec![];
        for w in &l.walls {
            let (x, z) = (w.x as i32, w.z as i32);
            let to = if w.dir == 0 { [x + 1, z] } else { [x, z + 1] };
            walls.push(json!({"from": [x, z], "to": to, "level": w.l, "paint": w.paint}));
            if let Some(o) = &w.open {
                openings.push(json!({"at": [x, z], "along": if w.dir == 0 { "x" } else { "z" }, "level": w.l, "def": o.def, "swatch": o.swatch}));
            }
        }
        // Floors as runs along x.
        let mut floors = vec![];
        for (lv, f) in l.floors.iter().enumerate() {
            for z in 0..l.d as usize {
                let row = &f[z * l.w as usize..(z + 1) * l.w as usize];
                let mut x = 0;
                while x < row.len() {
                    let n = row[x..].iter().take_while(|v| **v == row[x]).count();
                    if row[x] != 0 {
                        floors.push(json!({"rect": [x, z, n, 1], "level": lv, "mat": l.palette[row[x] as usize]}));
                    }
                    x += n;
                }
            }
        }
        let objects: Vec<Value> = self
            .objects
            .iter()
            .filter(|o| o.lot == lot && o.label.is_empty() && d.obj(o.def).place != Place::Opening)
            .map(|o| json!({"def": o.def, "at": [o.x - l.x, o.z - l.z], "rot": o.rot, "level": o.level, "swatch": o.swatch}))
            .collect();
        Ok(json!({"id": "", "name": l.name, "kind": l.kind, "size": [l.w, l.d], "levels": l.levels, "gate": l.gate, "turn": l.turn, "traits": l.traits,
            "roof": l.roof, "walls": walls, "openings": openings, "floors": floors, "objects": objects}))
    }

    /// Put a saved house on a lot in place of what stands there. Whoever lives there pays the difference in value. Can be undone.
    pub fn import_lot(&mut self, d: &Defs, file: &Value, lot: u32) -> Result<(), String> {
        let mut f: LotFile = read(file, "lot")?;
        if !f.blueprint.is_empty() {
            f = d.blueprint_lot(&f)?;
        }
        sound(&f)?;
        let l = self.lot(lot).ok_or("There is no such lot")?;
        if l.kind != "home" {
            return Err(format!("{} is not a home", l.name));
        }
        if f.walls.is_empty() && f.objects.is_empty() {
            return Err("There is no house in that file".into());
        }
        let (w, dd, turn) = (l.w, l.d, l.turn);
        for _ in 0..(turn + 4 - f.turn % 4) % 4 {
            f.quarter();
        }
        // In the middle of the plot, at the street; what does not fit round the walls stays behind.
        let (mut lo, mut hi) = ([i32::MAX; 2], [i32::MIN; 2]);
        for p in f.walls.iter().flat_map(|x| [x.from, x.to]) {
            for k in 0..2 {
                lo[k] = lo[k].min(p[k]);
                hi[k] = hi[k].max(p[k]);
            }
        }
        if lo[0] > hi[0] {
            (lo, hi) = ([0; 2], [f.size[0] as i32, f.size[1] as i32]);
        }
        let plot = [w as i32, dd as i32];
        let need = [hi[0] - lo[0], hi[1] - lo[1]];
        if need[0] > plot[0] || need[1] > plot[1] {
            return Err(format!("That house needs {} by {} metres; this plot has {w} by {dd}", need[0], need[1]));
        }
        let free = [plot[0] - f.size[0] as i32, plot[1] - f.size[1] as i32];
        let want = match turn {
            0 => [free[0] / 2, 0],
            1 => [0, free[1] / 2],
            2 => [free[0] / 2, free[1]],
            _ => [free[0], free[1] / 2],
        };
        let by: Vec<i32> = (0..2).map(|k| want[k].clamp(-lo[k], plot[k] - hi[k])).collect();
        f.shift(by[0], by[1]);
        for x in &mut f.floors {
            let r = x.rect;
            let (x0, z0) = (r[0].max(0), r[1].max(0));
            x.rect = [x0, z0, (r[0] + r[2]).min(plot[0]) - x0, (r[1] + r[3]).min(plot[1]) - z0];
        }
        f.floors.retain(|x| x.rect[2] > 0 && x.rect[3] > 0);
        f.objects.retain(|x| {
            let h = d.obj(x.def).half();
            let r = h.x.min(h.z);
            x.at[0] > r && x.at[1] > r && x.at[0] < plot[0] as f32 - r && x.at[1] < plot[1] as f32 - r
        });
        let was = self.property_value(d, lot);
        self.edit(d, lot, "a new house", |s| {
            s.objects.0.retain(|o| o.lot != lot);
            let l = s.lots.get_mut(lot).unwrap();
            l.walls.clear();
            l.levels = f.levels.clamp(1, 2);
            l.floors = vec![vec![0; w as usize * dd as usize]; l.levels as usize];
            l.palette = vec![SurfKey::NONE];
            l.roof = f.roof.clone();
            s.rebuild_lot(d, lot);
            if let Err(e) = s.build_plan(d, lot, &f) {
                // Garden things at the edge may miss out; the house may not.
                if f.objects.len() == s.objects.iter().filter(|o| o.lot == lot).count() || s.lot(lot).is_none_or(|l| l.walls.len() < f.walls.len()) {
                    return Err(e);
                }
            }
            Ok((s.property_value(d, lot) - was, vec![]))
        })?;
        Ok(())
    }
}
