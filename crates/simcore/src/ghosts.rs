//! Some nights somebody comes back for an hour or two: to look in, to put a chair straight, to frighten a burglar who is not there.
use crate::clock::*;
use crate::defs::*;
use crate::exec::Flow;
use crate::math::*;
use crate::state::World;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Ghost {
    /// The dead person.
    pub who: u32,
    pub lot: u32,
    pub l: u8,
    /// Drifting from here to there; walls are a matter of opinion.
    pub from: [f32; 2],
    pub to: [f32; 2],
    pub t0: u32,
    pub dur: u32,
    pub until: u32,
    /// "calm", "playful", "sad" or "angry"
    pub mood: String,
    pub next: u32,
    /// Those who have had their fright or their joy tonight.
    pub seen: Vec<u32>,
    pub deeds: u8,
}

impl Ghost {
    pub fn at(&self, t: u32) -> V2 {
        let k = if self.dur == 0 { 1.0 } else { ((t - self.t0) as f32 / self.dur as f32).clamp(0.0, 1.0) };
        v2(self.from[0] + (self.to[0] - self.from[0]) * k, self.from[1] + (self.to[1] - self.from[1]) * k)
    }
}

impl World {
    /// Once an hour: who is about tonight? The lately dead and the much loved come more often.
    pub fn ghost_hour(&mut self, d: &Defs) {
        let t = self.tick;
        let h = t % TICKS_PER_DAY / TICKS_PER_HOUR;
        if !self.settings.ghosts || !(h == 23 || h < 3) || self.ghosts.len() >= 2 {
            return;
        }
        let mut l: Vec<(u32, f32)> = vec![];
        for p in self.people.iter().filter(|p| p.dead && !p.gone && p.died + 2 * TICKS_PER_DAY < t && !self.ghosts.iter().any(|g| g.who == p.id)) {
            let days = (t - p.died) / TICKS_PER_DAY;
            let loved = self.rels.iter().filter(|r| (r.a == p.id || r.b == p.id) && r.friend > 45.0).count().min(4) as f32;
            l.push((p.id, (0.012 + 0.008 * loved) * if days < 14 { 2.0 } else { 14.0 / days as f32 + 0.3 }));
        }
        // Some houses are asked about before they are sold.
        let pull = self.lots.iter().map(|x| self.lot_traits(d, x.id).filter_map(|t| t.ghosts).product::<f32>()).fold(1.0f32, f32::max);
        for (who, chance) in l {
            let chance = chance * pull.min(2.0);
            if self.ghosts.len() < 2 && self.rng.chance(chance) {
                self.raise_ghost(d, who);
            }
        }
    }

