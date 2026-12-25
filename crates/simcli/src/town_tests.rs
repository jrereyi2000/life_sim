//! The town of level 4: places, visits, parties, families, fires.
use crate::{bundle, plan};
use serde_json::{json, Value};
use simcore::clock::*;
use simcore::defs::*;
use simcore::state::Bond;
use simcore::Sim;
use std::path::Path;
use std::sync::{Arc, OnceLock};

fn defs() -> Arc<Defs> {
    static D: OnceLock<Arc<Defs>> = OnceLock::new();
    D.get_or_init(|| {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        Arc::new(Defs::from_bundle(bundle(&data, "alderwick").unwrap()).unwrap())
    })
    .clone()
}
pub fn town(seed: u64) -> Sim {
    let mut s = Sim::start(defs(), seed).unwrap();
    s.w.listen = true;
    s
}
pub fn who(s: &Sim, name: &str) -> u32 {
    s.w.people.iter().find(|p| p.first == name).unwrap().id
}
pub fn lot(s: &Sim, kind: &str) -> u32 {
    s.w.lots.iter().find(|l| l.kind == kind).unwrap().id
}
pub fn cmd(s: &mut Sim, v: Value) -> Value {
    s.command(&v.to_string()).unwrap_or_else(|e| panic!("{v}: {e}"))
}
pub fn ask(s: &mut Sim, v: Value) -> Value {
    s.query(&v.to_string()).unwrap_or_else(|e| panic!("{v}: {e}"))
}
/// Run until an event of this kind (and matching) appears; the minutes it took.
pub fn until(s: &mut Sim, minutes: u32, f: impl Fn(&Value) -> bool) -> Option<(u32, Value)> {
    for m in 0..minutes {
        s.step(TICKS_PER_MIN);
        let l: Vec<Value> = s.w.events.drain(..).collect();
        if let Some(e) = l.into_iter().find(|e| f(e)) {
            return Some((m, e));
        }
    }
    None
}
/// Nobody plans anything on their own in this household: it is the player's.
pub fn play(s: &mut Sim, pid: u32) {
    s.w.settings.active = s.w.p(pid).home;
}
pub fn to_hour(s: &mut Sim, h: f32) {
    let now = s.w.hour();
    let gap = if h > now { h - now } else { h + 24.0 - now };
    s.step((gap * 600.0) as u32);
    s.w.events.clear();
}

#[test]
fn the_plan_holds() {
    let s = town(1);
    let bad = plan::problems(&s, "");
    assert!(bad.is_empty(), "{bad:#?}");
    let n = s.w.population();
    assert!((24..=28).contains(&n), "{n} residents");
    // Everybody knows somebody outside their own four walls.
    for p in s.w.people.iter().filter(|p| p.stage > Stage::Toddler && p.regular.is_none()) {
        assert!(s.w.rels.iter().any(|r| (r.a == p.id || r.b == p.id) && s.w.p(r.a).home != s.w.p(r.b).home), "{} knows nobody", p.first);
    }
}

