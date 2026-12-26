//! Headless runner. `simcli help` lists what it can do.
use serde_json::{json, Map, Value};
use simcore::clock::*;
use simcore::defs::*;
use simcore::Sim;
use std::path::{Path, PathBuf};
use std::sync::Arc;

mod many_towns;
mod mind;
mod plan;
mod replay;
mod fuzz;
mod soak;
mod town_soak;
mod test_room;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod town_tests;
#[cfg(test)]
mod fix_tests;
#[cfg(test)]
mod left_tests;
#[cfg(test)]
mod second_tests;
#[cfg(test)]
mod life_tests;

/// All of data/ as one JSON object, exactly as the client builds it.
pub fn bundle(data: &Path, world: &str) -> Result<Value, String> {
    fn walk(root: &Path, dir: &Path, out: &mut Map<String, Value>) -> Result<(), String> {
        let mut l: Vec<PathBuf> =
            std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?.filter_map(|e| e.ok()).map(|e| e.path()).collect();
        l.sort();
        for p in l {
            if p.is_dir() {
                walk(root, &p, out)?;
            } else if p.extension().is_some_and(|x| x == "json") {
                let s = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
                let v = serde_json::from_str(&s).map_err(|e| format!("{}: {e}", p.display()))?;
                out.insert(p.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/"), v);
            }
        }
        Ok(())
    }
    let mut m = Map::new();
    walk(data, data, &mut m)?;
    m.insert("world".into(), json!(format!("worlds/{world}.json")));
    Ok(Value::Object(m))
}

pub struct Args(pub Vec<String>);
impl Args {
    pub fn get(&self, name: &str) -> Option<&str> {
        let i = self.0.iter().position(|a| a == &format!("--{name}"))?;
        self.0.get(i + 1).map(|s| s.as_str())
    }
    pub fn num(&self, name: &str, default: f64) -> f64 {
        self.get(name).and_then(|s| s.parse().ok()).unwrap_or(default)
    }
    pub fn has(&self, name: &str) -> bool {
        self.0.iter().any(|a| a == &format!("--{name}"))
    }
}

fn data_dir(a: &Args) -> PathBuf {
    if let Some(d) = a.get("data") {
        return d.into();
    }
    let here = PathBuf::from("data");
    if here.is_dir() {
        here
    } else {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data")
    }
}

const HELP: &str = "simcli <command> [--data DIR] [--world NAME] [--seed N]
  check  [--assets DIR]         read all data and report every mistake; also looks for the models
  bundle OUT.json               write the data bundle
  watch  --days D [--talk] [--needs] [--who NAME] [--quiet] [--family]   print what everybody does
                                (--family: the random family of soak seed N)
  hash   --days D               state hashes at fixed ticks (compare with tools/wasm_hash.mjs)
  save   OUT.json --days D      run and write a save file
  ask    JSON [--days D]        run, then answer a query
  sweep                         run every interaction on every object in a test room
  soak   --households N --days D --threads T   many random families, with a report
  replay NAME|all [--record]    play a scene of data/replays and compare; --record writes its ticks and hash
  townsoak --towns N --days D --threads T   many towns, with a report (use --world alderwick)
  fuzz   --seeds N [--orders N] [--first N] [--files 0.2]   random orders, with checks after each
  fuzz   --spoiled N --seeds N   damaged saves: refused in a few words, or playable
  mind   [--person NAME] [--days N] [--once x]   the scripted stand-in of docs/MINDS.md
  bench  --lots N --days D      a street full of families: how long a tick takes";

fn main() {
    let a = Args(std::env::args().skip(1).collect());
    let cmd = a.0.first().cloned().unwrap_or_default();
    if let Err(e) = run(&cmd, &a) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

fn run(cmd: &str, a: &Args) -> Result<(), String> {
    if cmd.is_empty() || cmd == "help" {
        println!("{HELP}");
        return Ok(());
    }
    if cmd == "replay" {
        return replay::run(&data_dir(a), a);
    }
    let b = bundle(&data_dir(a), a.get("world").unwrap_or("first_house"))?;
    if cmd == "bundle" {
        return std::fs::write(a.0.get(1).ok_or("where to?")?, b.to_string()).map_err(|e| e.to_string());
    }
    let d = Arc::new(Defs::from_bundle(b)?);
    let seed = a.num("seed", 1.0) as u64;
    let days = a.num("days", 1.0);
    match cmd {
        "check" => {
            check_rest(&d, a)?;
            let s = Sim::start(d.clone(), seed)?;
            println!(
                "fine: {} objects, {} interactions, {} socials, {} traits, {} careers, {} moodlets, {} recipes, {} wants; world \"{}\" with {} people and {} placed objects",
                d.objects.len(), d.interactions.len(), d.socials.len(), d.traits.len(), d.careers.len(), d.moodlets.len(), d.recipes.len(), d.wants.len(),
                s.w.name, s.w.people.len(), s.w.objects.len()
            );
            for (seat, slot, places) in s.w.lots.iter().flat_map(|l| s.w.dining_seats(&d, l.id)) {
                if a.has("verbose") {
                    println!("  seat {seat}/{slot}: {} places", places.len());
                }
            }
        }
        "pulse" => town_soak::pulse(d, a, seed, days as f32)?,
        "town" => plan::report(&Sim::start(d, seed)?, a.get("lot").unwrap_or(""))?,
        "watch" => watch(if a.has("lots") { soak::town(&d, seed, a.num("lots", 4.0) as usize) } else if a.has("family") { soak::family(&d, seed) } else { Sim::start(d, seed)? }, a, days),
        "hash" => {
            let mut s = Sim::start(d, seed)?;
            for i in 1..=(days * 8.0) as u32 {
                s.step(TICKS_PER_DAY / 8);
                println!("{} {:016x}", i * TICKS_PER_DAY / 8, s.hash());
            }
        }
        "save" => {
            let mut s = Sim::start(d, seed)?;
            s.step((days * TICKS_PER_DAY as f64) as u32);
            std::fs::write(a.0.get(1).ok_or("where to?")?, s.save()).map_err(|e| e.to_string())?;
        }
        "ask" => {
            let mut s = if a.has("family") { soak::family(&d, seed) } else { Sim::start(d, seed)? };
            s.step((days * TICKS_PER_DAY as f64) as u32);
            let q = a.0.get(1).ok_or("what?")?;
            println!("{}", if q == "snapshot" { s.snapshot() } else { serde_json::to_string_pretty(&s.query(q)?).unwrap() });
        }
        "sweep" => test_room::sweep(d, a.has("verbose"), a.get("only").unwrap_or(""))?,
        "soak" => soak::run(d, a),
        "townsoak" => many_towns::run(d, a),
        "fuzz" => fuzz::run(d, a)?,
        "mind" => mind::run(d, a, seed, days as f32)?,
        "bench" => soak::bench(d, a),
        _ => return Err(format!("there is no command \"{cmd}\"\n{HELP}")),
    }
    Ok(())
}

/// What the core cannot see: the models on the disk, and the worlds nobody asked for.
fn check_rest(d: &Defs, a: &Args) -> Result<(), String> {
    let data = data_dir(a);
    let assets = a.get("assets").map(PathBuf::from).or_else(|| Some(data.join("../assets")).filter(|p| p.is_dir())).unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets"));
    let mut wrong = missing_models(d, &assets);
    if let Ok(l) = std::fs::read_dir(data.join("worlds")) {
        let mut names: Vec<String> = l.filter_map(|f| f.ok()?.file_name().to_str()?.strip_suffix(".json").map(String::from)).collect();
        names.sort();
        for n in names.iter().filter(|n| Some(n.as_str()) != a.get("world")) {
            if let Err(e) = bundle(&data, n).and_then(Defs::from_bundle).and_then(|d| Sim::start(Arc::new(d), 1)) {
                wrong.push(format!("worlds/{n}.json: {e}"));
            }
        }
    }
    if wrong.is_empty() { Ok(()) } else { Err(wrong.join("\n")) }
}

/// Models named in the data that no file in assets/ holds.
fn missing_models(d: &Defs, assets: &Path) -> Vec<String> {
    if !assets.is_dir() {
        return vec![format!("the models were not checked: there is no folder {} (use --assets DIR)", assets.display())];
    }
    let mut out = vec![];
    for (kind, id, model) in d.models() {
        if !assets.join(kind).join(format!("{model}.glb")).is_file() {
            out.push(format!("{kind} > {id} > model: there is no file assets/{kind}/{model}.glb"));
        }
    }
    out
}

fn watch(mut s: Sim, a: &Args, days: f64) {
    let talk = a.has("talk");
    let only = a.get("who").map(|n| n.to_lowercase());
    let end = s.w.tick + (days * TICKS_PER_DAY as f64) as u32;
    let mut last_day = u32::MAX;
    while s.w.tick < end {
        s.step(10);
        for e in s.events() {
            let k = e["k"].as_str().unwrap_or("");
            let t = e["t"].as_u64().unwrap_or(0) as u32;
            if day(t) != last_day {
                last_day = day(t);
                println!("==== day {} {} {}", last_day, DAY_NAMES[weekday(t)], SEASONS[season(t)]);
            }
            let name = |key: &str| {
                s.w.people.get(e[key].as_u64().unwrap_or(0) as u32).map(|p| p.first.clone()).unwrap_or_default()
            };
            let who = name("who");
            if let Some(h) = a.get("homes") {
                let id = e["who"].as_u64().or(e["a"].as_u64()).unwrap_or(0) as u32;
                let home = s.w.home_of(id).map(|h| h.name.to_lowercase()).unwrap_or_default();
                if !h.to_lowercase().split(',').any(|x| home.contains(x)) {
                    continue;
                }
            }
            if let Some(o) = &only {
                if who.to_lowercase() != *o {
                    continue;
                }
            }
            let line = match k {
                "start" => {
                    let target = s.w.objects.get(e["target"].as_u64().unwrap_or(0) as u32).map(|o| s.d.obj(o.def).name.clone());
                    let p = s.w.p(e["who"].as_u64().unwrap() as u32);
                    let needs = if a.has("needs") { format!("  {:?} {}", p.needs.map(|n| n as i32), s.d.moods[p.mood.i()].id) } else { String::new() };
                    format!("{:<8} {} [{}]{}{}", who, e["doing"].as_str().unwrap(), e["by"].as_str().unwrap_or(""), target.map(|t| format!(" @ {t}")).unwrap_or_default(), needs)
                }
                "failed" => {
                    let p = s.w.p(e["who"].as_u64().unwrap() as u32);
                    format!("{:<8} !!! {}: {} (at {:.1},{:.1} {:?})", who, e["act"].as_str().unwrap(), e["why"].as_str().unwrap(), p.x, p.z, p.posture)
                }
                "end" if e["done"] == false => format!("{:<8} ... stopped: {}", who, e["act"].as_str().unwrap()),
                "say" if talk => format!("{:<8}   \"{}\" ({}{})", who, e["text"].as_str().unwrap(), e["social"].as_str().unwrap(), if e["reply"] == true { if e["landed"] == true { " +" } else { " -" } } else { "" }),
                "notice" => format!("  ** {}", e["text"].as_str().unwrap()),
                "mood" | "moodlet" if a.has("moods") => format!("{:<8}  ~ {} {}", who, e["mood"].as_str().unwrap_or(""), e["why"].as_str().unwrap_or("")),
                "served" => format!("{:<8} served {} q{:.0} x{}", who, e["name"].as_str().unwrap(), e["quality"].as_f64().unwrap(), e["plates"]),
                "want_done" => format!("{:<8} wish: {}", who, e["text"].as_str().unwrap()),
                "pair" => format!("{} and {}: {}", name("a"), name("b"), e["anim"].as_str().unwrap()),
                "money" if a.has("money") => format!("  $ {} {}", e["amount"], e["why"].as_str().unwrap()),
                _ => continue,
            };
            if !a.has("quiet") {
                println!("{} {}", hhmm(t), line);
            }
        }
    }
    println!("---- after {days} days");
    for p in s.w.people.iter() {
        let mut use_: Vec<(u32, &str)> = p.time_use.iter().enumerate().map(|(i, m)| (*m, s.d.activities[i].id.as_str())).filter(|x| x.0 > 0).collect();
        use_.sort_by(|a, b| b.cmp(a));
        let l: Vec<String> = use_.iter().map(|(m, n)| format!("{n} {:.1}", *m as f64 / 60.0 / days)).collect();
        println!("{} ({} {}) needs {:?} {} | h/day: {}", p.first, p.stage.id(), p.traits.iter().map(|t| s.d.traits[t.i()].id.as_str()).collect::<Vec<_>>().join(" "), p.needs.map(|n| n as i32), s.d.moods[p.mood.i()].id, l.join(", "));
    }
    println!("{}", serde_json::to_string(&s.w.count).unwrap());
    for h in s.w.homes.iter() {
        println!("{} funds {} bills {}", h.name, h.funds, h.bills.due);
    }
}
