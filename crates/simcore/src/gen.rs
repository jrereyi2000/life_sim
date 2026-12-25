//! Making up people: for the creator's dice button, for neighbours, and for soak tests.
use crate::defs::*;
use crate::person::*;
use crate::state::World;
use serde_json::{json, Value};

const HAIR: [&str; 10] = ["bob", "crop", "curls", "bun", "long", "waves", "buzz", "braids", "ponytail", "quiff"];
const HAIR_COLORS: [&str; 9] =
    ["#1d1512", "#3a2417", "#5b3a20", "#8a5a2b", "#b9843f", "#d9b36c", "#7a2e1a", "#9a9a9a", "#2b2b33"];
const EYES: [&str; 6] = ["#4a2f1b", "#6b4a2a", "#3f6b4f", "#3f6f9a", "#7a8a92", "#2a1d14"];
const TOPS: [&str; 6] = ["tee", "shirt", "sweater", "hoodie", "blouse", "cardigan"];
const LEGS: [&str; 5] = ["jeans", "chinos", "skirt", "leggings", "shorts"];
const CLOTH: [&str; 10] = [
    "#c96f4a", "#46637f", "#6d8b6a", "#d8b46a", "#8a4f6d", "#efe6d6", "#33363d", "#7fa6a1", "#a34740", "#5a5f8a",
];

impl World {
    /// A complete appearance block. Clients may add keys; the rules only pass it through and blend it for children.
    pub fn random_looks(&mut self, pronoun: &str) -> Value {
        let r = &mut self.rng;
        let pick = |r: &mut crate::rng::Rng, l: &[&str]| l[r.below(l.len())].to_string();
        let round = |x: f32| ((x * 100.0) as i32) as f64 / 100.0;
        let body = match pronoun {
            "she" => "f",
            "he" => "m",
            _ => {
                if r.chance(0.5) {
                    "f"
                } else {
                    "m"
                }
            }
        };
        json!({
            "body": body,
            "skin": round(r.f()), "height": round(r.range(0.3, 0.7)), "weight": round(r.range(0.2, 0.8)), "muscle": round(r.range(0.2, 0.8)),
            "hair": pick(r, &HAIR), "hair_color": pick(r, &HAIR_COLORS), "eyes": pick(r, &EYES),
            "face": {"jaw": round(r.f()), "cheeks": round(r.f()), "nose": round(r.f()), "brow": round(r.f()), "lips": round(r.f()), "eye_size": round(r.f())},
            "top": pick(r, &TOPS), "top_color": pick(r, &CLOTH), "bottom": pick(r, &LEGS), "bottom_color": pick(r, &CLOTH), "shoes_color": pick(r, &CLOTH),
            "voice": round(r.f()),
        })
    }

    /// A first name nobody in town has, if there is one.
    pub fn fresh_name(&mut self, list: &[String], or: &str) -> String {
        let mut n = or.to_string();
        for _ in 0..12 {
            n = self.rng.pick(list).cloned().unwrap_or(or.into());
            if !self.people.iter().any(|p| p.first == n && !p.dead) {
                break;
            }
        }
        n
    }

    /// A random person record, not yet placed anywhere.
    pub fn random_person(&mut self, d: &Defs, stage: Stage, last: &str) -> Person {
        let r = self.rng.f();
        let pronoun = if r < 0.48 {
            "she"
        } else if r < 0.96 {
            "he"
        } else {
            "they"
        };
        let n = &d.people_names;
        let list = match pronoun {
            "she" => &n.she,
            "he" => &n.he,
            _ => &n.they,
        };
        let first = self.fresh_name(list, "Robin");
        let last = if last.is_empty() { self.rng.pick(&n.last).cloned().unwrap_or("Moss".into()) } else { last.to_string() };
        let mut traits = vec![];
        while traits.len() < d.stages[stage as usize].traits {
            match self.random_trait(d, &traits) {
                Some(t) => traits.push(t),
                None => break,
            }
        }
        let l = self.rng.f();
        let likes: Vec<String> = match (pronoun, l) {
            (_, l) if l > 0.93 => vec!["she".into(), "he".into(), "they".into()],
            ("she", l) if l < 0.82 => vec!["he".into(), "they".into()],
            ("he", l) if l < 0.82 => vec!["she".into(), "they".into()],
            ("they", _) => vec!["she".into(), "he".into(), "they".into()],
            ("she", _) => vec!["she".into(), "they".into()],
            _ => vec!["he".into(), "they".into()],
        };
        let mut taste = vec![];
        while taste.len() < 4 {
            match self.random_trait(d, &taste) {
                Some(t) => taste.push(t),
                None => break,
            }
        }
        let off = taste.split_off(taste.len().min(2));
        let days = d.stages[stage as usize].days;
        let age = self.rng.range(0.0, days * 0.6).floor();
        let lifespan = d.stages[Stage::Elder as usize].days + self.rng.range(-4.0, 8.0);
        let mut p = Person {
            first,
            last,
            pronoun: pronoun.into(),
            stage,
            age,
            lifespan,
            outfit: "everyday".into(),
            likes,
            turn_ons: taste,
            turn_offs: off,
            traits,
            autonomy: 255,
            mood: d.k.fine,
            ..Default::default()
        };
        p.appearance = self.random_looks(pronoun);
        for n in 0..6 {
            p.needs[n] = self.rng.range(62.0, 92.0);
        }
        // Grown people have learnt something already.
        p.skills = vec![0.0; d.skills.len()];
        if stage >= Stage::Teen {
            let k = if stage.grown() { 3 } else { 1 };
            for _ in 0..k {
                let s = self.rng.below(d.skills.len());
                p.skills[s] = self.rng.range(20.0, if stage.grown() { 520.0 } else { 150.0 });
            }
        }
        p
    }