#[test]
fn guests_ring_and_are_let_in() {
    let mut s = town(3);
    to_hour(&mut s, 16.0);
    // Two friends with a free evening.
    let (host, guest) = (who(&s, "Odile"), who(&s, "Beatrix"));
    let home = s.w.home_lot(host);
    for p in [host, guest] {
        s.w.pm(p).needs = [90.0; 6];
        s.w.rel_mut(host, guest).friend = 50.0;
    }
    if s.w.p(host).lot != home {
        cmd(&mut s, json!({"cmd":"queue","person":host,"interaction":"go_home","now":true}));
        s.step(1200);
        s.w.pm(host).needs = [90.0; 6];
    }
    for _ in 0..180 {
        if !s.w.p(guest).asleep {
            break;
        }
        s.step(TICKS_PER_MIN);
    }
    if s.w.p(guest).guest.is_some() || s.w.p(guest).lot == home {
        // Round already, or on the way there without being asked.
        s.w.send_home(&s.d.clone(), guest);
        for _ in 0..60 {
            s.step(300);
            if s.w.p(guest).lot != home && s.w.p(guest).guest.is_none() {
                break;
            }
        }
        assert!(s.w.p(guest).lot != home && s.w.p(guest).guest.is_none(), "would not leave");
    }
    cmd(&mut s, json!({"cmd":"invite","person":host,"guest":guest}));
    let bell = until(&mut s, 200, |e| {
        if e["who"] == guest && e["k"] == "failed" {
            eprintln!("bell {e}");
        }
        e["k"] == "doorbell" && e["who"] == guest
    });
    assert!(bell.is_some(), "nobody rang: {} at {:?}", s.w.doing(&s.d, guest), s.w.p(guest).guest);
    let r = until(&mut s, 120, |e| e["k"] == "let_in" && e["who"] == guest);
    assert!(r.is_some(), "nobody opened: {} / {}, {} {}", s.w.doing(&s.d, host), s.w.doing(&s.d, guest), s.w.p(host).lot, home);
    s.step(300);
    assert_eq!(s.w.p(guest).lot, home);
    assert!(s.w.guest_here(guest));
    // Asked to leave, they do.
    s.w.pm(guest).guest.as_mut().unwrap().until = s.w.tick;
    s.step(2_400);
    assert_ne!(s.w.p(guest).lot, home, "outstayed: {}", s.w.doing(&s.d, guest));
}

#[test]
fn a_dinner_party_eats_together() {
    let mut good = 0;
    let most = if std::env::var("ALL").is_ok() { 24 } else { 8 };
    for seed in 1..=most {
        let mut s = town(seed);
        let host = who(&s, "Emil");
        play(&mut s, host);
        to_hour(&mut s, 15.0);
        let (host, g1, g2) = (who(&s, "Emil"), who(&s, "Percival"), who(&s, "Odile"));
        for g in [g1, g2] {
            s.w.rel_mut(host, g).friend = 40.0;
        }
        let id = cmd(&mut s, json!({"cmd":"host_party","person":host,"kind":"dinner_party","guests":[g1,g2],"hours_from_now":3}))["party"].clone();
        if std::env::var("SHOW").is_ok_and(|x| x == seed.to_string()) {
            for _ in 0..42 {
                s.step(100);
                for q in [g1, g2] { eprint!("{}@{} ", s.w.doing(&s.d, q), s.w.p(q).lot); }
                let l: Vec<String> = s.w.people.iter().filter(|p| json!(p.party) == id).map(|p| format!("{}: {}{}", p.first, s.w.doing(&s.d, p.id), if p.lot == s.w.home_lot(host) { "" } else { " (elsewhere)" })).collect();
                eprintln!("{} {}", hhmm(s.w.tick), l.join(" | "));
            }
        }
        let e = until(&mut s, 60 * 8, |e| e["k"] == "party" && e["state"] == "ends" && e["id"] == id).expect("no end").1;
        let p = ask(&mut s, json!({"q":"parties"}))["list"].as_array().unwrap().iter().find(|p| p["id"] == id).unwrap().clone();
        eprintln!("seed {seed}: tier {} came {} goals {}", e["tier"], p["came"], p["goals"]);
        let table = p["goals"].as_array().unwrap().iter().find(|g| g["id"] == "table").unwrap()["got"].as_f64().unwrap();
        good += (table >= 3.0) as u32;
    }
    assert!(good * 4 >= most as u32 * 3, "only {good} of {most} dinners sat down together");
}

#[test]
fn a_wedding_ends_married() {
    let mut s = town(2);
    let (a, b) = (who(&s, "Jonah"), who(&s, "Ines"));
    play(&mut s, a);
    to_hour(&mut s, 9.0);
    for p in [a, b] {
        s.w.pm(p).job = None;
        s.w.pm(p).likes = vec!["she".into(), "he".into(), "they".into()];
        s.w.pm(p).needs = [95.0; 6];
    }
    {
        let r = s.w.rel_mut(a, b);
        (r.friend, r.romance, r.bond) = (80.0, 80.0, Bond::Engaged);
    }
    s.w.pm(a).partner = b;
    s.w.pm(b).partner = a;
    let park = lot(&s, "park");
    cmd(&mut s, json!({"cmd":"host_party","person":a,"kind":"wedding","guests":[],"hours_from_now":2,"lot":park}));
    let w = until(&mut s, 60 * 7, |e| e["k"] == "wedding");
    assert!(w.is_some(), "{} / {} : {}", s.w.doing(&s.d, a), s.w.doing(&s.d, b), ask(&mut s, json!({"q":"parties"}))["list"]);
    assert_eq!(s.w.rel(a, b).unwrap().bond, Bond::Married);
    settle(&mut s, "move_in", "here");
    assert_eq!(s.w.p(a).home, s.w.p(b).home);
}

