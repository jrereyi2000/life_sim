//! What must always hold. `cargo test --release` (debug works too, only slower).
use crate::{bundle, soak, test_room};
use serde_json::{json, Value};
use simcore::clock::*;
use simcore::defs::*;
use simcore::Sim;
use std::path::Path;
use std::sync::{Arc, OnceLock};

fn defs() -> Arc<Defs> {
    static D: OnceLock<Arc<Defs>> = OnceLock::new();
    D.get_or_init(|| {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        Arc::new(Defs::from_bundle(bundle(&data, "first_house").unwrap()).unwrap())
    })
    .clone()
}
fn house(seed: u64) -> Sim {
    let mut s = Sim::start(defs(), seed).unwrap();
    s.w.listen = true;
    s
}
fn who(s: &Sim, name: &str) -> u32 {
    s.w.people.iter().find(|p| p.first == name).unwrap().id
}
fn cmd(s: &mut Sim, v: Value) -> Value {
    s.command(&v.to_string()).unwrap_or_else(|e| panic!("{v}: {e}"))
}
fn ask(s: &mut Sim, v: Value) -> Value {
    s.query(&v.to_string()).unwrap_or_else(|e| panic!("{v}: {e}"))
}
fn thing(s: &Sim, def: &str) -> u32 {
    s.w.objects.iter().find(|o| s.d.obj(o.def).id == def).unwrap_or_else(|| panic!("no {def}")).id
}

/// Run and check the world every ten seconds of play. Returns (minutes two people stood in each other, minutes looked at).
fn live(s: &mut Sim, days: f32) -> (u32, u32) {
    let d = s.d.clone();
    let (mut close, mut n) = (0, 0);
    for _ in 0..(days * 1440.0) as u32 {
        s.step(TICKS_PER_MIN);
        let bad = s.w.audit(&d);
        assert!(bad.is_empty(), "tick {}: {bad:?}", s.w.tick);
        close += s.w.overlaps().len() as u32;
        n += 1;
    }
    (close, n)
}

#[test]
fn a_week_without_help() {
    let mut s = house(1);
    let (close, n) = live(&mut s, 7.0);
    assert!(s.w.people.iter().all(|p| !p.dead && p.starving == 0.0));
    assert!(s.w.people.iter().all(|p| p.needs.iter().filter(|n| **n < 8.0).count() < 2), "somebody is falling apart");
    assert!(s.w.count.meals >= 7, "only {} meals", s.w.count.meals);
    assert!(s.w.count.accidents <= 1 && s.w.count.teleports <= 1);
    assert!(s.w.count.failed_actions * 10 < s.w.count.finished_actions);
    assert!(s.w.homes.iter().all(|h| h.funds > 0 && h.debt == 0));
    assert!(close * 200 < n, "people stood in each other for {close} of {n} minutes");
    // They slept at night.
    let bed = s.w.people.iter().map(|p| p.time_use[s.d.activities.iter().position(|a| a.id == "sleep").unwrap()]).min().unwrap();
    assert!(bed > 7 * 390, "slept only {bed} minutes in a week");
}

#[test]
fn many_families_stay_sound() {
    for seed in 200..212 {
        let mut s = soak::family(&defs(), seed);
        let (close, n) = live(&mut s, 3.0);
        assert!(close * 100 < n, "seed {seed}: people stood in each other for {close} of {n} minutes");
        let starved = s.w.count.deaths.keys().any(|k| k.contains("hunger") || k.contains("starv"));
        assert!(!starved, "seed {seed}: starved");
    }
}

#[test]
fn same_seed_same_life() {
    let (mut a, mut b, mut c) = (house(5), house(5), house(6));
    a.step(20_000);
    for _ in 0..2_000 {
        b.step(10);
        // Looking must not change anything.
        b.snapshot();
    }
    c.step(20_000);
    let id = who(&a, "Maren");
    ask(&mut b, json!({"q":"menu","person":id,"target":who(&a, "Dele")}));
    ask(&mut b, json!({"q":"observe","person":id}));
    assert_eq!(a.hash(), b.hash());
    assert_ne!(a.hash(), c.hash());
}

#[test]
fn saving_changes_nothing() {
    for at in [3_000, 9_137, 25_011, 61_803] {
        let mut a = house(3);
        a.step(at);
        let save = a.save();
        let mut b = Sim::resume(a.d.clone(), &save).unwrap();
        assert_eq!(a.hash(), b.hash(), "right after loading at {at}");
        for i in 0..20 {
            a.step(1_000);
            b.step(1_000);
            assert_eq!(a.hash(), b.hash(), "{} ticks after loading at {at}", (i + 1) * 1000);
        }
    }
}

