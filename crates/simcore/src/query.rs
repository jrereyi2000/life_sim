//! Answers for panels, menus and tools. Nothing here changes the world. Examples: docs/API.md.
use crate::clock::*;
use crate::defs::*;
use crate::keys::*;
use crate::person::*;
use crate::place::ItemLoc;
use crate::state::World;
use serde_json::{json, Value};

fn r1(x: f32) -> f64 {
    ((x * 10.0).round() / 10.0) as f64
}

impl World {
    pub fn answer(&mut self, d: &Defs, q: &Value) -> Result<Value, String> {
        let num = |k: &str| q.get(k).and_then(|v| v.as_u64()).unwrap_or(0) as u32;
        let flt = |k: &str| q.get(k).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
        let txt = |k: &str| q.get(k).and_then(|v| v.as_str()).unwrap_or("");
        match txt("q") {
            "static" => Ok(self.q_static(d, num("lot"))),
            "world" => Ok(self.q_world()),
            "home" => self.q_home(d, num("id")),
            "person" => self.q_person(d, num("id")),
            "object" => self.q_object(d, num("id")),
            "menu" => {
                let t = match (num("object"), num("item"), num("target")) {
                    (o, _, _) if o != 0 => Target::Object(o),
                    (_, i, _) if i != 0 => Target::Item(i),
                    (_, _, p) if p != 0 && p != num("person") => Target::Person(p),
                    _ => Target::None,
                };
                self.q_menu(d, num("person"), t)
            }
            "fit" => {
                let def = ObjKey::find(&d.names, txt("def")).ok_or("There is no such object")?;
                Ok(match self.fit(d, num("lot"), def, num("level") as u8, flt("x"), flt("z"), num("rot") as u8, num("object")) {
                    Ok((x, z, y, parent, _)) => json!({"ok": true, "x": x, "z": z, "y": y, "parent": parent}),
                    Err(why) => json!({"ok": false, "why": why}),
                })
            }
            "jobs" => {
                self.alive(num("person"))?;
                let l: Vec<Value> = self
                    .job_offers(d, num("person"))
                    .into_iter()
                    .map(|(k, x)| {
                        let c = &d.careers[k.i()];
                        let r = &c.ranks[0];
                        json!({"id": c.id, "name": c.name, "desc": c.desc, "title": r.title, "pay": r.pay, "hours": r.hours, "days": r.days, "suits": r1(x)})
                    })
                    .collect();
                Ok(json!(l))
            }
            "decisions" => Ok(json!(self.decisions.iter().map(|x| x.json()).collect::<Vec<_>>())),
            "family" => self.q_family(num("id")),
            "notices" => Ok(json!(self.notices)),
            "observe" => self.observe(d, num("person")),
            "town" => Ok(self.q_town(d)),
            "news" => Ok(self.q_news(num("since"))),
            "parties" => Ok(self.q_parties(d)),
            "clubs" => Ok(self.q_clubs(d, q["person"].as_u64().unwrap_or(0) as u32)),
            "ambitions" => self.q_ambitions(d, num("person")),
            "works" => Ok(self.q_works(num("person"), num("home"))),
            "collection" => self.q_collection(d, num("person")),
            "lot_traits" => Ok(self.q_lot_traits(d)),
            "contacts" => self.q_contacts(d, num("person")),
            "venue" => {
                let l = self.lot(num("lot")).ok_or("There is no such lot")?;
                if l.kind == "home" {
                    return Err(format!("{} is a home", l.name));
                }
                Ok(self.q_venue(d, num("lot"), true))
            }
            "casts" => Ok(self.q_casts(d)),
            "blueprints" => Ok(self.q_blueprints(d)),
            "export_household" => self.export_household(d, num("home")),
            "export_lot" => self.export_lot(d, num("lot")),
            "undo" => Ok({
                let (undo, redo) = self.undo_steps();
                json!({"undo": undo, "redo": redo})
            }),
            "counters" => Ok(json!(self.count)),
            other => Err(format!(
                "There is no query \"{other}\". Known: static, world, home, person, object, menu, fit, jobs, family, notices, observe, town, venue, news, parties, contacts, casts, blueprints, export_household, export_lot, undo, counters"
            )),
        }
    }