/// Answer the open question of a kind.
pub fn settle(s: &mut Sim, kind: &str, option: &str) {
    let l = ask(s, json!({"q":"decisions"}));
    let id = l.as_array().unwrap().iter().find(|x| x["kind"] == kind).unwrap_or_else(|| panic!("no {kind} in {l}"))["id"].clone();
    cmd(s, json!({"cmd":"decide","decision":id,"option":option}));
}

#[test]
fn candles_make_a_year() {
    let mut s = town(5);
    let wren = who(&s, "Wren");
    to_hour(&mut s, 5.5);
    s.w.pm(wren).age = s.d.stages[Stage::Child as usize].days;
    to_hour(&mut s, 7.0);
    assert!(s.w.p(wren).cake && s.w.p(wren).stage == Stage::Child);
    let e = until(&mut s, 60 * 16, |e| e["k"] == "birthday" && e["who"] == wren).expect("no birthday");
    assert_eq!(e.1["stage"], "teen");
    assert!(!s.w.p(wren).cake);
}

#[test]
fn a_plea_is_heard_once() {
    let (mut won, mut lost) = (0, 0);
    for seed in 0..14 {
        let mut s = town(seed);
        to_hour(&mut s, 20.0);
        let (w, o) = (who(&s, "Walter"), who(&s, "Odile"));
        for p in [w, o] {
            s.w.pm(p).needs = [90.0; 6];
        }
        s.w.rel_mut(w, o).friend = 80.0;
        s.w.settings.active = 0;
        cmd(&mut s, json!({"cmd":"debug","what":"dying","person":w}));
        s.step(2_400);
        if s.w.p(w).dead { lost += 1 } else { won += 1 }
        if s.w.p(w).dead {
            // The town remembers.
            let grave = s.w.objects.iter().find(|x| x.label.starts_with("Walter")).expect("no grave").lot;
            assert_eq!(s.w.lot(grave).unwrap().kind, "park");
            s.step(TICKS_PER_DAY);
            assert!(s.w.count.more.contains_key("funerals"));
        }
    }
    assert!(won > 1 && lost > 1, "won {won} lost {lost}");
}

#[test]
fn fire_is_survivable() {
    let mut s = town(4);
    to_hour(&mut s, 19.0);
    let home = s.w.home_lot(who(&s, "Maren"));
    let stove = s.w.objects.iter().find(|o| o.lot == home && s.d.obj(o.def).has(s.d.tag("stove"))).unwrap().id;
    let maren = who(&s, "Maren");
    cmd(&mut s, json!({"cmd":"debug","what":"fire","person":maren,"key":stove.to_string()}));
    let n = s.w.objects.len();
    assert!(until(&mut s, 60, |e| e["k"] == "fire_out").is_some());
    s.step(900);
    assert!(s.w.objects.iter().all(|o| o.fire == 0.0));
    assert_eq!(s.w.objects.len(), n);
    assert!(s.w.audit(&s.d).is_empty());
}

#[test]
fn homes_split_and_join() {
    let mut s = town(6);
    to_hour(&mut s, 10.0);
    let (e, t) = (who(&s, "Emil"), who(&s, "Tobias"));
    let old = s.w.p(e).home;
    let funds = s.w.homes.get(old).unwrap().funds;
    let r = cmd(&mut s, json!({"cmd":"split_household","people":[e]}));
    let new = r["home"].as_u64().unwrap() as u32;
    assert_eq!(s.w.p(e).home, new);
    assert_eq!(s.w.homes.get(old).unwrap().funds + s.w.homes.get(new).unwrap().funds, funds);
    let into = s.w.p(t).home;
    cmd(&mut s, json!({"cmd":"merge_households","from":new,"into":into}));
    assert_eq!(s.w.p(e).home, old);
    assert!(s.w.homes.get(new).is_none());
}

