//! One test per finding of the independent reviews (docs/reviews).
use crate::town_tests::*;
use serde_json::json;
use simcore::defs::*;
use simcore::person::*;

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
            assert_eq!(p["post"], "lie");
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
    assert!(s.w.p(maren).present() && s.w.p(maren).lot != 0);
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
