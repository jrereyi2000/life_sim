//! A room with one of everything useful in it. Every interaction is run there on every object that offers it.
use serde_json::json;
use simcore::defs::*;
use simcore::keys::*;
use simcore::math::*;
use simcore::person::*;
use simcore::place::ItemLoc;
use simcore::state::World;
use simcore::Sim;
use std::collections::BTreeMap;
use std::sync::Arc;

/// Ordered by other people or by the clock; tested elsewhere.
const NOT_ALONE: [&str; 10] = ["greet_ghost", "listen", "join_chess", "go_here", "go_to_work", "go_to_school", "go_out", "order", "see_medic", "plead"];

pub struct Room {
    pub s: Sim,
    pub lot: u32,
    pub me: u32,
    pub other: u32,
}

/// One big room with a kitchen along the back, a table, a sofa, a bookcase, and a neighbour next door.
pub fn room(d: &Arc<Defs>, me: Stage, other: Stage) -> Room {
    let id = |s: Stage| s.id();
    let home = |x: i32, name: &str| {
        json!({"id": name, "name": name, "kind": "home", "origin": [x, 0], "size": [26, 20], "levels": 1, "gate": [12.5, 0.4],
            "walls": [{"from":[3,4],"to":[23,4]},{"from":[3,16],"to":[23,16]},{"from":[3,4],"to":[3,16]},{"from":[23,4],"to":[23,16]}],
            "openings": [{"at":[12,4],"along":"x","def":"door_panel"}],
            "floors": [{"rect":[3,4,20,12],"mat":"floor_oak"}],
            "objects": [
              {"def":"fridge_basic","at":[4.6,15.5],"rot":4},{"def":"counter_plain","at":[6.0,15.5],"rot":4},{"def":"counter_plain","at":[7.0,15.5],"rot":4},
              {"def":"stove_basic","at":[8.2,15.5],"rot":4},{"def":"sink_kitchen","at":[9.6,15.5],"rot":4},{"def":"trash_kitchen","at":[10.9,15.6],"rot":4},
              {"def":"dishwasher","at":[12.0,15.5],"rot":4},
              {"def":"table_dining_four","at":[6.0,10.0]},{"def":"chair_dining_oak","at":[5.65,10.95],"rot":4},{"def":"chair_dining_oak","at":[6.35,9.05],"rot":0},
              {"def":"sofa_three","at":[21.5,12.0],"rot":6},{"def":"bookcase","at":[21.0,4.5],"rot":0},{"def":"sink_bathroom","at":[17.0,4.5],"rot":0}]})
    };
    let person = |n: &str, s: Stage| json!({"first": n, "last": "Test", "pronoun": "she", "stage": id(s), "likes": []});
    let file = json!({"id":"room","name":"Room","hour":10.0,
        "street":{"nodes":[[0,-1.5],[12.5,-1.5],[42.5,-1.5]],"edges":[[0,1],[1,2]]},
        "lots":[home(0,"here"),home(30,"there")],
        "households":[
          {"name":"Test","lot":"here","funds":50000,"people":[person("Tess",me),person("Olly",other)]},
          {"name":"Next","lot":"there","funds":9000,"people":[person("Nell",Stage::Adult)]}]});
    let mut s = Sim::start(d.clone(), 7).unwrap();
    s.w = World::from_file(d, &file, 7).unwrap_or_else(|e| panic!("test room: {e}"));
    s.w.listen = true;
    let ids: Vec<u32> = s.w.people.iter().map(|p| p.id).collect();
    for p in &ids {
        s.command(&json!({"cmd":"set_autonomy","person":p,"level":0}).to_string()).unwrap();
        s.w.pm(*p).needs = [60.0; 6];
    }
    let lot = s.w.p(ids[0]).lot;
    Room { s, lot, me: ids[0], other: ids[1] }
}