#[test]
fn the_town_lives_a_month() {
    let mut s = town(8);
    s.w.settings.active = 0;
    s.w.listen = false;
    for _ in 0..28 * 24 {
        s.step(TICKS_PER_HOUR);
        let bad = s.w.audit(&s.d);
        assert!(bad.is_empty(), "tick {}: {bad:?}", s.w.tick);
        for p in s.w.people.iter() {
            assert!(p.dead || p.queue.len() < 10, "{} has a queue of {}", p.first, p.queue.len());
        }
    }
    let c = &s.w.count;
    let n = s.w.population();
    assert!((18..=40).contains(&n), "{n} people left");
    assert!(c.teleports < 10, "{} teleports", c.teleports);
    assert!(!c.deaths.contains_key("hunger"), "{:?}", c.deaths);
    for k in ["visits", "sold_cafe", "sold_shop", "sold_library", "party_birthday"] {
        assert!(c.more.get(k).copied().unwrap_or(0) > 0, "no {k}: {:?}", c.more);
    }
    // A saved town goes on exactly as it would have.
    let mut b = Sim::resume(s.d.clone(), &s.save()).unwrap();
    s.step(6_000);
    b.step(6_000);
    assert_eq!(s.hash(), b.hash());
}

#[test]
fn files_can_be_shared() {
    let mut s = town(9);
    to_hour(&mut s, 10.0);
    // A household goes out as a file and comes back as other people with the same lives.
    let fox = who(&s, "Joss");
    let home = s.w.p(fox).home;
    let file = ask(&mut s, json!({"q":"export_household","home":home}));
    let empty = s.w.vacant_lots()[0];
    let r = cmd(&mut s, json!({"cmd":"import_household","file":file,"lot":empty}));
    let new = r["home"].as_u64().unwrap() as u32;
    let again = ask(&mut s, json!({"q":"export_household","home":new}));
    assert_eq!(file["people"].as_array().unwrap().len(), again["people"].as_array().unwrap().len());
    let n = |v: &Value| v["people"].as_array().unwrap().iter().map(|p| (p["first"].clone(), p["traits"].clone(), p["skills"].clone(), p["career"].clone(), p["appearance"].clone())).collect::<Vec<_>>();
    assert_eq!(n(&file), n(&again));
    let key = |v: &Value| { let mut l: Vec<String> = v["ties"].as_array().unwrap().iter().map(|t| t.to_string()).collect(); l.sort(); l };
    assert_eq!(key(&file), key(&again));
    // Lots: into a plot that lies differently, by an owner who pays; and back again.
    cmd(&mut s, json!({"cmd":"debug","what":"funds","home":new,"value":300000}));
    let from = s.w.home_lot(who(&s, "Caspian"));
    let lot_file = ask(&mut s, json!({"q":"export_lot","lot":from}));
    let before = ask(&mut s, json!({"q":"export_lot","lot":empty}));
    cmd(&mut s, json!({"cmd":"import_lot","file":lot_file,"lot":empty}));
    let c = ask(&mut s, json!({"q":"export_lot","lot":empty}));
    let (got, sent) = (c["objects"].as_array().unwrap().len(), lot_file["objects"].as_array().unwrap().len());
    assert!(got + 8 >= sent && got <= sent, "{got} of {sent} things arrived");
    assert_eq!(c["walls"].as_array().unwrap().len(), lot_file["walls"].as_array().unwrap().len());
    assert!(s.w.audit(&s.d).is_empty());
    s.step(500);
    assert!(s.w.audit(&s.d).is_empty());
    cmd(&mut s, json!({"cmd":"undo"}));
    assert_eq!(ask(&mut s, json!({"q":"export_lot","lot":empty}))["walls"], before["walls"]);
    // Nonsense stays outside.
    for bad in [json!({"cmd":"import_household","file":{"people":[]}}), json!({"cmd":"import_household","file":{"people":[{"first":"X","stage":"dragon"}]}}), json!({"cmd":"import_lot","file":{},"lot":empty})] {
        assert!(s.command(&bad.to_string()).is_err(), "{bad}");
    }
}