    /// Walls, floors and placements; `lot` 0 = all of them.
    fn q_static(&self, d: &Defs, lot: u32) -> Value {
        let lots: Vec<Value> = self.lots.iter().filter(|l| lot == 0 || l.id == lot).map(|l| {
            let mut v = json!(l);
            if let Some(x) = self.venue_of(d, l.id) {
                v["open"] = json!(self.is_open(d, l.id));
                v["hours"] = json!(x.hours);
            } else {
                v["traits"] = json!(l.traits);
                v["for_rent"] = json!(self.home_on(l.id).is_none());
            }
            v
        }).collect();
        let objects: Vec<Value> = self
            .objects
            .iter()
            .filter(|o| lot == 0 || o.lot == lot)
            .map(|o| {
                json!({"id": o.id, "def": o.def, "lot": o.lot, "level": o.level, "x": o.x, "z": o.z, "y": o.y, "rot": o.rot,
                    "swatch": o.swatch, "parent": o.parent, "label": o.label})
            })
            .collect();
        json!({"rev": self.rev, "name": self.name, "lots": lots, "objects": objects, "street": self.street})
    }

    fn q_world(&self) -> Value {
        let homes: Vec<Value> = self
            .homes
            .iter()
            .map(|h| json!({"id": h.id, "name": h.name, "lot": h.lot, "members": h.members, "funds": h.funds}))
            .collect();
        let people: Vec<Value> = self
            .people
            .iter()
            .map(|p| {
                json!({"id": p.id, "first": p.first, "last": p.last, "pronoun": p.pronoun, "stage": p.stage.id(), "home": p.home,
                    "dead": p.dead, "appearance": p.appearance, "parents": p.parents, "partner": p.partner, "regular": p.regular.is_some()})
            })
            .collect();
        json!({"name": self.name, "tick": self.tick, "day": day(self.tick), "weekday": DAY_NAMES[weekday(self.tick)],
            "clock": hhmm(self.tick), "season": SEASONS[season(self.tick)], "rev": self.rev, "settings": self.settings,
            "homes": homes, "people": people})
    }

    fn q_home(&self, d: &Defs, id: u32) -> Result<Value, String> {
        let h = self.homes.get(id).ok_or("There is no such household")?;
        Ok(json!({"id": h.id, "name": h.name, "lot": h.lot, "members": h.members, "funds": h.funds, "bills": h.bills, "debt": h.debt,
            "power": h.power, "water": h.water, "autonomy": h.autonomy, "pantry": h.pantry,
            "guests": self.people.iter().filter(|p| h.lot != 0 && p.home != h.id && p.guest.as_ref().is_some_and(|g| g.lot == h.lot && g.state >= 1)).map(|p| p.id).collect::<Vec<_>>(), "value": self.property_value(d, h.lot),
            "ledger": h.ledger.iter().rev().map(|l| json!({"t": l.0, "amount": l.1, "why": l.2})).collect::<Vec<_>>()}))
    }

