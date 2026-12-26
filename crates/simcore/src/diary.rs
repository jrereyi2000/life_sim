//! What people write and say in their own words: notes kept through the day become one entry in the evening,
//! coloured by character and mood; and no line comes back while it is still in the other one's ears.
use crate::clock::*;
use crate::defs::*;
use crate::state::World;
use serde::{Deserialize, Serialize};

/// Something worth a sentence tonight.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Note {
    pub t: u32,
    pub w: u8,
    pub text: String,
    /// Whom it is about, 0 = nobody.
    #[serde(default)]
    pub who: u32,
}

/// How many lines a person (diary) and a pair (talk) remember having used.
const PERSON: usize = 90;
const PAIR: usize = 60;

pub fn mark(line: &str) -> u32 {
    line.bytes().fold(0x811C_9DC5u32, |h, b| (h ^ b as u32).wrapping_mul(0x0100_0193))
}

/// One of the lines that has not been used lately; when all have, the one used longest ago.
pub fn fresh<'a>(lines: &[&'a String], used: &mut Vec<u32>, keep: usize, dice: u32) -> Option<&'a str> {
    if lines.is_empty() {
        return None;
    }
    let left: Vec<&&String> = lines.iter().filter(|l| !used.contains(&mark(l))).collect();
    let l: &str = match left.is_empty() {
        false => left[dice as usize % left.len()],
        true => lines.iter().min_by_key(|l| used.iter().rposition(|u| *u == mark(l)))?,
    };
    let m = mark(l);
    used.retain(|u| *u != m);
    used.push(m);
    if used.len() > keep {
        used.remove(0);
    }
    Some(l)
}

/// How somebody writes, and the traits that make them write so. The first trait that decides counts;
/// whoever has none of these writes one of the plain ways. texts.json holds the lines: "day_end~terse".
pub const VOICES: &[(&str, &[&str])] = &[
    ("terse", &["loner", "shy", "aloof", "lazy"]),
    ("gushing", &["cheerful", "sociable", "romantic", "playful", "kind", "foodie"]),
    ("dry", &["bookish", "sharp_minded", "geeky", "night_owl", "vain", "easygoing"]),
    ("anxious", &["anxious", "perfectionist", "prickly", "jealous", "forgetful"]),
    ("grumpy", &["gloomy", "hot_headed", "bored_by_books", "homebody"]),
    ("dreamy", &["dreamy", "creative", "musical", "curious"]),
    ("practical", &["handy", "tidy", "frugal", "active", "outdoorsy", "green_fingered", "ambitious", "early_bird", "family_minded", "bold"]),
    ("child", &[]),
];

