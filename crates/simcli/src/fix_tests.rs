//! One test per finding of the independent reviews (docs/reviews).
use crate::town_tests::*;
use serde_json::json;
use simcore::clock::hhmm;
use simcore::defs::*;
use simcore::person::*;
use simcore::state::Bond;

/// Babies lie or are held; whoever is being looked after waits.
#[test]
fn small_ones_are_carried() {
    let (mut held, mut cots, mut fed) = (0, 0, 0);
    for seed in [3, 5] {
        let mut s = town(seed);
        let tag = s.d.tag("crib");
        for m in 0..3 * 1440 {
            s.step(10);
            for p in s.w.people.iter().filter(|p| p.stage <= Stage::Toddler && p.present()) {
                let name = format!("seed {seed} minute {m}: {}", p.first);
                if p.carrier != 0 {
                    held += 1;
                    let q = s.w.p(p.carrier);
                    assert!(q.present() && q.lot == p.lot && q.pos().dist(p.pos()) < 0.7, "{name} is far from the arms");
                } else if p.stage == Stage::Baby {
                    assert!(p.posture == Posture::Lie && p.walk.is_none(), "{name} stands or walks");
                    assert!(p.lot != 0, "{name} lies in the street");
                    if let Some((o, _)) = p.slot {
                        assert!(s.d.obj(s.w.objects.get(o).unwrap().def).has(tag), "{name} lies in the wrong place");
                        cots += 1;
                    }
                }
                assert!(p.queue.len() < 10, "{name}: {:?}", p.queue.iter().map(|o| (&s.d.act(o.act).id, o.source)).collect::<Vec<_>>());
            }
        }
        fed += s.w.events.iter().filter(|e| e["k"] == "lifted").count();
        let bad = s.w.audit(&s.d);
        assert!(bad.is_empty(), "{bad:?}");
    }
    println!("held {held} cots {cots} lifted {fed}");
    assert!(held > 60 && cots > 1000 && fed > 10, "held {held} minutes, in cots {cots}, lifted {fed} times");
}

#[test]
fn feeding_by_order_is_with_the_child_in_the_arms() {
    let mut s = town(3);
    to_hour(&mut s, 9.0);
    let (joss, finn) = (who(&s, "Joss"), who(&s, "Finn"));
    play(&mut s, joss);
    cmd(&mut s, json!({"cmd":"debug","what":"need","person":finn,"key":"food","value":20}));
    cmd(&mut s, json!({"cmd":"queue","person":joss,"interaction":"feed_baby","target":finn,"now":true}));
    let (mut arms, mut food) = (0, 0.0);
    for _ in 0..90 {
        s.step(10);
        let snap: serde_json::Value = serde_json::from_str(&s.snapshot()).unwrap();
        let p = snap["p"].as_array().unwrap().iter().find(|p| p["id"] == finn).unwrap().clone();
        if p["held"]["by"] == joss {
            assert_eq!(p["post"], "held");
            arms += 1;
            food = s.w.p(finn).needs[0];
            let q = snap["p"].as_array().unwrap().iter().find(|p| p["id"] == joss).unwrap().clone();
            assert!(q["anim"]["id"] == "comfort_baby" || q["up"].is_object() || q["anim"].is_object(), "{q}");
        } else {
            assert!(p["post"] == "lie" || p["out"] == true, "{p}");
        }
    }
    assert!(arms > 3 && food > 60.0, "in arms {arms} minutes, food {food}");
    assert_eq!(s.w.p(finn).carrier, 0, "put down again");
}

#[test]
fn babies_travel_in_arms() {
    let mut s = town(3);
    to_hour(&mut s, 10.0);
    let (joss, finn) = (who(&s, "Joss"), who(&s, "Finn"));
    play(&mut s, joss);
    let park = lot(&s, "park");
    assert!(s.command(&json!({"cmd":"travel","people":[finn],"lot":park}).to_string()).unwrap_err().contains("carried"));
    cmd(&mut s, json!({"cmd":"debug","what":"need","person":finn,"key":"food","value":95}));
    cmd(&mut s, json!({"cmd":"travel","people":[joss,finn],"lot":park}));
    let mut there = false;
    for _ in 0..90 {
        s.step(10);
        there |= s.w.p(finn).lot == park;
        if s.w.p(finn).lot == 0 {
            assert_eq!(s.w.p(finn).carrier, joss);
        }
    }
    assert!(there, "{} {}", s.w.p(finn).lot, s.w.p(joss).lot);
    // And back again with them.
    cmd(&mut s, json!({"cmd":"queue","person":joss,"interaction":"go_home","now":true}));
    s.step(1200);
    assert_eq!(s.w.p(finn).lot, s.w.home_lot(finn));
}

fn refused(s: &mut simcore::Sim, v: serde_json::Value) -> String {
    match s.command(&v.to_string()) {
        Ok(a) => panic!("{v} was accepted: {a}"),
        Err(e) => e,
    }
}

