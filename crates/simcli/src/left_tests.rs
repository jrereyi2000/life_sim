//! What was left over after the reviews: hosts, weddings, words, clubs and secret places.
use crate::town_tests::*;
use serde_json::json;
use simcore::state::Bond;

/// Whoever gives a party is there when it begins, wherever they were before.
#[test]
fn hosts_come_home_for_their_own_party() {
    let (mut n, mut late) = (0, vec![]);
    for (seed, level) in [(2, 2), (4, 2), (6, 0), (8, 0)] {
        for place in ["cafe", "park", "gym", "shop"] {
            let mut s = town(seed);
            let host = who(&s, "Emil");
            play(&mut s, host);
            to_hour(&mut s, 14.0);
            s.w.pm(host).job = None;
            cmd(&mut s, json!({"cmd":"set_autonomy","person":host,"level":level}));
            let guests = [who(&s, "Percival"), who(&s, "Odile")];
            for g in guests {
                s.w.rel_mut(host, g).friend = 40.0;
            }
            let away = lot(&s, place);
            let home = s.w.home_lot(host);
            cmd(&mut s, json!({"cmd":"travel","people":[host],"lot":away}));
            cmd(&mut s, json!({"cmd":"host_party","person":host,"kind":"house_party","guests":guests,"hours_from_now":3}));
            // Half of them are sent out again just before it, by a forgetful player.
            s.step(1_000);
            if seed % 4 == 0 {
                cmd(&mut s, json!({"cmd":"travel","people":[host],"lot":home}));
                s.step(400);
                cmd(&mut s, json!({"cmd":"travel","people":[host],"lot":away}));
                s.step(400);
            } else {
                s.step(800);
            }
            for k in 0..5 {
                n += 1;
                if s.w.p(host).lot != home {
                    late.push(format!("seed {seed} level {level} from the {place}, {} minutes in: {} on lot {}", k * 30, s.w.doing(&s.d, host), s.w.p(host).lot));
                }
                if std::env::var("SHOW").is_ok_and(|x| x == format!("{seed} {place}")) {
                    for _ in 0..30 {
                        s.step(10);
                        let p = s.w.p(host);
                        println!("{} {} lot {} mode {:?} queue {:?} party {}", simcore::clock::hhmm(s.w.tick), s.w.doing(&s.d, host), p.lot, p.mode(), p.queue.iter().map(|o| (s.d.act(o.act).id.as_str(), o.source)).collect::<Vec<_>>(), p.party);
                    }
                } else {
                    s.step(300);
                }
            }
        }
    }
    println!("{} of {n}\n{}", late.len(), late.join("\n"));
    // Sent out twenty minutes before it, they need an hour at most.
    assert!(late.iter().all(|l| l.contains("seed 4") || l.contains("seed 8")) && !late.iter().any(|l| l.contains("90 min") || l.contains("120 min")));
}

/// Whoever lives with the host comes home for it as well.
#[test]
fn the_house_gathers_for_its_party() {
    let mut s = town(5);
    let host = who(&s, "Emil");
    play(&mut s, host);
    to_hour(&mut s, 14.0);
    let home = s.w.home_lot(host);
    let hid = s.w.p(host).home;
    let (guest, second) = (who(&s, "Odile"), who(&s, "Percival"));
    for g in [guest, second] {
        s.w.rel_mut(host, g).friend = 40.0;
    }
    let away = lot(&s, "cafe");
    let house: Vec<u32> = s.w.homes.get(hid).unwrap().members.iter().copied().filter(|m| s.w.p(*m).stage > simcore::defs::Stage::Toddler).collect();
    assert!(house.len() > 1);
    for m in &house {
        s.w.pm(*m).job = None;
        cmd(&mut s, json!({"cmd":"travel","people":[m],"lot":away}));
    }
    cmd(&mut s, json!({"cmd":"host_party","person":host,"kind":"house_party","guests":[guest, second],"hours_from_now":3}));
    s.step(3 * 600 + 200);
    for m in &house {
        assert_eq!(s.w.p(*m).lot, home, "{} is {}", s.w.p(*m).first, s.w.doing(&s.d, *m));
    }
}

