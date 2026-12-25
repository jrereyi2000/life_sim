//! One gate for numbers and words: what comes in from outside, and what stands in a save file.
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
    pub fn nonsense(&self) -> Option<String> {
        let place = |x: f32, z: f32| x.is_finite() && z.is_finite() && x.abs() < FAR as f32 && z.abs() < FAR as f32;
        let sorted = |l: Vec<u32>| l.windows(2).all(|w| w[0] < w[1]);
        if !sorted(self.people.iter().map(|p| p.id).collect()) || !sorted(self.homes.iter().map(|p| p.id).collect()) || !sorted(self.lots.iter().map(|p| p.id).collect()) || !sorted(self.objects.iter().map(|p| p.id).collect()) || !sorted(self.items.iter().map(|p| p.id).collect()) {
            return Some("its lists are out of order".into());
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
        None
    }
}