#[test]
fn numbers_have_to_make_sense() {
    let mut s = town(1);
    let (maren, home) = (who(&s, "Maren"), s.w.p(who(&s, "Maren")).home);
    let before = s.hash();
    for c in [
        r#"{"cmd":"go","person":P,"x":3.5e38,"z":2,"level":0}"#, r#"{"cmd":"go","person":P,"x":1e30,"z":2}"#, r#"{"cmd":"go","person":P,"x":9000,"z":2}"#,
        r#"{"cmd":"room","lot":1,"rect":[1,1,2147483647,2147483647]}"#, r#"{"cmd":"floor","lot":1,"rect":[2147483000,1,2000,1]}"#,
        r#"{"cmd":"create_household","name":"X","people":[{"first":"A","stage":"adult","age":3.5e38},{"first":"B","stage":"adult"}],"ties":[{"between":[0,1],"friend":3.5e38}]}"#,
        r#"{"cmd":"create_household","name":"X","funds":-5000,"people":[{"first":"A","stage":"adult"}]}"#, r#"{"cmd":"create_household","name":"X","people":[]}"#,
        r#"{"cmd":"create_household","name":"X","people":[{"first":"A","stage":"child"},{"first":"B","stage":"baby"}]}"#,
        r#"{"cmd":"set_looks","person":P,"outfit":"dragon"}"#, r#"{"cmd":"roof","lot":1,"roof":{"pitch":9000}}"#,
        r#"{"cmd":"settings","autonomy":0,"lifespan":"purple"}"#,
    ] {
        let c = c.replace(":P,", &format!(":{maren},"));
        let e = s.command(&c).expect_err(&c);
        assert!(e.len() < 200, "{e}");
    }
    let long = "a".repeat(20_000);
    refused(&mut s, json!({"cmd":"set_looks","person":maren,"first":long}));
    refused(&mut s, json!({"cmd":"rename_lot","lot":1,"name":"\u{0007}bell"}));
    assert_eq!(s.hash(), before, "something changed all the same");
    // Saves are looked at before they are written and after they are read.
    let good = s.save();
    s.w.pm(maren).x = f32::NAN;
    assert!(s.save_checked().unwrap_err().contains("Maren"));
    let d = s.d.clone();
    for (from, to) in [("\"funds\":", "\"funds\":-2000000000,\"x\":"), ("\"needs\":[", "\"needs\":[7000.0,1.0,1.0,1.0,1.0,1.0],\"y2\":["), ("\"partner\":", "\"partner\":99999,\"y3\":")] {
        let e = simcore::Sim::resume(d.clone(), &good.replacen(from, to, 1)).err().expect(from);
        assert!(e.starts_with("the save file is damaged: "), "{e}");
    }
    assert!(simcore::Sim::resume(d, &good).is_ok());
    let _ = home;
}

#[test]
fn nobody_starves_without_a_house() {
    let mut s = town(3);
    let maren = who(&s, "Maren");
    let home = s.w.p(maren).home;
    let was = s.w.home_lot(maren);
    assert!(refused(&mut s, json!({"cmd":"move_out","home":home})).contains("homeless"));
    let a = cmd(&mut s, json!({"cmd":"move_out","home":home,"homeless":true}));
    assert!(a["warning"].as_str().unwrap().contains("guest house"));
    let funds = s.w.homes.get(home).unwrap().funds;
    s.step(10 * 14_400);
    let h = s.w.homes.get(home).unwrap();
    assert!(h.lot == 0 && h.funds == (funds - 360).max(0), "{} from {funds}", h.funds);
    for m in h.members.clone() {
        assert!(!s.w.p(m).dead && s.w.p(m).needs.iter().all(|n| *n > 40.0));
    }
    // A house again, theirs if nobody was quicker.
    let lot = if s.w.vacant(was).is_ok() { was } else { s.w.vacant_lots().first().copied().unwrap_or(0) };
    let r = if lot != 0 { json!({"cmd":"move_in","home":home,"lot":lot}) } else { json!({"cmd":"move_in","home":home,"lot":was,"swap":true}) };
    cmd(&mut s, r);
    s.step(600);
    assert!(s.w.p(maren).present() || s.w.on_duty(maren));
    // Two families trade places.
    let joss = who(&s, "Joss");
    let (a, b) = (s.w.home_lot(maren), s.w.home_lot(joss));
    cmd(&mut s, json!({"cmd":"move_in","home":home,"lot":b,"swap":true}));
    assert_eq!((s.w.home_lot(maren), s.w.home_lot(joss)), (b, a));
    s.step(7_200);
    assert_eq!(s.w.audit(&s.d), Vec::<String>::new());
}

#[test]
fn the_player_has_the_last_word() {
    let mut s = town(5);
    let (cas, yuki) = (who(&s, "Caspian"), who(&s, "Yuki"));
    play(&mut s, cas);
    let d = s.d.clone();
    let key = |id: &str| simcore::keys::SocialKey(d.socials.iter().position(|x| x.id == id).unwrap() as u16);
    for q in ["friend", "romance"] {
        cmd(&mut s, json!({"cmd":"debug","what":q,"person":cas,"key":yuki.to_string(),"value":80}));
    }
    // She asks; he has to be asked.
    s.w.apply_social(&d, 0, yuki, cas, key("ask_steady"), true);
    assert_eq!(s.w.p(cas).partner, 0);
    let l = ask(&mut s, json!({"q":"decisions"}));
    assert_eq!(l[0]["kind"], "offer_go_steady");
    assert!(s.w.events.iter().any(|e| e["k"] == "decision" && e["options"].as_array().unwrap().len() == 3));
    refused(&mut s, json!({"cmd":"decide","decision":l[0]["id"],"option":"maybe"}));
    cmd(&mut s, json!({"cmd":"decide","decision":l[0]["id"],"option":"yes"}));
    assert_eq!(s.w.p(cas).partner, yuki);
    // Not engaged on the first day, and only once.
    assert!(refused(&mut s, json!({"cmd":"social","person":cas,"target":yuki,"social":"propose"})).contains("Too soon"));
    s.w.rel_mut(cas, yuki).bond_since = 1;
    s.w.tick += 0;
    s.w.social_event(&d, "propose", cas, yuki, true);
    s.w.rel_mut(cas, yuki).bond_since = 1;
    assert!(refused(&mut s, json!({"cmd":"social","person":cas,"target":yuki,"social":"propose"})).contains("engaged already"));
    // Living together: the player says where, and never ends up with an empty house.
    s.w.social_event(&d, "move_in", yuki, cas, true);
    let (hc, hy) = (s.w.p(cas).home, s.w.p(yuki).home);
    assert_ne!(hc, hy);
    let l = ask(&mut s, json!({"q":"decisions"}));
    assert_eq!(l[0]["kind"], "move_in");
    cmd(&mut s, json!({"cmd":"decide","decision":l[0]["id"],"option":"there"}));
    assert_eq!(s.w.p(cas).home, hy);
    assert_eq!(s.w.settings.active, hy);
    // Silence is an answer, too.
    s.w.asked.clear();
    let ada = who(&s, "Nadia");
    play(&mut s, ada);
    s.w.pm(ada).job = None;
    s.w.ask_job(&d, ada);
    assert_eq!(ask(&mut s, json!({"q":"decisions"})).as_array().unwrap().len(), 1);
    s.step(14_400 + 700);
    assert!(s.w.p(ada).job.is_none());
    assert!(s.w.decisions.iter().all(|x| x.t > 14_400));
}

