//! Level 5: ambitions, works, gardens, ghosts, feelings and what else makes a long life.
use crate::town_tests::*;
use serde_json::json;
use simcore::works::Fate;
use simcore::clock::TICKS_PER_DAY;

#[test]
fn an_ambition_and_what_it_gives() {
    let mut s = town(21);
    let pid = who(&s, "Maren");
    play(&mut s, pid);
    assert!(s.w.people.iter().filter(|p| !p.dead && !p.stage.small() && p.regular.is_none()).all(|p| !p.lives.is_empty()), "everybody wants something");
    cmd(&mut s, json!({"cmd":"set_ambition","person":pid,"ambition":"kitchen_legend"}));
    let q = ask(&mut s, json!({"q":"ambitions","person":pid}));
    assert_eq!(q["current"], "kitchen_legend");
    // What counts is counted; what stands is looked at.
    let d = s.d.clone();
    let cook = d.act_named("cook_meal").unwrap();
    let sparks = s.w.p(pid).sparks;
    cmd(&mut s, json!({"cmd":"debug","what":"skill","person":pid,"key":"cooking","value":10}));
    for _ in 0..25 {
        s.w.want_done(&d, pid, cook, d.act(cook).activity);
    }
    assert_eq!(s.w.p(pid).lives.last().unwrap().tier, 1);
    assert!(s.w.p(pid).sparks >= sparks + 60);
    for _ in 0..20 {
        s.w.want_done(&d, pid, cook, d.act(cook).activity);
    }
    s.w.want_party(&d, pid, "dinner_party", 2);
    s.w.want_party(&d, pid, "dinner_party", 1);
    assert_eq!(s.w.p(pid).lives.last().unwrap().tier, 2, "a poor party is not enough for the last step");
    s.w.want_party(&d, pid, "dinner_party", 3);
    let q = ask(&mut s, json!({"q":"ambitions","person":pid}));
    assert_eq!(q["perks"][0]["id"], "never_burns");
    assert!(s.command(&json!({"cmd":"set_ambition","person":pid,"ambition":"kitchen_legend"}).to_string()).is_err());
    let news = ask(&mut s, json!({"q":"news"}));
    assert!(news.as_array().unwrap().iter().any(|n| n["kind"] == "ambition"));
    // Changing one's mind keeps what was done.
    cmd(&mut s, json!({"cmd":"set_ambition","person":pid,"ambition":"town_clown"}));
    let saved = s.save();
    assert_eq!(simcore::Sim::resume(d, &saved).unwrap().w.p(pid).lives.len(), s.w.p(pid).lives.len());
}

#[test]
fn sparks_buy_things() {
    let mut s = town(22);
    let pid = who(&s, "Maren");
    play(&mut s, pid);
    let buy = |s: &mut simcore::Sim, perk: &str| s.command(&json!({"cmd":"buy_perk","person":pid,"perk":perk}).to_string());
    s.w.pm(pid).sparks = 0;
    assert!(buy(&mut s, "camel").unwrap_err().contains("sparks"));
    s.w.pm(pid).sparks = 3_000;
    assert!(buy(&mut s, "never_burns").is_err(), "gifts cannot be bought");
    let before = s.w.p(pid).rate[0][2];
    buy(&mut s, "camel").unwrap();
    assert!(s.w.p(pid).rate[0][2] < before * 0.6);
    assert!(buy(&mut s, "camel").is_err());
    s.w.pm(pid).needs = [10.0; 6];
    buy(&mut s, "pick_me_up").unwrap();
    assert!(s.w.p(pid).needs.iter().all(|n| *n > 99.0));
    let (n, old) = (s.w.p(pid).traits.len(), s.w.p(pid).traits[0]);
    let a = cmd(&mut s, json!({"cmd":"buy_perk","person":pid,"perk":"new_leaf"}));
    assert_ne!(a["gave_up"], a["trait"]);
    assert!(s.w.p(pid).traits.len() == n && !s.w.p(pid).has(old));
    assert_eq!(s.w.p(pid).sparks, 3_000 - 250 - 150 - 300);
}

