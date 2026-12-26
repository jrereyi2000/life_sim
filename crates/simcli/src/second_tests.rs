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

/// N3: one mistake of every kind docs/CONTENT.md promises to find, and the words it is told with.
#[test]
fn the_checker_names_every_mistake() {
    use serde_json::Value;
    let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let good = crate::bundle(&data, "first_house").unwrap();
    // File, entry, place in it (a JSON pointer), what to put there, what the answer must say.
    let cases: Vec<(&str, &str, &str, Value, &[&str])> = vec![
        ("objects/seating.json", "", "/tags/0", json!("chiar"), &["tags", "chiar", "did you mean \"chair\""]),
        ("objects/seating.json", "", "/price", json!(-5), &["price: is -5", "below 0"]),
        ("objects/seating.json", "", "/size/0", json!(0), &["size[0]: is 0"]),
        ("objects/seating.json", "", "/prize", json!(3), &["unknown field `prize`"]),
        ("objects/seating.json", "", "/swatches", json!([]), &["swatch"]),
        ("careers.json", "kitchen", "/ranks/0/days/0", json!(9), &["ranks[0].days[0]: is 9", "between 0 and 6"]),
        ("careers.json", "kitchen", "/ranks/0/hours/1", json!(30), &["ranks[0].hours[1]: is 30", "between 0 and 24"]),
        ("careers.json", "kitchen", "/ranks/1/needs", json!({"cooking": 12}), &["needs.cooking: is 12", "between 1 and 10"]),
        ("careers.json", "kitchen", "/venue", json!("cafee"), &["venue", "cafee", "did you mean \"cafe\""]),
        ("careers.json", "kitchen", "/ranks", json!([]), &["0 ranks"]),
        ("careers.json", "kitchen", "/likes", json!({"foodie": -3}), &["likes.foodie: is -3"]),
        ("recipes.json", "porridge", "/level", json!(50), &["level: is 50", "between 0 and 10"]),
        ("recipes.json", "porridge", "/kind", json!("pudding"), &["pudding", "possible: grill, meal, snack"]),
        ("recipes.json", "porridge", "/cost", json!(-1), &["cost: is -1"]),
        ("recipes.json", "porridge", "/meals/0", json!("supper"), &["meals[0]", "supper"]),
        ("recipes.json", "porridge", "/plate", json!("meal_sop"), &["no item called \"meal_sop\"", "meal_soup"]),
        ("traits.json", "cheerful", "/activities", json!({"talk": -3}), &["activities.talk: is -3"]),
        ("traits.json", "cheerful", "/says", json!({"freindly": 2}), &["freindly", "did you mean \"friendly\""]),
        ("traits.json", "cheerful", "/group", json!("mind"), &["group", "feelings, hobby, social, habits"]),
        ("traits.json", "cheerful", "/excludes", json!([]), &["not the other way round"]),
        ("interactions/kids.json", "play_with_toys", "/steps", json!([]), &["steps: is empty"]),
        ("interactions/kids.json", "play_with_toys", "/steps/2/minutes", json!([40, 15]), &["minutes"]),
        ("interactions/kids.json", "play_with_toys", "/steps/2/anim", json!("play_flor"), &["no animation called", "did you mean \"play_floor\""]),
        ("interactions/kids.json", "play_with_toys", "/steps/0/role", json!("sofa"), &["role \"sofa\""]),
        ("interactions/kids.json", "play_with_toys", "/steps/3", json!({"do": "call", "name": "fihs"}), &["no call named \"fihs\"", "fish"]),
        ("interactions/kids.json", "play_with_toys", "/steps/3", json!({"do": "chance", "p": 0.5}), &["neither \"then\" nor \"else\""]),
        ("interactions/kids.json", "play_with_toys", "/steps/3", json!({"do": "chance", "p": 5, "then": [{"do": "stand"}]}), &["steps[3].p: is 5"]),
        ("interactions/kids.json", "play_with_toys", "/steps/3", json!({"do": "say", "line": "baby_tlak"}), &["texts.json", "baby_talk"]),
        ("texts.json", "", "/day_end~tersee", json!(["Bed."]), &["voice called \"tersee\"", "terse"]),
        ("interactions/kids.json", "play_with_toys", "/steps/3", json!({"do": "diary", "text": "Saw {yuo}."}), &["nobody fills in {yuo}", "you"]),
        ("interactions/kids.json", "play_with_toys", "/when", json!([{"if": "skill", "skill": "repair", "min": 12}]), &["when[0].min: is 12"]),
        ("interactions/kids.json", "play_with_toys", "/when", json!([{"if": "season", "any": ["Sumer"]}]), &["sumer", "summer"]),
        ("interactions/kids.json", "play_with_toys", "/auto/hours/0/1", json!(33), &["auto.hours[0][1]: is 33"]),
        ("moodlets.json", "", "/hours", json!(-2), &["hours: is -2"]),
        ("moodlets.json", "", "/mood", json!("hapy"), &["no mood called \"hapy\"", "happy"]),
        ("socials.json", "tell_joke", "/chance", json!(4), &["chance: is 4", "between 0 and 1"]),
        ("socials.json", "tell_joke", "/tone", json!("silly"), &["tone", "silly"]),
        ("socials.json", "tell_joke", "/lines", json!([]), &["at least one"]),
        ("wants.json", "", "/goal", json!({"kind": "party", "tier": 7}), &["goal.tier: is 7"]),
        ("parties.json", "dinner_party", "/goals/0/points", json!(99), &["points add up to"]),
        ("parties.json", "dinner_party", "/goals/0/hit", json!("act:danec"), &["danec", "dance"]),
        ("parties.json", "dinner_party", "/where/0", json!("moon"), &["where[0]", "moon"]),
        ("clubs.json", "", "/day", json!(7), &["day: is 7"]),
        ("finds.json", "", "/size", json!([3, 1]), &["size: is [3, 1]", "smaller number comes first"]),
        ("venues.json", "cafe", "/hours/1", json!(25), &["hours[1]: is 25"]),
        ("upgrades.json", "", "/level", json!(11), &["level: is 11"]),
        ("tuning.json", "", "/bill_rat", json!(1), &["bill_rat", "bill_rate"]),
        ("texts.json", "", "/yes_hugg", json!(["Oh."]), &["yes_hugg", "did you mean \"hug\""]),
        ("texts.json", "", "/day_end@shyy", json!(["Oh."]), &["there is no trait \"shyy\""]),
        ("trait.json", "", "", json!([]), &["trait.json", "does not read", "traits"]),
        ("lots/homes.json", "", "/objects/0/def", json!("fridg"), &["no object called \"fridg\""]),
        ("casts/harbour_folk.json", "", "/households/0/people/0/traits/0", json!("outdorsy"), &["Hester", "no trait called \"outdorsy\"", "outdoorsy"]),
        ("casts/harbour_folk.json", "", "/households/0/people/0/stage", json!("eldest"), &["Hester", "eldest"]),
        ("casts/harbour_folk.json", "", "/households/0/people/0/hat", json!("red"), &["Hester", "hat"]),
        ("casts/harbour_folk.json", "", "/households/0/people/0/skills", json!({"repair": 14}), &["Hester", "skills > repair: is 14"]),
        ("casts/harbour_folk.json", "", "/households/0/people/0/age", json!(400), &["Hester", "age: is 400"]),
        ("casts/harbour_folk.json", "", "/households/0/people/0/first", json!(""), &["needs a \"first\" name"]),
        ("casts/harbour_folk.json", "", "/households/0/ties", json!([{"between": [0, 7], "friend": 10}]), &["there is no person 7"]),
        ("casts/harbour_folk.json", "", "/households/0/funds", json!(-20), &["funds: is -20"]),
        ("casts/harbour_folk.json", "", "/households/0/people", json!([]), &["has 0 people"]),
        ("casts/harbour_folk.json", "", "/ties/0/between/0", json!("guliver"), &["nobody is called \"guliver\"", "gulliver"]),
    ];
    assert!(Defs::from_bundle(good.clone()).is_ok());
    let mut bad = vec![];
    for (file, id, at, value, words) in &cases {
        let mut b = good.clone();
        let f = b.as_object_mut().unwrap().entry(file.to_string()).or_insert(json!([]));
        let e = match f {
            Value::Array(l) if !at.is_empty() => l.iter_mut().find(|e| id.is_empty() || e["id"] == *id).unwrap_or_else(|| panic!("{file} has no {id}")),
            x => x,
        };
        // The last part of the way may be new.
        if let Some((up, last)) = at.rsplit_once('/') {
            let up = if up.is_empty() { e } else { e.pointer_mut(up).unwrap_or_else(|| panic!("{file} {id}: no {up}")) };
            match up {
                Value::Array(l) => l[last.parse::<usize>().unwrap()] = value.clone(),
                x => x[last] = value.clone(),
            }
        }
        let e = Defs::from_bundle(b).err().unwrap_or_default();
        if !words.iter().all(|w| e.contains(w)) || !at.is_empty() && !e.contains(file.split('/').next_back().unwrap()) || e.lines().count() > 12 {
            bad.push(format!("{file} {id} {at} = {value}\n   -> {e}"));
        }
    }
    assert!(bad.is_empty(), "{} of {}:\n{}", bad.len(), cases.len(), bad.join("\n"));
    // Models are looked for on the disk.
    let mut b = good;
    b["objects/seating.json"][0]["model"] = json!("nowhere");
    let l = crate::missing_models(&Defs::from_bundle(b).unwrap(), &data.join("../assets"));
    assert!(l.len() == 1 && l[0].contains("assets/objects/nowhere.glb"), "{l:?}");
}