/// Four weeks of one played household: nothing about who lives where, who loves whom and who works where changes by itself.
#[test]
fn played_lives_stand_still_unless_asked() {
    for seed in [5, 6] {
        let mut s = town(seed);
        let cas = who(&s, "Caspian");
        play(&mut s, cas);
        s.w.pm(cas).job = None;
        let home = s.w.p(cas).home;
        for _ in 0..20 {
            s.step(14_400);
            assert_eq!((s.w.p(cas).home, s.w.settings.active, s.w.p(cas).job.is_some(), s.w.p(cas).partner), (home, home, false, 0), "seed {seed}");
        }
        assert!(s.w.count.more.get("decisions").copied().unwrap_or(0) > 0);
    }
}

#[test]
fn staying_away_from_work_has_consequences() {
    let mut s = town(9);
    let cas = who(&s, "Caspian");
    play(&mut s, cas);
    let go = s.d.act_named("go_to_work");
    let mut seen = vec![];
    for _ in 0..28 * 1440 {
        s.step(10);
        if s.w.p(cas).acting() == go && s.w.p(cas).present() {
            cmd(&mut s, json!({"cmd":"cancel","person":cas,"order":0}));
        }
        for e in s.w.events.drain(..) {
            if e["k"] == "notice" && e["kind"] == "job" && e["who"] == cas {
                seen.push(e["text"].as_str().unwrap().to_string());
            }
        }
        if s.w.p(cas).job.is_none() {
            break;
        }
    }
    let all = seen.join("\n");
    for w in ["day off", "warning", "less pay", "Once more", "let go"] {
        assert!(all.contains(w), "no {w} in:\n{all}");
    }
    assert_eq!(s.w.count.fired, 1);
}

#[test]
fn undo_is_fair() {
    let mut s = town(1);
    let maren = who(&s, "Maren");
    play(&mut s, maren);
    let (home, lot) = (s.w.p(maren).home, s.w.home_lot(maren));
    let funds = |s: &simcore::Sim| s.w.homes.get(home).unwrap().funds;
    let mat = |s: &mut simcore::Sim| {
        let l = s.w.lot(lot).unwrap();
        let (x, z, w, d) = (l.x, l.z, l.w, l.d);
        for i in 0..w as i32 * 2 {
            for j in 0..d as i32 * 2 {
                let c = json!({"cmd":"place","lot":lot,"def":"rug_round","x":x + i as f32 * 0.5,"z":z + j as f32 * 0.5});
                if let Ok(a) = s.command(&c.to_string()) {
                    return a["object"].as_u64().unwrap() as u32;
                }
            }
        }
        panic!("no room for a mat");
    };
    let start = funds(&s);
    let m = mat(&mut s);
    s.w.events.clear();
    cmd(&mut s, json!({"cmd":"undo"}));
    assert_eq!(funds(&s), start);
    assert!(s.w.events.iter().any(|e| e["k"] == "money"), "money moves with a word");
    // An hour later it has been walked on.
    cmd(&mut s, json!({"cmd":"redo"}));
    s.step(700);
    assert!(refused(&mut s, json!({"cmd":"undo"})).contains("too long ago"));
    assert_eq!(ask(&mut s, json!({"q":"undo"}))["undo"], 0);
    // Sold, spent, undone: not with an empty purse.
    cmd(&mut s, json!({"cmd":"sell","object":m}));
    cmd(&mut s, json!({"cmd":"debug","what":"funds","home":home,"value":0}));
    assert!(refused(&mut s, json!({"cmd":"undo"})).contains("cost"));
    assert_eq!(funds(&s), 0);
}

#[test]
fn a_painting_is_paid_for_once() {
    let mut s = town(1);
    let maren = who(&s, "Maren");
    play(&mut s, maren);
    let d = s.d.clone();
    let home = s.w.p(maren).home;
    s.w.finish_work(&d, maren, "painting", "Knees".into(), 80.0);
    let id = s.w.works.iter().last().unwrap().id;
    let o = cmd(&mut s, json!({"cmd":"hang_work","work":id}))["object"].as_u64().unwrap() as u32;
    cmd(&mut s, json!({"cmd":"sell","object":o}));
    assert!(refused(&mut s, json!({"cmd":"sell_work","work":id})).contains("sold already"));
    let rich = s.w.homes.get(home).unwrap().funds;
    cmd(&mut s, json!({"cmd":"undo"}));
    assert_eq!(s.w.works.get(id).unwrap().object, o, "it hangs again");
    assert!(s.w.homes.get(home).unwrap().funds < rich);
    cmd(&mut s, json!({"cmd":"sell_work","work":id}));
    assert!(s.command(&json!({"cmd":"undo"}).to_string()).is_err());
}

