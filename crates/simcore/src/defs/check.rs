//! What the shape of a file cannot tell: numbers nobody would mean, words nobody knows, people tied to nobody.
//! Every rule is one line of a table: file, place in the entry, what is allowed there.
use super::*;
use crate::keys::*;
use crate::share::CastFile;
use crate::state::Bond;
use crate::worldfile::{HomeFile, LotFile, PersonFile, TieFile, TownTie};
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

enum R {
    /// From, to.
    Num(f64, f64),
    /// The same, but whole numbers only.
    Whole(f64, f64),
    /// [low, high]: the second not below the first.
    Pair,
    /// One of these words; "" is always allowed where a word may be left out.
    Word(&'static [&'static str]),
    /// The names on the left side of a { }.
    Keys(&'static [&'static str]),
    /// A kind of place from venues.json.
    Venue,
    VenueKeys,
    /// A skill from skills.json, or "all".
    SkillKeys,
    /// A list with something in it.
    Filled,
    /// A key of texts.json.
    Text,
    /// What a party goal counts.
    Hit,
}
use R::*;

const TONES: &[&str] = &["friendly", "funny", "deep", "mean", "romantic", "family", "kid"];
const TONES_ANY: &[&str] = &["friendly", "funny", "deep", "mean", "romantic", "family", "kid", "any", "all"];
const STAGES: &[&str] = &["baby", "toddler", "child", "teen", "young_adult", "adult", "elder"];
const PIECES: &[&str] = &["painting", "novel", "song", "program", "homework"];
const STATS: &[&str] = &["comfort", "decor", "reliability", "energy", "fun", "skill", "food", "cook", "clean"];
const FEEL: &[&str] = &["good", "bad", "even"];
const SEASON: &[&str] = &["spring", "summer", "autumn", "winter"];
/// Factors: 0 = never, 1 = as usual.
const X: R = Num(0.0, 100.0);
const HOUR: R = Num(0.0, 24.0);
const DAY: R = Whole(0.0, 6.0);
const LEVEL: R = Whole(0.0, 10.0);
const PART: R = Num(0.0, 1.0);
const MONEY: R = Whole(0.0, 1_000_000.0);

