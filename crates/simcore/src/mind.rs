//! The door for outside minds: a person's view of the world as JSON, and three verbs to answer with.
use crate::clock::*;
use crate::defs::*;
use crate::keys::*;
use crate::person::*;
use crate::state::World;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "do", rename_all = "snake_case", deny_unknown_fields)]
pub enum MindAct {
    /// One of the ids listed under "options" in the observation.
    Option { id: String },
    /// Speak to somebody; `social` is the kind of thing said (default "small_talk"), `line` the words.
    Say { to: u32, #[serde(default)] social: String, #[serde(default)] line: String },
    Cancel {},
}

/// "sleep@o14": interaction, then o(bject), i(tem), p(erson) and an id; nothing after @ for oneself.
pub fn option_id(d: &Defs, act: ActKey, t: Target) -> String {
    let a = &d.act(act).id;
    match t {
        Target::None => format!("{a}@"),
        Target::Object(i) => format!("{a}@o{i}"),
        Target::Item(i) => format!("{a}@i{i}"),
        Target::Person(i) => format!("{a}@p{i}"),
    }
}
pub fn read_option(d: &Defs, s: &str) -> Option<(ActKey, Target)> {
    let (a, t) = s.split_once('@')?;
    let act = d.act_named(a)?;
    if t.is_empty() {
        return Some((act, Target::None));
    }
    let id: u32 = t.get(1..)?.parse().ok()?;
    Some((
        act,
        match &t[..1] {
            "o" => Target::Object(id),
            "i" => Target::Item(id),
            "p" => Target::Person(id),
            _ => return None,
        },
    ))
}

impl World {
    /// What a target is called, for people reading a list.
    pub fn target_name(&self, d: &Defs, t: Target) -> String {
        match t {
            Target::None => String::new(),
            Target::Object(o) => self.objects.get(o).map(|o| d.obj(o.def).name.clone()).unwrap_or_default(),
            Target::Item(i) => self.items.get(i).map(|i| d.item(i.def).name.clone()).unwrap_or_default(),
            Target::Person(p) => self.people.get(p).map(|p| p.first.clone()).unwrap_or_default(),
        }
    }

    /// Everything this person knows and could do now.
    pub fn observe(&self, d: &Defs, pid: u32) -> Result<Value, String> {
        let p = self.alive(pid)?;
        let needs: serde_json::Map<String, Value> =
            NEEDS.iter().map(|n| (n.id().to_string(), json!(p.needs[n.i()].round()))).collect();
        let moodlets: Vec<Value> = p
            .buffs
            .iter()
            .map(|b| json!({"name": self.buff_name(d, b.def, &b.what), "why": self.buff_text(d, pid, b.def, b.who, &b.what)}))
            .collect();
        let known: Vec<Value> = self
            .rels
            .iter()
            .filter(|r| r.a == pid || r.b == pid)
            .filter_map(|r| {
                let q = self.people.get(if r.a == pid { r.b } else { r.a })?;
                let feelings: Vec<&str> = r.feelings.iter().filter(|f| f.of == pid).map(|f| f.cause.as_str()).collect();
                Some(json!({"id": q.id, "name": q.name(), "is": self.label(pid, q.id), "friend": r.friend.round(),
                    "romance": r.romance.round(), "feelings": feelings, "dead": q.dead}))
            })
            .collect();
        let here: Vec<Value> = self
            .others_here(pid)
            .into_iter()
            .map(|q| {
                let o = self.p(q);
                json!({"id": q, "name": o.first, "doing": self.doing(d, q), "mood": d.moods[o.mood.i()].id,
                    "same_room": self.person_room(q) == self.person_room(pid)})
            })
            .collect();
        let options: Vec<Value> = if p.out {
            vec![]
        } else {
            let mut l = self.offers(d, pid, 40);
            l.retain(|o| self.available(d, pid, o.act, o.target).is_ok());
            l.truncate(24);
            l.iter()
                .map(|o| {
                    json!({"id": option_id(d, o.act, o.target), "what": d.act(o.act).name, "on": self.target_name(d, o.target),
                        "score": (o.score * 100.0).round() / 100.0})
                })
                .collect()
        };
        let mut socials = vec![];
        for q in self.others_here(pid) {
            if self.can_talk(d, q) {
                let l: Vec<&str> = d
                    .socials
                    .iter()
                    .filter(|s| s.ages.contains(&p.stage) && s.to.contains(&self.p(q).stage))
                    .filter(|s| self.all_met(d, pid, Target::Person(q), &s.when))
                    .map(|s| s.id.as_str())
                    .collect();
                socials.push(json!({"to": q, "name": self.p(q).first, "socials": l}));
            }
        }
        Ok(json!({
            "id": pid, "name": p.name(), "pronoun": p.pronoun, "stage": p.stage.id(),
            "traits": p.traits.iter().map(|t| json!({"name": d.traits[t.i()].name, "desc": d.traits[t.i()].desc})).collect::<Vec<_>>(),
            "time": {"day": DAY_NAMES[weekday(self.tick)], "clock": hhmm(self.tick), "season": SEASONS[season(self.tick)]},
            "needs": needs,
            "mood": {"is": d.moods[p.mood.i()].id, "strength": p.ms, "because": moodlets},
            "job": p.job.as_ref().map(|j| { let r = self.rank(d, j); json!({"title": r.title, "career": d.careers[j.career.i()].name, "hours": self.hours_of(d, j).0}) }),
            "money": self.home_of(pid).map(|h| h.funds), "away": p.out,
            "wishes": p.wants.iter().map(|w| d.wants[w.def.i()].text.clone()).collect::<Vec<_>>(),
            "diary": p.diary.iter().rev().take(12).map(|e| json!({"day": day(e.t), "text": e.text})).collect::<Vec<_>>(),
            "people": known, "here": here, "doing": self.doing(d, pid),
            "queue": p.queue.iter().map(|o| d.act(o.act).name.clone()).collect::<Vec<_>>(),
            "talking": p.conv != 0,
            "options": options, "say": socials,
        }))
    }

    /// Commands from an attached mind: checked exactly like the player's.
    pub fn mind_act(&mut self, d: &Defs, pid: u32, act: MindAct) -> Result<Value, String> {
        if !self.alive(pid)?.minded {
            return Err("No mind is attached to this person".into());
        }
        match act {
            MindAct::Option { id } => {
                let (act, target) = read_option(d, &id).ok_or(format!("There is no option \"{id}\""))?;
                if d.act(act).hidden {
                    return Err("That is not up to them".into());
                }
                if !self.offers(d, pid, 400).iter().any(|o| o.act == act && o.target == target) {
                    self.allowed(d, pid, act, target)?;
                    if !self.fits(d, act, target) {
                        return Err("That does not work on that".into());
                    }
                }
                let o = Order { act, target, source: Source::Mind, ..Default::default() };
                Ok(json!({"order": self.enqueue(d, pid, o, false)?}))
            }
            MindAct::Say { to, social, line } => {
                let id = if social.is_empty() { "small_talk" } else { &social };
                let s = SocialKey::find(&d.names, id).ok_or(format!("There is no social action called \"{id}\""))?;
                let r = self.ask_social(d, pid, to, s, Source::Mind)?;
                let line: String = line.chars().filter(|c| !c.is_control()).take(240).collect();
                self.pm(pid).line = line;
                Ok(json!({"order": r}))
            }
            MindAct::Cancel {} => {
                self.pm(pid).queue.retain(|o| o.source != Source::Mind);
                self.cancel(d, pid, 0)?;
                Ok(json!({"ok": true}))
            }
        }
    }
}