#[test]
fn half_a_household_is_none() {
    let mut s = town(1);
    let (n, h) = (s.w.people.len(), s.w.homes.len());
    for p in [json!([{"first":"A","stage":"adult"},{"first":"","stage":"adult"}]), json!([{"first":"A","stage":"adult"},{"first":"C","stage":"child","career":"kitchen"}])] {
        refused(&mut s, json!({"cmd":"create_household","name":"Half","people":p}));
        assert_eq!((s.w.people.len(), s.w.homes.len()), (n, h));
    }
    let maren = who(&s, "Maren");
    assert!(refused(&mut s, json!({"cmd":"social","person":maren,"target":maren,"social":"complain"})).contains("oneself"));
}

/// Send somebody to a venue and wait until they are there.
fn go(s: &mut simcore::Sim, pid: u32, kind: &str) -> u32 {
    let lot = s.w.lots.iter().find(|l| l.kind == kind).unwrap().id;
    cmd(s, json!({"cmd":"travel","people":[pid],"lot":lot}));
    for _ in 0..200 {
        s.step(10);
        if s.w.p(pid).lot == lot && s.w.p(pid).walk.is_none() {
            return lot;
        }
    }
    panic!("never arrived at the {kind}: {:?}", s.w.p(pid).walk)
}
fn doing(s: &simcore::Sim, pid: u32) -> String {
    s.w.doing(&s.d, pid)
}

#[test]
fn a_coffee_is_not_a_shopping_trip() {
    let mut s = town(3);
    to_hour(&mut s, 10.0);
    let maren = who(&s, "Maren");
    play(&mut s, maren);
    let cafe = s.w.lots.iter().find(|l| l.kind == "cafe").unwrap().id;
    cmd(&mut s, json!({"cmd":"travel","people":[maren],"lot":cafe}));
    s.step(60);
    assert_eq!(doing(&s, maren), "going to the café");
    let q = s.query(&json!({"q":"person","id":maren}).to_string()).unwrap();
    assert_eq!(q["now"]["name"], "Go to the café");
    let lot = go(&mut s, maren, "cafe");
    assert!(doing(&s, maren).ends_with("the Copper Kettle"), "{}", doing(&s, maren));
    let tag = s.d.tag("service_counter");
    let counter = s.w.objects.iter().find(|o| o.lot == lot && s.d.obj(o.def).has(tag)).unwrap().id;
    cmd(&mut s, json!({"cmd":"queue","person":maren,"interaction":"order","object":counter,"choice":"coffee","now":true}));
    let mut lines = std::collections::BTreeSet::new();
    for _ in 0..150 {
        s.step(10);
        if lines.contains("having a coffee at the Copper Kettle") && s.w.p(maren).acting() != s.d.act_named("order") {
            s.step(30);
            assert_ne!(s.w.p(maren).acting(), s.d.act_named("carry_home"), "shopping after a coffee");
            break;
        }
        lines.insert(doing(&s, maren));
    }
    assert!(lines.contains("having a coffee at the Copper Kettle"), "{lines:?}");
}

/// In town people walk; the bus is only for leaving it.
#[test]
fn nobody_flies_through_the_streets() {
    let mut s = town(5);
    let mut last: std::collections::BTreeMap<u32, (f32, f32, bool)> = Default::default();
    let (mut away, mut back) = (0, 0);
    let stops = s.w.street.stops.clone();
    assert_eq!(stops.len(), 2);
    for _ in 0..14_400 {
        s.step(1);
        for p in s.w.people.iter() {
            let gone = !p.present();
            if let Some((x, z, was)) = last.insert(p.id, (p.x, p.z, gone)) {
                let far = ((p.x - x).powi(2) + (p.z - z).powi(2)).sqrt();
                assert!(was || gone || p.lot != 0 || far < 0.4, "{} jumps {far} m in the street", p.first);
            }
        }
        for e in s.w.events.iter().filter(|e| e["k"] == "bus" && e["t"] == s.w.tick) {
            let at = (e["at"][0].as_f64().unwrap() as f32, e["at"][1].as_f64().unwrap() as f32);
            assert!(stops.iter().any(|x| (x[0] - at.0).abs() < 2.5 && (x[1] - at.1).abs() < 1.0), "{e}");
            if e["to"] == "out" { away += 1 } else { back += 1 }
        }
    }
    println!("{away} rides out, {back} back");
    assert!(away >= 3 && back >= 3, "{away} rides out, {back} back");
}

/// Every room of every house has a lamp in it.
#[test]
fn no_room_is_dark() {
    let s = town(3);
    let lamp = s.d.tag("lamp");
    let mut dark = vec![];
    for l in s.w.lots.iter() {
        let c = s.w.cache(l.id).unwrap();
        for (i, r) in c.rooms.iter().enumerate().filter(|(_, r)| !r.outside && r.tiles > 1) {
            if !c.objects.iter().any(|(o, room)| *room as usize == i && s.d.obj(s.w.objects.get(*o).unwrap().def).has(lamp)) {
                let at = c.room_of[r.level as usize].iter().position(|x| *x as usize == i).unwrap();
                dark.push(format!("{} level {} at {},{} ({} tiles)", l.name, r.level, at % l.w as usize, at / l.w as usize, r.tiles));
            }
        }
    }
    assert!(dark.is_empty(), "{dark:#?}");
}

