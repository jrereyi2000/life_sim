//! Many random families for many days, then a report: does the town live, and do people differ?
use crate::Args;
use simcore::defs::*;
use simcore::Sim;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

const KINDS: [&str; 5] = ["friendly", "funny", "mean", "romantic", "deep"];

#[derive(Default)]
struct PersonOut {
    name: String,
    stage: String,
    traits: Vec<usize>,
    /// Share of the waking day per activity, then share of talk by tone.
    use_: Vec<f32>,
    career: String,
    rank: usize,
    alive: bool,
    low_hours: [u32; 6],
    happy: f32,
    socials: u32,
}
#[derive(Default)]
struct Out {
    seed: u64,
    people: Vec<PersonOut>,
    funds: (i32, i32),
    debt: i32,
    fails: BTreeMap<String, u32>,
    acts: BTreeMap<String, u32>,
    /// The most one person did one thing in one day.
    most: (u32, String),
    deaths: Vec<String>,
    moods: BTreeMap<String, u32>,
    asleep: [[u32; 24]; 2],
    count: BTreeMap<String, u32>,
    ns: u64,
    person_ticks: u64,
    worst: u64,
    end_size: usize,
    wages: i32,
}

/// The start world with its families gone and one random family moved in, with a bed for everybody.
pub fn family(d: &Arc<Defs>, seed: u64) -> Sim {
    let mut s = Sim::start(d.clone(), seed).unwrap();
    let mut file = d.world.clone();
    file["households"] = serde_json::json!([]);
    s.w = simcore::state::World::from_file(d, &file, seed).unwrap();
    s.w.settings.neighbours = true;
    let lot = s.w.lots.iter().next().unwrap().id;
    let funds = 1500 + s.w.rng.below(10) as i32 * 1500;
    let home = s.w.random_household(d, lot, 200_000);
    s.w.settings.active = home;
    // Nobody is there to answer their questions.
    s.w.settings.free_life_choices = true;
    let n = s.w.homes.get(home).unwrap().members.len();
    // One double bed (2) and one child's bed stand there already.
    let couple = s.w.people.iter().filter(|p| p.partner != 0).count() == 2;
    let have = if couple { 3 } else { 2 };
    for _ in have..n.max(have) {
        'spot: for z in 0..36 {
            for x in 0..46 {
                for rot in [0, 2, 4, 6] {
                    let c = serde_json::json!({"cmd":"place","lot":lot,"def":"bed_single","x":x as f32 * 0.5,"z":z as f32 * 0.5,"rot":rot});
                    let at = simcore::math::v2(x as f32 * 0.5, z as f32 * 0.5);
                    if s.w.indoors(lot, 0, at) && s.command(&c.to_string()).is_ok() {
                        break 'spot;
                    }
                }
            }
        }
    }
    s.w.homes.get_mut(home).unwrap().funds = funds;
    s.w.undo.clear();
    s.w.listen = true;
    s
}

/// A street of the same house, a random family in each.
pub fn town(d: &Arc<Defs>, seed: u64, lots: usize) -> Sim {
    let mut s = Sim::start(d.clone(), seed).unwrap();
    let mut file = d.world.clone();
    file["households"] = serde_json::json!([]);
    let one = file["lots"][0].clone();
    let w = one["size"][0].as_f64().unwrap() + 2.0;
    let gate = one["gate"][0].as_f64().unwrap();
    let (mut l, mut nodes, mut edges) = (vec![], vec![], vec![]);
    for i in 0..lots {
        let mut x = one.clone();
        x["id"] = format!("lot{i}").into();
        x["origin"] = serde_json::json!([i as f64 * w, 0]);
        l.push(x);
        nodes.push(serde_json::json!([i as f64 * w + gate, -1.5]));
        if i > 0 {
            edges.push(serde_json::json!([i - 1, i]));
        }
    }
    file["lots"] = l.into();
    file["street"] = serde_json::json!({"nodes": nodes, "edges": edges});
    s.w = simcore::state::World::from_file(d, &file, seed).unwrap();
    let ids: Vec<u32> = s.w.lots.iter().map(|l| l.id).collect();
    for l in ids {
        let h = s.w.random_household(d, l, 8000);
        s.w.settings.active = h;
    }
    s.w.listen = true;
    s
}