#[test]
fn works_are_sold_published_and_hung() {
    let mut s = town(23);
    let pid = who(&s, "Maren");
    play(&mut s, pid);
    let d = s.d.clone();
    let home = s.w.p(pid).home;
    s.w.finish_work(&d, pid, "painting", "The Quiet Kettle".into(), 70.0);
    s.w.finish_work(&d, pid, "painting", "Knees".into(), 40.0);
    s.w.finish_work(&d, pid, "novel", "The Long Queue".into(), 70.0);
    let l = ask(&mut s, json!({"q":"works","person":pid}));
    let id = |n: usize| l[n]["id"].as_u64().unwrap() as u32;
    let (novel, knees, kettle) = (id(0), id(1), id(2));
    assert_eq!(l[0]["fate"], "kept", "the player decides");
    // On the wall, with a name under it, and the room is better for it.
    let o = cmd(&mut s, json!({"cmd":"hang_work","work":kettle}))["object"].as_u64().unwrap() as u32;
    let q = ask(&mut s, json!({"q":"object","id":o}));
    assert!(q["label"].as_str().unwrap().contains("The Quiet Kettle") && q["work"]["quality"] == 70.0);
    assert!(s.w.audit(&d).is_empty(), "{:?}", s.w.audit(&d));
    assert!(s.command(&json!({"cmd":"hang_work","work":novel}).to_string()).is_err());
    // A quick sale.
    let funds = s.w.homes.get(home).unwrap().funds;
    let pay = cmd(&mut s, json!({"cmd":"sell_work","work":knees}))["pay"].as_i64().unwrap() as i32;
    assert!(pay > 0 && s.w.homes.get(home).unwrap().funds >= funds + pay);
    assert!(s.command(&json!({"cmd":"sell_work","work":knees}).to_string()).is_err());
    // Royalties for two weeks, more in all than a sale.
    let quick = s.w.work_price(s.w.works.get(novel).unwrap());
    cmd(&mut s, json!({"cmd":"publish_work","work":novel}));
    for _ in 0..15 {
        s.w.day_works(&d);
    }
    let w = s.w.works.get(novel).unwrap();
    assert!(w.days == 0 && w.earned > quick, "{} against {quick}", w.earned);
    assert!(ask(&mut s, json!({"q":"news"})).as_array().unwrap().iter().any(|n| n["kind"] == "review"));
    // Taken down and sold.
    cmd(&mut s, json!({"cmd":"sell_work","work":kettle}));
    assert!(s.w.objects.get(o).is_none() && s.w.works.get(kettle).unwrap().fate == Fate::Sold);
}