#[test]
fn a_family_made_in_the_creator() {
    let mut s = town(1);
    let empty = s.w.vacant_lots()[0];
    let r = cmd(&mut s, json!({"cmd":"create_household","name":"Moth","lot":empty,"funds":9000,"people":[{"first":"Ada","stage":"adult"},{"first":"Bo","stage":"adult"},{"first":"Cy","stage":"child"}],
        "ties":[{"between":[0,1],"friend":70,"romance":70,"bond":"married"},{"between":[0,2],"friend":65,"parent":true},{"between":[1,2],"friend":65,"parent":true}]}));
    let id = |i: usize| r["people"][i].as_u64().unwrap() as u32;
    assert_eq!(s.w.p(id(0)).partner, id(1));
    assert_eq!(s.w.p(id(2)).parents, vec![id(0), id(1)]);
    // A child cannot be anybody's sweetheart, and nothing is left behind by the attempt.
    let n = (s.w.people.len(), s.w.homes.len());
    cmd(&mut s, json!({"cmd":"move_out","home":r["home"],"homeless":true}));
    assert!(s.command(&json!({"cmd":"create_household","name":"No","lot":empty,"people":[{"first":"A","stage":"adult"},{"first":"B","stage":"teen"}],"ties":[{"between":[0,1],"romance":30,"bond":"dating"}]}).to_string()).is_err());
    assert_eq!(n, (s.w.people.len(), s.w.homes.len()));
}

#[test]
fn a_cast_moves_in() {
    let mut s = town(3);
    to_hour(&mut s, 9.0);
    assert!(ask(&mut s, json!({"q":"casts"})).as_array().unwrap().iter().any(|c| c["people"].as_u64().unwrap() >= 6));
    assert!(ask(&mut s, json!({"q":"blueprints"})).as_array().unwrap().len() >= 15);
    // One home is free, two have to go home again; then room is made and the rest come.
    let r = cmd(&mut s, json!({"cmd":"import_cast","cast":"harbour_folk"}));
    assert_eq!(r["homes"].as_array().unwrap().len(), 1);
    assert_eq!(r["left_out"].as_array().unwrap().len(), 2);
    let mut s = town(3);
    to_hour(&mut s, 9.0);
    let lots: Vec<u32> = ["Priya", "Caspian"].map(|n| { let h = s.w.p(who(&s, n)).home; let l = s.w.homes.get(h).unwrap().lot; cmd(&mut s, json!({"cmd":"move_out","home":h,"homeless":true})); l }).to_vec();
    let r = cmd(&mut s, json!({"cmd":"import_cast","cast":"harbour_folk","homes":{"Brine": lots[0]}}));
    assert_eq!(r["homes"].as_array().unwrap().len(), 3, "{r}");
    let (g, o, h, w) = (who(&s, "Gulliver"), who(&s, "Oona"), who(&s, "Hester"), who(&s, "Walter"));
    assert_eq!(s.w.rel(g, o).unwrap().bond, Bond::Ex);
    assert_eq!(s.w.home_lot(o), lots[0]);
    assert!(s.w.friend(h, w) > 20.0 && s.w.p(o).diary.len() >= 2);
    s.step(2 * TICKS_PER_DAY);
    assert!(s.w.audit(&s.d).is_empty());
}