pub fn bench(d: Arc<Defs>, a: &Args) {
    let mut s = town(&d, a.num("seed", 1.0) as u64, a.num("lots", 10.0) as usize);
    let days = a.num("days", 3.0) as u32;
    let mut l: Vec<u64> = vec![];
    let (mut ns, mut pt) = (0u64, 0u64);
    for _ in 0..days * 14_400 {
        let n = s.w.people.iter().filter(|p| !p.dead).count() as u64;
        let t0 = Instant::now();
        s.step(1);
        let dt = t0.elapsed().as_nanos() as u64;
        s.events();
        l.push(dt);
        ns += dt;
        pt += n;
    }
    l.sort();
    let q = |f: f64| l[((l.len() - 1) as f64 * f) as usize] as f64 / 1000.0;
    let t0 = Instant::now();
    let size = s.snapshot().len();
    println!("{} people on {} lots, {days} days: {:.2} us per person-tick; tick median {:.0} us, 99% {:.0}, 99.9% {:.0}, worst {:.0}; snapshot {} us, {} kB",
        s.w.people.iter().filter(|p| !p.dead).count(), s.w.lots.iter().count(), ns as f64 / pt as f64 / 1000.0, q(0.5), q(0.99), q(0.999), q(1.0), t0.elapsed().as_micros(), size / 1000);
    println!("{}", serde_json::to_string(&s.w.count).unwrap());
    let bad = s.w.audit(&d);
    if !bad.is_empty() {
        println!("contradictions: {bad:?}");
    }
}