    /// "cooking dinner", "talking to Ines", "at work"...
    pub fn doing(&self, d: &Defs, pid: u32) -> String {
        let p = self.p(pid);
        if p.out {
            let school = p.job.as_ref().is_some_and(|j| d.careers[j.career.i()].kind == "school");
            return match p.job.as_ref().is_some_and(|j| j.until != 0) {
                true if school => "at school".into(),
                true => "at work".into(),
                false => "out".into(),
            };
        }
        // On the way to another lot it matters where to; there, where they are.
        let on_way = p.walk.as_ref().and_then(|w| w.path.last()).map(|x| x.lot).filter(|l| *l != p.lot && *l != 0);
        let home = self.home_lot(pid);
        let line = self.doing_here(d, pid);
        if let Some(to) = on_way.filter(|to| *to != home) {
            return match p.action.as_ref().map(|a| (a, d.act(a.order.act))) {
                Some((a, it)) if it.activity == d.k.work || it.activity == d.k.school || !a.caption.is_empty() => line,
                _ => self.going_to(d, to),
            };
        }
        if on_way.is_none() && p.lot != 0 && p.lot != home && !line.contains(" at ") && !line.contains(" to work") && self.venue_of(d, p.lot).is_some() {
            return format!("{line} {} {}", if self.lot(p.lot).unwrap().kind == "park" { "on" } else { "at" }, self.place_name(d, p.lot));
        }
        line
    }

    fn doing_here(&self, d: &Defs, pid: u32) -> String {
        let p = self.p(pid);
        let talk = || {
            let c = self.convs.get(p.conv)?;
            let l: Vec<&str> = c.members.iter().filter(|m| m.id != pid).map(|m| self.p(m.id).first.as_str()).collect();
            Some(format!("talking to {}", l.join(" and ")))
        };
        match &p.action {
            Some(a) => {
                let it = d.act(a.order.act);
                if self.is_talk(d, a.order.act) {
                    return talk().unwrap_or(it.doing.clone());
                }
                let doing = if a.caption.is_empty() { &it.doing } else { &a.caption };
                match talk() {
                    Some(t) => format!("{doing} and {t}"),
                    None => doing.clone(),
                }
            }
            None => talk().unwrap_or(
                match (p.walk.is_some(), p.posture) {
                    (true, _) => "taking a stroll",
                    (_, Posture::Lie) if p.stage == Stage::Baby => "studying the ceiling",
                    (_, Posture::Lie) => "lying down",
                    (_, Posture::Sit) => "sitting for a moment",
                    _ => "standing about",
                }
                .into(),
            ),
        }
    }

    fn order_json(&self, d: &Defs, o: &Order) -> Value {
        let it = d.act(o.act);
        // "Go to the café" instead of "Go somewhere".
        let place = o.choice.parse::<u32>().ok().filter(|_| it.id == "go_out").or_else(|| self.lots.iter().find(|l| l.kind == o.choice && l.kind != "home" && it.id == "go_out").map(|l| l.id));
        let name = place.map(|l| self.going_to(d, l).replacen("going", "Go", 1)).unwrap_or(it.name.clone());
        json!({"id": o.id, "act": it.id, "name": name, "icon": it.icon, "by": o.source, "target": o.target.id(), "on": self.target_name(d, o.target)})
    }

