//! Short scenes that always play the same: data/replays/NAME.json. `--record` works out ids, ticks and the hash from the script.
use crate::Args;
use serde_json::{json, Value};
use simcore::clock::*;
use simcore::defs::*;
use simcore::Sim;
use std::path::Path;
use std::sync::Arc;

/// "1 07:30" = the second day, half past seven. Plain numbers are ticks.
fn tick_of(v: &Value) -> Result<u32, String> {
    if let Some(n) = v.as_u64() {
        return Ok(n as u32);
    }
    let bad = || format!("{v} is not a time");
    let (day, clock) = v.as_str().and_then(|s| s.split_once(' ')).ok_or_else(bad)?;
    let (h, m) = clock.split_once(':').ok_or_else(bad)?;
    let n = |s: &str| s.parse::<u32>().map_err(|_| bad());
    Ok(n(day)? * TICKS_PER_DAY + n(h)? * TICKS_PER_HOUR + n(m)? * TICKS_PER_MIN)
}

/// "$Wren" = her id, "$home:Wren" her household, "$house:Wren" its lot, "$lot:cafe" a place, "$near:Wren:stove" a thing in her house.
fn resolve(s: &Sim, v: &Value) -> Result<Value, String> {
    Ok(match v {
        Value::String(x) if x.starts_with('$') => {
            let l: Vec<&str> = x[1..].split(':').collect();
            let who = |n: &str| s.w.people.iter().find(|p| p.first == n && !p.dead).ok_or(format!("nobody is called {n}"));
            let id = match l[..] {
                ["home", n] => who(n)?.home,
                ["house", n] => s.w.home_lot(who(n)?.id),
                ["lot", k] => s.w.lots.iter().find(|l| l.kind == k).ok_or(format!("no {k} in town"))?.id,
                ["near", n, tag] => {
                    let lot = s.w.home_lot(who(n)?.id);
                    let t = s.d.tag(tag);
                    s.w.objects.iter().find(|o| o.lot == lot && s.d.obj(o.def).has(t)).ok_or(format!("no {tag} there"))?.id
                }
                [n] => who(n)?.id,
                _ => return Err(format!("what is {x}?")),
            };
            json!(id)
        }
        Value::Array(l) => Value::Array(l.iter().map(|x| resolve(s, x)).collect::<Result<_, _>>()?),
        Value::Object(m) => {
            let one = |(k, x): (&String, &Value)| {
                let r = resolve(s, x)?;
                // These two are words, whatever they hold.
                let text = r.is_number() && x.is_string() && matches!(k.as_str(), "key" | "choice");
                Ok((k.clone(), if text { json!(r.to_string()) } else { r }))
            };
            Value::Object(m.iter().map(one).collect::<Result<_, String>>()?)
        }
        x => x.clone(),
    })
}

fn matches(want: &Value, e: &Value) -> bool {
    want.as_object().is_some_and(|m| m.iter().all(|(k, v)| &e[k] == v))
}

