//! `simcli townsoak --towns N --days D --threads T [--seed S]`: many towns side by side, one report for docs/SOAK.md.
use crate::town_soak::place_of;
use crate::{soak, Args};
use simcore::clock::*;
use simcore::defs::*;
use simcore::state::Bond;
use simcore::Sim;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

const TONES: [&str; 7] = ["friendly", "funny", "mean", "romantic", "deep", "family", "kid"];
const WITH: [&str; 7] = ["partner", "kin", "housemate", "friend", "acquaintance", "stranger", "someone disliked"];
const PLACES: [&str; 8] = ["home", "visiting", "cafe", "shop", "gym", "library", "park", "street"];

#[derive(Default)]
struct Life {
    says: [u32; TONES.len()],
    with: [u32; WITH.len()],
    at: [u32; PLACES.len()],
    met: std::collections::BTreeSet<u32>,
    late: u32,
    early: u32,
    samples: u32,
    parties: u32,
    /// How often they do things that need nothing but themselves.
    habits: BTreeMap<String, u32>,
}

#[derive(Default)]
struct Town {
    seed: u64,
    pop: Vec<usize>,
    count: BTreeMap<String, u32>,
    deaths: BTreeMap<String, u32>,
    hungry: f32,
    famished: Vec<String>,
    stuck: Vec<String>,
    audit: Vec<String>,
    hours: BTreeMap<u32, BTreeMap<String, u32>>,
    funds: Vec<i32>,
    debt: u32,
    slow: [u64; 6],
    worst: f64,
    spikes: Vec<String>,
    ns: u64,
    rows: Vec<(Vec<usize>, Vec<f32>)>,
    couples: usize,
    /// Romance and friendship of every couple at the end.
    love: Vec<i32>,
    like: Vec<i32>,
    save: usize,
    /// How often one person did the same thing to the same target in one day.
    again: BTreeMap<(u32, u64, String, u64), u32>,
}