fn one(d: &Arc<Defs>, seed: u64, days: u32) -> Out {
    let mut s = family(d, seed);
    let home = s.w.settings.active;
    let mut o = Out { seed, ..Default::default() };
    o.funds.0 = s.w.homes.get(home).unwrap().funds;
    let mut today: BTreeMap<(u32, String), u32> = BTreeMap::new();
    let mut tones: BTreeMap<u32, BTreeMap<String, u32>> = BTreeMap::new();
    let mut feel: BTreeMap<u32, Vec<f32>> = BTreeMap::new();
    let mut low: BTreeMap<u32, ([u32; 6], u32, u32)> = BTreeMap::new();
    for hour in 0..days * 24 {
        for _ in 0..600 {
            let n = s.w.people.iter().filter(|p| !p.dead).count() as u64;
            let t0 = Instant::now();
            s.step(1);
            let dt = t0.elapsed().as_nanos() as u64;
            o.ns += dt;
            o.worst = o.worst.max(dt);
            o.person_ticks += n;
        }
        for p in s.w.people.iter().filter(|p| !p.dead) {
            let l = low.entry(p.id).or_default();
            for i in 0..6 {
                l.0[i] += (p.needs[i] < 12.0) as u32;
            }
            l.1 += 1;
            l.2 += matches!(d.moods[p.mood.i()].id.as_str(), "sad" | "angry" | "tense" | "bored" | "embarrassed") as u32;
            let f = feel.entry(p.id).or_insert_with(|| vec![0.0; d.moods.len() + 24]);
            f[p.mood.i()] += 1.0 / (days * 24) as f32;
            f[d.moods.len() + (s.w.tick / 600 % 24) as usize] += p.asleep as u32 as f32 / days as f32;
            *o.moods.entry(d.moods[p.mood.i()].id.clone()).or_default() += 1;
            let h = (s.w.tick / 600 % 24) as usize;
            if p.stage >= Stage::Teen {
                o.asleep[0][h] += p.asleep as u32;
                o.asleep[1][h] += 1;
            }
        }
        for e in s.events() {
            match e["k"].as_str().unwrap_or("") {
                "start" => {
                    let a = e["act"].as_str().unwrap().to_string();
                    *o.acts.entry(a.clone()).or_default() += 1;
                    let n = today.entry((e["who"].as_u64().unwrap() as u32, a.clone())).or_default();
                    *n += 1;
                    if *n > o.most.0 {
                        o.most = (*n, format!("{a} by {} on day {} (seed {seed})", e["who"], hour / 24));
                    }
                }
                "failed" => *o.fails.entry(format!("{}: {}", e["act"].as_str().unwrap(), e["why"].as_str().unwrap())).or_default() += 1,
                "say" if e["reply"] != true => {
                    *tones.entry(e["who"].as_u64().unwrap() as u32).or_default().entry(e["tone"].as_str().unwrap_or("").into()).or_default() += 1
                }
                "died" => o.deaths.push(format!("{} (seed {seed}, day {})", e["cause"].as_str().unwrap_or("?"), hour / 24)),
                "work_end" => o.wages += e["pay"].as_f64().unwrap_or(0.0) as i32,
                _ => {}
            }
        }
        if hour % 24 == 23 {
            today.clear();
        }
    }
    if let Some(h) = s.w.homes.get(home) {
        o.funds.1 = h.funds;
        o.debt = h.debt;
    }
    if let serde_json::Value::Object(m) = serde_json::to_value(&s.w.count).unwrap() {
        for (k, v) in m {
            if let Some(n) = v.as_u64() {
                o.count.insert(k, n as u32);
            }
        }
    }
    for p in s.w.people.iter() {
        let away = ["sleep", "work", "school", "nap", "idle"];
        let mut u: Vec<f32> = p.time_use.iter().enumerate().map(|(i, m)| if away.contains(&d.activities[i].id.as_str()) { 0.0 } else { *m as f32 }).collect();
        let sum: f32 = u.iter().sum::<f32>().max(1.0);
        u.iter_mut().for_each(|x| *x /= sum);
        let t = tones.get(&p.id);
        let all: u32 = t.map(|t| t.values().sum()).unwrap_or(0).max(1);
        u.extend(KINDS.iter().map(|k| t.and_then(|t| t.get(*k)).copied().unwrap_or(0) as f32 / all as f32));
        let l = low.get(&p.id).copied().unwrap_or_default();
        u.push(p.time_use.iter().enumerate().filter(|(i, _)| d.activities[*i].id == "sleep").map(|(_, m)| *m as f32).sum::<f32>() / (l.1.max(1) as f32 * 60.0));
        let f = feel.get(&p.id).cloned().unwrap_or(vec![0.0; d.moods.len() + 24]);
        u.extend(&f[..d.moods.len()]);
        // Evening and morning sleep say when they go to bed.
        u.push(f[d.moods.len() + 21..].iter().sum());
        u.push(f[d.moods.len() + 5..d.moods.len() + 9].iter().sum());
        o.people.push(PersonOut {
            name: format!("{} {}", p.first, p.last),
            stage: p.stage.id().into(),
            traits: p.traits.iter().map(|t| t.i()).collect(),
            use_: u,
            career: p.job.as_ref().map(|j| d.careers[j.career.i()].id.clone()).unwrap_or_default(),
            rank: p.job.as_ref().map(|j| j.rank + 1).unwrap_or(0),
            alive: !p.dead,
            low_hours: l.0,
            happy: 1.0 - l.2 as f32 / l.1.max(1) as f32,
            socials: all,
        });
    }
    o.end_size = s.save().len();
    o
}

pub fn run(d: Arc<Defs>, a: &Args) {
    let n = a.num("households", 20.0) as usize;
    let days = a.num("days", 7.0) as u32;
    let threads = (a.num("threads", 2.0) as usize).max(1);
    let first = a.num("seed", 1.0) as u64;
    let next = AtomicUsize::new(0);
    let all: Mutex<BTreeMap<usize, Out>> = Mutex::new(BTreeMap::new());
    std::thread::scope(|sc| {
        for _ in 0..threads {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= n {
                    break;
                }
                let o = one(&d, first + i as u64, days);
                all.lock().unwrap().insert(i, o);
            });
        }
    });
    let all: Vec<Out> = all.into_inner().unwrap().into_values().collect();
    report(&d, &all, days, a.has("verbose"));
}