#[test]
fn a_wedding_waits_until_they_may_marry() {
    let mut s = town(2);
    let (a, b) = (who(&s, "Jonah"), who(&s, "Ines"));
    play(&mut s, a);
    to_hour(&mut s, 9.0);
    for p in [a, b] {
        s.w.pm(p).likes = vec!["she".into(), "he".into(), "they".into()];
    }
    let t = s.w.tick;
    {
        let r = s.w.rel_mut(a, b);
        (r.friend, r.romance, r.bond, r.bond_since) = (80.0, 90.0, Bond::Engaged, t);
    }
    s.w.pm(a).partner = b;
    s.w.pm(b).partner = a;
    let park = lot(&s, "park");
    let plan = json!({"cmd":"host_party","person":a,"kind":"wedding","guests":[],"hours_from_now":2,"lot":park}).to_string();
    let why = s.command(&plan).unwrap_err();
    assert!(why.contains("Too soon"), "{why}");
    s.w.rel_mut(a, b).bond_since = t.saturating_sub(14_400);
    if t < 14_400 {
        s.step(14_400);
        let r = s.w.rel_mut(a, b);
        (r.friend, r.romance) = (80.0, 90.0);
    }
    s.command(&plan).unwrap();
}

#[test]
fn words_fit_what_happened() {
    let mut s = town(3);
    let a = who(&s, "Emil");
    let d = s.d.clone();
    // The name of a feeling speaks of its cause.
    s.w.buff(&d, a, d.buff("good_shift"), 0, "school");
    let q = ask(&mut s, json!({"q":"person","id":a}));
    assert!(q["moodlets"].as_array().unwrap().iter().any(|m| m["name"] == "Good day at school"));
    assert!(s.w.events.iter().any(|e| e["k"] == "moodlet" && e["name"] == "Good day at school"));
    // A child of six is not a new baby.
    s.w.pm(a).adopting = Some(simcore::defs::Stage::Child);
    s.w.pm(a).due = s.w.tick.max(1);
    s.step(20);
    let e = until(&mut s, 600, |e| e["k"] == "born").expect("nobody came").1;
    assert_eq!(e["adopted"], true);
    assert!(s.w.p(a).buffs.iter().any(|b| d.moodlets[b.def.i()].id == "new_child"));
    assert!(!s.w.p(a).buffs.iter().any(|b| d.moodlets[b.def.i()].id == "new_baby"));
    // Fire news.
    let home = s.w.home_lot(a);
    let stove = s.w.objects.iter().find(|o| o.lot == home && d.obj(o.def).has(d.tag("stove"))).unwrap().id;
    s.w.ignite(&d, stove);
    assert!(s.w.events.iter().any(|e| e["text"].as_str().is_some_and(|t| t.contains("started with the stove"))));
}

/// "Only obeys" is a rule for the household one plays, not for the town.
#[test]
fn only_the_played_household_waits_for_orders() {
    let mut s = town(3);
    let a = who(&s, "Emil");
    play(&mut s, a);
    cmd(&mut s, json!({"cmd":"settings","autonomy":0}));
    let other = who(&s, "Percival");
    assert_ne!(s.w.p(a).home, s.w.p(other).home);
    assert_eq!((s.w.autonomy_of(a), s.w.autonomy_of(other)), (0, 2));
}