/// Order a social until it lands and `done` holds; how often it was asked.
fn ask_until(s: &mut Sim, a: u32, b: u32, social: &str, tries: u32, done: impl Fn(&Sim) -> bool) -> u32 {
    // Several, by turns: the same line all day long wears thin.
    let l: Vec<&str> = social.split(' ').collect();
    for n in 1..=tries {
        let social = l[(n as usize - 1) % l.len()];
        for p in [a, b] {
            s.w.pm(p).needs = [90.0; 6];
        }
        // As if each try were on another day: what love wins in one day is limited.
        s.w.rel_mut(a, b).won = 0.0;
        if s.w.p(a).lot != s.w.p(b).lot || s.w.p(b).asleep {
            let lot = s.w.p(a).lot;
            // Whoever is told to do nothing by themselves may be left on the pavement: both to the park then.
            let lot = if lot == 0 { s.w.lots.iter().find(|l| l.kind == "park").map_or(0, |l| l.id) } else { lot };
            if s.w.p(a).lot != lot {
                let _ = s.w.send_to(&defs(), a, lot, simcore::person::Source::Duty);
            }
            let _ = s.w.send_to(&defs(), b, lot, simcore::person::Source::Duty);
            for _ in 0..180 {
                s.step(TICKS_PER_MIN);
                if s.w.p(a).lot == s.w.p(b).lot && s.w.p(a).lot != 0 && s.w.p(b).guest.as_ref().is_none_or(|g| g.state == 2) {
                    break;
                }
            }
        }
        if s.w.p(a).lot != s.w.p(b).lot {
            println!("{social}: not together: {} / {}", s.w.doing(&s.d, a), s.w.doing(&s.d, b));
            continue;
        }
        if let Err(e) = s.command(&json!({"cmd":"social","person":a,"target":b,"social":social}).to_string()) {
            println!("{social}: {e}");
            s.step(10 * TICKS_PER_MIN);
            continue;
        }
        for _ in 0..40 {
            s.step(TICKS_PER_MIN);
            if done(s) {
                return n;
            }
        }
    }
    panic!("{social} never worked in {tries} tries: {} / {}", s.w.doing(&s.d, a), s.w.doing(&s.d, b));
}