    /// They come to where they lived, if somebody they knew is there; else they walk by their stone.
    pub fn raise_ghost(&mut self, d: &Defs, who: u32) -> bool {
        let t = self.tick;
        if !self.people.get(who).is_some_and(|p| p.dead && !p.gone) {
            return false;
        }
        let label = self.p(who).name();
        let stone = self.objects.iter().find(|o| d.obj(o.def).has(d.tag("grave")) && o.label == label).map(|o| (o.lot, o.pos()));
        let home = self
            .rels
            .iter()
            .filter(|r| (r.a == who || r.b == who) && r.friend > 25.0)
            .map(|r| (if r.a == who { r.b } else { r.a }, r.friend))
            .filter(|x| self.people.get(x.0).is_some_and(|q| !q.dead) && self.home_lot(x.0) != 0)
            .max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)))
            .map(|x| self.home_lot(x.0));
        let lot = match (home, stone) {
            (Some(h), _) if stone.is_none() || self.rng.chance(0.65) => h,
            (_, Some(s)) => s.0,
            _ => return false,
        };
        if self.lot_traits(d, lot).any(|t| t.ghosts == Some(0.0)) {
            return false;
        }
        let Some(x) = self.random_spot(lot, None) else { return false };
        let at = stone.filter(|s| s.0 == lot).map(|s| s.1).unwrap_or(x.end);
        let restless = self.rng.chance(0.4);
        let p = self.p(who);
        // What they were like, and how it ended.
        let is = |ids: &[&str]| p.traits.iter().any(|t| ids.contains(&d.traits[t.i()].id.as_str()));
        let mood = if is(&["hot_headed", "prickly", "jealous"]) || !matches!(p.cause.as_str(), "old age" | "") && restless {
            "angry"
        } else if is(&["playful", "cheerful", "bold"]) {
            "playful"
        } else if is(&["gloomy", "anxious"]) {
            "sad"
        } else {
            "calm"
        };
        let until = t + (self.rng.range(70.0, 160.0) * 10.0) as u32;
        self.ghosts.push(Ghost { who, lot, l: if at == x.end { x.l } else { 0 }, from: [at.x, at.z], to: [at.x, at.z], t0: t, dur: 0, until, mood: mood.into(), next: t + 20, ..Default::default() });
        self.count.add("ghosts");
        self.event(json!({"t": t, "k": "ghost", "who": who, "lot": lot, "state": "comes", "mood": mood}));
        true
    }

    /// Every minute while one is about.
    pub fn ghost_minute(&mut self, d: &Defs) {
        if self.ghosts.is_empty() {
            return;
        }
        let t = self.tick;
        for mut g in std::mem::take(&mut self.ghosts) {
            let h = self.hour();
            if t >= g.until || (5.5..22.0).contains(&h) || !self.settings.ghosts {
                self.event(json!({"t": t, "k": "ghost", "who": g.who, "lot": g.lot, "state": "goes", "mood": g.mood}));
                continue;
            }
            self.notice_ghost(d, &mut g);
            if t >= g.next {
                self.ghost_act(d, &mut g);
            }
            self.ghosts.push(g);
        }
    }

    fn ghost_act(&mut self, d: &Defs, g: &mut Ghost) {
        let t = self.tick;
        if g.deeds < 3 && self.rng.chance(0.3) && self.ghost_deed(d, g) {
            g.deeds += 1;
        }
        let at = g.at(t);
        if let Some(x) = self.random_spot(g.lot, None) {
            // Upstairs is where it was before; they do not climb while anybody looks.
            g.l = x.l;
            g.from = [at.x, at.z];
            g.to = [x.end.x, x.end.z];
            g.t0 = t;
            g.dur = (at.dist(x.end) / 0.45 * 10.0) as u32 + 1;
        }
        g.next = g.t0 + g.dur + self.rng.below(120) as u32 + 30;
    }

    /// Small things done in the night.
    fn ghost_deed(&mut self, d: &Defs, g: &Ghost) -> bool {
        let t = self.tick;
        let near: Vec<u32> = self.objects.iter().filter(|o| o.lot == g.lot && o.used.iter().all(|u| *u == 0) && !o.broken).map(|o| o.id).collect();
        let (what, object) = match g.mood.as_str() {
            "angry" => {
                let l: Vec<u32> = near.into_iter().filter(|o| d.obj(self.objects.get(*o).unwrap().def).has(d.k.tag_electric)).collect();
                let Some(o) = self.rng.pick(&l).copied() else { return false };
                self.objects.get_mut(o).unwrap().wear += 120.0;
                self.touched.insert(o);
                ("rattles", o)
            }
            "playful" => {
                let l: Vec<u32> = near.into_iter().filter(|o| { let x = d.obj(self.objects.get(*o).unwrap().def); x.has(d.tag("stereo")) || x.has(d.tag("tv")) }).collect();
                let Some(o) = self.rng.pick(&l).copied() else { return false };
                let on = self.objects.get(o).unwrap().get("on");
                self.set_state(o, "on", 1.0 - on);
                ("switches", o)
            }
            "sad" => return false,
            _ => {
                let l: Vec<u32> = near.into_iter().filter(|o| self.objects.get(*o).unwrap().dirt > 25.0).collect();
                let Some(o) = self.rng.pick(&l).copied() else { return false };
                self.objects.get_mut(o).unwrap().dirt = 0.0;
                self.touched.insert(o);
                ("cleans", o)
            }
        };
        self.event(json!({"t": t, "k": "ghost_deed", "who": g.who, "lot": g.lot, "object": object, "what": what}));
        true
    }

    fn notice_ghost(&mut self, d: &Defs, g: &mut Ghost) {
        let at = g.at(self.tick);
        let l: Vec<u32> = self.spots.iter().filter(|s| s.here && s.lot == g.lot && s.l == g.l && s.p.dist(at) < 5.0 && !g.seen.contains(&s.id)).map(|s| s.id).collect();
        for q in l {
            let p = self.p(q);
            if p.asleep || p.stage == Stage::Baby || self.wall_between(g.lot, g.l, p.pos(), at) {
                continue;
            }
            g.seen.push(q);
            let first = self.p(g.who).first.clone();
            let dear = self.friend(q, g.who) > 35.0 || self.is_kin(q, g.who);
            let calm = p.has(d.trait_("bold")) || p.has(d.trait_("dreamy")) || p.has(d.trait_("curious"));
            self.face(q, at);
            if dear {
                self.buff(d, q, d.buff("saw_dear_ghost"), g.who, "");
                self.write_diary(q, 4, format!("{first} stood in the room last night, a little see-through. We said nothing. It was a good nothing."));
                self.emote(d, q, "wave");
            } else {
                self.buff(d, q, d.buff(if calm { "saw_ghost_thrill" } else { "saw_ghost_fright" }), g.who, "");
                self.write_diary(q, 3, format!("I saw {first}. {first} is dead. I have checked my tea for mushrooms."));
                self.emote(d, q, if calm { "wave" } else { "startle" });
            }
            self.count.add("ghost_seen");
            self.event(json!({"t": self.tick, "k": "ghost_seen", "who": q, "ghost": g.who, "dear": dear}));
        }
    }

    /// Call "greet_ghost". Phase 0: walk up; 1: stay a while; the end: what it did to them.
    pub fn greet_ghost(&mut self, d: &Defs, pid: u32, phase: u8) -> Flow {
        let t = self.tick;
        let lot = self.p(pid).lot;
        let Some(i) = self.ghosts.iter().position(|g| g.lot == lot) else { return Flow::Fail("there is nobody there. Any more".into()) };
        let at = self.ghosts[i].at(t);
        match phase {
            0 => {
                if let Some(end) = self.rise(d, pid) {
                    return Flow::Wait(end);
                }
                // They wait, for once.
                let g = &mut self.ghosts[i];
                (g.from, g.to, g.t0, g.dur) = ([at.x, at.z], [at.x, at.z], t, 0);
                g.next = t + 700;
                g.until = g.until.max(t + 500);
                let l = g.l;
                self.set_phase(pid, 1);
                match self.stand_by(pid, lot, l, at, 1.1) {
                    Some(x) if self.walk_to(d, pid, x) => Flow::Walk,
                    _ => Flow::Fail("there is no way to them".into()),
                }
            }
            1 => {
                self.face(pid, at);
                self.play(d, pid, d.anim("talk_warm"), 0, true);
                self.set_phase(pid, 2);
                Flow::Wait(t + 120)
            }
            _ => {
                let (who, first) = (self.ghosts[i].who, self.p(self.ghosts[i].who).first.clone());
                self.ghosts[i].next = t + 30;
                self.ghosts[i].mood = "calm".into();
                self.pm(pid).anim = None;
                if !self.ghosts[i].seen.contains(&pid) {
                    self.ghosts[i].seen.push(pid);
                }
                self.pm(pid).buffs.retain(|b| b.def != d.buff("saw_ghost_fright"));
                // It takes some of the weight off.
                if let Some(r) = self.rel_ix(pid, who).ok().map(|i| &mut self.rels[i]) {
                    let k = d.feeling("grieving");
                    for f in r.feelings.iter_mut().filter(|f| f.def == k && f.of == pid) {
                        f.until = t + (f.until.saturating_sub(t)) / 2;
                    }
                }
                let r = self.rel_mut(pid, who);
                r.friend = (r.friend + 4.0).min(100.0);
                self.buff(d, pid, d.buff("talked_to_ghost"), who, "");
                let l = d.texts.get("ghost_words").cloned().unwrap_or_default();
                let say = self.rng.pick(&l).cloned().unwrap_or_default();
                self.write_diary(pid, 4, format!("Talked to {first} by lamplight. \"{say}\" Then it was only the lamp."));
                self.event(json!({"t": t, "k": "ghost_says", "who": who, "to": pid, "text": say}));
                Flow::Next
            }
        }
    }

    pub fn ghosts_json(&self) -> Value {
        let t = self.tick;
        json!(self
            .ghosts
            .iter()
            .map(|g| {
                let p = g.at(t);
                let go = v2(g.to[0] - g.from[0], g.to[1] - g.from[1]);
                let r = |x: f32| (x * 1000.0).round() / 1000.0;
                json!({"id": g.who, "lot": g.lot, "l": g.l, "x": r(p.x), "z": r(p.z), "yaw": r(yaw_of(go)), "v": if t < g.t0 + g.dur { 0.45 } else { 0.0 }, "mood": g.mood})
            })
            .collect::<Vec<_>>())
    }
}
