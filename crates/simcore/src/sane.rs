//! One gate for numbers and words: what comes in from outside, and what stands in a save file.
use crate::defs::Defs;
use crate::person::Target;
use crate::place::ItemLoc;
use crate::state::World;
use serde_json::Value;

/// Nothing in the town lies farther away than this, in metres or tiles.
const FAR: f64 = 10_000.0;
const MOST: f64 = 1.0e9;
/// Names and titles may be this long.
pub const NAME_MAX: usize = 40;

/// Refuse nonsense in a command or query before anything reads it.
pub fn check(v: &Value) -> Result<(), String> {
    walk(v, "", 0)
}

fn walk(v: &Value, key: &str, depth: u32) -> Result<(), String> {
    if depth > 24 {
        return Err("That is nested too deeply".into());
    }
    match v {
        Value::Number(n) => {
            let x = n.as_f64().unwrap_or(f64::INFINITY);
            let most = match key {
                "x" | "z" | "at" | "rect" | "from" | "to" => FAR,
                _ => MOST,
            };
            // Ids may be asked for as they are; the rest has to be a size this world knows.
            if !x.is_finite() || x.abs() > most {
                return Err(format!("{} is out of all proportion", if key.is_empty() { "A number".into() } else { format!("The number for \"{key}\"") }));
            }
            Ok(())
        }
        Value::String(s) if s.len() > 4_000 => Err("That text is far too long".into()),
        Value::Array(l) => l.iter().try_for_each(|x| walk(x, key, depth + 1)),
        Value::Object(m) => m.iter().try_for_each(|(k, x)| walk(x, k, depth + 1)),
        _ => Ok(()),
    }
}

/// Things written down with the moment they happened: none of them can lie in the future of a save.
const PAST: &[&str] = &["since", "started", "begun", "hired", "met", "last", "last_day", "bond_since", "died", "made", "t", "first", "trips", "day"];

/// The numbers of a save file, by the names they go by. Sums of moments and lengths have to stay countable.
pub fn moments(save: &Value) -> Result<(), String> {
    let now = save["tick"].as_u64().unwrap_or(0);
    if now > MOST as u64 {
        return Err("its clock has run past the end of time".into());
    }
    // Lists of numbers mix moments and ids.
    let id = save["next_id"].as_u64().unwrap_or(0);
    if id > MOST as u64 {
        return Err("it has counted too far".into());
    }
    moment(save, "", now as f64, now.max(id) as f64)
}

fn moment(v: &Value, key: &str, now: f64, any: f64) -> Result<(), String> {
    let fail = || Err(format!("the number for \"{key}\" cannot be right"));
    match v {
        Value::Number(n) => {
            let x = n.as_f64().unwrap_or(f64::INFINITY);
            // "Never" is written as the last moment there is.
            if matches!(key, "next" | "last_day") && n.as_u64() == Some(u32::MAX as u64) {
                return Ok(());
            }
            if PAST.contains(&key) && x > now {
                return fail();
            }
            // Dice and the marks of spoken lines may be any number.
            if !matches!(key, "rng" | "said" | "version") && !(-MOST..=MOST).contains(&x) {
                return fail();
            }
            Ok(())
        }
        Value::Array(l) => l.iter().try_for_each(|x| match x {
            Value::Number(n) if PAST.contains(&key) && n.as_f64().is_some_and(|x| x > any) => fail(),
            Value::Number(_) if PAST.contains(&key) => Ok(()),
            x => moment(x, key, now, any),
        }),
        // Looks and the town's decoration are for the eye only.
        Value::Object(_) if matches!(key, "appearance" | "roof") => Ok(()),
        Value::Object(m) => m.iter().try_for_each(|(k, x)| if key == "rng" { Ok(()) } else { moment(x, k, now, any) }),
        _ => Ok(()),
    }
}

