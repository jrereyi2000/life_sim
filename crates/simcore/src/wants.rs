//! Small wishes: up to three per person, noticed as they come true, paid in sparks.
use crate::defs::*;
use crate::keys::*;
use crate::person::*;
use crate::state::World;
use serde_json::json;

const WANTS: usize = 3;

impl World {
    /// Fill empty wish places. Called now and then.
    pub fn new_wants(&mut self, d: &Defs, pid: u32) {
        let t = self.tick;
        let p = self.p(pid);
        if p.dead || p.out || p.asleep || p.stage <= Stage::Toddler {
            return;
        }
        // Old unpinned wishes fade.
        self.pm(pid).wants.retain(|w| w.pinned || t - w.since < 3 * 14_400);
        if self.p(pid).wants.len() >= WANTS {
            return;
        }
        let p = self.p(pid);
        let mut w = vec![0.0; d.wants.len()];
        for (i, def) in d.wants.iter().enumerate() {
            let k = WantKey(i as u16);
            if p.wants.iter().any(|x| x.def == k) || !self.all_met(d, pid, Target::None, &def.when) {
                continue;
            }
            if let Goal::Promotion = def.goal {
                if p.job.is_none() {
                    continue;
                }
            }
            let mut x = def.weight;
            match &def.goal {
                // What the next step at work asks for comes to mind first.
                Goal::Learn { skill } if !skill.is_none() && self.work_asks(d, pid, *skill) => x = x.max(0.5) * 4.0,
                Goal::Party { party, .. } if party == "date" => {
                    // Love that has gone quiet, or has not begun to speak.
                    x *= match p.partner {
                        0 if self.rels.iter().any(|r| (r.a == pid || r.b == pid) && r.romance > 15.0) => 4.0,
                        0 => 0.0,
                        q if self.romance(pid, q) < 50.0 => 6.0,
                        _ => 1.0,
                    }
                }
                _ => {}
            }
            for tr in &p.traits {
                x *= def.traits.get(tr).copied().unwrap_or(1.0);
            }
            w[i] = x;
        }
        if let Some(i) = self.rng.weighted(&w) {
            self.pm(pid).wants.push(Want { def: WantKey(i as u16), got: 0, who: 0, pinned: false, since: t });
            self.event(json!({"t": t, "k": "want", "who": pid, "id": d.wants[i].id, "text": d.wants[i].text}));
        }
    }

    /// Does the next step in the career need more of this skill?
    pub fn work_asks(&self, d: &Defs, pid: u32, skill: SkillKey) -> bool {
        let p = self.p(pid);
        p.job.as_ref().is_some_and(|j| self.rank(d, j).needs.iter().any(|(s, l)| *s == skill && p.skill(*s) < *l))
    }

    /// Add progress to every wish the test accepts.
    fn advance(&mut self, d: &Defs, pid: u32, test: impl Fn(&Goal) -> Option<u32>) {
        if self.people.get(pid).is_none_or(|p| p.dead) {
            return;
        }
        self.ambition_count(d, pid, &test);
        self.fear_count(d, pid, &test);
        let p = self.pm(pid);
        if p.wants.is_empty() {
            return;
        }
        let mut won = vec![];
        for w in &mut p.wants {
            let def = &d.wants[w.def.i()];
            if let Some(n) = test(&def.goal) {
                w.got += n;
                if w.got >= def.goal.need() {
                    won.push(w.def);
                }
            }
        }
        p.wants.retain(|w| !won.contains(&w.def));
        for k in won {
            let def = &d.wants[k.i()];
            let pay = def.sparks.max(10);
            self.pm(pid).sparks += pay;
            self.event(json!({"t": self.tick, "k": "want_done", "who": pid, "id": def.id, "text": def.text, "sparks": pay}));
            self.buff(d, pid, d.buff("wish_granted"), 0, &def.text.to_lowercase());
        }
    }

    pub fn want_done(&mut self, d: &Defs, pid: u32, act: ActKey, activity: ActivityKey) {
        self.advance(d, pid, |g| match g {
            Goal::Do { interaction, activity: a, .. } => (*interaction == act || *a == activity).then_some(1),
            _ => None,
        });
    }
    pub fn want_said(&mut self, d: &Defs, pid: u32, s: SocialKey, tone: &str, landed: bool, _to: u32) {
        if !landed {
            return;
        }
        self.advance(d, pid, |g| match g {
            Goal::Say { tone: t, social, .. } => (*social == s || (social.is_none() && t == tone)).then_some(1),
            _ => None,
        });
    }
    pub fn want_learn(&mut self, d: &Defs, pid: u32, s: SkillKey) {
        self.advance(d, pid, |g| match g {
            Goal::Learn { skill } => (skill.is_none() || *skill == s).then_some(1),
            _ => None,
        });
    }
    pub fn want_mood(&mut self, d: &Defs, pid: u32, m: MoodKey) {
        self.advance(d, pid, |g| matches!(g, Goal::Mood { mood } if *mood == m).then_some(1));
    }
    pub fn want_friend(&mut self, d: &Defs, pid: u32, f: f32) {
        self.advance(d, pid, |g| matches!(g, Goal::Befriend { value } if f >= *value).then_some(1));
    }
    pub fn want_earn(&mut self, d: &Defs, pid: u32, amount: i32) {
        self.advance(d, pid, |g| matches!(g, Goal::Earn { .. }).then_some(amount.max(0) as u32));
    }
    pub fn want_promo(&mut self, d: &Defs, pid: u32) {
        self.advance(d, pid, |g| matches!(g, Goal::Promotion).then_some(1));
    }
    pub fn want_own(&mut self, d: &Defs, home: u32, obj: ObjKey) {
        let Some(h) = self.homes.get(home) else { return };
        for m in h.members.clone() {
            self.advance(d, m, |g| matches!(g, Goal::Own { tag } if d.obj(obj).has(*tag)).then_some(1));
        }
    }

    pub fn want_made(&mut self, d: &Defs, pid: u32, kind: &str, q: f32) {
        self.advance(d, pid, |g| matches!(g, Goal::Make { piece, quality, .. } if piece == kind && q >= *quality).then_some(1));
    }
    pub fn want_party(&mut self, d: &Defs, pid: u32, kind: &str, t: u8) {
        self.advance(d, pid, |g| matches!(g, Goal::Party { party, tier } if (party.is_empty() || party == kind) && t >= *tier).then_some(1));
    }

    /// How much a wish or a life's ambition leans towards this interaction. Used by the wits.
    pub fn wished(&self, d: &Defs, pid: u32, act: ActKey, activity: ActivityKey) -> f32 {
        let it = d.act(act);
        let sk = it.auto.as_ref().map(|a| a.skill).unwrap_or_default();
        let fits = |g: &Goal| match g {
            Goal::Do { interaction, activity: a, .. } => *interaction == act || *a == activity,
            Goal::Level { skill, .. } => *skill == sk && !sk.is_none(),
            Goal::Make { piece, .. } => it.piece == *piece,
            Goal::Collect { what, .. } => match what.as_str() {
                "fish" => activity == d.activity("fish"),
                "crop" => activity == d.activity("garden"),
                _ => it.id == "search_ground",
            },
            _ => false,
        };
        let mut x = 1.0;
        if self.p(pid).wants.iter().any(|w| fits(&d.wants[w.def.i()].goal)) {
            x *= 1.35;
        }
        if self.open_goals(d, pid).any(fits) {
            x *= 2.2;
        }
        x
    }
}