/// Put an object anywhere it fits, near the middle of the room if it can stand there.
pub fn put(r: &mut Room, def: &str, state: &BTreeMap<String, f32>) -> Result<u32, String> {
    let mut spots = vec![];
    for x in 0..52 {
        for z in 0..40 {
            for rot in [0, 4, 2, 6] {
                let p = v2(x as f32 * 0.5, z as f32 * 0.5);
                spots.push((p.dist(v2(7.5, 14.0)), p, rot));
            }
        }
    }
    spots.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut why = String::new();
    for (_, p, rot) in spots {
        match r.s.command(&json!({"cmd":"place","lot":r.lot,"def":def,"x":p.x,"z":p.z,"rot":rot}).to_string()) {
            Ok(v) => {
                let id = v["object"].as_u64().unwrap() as u32;
                let (def, area) = (r.s.w.objects.get(id).unwrap().def, r.s.w.area_of(r.me));
                let slots = r.s.d.obj(def).slots.len() as u8;
                if slots > 0 && !(0..slots).any(|i| r.s.w.reachable(&r.s.d, area, id, i)) {
                    // Too wide for this corner.
                    why = "nobody can get to it".into();
                    r.s.command(&json!({"cmd":"sell","object":id}).to_string()).unwrap();
                    continue;
                }
                r.s.w.objects.get_mut(id).unwrap().state.extend(state.clone());
                return Ok(id);
            }
            Err(e) => why = e,
        }
    }
    Err(why)
}

/// Make the world such that these conditions hold.
fn arrange(r: &mut Room, d: &Defs, conds: &[Cond], obj: u32, item: u32) {
    let (me, other) = (r.me, r.other);
    for c in conds {
        let w = &mut r.s.w;
        match &c.kind {
            CondKind::Need { need, max, .. } if *max < 100.0 => w.pm(me).needs[need.i()] = max * 0.6,
            CondKind::TheirNeed { need, max, .. } => w.pm(other).needs[need.i()] = (max * 0.6).min(50.0),
            CondKind::State { key, .. } if key == "stock" => {
                let plate = d.item_key("plate_food");
                let lot = r.lot;
                w.make_item(d, plate, ItemLoc::In(obj), lot, me);
            }
            CondKind::State { key, min, .. } => {
                w.objects.get_mut(obj).unwrap().state.insert(key.clone(), min.max(0.0));
            }
            CondKind::Dirt { .. } => w.objects.get_mut(obj).unwrap().dirt = 60.0,
            CondKind::Homework { .. } => {
                if let Some(j) = &mut w.pm(me).job {
                    j.homework = 1.0
                }
            }
            CondKind::BillsDue { .. } => {
                let h = w.p(me).home;
                w.homes.get_mut(h).unwrap().bills.due = 200;
            }
            CondKind::Mood { any, .. } if !any.is_empty() => {
                let k = (0..d.moodlets.len()).filter(|i| any.contains(&d.moodlets[*i].mood)).max_by(|a, b| d.moodlets[*a].strength.total_cmp(&d.moodlets[*b].strength)).unwrap();
                w.buff(d, me, BuffKey(k as u16), 0, "");
            }
            CondKind::Friend { .. } => w.rel_mut(me, other).friend = 45.0,
            CondKind::ItemAge { min, .. } => {
                let t = w.tick;
                w.items.get_mut(item).unwrap().made = t.saturating_sub((min.max(0.0) * 10.0) as u32 + 10);
            }
            CondKind::Birthday { is: true } => w.pm(me).cake = true,
            CondKind::Family { is: true } => w.pm(other).parents.push(me),
            CondKind::SomebodyIn { .. } => {
                let nell = w.people.iter().find(|p| p.first == "Nell").unwrap().id;
                w.pm(nell).autonomy = 2;
            }
            CondKind::Found { find } => w.pm(me).finds.push(simcore::finds::Found { def: *find, n: 1, best: 0.0, first: 0 }),
            CondKind::Hour { from, .. } if !w.met(d, me, Target::None, &c.kind) => {
                let left = (from + 24.2 - simcore::clock::minute(w.tick) as f32 / 60.0) % 24.0;
                r.s.step((left * 600.0) as u32);
            }
            CondKind::Job { has: false } => w.pm(me).job = None,
            CondKind::AtHome { is: false } => {
                r.s.command(&json!({"cmd":"go","person":me,"x":40.0,"z":10.0}).to_string()).unwrap();
                r.s.step(2400);
            }
            _ => {}
        }
    }
}