#[test]
fn orders_come_first() {
    let mut s = house(2);
    s.step(3 * 600);
    let maren = who(&s, "Maren");
    let shelf = thing(&s, "bookcase");
    // Whatever she is doing by her own choice, she drops it for the player.
    let o = cmd(&mut s, json!({"cmd":"queue","person":maren,"interaction":"read_novel","object":shelf}))["order"].as_u64().unwrap() as u32;
    s.step(12 * 10);
    let a = s.w.p(maren).action.as_ref().expect("does nothing");
    assert_eq!(a.order.id, o);
    // Orders are done in the order given, before anything of her own.
    cmd(&mut s, json!({"cmd":"go","person":maren,"x":6.0,"z":2.0}));
    cmd(&mut s, json!({"cmd":"queue","person":maren,"interaction":"stretch_a_bit"}));
    s.events();
    s.step(300 * 10);
    let done: Vec<String> = s.events().iter().filter(|e| e["k"] == "start" && e["who"] == maren).map(|e| e["act"].as_str().unwrap().to_string()).collect();
    assert_eq!(&done[..2], ["go_here", "stretch_a_bit"], "{done:?}");
}

#[test]
fn cancelled_cooking_leaves_no_ghosts() {
    let d = defs();
    for minutes in [1, 3, 6, 10, 14, 18, 25, 32, 40] {
        let mut s = house(4);
        let maren = who(&s, "Maren");
        for p in s.w.people.iter().map(|p| p.id).collect::<Vec<_>>() {
            cmd(&mut s, json!({"cmd":"set_autonomy","person":p,"level":0}));
        }
        let stove = thing(&s, "stove_basic");
        cmd(&mut s, json!({"cmd":"queue","person":maren,"interaction":"cook_meal","object":stove,"choice":"pasta_red","now":true}));
        s.step(minutes * 10);
        cmd(&mut s, json!({"cmd":"cancel_all","person":maren}));
        s.step(200);
        assert!(s.w.audit(&d).is_empty(), "{:?}", s.w.audit(&d));
        let p = s.w.p(maren);
        assert!(p.action.is_none(), "still busy after {minutes} minutes");
        assert_eq!(p.hands, [0, 0], "holding something after {minutes} minutes");
        // (She may stay on the chair she already sits on.)
        let seat = p.slot.filter(|_| p.posture == simcore::person::Posture::Sit).map(|x| x.0);
        assert!(s.w.objects.iter().all(|o| Some(o.id) == seat || !o.used.contains(&maren)), "slot kept after {minutes} minutes");
        assert_eq!(s.w.objects.get(stove).unwrap().state.get("on").copied().unwrap_or(0.0), 0.0, "stove left on after {minutes} minutes");
        assert!(s.w.items.iter().all(|i| i.claim != maren), "claim kept after {minutes} minutes");
        // The stove works for the next one.
        let dele = who(&s, "Dele");
        cmd(&mut s, json!({"cmd":"queue","person":dele,"interaction":"cook_meal","object":stove,"choice":"pasta_red"}));
        let before = s.w.count.meals;
        s.step(180 * 10);
        assert_eq!(s.w.count.meals, before + 1, "nobody can cook after a stop at {minutes} minutes");
    }
}

