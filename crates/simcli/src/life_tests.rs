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