const RULES: &[(&str, &str, R)] = &[
    ("activities", "stale", Num(0.0, 1_000.0)),
    ("activities", "effort", X),
    ("ambitions", "ages", Filled),
    ("ambitions", "traits.*", X),
    ("ambitions", "tiers", Filled),
    ("ambitions", "tiers.*.goals", Filled),
    ("ambitions", "tiers.*.sparks", MONEY),
    ("anims", "seconds", Num(0.05, 600.0)),
    ("careers", "kind", Word(&["adult", "teen", "school"])),
    ("careers", "venue", Venue),
    ("careers", "task.minutes", Num(1.0, 600.0)),
    ("careers", "likes.*", X),
    ("careers", "ranks.*.pay", Num(0.0, 10_000.0)),
    ("careers", "ranks.*.hours.*", HOUR),
    ("careers", "ranks.*.days", Filled),
    ("careers", "ranks.*.days.*", DAY),
    ("careers", "ranks.*.needs.*", Whole(1.0, 10.0)),
    ("careers", "shifts.*.hours.*", HOUR),
    ("careers", "shifts.*.days", Filled),
    ("careers", "shifts.*.days.*", DAY),
    ("clubs", "at", Venue),
    ("clubs", "day", DAY),
    ("clubs", "from", HOUR),
    ("clubs", "hours", Num(0.5, 12.0)),
    ("clubs", "times", Num(1.0, 100.0)),
    ("clubs", "boost.*", X),
    ("clubs", "tones", Keys(TONES)),
    ("clubs", "tones.*", X),
    ("clubs", "traits.*", X),
    ("fears", "from.*", PART),
    ("fears", "traits.*", X),
    ("fears", "activities.*", X),
    ("fears", "interactions.*", X),
    ("feelings", "days", Num(0.01, 1_000.0)),
    ("feelings", "accept", Num(-1.0, 1.0)),
    ("feelings", "seek", Num(-5.0, 5.0)),
    ("feelings", "tones", Keys(TONES)),
    ("feelings", "tones.*", X),
    ("feelings", "lines", Keys(TONES)),
    ("finds", "kind", Word(&["fish", "crop", "find", "secret"])),
    ("finds", "worth", MONEY),
    ("finds", "weight", Num(0.0, 1_000.0)),
    ("finds", "level", LEVEL),
    ("finds", "hours.*", HOUR),
    ("finds", "size", Pair),
    ("finds", "size.*", Num(0.001, 1_000.0)),
    ("finds", "seasons.*", Word(SEASON)),
    ("finds", "days", Num(0.0, 100.0)),
    ("interactions", "steps", Filled),
    ("interactions", "ages", Filled),
    ("interactions", "steps.**.p", PART),
    ("interactions", "steps.**.minutes", Pair),
    ("interactions", "steps.**.minutes.*", Num(0.0, 1_440.0)),
    ("interactions", "steps.**.per_hour.*", Num(-10_000.0, 10_000.0)),
    ("interactions", "steps.**.until.*", Num(0.0, 100.0)),
    ("interactions", "steps.**.skill.*", X),
    ("interactions", "steps.**.near", Num(0.1, 20.0)),
    ("interactions", "steps.**.times", Num(0.1, 100.0)),
    ("interactions", "steps.**.amount", Num(-100_000.0, 100_000.0)),
    ("interactions", "steps.**.wait", Num(0.0, 1_440.0)),
    ("interactions", "steps.**.stat", Word(STATS)),
    ("interactions", "steps.**.piece", Word(PIECES)),
    ("interactions", "steps.**.recipe", Word(&["chop", "cook"])),
    ("interactions", "steps.**.who", Word(&["me", "target", "room", "home"])),
    ("interactions", "steps.**.to", Word(&["near", "indoors", "outdoors", "gate"])),
    ("interactions", "steps.**.set", Word(&["everyday", "work", "bath", "towel", "sport", "formal", "swim", "sleep"])),
    ("interactions", "steps.**.line", Text),
    ("interactions", "steps.**.weight", Whole(0.0, 5.0)),
    ("interactions", "roles.*.within", Num(0.0, 1_000.0)),
    ("interactions", "roles.*.best", Word(STATS)),
    ("interactions", "auto.base", Num(0.0, 10.0)),
    ("interactions", "auto.offers.*", Num(-100.0, 100.0)),
    ("interactions", "auto.for_them.*", Num(0.0, 100.0)),
    ("interactions", "auto.only_below.*", Num(0.0, 100.0)),
    ("interactions", "auto.hours.*.0", HOUR),
    ("interactions", "auto.hours.*.1", HOUR),
    ("interactions", "auto.hours.*.2", X),
    ("interactions", "auto.moods.*", X),
    ("interactions", "auto.traits.*", X),
    ("interactions", "auto.stages.*", X),
    ("interactions", "auto.cooldown", Num(0.0, 1_000_000.0)),
    ("interactions", "auto.limit", Whole(0.0, 8.0)),
    ("items", "spoils", Num(0.0, 10_000.0)),
    ("items", "spoils_cold", Num(0.0, 10_000.0)),
    ("items", "mess", Num(0.0, 100.0)),
    ("items", "stack", Whole(1.0, 50.0)),
    ("items", "gives.*", Num(-100.0, 100.0)),
    ("lot_traits", "skills", SkillKeys),
    ("lot_traits", "skills.*", X),
    ("lot_traits", "charm", Keys(TONES_ANY)),
    ("lot_traits", "charm.*", Num(-1.0, 1.0)),
    ("lot_traits", "bills", X),
    ("lot_traits", "ghosts", X),
    ("lot_traits", "growth", X),
    ("lot_traits", "wear", X),
    ("lot_traits", "quality", Num(-100.0, 100.0)),
    ("moodlets", "strength", Num(0.0, 20.0)),
    ("moodlets", "hours", Num(0.0, 10_000.0)),
    ("moodlets", "diary", Whole(0.0, 5.0)),
    ("moods", "feel", Word(FEEL)),
    ("moods", "weight", X),
    ("moods", "skills", SkillKeys),
    ("moods", "skills.*", X),
    ("moods", "tones", Keys(TONES)),
    ("moods", "tones.*", Num(-1.0, 1.0)),
    ("needs", "per_hour", Num(0.0, 100.0)),
    ("needs", "asleep", Num(0.0, 100.0)),
    ("needs", "stages", Keys(STAGES)),
    ("needs", "stages.*", X),
    ("needs", "bands.*.below", Num(0.0, 100.0)),
    ("needs", "weight", X),
    ("objects", "price", MONEY),
    ("objects", "size.*", Num(0.005, 40.0)),
    ("objects", "stats.*", Num(0.0, 10.0)),
    ("objects", "tags", Filled),
    ("objects", "mount", Num(0.0, 3.0)),
    ("parties", "cost", MONEY),
    ("parties", "costs", VenueKeys),
    ("parties", "costs.*", MONEY),
    ("parties", "hours", Num(0.5, 24.0)),
    ("parties", "guests", Pair),
    ("parties", "guests.*", Whole(0.0, 60.0)),
    ("parties", "where", Filled),
    ("parties", "where.*", Venue),
    ("parties", "from.*", HOUR),
    ("parties", "needs", Word(&["birthday", "engaged", "date", "club"])),
    ("parties", "boost.*", X),
    ("parties", "tones", Keys(TONES)),
    ("parties", "tones.*", X),
    ("parties", "goals", Filled),
    ("parties", "goals.*.hit", Hit),
    ("parties", "goals.*.need", Num(0.1, 1_000.0)),
    ("parties", "goals.*.points", Num(0.0, 100.0)),
    ("parties", "tiers", Filled),
    ("parties", "tiers.*.score", Num(0.0, 100.0)),
    ("perks", "cost", MONEY),
    ("perks", "traits.*", X),
    ("perks", "decay.*", X),
    ("perks", "skills", SkillKeys),
    ("perks", "skills.*", X),
    ("perks", "moods", Keys(FEEL)),
    ("perks", "moods.*", X),
    ("perks", "charm", Keys(TONES_ANY)),
    ("perks", "charm.*", Num(-1.0, 1.0)),
    ("perks", "earn", X),
    ("perks", "bills", X),
    ("perks", "burn", X),
    ("perks", "luck", X),
    ("recipes", "level", LEVEL),
    ("recipes", "cost", MONEY),
    ("recipes", "filling", Num(1.0, 100.0)),
    ("recipes", "chop", Num(0.0, 1_000.0)),
    ("recipes", "cook", Num(0.0, 1_000.0)),
    ("recipes", "meals.*", Word(&["breakfast", "lunch", "dinner"])),
    ("socials", "tone", Word(TONES)),
    ("socials", "chance", PART),
    ("socials", "weight", X),
    ("socials", "cooldown", Num(0.0, 100_000.0)),
    ("socials", "traits.*", X),
    ("socials", "moods.*", X),
    ("socials", "ages", Filled),
    ("socials", "to", Filled),
    ("socials", "lines", Filled),
    ("socials", "good.friend", Num(-100.0, 100.0)),
    ("socials", "bad.friend", Num(-100.0, 100.0)),
    ("socials", "good.romance", Num(-100.0, 100.0)),
    ("socials", "bad.romance", Num(-100.0, 100.0)),
    ("stages", "days", Num(0.1, 10_000.0)),
    ("stages", "height", Num(0.2, 3.0)),
    ("stages", "walk", Num(0.0, 10.0)),
    ("stages", "traits", Whole(0.0, 10.0)),
    ("surfaces", "kind", Word(&["floor", "wall"])),
    ("surfaces", "price", MONEY),
    ("traits", "decay.*", X),
    ("traits", "activities.*", X),
    ("traits", "interactions.*", X),
    ("traits", "skills.*", X),
    ("traits", "moods.*", X),
    ("traits", "says", Keys(TONES_ANY)),
    ("traits", "says.*", X),
    ("traits", "hears", Keys(TONES_ANY)),
    ("traits", "hears.*", Num(-1.0, 1.0)),
    ("traits", "whims.*.per_day", Num(0.0, 100.0)),
    ("traits", "after.*.chance", PART),
    ("traits", "during", Keys(&["outdoors", "indoors", "crowd", "alone", "messy_room", "lovely_room", "night"])),
    ("traits", "bedtime", Num(-8.0, 8.0)),
    ("traits", "tidy", Num(-1.0, 1.0)),
    ("traits", "work", Num(-20.0, 20.0)),
    ("upgrades", "tags", Filled),
    ("upgrades", "level", LEVEL),
    ("upgrades", "wear", X),
    ("upgrades", "dirt", X),
    ("upgrades", "stat", Num(-10.0, 10.0)),
    ("venues", "hours.*", HOUR),
    ("venues", "days.*", DAY),
    ("venues", "staff", Whole(0.0, 50.0)),
    ("venues", "stay", Pair),
    ("venues", "stay.*", Num(0.0, 1_440.0)),
    ("venues", "offers.*", Num(0.0, 100.0)),
    ("venues", "base", X),
    ("venues", "when.*.0", HOUR),
    ("venues", "when.*.1", HOUR),
    ("venues", "when.*.2", X),
    ("venues", "traits.*", X),
    ("venues", "stages.*", X),
    ("venues", "menu.*.price", MONEY),
    ("venues", "menu.*.pantry", MONEY),
    ("wants", "sparks", MONEY),
    ("wants", "weight", X),
    ("wants", "traits.*", X),
];

