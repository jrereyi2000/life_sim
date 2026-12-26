//! Hosted events: house parties, dinners, birthdays, weddings and dates. Kinds, goals and rewards are in data/parties.json.
use crate::clock::*;
use crate::defs::*;
use crate::keys::*;
use crate::person::*;
use crate::place::ItemLoc;
use crate::state::*;
use crate::table::HasId;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PartyDef {
    pub id: String,
    pub name: String,
    pub desc: String,
    pub cost: i32,
    /// Where it costs something else: kind of lot -> price.
    pub costs: BTreeMap<String, i32>,
    pub hours: f32,
    /// Fewest and most guests.
    pub guests: [usize; 2],
    /// Kinds of lots it can be held on.
    #[serde(rename = "where")]
    pub places: Vec<String>,
    /// Sensible starting hours, for those who plan on their own.
    pub from: [f32; 2],
    /// "birthday", "engaged", "date" or nothing.
    pub needs: String,
    /// The host cooks beforehand, everybody eats together.
    pub cook: bool,
    /// What people do more of while it is on, by activity, and what they say, by tone.
    pub boost: BTreeMap<ActivityKey, f32>,
    pub tones: BTreeMap<String, f32>,
    pub goals: Vec<GoalDef>,
    /// Worst first; the last one whose score is reached counts.
    pub tiers: Vec<TierDef>,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct GoalDef {
    pub id: String,
    pub text: String,
    /// arrive, talk, tone:<tone>, act:<activity>, eat, together, kiss, gift, candles, vows
    pub hit: String,
    pub need: f32,
    pub points: f32,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TierDef {
    pub name: String,
    pub score: f32,
    pub moodlet: BuffKey,
    pub friend: f32,
    pub romance: f32,
    pub bonus: i32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Party {
    pub id: u32,
    pub kind: String,
    pub host: u32,
    pub home: u32,
    pub lot: u32,
    pub guests: Vec<u32>,
    pub start: u32,
    pub end: u32,
    /// 0 planned, 1 on, 2 over, 3 called off
    pub state: u8,
    pub got: Vec<f32>,
    pub score: f32,
    pub tier: u8,
    /// Those told to set off, those who came, those who ate.
    pub sent: Vec<u32>,
    pub came: Vec<u32>,
    pub ate: Vec<u32>,
    /// Times the kitchen was sent to work.
    pub cooked: u8,
    /// Tick of the candles or the vows, 0 = not yet.
    pub high: u32,
}
impl HasId for Party {
    fn id(&self) -> u32 {
        self.id
    }
}

impl World {
    pub fn party_kind<'a>(&self, d: &'a Defs, p: &Party) -> &'a PartyDef {
        d.parties.iter().find(|k| k.id == p.kind).unwrap_or(&d.parties[0])
    }
    /// The party planned for soon or going on at a lot.
    pub fn party_at(&self, lot: u32) -> Option<&Party> {
        self.parties.iter().find(|p| p.lot == lot && (p.state == 1 || (p.state == 0 && p.start < self.tick + 900)))
    }

    pub fn host_party(&mut self, d: &Defs, host: u32, kind: &str, guests: Vec<u32>, hours: f32, lot: u32) -> Result<u32, String> {
        let k = d.parties.iter().find(|k| k.id == kind).ok_or(format!("There is no kind of party called \"{kind}\""))?;
        if k.needs == "club" {
            return Err(format!("{} meets on its own day; join it instead", k.name));
        }
        let p = self.alive(host)?;
        if p.stage < Stage::Teen {
            return Err(format!("{} is too young to host", p.first));
        }
        let (home, partner) = (p.home, p.partner);
        let mine = self.home_lot(host);
        let lot = if lot == 0 && k.places.iter().any(|x| x == "home") { mine } else { lot };
        let l = self.lot(lot).ok_or("There is no place for it")?;
        if !k.places.contains(&l.kind) || (l.kind == "home" && lot != mine) {
            return Err(format!("A {} cannot be held there", k.name.to_lowercase()));
        }
        // One's own plans come before somebody else's party that has not begun.
        let other: Vec<u32> = self.parties.iter().filter(|q| q.state == 0 && q.host != host && q.guests.contains(&host)).map(|q| q.id).collect();
        for id in other {
            if self.parties.get(id).unwrap().guests.len() == 1 {
                let _ = self.cancel_party(d, id);
            } else {
                self.parties.get_mut(id).unwrap().guests.retain(|g| *g != host);
            }
        }
        if self.parties.iter().any(|q| q.state < 2 && (q.host == host || q.guests.contains(&host) || q.home == home && lot == mine && q.lot == lot)) {
            return Err("One party at a time".into());
        }
        let mut list: Vec<u32> = vec![];
        for g in guests {
            if self.p_home(g) == home && g != host && self.alive(g).is_ok() && k.needs != "date" {
                continue;
            }
            self.may_invite(host, g, if k.needs == "date" { "date" } else { "party" }).or_else(|e| if g == partner && k.needs == "date" { Ok(()) } else { Err(e) })?;
            // A date with somebody who has to leave in the middle is none.
            if k.needs == "date" {
                if let Some(at) = self.shift_between(d, g, hours, hours + k.hours) {
                    return Err(format!("{} has to be at work at {}", self.p(g).first, hhmm(at)));
                }
            }
            if !list.contains(&g) {
                list.push(g);
            }
        }
        match k.needs.as_str() {
            "birthday" => {
                if !self.homes.get(home).is_some_and(|h| h.members.iter().any(|m| self.p(*m).cake)) {
                    return Err("It is nobody's birthday today".into());
                }
            }
            "engaged" => {
                if partner == 0 || self.rel(host, partner).is_none_or(|r| r.bond != Bond::Engaged) {
                    return Err("They would have to be engaged first".into());
                }
                // What would keep them from marrying on the spot keeps them from planning it.
                if let Some(why) = d.socials.iter().find(|x| x.id == "get_married").and_then(|x| self.unmet(d, host, Target::Person(partner), &x.when)) {
                    return Err(why);
                }
                // Both families come, wherever it is held.
                let kin: Vec<u32> = [home, self.p_home(partner)].iter().filter_map(|h| self.homes.get(*h)).flat_map(|h| h.members.clone()).collect();
                for q in kin {
                    if q != host && !list.contains(&q) && self.p(q).stage > Stage::Toddler && (lot != mine || self.p_home(q) != home) {
                        list.push(q);
                    }
                }
                if let Some(i) = list.iter().position(|q| *q == partner) {
                    list.swap(0, i);
                }
            }
            _ => {}
        }
        if list.len() < k.guests[0] || list.len() > k.guests[1] + if k.needs == "engaged" { 8 } else { 0 } {
            return Err(format!("Invite between {} and {}", k.guests[0], k.guests[1]));
        }
        // Flowers, a table for two, a shirt.
        let cost = self.lot(lot).and_then(|l| k.costs.get(&l.kind)).copied().unwrap_or(k.cost);
        if cost > 0 && !self.money(home, -cost, &k.name.to_lowercase()) {
            return Err(format!("Costs {cost}"));
        }
        if k.cook {
            if let Some(h) = self.homes.get_mut(home) {
                h.pantry += k.cost;
            }
        }
        let id = self.new_id();
        let start = self.tick + (hours.clamp(0.1, 48.0) * 600.0) as u32;
        let end = start + (k.hours * 600.0) as u32;
        self.parties.insert(Party { id, kind: k.id.clone(), host, home, lot, guests: list, start, end, got: vec![0.0; k.goals.len()], ..Default::default() });
        self.event(json!({"t": self.tick, "k": "party", "id": id, "kind": k.id, "state": "planned", "lot": lot, "start": start}));
        self.count.add(&format!("planned_{}", k.id));
        while self.parties.len() > 16 {
            let old = self.parties.iter().find(|p| p.state >= 2).map(|p| p.id);
            match old {
                Some(o) => self.parties.remove(o),
                None => break,
            };
        }
        Ok(id)
    }

    fn p_home(&self, pid: u32) -> u32 {
        self.people.get(pid).map(|p| p.home).unwrap_or(0)
    }

    pub fn cancel_party(&mut self, d: &Defs, id: u32) -> Result<(), String> {
        let p = self.parties.get(id).cloned().ok_or("There is no such party")?;
        if p.state >= 2 {
            return Err("That is over already".into());
        }
        self.parties.get_mut(id).unwrap().state = 3;
        self.event(json!({"t": self.tick, "k": "party", "id": id, "kind": p.kind, "state": "ends", "tier": -1}));
        self.dismiss(d, id);
        Ok(())
    }

    /// Everybody is free to go.
    fn dismiss(&mut self, d: &Defs, id: u32) {
        let t = self.tick;
        for q in self.people.iter().filter(|q| q.party == id).map(|q| q.id).collect::<Vec<_>>() {
            let slack = self.rng.below(250) as u32;
            self.undress(q);
            let p = self.pm(q);
            p.party = 0;
            p.stay = t + slack;
            if let Some(g) = &mut p.guest {
                if !g.night {
                    g.until = t + slack;
                }
            }
        }
        let _ = d;
    }

    /// Something that may count towards a goal happened.
    pub fn party_hit(&mut self, d: &Defs, pid: u32, hit: &str, n: f32) {
        let id = self.p(pid).party;
        if id == 0 || self.p(pid).dead {
            return;
        }
        let lot = self.p(pid).lot;
        if let Some(p) = self.parties.get(id).filter(|p| p.state == 1 && p.lot == lot) {
            let k = self.party_kind(d, p);
            for i in 0..k.goals.len() {
                if k.goals[i].hit == hit {
                    self.add_goal(d, id, i, n);
                }
            }
        }
    }
    fn add_goal(&mut self, d: &Defs, id: u32, i: usize, n: f32) {
        let Some(p) = self.parties.get(id) else { return };
        let k = self.party_kind(d, p);
        let g = &k.goals[i];
        let was = p.got[i];
        let p = self.parties.get_mut(id).unwrap();
        p.got[i] += n;
        if was < g.need && p.got[i] >= g.need {
            p.score += g.points;
            let score = p.score;
            self.event(json!({"t": self.tick, "k": "party", "id": id, "kind": k.id, "state": "goal", "goal": g.id, "score": score}));
        }
    }

    /// A dinner is planned or on, and nobody has sat down yet.
    pub fn dinner_waits(&self, d: &Defs, party: u32) -> bool {
        self.parties.get(party).is_some_and(|p| p.state < 2 && p.ate.is_empty() && self.tick < p.start + 1_300 && self.party_kind(d, p).cook)
    }

    /// Multiplier on an activity, and on a tone, for people at a party.
    pub fn party_boost(&self, d: &Defs, party: u32, act: ActivityKey) -> f32 {
        self.parties.get(party).filter(|p| p.state == 1).and_then(|p| self.party_kind(d, p).boost.get(&act)).copied().unwrap_or(1.0)
    }
    pub fn party_tone(&self, d: &Defs, party: u32, tone: &str) -> f32 {
        self.parties.get(party).filter(|p| p.state == 1).and_then(|p| self.party_kind(d, p).tones.get(tone)).copied().unwrap_or(1.0)
    }

    /// Once a minute.
    pub fn party_minute(&mut self, d: &Defs) {
        for id in self.parties.iter().filter(|p| p.state < 2).map(|p| p.id).collect::<Vec<_>>() {
            self.party_tick(d, id);
        }
    }

    fn party_tick(&mut self, d: &Defs, id: u32) {
        let t = self.tick;
        let p = self.parties.get(id).unwrap().clone();
        let k = self.party_kind(d, &p);
        if self.people.get(p.host).is_none_or(|h| h.dead) || self.lot(p.lot).is_none() {
            let _ = self.cancel_party(d, id);
            return;
        }
        let m = t / TICKS_PER_MIN;
        // The shop lets those go who are about to marry, and their guests.
        if k.id == "wedding" && p.state == 0 && t + 1_500 > p.start {
            for q in p.guests.iter().copied().chain([p.host]) {
                if self.on_duty(q) && self.wedding_leave(d, q) {
                    self.pm(q).job.as_mut().unwrap().until = t;
                    self.pm(q).next = t + 1;
                }
            }
        }
        // Everybody sets off in time; those who were busy follow when they can.
        if t + 1_500 > p.start && t + 300 < p.end && m % 5 == 0 {
            let mut all = p.guests.clone();
            all.insert(0, p.host);
            if self.home_lot(p.host) == p.lot {
                // Those who live here and are about somewhere come home for it too.
                let house = self.homes.get(p.home).map(|h| h.members.clone()).unwrap_or_default();
                all.extend(house.into_iter().filter(|m| *m != p.host && self.p(*m).stage > Stage::Toddler && self.p(*m).lot != p.lot && !p.guests.contains(m)));
            }
            for q in all {
                // Whoever gives a dinner is home in time to cook it.
                let early = q == p.host && k.cook && self.home_lot(q) == p.lot;
                // A long walk wants an early start.
                let way = (self.trip_minutes(self.p(q).lot, p.lot).max(0) as u32 * 10 + 250).clamp(700, 1_200);
                let g = self.p(q);
                if g.dead || !early && t + way <= p.start {
                    continue;
                }
                if p.sent.contains(&q) {
                    // Sent off already, but something came between: once more. Who came and left again has had enough.
                    let under_way = g.walk.is_some() || g.action.as_ref().is_some_and(|a| matches!(d.act(a.order.act).id.as_str(), "go_home" | "go_out" | "visit"));
                    let gives = self.home_lot(q) == p.lot;
                    if g.lot == p.lot || under_way || !gives && (p.came.contains(&q) || g.party != id || g.guest.is_some() || t > p.start + 600) {
                        continue;
                    }
                }
                let free = g.present() && !g.asleep && !self.on_duty(q) && g.pair == 0 && g.dying == 0 && !matches!(g.mode(), Source::Player | Source::Mind) && (g.mode() != Source::Duty || g.acting() == d.k.go_home) && g.queue.iter().all(|o| o.source != Source::Duty || Some(o.act) == d.k.go_home);
                if !free || (self.autonomy_of(q) == 0 && (q != p.host || k.needs == "club")) {
                    continue;
                }
                let there = g.lot == p.lot;
                if !p.sent.contains(&q) {
                    self.parties.get_mut(id).unwrap().sent.push(q);
                }
                self.pm(q).party = id;
                if k.id == "wedding" {
                    self.dress_up(q);
                }
                if self.p(q).acting() == d.k.go_home {
                    self.interrupt(d, q);
                }
                self.pm(q).queue.retain(|o| Some(o.act) != d.k.go_home);
                if !there {
                    let _ = self.send_to(d, q, p.lot, Source::Duty);
                } else if self.home_lot(q) != p.lot && self.home_on(p.lot).is_some() && self.p(q).guest.is_none() {
                    self.pm(q).guest = Some(Guest { lot: p.lot, home: p.home, host: p.host, state: 2, since: t, until: p.end, night: false });
                }
            }
        }
        // Somebody has to stand in the kitchen.
        let kitchen = k.cook && self.lot(p.lot).is_some_and(|l| l.kind == "home");
        if kitchen && p.state <= 1 && t + 550 > p.start && t + 900 < p.end && m % 4 == 0 && p.cooked < 5 && self.party_food(d, p.lot).is_empty() && (p.ate.is_empty() || self.unfed(d, &p) > 0) {
            self.party_cook(d, id);
        }
        if p.state == 0 {
            if t + 600 > p.start && kitchen {
                self.join_in(id);
            }
            if t >= p.start {
                self.party_begin(d, id);
            }
            return;
        }
        // Who is here?
        for q in &p.guests {
            let g = self.p(*q);
            if !p.came.contains(q) && !g.dead && g.present() && g.lot == p.lot && g.party == id && g.guest.as_ref().is_none_or(|x| x.state == 2) {
                self.parties.get_mut(id).unwrap().came.push(*q);
                self.party_hit(d, *q, "arrive", 1.0);
            }
        }
        if m % 3 == 0 {
            self.party_meal(d, id, kitchen);
        }
        let eating = self.people.iter().filter(|q| q.party == id && q.lot == p.lot && q.posture == Posture::Sit && q.action.as_ref().is_some_and(|a| a.looping && d.act(a.order.act).activity == d.activity("eat"))).count() as f32;
        for i in 0..k.goals.len() {
            let got = self.parties.get(id).unwrap().got[i];
            if k.goals[i].hit == "together" && eating > got {
                self.add_goal(d, id, i, eating - got);
            }
        }
        // Nobody wants to stand about in good shoes for long.
        let grace = if k.id == "wedding" { 300 } else { 450 };
        let settled = t > p.start + grace || (p.came.len() >= p.guests.len() && t > p.start + 150);
        if settled && p.high == 0 && m % 3 == 0 {
            let done = match k.id.as_str() {
                "birthday" => self.party_candles(d, &p),
                "wedding" => self.party_vows(d, &p),
                _ => true,
            };
            if done || t + 300 > p.end {
                self.parties.get_mut(id).unwrap().high = t;
            }
        }
        if k.needs == "date" && m % 4 == 0 {
            self.date_tick(d, &p);
        }
        if t >= p.end {
            self.party_end(d, id);
        }
    }

    fn party_begin(&mut self, d: &Defs, id: u32) {
        let p = self.parties.get_mut(id).unwrap();
        p.state = 1;
        let (kind, lot) = (p.kind.clone(), p.lot);
        self.event(json!({"t": self.tick, "k": "party", "id": id, "kind": kind, "state": "begins", "lot": lot}));
        self.count.add(&format!("party_{kind}"));
        if kind != "date" {
            self.join_in(id);
        }
        let _ = d;
    }

    /// A party they give (or go to) that begins within so many ticks.
    pub fn party_soon(&self, pid: u32, give: u32, go: u32) -> bool {
        let t = self.tick;
        self.parties.iter().any(|q| q.state == 0 && (q.host == pid && t + give > q.start || q.guests.contains(&pid) && t + go > q.start))
    }

    /// The whole house takes part.
    fn join_in(&mut self, id: u32) {
        let p = self.parties.get(id).unwrap();
        let (lot, home) = (p.lot, p.home);
        if self.homes.get(home).is_none_or(|h| h.lot != lot) {
            return;
        }
        for m in self.homes.get(home).map(|h| h.members.clone()).unwrap_or_default() {
            if self.p(m).party == 0 && self.p(m).stage > Stage::Toddler && !self.p(m).dead {
                self.pm(m).party = id;
            }
        }
    }

    /// Good unclaimed food standing about on a lot.
    fn party_food(&self, d: &Defs, lot: u32) -> Vec<u32> {
        let t = self.tick;
        self.items
            .iter()
            .filter(|i| i.lot == lot && i.claim == 0 && (i.spoils == 0 || i.spoils > t) && t - i.made < 2_400)
            .filter(|i| d.item(i.def).tags.contains(&d.k.tag_food) && matches!(i.loc, ItemLoc::On(..)))
            .map(|i| i.id)
            .collect()
    }

    fn party_cook(&mut self, d: &Defs, id: u32) {
        let p = self.parties.get(id).unwrap().clone();
        let cooking = |q: &Person| q.action.as_ref().is_some_and(|a| d.act(a.order.act).group == "cook") || q.queue.iter().any(|o| d.act(o.act).group == "cook");
        let members = self.homes.get(p.home).map(|h| h.members.clone()).unwrap_or_default();
        if members.iter().any(|m| cooking(self.p(*m))) {
            return;
        }
        let Some(act) = d.act_named("cook_meal") else { return };
        let skill = d.skill("cooking");
        let who = members
            .into_iter()
            .filter(|m| {
                let q = self.p(*m);
                !q.dead && q.present() && q.lot == p.lot && !q.asleep && q.stage >= Stage::Teen && !self.on_duty(*m) && !matches!(q.mode(), Source::Player | Source::Mind)
            })
            .max_by_key(|m| (self.p(*m).skill(skill) as u32 * 4 + (*m == p.host) as u32 * 6, std::cmp::Reverse(*m)));
        let Some(q) = who else { return };
        let stoves: Vec<u32> = self.cache(p.lot).map(|c| c.offers.iter().filter(|o| o.0 == act).map(|o| o.1).collect()).unwrap_or_default();
        for s in stoves {
            if self.available(d, q, act, Target::Object(s)).is_ok() {
                let oid = self.new_id();
                self.pm(q).queue.insert(0, Order { id: oid, act, target: Target::Object(s), source: Source::Duty, ..Default::default() });
                if self.p(q).conv != 0 {
                    self.leave_conv(d, q);
                }
                self.interrupt(d, q);
                self.parties.get_mut(id).unwrap().cooked += 1;
                return;
            }
        }
    }

    /// People at the table without a plate, once the others have theirs.
    fn unfed(&self, d: &Defs, p: &Party) -> usize {
        self.people.iter().filter(|q| q.party == p.id && q.present() && q.lot == p.lot && !p.ate.contains(&q.id) && q.stage > Stage::Toddler && q.needs[0] < 75.0 && q.action.as_ref().is_none_or(|a| d.act(a.order.act).group != "cook" && d.act(a.order.act).activity != d.activity("eat"))).count()
    }

    /// When most have come, everybody sits down to eat.
    fn party_meal(&mut self, d: &Defs, id: u32, seated: bool) {
        let t = self.tick;
        let p = self.parties.get(id).unwrap().clone();
        let all_in = p.came.len() >= p.guests.len();
        let near = p.guests.iter().any(|q| !p.came.contains(q) && p.sent.contains(q) && self.p(*q).party == id);
        if seated && !all_in && t < p.start + if near { 1_000 } else { 420 } {
            return;
        }
        let mut plates = self.party_food(d, p.lot);
        let Some(eat) = d.act_named("eat_food") else { return };
        let who: Vec<u32> = self
            .people
            .iter()
            .filter(|q| q.party == id && q.present() && q.lot == p.lot && !p.ate.contains(&q.id) && q.stage > Stage::Toddler && q.guest.as_ref().is_none_or(|g| g.state == 2))
            .filter(|q| q.pair == 0 && q.walk.is_none() && !q.asleep && !matches!(q.mode(), Source::Player | Source::Mind) && !q.action.as_ref().is_some_and(|a| d.act(a.order.act).private || d.act(a.order.act).group == "cook"))
            .filter(|q| seated || q.needs[0] < 85.0)
            .filter(|q| !seated || q.home == p.home || p.guests.contains(&q.id))
            .map(|q| q.id)
            .collect();
        // Guests first, then the one who cooked for them.
        let mut who = who;
        who.sort_by_key(|q| (if p.guests.contains(q) { 0 } else if *q == p.host { 1 } else { 2 }, *q));
        // The last plate is for whoever stood in the kitchen.
        let kept = !p.ate.contains(&p.host) && !who.contains(&p.host) && self.p(p.host).lot == p.lot && self.p(p.host).needs[0] < 85.0;
        for q in who {
            if plates.len() <= kept as usize {
                break;
            }
            let plate = plates.remove(0);
            self.items.get_mut(plate).unwrap().claim = q;
            if seated {
                // They saved their appetite.
                let x = &mut self.pm(q).needs[0];
                *x = x.min(80.0);
            }
            let oid = self.new_id();
            self.pm(q).queue.insert(0, Order { id: oid, act: eat, target: Target::Item(plate), source: Source::Duty, expires: t + 900, ..Default::default() });
            if self.p(q).conv != 0 {
                self.leave_conv(d, q);
            }
            self.interrupt(d, q);
            self.parties.get_mut(id).unwrap().ate.push(q);
        }
    }

    fn party_candles(&mut self, d: &Defs, p: &Party) -> bool {
        let Some(h) = self.homes.get(p.home) else { return true };
        match h.members.iter().copied().find(|m| self.p(*m).cake) {
            Some(q) => {
                self.light_candles(d, q);
                false
            }
            None => true,
        }
    }

    /// Put an order first and stop what they are doing.
    pub fn order_now(&mut self, d: &Defs, pid: u32, act: ActKey, target: Target, source: Source) {
        let id = self.new_id();
        let expires = self.tick + 900;
        self.pm(pid).queue.insert(0, Order { id, act, target, source, expires, ..Default::default() });
        if self.p(pid).conv != 0 {
            self.leave_conv(d, pid);
        }
        self.interrupt(d, pid);
        if self.p(pid).action.is_none() && self.p(pid).shift.is_none() && self.p(pid).walk.is_none() {
            self.pm(pid).next = self.tick + 1;
        }
    }

    /// On a date the two keep finding each other.
    fn date_tick(&mut self, d: &Defs, p: &Party) {
        let (a, Some(b)) = (p.host, p.guests.first().copied()) else { return };
        let here = |q: u32| {
            let x = self.p(q);
            x.present() && x.lot == p.lot && !x.asleep && x.pair == 0 && x.walk.is_none() && x.guest.as_ref().is_none_or(|g| g.state == 2)
        };
        if !here(a) || !here(b) || self.p(a).conv != 0 && self.p(a).conv == self.p(b).conv {
            return;
        }
        let free = |q: u32| self.p(q).action.as_ref().is_none_or(|x| x.order.source == Source::Auto && !d.act(x.order.act).private && !d.act(x.order.act).id.starts_with("order"));
        if free(a) && self.can_talk(d, b) && self.autonomy_of(a) > 0 {
            if let Some(chat) = d.act_named("chat") {
                self.order_now(d, a, chat, Target::Person(b), Source::Duty);
            }
        }
    }

    fn party_end(&mut self, d: &Defs, id: u32) {
        let t = self.tick;
        let p = self.parties.get(id).unwrap().clone();
        let k = self.party_kind(d, &p);
        let mut tier = 0;
        for (i, x) in k.tiers.iter().enumerate() {
            if p.score >= x.score && (i == 0 || !p.came.is_empty() || p.guests.is_empty()) {
                tier = i;
            }
        }
        let q = self.parties.get_mut(id).unwrap();
        q.state = 2;
        q.tier = tier as u8;
        let r = &k.tiers[tier];
        self.count.add(&format!("tier_{}_{}", k.id, tier + 1));
        self.event(json!({"t": t, "k": "party", "id": id, "kind": k.id, "state": "ends", "tier": tier + 1, "score": p.score, "name": r.name}));
        self.want_party(d, p.host, &k.id, tier as u8 + 1);
        for g in &p.came {
            if self.p(*g).dead {
                continue;
            }
            self.befriend(d, p.host, *g, r.friend, r.romance);
            self.buff(d, *g, r.moodlet, p.host, &k.name.to_lowercase());
            let word = ["poor", "fair", "great"][tier.min(2)];
            if k.needs == "date" {
                self.note(d, *g, 3, &format!("date_{word}"), p.host, "");
                self.note(d, p.host, 3, &format!("date_{word}"), *g, "");
            } else if k.needs == "club" {
                self.note(d, *g, 2, &format!("club_{word}"), 0, &k.name);
            } else {
                self.note(d, *g, 3, &format!("party_{word}"), p.host, &k.name.to_lowercase());
            }
        }
        for m in self.homes.get(p.home).map(|h| h.members.clone()).unwrap_or_default() {
            if m == p.host || (k.needs != "date" && self.p(m).party == id) {
                self.buff(d, m, r.moodlet, p.came.first().copied().unwrap_or(0), &k.name.to_lowercase());
                if k.needs != "date" {
                    self.note(d, m, 3, &format!("hosted_{}", ["poor", "fair", "great"][tier.min(2)]), 0, &k.name.to_lowercase());
                }
            }
        }
        if r.bonus > 0 {
            self.money(p.home, r.bonus, "presents from the guests");
        }
        if k.needs == "club" {
            self.club_over(d, &p, tier);
            if !p.came.is_empty() {
                self.buff(d, p.host, r.moodlet, p.came[0], &k.name.to_lowercase());
            }
            self.note(d, p.host, 2, &format!("club_{}", ["poor", "fair", "great"][tier.min(2)]), 0, &k.name);
        } else if k.needs != "date" {
            let name = self.homes.get(p.home).map(|h| h.name.clone()).unwrap_or_default();
            self.news("party", p.host, p.home, format!("The {name} household held a {} with {} guests. {}.", k.name.to_lowercase(), p.came.len(), r.name));
        }
        self.dismiss(d, id);
    }

    /// Plans people make for themselves, at nine in the morning.
    pub fn plan_parties(&mut self, d: &Defs) {
        let t = self.tick;
        let h = self.hour();
        let mut room = 3usize.saturating_sub(self.parties.iter().filter(|p| p.state < 2 && p.home != 0).count());
        let weekend = weekday(t) >= 5;
        let mut homes: Vec<u32> = self.homes.iter().filter(|h| h.lot != 0 && !h.members.is_empty()).map(|h| h.id).collect();
        self.rng.shuffle(&mut homes);
        for home in homes {
            let hh = self.homes.get(home).unwrap();
            let (lot, funds, members) = (hh.lot, hh.funds, hh.members.clone());
            if room == 0 {
                break;
            }
            if home == self.settings.active || self.parties.iter().any(|p| p.home == home && (p.state < 2 || t - p.start.min(t) < 50_000 && p.kind != "date")) {
                continue;
            }
            let grown: Vec<u32> = members.iter().copied().filter(|m| self.p(*m).stage.grown() && self.autonomy_of(*m) == 2 && !self.p(*m).minded && self.p(*m).dying == 0).collect();
            let cake = members.iter().any(|m| self.p(*m).cake);
            for host in grown {
                let p = self.p(host);
                let partner = p.partner;
                let busy = |w: &World, q: u32, from: f32, to: f32| {
                    w.p(q).job.as_ref().is_some_and(|j| {
                        let (hs, days) = w.hours_of(d, j);
                        let end = if hs[1] < hs[0] { hs[1] + 24.0 } else { hs[1] };
                        days.contains(&weekday(t)) && hs[0] < to && end + 0.7 > from
                    })
                };
                let warm = p.traits.iter().map(|x| d.traits[x.i()].says.get("any").copied().unwrap_or(1.0)).product::<f32>();
                let romantic = if p.has(d.trait_("romantic")) { 2.2 } else { 1.0 };
                let dream = |k: &str| if self.open_goals(d, host).any(|g| matches!(g, Goal::Party { party, .. } if party == k)) { 3.0 } else { 1.0 };
                let (dream_dinner, dream_house, dream_date) = (dream("dinner_party"), dream("house_party"), dream("date"));
                let r = self.rng.f();
                let engaged = partner != 0 && self.rel(host, partner).is_some_and(|r| r.bond == Bond::Engaged);
                let (kind, at) = if engaged && !self.guarded(partner) && r < if weekend { 0.6 } else { 0.25 } {
                    ("wedding", 13.0)
                } else if cake && r < 0.6 {
                    ("birthday", 17.0)
                } else if r < 0.05 * warm * dream_dinner * if weekend { 2.0 } else { 1.0 } && funds > 400 {
                    ("dinner_party", 18.0)
                } else if r > 1.0 - 0.04 * warm * dream_house * if weekend { 2.5 } else { 1.0 } && funds > 300 {
                    ("house_party", 18.0)
                } else if self.rng.chance(if partner == 0 { 0.24 } else { 0.12 } * romantic * dream_date) {
                    ("date", 15.0 + self.rng.below(5) as f32)
                } else {
                    continue;
                };
                let k = d.parties.iter().find(|k| k.id == kind).unwrap();
                if busy(self, host, at - 0.5, at + k.hours) || (kind == "wedding" && busy(self, partner, at - 0.5, at + k.hours)) {
                    continue;
                }
                let guests = if kind == "date" {
                    let mut best: Option<(f32, u32)> = None;
                    for q in self.people.iter().filter(|q| !q.dead && q.id != host) {
                        // A first date takes a little spark and somebody one has met.
                        let spark = if partner == 0 && self.friend(host, q.id) > 8.0 { self.attraction(d, host, q.id) } else { 0.0 };
                        let ro = self.romance(host, q.id) + if spark > 0.2 { 12.0 + spark * 20.0 } else { 0.0 };
                        if (partner != 0 && q.id != partner) || (partner == 0 && q.partner != 0) || !self.could_love(host, q.id) || (q.id != partner && ro < 12.0) {
                            continue;
                        }
                        if !busy(self, q.id, at - 0.5, at + 2.5) && best.is_none_or(|b| ro > b.0) {
                            best = Some((ro, q.id));
                        }
                    }
                    match best {
                        Some((_, q)) => vec![q],
                        None => continue,
                    }
                } else {
                    let mut l: Vec<(f32, u32)> = self
                        .people
                        .iter()
                        .filter(|q| q.home != home && self.may_invite(host, q.id, "party").is_ok() && !busy(self, q.id, at - 0.5, at + 2.0))
                        .map(|q| (members.iter().map(|m| self.friend(*m, q.id)).fold(-50.0, f32::max) + if self.is_kin(host, q.id) { 30.0 } else { 0.0 }, q.id))
                        .filter(|x| x.0 > 12.0)
                        .collect();
                    l.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
                    let n = if kind == "dinner_party" { 4 } else { 7 };
                    l.into_iter().take(n).map(|x| x.1).collect()
                };
                let place = if kind == "date" {
                    let open: Vec<u32> = self.lots.iter().filter(|l| k.places.contains(&l.kind) && l.kind != "home").filter(|l| d.venue(&l.kind).is_some_and(|v| at + 1.5 < v.hours[1] && (v.days.is_empty() || v.days.contains(&weekday(t))))).map(|l| l.id).collect();
                    self.rng.pick(&open).copied().unwrap_or(lot)
                } else if kind == "wedding" && self.rng.chance(0.6) {
                    self.lots.iter().find(|l| l.kind == "park").map(|l| l.id).unwrap_or(lot)
                } else {
                    lot
                };
                if self.host_party(d, host, kind, guests, at - h, place).is_ok() {
                    room -= 1;
                    break;
                }
            }
        }
    }

    pub fn q_parties(&self, d: &Defs) -> Value {
        let kinds: Vec<Value> = d
            .parties
            .iter()
            .filter(|k| k.needs != "club")
            .map(|k| {
                json!({"id": k.id, "name": k.name, "desc": k.desc, "cost": k.cost, "costs": k.costs, "hours": k.hours, "guests": k.guests, "where": k.places, "needs": k.needs,
                    "goals": k.goals.iter().map(|g| json!({"id": g.id, "text": g.text, "need": g.need, "points": g.points})).collect::<Vec<_>>(),
                    "tiers": k.tiers.iter().map(|x| json!({"name": x.name, "score": x.score, "bonus": x.bonus})).collect::<Vec<_>>()})
            })
            .collect();
        let list: Vec<Value> = self
            .parties
            .iter()
            .map(|p| {
                let k = self.party_kind(d, p);
                let goals: Vec<Value> = k
                    .goals
                    .iter()
                    .zip(&p.got)
                    .map(|(g, x)| json!({"id": g.id, "text": g.text, "got": x.min(g.need), "need": g.need, "done": *x >= g.need, "points": g.points}))
                    .collect();
                let state = ["planned", "on", "over", "cancelled"][p.state as usize];
                let result = if p.state == 2 { json!(k.tiers[p.tier as usize].name) } else { Value::Null };
                json!({"id": p.id, "kind": p.kind, "name": k.name, "host": p.host, "lot": p.lot, "guests": p.guests, "came": p.came, "start": p.start, "end": p.end, "club": k.needs == "club",
                    "state": state, "score": p.score, "goals": goals,
                    "tier": if p.state == 2 { json!(p.tier + 1) } else { Value::Null }, "result": result})
            })
            .collect();
        json!({"kinds": kinds, "list": list})
    }
}