fn one(d: &Arc<Defs>, seed: u64, days: u32, shuffle: bool) -> Town {
    // AW_TRACE=5748,1109 prints what these people do.
    let trace: Vec<u64> = std::env::var("AW_TRACE").unwrap_or_default().split(',').filter_map(|x| x.parse().ok()).collect();
    let mut faults = std::collections::BTreeSet::new();
    let mut s = Sim::start(d.clone(), seed).unwrap();
    let mut o = Town { seed, ..Default::default() };
    if shuffle {
        // Other characters in the same bodies, so that a trait is not just "Percival".
        for id in s.w.people.iter().filter(|p| p.regular.is_none()).map(|p| p.id).collect::<Vec<_>>() {
            let n = s.w.p(id).traits.len();
            let mut l = vec![];
            while l.len() < n {
                match s.w.random_trait(d, &l) {
                    Some(t) => l.push(t),
                    None => break,
                }
            }
            s.w.pm(id).traits = l;
            s.w.refresh_person(d, id);
        }
    }
    s.w.listen = true;
    let mut lives: BTreeMap<u32, Life> = BTreeMap::new();
    let mut still: BTreeMap<u32, (f32, f32, u32)> = BTreeMap::new();
    let mut ring: BTreeMap<u64, Vec<String>> = BTreeMap::new();
    let away = ["sleep", "work", "school", "nap", "idle"];
    for k in 0..days * TICKS_PER_DAY {
        let a = Instant::now();
        s.step(1);
        let ns = a.elapsed().as_nanos() as u64;
        o.ns += ns;
        let ms = ns as f64 / 1e6;
        o.worst = o.worst.max(ms);
        if ms >= 12.0 {
            o.spikes.push(format!("{:.0} ms day {} {}", ms, day(s.w.tick), hhmm(s.w.tick)));
        }
        o.slow[[1.0, 2.0, 4.0, 8.0, 16.0].iter().position(|x| ms < *x).unwrap_or(5)] += 1;
        for e in std::mem::take(&mut s.w.events) {
            if trace.contains(&e["who"].as_u64().unwrap_or(0)) && matches!(e["k"].as_str(), Some("start" | "failed" | "end")) {
                let p = s.w.p(e["who"].as_u64().unwrap() as u32);
                println!("{seed} day {} {} {} {} {}{} {:?} lot {} l{} {:.1},{:.1} home {}", day(s.w.tick), hhmm(s.w.tick), p.first, e["k"].as_str().unwrap(), e["act"].as_str().unwrap_or(""), if e["done"] == false { " (cut short)" } else { e["why"].as_str().unwrap_or("") }, p.needs.map(|n| n as i32), p.lot, p.l, p.x, p.z, s.w.home_lot(p.id));
            }
            if e["k"] == "failed" && e["why"] == "there is no way home" && trace.contains(&e["who"].as_u64().unwrap()) {
                let lot = s.w.p(e["who"].as_u64().unwrap() as u32).lot;
                println!("CROWD {:?}", s.w.people.iter().filter(|p| p.lot == lot && p.present()).map(|p| (p.first.clone(), p.id, p.x, p.z, p.l, p.posture, p.carrier, s.w.doing(d, p.id), p.walk.is_some())).collect::<Vec<_>>());
                let g = s.w.lot(lot).unwrap().gate_world();
                println!("GATE {g:?} {:?}", s.w.objects.iter().filter(|o| o.lot == lot && o.pos().dist(g) < 2.5).map(|o| (o.id, d.obj(o.def).id.clone(), o.x, o.z, o.level, o.rot)).collect::<Vec<_>>());
                println!("LOT {:?} {:?}", s.w.lot(lot).map(|l| (l.name.clone(), l.kind.clone(), l.gate, l.x, l.z, l.w, l.d)), s.w.cache(lot).map(|c| (c.main, c.door, c.nav.links.len())));
            }
            if let ("start" | "stop" | "failed" | "end", Some(w)) = (e["k"].as_str().unwrap_or(""), e["who"].as_u64()) {
                let l = ring.entry(w).or_default();
                l.push(format!("{} {} {}{}", hhmm(s.w.tick), e["k"].as_str().unwrap(), e["act"].as_str().unwrap_or(""), if e["done"] == false { " (cut short)" } else { "" }));
                if l.len() > 40 {
                    l.remove(0);
                }
            }
            if e["k"] == "start" && e["by"] != "player" && e["target"].as_u64().unwrap_or(0) != 0 && d.act_named(e["act"].as_str().unwrap_or("")).is_some_and(|a| d.act(a).activity != d.k.work) {
                *o.again.entry((day(s.w.tick), e["who"].as_u64().unwrap_or(0), e["act"].as_str().unwrap_or("").into(), e["target"].as_u64().unwrap())).or_default() += 1;
            }
            if e["k"] == "start" && e["by"] == "auto" {
                *lives.entry(e["who"].as_u64().unwrap_or(0) as u32).or_default().habits.entry(e["act"].as_str().unwrap_or("").into()).or_default() += 1;
            }
            if e["k"] == "say" && e["reply"] != true {
                let (a, b) = (e["who"].as_u64().unwrap_or(0) as u32, e["to"].as_u64().unwrap_or(0) as u32);
                if b == 0 || s.w.people.get(a).is_none() || s.w.people.get(b).is_none() {
                    continue;
                }
                let l = lives.entry(a).or_default();
                if let Some(i) = TONES.iter().position(|t| e["tone"] == **t) {
                    l.says[i] += 1;
                }
                let f = s.w.friend(a, b);
                let w = if s.w.p(a).partner == b { 0 } else if s.w.is_kin(a, b) { 1 } else if s.w.p(a).home == s.w.p(b).home { 2 } else if f < -10.0 { 6 } else if f > 40.0 { 3 } else if f > 12.0 { 4 } else { 5 };
                l.with[w] += 1;
                l.met.insert(b);
            }
        }
        if k % 100 == 0 {
            let h = hour(s.w.tick) as u32;
            for id in s.w.people.iter().filter(|p| !p.dead && p.regular.is_none()).map(|p| p.id).collect::<Vec<_>>() {
                let place = place_of(&s, id);
                *o.hours.entry(h).or_default().entry(place.into()).or_default() += 1;
                let p = s.w.p(id);
                o.hungry = o.hungry.max(p.starving);
                if p.starving > 2.5 && k % 600 == 0 && o.famished.len() < 8 {
                    o.famished.push(format!("day {} {h} h: {} ({}, {}) {:.0} h without food, {} at {place}, money {}, autonomy {}, kitchen {}, offers {}", day(s.w.tick), p.first, p.stage.id(), p.home, p.starving, s.w.doing(d, id), s.w.home_of(id).map(|h| h.funds).unwrap_or(0), s.w.autonomy_of(id), kitchen(&s, id), s.w.offers(d, id, 5).iter().map(|o| format!("{} {:.2}", d.act(o.act).id, o.score)).collect::<Vec<_>>().join(" ")));
                    let r: Vec<String> = p.recent.iter().rev().take(14).map(|r| format!("{} {}", hhmm(r.t), d.act(r.act).id)).collect();
                    o.famished.push(format!("  traits {:?} needs {:?}; now since {} step {} phase {} walk {:?} next in {} post {:?} slot {:?}; before: {}", p.traits.iter().map(|t| d.traits[t.i()].id.clone()).collect::<Vec<_>>(), p.needs.map(|n| n as i32), p.action.as_ref().map(|a| hhmm(a.started)).unwrap_or_default(), p.action.as_ref().map(|a| a.pc).unwrap_or(0), p.action.as_ref().map(|a| a.phase).unwrap_or(0), p.walk.as_ref().map(|w| (w.path.len(), w.i, w.wait, w.stuck)), p.next as i64 - s.w.tick as i64, p.posture, p.slot, r.join(", ") + " ## " + &ring.get(&(id as u64)).map(|l| l.join(", ")).unwrap_or_default()));
                }
                let l = lives.entry(id).or_default();
                l.samples += 1;
                if !s.w.on_duty(id) {
                    if let Some(i) = PLACES.iter().position(|x| *x == place) {
                        l.at[i] += 1;
                    }
                }
                l.parties += (p.party != 0) as u32;
                if h >= 21 && p.asleep {
                    l.early += 1;
                }
                if (6..10).contains(&h) && p.asleep {
                    l.late += 1;
                }
                let e = still.entry(id).or_default();
                let moved = (e.0 - p.x).abs() + (e.1 - p.z).abs() > 0.4;
                *e = (p.x, p.z, if p.walk.is_some() && !moved { e.2 + 1 } else { 0 });
                if e.2 == 3 {
                    let near: Vec<String> = s.w.people.iter().filter(|q| q.id != id && q.present() && q.lot == p.lot && q.l == p.l && q.pos().dist(p.pos()) < 1.2).map(|q| format!("{} {:.2},{:.2} walks {} {:?}", q.first, q.x, q.z, q.walk.is_some(), q.posture)).collect();
                    let way: Vec<String> = p.walk.iter().flat_map(|w| w.path[w.i.min(w.path.len())..].iter().take(4).map(|q| format!("{:.2},{:.2},{}", q.x, q.z, q.l))).collect();
                    o.stuck.push(format!("{} {} ({}) at {:.2},{:.2} l{}: {}; way {:?} {:?}; near {:?}", s.w.tick, p.first, id, p.x, p.z, p.l, s.w.doing(d, id), way, p.walk.as_ref().map(|w| (w.wait, w.stuck, w.squeeze)), near));
                }
            }
        }
        if k % TICKS_PER_HOUR == 0 && o.audit.len() < 5 {
            o.audit.extend(s.w.audit(d));
        }
        if !trace.is_empty() && k % 100 == 0 {
            for f in s.w.lots.iter().flat_map(|l| s.w.faults(d, l.id).into_iter().map(|f| (l.id, f))).map(|f| format!("{f:?}")) {
                if !faults.contains(&f) {
                    println!("{seed} FAULT day {} {} {f}", day(s.w.tick), hhmm(s.w.tick));
                    faults.insert(f);
                }
            }
        }
        if k % TICKS_PER_DAY == 0 {
            o.pop.push(s.w.population());
        }
    }
    let c = &s.w.count;
    o.deaths = c.deaths.iter().map(|(k, v)| (k.clone(), *v)).collect();
    o.count = c.more.iter().map(|(k, v)| (k.clone(), *v)).collect();
    for (k, v) in [("births", c.births), ("meals", c.meals), ("burnt", c.burnt), ("teleports", c.teleports), ("rescues", c.rescues), ("fired", c.fired), ("promotions", c.promotions), ("accidents", c.accidents), ("failed_paths", c.failed_paths)] {
        o.count.insert(k.into(), v);
    }
    o.funds = s.w.homes.iter().filter(|h| h.lot != 0 && !h.members.is_empty()).map(|h| h.funds).collect();
    o.debt = s.w.homes.iter().filter(|h| h.debt > 0).count() as u32;
    for r in s.w.rels.iter().filter(|r| matches!(r.bond, Bond::Dating | Bond::Engaged | Bond::Married)) {
        o.love.push(r.romance as i32);
        o.like.push(r.friend as i32);
    }
    o.couples = s.w.rels.iter().filter(|r| matches!(r.bond, Bond::Dating | Bond::Engaged | Bond::Married)).count();
    for p in s.w.people.iter().filter(|p| !p.dead && p.regular.is_none() && p.stage >= Stage::Teen) {
        let Some(l) = lives.get(&p.id).filter(|l| l.samples > 7 * 144) else { continue };
        let mut u: Vec<f32> = p.time_use.iter().enumerate().map(|(i, m)| if away.contains(&d.activities[i].id.as_str()) { 0.0 } else { *m as f32 }).collect();
        let sum: f32 = u.iter().sum::<f32>().max(1.0);
        u.iter_mut().for_each(|x| *x /= sum);
        let n = l.says.iter().sum::<u32>().max(1) as f32;
        u.extend(l.says.iter().map(|x| *x as f32 / n));
        u.extend(l.with.iter().map(|x| *x as f32 / n));
        let m = l.samples as f32;
        u.extend(l.at.iter().map(|x| *x as f32 / m));
        u.extend([n / m, l.met.len() as f32, l.late as f32 / m, l.early as f32 / m, l.parties as f32 / m]);
        u.extend(habits(d).iter().map(|h| l.habits.get(h).copied().unwrap_or(0) as f32 / m));
        o.rows.push((p.traits.iter().map(|t| t.i()).collect(), u));
    }
    o.save = s.save().len();
    o
}

