//! Reports on how the town lives: `simcli pulse` (where everybody is, hour by hour) and `simcli townsoak` (years).
use crate::Args;
use simcore::clock::*;
use simcore::defs::*;
use simcore::place::ItemLoc;
use simcore::Sim;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Instant;

#[derive(Default, Clone)]
pub struct Tally {
    pub ticks: u64,
    pub ns: u64,
    /// Ticks by duration: under 1, 2, 4, 8, 16 ms, more.
    pub slow: [u64; 6],
    pub worst: f64,
    /// Hour -> place -> person-samples.
    pub hours: BTreeMap<u32, BTreeMap<String, u32>>,
    pub moods: BTreeMap<String, u32>,
    pub samples: u32,
    pub pop: Vec<usize>,
    pub stuck: u32,
    pub same: BTreeMap<u32, (u32, f32, f32, u32)>,
    pub audit: BTreeMap<String, u32>,
    pub buffs: BTreeMap<String, u32>,
    pub empty: BTreeMap<String, u32>,
    pub dull: BTreeMap<String, u32>,
    pub doing: BTreeMap<String, u32>,
    /// Rest by hour: sum, count; and the exhausted.
    pub rest: BTreeMap<u32, (f32, u32)>,
    pub worn: BTreeMap<String, u32>,
}

pub fn place_of(s: &Sim, id: u32) -> &'static str {
    let p = s.w.p(id);
    if p.out {
        return "away";
    }
    if p.lot == 0 {
        return "street";
    }
    if p.asleep {
        return "asleep";
    }
    if s.w.home_lot(id) == p.lot {
        return "home";
    }
    match s.w.lot(p.lot).map(|l| l.kind.as_str()) {
        Some("home") => "visiting",
        Some(k) => ["cafe", "shop", "clinic", "school", "gym", "library", "office", "park"].into_iter().find(|x| *x == k).unwrap_or("elsewhere"),
        None => "elsewhere",
    }
}

pub fn run_days(s: &mut Sim, days: f32, t: &mut Tally, timed: bool) {
    let ticks = (days * TICKS_PER_DAY as f32) as u32;
    s.w.listen = false;
    for k in 0..ticks {
        if timed {
            let a = Instant::now();
            s.step(1);
            let ns = a.elapsed().as_nanos() as u64;
            t.ns += ns;
            let ms = ns as f64 / 1e6;
            t.worst = t.worst.max(ms);
            t.slow[[1.0, 2.0, 4.0, 8.0, 16.0].iter().position(|x| ms < *x).unwrap_or(5)] += 1;
        } else {
            s.step(1);
        }
        t.ticks += 1;
        if k % 100 == 0 {
            let h = hour(s.w.tick) as u32;
            for id in s.w.people.iter().filter(|p| !p.dead).map(|p| p.id).collect::<Vec<_>>() {
                *t.hours.entry(h).or_default().entry(place_of(s, id).into()).or_default() += 1;
                let p = s.w.p(id);
                if p.present() && !p.asleep {
                    let m = &s.d.moods[p.mood.i()].id;
                    *t.moods.entry(m.clone()).or_default() += 1;
                    t.samples += 1;
                    if p.needs[0] < 12.0 { *t.empty.entry(format!("{} {} {:?} h{}", p.first, p.last, p.stage, h / 4 * 4)).or_default() += 1; }
                    let r = t.rest.entry(h).or_default();
                    *r = (r.0 + p.needs[1], r.1 + 1);
                    if p.needs[1] < 12.0 { *t.worn.entry(format!("{} h{h} {}", p.first, p.action.as_ref().map(|a| s.d.act(a.order.act).id.clone()).unwrap_or_default())).or_default() += 1; }
                    if p.needs[4] < 15.0 { *t.dull.entry(format!("{} {:?}", p.first, p.stage)).or_default() += 1; }
                    for b in &p.buffs {
                        let def = &s.d.moodlets[b.def.i()];
                        if s.d.moods[def.mood.i()].feel == "bad" {
                            *t.buffs.entry(def.id.clone()).or_default() += (b.n * 10.0) as u32;
                        }
                    }
                    if p.lot == 0 {
                        let k = p.action.as_ref().map(|a| s.d.act(a.order.act).id.clone()).unwrap_or("nothing".into());
                        *t.doing.entry(k).or_default() += 1;
                    }
                }
                // Stuck: walking for an hour and hardly moved.
                let e = t.same.entry(id).or_insert((0, 0.0, 0.0, 0));
                let moved = (e.1 - p.x).abs() + (e.2 - p.z).abs() > 0.4;
                *e = (0, p.x, p.z, if p.walk.is_some() && !moved { e.3 + 1 } else { 0 });
                if e.3 == 3 {
                    t.stuck += 1;
                }
            }
        }
        if k % 6_000 == 3_000 {
            for x in s.w.audit(&s.d) {
                let key: String = x.split_whitespace().skip(1).collect::<Vec<_>>().join(" ");
                *t.audit.entry(key).or_default() += 1;
            }
            t.pop.push(s.w.people.iter().filter(|p| !p.dead && p.home != 0).count());
        }
    }
}