#[test]
fn gardens_ponds_and_pockets() {
    let mut s = town(24);
    let pid = who(&s, "Maren");
    play(&mut s, pid);
    let d = s.d.clone();
    let bed = s.w.objects.iter().find(|o| d.obj(o.def).id == "garden_bed").unwrap().id;
    to_hour(&mut s, 9.0);
    s.w.pm(pid).needs = [90.0; 6];
    let menu = ask(&mut s, json!({"q":"menu","person":pid,"object":bed}));
    if s.w.objects.get(bed).unwrap().get("planted") == 0.0 {
        let l = menu["actions"].as_array().unwrap().iter().find(|a| a["id"] == "plant_seeds").unwrap()["choices"].clone();
        assert!(l.as_array().unwrap().iter().any(|c| c["id"] == "lettuce" && c["enabled"] == true));
        assert!(l.as_array().unwrap().iter().any(|c| c["id"] == "blue_roses" && c["enabled"] == false));
    }
    for (k, v) in [("planted", 0.0), ("ripe", 0.0), ("weeds", 0.0)] {
        s.w.set_state(bed, k, v);
    }
    cmd(&mut s, json!({"cmd":"queue","person":pid,"interaction":"plant_seeds","object":bed,"choice":"lettuce","now":true}));
    until(&mut s, 120, |e| e["k"] == "end" && e["who"] == pid && e["act"] == "plant_seeds");
    let q = ask(&mut s, json!({"q":"object","id":bed}));
    assert_eq!(q["plant"]["id"], "lettuce", "{q}");
    // It grows by itself when wet; then it is eaten, not only sold.
    s.w.set_state(bed, "water", 90.0);
    for _ in 0..40 {
        s.w.hour_objects(&d);
    }
    assert!(s.w.objects.get(bed).unwrap().get("ripe") > 0.0);
    let home = s.w.p(pid).home;
    s.w.homes.get_mut(home).unwrap().pantry = 0;
    s.w.pm(pid).finds.clear();
    s.w.harvest(&d, pid, bed);
    assert!(s.w.homes.get(home).unwrap().pantry > 0);
    // Rare things need patience, and make the paper.
    s.w.pm(pid).skills[d.skill("fishing").i()] = 5_000.0;
    cmd(&mut s, json!({"cmd":"queue","person":pid,"interaction":"search_ground","now":true}));
    s.step(300);
    for _ in 0..3_000 {
        s.w.pm(pid).action = Some(Default::default());
        s.w.fish(&d, pid);
        s.w.search(&d, pid);
    }
    s.w.pm(pid).action = None;
    let l = ask(&mut s, json!({"q":"collection","person":pid}));
    let has = |id: &str| l.as_array().unwrap().iter().any(|x| x["id"] == id && x["n"].as_u64() > Some(0));
    assert!(has("lettuce") && has("old_mayor") && has("meteorite") && !has("pumpkin"), "{l}");
    assert!(ask(&mut s, json!({"q":"news"})).as_array().unwrap().iter().any(|n| n["text"].as_str().unwrap().contains("The Old Mayor")));
}

#[test]
fn somebody_looks_in_at_night() {
    let mut s = town(25);
    let (maren, dele) = (who(&s, "Maren"), who(&s, "Dele"));
    play(&mut s, maren);
    let d = s.d.clone();
    s.w.rel_mut(maren, dele).friend = 80.0;
    let home = s.w.home_lot(maren);
    assert!(s.command(&json!({"cmd":"debug","what":"ghost","person":dele}).to_string()).is_err(), "the living do not haunt");
    s.w.die(&d, dele, "old age");
    to_hour(&mut s, 23.5);
    // Maren is up late.
    for _ in 0..20 {
        cmd(&mut s, json!({"cmd":"debug","what":"ghost","person":dele}));
        if s.w.ghosts[0].lot == home {
            break;
        }
        s.w.ghosts.clear();
    }
    s.w.pm(maren).needs = [90.0; 6];
    if s.w.p(maren).asleep || s.w.p(maren).lot != home {
        s.w.end_action(&d, maren, false);
        s.w.pm(maren).asleep = false;
    }
    let shot: serde_json::Value = serde_json::from_str(&s.snapshot()).unwrap();
    assert_eq!(shot["ghosts"][0]["id"], dele);
    cmd(&mut s, json!({"cmd":"cancel_all","person":maren}));
    cmd(&mut s, json!({"cmd":"queue","person":maren,"interaction":"greet_ghost","now":true}));
    let said = until(&mut s, 90, |e| e["k"] == "ghost_says");
    assert!(said.is_some(), "{} / {:?}", s.w.doing(&d, maren), s.w.ghosts);
    assert!(s.w.p(maren).has_buff(d.buff("talked_to_ghost")));
    let copy = simcore::Sim::resume(d.clone(), &s.save()).unwrap();
    assert_eq!(copy.w.ghosts.len(), s.w.ghosts.len());
    // Gone by daylight, and not at all when switched off.
    s.step(14_400 / 3);
    assert!(s.w.ghosts.is_empty());
    cmd(&mut s, json!({"cmd":"settings","ghosts":false}));
    to_hour(&mut s, 22.0);
    s.step(3_000);
    assert!(s.w.ghosts.is_empty());
}