#[test]
fn everything_can_be_done() {
    let bad: Vec<String> = test_room::sweep_all(&defs(), "")
        .into_iter()
        .filter_map(|(n, e)| if let test_room::Ended::Bad(why) = e { Some(format!("{n}: {why}")) } else { None })
        .collect();
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn love_is_for_grown_ups() {
    let d = defs();
    for s in d.socials.iter().filter(|s| s.tone == "romantic") {
        assert!(s.ages.iter().chain(&s.to).all(|a| a.grown()), "{} is open to the young", s.id);
    }
    // Not by order, and not by cheating the numbers either.
    let mut r = test_room::room(&d, Stage::Adult, Stage::Teen);
    let (me, teen) = (r.me, r.other);
    for v in [json!({"cmd":"debug","what":"romance","person":me,"key":teen.to_string(),"value":90})] {
        let _ = r.s.command(&v.to_string());
    }
    for x in d.socials.iter().filter(|s| s.tone == "romantic") {
        for (a, b) in [(me, teen), (teen, me)] {
            assert!(r.s.command(&json!({"cmd":"social","person":a,"target":b,"social":x.id}).to_string()).is_err(), "{}", x.id);
        }
    }
    let _ = r.s.command(&json!({"cmd":"debug","what":"due","person":teen}).to_string());
    assert_eq!(r.s.w.p(teen).due, 0);
    for p in [me, teen] {
        cmd(&mut r.s, json!({"cmd":"set_autonomy","person":p,"level":2}));
    }
    r.s.step(4 * TICKS_PER_DAY);
    assert_eq!(r.s.w.rel(me, teen).map(|x| x.romance).unwrap_or(0.0), 0.0);
    // Nor in families that live on their own.
    for seed in 300..312 {
        let mut s = soak::family(&d, seed);
        s.step(4 * TICKS_PER_DAY);
        let l: Vec<_> = s.w.people.iter().filter(|p| !p.stage.grown()).map(|p| p.id).collect();
        for a in l {
            for b in s.w.people.iter().map(|p| p.id) {
                assert!(a == b || s.w.rel(a, b).is_none_or(|r| r.romance <= 0.0 && !r.kissed), "seed {seed}");
            }
        }
    }
}

#[test]
fn a_whole_life() {
    let mut s = house(8);
    let (maren, dele, wren) = (who(&s, "Maren"), who(&s, "Dele"), who(&s, "Wren"));
    // Birth, with something of both parents.
    cmd(&mut s, json!({"cmd":"debug","what":"due","person":maren}));
    s.step(2 * 600);
    let e = s.events();
    let born = e.iter().find(|e| e["k"] == "born").expect("no birth")["who"].as_u64().unwrap() as u32;
    let b = s.w.p(born);
    assert_eq!(b.stage, Stage::Baby);
    assert!(b.parents.contains(&maren) && b.parents.contains(&dele));
    let skin = |s: &Sim, p: u32| s.w.p(p).appearance["skin"].as_f64().unwrap();
    let (lo, hi) = (skin(&s, maren).min(skin(&s, dele)), skin(&s, maren).max(skin(&s, dele)));
    assert!(skin(&s, born) > lo - 0.12 && skin(&s, born) < hi + 0.12);
    // The baby is looked after without help.
    s.step(2 * TICKS_PER_DAY);
    assert!(!s.w.p(born).dead && s.w.p(born).needs[0] > 5.0, "baby needs {:?}", s.w.p(born).needs);
    // Growing up, one stage at a time.
    while !s.w.p(born).stage.grown() {
        let before = s.w.p(born).stage;
        cmd(&mut s, json!({"cmd":"debug","what":"birthday","person":born}));
        assert_eq!(s.w.p(born).stage as u8, before as u8 + 1);
        s.step(3_000);
    }
    assert!(!s.w.p(born).traits.is_empty());
    // Death: the others grieve, a grave stands, the household goes on.
    s.events();
    cmd(&mut s, json!({"cmd":"debug","what":"die","person":dele}));
    s.step(600);
    assert!(s.w.p(dele).dead && s.w.p(maren).partner == 0);
    let sad = |p: u32| s.w.p(p).buffs.iter().any(|b| s.d.moods[s.d.moodlets[b.def.i()].mood.i()].id == "sad");
    assert!(sad(maren) && sad(wren), "nobody grieves");
    assert!(s.w.objects.iter().any(|o| s.d.obj(o.def).tags.contains(&s.d.tag("grave")) && !o.label.is_empty()), "no grave");
    let fam = ask(&mut s, json!({"q":"family","id":wren}));
    assert!(fam["people"].as_array().unwrap().iter().any(|p| p["id"] == dele && p["dead"] == true));
    // The last grown-up dies: the child is not left alone, and what they owned goes to the heirs.
    cmd(&mut s, json!({"cmd":"debug","what":"die","person":maren}));
    cmd(&mut s, json!({"cmd":"debug","what":"die","person":born}));
    s.step(TICKS_PER_DAY);
    let w = s.w.p(wren);
    assert!(!w.dead);
    assert!(s.w.audit(&s.d).is_empty(), "{:?}", s.w.audit(&s.d));
}

#[test]
fn a_mind_can_live() {
    // A scripted stand-in for a language model: looks every ten minutes, takes the best option it is offered.
    let mut s = house(9);
    let (maren, dele) = (who(&s, "Maren"), who(&s, "Dele"));
    assert!(s.command(&json!({"cmd":"mind","person":maren,"act":{"do":"cancel"}}).to_string()).is_err(), "not attached yet");
    cmd(&mut s, json!({"cmd":"mind_attach","person":maren}));
    let (mut acts, mut lines) = (0, 0);
    for i in 0..3 * 144 {
        s.step(100);
        let o = ask(&mut s, json!({"q":"observe","person":maren}));
        assert!(serde_json::to_string(&o).unwrap().len() < 12_000, "too long to read");
        if o["away"] == true {
            continue;
        }
        if i % 9 == 0 {
            if let Some(x) = o["say"].as_array().unwrap().iter().find(|x| x["to"] == dele) {
                let social = x["socials"][0]["id"].as_str().or(x["socials"][0].as_str()).unwrap_or("small_talk").to_string();
                let c = json!({"cmd":"mind","person":maren,"act":{"do":"say","to":dele,"social":social,"line":"I kept you some soup."}});
                lines += s.command(&c.to_string()).is_ok() as u32;
                continue;
            }
        }
        if o["doing"].as_str().is_none_or(|d| d.is_empty() || d == "nothing" || d.contains("standing")) || s.w.p(maren).action.is_none() {
            if let Some(best) = o["options"].as_array().unwrap().first() {
                acts += s.command(&json!({"cmd":"mind","person":maren,"act":{"do":"option","id":best["id"]}}).to_string()).is_ok() as u32;
            }
        }
    }
    let p = s.w.p(maren);
    assert!(!p.dead && p.needs.iter().all(|n| *n > 5.0), "{:?}", p.needs);
    assert!(acts > 25 && lines > 3, "{acts} acts, {lines} lines");
    let said = s.events().iter().filter(|e| e["k"] == "say" && e["text"] == "I kept you some soup.").count();
    assert!(said > 0, "her words were never spoken");
    for bad in [json!({"do":"option","id":"fly_away@o1"}), json!({"do":"option","id":"sleep@p1"}), json!({"do":"say","to":dele,"social":"no_such","line":""}), json!({"do":"jump"})] {
        assert!(s.command(&json!({"cmd":"mind","person":maren,"act":bad}).to_string()).is_err(), "{bad}");
    }
    cmd(&mut s, json!({"cmd":"mind_release","person":maren,"plan":[{"what":"music","weight":2.0,"hours":6}]}));
    s.step(TICKS_PER_DAY);
    assert!(!s.w.p(maren).dead);
}

#[test]
fn building_can_be_undone() {
    let r = test_room::room(&defs(), Stage::Adult, Stage::Adult);
    let (mut s, lot) = (r.s, r.lot);
    let home = s.w.p(r.me).home;
    let look = |s: &mut Sim| {
        let mut v = ask(s, json!({"q":"static"}));
        v["rev"] = Value::Null;
        // Ids of re-placed things may differ; what stands where may not.
        for o in v["objects"].as_array_mut().unwrap() {
            o["id"] = Value::Null;
            o["parent"] = Value::Null;
        }
        v["objects"].as_array_mut().unwrap().sort_by_key(|o| o.to_string());
        (v, s.w.homes.get(home).unwrap().funds)
    };
    let sofa = thing(&s, "sofa_three");
    let edits = [
        json!({"cmd":"room","lot":1,"rect":[12,8,5,5],"paint":["wall_siding","wall_cream"],"floor":"floor_oak"}),
        json!({"cmd":"opening","lot":1,"at":[12,9],"along":"z","def":"door_panel","swatch":"red"}),
        json!({"cmd":"place","lot":1,"def":"chair_dining_oak","x":14.5,"z":9.0,"rot":2}),
        json!({"cmd":"move","object":sofa,"x":14.5,"z":11.5,"rot":4}),
        json!({"cmd":"recolour","object":sofa,"swatch":"charcoal"}),
        json!({"cmd":"paint_room","lot":1,"at":[14,10],"mat":"wall_sage"}),
        json!({"cmd":"floor","lot":1,"rect":[13,9,2,2],"mat":"floor_deck"}),
        json!({"cmd":"wall","lot":1,"from":[4,18],"to":[9,18]}),
        json!({"cmd":"delete_wall","lot":1,"from":[4,18],"to":[6,18]}),
        json!({"cmd":"delete_opening","lot":1,"at":[12,9],"along":"z"}),
        json!({"cmd":"roof","lot":1,"roof":{"style":"hip","pitch":25,"overhang":0.3,"color":"#444444"}}),
        json!({"cmd":"sell","object":sofa}),
    ];
    let edits = edits.map(|mut e| {
        if !e["lot"].is_null() {
            e["lot"] = json!(lot);
        }
        e
    });
    let mut looks = vec![look(&mut s)];
    let mut skipped = vec![];
    for e in &edits {
        match s.command(&e.to_string()) {
            Ok(_) => looks.push(look(&mut s)),
            Err(why) => skipped.push(format!("{e}: {why}")),
        }
    }
    assert!(skipped.is_empty(), "{skipped:#?}");
    let n = looks.len();
    for i in (0..n - 1).rev() {
        cmd(&mut s, json!({"cmd":"undo"}));
        assert!(look(&mut s) == looks[i], "undoing step {} did not bring back what was there", i);
    }
    assert!(s.command(r#"{"cmd":"undo"}"#).is_err());
    for l in &looks[1..] {
        cmd(&mut s, json!({"cmd":"redo"}));
        assert!(look(&mut s) == *l, "redo differs");
    }
    // The family still lives there.
    live(&mut s, 0.5);
}

#[test]
fn nonsense_is_refused_politely() {
    let mut s = house(1);
    let h = s.hash();
    for c in [
        "", "{}", "[]", r#"{"cmd":"fly"}"#, r#"{"cmd":"go","person":9999,"x":1,"z":1}"#, r#"{"cmd":"queue","person":114,"interaction":"cook_meal","object":999}"#,
        r#"{"cmd":"place","lot":1,"def":"no_such","x":1,"z":1}"#, r#"{"cmd":"place","lot":77,"def":"sofa_three","x":1,"z":1}"#, r#"{"cmd":"place","lot":1,"def":"sofa_three","x":-400,"z":1e9}"#,
        r#"{"cmd":"wall","lot":1,"from":[-5,0],"to":[900,0]}"#, r#"{"cmd":"wall","lot":1,"from":[1,1],"to":[3,4]}"#, r#"{"cmd":"floor","lot":1,"rect":[0,0,-3,99999],"mat":"floor_oak"}"#,
        r#"{"cmd":"sell","object":0}"#, r#"{"cmd":"cancel","person":0}"#, r#"{"cmd":"move_in","home":113,"lot":9}"#, r#"{"cmd":"move","object":3,"x":5,"z":5,"typo":1}"#,
        r#"{"cmd":"opening","lot":1,"at":[500,500],"along":"q","def":"door_panel"}"#, r#"{"cmd":"levels","lot":1,"levels":200}"#,
    ] {
        assert!(s.command(c).is_err(), "accepted: {c}");
    }
    assert_eq!(s.hash(), h, "a refused command changed something");
    assert!(Sim::resume(s.d.clone(), "{}").is_err());
}

#[test]
fn the_manual_is_right() {
    let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/API.md")).unwrap();
    let mut n = 0;
    let mut s = house(1);
    for (i, _) in text.match_indices("{\"cmd\":").chain(text.match_indices("{\"q\":")) {
        let Some(Ok(v)) = serde_json::Deserializer::from_str(&text[i..]).into_iter::<Value>().next() else { continue };
        let r = if v["q"].is_null() { s.command(&v.to_string()) } else { s.query(&v.to_string()) };
        if let Err(e) = r {
            let wrong = ["unknown", "missing field", "invalid", "no query", "Unknown", "no object called", "is no such wall"].iter().any(|w| e.contains(w));
            assert!(!wrong, "{v}: {e}");
        }
        n += 1;
    }
    assert!(n > 45, "only {n} examples found");
}

#[test]
fn unpaid_bills_have_consequences() {
    let mut r = test_room::room(&defs(), Stage::Adult, Stage::Adult);
    let home = r.s.w.p(r.me).home;
    let (mut dark, mut dry) = (0, 0);
    for day in 0..24 {
        // Nobody acts on their own here; keep them alive.
        for p in [r.me, r.other] {
            r.s.w.pm(p).needs = [90.0; 6];
        }
        r.s.step(TICKS_PER_DAY / 2);
        for p in [r.me, r.other] {
            r.s.w.pm(p).needs = [90.0; 6];
        }
        r.s.step(TICKS_PER_DAY / 2);
        let h = r.s.w.homes.get(home).unwrap();
        if !h.power && dark == 0 {
            dark = day;
        }
        if !h.water && dry == 0 {
            dry = day;
        }
    }
    assert!(dark > 0 && dry > dark, "power off on day {dark}, water on day {dry}");
    assert!(r.s.w.count.cutoffs >= 2);
    let paid = cmd(&mut r.s, json!({"cmd":"pay_bills","home":home}))["paid"].as_i64().unwrap();
    let h = r.s.w.homes.get(home).unwrap();
    assert!(paid > 0 && h.power && h.water && h.bills.due == 0);
}

#[test]
fn hunger_kills_slowly_and_with_warning() {
    let mut r = test_room::room(&defs(), Stage::Adult, Stage::Adult);
    let mut warned = 0;
    for hour in 0..24 * 6 {
        for p in [r.me, r.other] {
            let food = r.s.w.p(p).needs[0];
            r.s.w.pm(p).needs = [food, 90.0, 90.0, 90.0, 90.0, 90.0];
        }
        r.s.step(600);
        for e in r.s.events() {
            if e["k"] == "notice" && e["kind"] == "danger" && warned == 0 {
                warned = hour;
            }
            if e["k"] == "died" {
                assert!(warned > 0 && hour >= warned + 12, "warned at hour {warned}, dead at {hour}");
                assert!(e["cause"].as_str().unwrap().contains("hung") || e["cause"].as_str().unwrap().contains("starv"), "{e}");
                return;
            }
        }
    }
    panic!("nobody can starve");
}

#[test]
fn upstairs_is_a_place() {
    let mut r = test_room::room(&defs(), Stage::Adult, Stage::Adult);
    let (me, lot) = (r.me, r.lot);
    cmd(&mut r.s, json!({"cmd":"levels","lot":lot,"levels":2}));
    let id = test_room::put(&mut r, "stairs_straight", &Default::default()).unwrap();
    let e = r.s.command(&json!({"cmd":"room","lot":lot,"rect":[3,4,20,12],"level":1,"floor":"floor_oak"}).to_string());
    assert!(e.is_ok(), "{e:?}");
    let o = r.s.w.objects.get(id).unwrap();
    let (x, z) = (o.x, o.z);
    // Somewhere up there, away from the stairs.
    let far = [(5.5, 6.5), (20.5, 6.5), (5.5, 14.0), (20.5, 14.0)].into_iter().max_by(|a, b| {
        let f = |p: &(f32, f32)| (p.0 - x).powi(2) + (p.1 - z).powi(2);
        f(a).total_cmp(&f(b))
    }).unwrap();
    cmd(&mut r.s, json!({"cmd":"go","person":me,"x":far.0,"z":far.1,"level":1}));
    r.s.step(900);
    let p = r.s.w.p(me);
    assert_eq!(p.l, 1, "still at {:.1},{:.1} level {}", p.x, p.z, p.l);
    assert!((p.x - far.0).abs() < 0.6 && (p.z - far.1).abs() < 0.6);
    cmd(&mut r.s, json!({"cmd":"go","person":me,"x":12.5,"z":2.0,"level":0}));
    r.s.step(900);
    assert_eq!(r.s.w.p(me).l, 0);
}

#[test]
fn families_come_and_go() {
    let mut s = soak::town(&defs(), 3, 2);
    let lots: Vec<u32> = s.w.lots.iter().map(|l| l.id).collect();
    let homes: Vec<u32> = s.w.homes.iter().map(|h| h.id).collect();
    let suggestion = cmd(&mut s, json!({"cmd":"random_person","stage":"adult"}));
    assert!(suggestion["first"].is_string());
    let new = json!({"cmd":"create_household","name":"Fox","lot":lots[1],"people":[{"first":"Ada","last":"Fox","pronoun":"she","stage":"adult","traits":["curious","tidy"],"skills":{"logic":2}}]});
    assert!(s.command(&new.to_string()).is_err(), "the lot is taken");
    cmd(&mut s, json!({"cmd":"move_out","home":homes[1],"homeless":true}));
    let r = cmd(&mut s, new);
    let (fox, ada) = (r["home"].as_u64().unwrap() as u32, r["people"][0].as_u64().unwrap() as u32);
    assert_eq!(s.w.p(ada).lot, lots[1]);
    cmd(&mut s, json!({"cmd":"set_looks","person":ada,"appearance":{"hair":"curls"}}));
    assert_eq!(s.w.p(ada).appearance["hair"], "curls");
    let who = s.w.homes.get(homes[0]).unwrap().members[0];
    cmd(&mut s, json!({"cmd":"move_person","person":who,"home":fox}));
    assert!(s.w.homes.get(fox).unwrap().members.contains(&who));
    live(&mut s, 1.5);
}