    fn q_person(&self, d: &Defs, pid: u32) -> Result<Value, String> {
        let p = self.people.get(pid).ok_or("There is no such person")?;
        let needs: serde_json::Map<String, Value> = NEEDS.iter().map(|n| (n.id().to_string(), json!(r1(p.needs[n.i()])))).collect();
        let moodlets: Vec<Value> = p
            .buffs
            .iter()
            .map(|b| {
                let def = &d.moodlets[b.def.i()];
                json!({"id": def.id, "name": self.buff_name(d, b.def, &b.what), "mood": d.moods[def.mood.i()].id, "strength": r1(b.n), "icon": def.icon,
                    "why": self.buff_text(d, pid, b.def, b.who, &b.what),
                    "left": if b.until == 0 { Value::Null } else { json!((b.until.saturating_sub(self.tick)) / TICKS_PER_MIN) }})
            })
            .collect();
        let skills: Vec<Value> = d
            .skills
            .iter()
            .enumerate()
            .filter(|(i, _)| p.skills.get(*i).copied().unwrap_or(0.0) > 0.0)
            .map(|(i, s)| {
                let m = p.skills[i];
                let l = level_of(m) as usize;
                let lo = if l == 0 { 0.0 } else { LEVELS[l - 1] };
                let part = if l >= 10 { 1.0 } else { (m - lo) / (LEVELS[l] - lo) };
                json!({"id": s.id, "name": s.name, "level": l, "progress": (part * 100.0).round() / 100.0,
                    "next": s.unlocks.get(l), "unlocked": s.unlocks.iter().take(l).collect::<Vec<_>>()})
            })
            .collect();
        let job = p.job.as_ref().map(|j| {
            let c = &d.careers[j.career.i()];
            let r = self.rank(d, j);
            let needs: Vec<Value> = r
                .needs
                .iter()
                .map(|(s, l)| json!({"skill": d.skills[s.i()].name, "level": l, "have": p.skill(*s)}))
                .collect();
            json!({"career": c.id, "name": c.name, "kind": c.kind, "title": r.title, "rank": j.rank + 1, "ranks": c.ranks.len(), "pay": r.pay,
                "hours": self.hours_of(d, j).0, "days": self.hours_of(d, j).1, "performance": r1(j.performance), "best_mood": d.moods[c.mood.i()].name,
                "task": {"text": c.task.text, "done": r1(j.task.min(c.task.minutes)), "of": c.task.minutes},
                "free_today": j.until == 0 && j.last_day == day(self.tick) && (j.came == 0 || day(j.came) != day(self.tick)) && self.hours_of(d, j).1.contains(&weekday(self.tick)),
                "next_title": c.ranks.get(j.rank + 1).map(|r| r.title.clone()), "needs": needs, "at_work": j.until != 0,
                "days_off": j.leave, "homework": r1(j.homework), "warnings": j.warnings})
        });
        let ties: Vec<Value> = self
            .rels
            .iter()
            .filter(|r| r.a == pid || r.b == pid)
            .filter_map(|r| {
                let q = self.people.get(if r.a == pid { r.b } else { r.a })?;
                Some(json!({"id": q.id, "name": q.name(), "label": self.label(pid, q.id), "friend": r1(r.friend), "romance": r1(r.romance),
                    "bond": r.bond, "dead": q.dead,
                    "feelings": r.feelings.iter().map(|f| json!({"id": d.feelings[f.def.i()].id, "name": d.feelings[f.def.i()].name, "mine": f.of == pid, "why": f.cause, "left": r1(f.until.saturating_sub(self.tick) as f32 / TICKS_PER_DAY as f32)})).collect::<Vec<_>>()}))
            })
            .collect();
        let conv = self.convs.get(p.conv).map(|c| {
            json!({"id": c.id, "tone": crate::talk::tone_label(&c.tone), "with": c.members.iter().map(|m| m.id).filter(|m| *m != pid).collect::<Vec<_>>()})
        });
        let mood = &d.moods[p.mood.i()];
        Ok(json!({
            "id": p.id, "first": p.first, "last": p.last, "pronoun": p.pronoun, "home": p.home, "stage": p.stage.id(),
            "stage_name": d.stages[p.stage as usize].name, "age": p.age, "days_in_stage": d.stages[p.stage as usize].days,
            "dead": p.dead, "cause": p.cause, "regular": p.regular.is_some(), "appearance": p.appearance, "outfit": p.outfit, "out": p.out, "lot": p.lot,
            "traits": p.traits.iter().map(|t| { let t = &d.traits[t.i()]; json!({"id": t.id, "name": t.name, "desc": t.desc}) }).collect::<Vec<_>>(),
            "needs": needs, "mood": {"id": mood.id, "name": mood.name, "strength": p.ms, "color": mood.color}, "moodlets": moodlets,
            "skills": skills, "job": job, "sparks": p.sparks,
            "ambition": self.step_of(d, pid).map(|s| { let l = p.lives.last().unwrap(); let a = &d.ambitions[l.def.i()]; json!({"id": a.id, "name": a.name, "step": s.name}) }),
            "wants": p.wants.iter().map(|w| { let x = &d.wants[w.def.i()]; json!({"id": x.id, "text": x.text, "why": if matches!(&x.goal, Goal::Learn { skill } if self.work_asks(d, pid, *skill)) { "The next step at work asks for it." } else { "" }, "sparks": x.sparks.max(10), "pinned": w.pinned, "got": w.got}) }).collect::<Vec<_>>(),
            "ties": ties, "partner": p.partner, "parents": p.parents, "children": p.children,
            "due_in": if p.due > self.tick { json!((p.due - self.tick) / TICKS_PER_HOUR) } else { Value::Null },
            "diary": p.diary.iter().rev().map(|e| json!({"t": e.t, "day": day(e.t), "clock": hhmm(e.t), "weight": e.w, "text": e.text})).collect::<Vec<_>>(),
            "doing": if p.dead { "resting".into() } else { self.doing(d, pid) },
            "now": p.action.as_ref().map(|a| self.order_json(d, &a.order)),
            "queue": p.queue.iter().map(|o| self.order_json(d, o)).collect::<Vec<_>>(),
            "fears": self.fears_json(d, pid), "conversation": conv, "autonomy": self.autonomy_of(pid), "minded": p.minded,
            "guest": p.guest.as_ref().map(|g| json!({"lot": g.lot, "host": g.host, "until": g.until, "stay": g.night})),
            "party": p.party, "birthday": p.cake, "dying": if p.dying != 0 { json!(p.dying) } else { Value::Null },
            "retired": p.pension > 0, "pension": p.pension, "adopting": p.adopting, "gone": p.gone,
            "exes": self.rels.iter().filter(|r| r.bond == crate::state::Bond::Ex && (r.a == pid || r.b == pid)).map(|r| if r.a == pid { r.b } else { r.a }).collect::<Vec<_>>(),
            "pieces": p.pieces.iter().map(|x| json!({"kind": x.kind, "progress": (x.progress * 100.0).round() / 100.0})).collect::<Vec<_>>(),
        }))
    }

