//! Random orders, sensible and silly, with checks after each of them. `simcli fuzz --seeds N [--orders N] [--first N]`;
//! a short run belongs to the tests. A fault is reported with its seed and the last orders, so it can be played again.
use serde_json::{json, Value};
use simcore::defs::*;
use simcore::rng::Rng;
use simcore::Sim;
use std::sync::Arc;

/// Words that stand for something that exists (mostly): $p person, $h household, $l lot, $o object, $i item, $x and $z metres on
/// a lot, $t tile, $n any number, $w any word.
const ORDERS: &str = r##"[
{"cmd":"queue","person":"$p","interaction":"$act","object":"$o","choice":"$recipe","now":"$b"},
{"cmd":"queue","person":"$p","interaction":"$act","object":"$o"},
{"cmd":"queue","person":"$p","interaction":"$act","target":"$p"},
{"cmd":"queue","person":"$p","interaction":"$act","item":"$i"},
{"cmd":"queue","person":"$p","interaction":"$act"},
{"cmd":"social","person":"$p","target":"$p","social":"$social"},
{"cmd":"social","person":"$p","target":"$p","social":"$social"},
{"cmd":"go","person":"$p","x":"$x","z":"$z","level":"$lv"},
{"cmd":"cancel","person":"$p","order":0},
{"cmd":"cancel_all","person":"$p"},
{"cmd":"invite","person":"$p","guest":"$p","lot":"$l","stay":"$b"},
{"cmd":"accept_job","person":"$p","career":"$career"},
{"cmd":"quit_job","person":"$p"},
{"cmd":"pay_bills","home":"$h"},
{"cmd":"set_autonomy","person":"$p","level":"$lv"},
{"cmd":"set_autonomy","home":"$h","level":"$lv"},
{"cmd":"settings","autonomy":"$lv","lifespan":"$life","death":"$b","neighbours":"$b","active":"$h"},
{"cmd":"settings","ageing":"$n","fires":"$b","free_life_choices":"$b"},
{"cmd":"random_person","stage":"$stage"},
{"cmd":"create_household","name":"$w","lot":"$l","funds":"$n","people":[{"first":"Ada","stage":"$stage","traits":["$trait","$trait"],"career":"$career"},{"first":"$w","stage":"$stage","age":"$n"}],"ties":[{"between":[0,1],"friend":"$n","romance":"$n","bond":"$bond"}]},
{"cmd":"create_person","home":"$h","person":{"stage":"$stage","traits":["$trait"]}},
{"cmd":"move_in","home":"$h","lot":"$l","swap":"$b"},
{"cmd":"move_out","home":"$h","lot":"$l"},
{"cmd":"move_out","home":"$h","homeless":"$b"},
{"cmd":"move_person","person":"$p","home":"$h"},
{"cmd":"place","lot":"$l","def":"$def","x":"$x","z":"$z","rot":"$lv","level":0},
{"cmd":"place","lot":"$l","def":"$def","x":"$x","z":"$z","rot":"$lv","level":0},
{"cmd":"move","object":"$o","x":"$x","z":"$z","rot":"$lv","level":0},
{"cmd":"sell","object":"$o"},
{"cmd":"wall","lot":"$l","from":["$t","$t"],"to":["$t","$t"],"level":0,"paint":["wall_siding","wall_sage"]},
{"cmd":"room","lot":"$l","rect":["$t","$t",4,3],"level":0,"paint":["wall_siding","wall_sage"],"floor":"floor_oak"},
{"cmd":"delete_wall","lot":"$l","from":["$t","$t"],"to":["$t","$t"],"level":0},
{"cmd":"opening","lot":"$l","at":["$t","$t"],"along":"$axis","def":"$def","level":0},
{"cmd":"floor","lot":"$l","rect":["$t","$t","$t","$t"],"mat":"floor_oak","level":"$lv"},
{"cmd":"paint_room","lot":"$l","at":["$t","$t"],"mat":"wall_sage","level":0},
{"cmd":"levels","lot":"$l","levels":"$lv"},
{"cmd":"rename_lot","lot":"$l","name":"$w"},
{"cmd":"undo"}, {"cmd":"undo"}, {"cmd":"redo"},
{"cmd":"answer_door","person":"$p","guest":"$p"},
{"cmd":"turn_away","person":"$p","guest":"$p"},
{"cmd":"ask_leave","person":"$p","guest":"$p"},
{"cmd":"call","person":"$p","target":"$p"},
{"cmd":"travel","people":["$p","$p"],"lot":"$l"},
{"cmd":"travel","people":["$p"],"lot":"$l"},
{"cmd":"host_party","person":"$p","kind":"$party","guests":["$p","$p","$p"],"hours_from_now":"$lv","lot":"$l"},
{"cmd":"join_club","person":"$p","club":"$club"},
{"cmd":"leave_club","person":"$p","club":"$club"},
{"cmd":"plead","person":"$p","target":"$p"},
{"cmd":"adopt","person":"$p","stage":"$stage"},
{"cmd":"split_household","people":["$p"],"lot":"$l","name":"$w"},
{"cmd":"merge_households","from":"$h","into":"$h"},
{"cmd":"retire","person":"$p"},
{"cmd":"extinguish","person":"$p","object":"$o"},
{"cmd":"set_looks","person":"$p","first":"$w","outfit":"$w"},
{"cmd":"set_ambition","person":"$p","ambition":"$w"},
{"cmd":"decide","decision":"$dec","option":"$yes"},
{"cmd":"$w","person":"$n"}
]"##;