/// Building is free, but a door nobody can use does not go unmentioned.
#[test]
fn building_nonsense_is_mentioned() {
    let mut s = town(3);
    for l in s.w.lots.iter() {
        let f = s.w.faults(&s.d, l.id);
        assert!(f.is_empty(), "{}: {f:?}", l.name);
    }
    let lot = s.w.lots.iter().find(|l| l.name == "Maple Cottage").unwrap().id;
    let home = s.w.home_on(lot).unwrap().id;
    cmd(&mut s, json!({"cmd":"debug","what":"funds","home":home,"value":50000}));
    let said = |v: serde_json::Value| v["warnings"].as_array().map(|l| l.iter().map(|x| x["text"].as_str().unwrap().to_string()).collect::<Vec<_>>().join(" | ")).unwrap_or_default();
    let a = said(cmd(&mut s, json!({"cmd":"room","lot":lot,"rect":[0,0,4,3],"level":0,"paint":["wall_siding","wall_sage"],"floor":"floor_oak"})));
    assert_eq!(a, "This room has no door yet.");
    let a = said(cmd(&mut s, json!({"cmd":"opening","lot":lot,"at":[1,0],"along":"x","def":"door_panel","swatch":"white","level":0})));
    assert!(a.contains("edge of the plot") && a.contains("Nobody can get into this room"), "{a}");
    let a = said(cmd(&mut s, json!({"cmd":"opening","lot":lot,"at":[1,3],"along":"x","def":"door_panel","swatch":"white","level":0})));
    assert_eq!(a, "");
    let a = said(cmd(&mut s, json!({"cmd":"delete_opening","lot":lot,"at":[1,3],"along":"x","level":0})));
    assert!(a.contains("Nobody can get into"), "{a}");
    assert_eq!(said(cmd(&mut s, json!({"cmd":"undo"}))), "");
}

/// Somebody stands behind every counter, and the café is worth looking into at noon and in the evening.
#[test]
fn places_are_staffed_and_busy() {
    let (mut open, mut staffed) = (std::collections::BTreeMap::new(), std::collections::BTreeMap::new());
    let (mut noon, mut evening, mut n) = (0, 0, 0);
    let mut hours = [0u32; 24];
    for seed in [3, 4, 5, 6, 7, 8] {
        let mut s = town(seed);
        for m in 0..3 * 144 {
            s.step(100);
            let h = s.w.hour();
            for l in s.w.lots.iter().filter(|l| l.kind != "home" && l.kind != "park") {
                let v = s.w.venue_of(&s.d, l.id).unwrap();
                if !s.w.is_open(&s.d, l.id) || h < v.hours[0] + 0.3 || h > v.hours[1] - 0.6 {
                    continue;
                }
                *open.entry(l.kind.clone()).or_insert(0) += 1;
                *staffed.entry(l.kind.clone()).or_insert(0) += s.w.people.iter().any(|p| p.present() && p.stage.grown() && s.w.on_duty_at(&s.d, p.id, l.id) && p.lot == l.id) as u32;
                if l.kind == "library" && std::env::var("SHOW").is_ok() {
                    let who: Vec<_> = s.w.people.iter().filter(|p| p.job.as_ref().is_some_and(|j| j.until != 0 && s.w.workplace(&s.d, j.career) == l.id)).map(|p| format!("{} {} lot {} until {}", p.first, s.w.doing(&s.d, p.id), p.lot, hhmm(p.job.as_ref().unwrap().until))).collect();
                    println!("{} day {} {who:?}", hhmm(s.w.tick), s.w.tick / 14_400);
                }
                if l.kind == "cafe" {
                    let g = s.w.people.iter().filter(|p| p.present() && p.lot == l.id && !s.w.on_duty(p.id)).count() as u32;
                    hours[h as usize] += g;
                    n += (h as u32 == 12) as u32;
                    if (12.0..13.5).contains(&h) { noon += g }
                    if (17.5..19.5).contains(&h) { evening += g }
                }
            }
            if m % 24 == 0 {
                let bad = s.w.audit(&s.d);
                assert!(bad.is_empty(), "{bad:?}");
            }
        }
    }
    let (noon, evening) = (noon as f32 / n as f32 / 1.5, evening as f32 / n as f32 / 2.0);
    println!("guests at noon {noon:.1}, in the evening {evening:.1}; by hour {:?}", hours.map(|x| (x as f32 / n as f32 * 10.0).round() / 10.0));
    for (k, o) in &open {
        let part = staffed[k] as f32 / *o as f32;
        println!("{k}: somebody at work {:.0} %", part * 100.0);
        assert!(part > 0.9, "{k}: only {part}");
    }
    assert!(noon >= 2.0 && evening >= 3.0, "noon {noon}, evening {evening}");
}