/// Run one; with `record` the file's worked-out part is written anew. Answers the lines to print.
pub fn play(data: &Path, name: &str, record: bool, show: bool) -> Result<Vec<String>, String> {
    let path = data.join("replays").join(format!("{name}.json"));
    let mut f: Value = serde_json::from_str(&std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?).map_err(|e| e.to_string())?;
    let world = f["world"].as_str().ok_or("no world")?.to_string();
    let d = Arc::new(Defs::from_bundle(crate::bundle(data, &world)?)?);
    let mut s = Sim::start(d, f["seed"].as_u64().ok_or("no seed")?)?;
    s.w.listen = true;
    let mut said = vec![];
    if record {
        // Everybody named is there from the beginning, so ids can be worked out first.
        let mut l = vec![];
        for c in f["script"].as_array().ok_or("no script")? {
            l.push(json!({"tick": tick_of(&c["at"])?, "cmd": resolve(&s, &c["cmd"])?, "maybe": c["maybe"] == true}));
        }
        l.sort_by_key(|c| c["tick"].as_u64());
        f["commands"] = l.into();
        f["start"] = json!(tick_of(&f["from"])?);
        f["length"] = json!(tick_of(&f["to"])? - tick_of(&f["from"])?);
        let mut views = vec![];
        for c in f["views"].as_array().ok_or("no views")? {
            let mut v = resolve(&s, c)?;
            v["tick"] = json!(tick_of(&c["at"])?);
            v.as_object_mut().unwrap().remove("at");
            views.push(v);
        }
        f["camera"] = views.into();
        let l = f["expect"].as_array().ok_or("nothing expected")?.iter().map(|e| Ok(json!({"text": e["text"], "event": resolve(&s, &e["event"])?}))).collect::<Result<Vec<_>, String>>()?;
        f["milestones"] = l.into();
    }
    let mut commands = f["commands"].as_array().cloned().unwrap_or_default();
    let start = f["start"].as_u64().ok_or("record it first: --record")? as u32;
    let end = start + f["length"].as_u64().unwrap_or(0) as u32;
    let mut marks = f["milestones"].as_array().cloned().unwrap_or_default();
    let mut got: Vec<Option<u32>> = vec![None; marks.len()];
    let mut next = 0;
    let mut problems = vec![];
    while s.w.tick < end {
        while next < commands.len() && commands[next]["tick"].as_u64().unwrap_or(0) <= s.w.tick as u64 {
            let c = &commands[next]["cmd"];
            match s.command(&c.to_string()) {
                Err(_) if commands[next]["maybe"] == true => {
                    commands.remove(next);
                    continue;
                }
                Err(e) => problems.push(format!("{c}: {e}")),
                Ok(_) => {}
            }
            next += 1;
        }
        s.step(1);
        for e in s.w.events.drain(..) {
            if show && s.w.tick > start && matches!(e["k"].as_str(), Some("start" | "work_end" | "party" | "doorbell" | "let_in" | "say" | "bond" | "failed")) {
                eprintln!("{} {} {e}", hhmm(s.w.tick), s.w.people.0.iter().find(|p| e["who"] == p.id).map(|p| p.first.as_str()).unwrap_or(""));
            }
            for (i, m) in marks.iter().enumerate() {
                if s.w.tick > start && got[i].is_none() && matches(&m["event"], &e) {
                    got[i] = Some(e["t"].as_u64().unwrap_or(0) as u32);
                }
            }
        }
    }
    let hash = format!("{:016x}", s.hash());
    for (m, g) in marks.iter_mut().zip(&got) {
        let text = m["text"].as_str().unwrap_or("").to_string();
        match g {
            None => problems.push(format!("did not happen: {text}")),
            Some(t) if !record && m["tick"] != json!(t) => problems.push(format!("at tick {t} and not {}: {text}", m["tick"])),
            Some(t) => {
                said.push(format!("  day {} {}  {text}", day(*t), hhmm(*t)));
                m["tick"] = json!(t);
            }
        }
    }
    if !record && f["hash"] != json!(hash) {
        problems.push(format!("the world ends as {hash}, not {}", f["hash"]));
    }
    if !problems.is_empty() {
        return Err(format!("{name}: {}\n{}", problems.join("; "), said.join("\n")));
    }
    if record {
        for c in &mut commands {
            c.as_object_mut().unwrap().remove("maybe");
        }
        f["commands"] = commands.clone().into();
        marks.sort_by_key(|m| m["tick"].as_u64());
        f["milestones"] = marks.into();
        f["hash"] = json!(hash);
        std::fs::write(&path, serde_json::to_string_pretty(&f).unwrap() + "\n").map_err(|e| e.to_string())?;
    }
    said.insert(0, format!("{name}: {} minutes, {} commands, {hash}", (end - start) / TICKS_PER_MIN, commands.len()));
    Ok(said)
}

pub fn names(data: &Path) -> Vec<String> {
    let mut l: Vec<String> = std::fs::read_dir(data.join("replays"))
        .map(|d| d.filter_map(|e| e.ok()).filter_map(|e| e.path().file_stem().map(|s| s.to_string_lossy().into_owned())).collect())
        .unwrap_or_default();
    l.sort();
    l
}

pub fn run(data: &Path, a: &Args) -> Result<(), String> {
    let which = a.0.get(1).map(|s| s.as_str()).unwrap_or("all");
    let list = if which == "all" { names(data) } else { vec![which.to_string()] };
    let mut bad = 0;
    for n in list {
        // What was just written has to play the same way again.
        let first = if a.has("record") { play(data, &n, true, a.has("show")) } else { Ok(vec![]) };
        match first.and_then(|_| play(data, &n, false, false)) {
            Ok(l) => println!("{}", l.join("\n")),
            Err(e) => {
                bad += 1;
                println!("FAILED {e}");
            }
        }
    }
    if bad > 0 { Err(format!("{bad} replays differ")) } else { Ok(()) }
}