    /// Give a new record an id and a place on its household's lot.
    pub fn settle_in(&mut self, d: &Defs, mut p: Person, home: u32) -> u32 {
        let id = self.new_id();
        let lot = self.homes.get(home).map(|h| h.lot).unwrap_or(0);
        p.id = id;
        p.home = home;
        p.lot = lot;
        if let Some(x) = self.random_spot(lot, Some(true)).or_else(|| self.random_spot(lot, None)) {
            (p.l, p.x, p.z) = (x.l, x.end.x, x.end.z);
        }
        p.yaw = self.rng.range(-3.0, 3.0);
        p.next = self.tick + 5 + id % 20;
        let tr: Vec<_> = p.traits.clone();
        p.traits.clear();
        for t in tr {
            // Files may ask for pairs that exclude each other; the first one wins.
            if !t.is_none() && !p.traits.iter().any(|h| d.traits[h.i()].excludes.contains(&t) || *h == t) {
                p.traits.push(t);
            }
        }
        self.add_person(d, p);
        if let Some(h) = self.homes.get_mut(home) {
            if !h.members.contains(&id) {
                h.members.push(id);
            }
        }
        if stage_is_baby(self.p(id)) {
            self.bring_home(d, id);
        }
        self.enrol(d, id);
        if self.p(id).lives.is_empty() && !self.p(id).stage.small() {
            self.choose_ambition(d, id);
        }
        id
    }

    /// A random household on a lot: couples, families, flatmates, or somebody alone. Returns its id.
    pub fn random_household(&mut self, d: &Defs, lot: u32, funds: i32) -> u32 {
        let hid = self.new_id();
        let last = self.rng.pick(&d.people_names.last).cloned().unwrap_or("Moss".into());
        self.homes.insert(crate::state::Household {
            id: hid,
            name: last.clone(),
            lot,
            funds,
            power: true,
            water: true,
            autonomy: 255,
            ..Default::default()
        });
        let r = self.rng.f();
        let grown = |w: &mut World| match w.rng.below(10) {
            0..=3 => Stage::YoungAdult,
            4..=8 => Stage::Adult,
            _ => Stage::Elder,
        };
        let mut ids = vec![];
        let first = grown(self);
        let p = self.random_person(d, first, &last);
        ids.push(self.settle_in(d, p, hid));
        if r < 0.62 {
            // A couple, often with children.
            let st = if first == Stage::Elder { Stage::Elder } else { grown(self) };
            for _ in 0..20 {
                let q = self.random_person(d, st, &last);
                let a = self.p(ids[0]);
                if a.likes.contains(&q.pronoun) && q.likes.contains(&a.pronoun) {
                    let id = self.settle_in(d, q, hid);
                    ids.push(id);
                    break;
                }
            }
            if ids.len() == 2 {
                let (a, b) = (ids[0], ids[1]);
                let (f, ro) = (self.rng.range(35.0, 75.0), self.rng.range(35.0, 80.0));
                let r = self.rel_mut(a, b);
                (r.friend, r.romance, r.bond, r.kissed) = (f, ro, crate::state::Bond::Married, true);
                self.pm(a).partner = b;
                self.pm(b).partner = a;
                let kids = self.rng.below(3);
                for _ in 0..kids {
                    let st = if self.rng.chance(0.55) { Stage::Child } else { Stage::Teen };
                    let mut k = self.random_person(d, st, &last);
                    k.parents = vec![a, b];
                    let id = self.settle_in(d, k, hid);
                    for x in [a, b] {
                        self.pm(x).children.push(id);
                        let f = self.rng.range(30.0, 65.0);
                        self.rel_mut(x, id).friend = f;
                    }
                    for s in ids.iter().skip(2).copied().collect::<Vec<_>>() {
                        let f = self.rng.range(5.0, 50.0);
                        self.rel_mut(s, id).friend = f;
                    }
                    ids.push(id);
                }
            }
        } else if r < 0.88 {
            for _ in 0..1 + self.rng.below(2) {
                let st = grown(self);
                let q = self.random_person(d, st, "");
                let id = self.settle_in(d, q, hid);
                for s in ids.clone() {
                    let f = self.rng.range(8.0, 40.0);
                    self.rel_mut(s, id).friend = f;
                }
                ids.push(id);
            }
        }
        // Most grown-ups arrive with a job.
        for id in ids {
            let p = self.p(id);
            if p.stage.grown() && p.stage != Stage::Elder && self.rng.chance(0.7) {
                let l = self.job_offers(d, id);
                let n = l.len().min(5);
                if n > 0 {
                    let k = l[self.rng.below(n)].0;
                    let _ = self.hire(d, id, k);
                }
            }
        }
        hid
    }
}

fn stage_is_baby(p: &Person) -> bool {
    p.stage == Stage::Baby
}
