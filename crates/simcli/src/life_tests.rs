//! Level 5: ambitions, works, gardens, ghosts, feelings and what else makes a long life.
use crate::town_tests::*;
use serde_json::json;
use simcore::works::Fate;

#[test]
fn an_ambition_and_what_it_gives() {
    let mut s = town(21);
    let pid = who(&s, "Maren");
    play(&mut s, pid);
    assert!(s.w.people.iter().filter(|p| !p.dead && !p.stage.small()).all(|p| !p.lives.is_empty()), "everybody wants something");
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