/// Conditions and goals stand in many files and look the same everywhere.
const EVERYWHERE: &[(&str, &str, R)] = &[
    ("skill", "min", LEVEL),
    ("their_skill", "min", LEVEL),
    ("need", "min", Num(0.0, 100.0)),
    ("need", "max", Num(0.0, 100.0)),
    ("their_need", "min", Num(0.0, 100.0)),
    ("their_need", "max", Num(0.0, 100.0)),
    ("friend", "min", Num(-100.0, 100.0)),
    ("friend", "max", Num(-100.0, 100.0)),
    ("romance", "min", Num(-100.0, 100.0)),
    ("romance", "max", Num(-100.0, 100.0)),
    ("hour", "from", HOUR),
    ("hour", "to", HOUR),
    ("season", "any.*", Word(SEASON)),
    ("do", "times", Whole(1.0, 10_000.0)),
    ("say", "times", Whole(1.0, 10_000.0)),
    ("say", "tone", Word(TONES)),
    ("level", "level", Whole(1.0, 10.0)),
    ("befriend", "value", Num(1.0, 100.0)),
    ("friends", "value", Num(1.0, 100.0)),
    ("rank", "rank", Whole(1.0, 10.0)),
    ("party", "tier", Whole(1.0, 3.0)),
    ("make", "piece", Word(PIECES)),
    ("make", "quality", Num(0.0, 100.0)),
    ("collect", "what", Word(&["fish", "crop", "find", "secret"])),
];