/// What a house earns and how far its people get in some days: left alone, or with a player who sees to the
/// daily task, to the skill for the next step and to a good mood in the morning.
fn career_after(seed: u64, name: &str, days: u32, played: bool) -> (i32, i32, f32) {
    let mut s = town(seed);
    s.w.listen = false;
    let a = who(&s, name);
    play(&mut s, a);
    let home = s.w.p(a).home;
    s.w.listen = std::env::var("SHOW").is_ok();
    let workers: Vec<u32> = s.w.homes.get(home).unwrap().members.iter().copied().filter(|m| s.w.p(*m).stage.grown() && s.w.p(*m).job.is_some()).collect();
    // Whoever retires keeps the rank they had.
    let mut ranks: std::collections::BTreeMap<u32, i32> = Default::default();
    let mut look = |s: &simcore::Sim| {
        for m in &workers {
            if let Some(j) = &s.w.p(*m).job {
                ranks.insert(*m, j.rank as i32);
            }
        }
        ranks.values().sum::<i32>()
    };
    let (funds, start) = (s.w.homes.get(home).unwrap().funds, look(&s));
    let mut good = 0.0;
    for h in 0..days * 24 {
        s.step(600);
        look(&s);
        for m in &workers {
            good += (s.w.people.get(*m).is_some_and(|p| s.d.moods[p.mood.i()].feel != "bad")) as u32 as f32;
        }
        if std::env::var("SHOW").is_ok() {
            for e in s.w.events.iter().filter(|e| e["k"] == "work_end" && e["t"].as_u64() > Some((s.w.tick - 600) as u64)) {
                let m = e["who"].as_u64().unwrap() as u32;
                if let (true, Some(j)) = (workers.contains(&m), s.w.p(m).job.clone()) {
                    let needs: Vec<_> = s.w.rank(&s.d, &j).needs.iter().map(|(k, l)| format!("{} {:.1}/{l}", s.d.skills[k.i()].id, s.w.p(m).skill(*k))).collect();
                    println!("   {} day {} {} rank {} performance {:.0} mood {} (wants {}) {needs:?} funds {}", played, h / 24, s.w.p(m).first, j.rank, j.performance, s.d.moods[s.w.p(m).mood.i()].id, s.d.moods[s.d.careers[j.career.i()].mood.i()].id, s.w.homes.get(home).unwrap().funds);
                }
            }
        }
        if !played {
            continue;
        }
        for m in workers.clone() {
            let p = s.w.p(m).clone();
            let Some(j) = p.job.clone().filter(|_| p.present() && !p.asleep && !p.dead) else { continue };
            let c = s.d.careers[j.career.i()].clone();
            let free = p.queue.is_empty() && p.mode() == Source::Auto && p.needs.iter().all(|n| *n > 25.0) && (7..23).contains(&(h % 24));
            if !free || j.until != 0 {
                continue;
            }
            // Into the right mood before the shift.
            let mood = s.d.moods[c.mood.i()].id.as_str();
            let lead = (j_hours(&s, &j) + 24.0 - s.w.hour()) % 24.0;
            if lead < 3.0 && p.mood != c.mood {
                let ways: &[&str] = match mood {
                    "focused" => &["make_list", "do_yoga"],
                    "inspired" => &["play_piano", "play_guitar", "admire_art", "think_a_while"],
                    "confident" => &["practise_speech", "admire_self"],
                    "lively" => &["dance", "go_jogging", "take_shower"],
                    "playful" => &["small_prank"],
                    _ => &["go_for_walk", "sit_outside"],
                };
                let offers = s.w.cache(p.lot).map(|x| x.offers.clone()).unwrap_or_default();
                let there = |id: &str| offers.iter().find(|(a, _)| s.d.act(*a).id == id).map(|(_, o)| *o);
                let way = ways.iter().find_map(|w| there(w).map(|o| json!({"cmd":"queue","person":m,"interaction":w,"object":o})));
                let way = way.unwrap_or_else(|| json!({"cmd":"queue","person":m,"interaction":ways[0]}));
                if s.command(&way.to_string()).is_ok() {
                    continue;
                }
            }
            // The daily task first, then the skill the next step asks for; both from the menus of things in the house.
            let lacking: Vec<_> = s.w.rank(&s.d, &j).needs.iter().filter(|(k, l)| p.skill(**k) < **l).map(|(k, _)| *k).collect();
            let todo = j.task < c.task.minutes;
            let lot = p.lot;
            let mut best = None;
            let offers = s.w.cache(lot).map(|x| x.offers.clone()).unwrap_or_default();
            for (act, obj) in offers {
                let it = s.d.act(act);
                if it.hidden || it.auto.is_none() {
                    continue;
                }
                let task = todo && (c.task.interactions.contains(&act) || c.task.activities.contains(&it.activity));
                let learns = lacking.iter().any(|k| it.auto.as_ref().is_some_and(|x| x.skill == *k));
                if (task || learns) && best.as_ref().is_none_or(|(t, _, _)| task && !t) {
                    best = Some((task, it.id.clone(), obj));
                }
            }
            if std::env::var("SHOW").is_ok() {
                println!("      {} {:02} todo {todo} {:.0}/{:.0}: {:?}", p.first, h % 24, j.task, c.task.minutes, best.as_ref().map(|b| (b.0, &b.1)));
            }
            if let Some((_, id, obj)) = best {
                let _ = s.command(&json!({"cmd":"queue","person":m,"interaction":id,"object":obj}).to_string());
            }
        }
    }
    let f = s.w.homes.get(home).map_or(0, |h| h.funds);
    (f - funds, look(&s) - start, good / (days * 24) as f32 / workers.len().max(1) as f32)
}

fn j_hours(s: &simcore::Sim, j: &Job) -> f32 {
    s.w.hours_of(&s.d, j).0[0]
}

/// Playing beats watching: a house that is looked after gets on faster than one that is left alone.
#[test]
fn playing_beats_watching() {
    let (mut alone, mut played) = ((0, 0), (0, 0));
    let days = std::env::var("DAYS").ok().and_then(|d| d.parse().ok()).unwrap_or(12);
    for (seed, name) in [(1, "Priya"), (3, "Maren"), (5, "Tobias")] {
        let a = career_after(seed, name, days, false);
        let b = career_after(seed, name, days, true);
        println!("seed {seed} {name}: alone {a:?} played {b:?}");
        alone = (alone.0 + a.0, alone.1 + a.1);
        played = (played.0 + b.0, played.1 + b.1);
    }
    println!("alone {alone:?} played {played:?}");
    assert!(played.1 >= alone.1 + 2 && played.0 > alone.0, "alone {alone:?} played {played:?}");
}