/// What was going on when everything stopped.
static LAST: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

struct Fuzz {
    rng: Rng,
    orders: Vec<Value>,
}

impl Fuzz {
    fn one<'a, T>(&mut self, l: &'a [T]) -> &'a T {
        let i = self.rng.below(l.len());
        &l[i]
    }

    fn id(&mut self, l: Vec<u32>) -> Value {
        // Now and then an id of something else, or of nothing.
        if l.is_empty() || self.rng.chance(0.02) {
            return json!(self.rng.below(5000));
        }
        json!(*self.one(&l))
    }

    fn word(&mut self, s: &Sim, w: &str) -> Value {
        let d = s.d.clone();
        let w0 = &s.w;
        match w {
            "$p" => {
                // The played household and those near it, mostly: that is where orders meet.
                let mine: Vec<u32> = w0.homes.get(w0.settings.active).map(|h| h.members.clone()).unwrap_or_default();
                let l = if self.rng.chance(0.6) && !mine.is_empty() { mine } else { w0.people.iter().map(|p| p.id).collect() };
                self.id(l)
            }
            "$h" => self.id(w0.homes.iter().map(|h| h.id).collect()),
            "$l" => self.id(w0.lots.iter().map(|h| h.id).chain([0]).collect()),
            "$o" => {
                let lot = w0.homes.get(w0.settings.active).map_or(0, |h| h.lot);
                let near = self.rng.chance(0.7);
                self.id(w0.objects.iter().filter(|o| !near || o.lot == lot).map(|o| o.id).collect())
            }
            "$i" => self.id(w0.items.iter().map(|h| h.id).collect()),
            "$dec" => self.id(w0.decisions.iter().map(|x| x.id).collect()),
            "$act" => json!(self.one(&d.interactions).id),
            "$social" => json!(self.one(&d.socials).id),
            "$recipe" => json!(self.one(&d.recipes).id),
            "$career" => json!(self.one(&d.careers).id),
            "$trait" => json!(self.one(&d.traits).id),
            "$def" => json!(self.one(&d.objects).id),
            "$club" => json!(self.one(&d.clubs).id),
            "$party" => json!(self.one(&d.parties).id),
            "$stage" => json!(self.one(&["baby", "toddler", "child", "teen", "young_adult", "adult", "elder", "wizard"])),
            "$bond" => json!(self.one(&["", "dating", "engaged", "married", "ex", "enemies"])),
            "$life" => json!(self.one(&["short", "normal", "long", "off", "endless"])),
            "$axis" => json!(self.one(&["x", "z", "y"])),
            "$yes" => json!(self.one(&["yes", "no", "later", "here", "there", "perhaps"])),
            "$b" => json!(self.rng.chance(0.5)),
            "$lv" => json!(self.rng.below(5) as i32 - (self.rng.chance(0.05)) as i32),
            "$t" => json!(self.rng.below(24) as i32 - self.rng.chance(0.05) as i32 * 9),
            "$x" | "$z" => match self.rng.below(12) {
                0 => json!(*self.one(&[-3.0, 1e30, 3.5e38, -9e9, 400.0, 0.0])),
                _ => json!((self.rng.range(0.0, 24.0) * 4.0).round() / 4.0),
            },
            "$n" => json!(*self.one(&[0.0, 1.0, 5.0, 40.0, 99.5, -20.0, 5000.0, 1e6, 3.5e38, -1e12, 2147483647.0])),
            "$w" => match self.rng.below(6) {
                0 => json!(""),
                1 => json!("ab\u{0}c\nd"),
                2 => json!("x".repeat(5000)),
                3 => json!("Žofie \"Zo\" 😀"),
                _ => json!(self.one(&["Fox", "everyday", "sleep", "quiet_hands", "kitchen_legend", "nothing"])),
            },
            _ => json!(w),
        }
    }

    fn fill(&mut self, s: &Sim, v: &Value) -> Value {
        match v {
            Value::String(w) if w.starts_with('$') => self.word(s, w),
            Value::Array(l) => l.iter().map(|x| self.fill(s, x)).collect::<Vec<_>>().into(),
            Value::Object(m) => {
                let mut o = serde_json::Map::new();
                for (k, x) in m {
                    if k != "cmd" && self.rng.chance(0.02) {
                        continue;
                    }
                    o.insert(k.clone(), self.fill(s, x));
                }
                Value::Object(o)
            }
            x => x.clone(),
        }
    }
}