/// Tags the code itself asks for, and those that only describe a thing for the catalogue and the pictures.
const TAGS: &[&str] = &[
    "bed", "double", "child_only", "crib", "decor", "rug", "curtains", "gym", "door", "outdoor", "dollhouse", "counter_corner", "island", "cabinet", "oven", "microwave", "arch",
    "window", "stairs", "tree", "bush", "fence", "dining", "stool", "armchair", "sofa", "dresser", "smoke_alarm", "coffee_table", "side_table", "tv_stand", "prep", "drink", "paper",
    "present",
];
const TUNING: &[&str] = &[
    "bill_rate", "commute_minutes", "eat_minutes", "estate_most", "estate_share", "fox", "funeral_cost", "plan_days", "power_days", "pregnancy_days", "room_lovely", "room_messy",
    "starve_hours", "water_days",
];
/// Words in braces that some part of the game fills in.
const BLANKS: &[&str] = &[
    "", "me", "you", "who", "they", "them", "their", "topic", "thing", "dish", "place", "animal", "job", "day", "otherday", "what", "n", "cause",
];
const FILES: &[&str] = &[
    "activities", "ambitions", "anims", "careers", "casts", "clubs", "fears", "feelings", "finds", "interactions", "items", "lot_traits", "lots", "moodlets", "moods", "names", "needs",
    "objects", "parties", "perks", "recipes", "replays", "skills", "socials", "stages", "surfaces", "texts", "traits", "tuning", "upgrades", "venues", "wants", "worlds",
];

pub(super) type List<'a> = [(String, &'a Value)];

/// The parts of `v` a path leads to: "ranks.*.days.*"; "**" = at any depth.
fn reach<'a>(v: &'a Value, path: &[&str], at: String, out: &mut Vec<(String, &'a Value)>) {
    let Some((head, rest)) = path.split_first() else {
        out.push((at, v));
        return;
    };
    let dot = |k: &str| if at.is_empty() { k.to_string() } else { format!("{at}.{k}") };
    if *head == "**" {
        reach(v, rest, at.clone(), out);
    }
    match v {
        Value::Object(m) if matches!(*head, "*" | "**") => m.iter().for_each(|(k, x)| reach(x, if *head == "*" { rest } else { path }, dot(k), out)),
        Value::Array(l) if matches!(*head, "*" | "**") => l.iter().enumerate().for_each(|(i, x)| reach(x, if *head == "*" { rest } else { path }, format!("{at}[{i}]"), out)),
        Value::Object(m) => {
            if let Some(x) = m.get(*head) {
                reach(x, rest, dot(head), out);
            }
        }
        Value::Array(l) => {
            if let Some((i, x)) = head.parse::<usize>().ok().and_then(|i| Some((i, l.get(i)?))) {
                reach(x, rest, format!("{at}[{i}]"), out);
            }
        }
        _ => {}
    }
}

fn hint<'a>(word: &str, known: impl Iterator<Item = &'a str>) -> String {
    let mut ix = Index::default();
    known.filter(|k| !k.is_empty()).for_each(|k| {
        ix.add(k);
    });
    match ix.nearest(word) {
        Some(n) => format!(" (did you mean \"{n}\"?)"),
        None if ix.len() <= 12 => format!(" (possible: {})", ix.names.join(", ")),
        None => String::new(),
    }
}

/// Names from other files that rules look up.
struct Known<'a> {
    venues: Vec<&'a str>,
    skills: Vec<&'a str>,
    texts: Vec<&'a str>,
    socials: Vec<&'a str>,
    activities: Vec<&'a str>,
    interactions: Vec<&'a str>,
}

fn ids<'a>(l: &List<'a>) -> Vec<&'a str> {
    l.iter().filter_map(|x| x.1["id"].as_str()).collect()
}