/// What a hungry person has to cook on, and in what state.
fn kitchen(s: &Sim, id: u32) -> String {
    let home = s.w.home_lot(id);
    s.w.objects
        .iter()
        .filter(|o| o.lot == home && ["fridge", "stove"].iter().any(|t| s.d.obj(o.def).has(s.d.tag(t))))
        .map(|o| {
            format!("{}{}{}", s.d.obj(o.def).id, if o.broken { " broken" } else { "" }, if o.fire > 0.0 { " burning" } else { "" })
        })
        .collect::<Vec<_>>()
        .join("+")
}

/// Interactions people do with themselves alone: the quirks one sees.
fn habits(d: &Defs) -> Vec<String> {
    d.on_me.iter().map(|a| d.act(*a)).filter(|i| !i.hidden).map(|i| i.id.clone()).collect()
}

fn names(d: &Defs) -> Vec<String> {
    let mut l: Vec<String> = d.activities.iter().map(|a| a.id.clone()).collect();
    l.extend(TONES.iter().map(|k| format!("says {k}")));
    l.extend(WITH.iter().map(|k| format!("to {k}")));
    l.extend(PLACES.iter().map(|k| format!("at {k}")));
    l.extend(["talkative", "people met", "sleeps in", "early to bed", "parties"].map(String::from));
    l.extend(habits(d));
    l
}