impl Fuzz {
    /// A household or a house from this very town, damaged in one or two places, sent back in.
    fn file(&mut self, s: &mut Sim) -> Value {
        let house = self.rng.chance(0.5);
        let id = if house { self.word(s, "$l") } else { self.word(s, "$h") };
        let q = if house { json!({"q": "export_lot", "lot": id}) } else { json!({"q": "export_household", "home": id}) };
        let mut file = s.query(&q.to_string()).unwrap_or(json!({}));
        for _ in 0..self.rng.below(3) {
            self.damage(&mut file);
        }
        let lot = self.word(s, "$l");
        json!({"cmd": if house { "import_lot" } else { "import_household" }, "file": file, "lot": lot})
    }

    /// Put something wrong into one place of a save, and say where.
    fn spoil(&mut self, v: &mut Value, at: String) -> String {
        match v {
            Value::Object(m) if !m.is_empty() => {
                let k = m.keys().nth(self.rng.below(m.len())).unwrap().clone();
                if self.rng.chance(0.03) {
                    m.remove(&k);
                    return format!("{at}/{k} taken out");
                }
                self.spoil(m.get_mut(&k).unwrap(), format!("{at}/{k}"))
            }
            Value::Array(l) if !l.is_empty() => {
                let i = self.rng.below(l.len());
                if self.rng.chance(0.03) {
                    l.remove(i);
                    return format!("{at}/{i} taken out");
                }
                self.spoil(&mut l[i], format!("{at}/{i}"))
            }
            _ => {
                let new = match v {
                    Value::Number(_) if self.rng.chance(0.9) => self.one(&[json!(0), json!(1), json!(3), json!(-1), json!(77), json!(255), json!(65_535), json!(1_000_000_000), json!(4_294_967_295u32), json!(-2_000_000_000), json!(1e30), json!(0.5)]).clone(),
                    Value::Array(_) if self.rng.chance(0.7) => self.one(&[json!([1]), json!([[1, 2, 3]]), json!([[1, 2]])]).clone(),
                    _ => self.one(&[json!(null), json!(-1), json!(77), json!("nothing"), json!(""), json!([]), json!({}), json!(true), json!(false)]).clone(),
                };
                let r = format!("{at}: {} -> {new}", v.to_string().chars().take(40).collect::<String>());
                *v = new;
                r
            }
        }
    }