fn judge(r: &R, v: &Value, k: &Known) -> Result<(), String> {
    let word = |w: &str, what: &str, known: &mut dyn Iterator<Item = &str>| {
        let l: Vec<&str> = known.collect();
        if w.is_empty() || l.contains(&w) { Ok(()) } else { Err(format!("there is no {what} called \"{w}\"{}", hint(w, l.into_iter()))) }
    };
    let keys = |what: &str, known: &[&str]| {
        for w in v.as_object().into_iter().flat_map(|m| m.keys()) {
            word(w, what, &mut known.iter().copied())?;
        }
        Ok(())
    };
    match r {
        Num(a, b) | Whole(a, b) => {
            let Some(x) = v.as_f64() else { return Ok(()) };
            if x < *a || x > *b {
                let ends = if *b >= 1_000.0 && *a == 0.0 { "it cannot be below 0, nor that large".to_string() } else { format!("it has to be between {a} and {b}") };
                return Err(format!("is {x}; {ends}"));
            }
            if matches!(r, Whole(..)) && x.fract() != 0.0 {
                return Err(format!("is {x}; it has to be a whole number"));
            }
            Ok(())
        }
        Pair => match v.as_array().map(|l| (l.first().and_then(|x| x.as_f64()), l.get(1).and_then(|x| x.as_f64()))) {
            Some((Some(a), Some(b))) if a > b => Err(format!("is [{a}, {b}]: the smaller number comes first")),
            _ => Ok(()),
        },
        Word(l) => match v.as_str() {
            Some(w) => {
                let w = if std::ptr::eq(*l, SEASON) { w.to_lowercase() } else { w.to_string() };
                word(&w, "such word", &mut l.iter().copied()).map_err(|e: String| e.replace("there is no such word called", "cannot be"))
            }
            None => Ok(()),
        },
        Keys(l) => keys("such name", l).map_err(|e: String| e.replace("there is no such name called", "nothing here is called")),
        Venue => word(v.as_str().unwrap_or(""), "kind of place", &mut k.venues.iter().copied()),
        VenueKeys => keys("kind of place", &k.venues),
        SkillKeys => keys("skill", &k.skills),
        Filled => match v.as_array() {
            Some(l) if l.is_empty() => Err("is empty; it needs at least one entry".into()),
            _ => Ok(()),
        },
        Text => word(v.as_str().unwrap_or(""), "list in texts.json", &mut k.texts.iter().copied()),
        Hit => {
            let w = v.as_str().unwrap_or("");
            match w.split_once(':') {
                Some(("tone", t)) => word(t, "tone", &mut TONES.iter().copied()),
                Some(("act", a)) => word(a, "activity or interaction", &mut k.activities.iter().chain(&k.interactions).copied()),
                _ if w.is_empty() => Err("is empty; say what counts".into()),
                _ => word(w, "thing to count", &mut ["arrive", "talk", "eat", "together", "kiss", "gift", "candles", "vows"].into_iter()),
            }
        }
    }
}