/// Houses swapped for files under people's feet: nobody is left on a floor that is gone, and a loaded game goes the
/// same way as the one that was saved (`once` compares both).
#[test]
fn a_house_from_a_file_keeps_people_and_saves_whole() {
    let d = town(1).d.clone();
    for seed in [1001, 1002, 1004] {
        if let Err(e) = crate::fuzz::once(&d, seed, 120, 0.3) {
            panic!("{e}");
        }
    }
}

/// A save spoiled on the disk is refused in a few words, or can be played on.
#[test]
fn spoiled_saves_are_refused_or_playable() {
    let d = town(1).d.clone();
    for seed in [1, 2, 3] {
        let (played, refused) = crate::fuzz::spoiled(&d, seed, 60, 600).unwrap_or_else(|e| panic!("{e}"));
        assert!(played > 0 && refused > 20, "{played} played on, {refused} refused");
    }
}

/// N4: people write in ways of their own, and no sentence goes round the town.
#[test]
fn diaries_have_voices() {
    let mut s = town(5);
    let d = s.d.clone();
    s.step(12 * 14_400);
    let (mut said, mut voices, mut entries) = (BTreeMap::<String, u32>::new(), BTreeMap::<&str, u32>::new(), 0);
    for p in s.w.people.iter().filter(|p| p.stage > Stage::Toddler) {
        *voices.entry(s.w.voice(&d, p.id)).or_default() += 1;
        if std::env::var("AW_DIARY").is_ok() {
            println!("== {} ({:?}, {})", p.first, p.stage, s.w.voice(&d, p.id));
            p.diary.iter().rev().take(5).for_each(|e| println!("   {}", e.text));
        }
        for e in &p.diary {
            entries += 1;
            // Whole notes, with the names in them taken as they are.
            for k in e.text.split_inclusive(['.', '!', '?']).map(str::trim).filter(|k| k.len() > 24) {
                *said.entry(k.into()).or_default() += 1;
            }
        }
    }
    let most = said.iter().max_by_key(|x| *x.1).unwrap();
    println!("{entries} entries; voices {voices:?}; most often: {most:?}");
    assert!(voices.len() == 8, "{voices:?}");
    assert!(entries > 100 && *most.1 * 40 <= entries.max(320), "{most:?} in {entries} entries");
}