/// Whether somebody reads the events must not change the story.
#[test]
fn listening_changes_nothing() {
    let (mut a, mut b) = (town(503), town(503));
    b.w.listen = false;
    for h in 0..72 {
        a.step(600);
        b.step(600);
        a.w.events.clear();
        assert_eq!(a.hash(), b.hash(), "after {h} hours");
    }
}

#[test]
fn feelings_have_causes_and_consequences() {
    let mut s = town(26);
    let d = s.d.clone();
    let (maren, dele) = (who(&s, "Maren"), who(&s, "Dele"));
    play(&mut s, maren);
    for f in &d.feelings {
        assert!(f.seek != 0.0 || f.accept != 0.0 || !f.tones.is_empty() || !f.moodlet.is_none(), "{} is only a word", f.id);
    }
    // Good news is shared by those who love them.
    s.w.rel_mut(maren, dele).friend = 60.0;
    s.w.pm(maren).partner = dele;
    s.w.pm(dele).partner = maren;
    s.w.proud_kin(&d, maren, "Head of Soup");
    let q = ask(&mut s, json!({"q":"person","id":dele}));
    let f = q["ties"].as_array().unwrap().iter().find(|t| t["id"] == maren).unwrap()["feelings"].clone();
    let f = f.as_array().unwrap().iter().find(|f| f["id"] == "proud").cloned().expect("proud");
    assert!(f["mine"] == true && f["why"].as_str().unwrap().contains("head of soup") && f["left"].as_f64().unwrap() > 4.0, "{f}");
    // One feeling can end another, for the one who has it only.
    s.w.feel(&d, maren, dele, d.feeling("crush"), "");
    s.w.feel(&d, dele, maren, d.feeling("crush"), "");
    s.w.feel(&d, maren, dele, d.feeling("awkward_about"), "");
    let r = s.w.rel(maren, dele).unwrap();
    assert!(!r.feelings.iter().any(|f| f.of == maren && f.def == d.feeling("crush")));
    assert!(r.feelings.iter().any(|f| f.of == dele && f.def == d.feeling("crush")));
    // Friends who do not meet begin to miss each other.
    let far = s.w.people.iter().find(|p| p.home != s.w.p(maren).home && p.stage.grown()).unwrap().id;
    let mut missed = false;
    for _ in 0..30 {
        let t = s.w.tick;
        let r = s.w.rel_mut(maren, far);
        (r.friend, r.last) = (70.0, t.saturating_sub(4 * 14_400));
        s.w.tick = t.max(5 * 14_400);
        s.w.day_bonds(&d);
        missed |= s.w.rel(maren, far).unwrap().feelings.iter().any(|f| f.def == d.feeling("misses"));
    }
    assert!(missed);
}