pub enum Ended {
    Fine(u32),
    Bad(String),
}
impl Ended {
    fn too_small(&self) -> bool {
        matches!(self, Ended::Bad(e) if e.contains("much smaller"))
    }
}

/// Run one interaction to its end and look at what it leaves behind.
pub fn act(r: &mut Room, d: &Defs, a: usize, target: Target) -> Ended {
    let it = &d.interactions[a];
    let me = r.me;
    let start = r.s.w.tick;
    r.s.events();
    if it.hidden {
        let id = r.s.w.new_id();
        let o = Order { id, act: ActKey(a as u16), target, source: Source::Player, ..Default::default() };
        let p = r.s.w.pm(me);
        p.queue.push(o);
        p.next = 0;
    } else {
        let choice = d.recipes.iter().find(|x| it.choices.strip_prefix("recipe:") == Some(x.kind.as_str())).map(|x| x.id.clone()).unwrap_or_default();
        let choice = if it.choices == "career" { "studio".into() } else { choice };
        let (o, i, p) = match target {
            Target::Object(o) => (o, 0, 0),
            Target::Item(i) => (0, i, 0),
            Target::Person(p) => (0, 0, p),
            Target::None => (0, 0, 0),
        };
        let c = json!({"cmd":"queue","person":me,"interaction":it.id,"object":o,"item":i,"target":p,"choice":choice});
        if let Err(e) = r.s.command(&c.to_string()) {
            return Ended::Bad(format!("refused: {e}"));
        }
    }
    for _ in 0..14_400 / 10 {
        r.s.step(10);
        if let Some(e) = r.s.w.audit(d).first() {
            return Ended::Bad(format!("broken world: {e}"));
        }
        for e in r.s.events() {
            if std::env::var("SWEEP_LOG").is_ok() && ["start", "end", "failed", "served", "notice"].contains(&e["k"].as_str().unwrap()) {
                println!("    {e}");
            }
            if e["who"] == me && e["act"] == it.id.as_str() {
                if e["k"] == "failed" {
                    return Ended::Bad(format!("failed: {}", e["why"].as_str().unwrap_or("")));
                }
                if e["k"] == "end" {
                    if e["done"] != true {
                        return Ended::Bad("was stopped".into());
                    }
                    let t = r.s.w.tick;
                    r.s.step(300);
                    let p = r.s.w.p(me);
                    if p.action.is_none() && p.hands != [0, 0] {
                        return Ended::Bad("something is still in the hands".into());
                    }
                    if let Some(i) = r.s.w.items.iter().find(|i| i.claim == me && r.s.w.p(me).action.is_none()) {
                        return Ended::Bad(format!("still claims {}", d.item(i.def).id));
                    }
                    return Ended::Fine((t - start) / 10);
                }
            }
        }
    }
    let p = r.s.w.p(me);
    Ended::Bad(format!("did not end within a day (step {:?}, at {:.1},{:.1})", p.action.as_ref().map(|a| a.pc), p.x, p.z))
}