/// Minds: only what is listed works, words are made harmless, and a plan has to make sense.
#[test]
fn a_mind_gets_what_is_listed_and_no_more() {
    let mut s = town(4);
    let d = s.d.clone();
    s.step(6_000);
    let maren = who(&s, "Maren");
    cmd(&mut s, json!({"cmd": "mind_attach", "person": maren}));
    let o = ask(&mut s, json!({"q": "observe", "person": maren}));
    let listed: Vec<String> = o["options"].as_array().unwrap().iter().map(|x| x["id"].as_str().unwrap().to_string()).collect();
    assert!(listed.len() > 5 && listed.len() <= 40);
    let (mut tried, all) = (0, s.w.objects.iter().filter(|x| x.lot == s.w.p(maren).lot).map(|x| x.id).collect::<Vec<_>>());
    let ids = d.interactions.iter().flat_map(|i| std::iter::once(format!("{}@", i.id)).chain(all.iter().map(|x| format!("{}@o{x}", i.id)))).collect::<Vec<_>>();
    for id in ids.iter().filter(|x| !listed.contains(x)) {
        tried += 1;
        let r = s.command(&json!({"cmd": "mind", "person": maren, "act": {"do": "option", "id": id}}).to_string());
        assert!(r.is_err(), "{id} was not listed");
    }
    assert!(tried > 1000);
    for id in ["", "@", "sleep", "sleep@x\u{e9}", "\u{e9}@\u{e9}1", "sleep@o"] {
        assert!(s.command(&json!({"cmd": "mind", "person": maren, "act": {"do": "option", "id": id}}).to_string()).is_err(), "{id:?}");
    }
    cmd(&mut s, json!({"cmd": "mind", "person": maren, "act": {"do": "option", "id": listed[0]}}));
    assert_eq!(simcore::mind::spoken(" <b>Hi</b>\n\u{202E}you\u{200B} & I\u{7} ", 240), "\u{2039}b\u{203A}Hi\u{2039}/b\u{203A} you & I");
    // Plans: all of it or nothing, with a reason.
    let one = json!({"what": "music", "weight": 1.0, "hours": 6});
    let many: Vec<_> = (0..13).map(|_| one.clone()).collect();
    for (plan, word) in [
        (json!([one, {"what": "fly", "weight": 1.0}]), "fly"),
        (json!(many), "12"),
        (json!([{"what": "music", "weight": 9.0}]), "weight"),
        (json!([{"what": "music", "weight": 1.0, "hours": 900}]), "hours"),
        (json!([{"what": "talk:99999", "weight": 1.0}]), "talk"),
    ] {
        let e = s.command(&json!({"cmd": "mind_release", "person": maren, "plan": plan}).to_string()).unwrap_err();
        assert!(e.contains(word) && s.w.p(maren).minded, "{e}");
    }
    let talk = format!("talk:{}", who(&s, "Dele"));
    cmd(&mut s, json!({"cmd": "mind_release", "person": maren, "plan": [one, {"what": talk, "weight": 2.0}]}));
    assert_eq!(s.w.p(maren).plan.len(), 2);
}