/// A name as it may be shown: no control characters, no spaces at the ends, not too long.
pub fn name(s: &str) -> Result<String, String> {
    let n = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if n.chars().any(|c| c.is_control()) {
        return Err("A name cannot hold signs nobody can read".into());
    }
    if n.chars().count() > NAME_MAX {
        return Err(format!("That name is too long: {NAME_MAX} letters at most"));
    }
    Ok(n)
}

impl World {
    /// The first thing in this world that cannot be true. Used before a save is written and after one is read.
    pub fn nonsense(&self, d: &Defs) -> Option<String> {
        let place = |x: f32, z: f32| x.is_finite() && z.is_finite() && x.abs() < FAR as f32 && z.abs() < FAR as f32;
        let sorted = |l: Vec<u32>| l.windows(2).all(|w| w[0] < w[1]);
        if !sorted(self.people.iter().map(|p| p.id).collect()) || !sorted(self.homes.iter().map(|p| p.id).collect()) || !sorted(self.lots.iter().map(|p| p.id).collect()) || !sorted(self.objects.iter().map(|p| p.id).collect()) || !sorted(self.items.iter().map(|p| p.id).collect())
            || !sorted(self.parties.iter().map(|p| p.id).collect()) || !sorted(self.convs.iter().map(|p| p.id).collect()) || !sorted(self.pairs.iter().map(|p| p.id).collect()) || !sorted(self.works.iter().map(|p| p.id).collect()) {
            return Some("its lists are out of order".into());
        }
        let last = [self.people.0.last().map(|x| x.id), self.homes.0.last().map(|x| x.id), self.lots.0.last().map(|x| x.id), self.objects.0.last().map(|x| x.id), self.items.0.last().map(|x| x.id), self.parties.0.last().map(|x| x.id), self.works.0.last().map(|x| x.id)];
        if last.iter().flatten().any(|x| *x > self.next_id) {
            return Some("it has lost count of its things".into());
        }
        for l in self.lots.iter() {
            let tiles = l.w as usize * l.d as usize;
            if !place(l.x, l.z) || tiles == 0 || l.w > 400 || l.d > 400 || l.levels == 0 || l.floors.len() < l.levels as usize || l.floors.iter().any(|f| f.len() != tiles) {
                return Some(format!("the ground of {} makes no sense", l.name));
            }
        }
        for h in self.homes.iter() {
            if h.lot != 0 && self.lots.get(h.lot).is_none() || h.members.iter().any(|m| self.people.get(*m).is_none()) {
                return Some(format!("the {} household has lost somebody or something", h.name));
            }
            if h.funds.unsigned_abs() > MOST as u32 {
                return Some(format!("the {} household has an impossible amount of money", h.name));
            }
        }
        for p in self.people.iter() {
            let bad = |what: &str| Some(format!("{}: {what}", p.first));
            if !place(p.x, p.z) || !p.yaw.is_finite() || !p.y.is_finite() || p.walk.as_ref().is_some_and(|w| w.path.iter().any(|q| !place(q.x, q.z))) {
                return bad("their place is nowhere");
            }
            if p.needs.iter().any(|n| !(0.0..=100.0).contains(n)) || !(0.0..1.0e6).contains(&p.age) || !p.lifespan.is_finite() || p.skills.iter().any(|s| !s.is_finite()) {
                return bad("their needs, age or skills are impossible numbers");
            }
            if p.job.as_ref().is_some_and(|j| !j.performance.is_finite() || !j.task.is_finite()) {
                return bad("their work record is not a number");
            }
            if !p.dead && p.home != 0 && self.homes.get(p.home).is_none() {
                return bad("their household does not exist");
            }
            if p.lot != 0 && self.lots.get(p.lot).is_none() {
                return bad("they are in a place that does not exist");
            }
            let who = [p.partner, p.other_parent, p.carrier, p.tended];
            if who.iter().chain(&p.parents).chain(&p.children).any(|x| *x != 0 && self.people.get(*x).is_none()) {
                return bad("they are tied to somebody who does not exist");
            }
        }
        for o in self.objects.iter() {
            if !place(o.x, o.z) || !o.y.is_finite() || self.lots.get(o.lot).is_none() || o.state.values().any(|v| !v.is_finite()) || !o.wear.is_finite() || !o.dirt.is_finite() || !o.fire.is_finite() {
                return Some(format!("a piece of furniture is nowhere: {} on {} at {} {} {}, {:?}, wear {} dirt {} fire {}", o.id, o.lot, o.x, o.y, o.z, o.state, o.wear, o.dirt, o.fire));
            }
            if o.used.iter().any(|u| *u != 0 && self.people.get(*u).is_none()) {
                return Some("a piece of furniture is used by nobody we know".into());
            }
        }
        for r in &self.rels {
            if !(-100.0..=100.0).contains(&r.friend) || !(-100.0..=100.0).contains(&r.romance) || self.people.get(r.a).is_none() || self.people.get(r.b).is_none() {
                return Some(format!("a relationship makes no sense: {} and {}, {} {}", r.a, r.b, r.friend, r.romance));
            }
        }
        if !self.rels.windows(2).all(|w| (w[0].a, w[0].b) < (w[1].a, w[1].b)) {
            return Some("its relationships are out of order".into());
        }
        for c in self.convs.iter() {
            if c.members.iter().any(|m| self.people.get(m.id).is_none()) || !place(c.x, c.z) {
                return Some("a conversation has lost its people".into());
            }
        }
        for q in self.pairs.iter() {
            if [q.a, q.b].iter().any(|x| self.people.get(*x).is_none()) || !place(q.x, q.z) {
                return Some("a scene for two has lost its people".into());
            }
        }
        self.loose_ends(d)
    }

