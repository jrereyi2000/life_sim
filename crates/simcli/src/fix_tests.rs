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