    fn q_object(&self, d: &Defs, id: u32) -> Result<Value, String> {
        let o = self.objects.get(id).ok_or("There is no such object")?;
        let def = d.obj(o.def);
        let name = |p: &u32| self.people.get(*p).map(|p| p.first.clone());
        let items: Vec<Value> = self
            .items
            .iter()
            .filter(|i| matches!(i.loc, ItemLoc::On(x, _, _) | ItemLoc::In(x) if x == id))
            .map(|i| {
                let r = d.recipes.get(i.recipe.i()).map(|r| r.name.clone());
                json!({"id": i.id, "def": i.def, "name": r.unwrap_or(d.item(i.def).name.clone()), "quality": r1(i.quality), "inside": matches!(i.loc, ItemLoc::In(_)),
                    "spoils_in": if i.spoils > self.tick { json!((i.spoils - self.tick) / TICKS_PER_HOUR) } else { Value::Null }})
            })
            .collect();
        Ok(json!({"id": id, "def": def.id, "name": def.name, "desc": def.desc, "swatch": o.swatch, "swatches": def.swatches, "dirt": o.dirt.round(),
            "broken": o.broken, "wear": r1(o.wear), "state": o.state, "label": o.label, "plant": self.bed_json(d, o), "upgrades": self.upgrades(d, o).map(|u| json!({"id": u.id, "name": u.name, "desc": u.desc})).collect::<Vec<_>>(), "work": self.works.iter().find(|w| w.object == id).map(|w| self.work_json(w)), "sell": self.sell_price(d, o),
            "owners": o.owners.iter().filter_map(name).collect::<Vec<_>>(), "users": o.used.iter().filter(|u| **u != 0).filter_map(name).collect::<Vec<_>>(),
            "items": items, "problem": self.usable(d, o).err()}))
    }