    fn damage(&mut self, v: &mut Value) {
        let deeper = self.rng.chance(0.85);
        match v {
            Value::Object(m) if deeper && !m.is_empty() => {
                let k = m.keys().nth(self.rng.below(m.len())).unwrap().clone();
                if self.rng.chance(0.1) {
                    m.remove(&k);
                } else {
                    self.damage(m.get_mut(&k).unwrap());
                }
            }
            Value::Array(l) if deeper && !l.is_empty() => {
                let i = self.rng.below(l.len());
                self.damage(&mut l[i]);
            }
            _ => *v = self.one(&[json!(null), json!(-1), json!(1e9), json!(0.5), json!("nothing"), json!([]), json!({}), json!(true), json!(77)]).clone(),
        }
    }
}

/// What must hold whatever anybody orders.
fn faults(s: &Sim) -> Vec<String> {
    let mut out = s.w.audit(&s.d);
    out.extend(s.w.drift(&s.d));
    out.extend(s.w.nonsense(&s.d));
    for r in s.w.rels.iter() {
        let (Some(a), Some(b)) = (s.w.people.get(r.a), s.w.people.get(r.b)) else { continue };
        if a.id == b.id {
            out.push(format!("{} knows {}self", a.first, a.first));
        }
        let love = r.romance > 0.0 || a.partner == b.id || matches!(r.bond, simcore::state::Bond::Dating | simcore::state::Bond::Engaged | simcore::state::Bond::Married);
        if love && (a.stage.grown() != b.stage.grown() || a.stage < Stage::Teen) {
            out.push(format!("{} ({}) and {} ({}): romance {}", a.first, a.stage.id(), b.first, b.stage.id(), r.romance));
        }
    }
    for p in s.w.people.iter().filter(|p| !p.dead) {
        if s.w.lodging(p.id) && !p.out {
            out.push(format!("{} walks about without a home", p.first));
        }
        if p.due != 0 && !p.stage.grown() {
            out.push(format!("{} is too young for that", p.first));
        }
        if p.job.as_ref().is_some_and(|j| s.d.careers[j.career.i()].kind == "adult") && !p.stage.grown() {
            out.push(format!("{} is too young for the job", p.first));
        }
        if p.partner != 0 && s.w.people.get(p.partner).is_none_or(|q| q.partner != p.id) {
            out.push(format!("{} has a partner who does not know of it", p.first));
        }
    }
    for h in s.w.homes.iter() {
        if h.funds < 0 {
            out.push(format!("the {} household has {}", h.name, h.funds));
        }
        for m in &h.members {
            if s.w.people.get(*m).is_none_or(|p| p.home != h.id) {
                out.push(format!("the {} household counts somebody who lives elsewhere", h.name));
            }
        }
    }
    out
}

pub struct Tally {
    pub taken: u32,
    pub refused: u32,
    pub ticks: u32,
}

