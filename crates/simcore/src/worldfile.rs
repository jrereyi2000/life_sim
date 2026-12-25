//! Start worlds (data/worlds/*.json): lots with walls and furniture, households with people.
use crate::defs::*;
use crate::keys::*;
use crate::person::*;
use crate::place::*;
use crate::state::*;
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct WorldFile {
    pub id: String,
    pub name: String,
    pub about: String,
    pub hour: f32,
    pub street: Street,
    pub lots: Vec<LotFile>,
    pub households: Vec<HomeFile>,
    /// Ties across homes, by the people's keys.
    pub ties: Vec<TownTie>,
    pub news: Vec<String>,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TownTie {
    /// Keys ("maren") or full names.
    pub between: [String; 2],
    pub friend: f32,
    pub romance: f32,
    pub bond: Bond,
    pub parent: bool,
    /// Feelings of the first about the second, and the other way round.
    pub feels: Vec<FeelKey>,
    pub felt: Vec<FeelKey>,
    pub note: String,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LotFile {
    /// Id of a blueprint in data/lots: everything not given here comes from it.
    #[serde(rename = "use")]
    pub blueprint: String,
    /// Quarter turns, counter-clockwise seen from above: a blueprint's front is z = 0; 1 puts it at x = 0, 2 at the far z, 3 at the far x.
    pub turn: u8,
    pub graves: [f32; 4],
    pub gates: Vec<[f32; 2]>,
    pub water: Vec<[f32; 4]>,
    pub traits: Vec<LotTraitKey>,
    pub about: String,
    pub id: String,
    pub name: String,
    pub kind: String,
    pub origin: [f32; 2],
    pub size: [u16; 2],
    pub levels: u8,
    pub gate: [f32; 2],
    pub land: i32,
    pub walls: Vec<WallFile>,
    pub openings: Vec<OpeningFile>,
    pub floors: Vec<FloorFile>,
    pub paint: Vec<PaintFile>,
    pub objects: Vec<ObjectFile>,
    pub roof: Value,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct WallFile {
    pub from: [i32; 2],
    pub to: [i32; 2],
    pub level: u8,
    pub paint: Vec<SurfKey>,
    pub note: String,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct OpeningFile {
    pub at: [i32; 2],
    /// "x" for a wall running along x, "z" for one running along z
    pub along: String,
    pub level: u8,
    pub def: ObjKey,
    pub swatch: String,
    pub note: String,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct FloorFile {
    pub rect: [i32; 4],
    pub level: u8,
    pub mat: SurfKey,
    pub note: String,
}
/// Paint every wall face of the room that contains a tile.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PaintFile {
    pub room: [i32; 2],
    pub level: u8,
    pub mat: SurfKey,
    pub note: String,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ObjectFile {
    pub def: ObjKey,
    pub at: [f32; 2],
    pub rot: u8,
    pub level: u8,
    pub swatch: String,
    pub state: BTreeMap<String, f32>,
    pub note: String,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct HomeFile {
    pub name: String,
    pub lot: String,
    pub funds: i32,
    pub people: Vec<PersonFile>,
    pub ties: Vec<TieFile>,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PersonFile {
    /// Short name for ties; the first name in lower case when left out.
    pub key: String,
    /// What they remember: [days ago, weight 1..5, text].
    pub diary: Vec<(f32, u8, String)>,
    pub first: String,
    pub last: String,
    pub pronoun: String,
    pub stage: Stage,
    pub age: f32,
    pub about: String,
    pub traits: Vec<TraitKey>,
    pub skills: BTreeMap<SkillKey, u8>,
    pub career: CareerKey,
    pub rank: usize,
    pub likes: Vec<String>,
    pub turn_ons: Vec<TraitKey>,
    pub turn_offs: Vec<TraitKey>,
    pub appearance: Value,
    pub needs: BTreeMap<Need, f32>,
    /// What they live for; chosen by their traits when left out.
    pub ambition: AmbitionKey,
    pub perks: Vec<PerkKey>,
    pub sparks: u32,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TieFile {
    /// Names or numbers within the household.
    pub between: [usize; 2],
    pub friend: f32,
    pub romance: f32,
    pub bond: Bond,
    /// The first is a parent of the second.
    pub parent: bool,
}

impl World {
    pub fn from_file(d: &Defs, v: &Value, seed: u64) -> Result<World, String> {
        take_missing();
        let f: WorldFile = with_names(&d.names, || serde_json::from_value(v.clone())).map_err(|e| format!("world file: {e}"))?;
        let miss = take_missing();
        if !miss.is_empty() {
            return Err(format!("world file: {}", miss.join("; ")));
        }
        let mut w = World {
            version: SAVE_VERSION,
            name: f.name.clone(),
            rng: crate::rng::Rng::new(seed),
            tick: (f.hour * 600.0) as u32,
            street: f.street.clone(),
            rev: 1,
            ..Default::default()
        };
        let mut ids = BTreeMap::new();
        let mut bad = vec![];
        for l in &f.lots {
            let l = &d.blueprint_lot(l)?;
            match w.add_lot(d, l) {
                Ok(id) => {
                    ids.insert(l.id.clone(), id);
                }
                Err(e) => bad.push(format!("lot \"{}\": {e}", l.id)),
            }
        }
        if !bad.is_empty() {
            return Err(bad.join("\n"));
        }
        w.rebuild(d);
        let mut keys: BTreeMap<String, u32> = BTreeMap::new();
        for h in &f.households {
            let lot = *ids.get(&h.lot).ok_or(format!("household \"{}\": there is no lot \"{}\"", h.name, h.lot))?;
            let id = w.add_home(d, h, lot)?;
            for (x, p) in h.people.iter().zip(w.homes.get(id).unwrap().members.clone()) {
                keys.insert(x.first.to_lowercase(), p);
                keys.insert(format!("{} {}", x.first, x.last), p);
                if !x.key.is_empty() {
                    keys.insert(x.key.clone(), p);
                }
            }
            if w.settings.active == 0 {
                w.settings.active = id;
            }
        }
        for t in &f.ties {
            w.add_tie(d, t, &keys)?;
        }
        // Joining the story does not count as news.
        w.notices.clear();
        w.paper = f.news.iter().map(|x| Notice { t: 0, kind: "town".into(), text: x.clone(), who: 0, home: 0 }).collect();
        Ok(w)
    }

    pub fn add_lot(&mut self, d: &Defs, f: &LotFile) -> Result<u32, String> {
        let id = self.new_id();
        let levels = f.levels.max(1);
        let tiles = f.size[0] as usize * f.size[1] as usize;
        if tiles == 0 {
            return Err("\"size\" must be [width, depth] in metres".into());
        }
        self.lots.insert(Lot {
            id,
            name: f.name.clone(),
            kind: if f.kind.is_empty() { "home".into() } else { f.kind.clone() },
            x: f.origin[0],
            z: f.origin[1],
            w: f.size[0],
            d: f.size[1],
            levels,
            gate: f.gate,
            walls: vec![],
            floors: vec![vec![0; tiles]; levels as usize],
            palette: vec![SurfKey::NONE],
            roof: f.roof.clone(),
            land: f.land,
            turn: f.turn % 4,
            blueprint: f.blueprint.clone(),
            graves: f.graves,
            traits: f.traits.iter().copied().filter(|t| !t.is_none()).take(crate::fears::LOT_TRAITS).collect(),
            gates: f.gates.clone(),
            water: f.water.clone(),
        });
        self.build_plan(d, id, f)?;
        Ok(id)
    }

    /// Floors, walls, openings, paint and things of a plan on an empty lot.
    pub fn build_plan(&mut self, d: &Defs, id: u32, f: &LotFile) -> Result<(), String> {
        let org = self.lot(id).ok_or("There is no such lot")?.origin();
        self.rebuild_lot(d, id);
        for x in &f.floors {
            self.lay_floor(d, id, x.level, x.rect, x.mat).map_err(|e| format!("floor {:?}: {e}", x.rect))?;
        }
        for x in &f.walls {
            let p = [x.paint.first().copied().unwrap_or_default(), x.paint.get(1).or(x.paint.first()).copied().unwrap_or_default()];
            self.build_wall(d, id, x.level, x.from, x.to, p).map_err(|e| format!("wall {:?}-{:?}: {e}", x.from, x.to))?;
        }
        for x in &f.openings {
            let dir = if x.along == "z" { 1 } else { 0 };
            self.open_wall(d, id, x.level, x.at, dir, x.def, &x.swatch).map_err(|e| format!("opening at {:?}: {e}", x.at))?;
        }
        self.rebuild_lot(d, id);
        for x in &f.paint {
            self.paint_room(d, id, x.level, x.room, x.mat).map_err(|e| format!("paint {:?}: {e}", x.room))?;
        }
        // Tables before what stands on them.
        let mut bad = vec![];
        for small in [false, true] {
            for x in f.objects.iter().filter(|x| (d.obj(x.def).place == Place::Surface) == small) {
                let at = [x.at[0] + org.x, x.at[1] + org.z];
                let ids = match self.place(d, id, x.def, x.level, at[0], at[1], x.rot, &x.swatch) {
                    Ok(r) => r.1,
                    Err(e) => {
                        bad.push(format!("{} at {:?} level {}: {e}", d.obj(x.def).id, x.at, x.level));
                        continue;
                    }
                };
                self.objects.get_mut(ids[0]).unwrap().state = x.state.clone();
                if small {
                    self.rebuild_lot(d, id);
                }
            }
            self.rebuild_lot(d, id);
        }
        if !bad.is_empty() {
            return Err(bad.join("\n  "));
        }
        Ok(())
    }

    /// A tie between people of different homes.
    pub fn add_tie(&mut self, d: &Defs, t: &TownTie, keys: &BTreeMap<String, u32>) -> Result<(), String> {
        let find = |k: &String| keys.get(k).copied().ok_or(format!("a tie names \"{k}\", whom nobody knows"));
        let (a, b) = (find(&t.between[0])?, find(&t.between[1])?);
        if (t.romance > 0.0 || t.bond != Bond::None) && !self.both_grown(a, b) {
            return Err("a tie: love is for grown-ups".into());
        }
        let r = self.rel_mut(a, b);
        (r.friend, r.romance, r.bond) = (t.friend, t.romance, t.bond);
        r.kissed = t.bond != Bond::None;
        if matches!(t.bond, Bond::Dating | Bond::Engaged | Bond::Married) {
            self.pm(a).partner = b;
            self.pm(b).partner = a;
        }
        if t.parent {
            self.pm(b).parents.push(a);
            self.pm(a).children.push(b);
        }
        for (x, y, l) in [(a, b, &t.feels), (b, a, &t.felt)] {
            for k in l {
                let def = &d.feelings[k.i()];
                let until = self.tick + (def.days * 14_400.0) as u32;
                let cause = self.fill(d, x, y, &def.why);
                self.rel_mut(x, y).feelings.push(Feeling { def: *k, of: x, until, cause });
            }
        }
        Ok(())
    }

    pub fn add_home(&mut self, d: &Defs, h: &HomeFile, lot: u32) -> Result<u32, String> {
        let id = self.new_id();
        self.homes.insert(Household {
            id,
            name: h.name.clone(),
            lot,
            funds: h.funds.clamp(0, 1_000_000),
            power: true,
            water: true,
            autonomy: 255,
            ..Default::default()
        });
        let mut fill = || {
            let mut ids = vec![];
            for x in &h.people {
                ids.push(self.add_from_file(d, x, id)?);
            }
            self.add_ties(&h.name, &ids, &h.ties)
        };
        if let Err(e) = fill() {
            // Nothing half done: they never were here.
            for x in self.homes.get(id).unwrap().members.clone() {
                self.forget(x);
            }
            self.homes.remove(id);
            self.rebuild(d);
            return Err(e);
        }
        Ok(id)
    }

    /// Take somebody back out who was only just added.
    fn forget(&mut self, pid: u32) {
        self.release_slot(pid);
        self.people.remove(pid);
        self.rels.retain(|r| r.a != pid && r.b != pid);
        for h in self.homes.iter_mut() {
            h.members.retain(|m| *m != pid);
        }
        self.notices.retain(|n| n.who != pid);
        self.events.retain(|e| e["who"] != pid);
    }

    /// (see also `share.rs` for casts)
    pub fn add_from_file(&mut self, d: &Defs, x: &PersonFile, home: u32) -> Result<u32, String> {
        let first = crate::sane::name(&x.first)?;
        let last = crate::sane::name(&x.last)?;
        if first.is_empty() {
            return Err("a person needs a first name".into());
        }
        let mut p = self.random_person(d, x.stage, &last);
        p.first = first;
        if !x.pronoun.is_empty() {
            p.pronoun = x.pronoun.clone();
        }
        if x.age > 0.0 {
            p.age = x.age.min(d.stages[x.stage as usize].days.max(1.0) - 0.5);
        }
        if !x.traits.is_empty() {
            let max = d.stages[x.stage as usize].traits;
            p.traits = x.traits.iter().copied().take(max).collect();
        }
        p.skills = vec![0.0; d.skills.len()];
        for (k, l) in &x.skills {
            if *l > 0 {
                p.skills[k.i()] = LEVELS[(*l as usize).min(10) - 1] + 1.0;
            }
        }
        if !x.likes.is_empty() {
            p.likes = x.likes.clone();
        }
        if !x.turn_ons.is_empty() {
            p.turn_ons = x.turn_ons.clone();
        }
        if !x.turn_offs.is_empty() {
            p.turn_offs = x.turn_offs.clone();
        }
        if !x.appearance.is_null() {
            p.appearance = x.appearance.clone();
        }
        for (n, v) in &x.needs {
            p.needs[n.i()] = v.clamp(0.0, 100.0);
        }
        // Older pages come first; ticks before the story began all read as its first moment.
        p.diary = x.diary.iter().map(|e| Entry { t: self.tick.saturating_sub((e.0 * 14_400.0) as u32), w: e.1.clamp(1, 5), text: e.2.clone() }).collect();
        p.perks = x.perks.iter().copied().filter(|k| !k.is_none()).collect();
        p.sparks = x.sparks;
        if let Some(a) = x.ambition.some() {
            p.lives.push(crate::ambition::Life { def: a, tier: 0, got: vec![0; d.ambitions[a.i()].tiers[0].goals.len()] });
        }
        let id = self.settle_in(d, p, home);
        if !x.career.is_none() {
            if let Err(e) = self.hire(d, id, x.career) {
                self.forget(id);
                self.rebuild(d);
                return Err(e);
            }
            let top = d.careers[x.career.i()].ranks.len() - 1;
            let j = self.pm(id).job.as_mut().unwrap();
            j.rank = x.rank.min(top);
            self.pm(id).diary.truncate(x.diary.len());
            // Joining the story does not count as news.
            self.notices.clear();
        }
        Ok(id)
    }
}

impl LotFile {
    /// Turn the whole plan a quarter counter-clockwise: (x, z) becomes (z, w - x).
    pub fn quarter(&mut self) {
        let w = self.size[0] as i32;
        let wf = w as f32;
        self.size = [self.size[1], self.size[0]];
        self.gate = [self.gate[1], wf - self.gate[0]];
        for g in &mut self.gates {
            *g = [g[1], wf - g[0]];
        }
        for e in &mut self.water {
            *e = [e[1], wf - e[0], e[3], e[2]];
        }
        let g = self.graves;
        self.graves = [g[1], wf - g[0] - g[2], g[3], g[2]];
        for x in &mut self.walls {
            let along_z = x.from[0] == x.to[0];
            for p in [&mut x.from, &mut x.to] {
                *p = [p[1], w - p[0]];
            }
            if along_z && x.paint.len() > 1 {
                x.paint.swap(0, 1);
            }
        }
        for x in &mut self.openings {
            if x.along == "z" {
                x.at = [x.at[1], w - x.at[0]];
                x.along = "x".into();
            } else {
                x.at = [x.at[1], w - x.at[0] - 1];
                x.along = "z".into();
            }
        }
        for x in &mut self.floors {
            let r = x.rect;
            x.rect = [r[1], w - r[0] - r[2], r[3], r[2]];
        }
        for x in &mut self.paint {
            x.room = [x.room[1], w - x.room[0] - 1];
        }
        for x in &mut self.objects {
            x.at = [x.at[1], wf - x.at[0]];
            x.rot = (x.rot + 2) % 8;
        }
    }
}

impl LotFile {
    /// Move everything by whole metres.
    pub fn shift(&mut self, dx: i32, dz: i32) {
        for x in &mut self.walls {
            for p in [&mut x.from, &mut x.to] {
                *p = [p[0] + dx, p[1] + dz];
            }
        }
        for x in &mut self.openings {
            x.at = [x.at[0] + dx, x.at[1] + dz];
        }
        for x in &mut self.floors {
            x.rect = [x.rect[0] + dx, x.rect[1] + dz, x.rect[2], x.rect[3]];
        }
        for x in &mut self.paint {
            x.room = [x.room[0] + dx, x.room[1] + dz];
        }
        for x in &mut self.objects {
            x.at = [x.at[0] + dx as f32, x.at[1] + dz as f32];
        }
    }
}

impl Defs {
    /// Fill a world file's lot from its blueprint and turn it.
    pub fn blueprint_lot(&self, l: &LotFile) -> Result<LotFile, String> {
        let mut out = l.clone();
        if !l.blueprint.is_empty() {
            let v = self.lots.iter().find(|v| v["id"] == l.blueprint.as_str()).ok_or(format!("there is no blueprint \"{}\"", l.blueprint))?;
            out = with_names(&self.names, || {
                take_missing();
                let f = serde_json::from_value::<LotFile>(v.clone());
                match (f, take_missing().first()) {
                    (Err(e), _) => Err(format!("blueprint {}: {e}", l.blueprint)),
                    (_, Some(m)) => Err(format!("blueprint {}: {m}", l.blueprint)),
                    (Ok(f), None) => Ok(f),
                }
            })?;
            out.blueprint = l.blueprint.clone();
            out.origin = l.origin;
            if !l.id.is_empty() {
                out.id = l.id.clone();
            }
            if !l.name.is_empty() {
                out.name = l.name.clone();
            }
            if !l.roof.is_null() {
                out.roof = l.roof.clone();
            }
            if !l.traits.is_empty() {
                out.traits = l.traits.clone();
            }
        }
        for _ in 0..l.turn % 4 {
            out.quarter();
        }
        out.turn = l.turn;
        Ok(out)
    }
}