    /// What `pid` could do with a target. Disabled lines carry the reason.
    fn q_menu(&self, d: &Defs, pid: u32, t: Target) -> Result<Value, String> {
        self.alive(pid)?;
        let mut acts: Vec<ActKey> = vec![];
        match t {
            Target::Object(o) => {
                let o = self.objects.get(o).ok_or("It is gone")?;
                for t in &d.obj(o.def).tags {
                    acts.extend(d.by_tag[t.i()].iter().filter(|a| matches!(d.act(**a).on, On::Tag(_))));
                }
                if o.broken {
                    acts.extend(&d.on_broken);
                }
            }
            Target::Item(i) => {
                let i = self.items.get(i).ok_or("It is gone")?;
                for t in &d.item(i.def).tags {
                    acts.extend(d.by_tag[t.i()].iter().filter(|a| matches!(d.act(**a).on, On::Item(_))));
                }
            }
            Target::Person(q) => {
                self.people.get(q).ok_or("There is no such person")?;
                acts.extend(&d.on_person);
            }
            Target::None => acts.extend(&d.on_me),
        }
        let mut seen = std::collections::BTreeSet::new();
        acts.retain(|a| seen.insert(*a));
        let stage = self.p(pid).stage;
        let mut out = vec![];
        for a in acts {
            let it = d.act(a);
            if it.hidden || !it.ages.contains(&stage) {
                continue;
            }
            let mut why = self.available(d, pid, a, t).err();
            if why.is_some() && it.when.iter().any(|c| matches!(c.kind, CondKind::GhostHere {} | CondKind::Found { .. }) && !self.met(d, pid, t, &c.kind)) {
                continue;
            }
            // Taken just now: the order can stand in line.
            let after = why.take_if(|w| World::just_taken(w));
            let mut line = json!({"id": it.id, "name": it.name, "desc": it.desc, "icon": it.icon, "enabled": why.is_none(), "why": why});
            if let Some(w) = after {
                line["hint"] = json!(format!("{w}; they will wait"));
            }
            if let Some(kind) = it.choices.strip_prefix("recipe:") {
                let lv = self.p(pid).skill(d.skill("cooking"));
                let funds = self.home_of(pid).map(|h| h.funds).unwrap_or(0);
                line["choices"] = d
                    .recipes
                    .iter()
                    .filter(|r| r.kind == kind)
                    .map(|r| {
                        let why = if r.level > lv {
                            Some(format!("Needs cooking level {}", r.level))
                        } else if r.cost > funds {
                            Some("There is no money for that".to_string())
                        } else {
                            None
                        };
                        json!({"id": r.id, "name": r.name, "desc": r.desc, "cost": r.cost, "enabled": why.is_none(), "why": why})
                    })
                    .collect::<Vec<_>>()
                    .into();
            }
            if it.choices == "upgrade" {
                line["choices"] = self
                    .upgrade_choices(d, pid, t.id())
                    .into_iter()
                    .map(|(i, why)| json!({"id": d.upgrades[i].id, "name": d.upgrades[i].name, "desc": d.upgrades[i].desc, "enabled": why.is_none(), "why": why}))
                    .collect::<Vec<_>>()
                    .into();
            }
            if it.choices == "crop" {
                line["choices"] = self
                    .crops(d, pid)
                    .into_iter()
                    .map(|(k, why)| {
                        let f = &d.finds[k.i()];
                        json!({"id": f.id, "name": f.name, "desc": f.desc, "days": f.days, "enabled": why.is_none(), "why": why})
                    })
                    .collect::<Vec<_>>()
                    .into();
            }
            if it.choices == "venue" {
                let here = self.p(pid).lot;
                line["choices"] = self
                    .lots
                    .iter()
                    .filter(|l| l.kind != "home" && l.id != here)
                    .map(|l| {
                        let open = self.is_open(d, l.id);
                        json!({"id": l.id.to_string(), "name": l.name, "desc": d.venue(&l.kind).map(|v| v.name.clone()), "enabled": open, "why": if open { None } else { Some("It is closed") }})
                    })
                    .collect::<Vec<_>>()
                    .into();
            }
            if it.choices == "menu" {
                let funds = self.home_of(pid).map(|h| h.funds).unwrap_or(0);
                line["choices"] = self
                    .venue_of(d, self.objects.get(t.id()).map(|o| o.lot).unwrap_or(0))
                    .map(|v| {
                        v.menu
                            .iter()
                            .map(|m| json!({"id": m.id, "name": m.name, "cost": m.price, "enabled": m.price <= funds, "why": if m.price <= funds { None } else { Some("There is no money for that") }}))
                            .collect::<Vec<_>>()
                    })
                    .unwrap_or_default()
                    .into();
            }
            if it.choices == "career" {
                line["choices"] = self
                    .job_offers(d, pid)
                    .into_iter()
                    .map(|(c, _)| {
                        let c = &d.careers[c.i()];
                        json!({"id": c.id, "name": c.name, "desc": c.desc, "pay": c.ranks[0].pay, "enabled": true, "why": null})
                    })
                    .collect::<Vec<_>>()
                    .into();
            }
            out.push(line);
        }
        let mut socials = vec![];
        if let Target::Person(q) = t {
            let o = self.p(q);
            let (p, conv) = (self.p(pid), self.p(pid).conv);
            for (i, s) in d.socials.iter().enumerate() {
                if !s.ages.contains(&p.stage) || !s.to.contains(&o.stage) {
                    continue;
                }
                let mut why = self.unmet(d, pid, t, &s.when);
                if why.is_none() && (o.out || o.asleep || o.dead) {
                    why = Some(format!("{} is {}", o.first, if o.asleep { "asleep" } else { "not here" }));
                }
                let c = self.chance_of(d, conv, pid, q, SocialKey(i as u16));
                let hint = match c {
                    c if c > 0.75 => "sure",
                    c if c > 0.5 => "likely",
                    c if c > 0.28 => "risky",
                    _ => "unlikely",
                };
                socials.push(json!({"id": s.id, "name": s.name, "desc": s.desc, "tone": s.tone, "icon": s.icon, "enabled": why.is_none(), "why": why, "hint": hint}));
            }
        }
        Ok(json!({"title": match t { Target::None => self.p(pid).first.clone(), t => self.target_name(d, t) }, "actions": out, "socials": socials}))
    }