/// From strangers to a ring takes a player who tries hard one to three weeks, not an afternoon.
#[test]
fn love_takes_its_time() {
    let mut days = vec![];
    let all = std::env::var("ALL").is_ok();
    for (seed, a, b) in (5..if all { 17 } else { 13 }).map(|n| if n % 3 == 1 { (n, "Jonah", "Ines") } else { (n, "Caspian", "Yuki") }) {
        let mut s = town(seed);
        s.w.listen = false;
        let (a, b) = (who(&s, a), who(&s, b));
        for p in [a, b] {
            let old = s.w.p(p).partner;
            if old != 0 {
                s.w.part(&s.d.clone(), p, old, "test");
            }
            s.w.pm(p).likes = vec!["she".into(), "he".into(), "they".into()];
        }
        play(&mut s, a);
        s.w.rel_mut(a, b).friend = 5.0;
        s.w.rel_mut(a, b).romance = 0.0;
        let (mut couple, mut engaged, mut asked) = (0, 0, 0);
        let sweet = ["flirt", "compliment_looks", "gaze", "hold_hands", "kiss_cheek", "kiss", "slow_dance"];
        for k in 0..40 * 72u32 {
            let h = k / 3;
            s.step(200);
            for p in [a, b] {
                s.w.pm(p).dying = 0;
                s.w.pm(p).age = s.w.p(p).age.min(6.0);
            }
            let r = s.w.rel(a, b).unwrap().clone();
            if couple == 0 && matches!(r.bond, Bond::Dating | Bond::Engaged) {
                couple = s.w.tick / 14_400 + 1;
            }
            if matches!(r.bond, Bond::Engaged | Bond::Married) {
                engaged = s.w.tick / 14_400 + 1;
                break;
            }
            let hour = h % 24;
            if !(9..22).contains(&hour) || s.w.p(a).out || s.w.p(b).out {
                continue;
            }
            // An evening out now and then, a visit otherwise.
            if k % 72 == 51 && h / 24 % 3 == 1 {
                let cafe = lot(&s, "cafe");
                let _ = s.command(&json!({"cmd":"host_party","person":a,"kind":"date","guests":[b],"hours_from_now":1,"lot":cafe}).to_string());
            }
            if s.w.p(a).lot != s.w.p(b).lot {
                // Go where they are when that is a public place, else ask them round.
                let there = s.w.p(b).lot;
                let public = s.w.lots.get(there).is_some_and(|l| l.kind != "home") && !s.w.on_duty(b);
                if k % 3 == 0 && s.w.p(a).queue.is_empty() && s.w.p(b).guest.is_none() && s.w.p(a).walk.is_none() {
                    let c = if public { json!({"cmd":"travel","people":[a],"lot":there}) } else { json!({"cmd":"invite","person":a,"guest":b}) };
                    let _ = s.command(&c.to_string());
                }
                continue;
            }
            let line = if r.romance > 62.0 && r.bond == Bond::Dating { "propose" } else if r.romance > 44.0 && r.bond != Bond::Dating { "ask_steady" } else if k % 3 != 0 && r.friend > 12.0 { sweet[k as usize % sweet.len()] } else { ["ask_day", "tell_story", "compliment", "small_talk"][k as usize % 4] };
            let ok = s.command(&json!({"cmd":"social","person":a,"target":b,"social":line}).to_string()).is_ok();
            asked += ok as u32;
            if k % 72 == 60 && std::env::var("SHOW").is_ok() {
                println!("  day {} friend {:.0} romance {:.0} asked {asked}", h / 24, r.friend, r.romance);
            }
        }
        println!("seed {seed}: couple on day {couple}, engaged on day {engaged}, {:?}", s.w.rel(a, b).map(|r| (r.friend, r.romance)));
        days.push(engaged);
    }
    // 0 = not within forty days; that may happen to one in eight. Half of them are engaged by day 24.
    assert!(days.iter().all(|d| *d == 0 || *d >= 6), "{days:?}");
    assert!(days.iter().filter(|d| **d == 0).count() <= days.len() / 8, "{days:?}");
    assert!(days.iter().filter(|d| (6..=24).contains(*d)).count() * 2 >= days.len(), "{days:?}");
}

/// D8 and D9: diaries are written by a person, not by a log, and lines do not come back while they are still in
/// the other one's ears.
#[test]
fn people_find_new_words() {
    use std::collections::HashMap;
    let mut s = town(41);
    let mut heard: HashMap<(u64, u64), Vec<String>> = HashMap::new();
    let (mut lines, mut again) = (0, 0);
    let mut all: HashMap<String, u32> = HashMap::new();
    for _ in 0..7 * 48 {
        s.step(300);
        for e in std::mem::take(&mut s.w.events) {
            if e["k"] != "say" || e["to"].as_u64().unwrap_or(0) == 0 {
                continue;
            }
            let (a, b, text) = (e["who"].as_u64().unwrap(), e["to"].as_u64().unwrap(), e["text"].as_str().unwrap().to_string());
            assert!(!text.contains(['{', '}']) && !text.contains("somebody and"), "{text}");
            let l = heard.entry((a.min(b), a.max(b))).or_default();
            lines += 1;
            again += l.iter().rev().take(12).any(|x| *x == text) as u32;
            *all.entry(text.clone()).or_default() += 1;
            l.push(text);
        }
    }
    let most = all.iter().max_by_key(|x| x.1).unwrap();
    println!("{lines} lines, {} different, {again} said again within twelve, most often {most:?}", all.len());
    assert!((again as f32) < lines as f32 * 0.03, "{again} of {lines}");
    assert!((*most.1 as f32) < lines as f32 * 0.015, "{most:?} of {lines}");
    let mut entries: HashMap<String, u32> = HashMap::new();
    for p in s.w.people.iter().filter(|p| p.regular.is_none()) {
        for e in p.diary.iter().filter(|e| e.t > 0) {
            assert!(!e.text.contains(['{', '}']) && !(0..11).any(|n| e.text.contains(&format!("level {n}"))) && !e.text.starts_with("About "), "{}", e.text);
            assert!(e.text.starts_with(|c: char| !c.is_lowercase()), "{}", e.text);
            *entries.entry(e.text.clone()).or_default() += 1;
        }
    }
    let n: u32 = entries.values().sum();
    println!("{n} diary entries, {} different", entries.len());
    assert!(entries.len() as f32 > n as f32 * 0.85 && n > 60, "{} of {n}", entries.len());
}