fn top(m: &BTreeMap<String, u32>, n: usize) -> Vec<(&String, u32)> {
    let mut v: Vec<_> = m.iter().map(|(k, n)| (k, *n)).collect();
    v.sort_by(|a, b| b.1.cmp(&a.1));
    v.truncate(n);
    v
}
fn quarts(mut v: Vec<i32>) -> String {
    if v.is_empty() {
        return "-".into();
    }
    v.sort();
    let q = |f: f32| v[((v.len() - 1) as f32 * f) as usize];
    format!("min {} / 25% {} / median {} / 75% {} / max {}", q(0.0), q(0.25), q(0.5), q(0.75), q(1.0))
}

fn report(d: &Defs, all: &[Out], days: u32, verbose: bool) {
    let people: Vec<&PersonOut> = all.iter().flat_map(|o| &o.people).collect();
    let sum = |f: &dyn Fn(&Out) -> BTreeMap<String, u32>| {
        let mut m = BTreeMap::new();
        for o in all {
            for (k, v) in f(o) {
                *m.entry(k).or_insert(0) += v;
            }
        }
        m
    };
    let n = people.len().max(1);
    let pd = (n as u32 * days) as f32;
    println!("{} households, {} people, {days} days", all.len(), n);
    let (ns, pt) = all.iter().fold((0u64, 0u64), |a, o| (a.0 + o.ns, a.1 + o.person_ticks));
    let mut worst: Vec<u64> = all.iter().map(|o| o.worst).collect();
    worst.sort();
    println!("speed: {:.2} us per person-tick; slowest tick per household: median {} us, max {} us; save {} kB",
        ns as f64 / pt.max(1) as f64 / 1000.0, worst[worst.len() / 2] / 1000, worst[worst.len() - 1] / 1000, all.iter().map(|o| o.end_size).max().unwrap_or(0) / 1000);
    let deaths: Vec<&String> = all.iter().flat_map(|o| &o.deaths).collect();
    let mut causes: BTreeMap<String, u32> = BTreeMap::new();
    for x in &deaths {
        *causes.entry(x.split(" (").next().unwrap_or("").to_string()).or_default() += 1;
    }
    println!("deaths: {} by cause {causes:?}", deaths.len());
    for x in deaths.iter().filter(|x| !x.starts_with("old age")) {
        println!("  {x}");
    }
    println!("counters: {:?}", sum(&|o| o.count.clone()));
    let need = ["food", "rest", "bathroom", "clean", "fun", "company"];
    let low: Vec<String> = (0..6)
        .map(|i| {
            let h: u32 = people.iter().map(|p| p.low_hours[i]).sum();
            let w = people.iter().max_by_key(|p| p.low_hours[i]).unwrap();
            format!("{} {:.2} (worst {} {:.1})", need[i], h as f32 / pd, w.name, w.low_hours[i] as f32 / days as f32)
        })
        .collect();
    println!("hours a day with a need under 12: {}", low.join(", "));
    println!("funds at the end: {}", quarts(all.iter().map(|o| o.funds.1).collect()));
    println!("change of funds:  {}  in debt: {}", quarts(all.iter().map(|o| o.funds.1 - o.funds.0).collect()), all.iter().filter(|o| o.debt > 0 || o.funds.1 <= 0).count());
    let mut ranks: BTreeMap<usize, u32> = BTreeMap::new();
    for p in people.iter().filter(|p| p.rank > 0 && p.career != "school") {
        *ranks.entry(p.rank).or_default() += 1;
    }
    println!("job ranks: {ranks:?}; grown-ups without a job: {}", people.iter().filter(|p| p.rank == 0 && ["young_adult", "adult"].contains(&p.stage.as_str())).count());
    let moods = sum(&|o| o.moods.clone());
    let all_m: u32 = moods.values().sum();
    println!("moods: {}", top(&moods, 14).iter().map(|(k, n)| format!("{k} {:.0}%", *n as f32 * 100.0 / all_m as f32)).collect::<Vec<_>>().join(", "));
    let mut h: Vec<i32> = people.iter().map(|p| (p.happy * 100.0) as i32).collect();
    h.sort();
    println!("time in a good or neutral mood, %: {}", quarts(h));
    let sl: Vec<String> = (0..24)
        .map(|h| {
            let (a, b) = all.iter().fold((0, 0), |x, o| (x.0 + o.asleep[0][h], x.1 + o.asleep[1][h]));
            format!("{:.0}", a as f32 * 100.0 / b.max(1) as f32)
        })
        .collect();
    println!("asleep by hour, % (teens and up): {}", sl.join(" "));
    let k = d.activities.len();
    if people.is_empty() {
        return;
    }
    for (label, stages) in [("grown", &["young_adult", "adult", "elder"][..]), ("teen", &["teen"][..]), ("child", &["child"][..])] {
        let g: Vec<&&PersonOut> = people.iter().filter(|p| stages.contains(&p.stage.as_str()) && p.alive).collect();
        if g.is_empty() {
            continue;
        }
        let mut u: Vec<(f32, &str)> = (0..k).map(|i| (g.iter().map(|p| p.use_[i]).sum::<f32>() / g.len() as f32 * 100.0, d.activities[i].id.as_str())).collect();
        u.sort_by(|a, b| b.0.total_cmp(&a.0));
        println!("free time {label} ({}): {}", g.len(), u.iter().filter(|x| x.0 >= 0.5).map(|x| format!("{} {:.0}%", x.1, x.0)).collect::<Vec<_>>().join(", "));
    }
    println!("own talk lines per person and day: {:.1}", people.iter().map(|p| p.socials).sum::<u32>() as f32 / pd);
    let acts = sum(&|o| o.acts.clone());
    println!("most common: {}", top(&acts, 22).iter().map(|(k, n)| format!("{k} {:.2}", *n as f32 / pd)).collect::<Vec<_>>().join(", "));
    let never: Vec<&str> = d.interactions.iter().map(|i| i.id.as_str()).filter(|i| !acts.contains_key(*i)).collect();
    println!("never happened ({}): {}", never.len(), never.join(" "));
    let mut most: Vec<&(u32, String)> = all.iter().map(|o| &o.most).collect();
    most.sort_by(|a, b| b.0.cmp(&a.0));
    for m in most.iter().take(5) {
        println!("  most in a day: {}x {}", m.0, m.1);
    }
    let fails = sum(&|o| o.fails.clone());
    println!("failed actions ({:.2} per person and day):", fails.values().sum::<u32>() as f32 / pd);
    for (k, n) in top(&fails, 14) {
        println!("  {n} {k}");
    }
    traits(d, &people, verbose);
    if verbose {
        for o in all {
            println!("seed {}: funds {} -> {} wages {} {}", o.seed, o.funds.0, o.funds.1, o.wages,
                o.people.iter().map(|p| format!("{} {} {}{}", p.name, p.stage, p.career, p.rank)).collect::<Vec<_>>().join("; "));
        }
    }
}

