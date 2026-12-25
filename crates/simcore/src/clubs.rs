//! Clubs: people who like the same thing meet once a week at a public place. A meeting is a party nobody pays for,
//! so everything parties do (setting off in time, doing more of what it is about, goals, a result) works here too.
use crate::clock::*;
use crate::defs::*;
use crate::keys::*;
use crate::party::{GoalDef, Party, PartyDef, TierDef};
use crate::state::World;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;

/// More would not find a chair.
const MOST: usize = 7;

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ClubDef {
    pub id: String,
    pub name: String,
    pub desc: String,
    /// Kind of lot, weekday (0 = Monday), hour, length.
    pub at: String,
    pub day: usize,
    pub from: f32,
    pub hours: f32,
    /// What it is about, and how often that has to happen on a good evening.
    pub does: ActivityKey,
    pub times: f32,
    /// Practised by coming.
    pub skill: SkillKey,
    pub boost: BTreeMap<ActivityKey, f32>,
    pub tones: BTreeMap<String, f32>,
    /// Who feels drawn to it (0 = never).
    pub traits: BTreeMap<TraitKey, f32>,
    /// What an evening is called, worst first.
    pub evenings: [String; 3],
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Club {
    pub id: String,
    pub members: Vec<u32>,
}

impl ClubDef {
    /// The meeting as a kind of party. Players cannot choose it: `needs` is "club".
    pub fn meeting(&self, activity: &str, buffs: [BuffKey; 3]) -> PartyDef {
        let goal = |id: &str, text: String, hit: String, need: f32, points: f32| GoalDef { id: id.into(), text, hit, need, points };
        let tier = |i: usize, score: f32, friend: f32| TierDef { name: self.evenings[i].clone(), score, moodlet: buffs[i], friend, ..Default::default() };
        PartyDef {
            id: self.id.clone(),
            name: self.name.clone(),
            desc: self.desc.clone(),
            hours: self.hours,
            guests: [1, MOST],
            places: vec![self.at.clone()],
            needs: "club".into(),
            boost: self.boost.clone(),
            tones: self.tones.clone(),
            goals: vec![
                goal("guests", "Two others turn up".into(), "arrive".into(), 2.0, 25.0),
                goal("about", format!("Do what the club is for, {} times", self.times), format!("act:{activity}"), self.times, 45.0),
                goal("talk", "Ten good exchanges".into(), "talk".into(), 10.0, 30.0),
            ],
            tiers: vec![tier(0, 0.0, 1.0), tier(1, 45.0, 3.0), tier(2, 90.0, 5.0)],
            ..Default::default()
        }
    }
}

impl World {
    fn club_def<'a>(&self, d: &'a Defs, id: &str) -> Result<&'a ClubDef, String> {
        d.clubs.iter().find(|c| c.id == id).ok_or(format!("There is no club called \"{id}\""))
    }

    /// How much somebody would like it there; 0 = not at all.
    fn club_pull(&self, c: &ClubDef, pid: u32) -> f32 {
        let p = self.p(pid);
        let liking: f32 = p.traits.iter().map(|t| c.traits.get(t).copied().unwrap_or(1.0)).product();
        let friends = self.clubs.iter().find(|x| x.id == c.id).map_or(0, |x| x.members.iter().filter(|m| self.friend(pid, **m) > 25.0).count());
        if liking < 1.4 { 0.0 } else { liking * (1.0 + 0.3 * friends as f32) }
    }

    /// Is it on a day and at an hour they are at work?
    fn club_clash(&self, d: &Defs, c: &ClubDef, pid: u32) -> bool {
        self.p(pid).job.as_ref().is_some_and(|j| {
            let (h, days) = self.hours_of(d, j);
            let end = if h[1] < h[0] { h[1] + 24.0 } else { h[1] };
            days.contains(&c.day) && h[0] < c.from + c.hours && end + 0.5 > c.from
        })
    }

    pub fn join_club(&mut self, d: &Defs, pid: u32, id: &str) -> Result<(), String> {
        let c = self.club_def(d, id)?;
        let p = self.alive(pid)?;
        if p.stage < Stage::Teen {
            return Err(format!("{} is too young for {}", p.first, c.name));
        }
        if !self.lots.iter().any(|l| l.kind == c.at) {
            return Err(format!("{} has nowhere to meet in this town", c.name));
        }
        if self.clubs.iter().filter(|x| x.members.contains(&pid)).count() >= 2 {
            return Err("Two clubs are as many evenings as anybody has".into());
        }
        let k = match self.clubs.iter().position(|x| x.id == id) {
            Some(k) => k,
            None => {
                self.clubs.push(Club { id: id.into(), members: vec![] });
                self.clubs.len() - 1
            }
        };
        if self.clubs[k].members.contains(&pid) {
            return Err(format!("{} is a member already", self.p(pid).first));
        }
        if self.clubs[k].members.len() >= MOST {
            return Err(format!("{} is full", c.name));
        }
        self.clubs[k].members.push(pid);
        self.count.add("club_joined");
        self.event(json!({"t": self.tick, "k": "club", "id": id, "who": pid, "state": "joined"}));
        self.note(d, pid, 2, "club_joined", 0, &c.name);
        Ok(())
    }

    pub fn leave_club(&mut self, d: &Defs, pid: u32, id: &str) -> Result<(), String> {
        let c = self.club_def(d, id)?;
        let first = self.alive(pid)?.first.clone();
        let x = self.clubs.iter_mut().find(|x| x.id == id && x.members.contains(&pid)).ok_or(format!("{first} is not a member of {}", c.name))?;
        x.members.retain(|m| *m != pid);
        for p in self.parties.iter_mut().filter(|p| p.state == 0 && p.kind == id) {
            p.guests.retain(|g| *g != pid);
        }
        self.event(json!({"t": self.tick, "k": "club", "id": id, "who": pid, "state": "left"}));
        Ok(())
    }

    /// Nine in the morning: neighbours come and go as members, and today's club is called together.
    pub fn plan_clubs(&mut self, d: &Defs) {
        let today = weekday(self.tick);
        for c in &d.clubs {
            let Some(lot) = self.lots.iter().find(|l| l.kind == c.at).map(|l| l.id) else { continue };
            let gone: Vec<u32> = self.clubs.iter().filter(|x| x.id == c.id).flat_map(|x| x.members.clone()).filter(|m| {
                self.people.get(*m).is_none_or(|p| p.dead || p.home == 0) || !self.played(self.p(*m).home) && self.club_clash(d, c, *m)
            }).collect();
            if let Some(x) = self.clubs.iter_mut().find(|x| x.id == c.id) {
                x.members.retain(|m| !gone.contains(m));
            }
            // Somebody new about once a week and club.
            let n = self.clubs.iter().find(|x| x.id == c.id).map_or(0, |x| x.members.len());
            if self.settings.neighbours && n < 5 && self.rng.chance(if n < 3 { 0.5 } else { 0.15 }) {
                let l: Vec<(u32, f32)> = self.people.iter()
                    .filter(|p| !p.dead && p.home != 0 && p.regular.is_none() && p.stage >= Stage::Teen && !self.played(p.home) && !self.clubs.iter().any(|x| x.members.contains(&p.id)))
                    .map(|p| (p.id, self.club_pull(c, p.id)))
                    .filter(|x| x.1 > 0.0 && !self.club_clash(d, c, x.0))
                    .collect();
                let w: Vec<f32> = l.iter().map(|x| x.1).collect();
                if let Some(i) = self.rng.weighted(&w) {
                    let _ = self.join_club(d, l[i].0, &c.id);
                }
            }
            if today != c.day {
                continue;
            }
            let free: Vec<u32> = self.clubs.iter().filter(|x| x.id == c.id).flat_map(|x| x.members.clone())
                .filter(|m| !self.club_clash(d, c, *m) && self.p(*m).dying == 0 && self.home_lot(*m) != 0 && !self.parties.iter().any(|q| q.state < 2 && (q.host == *m || q.guests.contains(m))))
                .collect();
            if free.len() < 2 {
                continue;
            }
            // Whoever can do it best has the key.
            let host = *free.iter().max_by_key(|m| (self.p(**m).skill(c.skill), std::cmp::Reverse(**m))).unwrap();
            let start = self.tick + ((c.from - self.hour()).max(0.1) * TICKS_PER_HOUR as f32) as u32;
            let id = self.new_id();
            let guests: Vec<u32> = free.into_iter().filter(|m| *m != host).collect();
            self.parties.insert(Party { id, kind: c.id.clone(), host, home: 0, lot, guests, start, end: start + (c.hours * TICKS_PER_HOUR as f32) as u32, got: vec![0.0; 3], ..Default::default() });
            while self.parties.len() > 40 {
                let Some(o) = self.parties.iter().find(|p| p.state >= 2).map(|p| p.id) else { break };
                self.parties.remove(o);
            }
            self.event(json!({"t": self.tick, "k": "party", "id": id, "kind": c.id, "state": "planned", "lot": lot, "start": start, "club": true}));
        }
    }

    /// Coming teaches something, and they know each other afterwards.
    pub fn club_over(&mut self, d: &Defs, p: &Party, tier: usize) {
        let Ok(c) = self.club_def(d, &p.kind) else { return };
        let mut there = p.came.clone();
        if self.p(p.host).party == p.id {
            there.push(p.host);
        }
        there.retain(|q| !self.p(*q).dead);
        for (i, q) in there.iter().enumerate() {
            self.practise(d, *q, c.skill, 12.0 + 9.0 * tier as f32);
            for r in &there[i + 1..] {
                self.befriend(d, *q, *r, 1.0 + tier as f32, 0.0);
            }
        }
        if there.len() > 1 {
            self.count.add("club_evenings");
            self.news("club", p.host, 0, format!("{} met, {} strong. {}.", c.name, there.len(), c.evenings[tier.min(2)]));
        }
    }

    pub fn q_clubs(&self, d: &Defs, pid: u32) -> Value {
        let t = self.tick;
        json!(d.clubs.iter().map(|c| {
            let members = self.clubs.iter().find(|x| x.id == c.id).map(|x| x.members.clone()).unwrap_or_default();
            let lot = self.lots.iter().find(|l| l.kind == c.at);
            let mine = members.contains(&pid);
            let ahead = (c.day + 7 - weekday(t)) % 7;
            let day0 = t - t % TICKS_PER_DAY + ahead as u32 * TICKS_PER_DAY + (c.from * TICKS_PER_HOUR as f32) as u32;
            let next = if day0 + (c.hours * TICKS_PER_HOUR as f32) as u32 <= t { day0 + 7 * TICKS_PER_DAY } else { day0 };
            let why = if pid == 0 || mine || self.people.get(pid).is_none() { None } else {
                let p = self.p(pid);
                if p.stage < Stage::Teen { Some(format!("{} is too young", p.first)) }
                else if members.len() >= MOST { Some("It is full".into()) }
                else if self.clubs.iter().filter(|x| x.members.contains(&pid)).count() >= 2 { Some("Two clubs are enough for anybody".into()) }
                else if self.club_clash(d, c, pid) { Some("They work at that hour".to_string()) }
                else { None }
            };
            json!({"id": c.id, "name": c.name, "desc": c.desc, "kind": c.at, "lot": lot.map(|l| l.id), "place": lot.map(|l| l.name.clone()), "day": c.day, "from": c.from, "hours": c.hours,
                "skill": d.skills[c.skill.i()].id, "next": next, "members": members, "mine": mine, "suits": pid != 0 && self.people.get(pid).is_some() && self.club_pull(c, pid) > 0.0, "why": why})
        }).collect::<Vec<_>>())
    }
}