/// Found by the fuzzer: people who came to a household without a house walked about until the next load; who died in the
/// street of a town without a park had a grave nowhere; a refused name had already used up a number.
#[test]
fn nobody_is_nowhere() {
    let mut s = town(3);
    let a = who(&s, "Caspian");
    let r = s.command(&json!({"cmd":"create_household","name":"Fox","people":[{"first":"Ada","last":"Fox","stage":"adult"}]}).to_string()).unwrap();
    let fox = r["home"].as_u64().unwrap() as u32;
    cmd(&mut s, json!({"cmd":"move_out","home":fox,"homeless":true}));
    let before = s.hash();
    let b = who(&s, "Dele");
    assert!(s.command(&json!({"cmd":"split_household","people":[b],"name":"a\u{0}b"}).to_string()).is_err());
    assert_eq!(before, s.hash(), "a refusal leaves no trace");
    cmd(&mut s, json!({"cmd":"move_person","person":a,"home":fox}));
    assert!(s.w.p(a).out && s.w.lodging(a), "taken in at once");
    let d = s.d.clone();
    let two = simcore::Sim::resume(d, &s.save()).unwrap();
    assert_eq!(two.hash(), s.hash());
}

/// An order ends what somebody chose to do alone, also on the way to a friend or at their door.
#[test]
fn an_order_ends_a_visit_of_their_own_idea() {
    let mut worst = 0.0f32;
    for seed in [3, 5, 8, 11] {
        let mut s = town(seed);
        let maren = who(&s, "Maren");
        play(&mut s, maren);
        let (visit, order) = (s.d.act_named("visit").unwrap(), s.d.act_named("order").unwrap());
        let tag = s.d.tag("service_counter");
        let cafe = s.w.lots.iter().find(|l| l.name.contains("Copper Kettle")).unwrap().id;
        let counter = s.w.objects.iter().find(|o| o.lot == cafe && s.d.obj(o.def).has(tag)).unwrap().id;
        for later in [2, 12, 25, 45] {
            to_hour(&mut s, 11.0);
            for k in ["food", "rest", "bathroom", "fun"] {
                cmd(&mut s, json!({"cmd":"debug","what":"need","person":maren,"key":k,"value":70}));
            }
            let d = s.d.clone();
            s.w.order_now(&d, maren, visit, Target::None, Source::Auto);
            s.step(10 * later);
            let before = s.w.p(maren).acting();
            let r = s.command(&json!({"cmd":"queue","person":maren,"interaction":"order","object":counter,"choice":"coffee"}).to_string());
            if let Err(e) = r { println!("seed {seed} +{later}: refused {e}"); continue; }
            let t = s.w.tick;
            while s.w.tick < t + 1_500 && s.w.p(maren).acting() != Some(order) { s.step(5); }
            let wait = (s.w.tick - t) as f32 / 10.0;
            println!("seed {seed} +{later} {}: {:?} waited {wait} minutes", hhmm(t), before.map(|b| &s.d.act(b).id));
            let p = s.w.p(maren);
            // Somebody else may be at the counter; then she waits there, not at the friend's.
            assert!(s.w.p(maren).acting() != Some(visit), "still visiting");
            worst = worst.max(if p.lot == cafe { 0.0 } else { wait });
        }
    }
    assert!(worst < 15.0, "{worst} minutes");
}

/// A gravestone once stood right behind a garden door, and the house behind it starved.
#[test]
fn graves_shut_nobody_in() {
    let mut stones = 0;
    for seed in [9124, 9001, 9002, 9003, 9004, 9005] {
        let mut s = crate::soak::family(&house(), seed);
        let lot = s.w.lots.iter().next().unwrap().id;
        let l: Vec<u32> = s.w.people.iter().map(|p| p.id).collect();
        let before = s.w.faults(&s.d.clone(), lot);
        for p in l {
            // Several times over: a garden that fills up is the hard case.
            for _ in 0..4 {
                s.w.bury(&s.d.clone(), p, lot);
            }
            let news: Vec<_> =
                s.w.faults(&s.d.clone(), lot)
                    .into_iter()
                    .filter(|f| !before.contains(f))
                    .collect();
            assert!(news.is_empty(), "seed {seed}: {news:?}");
        }
        let l = s.w.lot(lot).unwrap();
        for w in l.walls.iter().filter(|w| {
            w.open
                .as_ref()
                .is_some_and(|o| s.d.obj(o.def).has(s.d.tag("door")))
        }) {
            let at = l.origin() + w.mid();
            assert!(
                s.w.objects
                    .iter()
                    .filter(|o| !o.label.is_empty())
                    .all(|o| o.pos().dist(at) > 1.9),
                "seed {seed}: a stone at a door"
            );
        }
        stones += s.w.objects.iter().filter(|o| !o.label.is_empty()).count();
    }
    assert!(stones > 20, "only {stones} stones");
}

fn house() -> std::sync::Arc<Defs> {
    let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    std::sync::Arc::new(Defs::from_bundle(crate::bundle(&data, "first_house").unwrap()).unwrap())
}