impl World {
    pub fn voice(&self, d: &Defs, pid: u32) -> &'static str {
        let p = self.p(pid);
        if p.stage <= Stage::Child {
            return "child";
        }
        let of = |t: &str| VOICES.iter().find(|v| v.1.contains(&t)).map(|v| v.0);
        p.traits.iter().find_map(|t| of(&d.traits[t.i()].id)).unwrap_or(["terse", "dry", "practical"][p.id as usize % 3])
    }

    /// Lines for a key: mostly those of one's own voice ("met~terse"), as long as there is a fresh one; then those of
    /// one's character ("met@shy"); then everybody's.
    fn own_lines<'a>(&self, d: &'a Defs, pid: u32, key: &str, dice: u32) -> Vec<&'a String> {
        let voice: Vec<&String> = d.texts.get(&format!("{key}~{}", self.voice(d, pid))).into_iter().flatten().collect();
        if !voice.is_empty() && (dice >> 8) % 5 < 4 && voice.iter().any(|l| !self.p(pid).said.contains(&mark(l))) {
            return voice;
        }
        let own: Vec<&String> = self.p(pid).traits.iter().filter_map(|t| d.texts.get(&format!("{key}@{}", d.traits[t.i()].id))).flatten().collect();
        let mut all: Vec<&String> = d.texts.get(key).into_iter().flatten().collect();
        // Of what anybody might write, few words suit some and loud ones others.
        let voice = self.voice(d, pid);
        let suits = |l: &str| match voice {
            "terse" => l.len() < 55,
            "gushing" => l.contains('!'),
            _ => !l.contains('!'),
        };
        if all.iter().filter(|l| suits(l) && !self.p(pid).said.contains(&mark(l))).count() > 1 {
            all.retain(|l| suits(l));
        }
        if !own.is_empty() && (all.is_empty() || dice % 5 < 2 && own.iter().any(|l| !self.p(pid).said.contains(&mark(l)))) {
            own
        } else {
            all
        }
    }

    /// A sentence from texts.json for tonight's diary. `key` without lines writes nothing.
    pub fn note(&mut self, d: &Defs, pid: u32, w: u8, key: &str, who: u32, what: &str) -> bool {
        let dice = self.rng.u32();
        if self.p(pid).stage <= Stage::Toddler || self.p(pid).regular.is_some() {
            return false;
        }
        let lines = self.own_lines(d, pid, &format!("note_{key}"), dice >> 8);
        let Some(l) = fresh(&lines, &mut self.pm(pid).said, PERSON, dice) else { return false };
        if l.contains("{you}") && self.people.get(who).is_none() {
            return false;
        }
        let text = crate::words::capitals(self.fill(d, pid, who, &l.replace("{what}", what)));
        if w >= 4 {
            self.enter(pid, w, text);
        } else {
            self.jot_about(pid, w, who, text);
        }
        true
    }

    /// Keep a sentence for the evening.
    pub fn jot(&mut self, pid: u32, w: u8, text: String) {
        self.jot_about(pid, w, 0, text);
    }

    fn jot_about(&mut self, pid: u32, w: u8, who: u32, text: String) {
        let t = self.tick;
        let Some(p) = self.people.get_mut(pid) else { return };
        if p.notes.iter().any(|n| n.text == text) {
            return;
        }
        p.notes.push(Note { t, w, text, who });
        if p.notes.len() > 16 {
            let i = (0..p.notes.len()).min_by_key(|i| (p.notes[*i].w, p.notes[*i].t)).unwrap();
            p.notes.remove(i);
        }
    }

    /// Bedtime, or at the latest two in the morning: the day in a few sentences.
    pub fn evenings(&mut self, d: &Defs) {
        let h = self.hour() as u32;
        if (3..20).contains(&h) {
            return;
        }
        let today = day(self.tick.saturating_sub(4 * TICKS_PER_HOUR)) + 1;
        for pid in self.people.iter().filter(|p| !p.dead && p.stage > Stage::Toddler && p.regular.is_none() && p.wrote < today && (p.asleep || h == 2)).map(|p| p.id).collect::<Vec<_>>() {
            self.close_day(d, pid);
            self.pm(pid).wrote = today;
        }
    }

    fn close_day(&mut self, d: &Defs, pid: u32) {
        let (r, r2, r3) = (self.rng.u32(), self.rng.u32(), self.rng.u32());
        let mut notes = std::mem::take(&mut self.pm(pid).notes);
        // The two or three things that mattered most, in the order they happened.
        notes.sort_by_key(|n| (std::cmp::Reverse(n.w), mark(&n.text)));
        // One sentence about each person is enough, unless the day was really about them.
        let mut seen: Vec<u32> = vec![];
        notes.retain(|n| {
            let twice = n.who != 0 && seen.contains(&n.who) && n.w < 3;
            seen.push(n.who);
            !twice
        });
        let room = if notes.first().is_some_and(|n| n.w >= 3) { 3 } else { 2 + (r % 3 == 0) as usize };
        notes.truncate(room);
        notes.sort_by_key(|n| n.t);
        let w = notes.iter().map(|n| n.w).max().unwrap_or(1);
        let mut l: Vec<String> = vec![];
        let mut long = 0;
        for n in notes {
            if l.is_empty() || long + n.text.len() < 230 {
                long += n.text.len();
                l.push(n.text);
            }
        }
        // A quiet day is worth a line now and then.
        if l.is_empty() {
            if r % 100 < 45 {
                self.end_line(d, pid, "day_quiet", 0, r2, &mut l);
            }
            if l.is_empty() {
                return;
            }
        } else {
            match r2 % 10 {
                0..=2 if !self.love_line(d, pid, r3, &mut l) => self.end_line(d, pid, "day_end", 0, r3, &mut l),
                3..=5 => {
                    let mood = &d.moods[self.p(pid).mood.i()];
                    let key = match mood.feel.as_str() {
                        "good" | "bad" if r % 5 < 3 => format!("day_{}", mood.feel),
                        _ => format!("day_{}", mood.id),
                    };
                    self.end_line(d, pid, &key, 0, r3, &mut l);
                }
                6 => self.end_line(d, pid, "day_end", 0, r3, &mut l),
                _ => {}
            }
        }
        self.enter(pid, w, l.join(" "));
    }

    fn end_line(&mut self, d: &Defs, pid: u32, key: &str, who: u32, dice: u32, l: &mut Vec<String>) {
        let lines = self.own_lines(d, pid, key, dice >> 8);
        if let Some(x) = fresh(&lines, &mut self.pm(pid).said, PERSON, dice) {
            l.push(self.fill(d, pid, who, x));
        }
    }

    /// Whoever was on their mind today.
    fn love_line(&mut self, d: &Defs, pid: u32, dice: u32, l: &mut Vec<String>) -> bool {
        let t = self.tick;
        let mut best: Option<(f32, u32, &str)> = None;
        for r in self.rels.iter().filter(|r| (r.a == pid || r.b == pid) && t - r.last.min(t) < 14_400) {
            let q = if r.a == pid { r.b } else { r.a };
            if self.people.get(q).is_none_or(|q| q.dead) {
                continue;
            }
            let (key, x) = if self.p(pid).partner == q {
                if r.romance > 55.0 { ("day_love_partner", 1.5) } else if r.romance < 30.0 { ("day_love_cold", 1.6) } else { continue }
            } else if r.romance > 24.0 && self.both_grown(pid, q) {
                ("day_love_new", r.romance / 30.0)
            } else if r.friend < -30.0 {
                ("day_rival", -r.friend / 60.0)
            } else {
                continue;
            };
            if best.is_none_or(|b| x > b.0) {
                best = Some((x, q, key));
            }
        }
        let Some((_, q, key)) = best else { return false };
        let n = l.len();
        self.end_line(d, pid, key, q, dice, l);
        l.len() > n
    }

    /// What is said: the line of the social, one from texts.json for it, or one that only this character would say.
    /// Always worked out, watched or not, so that watching changes nothing.
    pub fn pick_line(&mut self, d: &Defs, me: u32, to: u32, usual: &[String], keys: &[String], dice: u32) -> String {
        let own: Vec<&String> = self.p(me).traits.iter().flat_map(|t| keys.iter().filter_map(|k| d.texts.get(&format!("{k}@{}", d.traits[t.i()].id)))).flatten().collect();
        let all: Vec<&String> = usual.iter().chain(keys.iter().filter_map(|k| d.texts.get(k)).flatten()).collect();
        let used = &mut self.rel_mut(me, to).said;
        let mine = !own.is_empty() && (dice >> 16) % 5 < 2 && own.iter().any(|l| !used.contains(&mark(l)));
        fresh(if mine || all.is_empty() { &own } else { &all }, used, PAIR, dice).unwrap_or("...").to_string()
    }
}