pub fn sweep_all(d: &Arc<Defs>, only: &str) -> Vec<(String, Ended)> {
    let mut out = vec![];
    for (a, it) in d.interactions.iter().enumerate() {
        if NOT_ALONE.contains(&it.id.as_str()) || !(only.is_empty() || it.id == only) {
            continue;
        }
        let homework = it.when.iter().any(|c| matches!(c.kind, CondKind::Homework { .. }));
        let me = if homework {
            Stage::Teen
        } else {
            [Stage::Adult, Stage::Teen, Stage::Child, Stage::Toddler].into_iter().find(|s| it.ages.contains(s)).unwrap_or(Stage::Adult)
        };
        let other = it.when.iter().find_map(|c| if let CondKind::TheirStage { any } = &c.kind { any.iter().rev().next().copied() } else { None }).unwrap_or(Stage::Adult);
        let targets: Vec<(String, Option<usize>)> = match &it.on {
            On::Tag(tags) => (0..d.objects.len()).filter(|o| d.objects[*o].tags.iter().any(|t| tags.list().contains(t))).map(|o| (d.objects[o].id.clone(), Some(o))).collect(),
            On::Broken => ["fridge_basic", "tv_small", "toilet_basic"].iter().filter_map(|n| d.objects.iter().position(|o| o.id == *n)).map(|o| (d.objects[o].id.clone(), Some(o))).collect(),
            On::Item(tags) => (0..d.items.len()).filter(|i| d.items[*i].tags.iter().any(|t| tags.list().contains(t))).map(|i| (d.items[i].id.clone(), Some(i))).collect(),
            _ => vec![(String::new(), None)],
        };
        for ((name, k), me) in targets.into_iter().flat_map(|t| [(t.clone(), me), (t, Stage::Child)]) {
            // Children only try what was refused as too small for grown-ups.
            if me == Stage::Child && it.ages.contains(&Stage::Adult) && !out.last().is_some_and(|l: &(String, Ended)| l.1.too_small()) {
                continue;
            }
            if me == Stage::Child && !it.ages.contains(&me) {
                continue;
            }
            if out.last().is_some_and(|l| l.1.too_small()) {
                out.pop();
            }
            let label = format!("{} {}", it.id, name);
            let mut r = room(d, me, other);
            r.s.w.pm(r.me).skills.iter_mut().for_each(|s| *s = 1.0e6);
            let (mut obj, mut item) = (0, 0);
            let target = match &it.on {
                On::Tag(_) | On::Broken => {
                    match put(&mut r, &name, &BTreeMap::new()) {
                        Ok(o) => obj = o,
                        Err(e) => {
                            out.push((label, Ended::Bad(format!("cannot be placed: {e}"))));
                            continue;
                        }
                    }
                    if matches!(it.on, On::Broken) {
                        r.s.w.objects.get_mut(obj).unwrap().broken = true;
                    }
                    // Seats that the interaction wants close by.
                    for role in it.roles.values() {
                        let seats = ["chair", "desk_chair", "seat", "comfy"].map(|t| d.tag(t));
                        if role.tag.list().iter().any(|t| seats.contains(t)) && !role.later {
                            seats_at(&mut r, d, obj);
                        }
                    }
                    Target::Object(obj)
                }
                On::Item(_) => {
                    let at = v2(13.0, 10.0);
                    let lot = r.lot;
                    item = r.s.w.make_item(d, ItemKey(k.unwrap() as u16), ItemLoc::Floor { lot, level: 0, x: at.x, z: at.z }, lot, 0);
                    Target::Item(item)
                }
                On::Person => Target::Person(r.other),
                On::Me => Target::None,
            };
            arrange(&mut r, d, &it.when, obj, item);
            let e = act(&mut r, d, a, target);
            out.push((label, e));
        }
    }
    out
}

/// Chairs facing an object on every side where one fits.
fn seats_at(r: &mut Room, d: &Defs, obj: u32) {
    let o = r.s.w.objects.get(obj).unwrap();
    let base = if o.parent != 0 { r.s.w.objects.get(o.parent).unwrap() } else { o };
    let h = d.obj(base.def).half();
    let (at, rot) = (base.pos(), base.rot);
    for k in [0u8, 4, 2, 6] {
        let out = if k % 4 == 0 { h.z } else { h.x };
        for back in [0.28, 0.4, 0.55] {
            let q = at + forward((rot + k) as f32 * 0.785398) * (out + back);
            let c = json!({"cmd":"place","lot":r.lot,"def":"chair_dining_oak","x":q.x,"z":q.z,"rot":(rot + k + 4) % 8});
            if r.s.command(&c.to_string()).is_ok() {
                break;
            }
        }
    }
}

pub fn sweep(d: Arc<Defs>, verbose: bool, only: &str) -> Result<(), String> {
    let l = sweep_all(&d, only);
    let mut bad = 0;
    for (name, e) in &l {
        match e {
            Ended::Fine(m) if verbose => println!("fine {name}: {m} min"),
            Ended::Fine(_) => {}
            Ended::Bad(why) => {
                bad += 1;
                println!("BAD  {name}: {why}");
            }
        }
    }
    println!("{} runs, {bad} bad", l.len());
    if bad > 0 { Err("the sweep found trouble".into()) } else { Ok(()) }
}