fn spread(mut v: Vec<i32>) -> String {
    v.sort();
    if v.is_empty() {
        return "-".into();
    }
    let q = |f: f32| v[((v.len() - 1) as f32 * f) as usize];
    format!("min {} / 10% {} / median {} / 90% {} / max {}", q(0.0), q(0.1), q(0.5), q(0.9), q(1.0))
}

pub fn run(d: Arc<Defs>, a: &Args) {
    let n = a.num("towns", 10.0) as usize;
    let days = a.num("days", 28.0) as u32;
    let first = a.num("seed", 100.0) as u64;
    let next = AtomicUsize::new(0);
    let all: Mutex<BTreeMap<usize, Town>> = Mutex::new(BTreeMap::new());
    std::thread::scope(|sc| {
        for _ in 0..(a.num("threads", 3.0) as usize).max(1) {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= n {
                    break;
                }
                // Two as they are in the box, the others with characters dealt anew.
                let o = one(&d, first + i as u64, days, i >= 2);
                all.lock().unwrap().insert(i, o);
            });
        }
    });
    let all: Vec<Town> = all.into_inner().unwrap().into_values().collect();
    let mut sum: BTreeMap<String, u32> = BTreeMap::new();
    let mut deaths: BTreeMap<String, u32> = BTreeMap::new();
    println!("{n} towns, {days} days each, seeds {first} to {}", first + n as u64 - 1);
    for t in &all {
        let g = |k: &str| t.count.get(k).copied().unwrap_or(0);
        println!(
            "  seed {}: people {} -> {} (least {}, most {}), deaths {:?}, births {}, adopted {}, couples {} (now {}), weddings {}, partings {}, newcomers {}+{}, teleports {}, stuck {}, longest hunger {:.1} h, save {} kB",
            t.seed, t.pop[0], t.pop.last().unwrap(), t.pop.iter().min().unwrap(), t.pop.iter().max().unwrap(), t.deaths, g("births"), g("adoptions"), g("couples"), t.couples, g("weddings"),
            g("break_ups") + g("divorces"), g("newcomers"), g("lodgers"), g("teleports"), t.stuck.len(), t.hungry, t.save / 1000
        );
        for x in t.stuck.iter().take(3) {
            println!("    stuck {x}");
        }
        for x in &t.famished {
            println!("    hungry {x}");
        }
        for x in t.audit.iter().take(3) {
            println!("    AUDIT {x}");
        }
        for (k, v) in &t.count {
            *sum.entry(k.clone()).or_default() += v;
        }
        for (k, v) in &t.deaths {
            *deaths.entry(k.clone()).or_default() += v;
        }
    }
    let mut again: Vec<_> = all.iter().flat_map(|t| t.again.iter().map(|(k, n)| (*n, t.seed, k))).filter(|x| x.0 >= 8).collect();
    again.sort_by(|a, b| b.0.cmp(&a.0).then(a.cmp(b)));
    println!("the same thing done to the same target 8 times or more in a day: {}", again.len());
    for (n, seed, (day, who, act, target)) in again.iter().take(8) {
        println!("  {n}x {act} on {target} by {who}, day {day}, seed {seed}");
    }
    let per = (n as f32 * days as f32).max(1.0);
    println!("deaths by cause: {deaths:?}");
    println!("per town and day: {}", sum.iter().map(|(k, v)| format!("{k} {:.2}", *v as f32 / per)).collect::<Vec<_>>().join(", "));
    println!("money of a household at the end: {}; households in debt {}", spread(all.iter().flat_map(|t| t.funds.clone()).collect()), all.iter().map(|t| t.debt).sum::<u32>());
    println!("couples: romance {}; friendship {}", spread(all.iter().flat_map(|t| t.love.clone()).collect()), spread(all.iter().flat_map(|t| t.like.clone()).collect()));
    let cols = ["asleep", "home", "visiting", "street", "away", "cafe", "shop", "clinic", "school", "gym", "library", "office", "park"];
    println!("people by hour (average per town)\n  hour {}", cols.map(|c| format!("{:>8}", &c[..c.len().min(8)])).join(""));
    for h in 0..24 {
        let line = cols.map(|c| {
            let v: u32 = all.iter().filter_map(|t| t.hours.get(&h).and_then(|m| m.get(c))).sum();
            format!("{:>8.1}", v as f32 / (per * 6.0))
        });
        println!("  {h:>4} {}", line.join(""));
    }
    let mut slow = [0u64; 6];
    all.iter().for_each(|t| t.slow.iter().enumerate().for_each(|(i, x)| slow[i] += x));
    println!(
        "ticks: average {:.4} ms, worst {:.1} ms; by ms <1 {} <2 {} <4 {} <8 {} <16 {} more {}",
        all.iter().map(|t| t.ns).sum::<u64>() as f64 / 1e6 / slow.iter().sum::<u64>().max(1) as f64,
        all.iter().map(|t| t.worst).fold(0.0, f64::max), slow[0], slow[1], slow[2], slow[3], slow[4], slow[5]
    );
    println!("slowest: {}", all.iter().flat_map(|t| t.spikes.iter().take(6).cloned()).collect::<Vec<_>>().join(", "));
    let rows: Vec<_> = all.iter().enumerate().filter(|(i, _)| *i >= 2 || n < 4).flat_map(|(_, t)| t.rows.clone()).collect();
    println!("{} grown-ups and teens; only what they do, say, where and with whom, no moods", rows.len());
    println!("{}", soak::readable(&d, &rows, &names(&d), a.has("verbose")).1);
}

/// For the test: the average only.
#[cfg(test)]
pub fn readability(d: &Arc<Defs>, towns: u64, days: u32) -> (f32, String) {
    let l: Mutex<BTreeMap<u64, Town>> = Mutex::new(BTreeMap::new());
    let next = std::sync::atomic::AtomicU64::new(0);
    std::thread::scope(|sc| {
        for _ in 0..3 {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= towns {
                    break;
                }
                let o = one(d, 500 + i, days, true);
                l.lock().unwrap().insert(i, o);
            });
        }
    });
    let rows: Vec<_> = l.into_inner().unwrap().into_values().flat_map(|t| t.rows).collect();
    soak::readable(d, &rows, &names(d), false)
}