/// Everything wrong in the tables of data/, as sentences: file, entry, field.
pub(super) fn tables(lists: &BTreeMap<&str, &List>, texts: Option<&Value>, tuning: Option<&Value>, files: &[&String], e: &mut Vec<String>) {
    let empty: Vec<(String, &Value)> = vec![];
    let list = |k: &str| lists.get(k).copied().unwrap_or(&empty);
    let mut known = Known {
        venues: ids(list("venues")),
        skills: ids(list("skills")),
        texts: texts.and_then(|t| t.as_object()).map(|m| m.keys().map(|k| k.as_str()).collect()).unwrap_or_default(),
        socials: ids(list("socials")),
        activities: ids(list("activities")),
        interactions: ids(list("interactions")),
    };
    known.venues.extend(["home", "out_of_town"]);
    known.skills.push("all");
    for f in files {
        let first = f.split('/').next().unwrap_or("").trim_end_matches(".json");
        if first != "world" && !FILES.contains(&first) {
            e.push(format!("{f}: the game does not read a file of that name{}", hint(first, FILES.iter().copied())));
        }
    }
    for (kind, path, rule) in RULES {
        let parts: Vec<&str> = path.split('.').collect();
        for (file, v) in list(kind) {
            let mut l = vec![];
            reach(v, &parts, String::new(), &mut l);
            for (at, x) in l {
                if let Err(why) = judge(rule, x, &known) {
                    e.push(format!("{file} > {} > {at}: {why}", name_of(v)));
                }
            }
        }
    }
    for (_, l) in lists.iter() {
        for (file, v) in l.iter() {
            let mut all = vec![];
            reach(v, &["**"], String::new(), &mut all);
            for (at, x) in all {
                for (kind, field, rule) in EVERYWHERE {
                    // Conditions name themselves with "if", goals with "kind", but only inside something.
                    let me = x.get("if").or(x.get("kind").filter(|_| !at.is_empty())).and_then(|k| k.as_str());
                    if me != Some(kind) {
                        continue;
                    }
                    let mut l = vec![];
                    reach(x, &field.split('.').collect::<Vec<_>>(), at.clone(), &mut l);
                    for (at, y) in l {
                        if let Err(why) = judge(rule, y, &known) {
                            e.push(format!("{file} > {} > {at}: {why}", name_of(v)));
                        }
                    }
                }
                if let Value::String(s) = x {
                    blanks(s, &format!("{file} > {} > {at}", name_of(v)), e);
                }
            }
        }
    }
    kinds_of_food(list("recipes"), list("interactions"), e);
    loose_tags(lists, e);
    for (file, v) in list("interactions") {
        let mut l = vec![];
        reach(v, &["steps", "**"], String::new(), &mut l);
        for (at, x) in l {
            let branch = |k: &str| x.get(k).and_then(|b| b.as_array()).is_none_or(|b| b.is_empty());
            if matches!(x["do"].as_str(), Some("if" | "chance")) && branch("then") && branch("else") {
                e.push(format!("{file} > {} > {at}: neither \"then\" nor \"else\" has a step in it", name_of(v)));
            }
            if x["do"] == "call" && !crate::hooks::CALLS.contains(&x["name"].as_str().unwrap_or("")) {
                let w = x["name"].as_str().unwrap_or("");
                e.push(format!("{file} > {} > {at}: there is no call named \"{w}\"{}", name_of(v), hint(w, crate::hooks::CALLS.iter().copied())));
            }
        }
    }
    for (file, v) in list("parties") {
        let points: f64 = v["goals"].as_array().into_iter().flatten().filter_map(|g| g["points"].as_f64()).sum();
        if points != 100.0 && v["goals"].is_array() {
            e.push(format!("{file} > {} > goals: the points add up to {points}, not to 100", name_of(v)));
        }
    }
    for (k, v) in texts.and_then(|t| t.as_object()).into_iter().flatten() {
        if v.as_array().is_some_and(|l| l.is_empty()) {
            e.push(format!("texts.json > {k}: is empty; it needs at least one line"));
        }
        if let Some((_, voice)) = k.split_once('~') {
            let voices = crate::diary::VOICES.iter().map(|v| v.0);
            if !voices.clone().any(|v| v == voice) {
                e.push(format!("texts.json > {k}: nobody writes in a voice called \"{voice}\"{}", hint(voice, voices)));
            }
        }
        for s in v.as_array().into_iter().flatten().filter_map(|x| x.as_str()) {
            blanks(s, &format!("texts.json > {k}"), e);
        }
        for p in ["yes_", "no_", "say_"] {
            let of = k.strip_prefix(p).map(|x| x.split('@').next().unwrap_or(""));
            if let Some(s) = of.filter(|s| !known.socials.contains(s) && !TONES.contains(s)) {
                e.push(format!("texts.json > {k}: there is no social action or tone called \"{s}\"{}", hint(s, known.socials.iter().chain(TONES).copied())));
            }
        }
    }
    for (k, v) in tuning.and_then(|t| t.as_object()).into_iter().flatten() {
        if !TUNING.contains(&k.as_str()) {
            e.push(format!("tuning.json > {k}: nothing in the game asks for that{}", hint(k, TUNING.iter().copied())));
        } else if v.as_f64().is_some_and(|x| x < 0.0) {
            e.push(format!("tuning.json > {k}: is {v}; it cannot be below 0"));
        }
    }
}

fn name_of(v: &Value) -> &str {
    v["id"].as_str().unwrap_or("?")
}

fn blanks(s: &str, at: &str, e: &mut Vec<String>) {
    for part in s.split('{').skip(1) {
        let word = part.split('}').next().unwrap_or("");
        if !part.contains('}') || !BLANKS.contains(&word) {
            e.push(format!("{at}: nobody fills in {{{word}}}{}", hint(word, BLANKS.iter().copied())));
        }
    }
}

/// A recipe nobody can choose is a mistake in its kind.
fn kinds_of_food(recipes: &List, acts: &List, e: &mut Vec<String>) {
    let kinds: BTreeSet<&str> = acts.iter().filter_map(|a| a.1["choices"].as_str()?.strip_prefix("recipe:")).collect();
    for (file, r) in recipes {
        let k = r["kind"].as_str().unwrap_or("");
        if !kinds.contains(k) {
            e.push(format!("{file} > {} > kind: nobody can cook a \"{k}\"{}", name_of(r), hint(k, kinds.iter().copied())));
        }
    }
}

/// A tag that nothing asks for does nothing: most likely it is misspelt.
fn loose_tags(lists: &BTreeMap<&str, &List>, e: &mut Vec<String>) {
    fn words<'a>(v: &'a Value, key: &str, out: &mut BTreeSet<&'a str>) {
        match v {
            Value::Object(m) => m.iter().for_each(|(k, x)| words(x, k, out)),
            Value::Array(l) => l.iter().for_each(|x| words(x, key, out)),
            Value::String(s) if matches!(key, "tag" | "tags" | "more" | "item" | "stations" | "private") => {
                out.insert(s);
            }
            _ => {}
        }
    }
    let mut asked: BTreeSet<&str> = TAGS.iter().copied().collect();
    for k in ["interactions", "wants", "ambitions", "upgrades", "careers", "venues", "socials"] {
        lists.get(k).into_iter().flat_map(|l| l.iter()).for_each(|(_, v)| words(v, "", &mut asked));
    }
    for (file, v) in ["objects", "items"].iter().filter_map(|k| lists.get(k)).flat_map(|l| l.iter()) {
        for t in v["tags"].as_array().into_iter().flatten().filter_map(|t| t.as_str()) {
            if !asked.contains(t) {
                e.push(format!("{file} > {} > tags: nothing in the game asks for \"{t}\", so it would do nothing{}", name_of(v), hint(t, asked.iter().copied())));
            }
        }
    }
}