#[test]
fn clever_hands_improve_things_and_clumsy_ones_get_zapped() {
    let mut s = town(27);
    let d = s.d.clone();
    let pid = who(&s, "Maren");
    play(&mut s, pid);
    let home = s.w.home_lot(pid);
    let fridge = s.w.objects.iter().find(|o| o.lot == home && d.obj(o.def).has(d.tag("appliance"))).unwrap().id;
    let choices = |s: &simcore::Sim| s.w.upgrade_choices(&d, pid, fridge).into_iter().filter(|x| x.1.is_none()).count();
    s.w.pm(pid).skills.iter_mut().for_each(|x| *x = 0.0);
    assert_eq!(choices(&s), 0, "not without knowing how");
    cmd(&mut s, json!({"cmd":"debug","what":"skill","person":pid,"key":"repair","value":6}));
    assert!(choices(&s) >= 3);
    s.w.pm(pid).needs = [95.0; 6];
    if s.w.p(pid).lot != home {
        cmd(&mut s, json!({"cmd":"queue","person":pid,"interaction":"go_home","now":true}));
        s.step(1_800);
        s.w.pm(pid).needs = [95.0; 6];
    }
    cmd(&mut s, json!({"cmd":"queue","person":pid,"interaction":"improve_it","object":fridge,"choice":"sturdy","now":true}));
    let done = until(&mut s, 180, |e| e["k"] == "upgrade" && e["who"] == pid);
    assert_eq!(done.expect("no upgrade").1["id"], "sturdy");
    let q = ask(&mut s, json!({"q":"object","id":fridge}));
    assert!(q["upgrades"].to_string().contains("turdier"), "{q}");
    // Sturdier: the same use wears it half as much.
    s.w.objects.get_mut(fridge).unwrap().wear = 0.0;
    s.w.objects.get_mut(fridge).unwrap().broken = false;
    s.w.wear_out(&d, pid, fridge, 1.0);
    assert!((s.w.objects.get(fridge).unwrap().wear - 0.5).abs() < 1e-3);
    // Without skill the socket answers, sooner or later.
    s.w.pm(pid).skills.iter_mut().for_each(|x| *x = 0.0);
    let mut hits = 0;
    for _ in 0..100 {
        s.w.zap(&d, pid, fridge);
        if s.w.p(pid).has_buff(d.buff("zapped")) {
            hits += 1;
            s.w.unbuff(&d, pid, d.buff("zapped"));
        }
    }
    assert!((4..45).contains(&hits), "{hits} shocks in 100 bad repairs");
}

#[test]
fn fears_come_from_bad_days_and_leave_by_practice() {
    let mut s = town(28);
    let d = s.d.clone();
    let pid = who(&s, "Maren");
    play(&mut s, pid);
    s.w.pm(pid).fears.clear();
    for _ in 0..200 {
        s.w.maybe_fear(&d, pid, d.buff("fire_fright"));
    }
    let k = |s: &simcore::Sim, id: &str| s.w.p(pid).fears.iter().any(|f| d.fears[f.def.i()].id == id);
    assert!(k(&s, "flames"));
    assert_eq!(s.w.p(pid).fears.len(), 1, "one of each kind");
    let cook = d.act_named("cook_meal").unwrap();
    assert!(s.w.dread(&d, pid, cook) < 0.5);
    let q = ask(&mut s, json!({"q":"person","id":pid}));
    assert_eq!((q["fears"][0]["id"].clone(), q["fears"][0]["need"].clone()), (json!("flames"), json!(4)));
    let sparks = s.w.p(pid).sparks;
    s.w.face_fear(&d, pid, cook);
    assert!(s.w.p(pid).has_buff(d.buff("scared_heart")));
    for i in 0..4 {
        assert!(k(&s, "flames"), "gone after {i}");
        s.w.want_done(&d, pid, cook, d.act(cook).activity);
    }
    assert!(!k(&s, "flames") && s.w.p(pid).sparks >= sparks + 80);
    assert!(s.w.p(pid).has_buff(d.buff("fear_beaten")));
    assert_eq!(s.w.dread(&d, pid, cook), 1.0);
    // Never more than two; and they are kept in a save.
    for f in ["plugs", "the_dark"] {
        cmd(&mut s, json!({"cmd":"debug","what":"fear","person":pid,"key":f}));
    }
    for _ in 0..200 {
        s.w.maybe_fear(&d, pid, d.buff("heartbreak"));
    }
    assert_eq!(s.w.p(pid).fears.len(), 2);
    let saved = s.save();
    assert_eq!(simcore::Sim::resume(d, &saved).unwrap().w.p(pid).fears.len(), 2);
}

