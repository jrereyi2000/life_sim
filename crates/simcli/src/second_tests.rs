//! One test per finding of the second review of the rules (docs/reviews/second_rules.md).
use crate::town_tests::*;
use serde_json::json;
use simcore::defs::*;
use simcore::math::v2;
use std::collections::BTreeMap;

/// N1: caring and tidying that did not help is not done again and again.
#[test]
fn nobody_does_the_same_in_vain_all_night() {
    let mut worst: BTreeMap<(String, u32, u64), u32> = BTreeMap::new();
    for seed in [1, 3] {
        let mut s = town(seed);
        // Wide awake at night, that is what started it.
        for id in s.w.people.iter().filter(|p| p.stage == Stage::Baby).map(|p| p.id).collect::<Vec<_>>() {
            s.w.pm(id).stage = Stage::Toddler;
            s.w.refresh_person(&s.d.clone(), id);
        }
        for h in 0..3 * 24 {
            for id in s.w.people.iter().filter(|p| p.stage == Stage::Toddler).map(|p| p.id).collect::<Vec<_>>() {
                s.w.pm(id).needs[1] = 97.0;
            }
            s.step(600);
            for e in s.events() {
                let act = e["act"].as_str().unwrap_or("");
                let kind = s.d.act_named(act).map(|a| s.d.activities[s.d.act(a).activity.i()].id.as_str()).unwrap_or("");
                if e["k"] == "start" && e["target"] != 0 && matches!(kind, "care" | "clean" | "repair") {
                    *worst.entry((act.into(), h / 24, e["target"].as_u64().unwrap())).or_default() += 1;
                }
            }
        }
    }
    let top = worst.iter().max_by_key(|x| x.1).unwrap();
    assert!(worst.len() > 20 && *top.1 <= 8, "{top:?}");
    assert!(!worst.iter().any(|(k, n)| k.0 == "put_to_bed" && *n > 3), "{worst:?}");
}

/// The way in from the street stays free, for neighbours who shop and for players who build.
#[test]
fn nothing_stands_in_the_gate() {
    let mut s = town(1);
    let l = s.w.lot(s.w.home_lot(who(&s, "Caspian"))).unwrap();
    // A step into the garden, whichever side the street is on.
    let (id, g, mid) = (l.id, l.gate_world(), l.origin() + v2(l.w as f32 / 2.0, l.d as f32 / 2.0));
    let way = mid - g;
    let p = g + way * (0.75 / way.len());
    let a = s.command(&json!({"cmd":"place","lot":id,"def":"garden_bed","level":0,"x":p.x,"z":p.z,"rot":0}).to_string()).unwrap_err();
    assert!(a.contains("way in"), "{a}");
}

/// N2: what the dead leave is a small sum in weekly parts, and only for those who kept in touch.
#[test]
fn an_inheritance_is_no_jackpot() {
    for close in [true, false] {
        let mut s = town(2);
        let (odile, walter, maren) = (who(&s, "Odile"), who(&s, "Walter"), who(&s, "Maren"));
        let home = s.w.p(maren).home;
        for q in [odile, walter] {
            for m in s.w.homes.get(home).unwrap().members.clone() {
                s.w.rel_mut(q, m).friend = if close { 90.0 } else { 0.0 };
            }
        }
        s.w.homes.get_mut(s.w.p(odile).home).unwrap().funds = 40_000;
        s.events();
        for q in [odile, walter] {
            s.w.die(&s.d.clone(), q, "old age");
        }
        let mut got = vec![];
        for _ in 0..35 {
            s.step(14_400);
            got.extend(s.events().iter().filter(|e| e["k"] == "money" && e["home"] == home && e["why"].as_str().unwrap().contains("estate")).map(|e| e["amount"].as_i64().unwrap()));
        }
        assert_eq!(got.len(), if close { 4 } else { 0 }, "{got:?}");
        assert!(got.iter().sum::<i64>() <= 1_200 && got.iter().all(|x| *x > 100), "{got:?}");
    }
}

/// Not a check, a look: what the first household lives on. `cargo test --release money_of_the_first -- --ignored --nocapture`
#[test]
#[ignore]
fn money_of_the_first_household() {
    for seed in 201..207u64 {
        let mut s = town(seed);
        let home = s.w.p(who(&s, "Maren")).home;
        let maren = who(&s, "Maren");
        play(&mut s, maren);
        let mut sum: BTreeMap<String, i64> = BTreeMap::new();
        for d in 0..28 {
            s.step(14_400);
            for e in s.events() {
                if e["k"] == "money" && e["home"] == home {
                    *sum.entry(e["why"].as_str().unwrap().into()).or_default() += e["amount"].as_i64().unwrap();
                    if e["why"].as_str().unwrap().contains("inheritance") || e["why"].as_str().unwrap().contains("estate") {
                        println!("  day {d}: {e}");
                    }
                }
            }
        }
        let mut l: Vec<_> = sum.into_iter().collect();
        l.sort_by_key(|x| -x.1.abs());
        println!("seed {seed}: funds {:?}; {:?}", s.w.homes.get(home).map(|h| h.funds), &l[..l.len().min(9)]);
    }
}