    /// The tree around a person: ancestors and descendants, everybody by permanent id.
    fn q_family(&self, id: u32) -> Result<Value, String> {
        self.people.get(id).ok_or("There is no such person")?;
        let mut all = std::collections::BTreeSet::from([id]);
        let mut todo = vec![id];
        while let Some(x) = todo.pop() {
            let Some(p) = self.people.get(x) else { continue };
            let exes = self.rels.iter().filter(|r| r.kissed && (r.a == x || r.b == x) && r.bond != crate::state::Bond::None);
            let couple: Vec<u32> = exes.map(|r| if r.a == x { r.b } else { r.a }).filter(|q| p.partner == *q).collect();
            for q in p.parents.iter().chain(&p.children).chain(&couple) {
                if all.insert(*q) {
                    todo.push(*q);
                }
            }
        }
        let people: Vec<Value> = all
            .iter()
            .filter_map(|i| self.people.get(*i))
            .map(|p| {
                json!({"id": p.id, "name": p.name(), "pronoun": p.pronoun, "stage": p.stage.id(), "dead": p.dead, "parents": p.parents,
                    "children": p.children, "partner": p.partner, "is": if p.id == id { "self".into() } else { self.label(id, p.id) }})
            })
            .collect();
        Ok(json!({"person": id, "people": people}))
    }
}