    /// Whoever or whatever is spoken of has to exist, and numbers of steps, places and floors have to be on the list.
    fn loose_ends(&self, d: &Defs) -> Option<String> {
        let who = |x: u32| x == 0 || self.people.get(x).is_some();
        let lot = |x: u32| x == 0 || self.lots.get(x).is_some();
        let fine = |l: &[f32]| l.iter().all(|x| x.is_finite() && x.abs() < FAR as f32);
        let floor = |at: u32, l: u8| self.lots.get(at).is_none_or(|x| l < x.levels);
        let s = &self.street;
        if s.edges.iter().flatten().any(|e| *e as usize >= s.nodes.len()) || !s.nodes.iter().chain(&s.stops).all(|n| fine(n)) {
            return Some("its streets lead nowhere".into());
        }
        for l in self.lots.iter() {
            let walls = l.walls.iter().all(|w| w.l < l.levels && w.dir < 2 && w.x <= l.w && w.z <= l.d);
            let water = l.water.iter().all(|w| fine(w));
            if !walls || !water || !fine(&l.gate) || !l.gates.iter().all(|g| fine(g)) || !fine(&l.graves) || l.palette.is_empty() || l.floors.iter().flatten().any(|f| *f as usize >= l.palette.len()) {
                return Some(format!("the plan of {} makes no sense", l.name));
            }
        }
        for h in self.homes.iter() {
            if h.lot != 0 && self.homes.iter().any(|o| o.id < h.id && o.lot == h.lot) {
                return Some(format!("two households live at the address of the {} household", h.name));
            }
            if h.members.iter().any(|m| self.p(*m).home != h.id) {
                return Some(format!("the {} household counts somebody who lives elsewhere", h.name));
            }
        }
        for p in self.people.iter() {
            let bad = |what: &str| Some(format!("{}: {what}", p.first));
            if !floor(p.lot, p.l) || p.look.is_some_and(|l| !fine(&l)) {
                return bad("they are on a floor that is not there");
            }
            if p.walk.as_ref().is_some_and(|w| w.path.is_empty() || w.i >= w.path.len() || !fine(&[w.speed]) || w.path[w.i..].iter().any(|q| !lot(q.lot) || !floor(q.lot, q.l))) {
                return bad("their way leads where there is no floor");
            }
            if !fine(&[p.starving, p.pace]) || p.buffs.iter().any(|b| !fine(&[b.n])) || p.pieces.iter().any(|x| !fine(&[x.progress, x.quality])) || p.recent.len() > 100 {
                return bad("their state of mind is not a number");
            }
            if !who(p.guest.as_ref().map_or(0, |g| g.host)) || !lot(p.guest.as_ref().map_or(0, |g| g.lot)) || !lot(p.regular.as_ref().map_or(0, |r| r.lot)) || !who(p.partner) || p.partner == p.id {
                return bad("they visit somebody who does not exist");
            }
            if p.carrier != 0 && (p.carrier == p.id || self.p(p.carrier).carrier != 0) {
                return bad("nobody can say who carries whom");
            }
            for o in p.queue.iter().chain(p.action.as_ref().map(|a| &a.order)) {
                if matches!(o.target, Target::Person(x) if self.people.get(x).is_none()) {
                    return bad("they want something of somebody who does not exist");
                }
            }
            if p.action.as_ref().is_some_and(|a| !fine(&[a.n]) || a.roles.is_empty() || a.roles.iter().any(|b| b.slot != 255 && self.objects.get(b.obj).is_some_and(|o| b.slot as usize >= o.used.len()))) {
                return bad("what they are doing cannot be done");
            }
        }
        for o in self.objects.iter() {
            let on = o.parent == 0 || o.parent != o.id && self.objects.get(o.parent).is_some_and(|p| p.lot == o.lot && p.surface_point(d, o.point[0] as usize, o.point[1] as usize).is_some());
            if !on || !floor(o.lot, o.level) || o.rot > 7 || !o.owners.iter().all(|x| who(*x)) {
                return Some(format!("{} stands where nothing can stand", d.obj(o.def).name));
            }
        }
        for i in self.items.iter() {
            let there = match i.loc {
                ItemLoc::Hand(p) => self.people.get(p).is_some(),
                ItemLoc::On(o, s, n) => self.objects.get(o).is_some_and(|x| x.surface_point(d, s as usize, n as usize).is_some()),
                ItemLoc::In(o) => self.objects.get(o).is_some(),
                ItemLoc::Floor { lot: at, level, x, z } => lot(at) && floor(at, level) && fine(&[x, z]),
            };
            if !there || !lot(i.lot) || !fine(&[i.quality, i.left]) {
                return Some(format!("{} lies nowhere", d.item(i.def).name));
            }
        }
        for p in self.parties.iter() {
            let all = [&p.guests, &p.sent, &p.came, &p.ate];
            if self.people.get(p.host).is_none() || !lot(p.lot) || all.iter().any(|l| l.iter().any(|x| self.people.get(*x).is_none())) || !fine(&p.got) || p.got.len() < self.party_kind(d, p).goals.len() {
                return Some("a party has lost its host or guests".into());
            }
        }
        for c in self.convs.iter() {
            if self.lots.get(c.lot).is_none() || !floor(c.lot, c.level) || !who(c.speaker) || !who(c.to) || !fine(&c.tone) || c.members.iter().any(|m| !fine(&[m.x, m.z, m.patience])) {
                return Some("a conversation takes place nowhere".into());
            }
        }
        let ghosts = self.ghosts.iter().all(|g| self.people.get(g.who).is_some() && self.lots.get(g.lot).is_some() && floor(g.lot, g.l) && fine(&g.from) && fine(&g.to));
        let clubs = self.clubs.iter().all(|c| c.members.iter().all(|m| self.people.get(*m).is_some()));
        let works = self.works.iter().all(|w| who(w.by) && fine(&[w.quality, w.royalty]));
        let open = self.decisions.iter().all(|x| self.people.get(x.who).is_some() && who(x.other)) && self.legacies.iter().all(|l| self.people.get(l.heir).is_some())
            && self.rites.iter().all(|r| self.people.get(r.2).is_some());
        (!ghosts || !clubs || !works || !open).then(|| "it speaks of people who do not exist".into())
    }
}