/// Can one tell traits from behaviour? For every trait: is a person's time use closer to the average of its
/// other holders than to that of the rest? Half right would be chance (both groups weigh the same).
fn traits(d: &Defs, people: &[&PersonOut], verbose: bool) {
    let rows: Vec<(Vec<usize>, Vec<f32>)> = people
        .iter()
        .filter(|p| ["young_adult", "adult", "elder", "teen"].contains(&p.stage.as_str()) && p.socials > 0)
        .map(|p| (p.traits.clone(), p.use_.clone()))
        .collect();
    let mut names: Vec<String> = d.activities.iter().map(|a| a.id.clone()).collect();
    names.extend(KINDS.iter().map(|k| format!("says {k}")));
    names.push("sleep".into());
    names.extend(d.moods.iter().map(|m| format!("feels {}", m.id)));
    names.extend(["early to bed".into(), "sleeps in".into()]);
    println!("{}", readable(d, &rows, &names, verbose).1);
}

/// The same for any table: each row the traits of a person and their numbers. Answers the average and a report.
pub fn readable(d: &Defs, table: &[(Vec<usize>, Vec<f32>)], names: &[String], verbose: bool) -> (f32, String) {
    if table.len() < 20 {
        return (0.0, "too few people to read traits".into());
    }
    let k = table[0].1.len();
    let mean = |v: &[&Vec<f32>], i: usize| v.iter().map(|x| x[i]).sum::<f32>() / v.len().max(1) as f32;
    let rows: Vec<&Vec<f32>> = table.iter().map(|p| &p.1).collect();
    let mut z: Vec<Vec<f32>> = vec![vec![0.0; k]; table.len()];
    for i in 0..k {
        let m = mean(&rows, i);
        let sd = (rows.iter().map(|x| (x[i] - m).powi(2)).sum::<f32>() / table.len() as f32).sqrt();
        for (j, r) in rows.iter().enumerate() {
            z[j][i] = if sd > 1e-6 { ((r[i] - m) / sd).clamp(-3.0, 3.0) } else { 0.0 };
        }
    }
    let mut out = vec![];
    for t in 0..d.traits.len() {
        let has: Vec<bool> = table.iter().map(|p| p.0.contains(&t)).collect();
        let n = has.iter().filter(|h| **h).count();
        if n < 4 {
            continue;
        }
        let sum = |yes: bool| -> (Vec<f32>, f32) {
            let mut v = vec![0.0; k];
            let mut c = 0.0;
            for j in (0..z.len()).filter(|j| has[*j] == yes) {
                v.iter_mut().zip(&z[j]).for_each(|(a, b)| *a += b);
                c += 1.0;
            }
            (v, c)
        };
        let both = [sum(false), sum(true)];
        // Averages without the person who is being judged.
        let centre = |yes: bool, skip: usize| -> Vec<f32> {
            let (v, c) = &both[yes as usize];
            let mine = skip < z.len() && has[skip] == yes;
            let c = (c - mine as u8 as f32).max(1.0);
            (0..k).map(|i| (v[i] - if mine { z[skip][i] } else { 0.0 }) / c).collect()
        };
        let mut right = [0usize; 2];
        for j in 0..z.len() {
            let (a, b) = (centre(true, j), centre(false, j));
            // Along the line between both averages: which half?
            let s: f32 = (0..k).map(|i| (z[j][i] - (a[i] + b[i]) / 2.0) * (a[i] - b[i])).sum();
            if (s > 0.0) == has[j] {
                right[has[j] as usize] += 1;
            }
        }
        let acc = (right[1] as f32 / n as f32 + right[0] as f32 / (z.len() - n) as f32) / 2.0;
        let c = centre(true, usize::MAX);
        let mut l: Vec<usize> = (0..k).collect();
        l.sort_by(|x, y| c[*y].abs().total_cmp(&c[*x].abs()));
        let what = l.iter().take(2).map(|b| format!("{} {:+.1}", names[*b], c[*b])).collect::<Vec<_>>().join(", ");
        out.push((acc, d.traits[t].id.clone(), n, what));
    }
    out.sort_by(|a, b| b.0.total_cmp(&a.0));
    let avg = out.iter().map(|o| o.0).sum::<f32>() / out.len().max(1) as f32;
    let mut text = format!("traits told from behaviour: {:.0}% right on average over {} traits (50% = chance)", avg * 100.0, out.len());
    let show = |l: &[(f32, String, usize, String)]| l.iter().map(|o| format!("{} {:.0}% ({}: {})", o.1, o.0 * 100.0, o.2, o.3)).collect::<Vec<_>>().join("; ");
    let m = if verbose { out.len() } else { 10.min(out.len()) };
    text += &format!("\n  best: {}", show(&out[..m]));
    if !verbose {
        text += &format!("\n  worst: {}", show(&out[out.len() - m..]));
    }
    (avg, text)
}