/// From the first flirt to the last slammed door, all by the player's orders.
#[test]
fn love_by_order() {
    let mut s = town(7);
    let (a, b) = (who(&s, "Jonah"), who(&s, "Ines"));
    play(&mut s, a);
    for p in [a, b] {
        let old = s.w.p(p).partner;
        if old != 0 {
            s.w.part(&defs(), p, old, "test");
        }
        let q = s.w.pm(p);
        q.job = None;
        q.stage = Stage::Adult;
        q.age = 1.0;
        q.likes = vec!["she".into(), "he".into(), "they".into()];
    }
    for (p, q) in [(a, b), (b, a)] {
        let likes = s.w.p(q).traits.clone();
        s.w.pm(p).turn_ons = likes;
        s.w.pm(p).turn_offs.clear();
    }
    s.w.rel_mut(a, b).friend = 40.0;
    s.w.rel_mut(a, b).romance = 0.0;
    to_hour(&mut s, 11.0);
    let park = lot(&s, "park");
    cmd(&mut s, json!({"cmd":"travel","people":[a],"lot":park}));
    let _ = s.w.send_to(&defs(), b, park, simcore::person::Source::Duty);
    for _ in 0..240 {
        s.w.pm(b).needs = [90.0; 6];
        s.step(TICKS_PER_MIN);
        if s.w.p(a).lot == park && s.w.p(b).lot == park {
            break;
        }
    }
    for p in [a, b] {
        cmd(&mut s, json!({"cmd":"set_autonomy","person":p,"level":0}));
    }
    ask_until(&mut s, a, b, "compliment flirt tell_joke compliment_looks ask_day", 60, |s| s.w.rel(a, b).unwrap().romance >= 20.0);
    ask_until(&mut s, a, b, "kiss_cheek gaze hold_hands compliment", 40, |s| s.w.rel(a, b).unwrap().romance >= 45.0);
    ask_until(&mut s, a, b, "kiss", 20, |s| s.w.rel(a, b).unwrap().kissed);
    ask_until(&mut s, a, b, "ask_steady", 12, |s| s.w.rel(a, b).unwrap().bond == Bond::Dating);
    s.w.rel_mut(a, b).romance = 80.0;
    s.w.rel_mut(a, b).friend = 70.0;
    assert!(s.command(&json!({"cmd":"social","person":a,"target":b,"social":"propose"}).to_string()).unwrap_err().contains("Too soon"));
    s.w.rel_mut(a, b).bond_since = 0;
    ask_until(&mut s, a, b, "propose", 12, |s| s.w.rel(a, b).unwrap().bond == Bond::Engaged);
    s.w.rel_mut(a, b).romance = 85.0;
    s.w.rel_mut(a, b).bond_since = 0;
    ask_until(&mut s, a, b, "get_married", 12, |s| s.w.rel(a, b).unwrap().bond == Bond::Married);
    settle(&mut s, "move_in", "here");
    assert_eq!(s.w.p(a).home, s.w.p(b).home);
    ask_until(&mut s, a, b, "try_for_baby", 12, |s| s.w.p(a).due != 0 || s.w.p(b).due != 0);
    let n = s.w.people.len();
    for p in [a, b] {
        cmd(&mut s, json!({"cmd":"set_autonomy","person":p,"level":2}));
    }
    s.step(4 * TICKS_PER_DAY);
    assert!(s.w.people.iter().any(|p| p.parents.contains(&a) && p.parents.contains(&b)), "no child of theirs among {n}");
    for _ in 0..600 {
        if s.w.p(b).lot != 0 && !s.w.p(b).out {
            break;
        }
        s.step(TICKS_PER_MIN);
    }
    assert_eq!((s.w.p(a).partner, s.w.p(b).partner), (b, a), "{:?} {:?} dead {}", s.w.rel(a, b).unwrap().bond, s.w.count.more, s.w.p(b).dead);
    // Kissing somebody else under their nose hurts.
    let c = s.w.people.iter().find(|p| !p.dead && p.stage == Stage::Adult && p.id != a && p.id != b).unwrap().id;
    let (r, spot) = (s.w.rel(a, b).unwrap().friend, { let q = s.w.p(b); (q.lot, q.l, q.x, q.z) });
    for p in [a, c] {
        let q = s.w.pm(p);
        (q.lot, q.l, q.x, q.z) = spot;
        q.out = false;
        q.asleep = false;
    }
    s.w.pm(b).out = false;
    s.w.pm(b).asleep = false;
    s.w.jealous_eyes(&defs(), a, c, true);
    assert!(s.w.rel(a, b).unwrap().friend < r, "no jealousy: {:?} {} {}", spot, s.w.p(a).partner == b, s.w.p(b).traits.iter().map(|t| s.d.traits[t.i()].id.clone()).collect::<Vec<_>>().join(" "));
    let kids = s.w.homes.get(s.w.p(a).home).unwrap().members.len();
    assert!(kids >= 3);
    to_hour(&mut s, 12.0);
    for p in [a, b] {
        cmd(&mut s, json!({"cmd":"set_autonomy","person":p,"level":0}));
    }
    ask_until(&mut s, a, b, "break_up", 8, |s| s.w.rel(a, b).unwrap().bond == Bond::Ex);
    // Who leaves the player's house is for the player to say.
    if s.w.vacant_lots().is_empty() {
        let other = s.w.homes.iter().find(|h| h.lot != 0 && h.id != s.w.p(a).home).unwrap().id;
        cmd(&mut s, json!({"cmd":"move_out","home":other,"homeless":true}));
    }
    cmd(&mut s, json!({"cmd":"split_household","people":[b],"lot":0,"name":""}));
    assert_ne!(s.w.p(a).home, s.w.p(b).home, "still under one roof");
    assert_eq!(s.w.count.more.get("divorces"), Some(&1));
}

#[test]
fn a_child_by_paper_and_a_pension() {
    let mut s = town(8);
    let a = s.w.people.iter().find(|p| p.stage == Stage::Adult && p.job.is_some()).unwrap().id;
    let home = s.w.p(a).home;
    play(&mut s, a);
    s.w.homes.get_mut(home).unwrap().funds = 20_000;
    let n = s.w.homes.get(home).unwrap().members.len();
    cmd(&mut s, json!({"cmd":"adopt","person":a,"stage":"child"}));
    s.step(2 * TICKS_PER_DAY);
    assert_eq!(s.w.homes.get(home).unwrap().members.len(), n + 1, "nobody came");
    assert!(s.command(&json!({"cmd":"retire","person":a}).to_string()).is_err(), "too young to retire");
    s.w.pm(a).stage = Stage::Elder;
    s.w.pm(a).age = 1.0;
    cmd(&mut s, json!({"cmd":"retire","person":a}));
    assert!(s.w.p(a).job.is_none() && s.w.p(a).pension > 0);
}