#[test]
fn places_have_a_character() {
    let mut s = town(29);
    let d = s.d.clone();
    let pid = who(&s, "Maren");
    play(&mut s, pid);
    let home = s.w.home_lot(pid);
    assert!(s.w.lots.iter().filter(|l| !l.traits.is_empty()).count() >= 8, "the town has some from the start");
    assert!(s.command(&json!({"cmd":"set_lot_traits","lot":home,"traits":["good_light","grim","blessed","old_kitchen"]}).to_string()).is_err());
    assert!(s.command(&json!({"cmd":"set_lot_traits","lot":home,"traits":["haunted_by_accountants"]}).to_string()).is_err());
    cmd(&mut s, json!({"cmd":"set_lot_traits","lot":home,"traits":["quiet_street","bad_wiring"]}));
    assert_eq!(ask(&mut s, json!({"q":"lot_traits"})).as_array().unwrap().len(), d.lot_traits.len());
    // The mood is there while they are.
    let quiet = d.buff("quiet_here");
    let away = s.w.lots.iter().find(|l| l.id != home && l.traits.is_empty()).unwrap().id;
    s.w.pm(pid).asleep = false;
    s.w.pm(pid).lot = home;
    s.w.place_mood(&d, pid);
    assert!(s.w.p(pid).has_buff(quiet));
    s.w.pm(pid).lot = away;
    s.w.place_mood(&d, pid);
    assert!(!s.w.p(pid).has_buff(quiet));
    let saved = s.save();
    assert_eq!(simcore::Sim::resume(d, &saved).unwrap().w.lots.get(home).unwrap().traits.len(), 2);
}

/// Somebody who moves house while at work once stayed "at work" for the rest of their life.
#[test]
fn who_moves_while_out_still_comes_home() {
    let mut s = town(30);
    let pid = who(&s, "Maren");
    let home = s.w.home_lot(pid);
    // Alone in the house, out, and nothing that would bring them back.
    let others: Vec<u32> = s.w.homes.get(s.w.p(pid).home).unwrap().members.iter().copied().filter(|m| *m != pid).collect();
    let hid = s.w.p(pid).home;
    s.w.homes.get_mut(hid).unwrap().members.retain(|m| !others.contains(m));
    let elsewhere = s.w.homes.iter().find(|h| h.id != hid && h.lot != 0).unwrap().id;
    for o in others {
        s.w.pm(o).home = elsewhere;
        s.w.homes.get_mut(elsewhere).unwrap().members.push(o);
    }
    let p = s.w.pm(pid);
    (p.out, p.action) = (true, None);
    if let Some(j) = p.job.as_mut() {
        j.until = 0;
    }
    s.step(200);
    assert!(!s.w.p(pid).out && s.w.p(pid).lot == home, "{}", s.w.doing(&s.d, pid));
}

/// Leftovers were nobody's while being eaten: others sat down to the same plate, or put it into the fridge empty.
#[test]
fn nobody_dines_on_an_empty_plate() {
    let mut s = town(100);
    let d = s.d.clone();
    let food = d.tag("food");
    let mut meals = 0;
    while s.w.tick < 20 * TICKS_PER_DAY {
        s.step(10);
        s.w.events.clear();
        for i in s.w.items.iter().filter(|i| matches!(i.loc, simcore::place::ItemLoc::In(_))) {
            let fridge = matches!(i.loc, simcore::place::ItemLoc::In(o) if d.obj(s.w.objects.get(o).unwrap().def).has(d.tag("fridge")));
            assert!(!fridge || d.item(i.def).tags.contains(&food), "{} in the fridge", d.item(i.def).id);
        }
        let mut plates = std::collections::BTreeMap::new();
        for p in s.w.people.iter() {
            let Some(a) = p.action.as_ref().filter(|a| a.looping && a.item != 0 && d.act(a.order.act).activity == d.activity("eat")) else { continue };
            meals += 1;
            if let Some(q) = plates.insert(a.item, p.first.clone()) {
                panic!("{q} and {} eat from one plate on day {}", p.first, s.w.tick / TICKS_PER_DAY + 1);
            }
        }
    }
    assert!(meals > 1_000);
}