/// Read one part of a cast or a lot; all names that are missing are told, not only the first.
fn part<T: DeserializeOwned>(v: &Value, at: &str, e: &mut Vec<String>) -> Option<T> {
    take_missing();
    let r = serde_json::from_value::<T>(v.clone());
    e.extend(take_missing().into_iter().map(|m| format!("{at}: {m}")));
    r.map_err(|x| e.push(format!("{at}: {x}"))).ok()
}

impl Defs {
    /// Blueprints and casts are read only when somebody asks for them; here they are read once to see whether they can be.
    pub(super) fn guests(&self, lots: &List, casts: &List, worlds: &[&Value], e: &mut Vec<String>) {
        for (file, l) in lots {
            let at = format!("{file} > {}", name_of(l));
            if let Some(f) = part::<LotFile>(l, &at, e) {
                if let Err(why) = crate::share::sound(&f) {
                    e.push(format!("{at}: {why}"));
                }
                if f.kind != "home" && !f.kind.is_empty() && self.venue(&f.kind).is_none() {
                    e.push(format!("{at} > kind: there is no kind of place called \"{}\"{}", f.kind, hint(&f.kind, self.venues.iter().map(|v| v.id.as_str()).chain(["home"]))));
                }
            }
        }
        // Whoever lives in a town of ours may be named in a tie.
        let mut town: BTreeSet<String> = BTreeSet::new();
        for p in worlds.iter().flat_map(|w| w["households"].as_array().into_iter().flatten()).flat_map(|h| h["people"].as_array().into_iter().flatten()) {
            known_as(p, &mut town);
        }
        for w in worlds {
            let mut here = BTreeSet::new();
            for h in w["households"].as_array().into_iter().flatten() {
                self.guest_home(h, &format!("worlds > {}", name_of(w)), &mut here, e);
            }
        }
        for (file, c) in casts {
            let at = format!("{file} > {}", name_of(c));
            let mut shell: Value = (*c).clone();
            let (homes, ties) = (shell["households"].take(), shell["ties"].take());
            if let Some(m) = shell.as_object_mut() {
                m.remove("households");
                m.remove("ties");
            }
            part::<CastFile>(&shell, &at, e);
            let mut here = BTreeSet::new();
            if homes.as_array().is_none_or(|h| h.is_empty()) {
                e.push(format!("{at}: \"households\" is empty; there is nobody in this cast"));
            }
            for h in homes.as_array().into_iter().flatten() {
                self.guest_home(h, &at, &mut here, e);
            }
            for t in ties.as_array().into_iter().flatten() {
                let at = format!("{at} > ties > {}", t["between"]);
                let Some(t) = part::<TownTie>(t, &at, e) else { continue };
                for k in t.between.iter().filter(|k| !here.contains(*k) && !town.contains(*k)) {
                    e.push(format!("{at}: nobody is called \"{k}\", neither in this cast nor in a town{}", hint(k, here.iter().chain(&town).map(|x| x.as_str()))));
                }
                feelings(t.friend, t.romance, &at, e);
            }
        }
    }

    fn guest_home(&self, h: &Value, cast: &str, here: &mut BTreeSet<String>, e: &mut Vec<String>) {
        let at = format!("{cast} > {}", h["name"].as_str().unwrap_or("a household without a name"));
        let mut shell = h.clone();
        let (people, ties) = (h["people"].as_array().cloned().unwrap_or_default(), h["ties"].as_array().cloned().unwrap_or_default());
        if let Some(m) = shell.as_object_mut() {
            m.remove("people");
            m.remove("ties");
        }
        let f = part::<HomeFile>(&shell, &at, e);
        if f.is_some_and(|f| !(0..=1_000_000).contains(&f.funds)) {
            e.push(format!("{at} > funds: is {}; it has to be between 0 and 1000000", h["funds"]));
        }
        if people.is_empty() || people.len() > 8 {
            e.push(format!("{at}: has {} people; one to eight can live in a home", people.len()));
        }
        let mut read = vec![];
        for p in &people {
            let at = format!("{at} > {}", p["first"].as_str().unwrap_or("somebody"));
            known_as(p, here);
            let p = part::<PersonFile>(p, &at, e);
            if let Some(p) = &p {
                self.guest(p, &at, e);
            }
            read.push(p);
        }
        for t in ties.iter().filter(|_| !people.is_empty()) {
            let at = format!("{at} > ties > {}", t["between"]);
            let Some(t) = part::<TieFile>(t, &at, e) else { continue };
            for i in t.between.iter().filter(|i| **i >= people.len()) {
                e.push(format!("{at}: there is no person {i}; the {} people here count from 0 to {}", people.len(), people.len().max(1) - 1));
            }
            if t.between[0] == t.between[1] {
                e.push(format!("{at}: both ends are the same person"));
            }
            let grown = t.between.iter().all(|i| read.get(*i).and_then(|p| p.as_ref()).is_none_or(|p| p.stage.grown()));
            if !grown && (t.romance > 0.0 || t.bond != Bond::None) {
                e.push(format!("{at}: love is for grown-ups"));
            }
            feelings(t.friend, t.romance, &at, e);
        }
    }

