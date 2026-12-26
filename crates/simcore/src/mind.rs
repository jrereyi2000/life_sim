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

/// How many options `observe` lists.
const OPTIONS: usize = 40;
/// What cannot be unsaid.
const WEIGHTY: [&str; 6] = ["go_steady", "propose", "marry", "try_baby", "move_in", "break_up"];
/// How long a plan may be.
const PLAN: usize = 12;

/// Words from outside as they may stand on the screen: one line, no signs that steer the text or hide in it,
/// and nothing a page could take for its own.
pub fn spoken(s: &str, most: usize) -> String {
    let hidden = |c: char| c.is_control() || matches!(c as u32, 0xAD | 0x61C | 0x180E | 0x200B..=0x200F | 0x2028..=0x202E | 0x2060..=0x206F | 0xFE00..=0xFE0F | 0xFEFF | 0xFFF9..=0xFFFB | 0xE0000..=0xE0FFF);
    let s: String = s.chars().map(|c| match c { '\n' | '\t' => ' ', '<' => '\u{2039}', '>' => '\u{203A}', c => c }).filter(|c| !hidden(*c)).collect();
    s.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(most).collect()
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

    /// The things a mind may choose from at this moment: the likeliest first, only what can really be done.
    fn mind_options(&self, d: &Defs, pid: u32) -> Vec<crate::wits::Offer> {
        if self.p(pid).out {
            return vec![];
        }
        self.offers(d, pid, 400).into_iter().filter(|o| self.available(d, pid, o.act, o.target).is_ok()).take(OPTIONS).collect()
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
        let options: Vec<Value> = self
            .mind_options(d, pid)
            .iter()
            .map(|o| {
                json!({"id": option_id(d, o.act, o.target), "what": d.act(o.act).name, "on": self.target_name(d, o.target),
                    "score": (o.score as f64 * 100.0).round() / 100.0})
            })
            .collect();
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
                // Words that change a life and cannot be taken back.
                let grave: Vec<&str> = l.iter().copied().filter(|s| d.socials.iter().any(|x| x.id == *s && WEIGHTY.contains(&x.event.as_str()))).collect();
                socials.push(json!({"to": q, "name": self.p(q).first, "socials": l, "life_changing": grave}));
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
                let (act, target) = read_option(d, &id).ok_or(format!("There is no option \"{}\"", spoken(&id, 40)))?;
                if !self.mind_options(d, pid).iter().any(|o| o.act == act && o.target == target) {
                    // A reason if there is one; else it simply is not on the list any more.
                    self.allowed(d, pid, act, target)?;
                    return Err(format!("\"{id}\" is not among the options now: observe again"));
                }
                let o = Order { act, target, source: Source::Mind, ..Default::default() };
                Ok(json!({"order": self.enqueue(d, pid, o, false)?}))
            }
            MindAct::Say { to, social, line } => {
                let id = if social.is_empty() { "small_talk" } else { &social };
                let s = SocialKey::find(&d.names, id).ok_or(format!("There is no social action called \"{}\"", spoken(id, 40)))?;
                let r = self.ask_social(d, pid, to, s, Source::Mind)?;
                self.pm(pid).line = spoken(&line, 240);
                Ok(json!({"order": r}))
            }
            MindAct::Cancel {} => {
                self.pm(pid).queue.retain(|o| o.source != Source::Mind);
                self.cancel(d, pid, 0)?;
                Ok(json!({"ok": true}))
            }
        }
    }

    /// What a mind leaves behind for the hours without it. Refused as a whole if one entry makes no sense.
    pub fn read_plan(&self, d: &Defs, pid: u32, plan: Vec<crate::command::IntentionIn>) -> Result<Vec<Intention>, String> {
        if plan.len() > PLAN {
            return Err(format!("A plan has {PLAN} entries at most, not {}", plan.len()));
        }
        plan.into_iter()
            .map(|i| {
                let known = match i.what.strip_prefix("talk:") {
                    Some(q) => q.parse().ok().and_then(|q| self.people.get(q)).is_some_and(|q| !q.dead && q.id != pid),
                    None => d.act_named(&i.what).is_some_and(|a| !d.act(a).hidden) || d.activities.iter().any(|a| a.id == i.what),
                };
                let what = spoken(&i.what, 40);
                if !known {
                    return Err(format!("A plan knows interactions, activities and talk:<person>, but not \"{what}\""));
                }
                if !(-1.0..=3.0).contains(&i.weight) {
                    return Err(format!("The weight of \"{what}\" goes from -1 to 3"));
                }
                if !(0.0..=72.0).contains(&i.hours) {
                    return Err(format!("The hours of \"{what}\" go from 0 (a day) to 72"));
                }
                let hours = if i.hours > 0.0 { i.hours } else { 24.0 };
                Ok(Intention { what: i.what, weight: i.weight, until: self.tick + (hours * 600.0) as u32 })
            })
            .collect()
    }
}