/// One seed: orders and time by turns. The first fault ends it, with the way there.
/// `files`: how many of the orders are files of houses and households.
pub fn once(d: &Arc<Defs>, seed: u64, orders: u32, files: f32) -> Result<Tally, String> {
    let mut s = Sim::start(d.clone(), seed)?;
    s.w.listen = true;
    let mut f = Fuzz { rng: Rng::new(seed ^ 0x5EED), orders: serde_json::from_str(ORDERS).unwrap() };
    let mut t = Tally { taken: 0, refused: 0, ticks: 0 };
    let mut log: Vec<String> = vec![];
    let start = f.rng.below(12_000) as u32;
    s.step(start);
    for n in 0..orders {
        let l = f.orders.clone();
        let o = f.one(&l).clone();
        let o = if f.rng.chance(files) { f.file(&mut s) } else { f.fill(&s, &o) }.to_string();
        let end = |log: &[String], what: String| Err(format!("seed {seed}, order {n}: {what}\n  {}", log[log.len().saturating_sub(8)..].join("\n  ")));
        let before = if n % 16 == 0 { Some(s.hash()) } else { None };
        *LAST.lock().unwrap() = format!("seed {seed}, order {n}: {}", o.chars().take(400).collect::<String>());
        let r = s.command(&o);
        if std::env::var("TRACE").is_ok() {
            println!("{} {o} -> {r:?}", s.w.tick);
        }
        log.push(format!("{} {} -> {}", s.w.tick, o.chars().take(400).collect::<String>(), match &r { Ok(_) => "ok".to_string(), Err(e) => e.clone() }));
        match &r {
            Ok(_) => t.taken += 1,
            Err(e) => {
                t.refused += 1;
                if e.chars().count() > 400 || e.is_empty() {
                    return end(&log, format!("an answer of {} letters", e.chars().count()));
                }
                if before.is_some_and(|h| h != s.hash()) {
                    return end(&log, "a refused order changed the world".into());
                }
            }
        }
        let bad = faults(&s);
        if !bad.is_empty() {
            return end(&log, format!("after the order: {}", bad.join("; ")));
        }
        let ticks = match f.rng.below(10) { 0 => 600, 1 | 2 => 150, 3..=6 => 20, _ => 0 };
        let purse = |s: &Sim| s.w.homes.iter().map(|h| (h.id, h.funds)).collect::<Vec<_>>();
        let (was, _) = (purse(&s), s.events());
        s.step(ticks);
        t.ticks += ticks;
        let bad = faults(&s);
        if !bad.is_empty() {
            return end(&log, format!("{ticks} ticks later: {}", bad.join("; ")));
        }
        let ev = s.events();
        for (h, m) in &was {
            let Some(now) = s.w.homes.get(*h).map(|h| h.funds) else { continue };
            let told: i64 = ev.iter().filter(|e| e["k"] == "money" && e["home"] == *h).filter_map(|e| e["amount"].as_i64()).sum();
            if now as i64 - *m as i64 != told {
                return end(&log, format!("household {h}: {m} became {now}, but only {told} was told"));
            }
        }
        if n % 40 == 39 {
            let file = s.save_checked().map_err(|e| format!("seed {seed}: {e}"))?;
            let mut two = Sim::resume(d.clone(), &file).map_err(|e| format!("seed {seed}, order {n}: {e}"))?;
            if two.hash() != s.hash() {
                let (a, b) = (s.save(), two.save());
                let i = a.bytes().zip(b.bytes()).position(|(x, y)| x != y).unwrap_or(0);
                let cut = |s: &str| String::from_utf8_lossy(&s.as_bytes()[i.saturating_sub(160)..(i + 60).min(s.len())]).to_string();
                return end(&log, format!("loading changed the world: {}\n  became {}", cut(&a), cut(&b)));
            }
            s.step(300);
            two.step(300);
            t.ticks += 300;
            if two.hash() != s.hash() {
                return end(&log, "after loading, the story went another way".into());
            }
            serde_json::from_str::<Value>(&s.snapshot()).map_err(|e| format!("seed {seed}: snapshot {e}"))?;
        }
    }
    Ok(t)
}

pub fn run(d: Arc<Defs>, a: &crate::Args) -> Result<(), String> {
    let (first, seeds, orders) = (a.num("first", 1.0) as u64, a.num("seeds", 20.0) as u64, a.num("orders", 300.0) as u32);
    let tries = a.num("spoiled", 0.0) as u32;
    if tries > 0 {
        return run_spoiled(d, a, tries);
    }
    let old = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |i| {
        println!("{}: panic", LAST.try_lock().map(|l| l.clone()).unwrap_or_default());
        old(i);
    }));
    let (mut t, mut bad) = (Tally { taken: 0, refused: 0, ticks: 0 }, 0);
    for seed in first..first + seeds {
        match once(&d, seed, orders, a.num("files", 0.03) as f32) {
            Ok(x) => {
                t.taken += x.taken;
                t.refused += x.refused;
                t.ticks += x.ticks;
            }
            Err(e) => {
                bad += 1;
                println!("{e}");
            }
        }
    }
    println!("{seeds} seeds x {orders} orders: {} taken, {} refused, {:.1} game days, {bad} seeds with a fault", t.taken, t.refused, t.ticks as f32 / 14_400.0);
    if bad > 0 { Err("faults found".into()) } else { Ok(()) }
}