/// A baby whose carrier died or moved away on the street once lay there for a day and a half.
#[test]
fn a_baby_in_the_street_is_fetched() {
    let mut s = town(31);
    let pid = who(&s, "Maren");
    let home = s.w.p(pid).home;
    let lot = s.w.home_lot(pid);
    let baby = s.w.people.iter().find(|p| p.home == home && p.id != pid).unwrap().id;
    let p = s.w.pm(baby);
    (p.stage, p.lot, p.carrier, p.action, p.walk, p.job) = (simcore::defs::Stage::Baby, 0, 0, None, None, None);
    p.queue.clear();
    s.step(300);
    let p = s.w.p(baby);
    assert!(p.lot != 0 || p.carrier != 0 || p.out, "still in the street, {} {}", p.lot, lot);
}

/// Clubs fill up by themselves, meet on their day, and take in whoever is told to join.
#[test]
fn clubs_meet() {
    let mut s = town(4);
    let a = s.w.people.iter().find(|p| p.home != 0 && p.stage == simcore::defs::Stage::YoungAdult).unwrap().id;
    play(&mut s, a);
    cmd(&mut s, json!({"cmd":"join_club","person":a,"club":"slow_readers"}));
    assert!(s.command(&json!({"cmd":"join_club","person":a,"club":"slow_readers"}).to_string()).unwrap_err().contains("already"));
    assert!(s.command(&json!({"cmd":"host_party","person":a,"kind":"slow_readers"}).to_string()).unwrap_err().contains("own day"));
    let (mut came, mut evenings) = (0, 0);
    for _ in 0..21 * 48 {
        s.step(300);
        for e in std::mem::take(&mut s.w.events) {
            if e["k"] == "party" && e["state"] == "ends" && s.d.clubs.iter().any(|c| e["kind"] == c.id) {
                let p = s.w.parties.get(e["id"].as_u64().unwrap() as u32).unwrap();
                println!("{} day {}: {} of {} came, tier {}, {:?}", p.kind, s.w.tick / 14_400, p.came.len(), p.guests.len(), e["tier"], p.got);
                evenings += 1;
                came += (p.kind == "slow_readers" && p.came.contains(&a) || p.host == a) as u32;
            }
        }
    }
    assert!(evenings >= 6 && came >= 1, "{evenings} evenings, ours at {came}");
    let q = ask(&mut s, json!({"q":"clubs","person":a}));
    let c = q.as_array().unwrap().iter().find(|c| c["id"] == "slow_readers").unwrap().clone();
    assert!(c["mine"] == true && c["next"].as_u64().unwrap() + 1200 > s.w.tick as u64, "{c}");
    cmd(&mut s, json!({"cmd":"leave_club","person":a,"club":"slow_readers"}));
}

/// A fox leaves the bin's contents outside, somebody clears it up, and it is in the diary.
#[test]
fn the_fox_comes() {
    let mut s = town(4);
    s.w.listen = true;
    let (mut nights, mut litter, mut cleared) = (0, vec![], 0);
    for _ in 0..21 * 240 {
        s.step(60);
        for e in std::mem::take(&mut s.w.events) {
            if e["k"] == "notice" && e["text"].as_str().is_some_and(|t| t.starts_with("A fox")) {
                nights += 1;
                let lot = s.w.homes.get(e["home"].as_u64().unwrap() as u32).unwrap().lot;
                let rot = s.d.item_key("food_rotten");
                for i in s.w.items.iter().filter(|i| i.lot == lot && i.def == rot && s.w.tick - i.made < 100) {
                    litter.push(i.id);
                }
            }
        }
        cleared += litter.len();
        litter.retain(|i| s.w.items.get(*i).is_some());
        cleared -= litter.len();
    }
    println!("{nights} nights, {cleared} cleared, {} still there", litter.len());
    assert!(nights >= 1 && cleared * 2 >= cleared + litter.len(), "{nights} nights, {cleared} cleared, {} left", litter.len());
}
