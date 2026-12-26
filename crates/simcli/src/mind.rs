//! A scripted stand-in for an outside mind (docs/MINDS.md). It sees what `observe` says and nothing else, and answers
//! with the JSON a language model would send. `simcli mind --person Maren --days 3`.
use serde_json::{json, Value};
use simcore::defs::Defs;
use simcore::rng::Rng;
use simcore::Sim;
use std::sync::Arc;

const WORDS: [&str; 6] = [
    "I kept you some soup.",
    "Was that you humming just now?",
    "Tell me something I do not know.",
    "You look as if you had news.",
    "I have been thinking about the hedge.",
    "Sit with me for a minute.",
];

/// What to do about one observation: `None` = let them get on with it.
pub fn choose(o: &Value, rng: &mut Rng) -> Option<Value> {
    let options = o["options"].as_array()?;
    let asleep = o["doing"].as_str().is_some_and(|x| x.contains("sleep"));
    if o["away"] == true || asleep || options.is_empty() || !o["queue"].as_array()?.is_empty() {
        return None;
    }
    // Something to say to whoever is in the room, but not all day long, and nothing that cannot be taken back.
    let near = o["here"].as_array()?.iter().find(|x| x["same_room"] == true && x["doing"] != "sleeping");
    if let Some(q) = near.filter(|_| o["talking"] == false && rng.chance(0.3)) {
        let open = o["say"].as_array()?.iter().find(|s| s["to"] == q["id"]);
        let kind = ["compliment", "ask_day", "tell_story", "small_talk"].into_iter().filter(|k| rng.chance(0.4) || *k == "small_talk");
        for k in kind {
            if open.is_some_and(|s| s["socials"].as_array().is_some_and(|l| l.iter().any(|x| x == k))) {
                return Some(json!({"do": "say", "to": q["id"], "social": k, "line": WORDS[rng.below(WORDS.len())]}));
            }
        }
    }
    // Otherwise one of the best five; the scores already know hunger, sleep and character.
    let w: Vec<f32> = options.iter().take(5).map(|x| x["score"].as_f64().unwrap_or(0.0) as f32).collect();
    let i = rng.weighted(&w)?;
    Some(json!({"do": "option", "id": options[i]["id"]}))
}

/// Lets the stand-in steer somebody for some days. Returns (answers sent, answers refused).
pub fn live(s: &mut Sim, person: u32, days: f32, seed: u64, mut tell: impl FnMut(&str, &Value, &str)) -> Result<(u32, u32), String> {
    let mut rng = Rng::new(seed ^ 0x3114D);
    let (mut sent, mut refused) = (0, 0);
    s.command(&json!({"cmd": "mind_attach", "person": person}).to_string())?;
    for _ in 0..(days * 144.0) as u32 {
        s.step(100);
        let Ok(o) = s.query(&json!({"q": "observe", "person": person}).to_string()) else { break };
        // A mind need not answer at once; the town does not wait for it.
        if !rng.chance(0.5) {
            continue;
        }
        let Some(act) = choose(&o, &mut rng) else { continue };
        s.step(20);
        sent += 1;
        let r = s.command(&json!({"cmd": "mind", "person": person, "act": act}).to_string());
        refused += r.is_err() as u32;
        tell(o["time"]["clock"].as_str().unwrap_or(""), &act, &r.err().unwrap_or("ok".into()));
    }
    let _ = s.command(&json!({"cmd": "mind_release", "person": person, "plan": [{"what": "music", "weight": 1.0, "hours": 12}]}).to_string());
    Ok((sent, refused))
}

pub fn run(d: Arc<Defs>, a: &crate::Args, seed: u64, days: f32) -> Result<(), String> {
    let mut s = Sim::start(d, seed)?;
    let name = a.get("person").unwrap_or("");
    let active = s.w.settings.active;
    let id = s.w.people.iter().find(|p| p.home != 0 && if name.is_empty() { p.home == active && p.stage.grown() } else { p.first == name || p.id.to_string() == name }).map(|p| p.id).ok_or("There is nobody of that name")?;
    if a.has("once") {
        // One observation, to look at.
        s.step(5_000);
        println!("{}", s.query(&json!({"q": "observe", "person": id}).to_string())?);
        return Ok(());
    }
    let (sent, refused) = live(&mut s, id, days, seed, |t, act, r| println!("{t}  {act}  -> {r}"))?;
    let p = s.w.p(id);
    println!("{}: {sent} answers, {refused} refused; needs now {:?}", p.first, p.needs.map(|x| x.round()));
    Ok(())
}
