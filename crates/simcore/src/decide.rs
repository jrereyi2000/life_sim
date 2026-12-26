//! The big things in the played household are asked, not done: moving in, vows, partings, jobs, children.
use crate::clock::*;
use crate::defs::*;
use crate::keys::*;
use crate::person::*;
use crate::state::World;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// Socials that change a life (by their `event`).
pub const LIFE: &[&str] = &["go_steady", "propose", "marry", "move_in", "try_baby", "break_up"];
const OPEN_MAX: usize = 6;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Decision {
    pub id: u32,
    /// `offer_<event>`: somebody asks; `wish_<event>`: one of ours would like to; `move_in`; `job`.
    pub kind: String,
    pub who: u32,
    pub other: u32,
    pub text: String,
    /// Id and words of each answer.
    pub options: Vec<(String, String)>,
    /// What silence means.
    pub neutral: String,
    pub t: u32,
    pub until: u32,
}

impl Decision {
    pub fn json(&self) -> Value {
        json!({"id": self.id, "kind": self.kind, "who": self.who, "other": self.other, "text": self.text, "neutral": self.neutral, "since": self.t, "until": self.until,
            "options": self.options.iter().map(|o| json!({"id": o.0, "text": o.1})).collect::<Vec<_>>()})
    }
}

fn words(l: &[(&str, &str)]) -> Vec<(String, String)> {
    l.iter().map(|x| (x.0.to_string(), x.1.to_string())).collect()
}

impl World {
    /// Does the player have the last word over this person's life?
    pub fn guarded(&self, pid: u32) -> bool {
        !self.settings.free_life_choices && self.people.get(pid).is_some_and(|p| !p.dead && self.played(p.home))
    }

    pub fn asked_lately(&self, kind: &str, who: u32, other: u32) -> bool {
        self.asked.iter().any(|a| a.0 == kind && a.1 == who && a.2 == other && a.3 > self.tick)
    }

    /// Put a question to the player. False when it is open already or was answered not long ago.
    #[allow(clippy::too_many_arguments)]
    fn put_question(&mut self, kind: &str, who: u32, other: u32, text: String, options: Vec<(String, String)>, neutral: &str, quiet_days: f32) -> bool {
        if self.decisions.len() >= OPEN_MAX || self.asked_lately(kind, who, other) || self.decisions.iter().any(|x| x.kind == kind && x.who == who && x.other == other) {
            return false;
        }
        let t = self.tick;
        let id = self.new_id();
        let x = Decision { id, kind: kind.into(), who, other, text, options, neutral: neutral.into(), t, until: t + TICKS_PER_DAY };
        self.asked.retain(|a| a.3 > t);
        self.asked.push((kind.into(), who, other, t + (quiet_days * TICKS_PER_DAY as f32) as u32));
        let mut e = x.json();
        (e["t"], e["k"]) = (json!(t), json!("decision"));
        self.event(e);
        self.decisions.push(x);
        self.count.add("decisions");
        true
    }

    /// One of ours would like to say something that cannot be unsaid.
    pub fn wish_to(&mut self, event: &str, me: u32, to: u32) {
        let (a, b) = (self.p(me).first.clone(), self.p(to).first.clone());
        let text = match event {
            "go_steady" => format!("{a} would like to ask {b} to be a couple."),
            "propose" => format!("{a} has a speech ready and would like to propose to {b}."),
            "marry" => format!("{a} would marry {b} today, without doves."),
            "move_in" => format!("{a} would like to share a front door with {b}."),
            "try_baby" => format!("{a} has been looking at very small socks and would like a child with {b}."),
            _ => format!("{a} is thinking of ending it with {b}."),
        };
        self.put_question(&format!("wish_{event}"), me, to, text, words(&[("yes", "Go ahead"), ("no", "Let it be")]), "no", 3.0);
    }

    /// Somebody asks one of ours. True when the player has to answer first.
    pub fn defer(&mut self, d: &Defs, event: &str, me: u32, to: u32, ordered: bool) -> bool {
        if !LIFE.contains(&event) || event == "break_up" || !self.guarded(to) || ordered {
            return false;
        }
        if event == "move_in" {
            self.ask_where(d, to, me);
            return true;
        }
        let (a, b) = (self.p(me).first.clone(), self.p(to).first.clone());
        let text = match event {
            "go_steady" => format!("{a} asks whether {b} would like to be a couple."),
            "propose" => format!("{a} is on one knee. Will {b} marry them?"),
            "marry" => format!("{a} wants to marry {b}, here and now."),
            _ => format!("{a} would like to have a child with {b}."),
        };
        self.put_question(&format!("offer_{event}"), to, me, text, words(&[("yes", "Yes"), ("later", "Not yet"), ("no", "No")]), "later", 2.0);
        true
    }