pub fn show_hours(t: &Tally) {
    const P: [&str; 13] = ["asleep", "home", "visiting", "street", "away", "cafe", "shop", "clinic", "school", "gym", "library", "office", "park"];
    print!("hour");
    for p in P { print!(" {:>7}", &p[..p.len().min(7)]) }
    println!("   (average people)");
    for (h, m) in &t.hours {
        let all: u32 = m.values().sum();
        let pop = t.pop.iter().sum::<usize>() as f32 / t.pop.len().max(1) as f32;
        print!("{h:>4}");
        for p in P { let v = m.get(p).copied().unwrap_or(0) as f32 / all.max(1) as f32 * pop; if v < 0.05 { print!("       .") } else { print!(" {v:>7.1}") } }
        println!();
    }
}
pub fn show_rest(s: &Sim, t: &Tally) {
    let c = &s.w.count;
    println!("ticks {} average {:.3} ms, worst {:.1} ms, by ms <1 <2 <4 <8 <16 more: {:?}", t.ticks, t.ns as f64 / 1e6 / t.ticks.max(1) as f64, t.worst, t.slow);
    let mut m: Vec<_> = t.moods.iter().collect();
    m.sort_by(|a, b| b.1.cmp(a.1));
    println!("moods {}", m.iter().map(|x| format!("{} {:.0}%", x.0, *x.1 as f32 * 100.0 / t.samples.max(1) as f32)).collect::<Vec<_>>().join(", "));
    let top = |m: &BTreeMap<String, u32>| {
        let mut m: Vec<_> = m.iter().collect();
        m.sort_by(|a, b| b.1.cmp(a.1));
        m.iter().take(16).map(|x| format!("{} {}", x.0, x.1)).collect::<Vec<_>>().join(", ")
    };
    println!("bad moodlets {}", top(&t.buffs));
    println!("rest by hour {}", t.rest.iter().map(|(h, r)| format!("{h}:{:.0}", r.0 / r.1 as f32)).collect::<Vec<_>>().join(" "));
    println!("worn out {}", top(&t.worn));
    println!("hungry {}", top(&t.empty));
    println!("bored {}", top(&t.dull));
    println!("in the street {}", top(&t.doing));
    println!("teleports {} stuck {} squeezes {} failed paths {} failed actions {} of {}", c.teleports, t.stuck, c.squeezes, c.failed_paths, c.failed_actions, c.failed_actions + c.finished_actions);
    println!("deaths {:?} births {} promotions {} fired {} meals {} burnt {} accidents {} rescues {}", c.deaths, c.births, c.promotions, c.fired, c.meals, c.burnt, c.accidents, c.rescues);
    println!("more {:?}", c.more);
    if !t.audit.is_empty() { println!("AUDIT {:?}", t.audit.iter().take(12).collect::<Vec<_>>()) }
}

pub fn pulse(d: Arc<Defs>, a: &Args, seed: u64, days: f32) -> Result<(), String> {
    let mut s = Sim::start(d, seed)?;
    let mut t = Tally::default();
    run_days(&mut s, days, &mut t, true);
    show_hours(&t);
    show_rest(&s, &t);
    println!("items lying about {}", s.w.items.iter().filter(|i| !matches!(i.loc, ItemLoc::Hand(_))).count());
    if a.has("news") {
        for n in s.w.notices.iter() { println!("  {} {}", hhmm(n.t), n.text) }
    }
    Ok(())
}