/// The scripted stand-in of docs/MINDS.md lives a few days on `observe` alone.
#[test]
fn the_stand_in_can_live() {
    let mut s = town(6);
    let maren = who(&s, "Maren");
    let (sent, refused) = crate::mind::live(&mut s, maren, 4.0, 6, |_, _, _| ()).unwrap();
    assert!(sent > 60 && refused * 8 < sent, "{refused} of {sent} refused");
    let p = s.w.p(maren);
    assert!(!p.dead && p.starving < 2.0 && !p.minded, "{:?}", p.needs);
}

/// Small findings: eight to a house with the unborn counted, and word when the played household has died out.
#[test]
fn a_house_is_full_at_eight_and_its_end_is_told() {
    let mut s = town(2);
    let d = s.d.clone();
    let home = s.w.settings.active;
    let all = s.w.homes.get(home).unwrap().members.clone();
    let others: Vec<u32> = s.w.people.iter().filter(|p| p.home != home && p.home != 0 && p.stage.grown()).map(|p| p.id).take(7 - all.len()).collect();
    for q in others {
        s.w.move_person(&d, q, home);
    }
    assert!(!s.w.full_house(home));
    s.w.pm(all[0]).due = 100_000;
    assert!(s.w.full_house(home));
    s.events();
    for q in s.w.homes.get(home).unwrap().members.clone() {
        s.w.die(&d, q, "old age");
    }
    assert!(s.events().iter().any(|e| e["k"] == "house_empty" && e["home"] == home));
}

/// Two birthdays in one house on one day: one cake after the other.
#[test]
fn twins_blow_out_candles_in_turn() {
    let mut s = town(3);
    let d = s.d.clone();
    let home = s.w.homes.iter().find(|h| h.members.iter().filter(|m| (Stage::Child..Stage::Elder).contains(&s.w.p(**m).stage)).count() >= 2).unwrap().clone();
    let two: Vec<u32> = home.members.iter().copied().filter(|m| (Stage::Child..Stage::Elder).contains(&s.w.p(*m).stage)).take(2).collect();
    let was: Vec<Stage> = two.iter().map(|q| s.w.p(*q).stage).collect();
    s.step(9 * 600);
    for q in &two {
        let days = d.stages[s.w.p(*q).stage as usize].days;
        (s.w.pm(*q).age, s.w.pm(*q).cake) = (days, true);
    }
    s.events();
    let mut calls = 0;
    for _ in 0..16 {
        s.step(600);
        calls += s.events().iter().filter(|e| e["k"] == "start" && e["act"] == "gather_round" && two.iter().any(|q| e["who"] == *q)).count();
    }
    assert!(calls <= 6, "called together {calls} times");
    for (q, w) in two.iter().zip(was) {
        assert_eq!(Some(s.w.p(*q).stage), w.next(), "{}", s.w.p(*q).first);
    }
}