/// Saves spoiled in one to three places: each is refused in a few words or can be played on.
/// Returns how many were played and how many refused.
pub fn spoiled(d: &Arc<Defs>, seed: u64, tries: u32, ticks: u32) -> Result<(u32, u32), String> {
    let mut s = Sim::start(d.clone(), seed)?;
    let mut f = Fuzz { rng: Rng::new(seed ^ 0xBAD), orders: vec![] };
    s.step(14_400 * (1 + seed as u32 % 3) + 4_000 + 977 * (seed as u32 % 13));
    let whole: Value = serde_json::from_str(&s.save()).map_err(|e| e.to_string())?;
    Sim::resume(d.clone(), &whole.to_string()).map_err(|e| format!("seed {seed}: the whole save is refused: {e}"))?;
    let (mut played, mut refused) = (0, 0);
    for n in 0..tries {
        let mut v = whole.clone();
        let mut at = vec![];
        for _ in 0..1 + f.rng.below(3) {
            at.push(f.spoil(&mut v, String::new()));
        }
        let what = format!("seed {seed}, damage {n} ({})", at.join("; "));
        *LAST.lock().unwrap() = what.clone();
        let tried = std::panic::catch_unwind(|| match Sim::resume(d.clone(), &v.to_string()) {
            Ok(mut two) => {
                for _ in 0..ticks / 300 {
                    two.step(300);
                    two.snapshot();
                }
                two.save_checked().map(|_| true)
            }
            Err(e) if e.chars().count() > 300 => Err(format!("a refusal of {} letters", e.chars().count())),
            Err(_) => Ok(false),
        });
        match tried {
            Ok(Ok(true)) => played += 1,
            Ok(Ok(false)) => refused += 1,
            Ok(Err(e)) => return Err(format!("{what}: {e}")),
            Err(_) => return Err(format!("{what}: panic")),
        }
    }
    Ok((played, refused))
}

/// `simcli fuzz --spoiled 200`: damaged saves.
fn run_spoiled(d: Arc<Defs>, a: &crate::Args, tries: u32) -> Result<(), String> {
    std::panic::set_hook(Box::new(|i| println!("{}\n   {i}", LAST.try_lock().map(|l| l.clone()).unwrap_or_default())));
    let (first, seeds) = (a.num("first", 1.0) as u64, a.num("seeds", 5.0) as u64);
    let (mut played, mut refused, mut bad) = (0, 0, 0);
    for seed in first..first + seeds {
        // Go on after a fault, with other dice.
        for part in 0..tries.div_ceil(20) as u64 {
            match spoiled(&d, seed + part * 1000, 20, a.num("ticks", 900.0) as u32) {
                Ok((p, r)) => {
                    played += p;
                    refused += r;
                }
                Err(e) => {
                    bad += 1;
                    if !e.ends_with("panic") {
                        println!("{e}");
                    }
                }
            }
        }
    }
    println!("spoiled saves: {played} played on, {refused} refused, {bad} faults");
    if bad > 0 { Err("faults found".into()) } else { Ok(()) }
}

/// A short run for the test suite.
#[test]
fn random_orders_break_nothing() {
    for (world, seeds) in [("alderwick", 1..5), ("first_house", 1..5)] {
        let d = Arc::new(Defs::from_bundle(crate::bundle(&crate::data_dir(&crate::Args(vec![])), world).unwrap()).unwrap());
        for seed in seeds {
            if let Err(e) = once(&d, seed, 200, 0.03) {
                panic!("{world}: {e}");
            }
        }
    }
}
