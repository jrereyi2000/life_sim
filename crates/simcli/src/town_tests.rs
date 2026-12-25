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
fn town(seed: u64) -> Sim {
    let mut s = Sim::start(defs(), seed).unwrap();
    s.w.listen = true;
    s
}
fn who(s: &Sim, name: &str) -> u32 {
    s.w.people.iter().find(|p| p.first == name).unwrap().id
}
fn lot(s: &Sim, kind: &str) -> u32 {
    s.w.lots.iter().find(|l| l.kind == kind).unwrap().id
}
fn cmd(s: &mut Sim, v: Value) -> Value {
    s.command(&v.to_string()).unwrap_or_else(|e| panic!("{v}: {e}"))
}
fn ask(s: &mut Sim, v: Value) -> Value {
    s.query(&v.to_string()).unwrap_or_else(|e| panic!("{v}: {e}"))
}
/// Run until an event of this kind (and matching) appears; the minutes it took.
fn until(s: &mut Sim, minutes: u32, f: impl Fn(&Value) -> bool) -> Option<(u32, Value)> {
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
fn play(s: &mut Sim, pid: u32) {
    s.w.settings.active = s.w.p(pid).home;
}
fn to_hour(s: &mut Sim, h: f32) {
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
    for p in s.w.people.iter().filter(|p| p.stage > Stage::Toddler) {
        assert!(s.w.rels.iter().any(|r| (r.a == p.id || r.b == p.id) && s.w.p(r.a).home != s.w.p(r.b).home), "{} knows nobody", p.first);
    }
}

#[test]
fn guests_ring_and_are_let_in() {
    let mut s = town(3);
    to_hour(&mut s, 18.0);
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
    cmd(&mut s, json!({"cmd":"invite","person":host,"guest":guest}));
    let bell = until(&mut s, 200, |e| {
        if e["who"] == guest && e["k"] == "failed" {
            eprintln!("bell {e}");
        }
        e["k"] == "doorbell" && e["who"] == guest
    });
    assert!(bell.is_some(), "nobody rang: {} at {:?}", s.w.doing(&s.d, guest), s.w.p(guest).guest);
    let r = until(&mut s, 30, |e| e["k"] == "let_in" && e["who"] == guest);
    assert!(r.is_some(), "nobody opened: {} / {}", s.w.doing(&s.d, host), s.w.doing(&s.d, guest));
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
    for seed in 1..=4 {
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
    assert!(good >= 3, "only {good} of 4 dinners sat down together");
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
    assert_eq!(s.w.p(a).home, s.w.p(b).home);
}

#[test]
fn candles_make_a_year() {
    let mut s = town(5);
    let wren = who(&s, "Wren");
    to_hour(&mut s, 5.5);
    s.w.pm(wren).age = 100.0;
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
    s.step(3_000);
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
    cmd(&mut s, json!({"cmd":"move_out","home":r["home"]}));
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
    let lots: Vec<u32> = ["Priya", "Caspian"].map(|n| { let h = s.w.p(who(&s, n)).home; let l = s.w.homes.get(h).unwrap().lot; cmd(&mut s, json!({"cmd":"move_out","home":h})); l }).to_vec();
    let r = cmd(&mut s, json!({"cmd":"import_cast","cast":"harbour_folk","homes":{"Brine": lots[0]}}));
    assert_eq!(r["homes"].as_array().unwrap().len(), 3, "{r}");
    let (g, o, h, w) = (who(&s, "Gulliver"), who(&s, "Oona"), who(&s, "Hester"), who(&s, "Walter"));
    assert_eq!(s.w.rel(g, o).unwrap().bond, Bond::Ex);
    assert_eq!(s.w.home_lot(o), lots[0]);
    assert!(s.w.friend(h, w) > 20.0 && s.w.p(o).diary.len() >= 2);
    s.step(2 * TICKS_PER_DAY);
    assert!(s.w.audit(&s.d).is_empty());
}