    /// Two want to live together: whose front door?
    pub fn ask_where(&mut self, _d: &Defs, a: u32, b: u32) {
        // `who` is ours; when both are, there is nothing to ask.
        let (who, other) = if self.guarded(a) { (a, b) } else { (b, a) };
        if self.p(who).home == self.p(other).home {
            return;
        }
        let (x, y) = (self.p(who).first.clone(), self.p(other).first.clone());
        let text = format!("{x} and {y} want to live together. Whose front door will it be?");
        let options = vec![("here".into(), format!("{y} moves in with us")), ("there".into(), format!("{x} moves in with {y}")), ("no".into(), "Two doors are fine for now".into())];
        self.put_question("move_in", who, other, text, options, "no", 2.0);
    }

    /// Adverts worth a thought. The player picks.
    pub fn ask_job(&mut self, d: &Defs, pid: u32) {
        let list = self.job_offers(d, pid);
        if list.is_empty() {
            return;
        }
        let mut options: Vec<(String, String)> = list
            .iter()
            .take(3)
            .map(|x| {
                let c = &d.careers[x.0.i()];
                (c.id.clone(), format!("{} at {}, {:.0} an hour", c.ranks[0].title, c.name, c.ranks[0].pay))
            })
            .collect();
        options.push(("no".into(), "Keep looking".into()));
        let text = format!("{} has read the adverts and circled some.", self.p(pid).first);
        self.put_question("job", pid, 0, text, options, "no", 6.0);
    }

    pub fn decide(&mut self, d: &Defs, id: u32, option: &str) -> Result<(), String> {
        let i = self.decisions.iter().position(|x| x.id == id).ok_or("There is nothing left to decide")?;
        let x = self.decisions[i].clone();
        if !x.options.iter().any(|o| o.0 == option) {
            return Err(format!("The answers are {}", x.options.iter().map(|o| o.0.as_str()).collect::<Vec<_>>().join(", ")));
        }
        let gone = |w: &World, p: u32| p != 0 && w.people.get(p).is_none_or(|p| p.dead);
        if gone(self, x.who) || gone(self, x.other) {
            self.decisions.remove(i);
            return Err("That moment has passed".into());
        }
        let event = x.kind.split_once('_').map(|e| e.1).unwrap_or("").to_string();
        let social = d.socials.iter().position(|s| s.event == event).map(|i| SocialKey(i as u16));
        if x.kind.starts_with("wish_") && option == "yes" {
            // They have to look each other in the eye for that.
            let s = social.ok_or("Nobody knows how")?;
            if self.p(x.other).lot != self.p(x.who).lot || self.p(x.other).out {
                return Err(format!("{} has to be here for that", self.p(x.other).first));
            }
            self.ask_social(d, x.who, x.other, s, Source::Player)?;
        } else if x.kind.starts_with("offer_") && option != "later" {
            let s = social.ok_or("Nobody knows how")?;
            if self.unmet(d, x.other, Target::Person(x.who), &d.socials[s.i()].when).is_some() {
                self.decisions.remove(i);
                return Err("That moment has passed".into());
            }
            self.decisions.retain(|y| y.id != id);
            self.take_effect(d, 0, x.other, x.who, s, option == "yes");
        } else if x.kind == "move_in" && option != "no" {
            let (go, stay) = if option == "here" { (x.other, x.who) } else { (x.who, x.other) };
            self.decisions.retain(|y| y.id != id);
            self.join_home(d, go, stay)?;
        } else if x.kind == "job" && option != "no" {
            let k = CareerKey::find(&d.names, option).ok_or("There is no such job")?;
            self.hire(d, x.who, k)?;
        }
        if x.kind == "job" && option == "no" {
            // "Not now" is good for a while.
            let t = self.tick + 12 * TICKS_PER_DAY;
            self.asked.iter_mut().filter(|a| a.0 == "job" && a.1 == x.who).for_each(|a| a.3 = t);
        }
        self.decisions.retain(|y| y.id != id);
        self.event(json!({"t": self.tick, "k": "decided", "id": id, "option": option}));
        Ok(())
    }

    /// Once an hour: silence is an answer after a day.
    pub fn stale_decisions(&mut self) {
        let t = self.tick;
        let old: Vec<(u32, String)> = self.decisions.iter().filter(|x| x.until <= t || [x.who, x.other].iter().any(|p| *p != 0 && self.people.get(*p).is_none_or(|p| p.dead)) || !self.played(self.p(x.who).home)).map(|x| (x.id, x.neutral.clone())).collect();
        for (id, option) in old {
            self.decisions.retain(|x| x.id != id);
            self.event(json!({"t": t, "k": "decided", "id": id, "option": option, "expired": true}));
        }
    }
}