    fn guest(&self, p: &PersonFile, at: &str, e: &mut Vec<String>) {
        let stage = &self.stages[p.stage as usize];
        for n in [&p.first, &p.last] {
            if let Err(why) = crate::sane::name(n) {
                e.push(format!("{at}: {why}"));
            }
        }
        if p.first.trim().is_empty() {
            e.push(format!("{at}: needs a \"first\" name"));
        }
        for (field, l) in [("pronoun", std::slice::from_ref(&p.pronoun)), ("likes", p.likes.as_slice())] {
            for w in l.iter().filter(|w| !w.is_empty() && !["she", "he", "they"].contains(&w.as_str())) {
                e.push(format!("{at} > {field}: \"{w}\" is none of she, he, they"));
            }
        }
        if !(0.0..=stage.days).contains(&p.age) {
            e.push(format!("{at} > age: is {}; a {} is between 0 and {} days old", p.age, stage.name.to_lowercase(), stage.days));
        }
        if p.traits.len() > stage.traits {
            e.push(format!("{at} > traits: has {}; a {} has at most {}", p.traits.len(), stage.name.to_lowercase(), stage.traits));
        }
        for (i, t) in p.traits.iter().enumerate().filter(|t| !t.1.is_none()) {
            if p.traits[..i].contains(t) {
                e.push(format!("{at} > traits: {} stands there twice", self.traits[t.i()].id));
            }
            for x in p.traits[..i].iter().filter(|x| !x.is_none() && self.traits[t.i()].excludes.contains(x)) {
                e.push(format!("{at} > traits: nobody can be both {} and {}", self.traits[x.i()].id, self.traits[t.i()].id));
            }
        }
        for (k, l) in p.skills.iter().filter(|(k, l)| **l > 10 && !k.is_none()) {
            e.push(format!("{at} > skills > {}: is {l}; it has to be between 0 and 10", self.skills[k.i()].id));
        }
        if let Some(c) = p.career.some().map(|c| &self.careers[c.i()]) {
            let fits = match c.kind.as_str() {
                "adult" => p.stage.grown(),
                "teen" => p.stage == Stage::Teen,
                _ => matches!(p.stage, Stage::Child | Stage::Teen),
            };
            if !fits {
                e.push(format!("{at} > career: {} is no work for a {}", c.id, stage.name.to_lowercase()));
            } else if p.rank >= c.ranks.len().max(1) {
                e.push(format!("{at} > rank: is {}; {} has the ranks 0 to {}", p.rank, c.id, c.ranks.len() - 1));
            }
        }
        for (n, v) in p.needs.iter().filter(|x| !(0.0..=100.0).contains(x.1)) {
            e.push(format!("{at} > needs > {}: is {v}; it has to be between 0 and 100", n.id()));
        }
        for (_, w, _) in p.diary.iter().filter(|x| !(1..=5).contains(&x.1)) {
            e.push(format!("{at} > diary: the weight {w} is not between 1 and 5"));
        }
    }

    /// Every model the data names: folder under assets/, file and entry that ask for it.
    pub fn models(&self) -> Vec<(&'static str, &str, &str)> {
        self.objects.iter().map(|o| ("objects", o.id.as_str(), o.model.as_str())).chain(self.items.iter().map(|i| ("items", i.id.as_str(), i.model.as_str()))).collect()
    }
}

fn feelings(friend: f32, romance: f32, at: &str, e: &mut Vec<String>) {
    for (what, v) in [("friend", friend), ("romance", romance)] {
        if !(-100.0..=100.0).contains(&v) {
            e.push(format!("{at} > {what}: is {v}; it has to be between -100 and 100"));
        }
    }
}

/// All names somebody answers to in a tie.
fn known_as(p: &Value, out: &mut BTreeSet<String>) {
    let s = |k: &str| p[k].as_str().unwrap_or("").to_string();
    out.insert(s("first").to_lowercase());
    out.insert(format!("{} {}", s("first"), s("last")));
    if !s("key").is_empty() {
        out.insert(s("key"));
    }
}