/// The name of a dish in the middle of a sentence: small, but Sunday stays Sunday.
pub fn as_dish(name: &str) -> String {
    let low = name.to_lowercase();
    DAY_NAMES.iter().fold(low, |s, day| s.replace(&day.to_lowercase(), day))
}

/// "a dish washer", "the one who folds the chairs", "the mayor": a career title in the middle of a sentence.
pub fn as_job(title: &str) -> String {
    let first = title.split(' ').next().unwrap_or("");
    let low = |s: &str| {
        let mut c = s.chars();
        c.next().map(|x| x.to_lowercase().collect::<String>() + c.as_str()).unwrap_or_default()
    };
    let t = low(title);
    match first {
        "The" => t,
        "On" => format!("somebody {t}"),
        _ if first.ends_with("'s") => t,
        "Has" | "Folds" | "Holds" | "Finds" | "Warms" | "Owns" | "Built" | "Cannot" | "Writes" => format!("the one who {t}"),
        "Mayor" | "Head" | "Chief" | "Keeper" | "Owner" | "Name" | "Final" | "Voice" | "Two" | "Five" | "Boss" | "Inspector" => format!("the {t}"),
        _ if t.starts_with(['a', 'e', 'i', 'o', 'u']) => format!("an {t}"),
        _ => format!("a {t}"),
    }
}