#[test]
fn replays_play_the_same() {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let l = crate::replay::names(&data);
    assert!(l.len() >= 5);
    for n in l {
        crate::replay::play(&data, &n, false, false).unwrap_or_else(|e| panic!("{e}\nIf the rules changed on purpose: simcli replay all --record"));
    }
}

/// Going out, eating at a counter, seeing the medic; and the switches of the settings.
#[test]
fn places_do_their_job() {
    let mut s = town(12);
    let a = who(&s, "Lorcan");
    play(&mut s, a);
    s.w.pm(a).job = None;
    to_hour(&mut s, 11.0);
    let cafe = lot(&s, "cafe");
    let home = s.w.p(a).home;
    cmd(&mut s, json!({"cmd":"travel","people":[a],"lot":cafe}));
    for _ in 0..180 {
        s.w.pm(a).needs = [60.0, 90.0, 90.0, 90.0, 90.0, 90.0];
        s.step(TICKS_PER_MIN);
        if s.w.p(a).lot == cafe && s.w.p(a).walk.is_none() {
            break;
        }
    }
    assert_eq!(s.w.p(a).lot, cafe);
    let till = s.w.objects.iter().find(|o| o.lot == cafe && s.d.obj(o.def).has(s.d.tag("service_counter"))).map(|o| o.id);
    let till = till.unwrap_or_else(|| panic!("no counter in the cafe"));
    let item = ask(&mut s, json!({"q":"venue","lot":cafe}))["menu"][0]["id"].clone();
    let funds = s.w.homes.get(home).unwrap().funds;
    cmd(&mut s, json!({"cmd":"queue","person":a,"interaction":"order","object":till,"choice":item,"now":true}));
    let e = until(&mut s, 60, |e| e["k"] == "paid" && e["who"] == a);
    assert!(e.is_some(), "never paid: {}", s.w.doing(&s.d, a));
    assert!(s.w.homes.get(home).unwrap().funds < funds);
    let clinic = lot(&s, "clinic");
    cmd(&mut s, json!({"cmd":"travel","people":[a],"lot":clinic}));
    for _ in 0..240 {
        s.w.pm(a).needs = [70.0, 90.0, 90.0, 90.0, 90.0, 90.0];
        s.step(TICKS_PER_MIN);
        if s.w.p(a).lot == clinic && s.w.p(a).walk.is_none() {
            break;
        }
    }
    assert_eq!(s.w.p(a).lot, clinic, "{} at {}", s.w.doing(&s.d, a), s.w.hour());
}

#[test]
fn switches_are_obeyed() {
    let mut s = town(13);
    cmd(&mut s, json!({"cmd":"settings","ageing":0.0,"neighbours":false,"fires":false,"death":false}));
    let ages: Vec<(u32, f32)> = s.w.people.iter().map(|p| (p.id, p.age)).collect();
    let homes: Vec<(u32, u32)> = s.w.people.iter().map(|p| (p.id, p.home)).collect();
    s.step(9 * TICKS_PER_DAY);
    for (id, a) in ages {
        assert_eq!(s.w.p(id).age, a, "{} aged", s.w.p(id).first);
    }
    assert!(s.w.count.deaths.is_empty());
    assert_eq!(s.w.count.more.get("fires"), None);
    assert_eq!(s.w.count.more.get("newcomers"), None);
    for (id, h) in homes {
        assert_eq!(s.w.p(id).home, h, "{} moved", s.w.p(id).first);
    }
}

/// Can one tell who somebody is by watching: what they do, what they say, where and with whom? Moods do not count.
#[test]
fn traits_can_be_read() {
    let (avg, text) = crate::many_towns::readability(&defs(), 9, 16);
    assert!(avg > 0.7, "{text}");
}