/// The pool on the lawn: bought, sat in by two at once, closed in winter.
#[test]
fn two_sit_in_the_paddling_pool() {
    let mut s = town(3);
    let a = who(&s, "Emil");
    play(&mut s, a);
    to_hour(&mut s, 13.0);
    let home = s.w.home_lot(a);
    let hid = s.w.p(a).home;
    let mates: Vec<u32> = s.w.homes.get(hid).unwrap().members.iter().copied().filter(|m| s.w.p(*m).stage >= simcore::defs::Stage::Child).take(2).collect();
    let (w, h) = s.w.lots.get(home).map(|l| (l.w as i32, l.d as i32)).unwrap();
    let (ox, oz) = s.w.lots.get(home).map(|l| (l.x, l.z)).unwrap();
    let mut pool = 0;
    'all: for z in 2..h - 2 {
        for x in 2..w - 2 {
            let r = s.command(&json!({"cmd":"place","lot":home,"def":"paddling_pool","x":ox + x as f32,"z":oz + z as f32,"rot":0,"level":0}).to_string());
            if let Ok(r) = r {
                pool = r["object"].as_u64().unwrap() as u32;
                break 'all;
            }
        }
    }
    assert!(pool > 0, "no room for a pool");
    for m in &mates {
        s.w.pm(*m).job = None;
        cmd(&mut s, json!({"cmd":"set_autonomy","person":m,"level":0}));
        if s.w.p(*m).lot != home {
            cmd(&mut s, json!({"cmd":"travel","people":[m],"lot":home}));
        }
    }
    s.step(1_500);
    for m in &mates {
        s.w.pm(*m).needs = [80.0, 80.0, 80.0, 80.0, 30.0, 80.0];
        cmd(&mut s, json!({"cmd":"queue","person":m,"interaction":"paddle","object":pool,"now":true}));
    }
    let mut both = 0;
    for _ in 0..90 {
        s.step(10);
        both += (mates.iter().filter(|m| s.w.p(**m).slot.as_ref().is_some_and(|x| x.0 == pool) && s.w.p(**m).posture == simcore::person::Posture::Sit).count() == 2) as u32;
    }
    assert!(both > 3, "{both}");
    assert!(mates.iter().all(|m| s.w.p(*m).buffs.iter().any(|b| s.d.moodlets[b.def.i()].id == "cooled_off")));
}

/// The oak on the Green: nothing in the menu until the door has been noticed, and then only at night.
#[test]
fn the_hollow_oak_keeps_its_secret() {
    let mut s = town(3);
    let a = who(&s, "Emil");
    play(&mut s, a);
    to_hour(&mut s, 14.0);
    s.w.pm(a).job = None;
    cmd(&mut s, json!({"cmd":"set_autonomy","person":a,"level":0}));
    let tag = s.d.tag("hollow");
    let oak = s.w.objects.iter().find(|o| s.d.obj(o.def).has(tag)).expect("no oak").id;
    let menu = |s: &mut simcore::Sim| -> Vec<(String, bool)> {
        let m = ask(s, json!({"q":"menu","person":a,"object":oak}));
        m["actions"].as_array().unwrap().iter().map(|x| (x["id"].as_str().unwrap().to_string(), x["enabled"] == true)).collect()
    };
    assert!(!menu(&mut s).iter().any(|x| x.0 == "wait_in_hollow"));
    let full = |s: &mut simcore::Sim| s.w.pm(a).needs = [90.0; 6];
    let has = |s: &simcore::Sim, n: usize| s.w.p(a).finds.iter().filter(|x| s.d.finds[x.def.i()].kind == "secret").count() >= n;
    for _ in 0..40 {
        full(&mut s);
        cmd(&mut s, json!({"cmd":"queue","person":a,"interaction":"look_in_hollow","object":oak,"now":true}));
        s.step(900);
        if has(&s, 1) {
            break;
        }
    }
    assert!(has(&s, 1), "never noticed the door");
    to_hour(&mut s, 12.0);
    assert!(menu(&mut s).contains(&("wait_in_hollow".to_string(), false)));
    to_hour(&mut s, 21.5);
    full(&mut s);
    for _ in 0..8 {
        full(&mut s);
        let _ = s.command(&json!({"cmd":"queue","person":a,"interaction":"wait_in_hollow","object":oak,"now":true}).to_string());
        s.step(500);
    }
    assert!(has(&s, 2), "nothing came of it");
    assert!(s.w.p(a).buffs.iter().any(|b| s.d.moodlets[b.def.i()].id == "small_supper"));
}
