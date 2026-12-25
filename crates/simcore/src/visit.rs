//! Going to see people: walking up, ringing the bell, being let in or not, behaving as a guest, and leaving again.
use crate::body::Dest;
use crate::clock::*;
use crate::defs::*;
use crate::exec::Flow;
use crate::keys::*;
use crate::math::*;
use crate::person::*;
use crate::state::*;
use serde_json::{json, Value};

/// Ticks a caller waits at the door before giving up.
const PATIENCE: u32 = 220;

impl World {
    /// Somebody of the household who could open the door: at home, awake, old enough.
    fn is_in(&self, m: u32, lot: u32) -> bool {
        let q = self.p(m);
        !q.dead && q.present() && q.lot == lot && !q.asleep && !q.stage.small()
    }

    /// Has somebody set off to visit this home, or are they at its door?
    pub fn expected(&self, lot: u32) -> bool {
        lot != 0 && self.people.iter().any(|q| !q.dead && q.guest.as_ref().is_some_and(|g| g.lot == lot && g.state < 2))
    }

    /// Where a caller stands, and which way the house is.
    fn doorstep(&self, pid: u32, lot: u32) -> Option<(Dest, V2)> {
        let org = self.lot(lot)?.origin();
        let (out, inside) = self.cache(lot)?.door?;
        Some((self.stand_by(pid, lot, 0, org + out, 1.6)?, org + inside))
    }

    /// Which household to call on: the chosen one, or whoever they like among those at home.
    fn whom_to_visit(&self, d: &Defs, pid: u32) -> Option<(u32, u32)> {
        let t = self.tick;
        let me = self.p(pid);
        let a = me.action.as_ref()?;
        let choice: u32 = a.order.choice.trim_end_matches("+stay").parse().unwrap_or(0);
        if choice != 0 {
            // Somebody in particular, or a particular house.
            if let Some(h) = self.people.get(choice).filter(|q| !q.dead).and_then(|q| self.homes.get(q.home)).filter(|h| h.lot != 0) {
                return Some((h.lot, choice));
            }
            if self.home_on(choice).is_some() {
                return Some((choice, 0));
            }
        }
        let mut best: Option<(f32, u32, u32)> = None;
        for h in self.homes.iter() {
            if h.lot == 0 || h.id == me.home || h.lot == me.lot {
                continue;
            }
            for m in &h.members {
                let q = self.p(*m);
                // Not those who are on their way out.
                if !self.is_in(*m, h.lot) || self.work_in(d, *m).is_some_and(|x| x < 2.0) || (me.stage.grown() && !q.stage.grown() && !self.is_kin(pid, *m)) {
                    continue;
                }
                let r = (pid ^ m.wrapping_mul(31) ^ day(t)) % 40;
                let age = if (me.stage >= Stage::Teen) != (q.stage >= Stage::Teen) { 25.0 } else { 0.0 };
                let score = self.friend(pid, *m) + self.romance(pid, *m).max(0.0) * 0.6 + r as f32 - age
                    + if *m == me.partner { 60.0 } else { 0.0 }
                    + if me.partner == 0 && q.partner == 0 && self.could_love(pid, *m) { 35.0 * self.attraction(d, pid, *m).max(0.0) } else { 0.0 }
                    + if self.is_kin(pid, *m) { 25.0 } else { 0.0 };
                if score > 12.0 && best.is_none_or(|b| score > b.0) {
                    best = Some((score, h.lot, *m));
                }
            }
        }
        best.map(|b| (b.1, b.2))
    }

    /// Step "visit". Phases: 0 set off, 1 at the door: ring, 2 waiting, 3 inside.
    pub fn visit(&mut self, d: &Defs, pid: u32, phase: u8) -> Flow {
        let t = self.tick;
        match phase {
            0 => {
                let Some((lot, host)) = self.whom_to_visit(d, pid) else { return Flow::Fail("nobody is at home".into()) };
                if self.p(pid).home != 0 && lot == self.home_lot(pid) {
                    return Flow::Fail("they live there".into());
                }
                if let Some(end) = self.rise(d, pid) {
                    return Flow::Wait(end);
                }
                let night = self.p(pid).action.as_ref().unwrap().order.choice.ends_with("+stay");
                let dest = match self.doorstep(pid, lot) {
                    Some(x) => x.0,
                    None => match self.random_spot(lot, Some(true)).or_else(|| self.random_spot(lot, None)) {
                        Some(x) => x,
                        None => return Flow::Fail("there is no way in".into()),
                    },
                };
                if !self.walk_to(d, pid, dest) {
                    return Flow::Fail("there is no way there".into());
                }
                self.release_slot(pid);
                let home = self.home_on(lot).map(|h| h.id).unwrap_or(0);
                self.pm(pid).guest = Some(Guest { lot, home, host, state: 0, since: t, until: 0, night });
                self.set_phase(pid, 1);
                let caption = match self.people.get(host) {
                    Some(q) => format!("going to see {}", q.first),
                    None => self.going_to(d, lot),
                };
                self.pm(pid).action.as_mut().unwrap().caption = caption;
                Flow::Walk
            }
            1 => {
                self.pm(pid).action.as_mut().unwrap().caption = "at the door".into();
                let Some(g) = self.p(pid).guest.clone() else { return Flow::Fail("the plan changed".into()) };
                if self.walks_in(pid, &g) {
                    return self.step_inside(d, pid);
                }
                if let Some((_, inside)) = self.doorstep(pid, g.lot) {
                    self.face(pid, inside);
                }
                self.play(d, pid, d.anim("ring_bell"), 12, false);
                self.event(json!({"t": t, "k": "doorbell", "who": pid, "lot": g.lot, "home": g.home}));
                self.count.add("doorbells");
                if let Some(x) = &mut self.pm(pid).guest {
                    x.state = 1;
                    x.since = t;
                }
                self.set_phase(pid, 2);
                Flow::Wait(t + 14)
            }
            2 => {
                let Some(g) = self.p(pid).guest.clone() else { return Flow::Fail("the plan changed".into()) };
                match g.state {
                    2 => return self.step_inside(d, pid),
                    3 => {
                        self.pm(pid).guest = None;
                        return Flow::Fail("they were not let in".into());
                    }
                    _ => {}
                }
                let waited = t - g.since;
                let coming = d.act_named("answer_door").is_some_and(|a| self.homes.get(g.home).is_some_and(|h| h.members.iter().any(|m| self.p(*m).lot == g.lot && (self.p(*m).acting() == Some(a) || self.p(*m).queue.iter().any(|o| o.act == a)))));
                let someone = self.homes.get(g.home).is_some_and(|h| h.members.iter().any(|m| self.is_in(*m, g.lot)));
                // The one who asked them is on the way home: that is worth a longer wait.
                let hurrying = d.act_named("go_home").is_some_and(|a| self.homes.get(g.home).is_some_and(|h| h.members.iter().map(|m| self.p(*m)).any(|h| h.stage >= Stage::Teen && (h.acting() == Some(a) || h.queue.iter().any(|o| o.act == a)))));
                let patience = if hurrying { 6 * PATIENCE } else if coming { 2 * PATIENCE } else { PATIENCE };
                if waited > patience || (!someone && !hurrying && waited > 60) {
                    self.count.add("nobody_opened");
                    self.pm(pid).guest = None;
                    let name = self.homes.get(g.home).map(|h| h.name.clone()).unwrap_or_default();
                    self.write_diary(pid, 1, format!("Rang the {name} bell for ages. Admired their door instead. Good door."));
                    return Flow::Fail("nobody opened".into());
                }
                if self.p(pid).anim.as_ref().is_some_and(|a| t >= a.t0 + a.dur) {
                    self.pm(pid).anim = None;
                }
                if waited > 120 && waited < 134 {
                    self.play(d, pid, d.anim("ring_bell"), 12, false);
                    self.event(json!({"t": t, "k": "doorbell", "who": pid, "lot": g.lot, "home": g.home}));
                }
                self.answer_call(d, pid, &g, waited);
                Flow::Wait(t + 14)
            }
            _ => Flow::Next,
        }
    }

    /// Party guests with the door open, and people who practically live there, do not wait.
    fn walks_in(&self, pid: u32, g: &Guest) -> bool {
        let party = self.party_at(g.lot).is_some_and(|p| p.guests.contains(&pid) && p.state < 2);
        party || g.state == 2
    }

    fn step_inside(&mut self, d: &Defs, pid: u32) -> Flow {
        let t = self.tick;
        let Some(g) = self.p(pid).guest.clone() else { return Flow::Fail("the plan changed".into()) };
        let dest = self.random_spot(g.lot, Some(true)).or_else(|| self.random_spot(g.lot, None));
        let Some(x) = dest else { return Flow::Fail("there is no way in".into()) };
        self.pm(pid).anim = None;
        if !self.walk_to(d, pid, x) {
            return Flow::Fail("there is no way in".into());
        }
        let mins = self.rng.range(80.0, 170.0);
        let p = self.pm(pid);
        p.trips.retain(|x| t - x.1 < 60_000 && x.0 != g.lot);
        p.trips.push((g.lot, t));
        p.stay = t + (mins * 10.0) as u32;
        let night = g.night;
        p.guest = Some(Guest { state: 2, since: t, until: t + if night { 14_400 } else { (mins * 10.0) as u32 }, ..g });
        self.count.add("visits");
        self.set_phase(pid, 3);
        Flow::Walk
    }

    /// Somebody inside gets up and goes to the door. In the player's own household there is time to answer first.
    fn answer_call(&mut self, d: &Defs, guest: u32, g: &Guest, waited: u32) {
        if waited < 20 || (g.home == self.settings.active && waited < 70) {
            return;
        }
        let Some(act) = d.act_named("answer_door") else { return };
        let Some(h) = self.homes.get(g.home) else { return };
        let members = h.members.clone();
        let coming = |w: &World, m: u32| {
            let q = w.p(m);
            let same = |o: &Order| o.act == act;
            q.action.as_ref().is_some_and(|a| same(&a.order)) || q.queue.iter().any(same)
        };
        if members.iter().any(|m| coming(self, *m)) {
            return;
        }
        let mut best: Option<(f32, u32)> = None;
        for m in members {
            if !self.is_in(m, g.lot) || self.autonomy_of(m) == 0 {
                continue;
            }
            let q = self.p(m);
            // Whoever cooks for a party does not leave the pan for a caller.
            let busy = q.pair != 0 || q.action.as_ref().is_some_and(|a| d.act(a.order.act).private || matches!(a.order.source, Source::Player | Source::Mind) || (d.act(a.order.act).group == "cook" && (waited < 130 || a.order.source == Source::Duty)));
            if busy {
                continue;
            }
            let shy = (q.has(d.trait_("shy")) || q.has(d.trait_("loner"))) as u8 as f32;
            let score = self.friend(m, guest) * 0.3 + if m == g.host { 30.0 } else { 0.0 } + if q.stage >= Stage::Teen { 10.0 } else { 0.0 } - 25.0 * shy
                - q.pos().dist(self.p(guest).pos());
            // The shy hope it goes away by itself.
            if shy > 0.0 && waited < 130 && m != g.host {
                continue;
            }
            if best.is_none_or(|b| score > b.0) {
                best = Some((score, m));
            }
        }
        if let Some((_, m)) = best {
            self.send_to_door(d, m, guest, act, Source::Duty, "");
        }
    }

    fn send_to_door(&mut self, d: &Defs, m: u32, guest: u32, act: ActKey, source: Source, choice: &str) {
        let id = self.new_id();
        let o = Order { id, act, target: Target::Person(guest), source, choice: choice.into(), expires: self.tick + 300, ..Default::default() };
        self.pm(m).queue.insert(0, o);
        if self.p(m).conv != 0 {
            self.leave_conv(d, m);
        }
        self.interrupt(d, m);
        if self.p(m).action.is_none() && self.p(m).shift.is_none() && self.p(m).walk.is_none() {
            self.pm(m).next = self.tick + 1;
        }
    }

    /// Step "let_in": the caller has been reached. Result 1 = come in, 0 = not today.
    pub fn let_in(&mut self, d: &Defs, pid: u32) -> Flow {
        let t = self.tick;
        let a = self.p(pid).action.as_ref().unwrap();
        let (choice, target) = (a.order.choice.clone(), a.order.target);
        let Target::Person(guest) = target else { return Flow::Next };
        let Some(g) = self.p(guest).guest.clone().filter(|g| g.state == 1) else {
            self.pm(pid).action.as_mut().unwrap().n = 1.0;
            return Flow::Next;
        };
        let yes = match choice.as_str() {
            "no" => false,
            "yes" => true,
            _ => self.welcome(d, pid, guest, &g),
        };
        let (me, them) = (self.p(pid).pos(), self.p(guest).pos());
        self.face(pid, them);
        self.face(guest, me);
        // Everybody waiting on the step is meant.
        let all: Vec<u32> = self.people.iter().filter(|q| !q.dead && q.guest.as_ref().is_some_and(|x| x.lot == g.lot && x.state == 1)).map(|q| q.id).collect();
        for q in all {
            self.pm(q).guest.as_mut().unwrap().state = if yes { 2 } else { 3 };
            self.event(json!({"t": t, "k": if yes { "let_in" } else { "turned_away" }, "who": q, "by": pid, "lot": g.lot}));
            self.pm(q).next = self.p(q).next.min(t + 8);
            if !yes {
                self.count.add("turned_away");
                self.befriend(d, q, pid, -3.0, 0.0);
                self.buff(d, q, d.buff("turned_away"), pid, "");
                let n = self.p(pid).first.clone();
                self.write_diary(q, 2, format!("{n} opened the door, looked at me, and closed it again. Efficient."));
            } else if self.rel(q, pid).is_none() {
                self.rel_mut(q, pid);
                self.event(json!({"t": t, "k": "met", "who": q, "with": pid}));
            }
        }
        self.emote(d, pid, if yes { "wave" } else { "shake_head" });
        if yes {
            self.emote(d, guest, "wave");
        }
        self.pm(pid).action.as_mut().unwrap().n = yes as u8 as f32;
        Flow::Next
    }

    /// Would they open up for this caller, at this hour?
    fn welcome(&mut self, _d: &Defs, pid: u32, guest: u32, g: &Guest) -> bool {
        let f = self.friend(pid, guest);
        let near = self.is_kin(pid, guest) || self.p(pid).partner == guest || g.night;
        let h = self.hour();
        let late = !(7.0..22.0).contains(&h);
        if near {
            return f > -45.0;
        }
        let expected = self.homes.get(g.home).is_some_and(|h| h.members.iter().any(|m| *m != pid && self.friend(*m, guest) > 20.0));
        f > -22.0 && (!late || f > 45.0) || (expected && f > -40.0 && !late)
    }

    /// Is this person a guest where they are now?
    pub fn guest_here(&self, pid: u32) -> bool {
        let p = self.p(pid);
        p.lot != 0 && p.guest.as_ref().is_some_and(|g| g.lot == p.lot && g.state == 2)
    }

    /// How fitting it is for a guest to help themselves to this. 1 = go ahead.
    pub fn manners(&self, d: &Defs, p: &Person, it: &InteractionDef) -> f32 {
        if p.lot == 0 || self.home_on(p.lot).is_none_or(|h| h.id == p.home) {
            return 1.0;
        }
        let night = p.guest.as_ref().is_some_and(|g| g.night);
        match d.activities[it.activity.i()].id.as_str() {
            "sleep" if night => 1.0,
            "sleep" => 0.0,
            "wash" if it.private => if night { 0.6 } else { 0.0 },
            "groom" | "computer" | "code" | "admin" | "study" | "write" => 0.1,
            "cook" => if night { 0.4 } else { 0.06 },
            "exercise" | "craft" | "nap" => 0.25,
            _ => 1.0,
        }
    }

    /// Every few minutes for people in somebody else's home: time to go?
    pub fn guest_minute(&mut self, d: &Defs, pid: u32) {
        let t = self.tick;
        let p = self.p(pid);
        let Some(g) = p.guest.clone() else { return };
        let travel = |o: &Order| d.act(o.act).activity == d.k.travel || d.act(o.act).activity == d.activity("visit");
        let moving = p.action.as_ref().is_some_and(|a| travel(&a.order)) || p.queue.iter().any(travel);
        if g.state != 2 {
            if !moving {
                self.pm(pid).guest = None;
            }
            return;
        }
        if p.lot != g.lot {
            if !moving {
                self.pm(pid).guest = None;
            }
            return;
        }
        if p.walk.is_some() || p.pair != 0 || moving || p.party != 0 || p.asleep || p.home == 0 {
            return;
        }
        if matches!(p.mode(), Source::Player | Source::Mind) && p.action.is_some() {
            return;
        }
        let h = self.hour();
        let hosts = self.homes.get(g.home).map(|h| h.members.iter().filter(|m| self.is_in(**m, g.lot)).count()).unwrap_or(0);
        let late = !g.night && !(6.5..22.0).contains(&h);
        let over = t > g.until + if p.conv != 0 { 500 } else { 60 };
        if late || over || (hosts == 0 && t > g.since + 200 && !g.night) {
            self.say_goodbye(d, pid);
        }
    }

    pub fn say_goodbye(&mut self, d: &Defs, pid: u32) {
        let Some(g) = self.pm(pid).guest.take() else { return };
        if self.p(pid).conv != 0 {
            self.leave_conv(d, pid);
        }
        self.emote(d, pid, "wave");
        let host = self.homes.get(g.home).map(|h| h.members.iter().copied().filter(|m| self.is_in(*m, g.lot)).max_by(|a, b| self.friend(pid, *a).total_cmp(&self.friend(pid, *b)).then(b.cmp(a))));
        if let Some(Some(q)) = host {
            self.befriend(d, pid, q, 1.5, 0.0);
            if self.tick - g.since > 600 {
                self.buff(d, pid, d.buff("nice_visit"), q, "");
                self.buff(d, q, d.buff("nice_visit"), pid, "");
            }
        }
        self.send_home(d, pid);
    }

    // ---- by phone and by plan ----

    /// Can `pid` ask `to` over, out, or to stay? In words when not.
    pub fn may_invite(&self, pid: u32, to: u32, what: &str) -> Result<(), String> {
        let q = self.alive(to)?;
        self.alive(pid)?;
        if pid == to {
            return Err("That is themselves".into());
        }
        if q.home == self.p(pid).home {
            return Err("They live together already".into());
        }
        if q.stage.small() {
            return Err(format!("{} is too little to go out alone", q.first));
        }
        let Some(r) = self.rel(pid, to) else { return Err(format!("{} does not know them yet", self.p(pid).first)) };
        let ok = match what {
            "date" => self.could_love(pid, to) && (r.romance > 8.0 || q.partner == pid) && r.friend > -5.0,
            "stay" => q.partner == pid || r.friend > 28.0 || self.is_kin(pid, to),
            _ => r.friend > -10.0,
        };
        if !ok {
            return Err(if what == "date" && !self.could_love(pid, to) { "That is not on the cards for these two".into() } else { format!("{} would rather not", q.first) });
        }
        if what != "party" && what != "phone" {
            if q.out || self.on_duty(to) {
                return Err(format!("{} is busy at the moment", q.first));
            }
            if q.asleep {
                return Err(format!("{} is asleep", q.first));
            }
        }
        Ok(())
    }

    /// Ask somebody over, or to meet at another lot. They set off at once.
    pub fn invite(&mut self, d: &Defs, pid: u32, guest: u32, lot: u32, stay: bool) -> Result<(), String> {
        self.may_invite(pid, guest, if stay { "stay" } else { "invite" })?;
        let mine = self.home_lot(pid);
        let lot = if lot == 0 { mine } else { lot };
        if lot == 0 || self.lot(lot).is_none() {
            return Err("There is no place to invite them to".into());
        }
        if lot == mine {
            let act = d.act_named("visit").ok_or("Nobody visits here")?;
            let choice = if stay { format!("{lot}+stay") } else { lot.to_string() };
            self.send(d, guest, act, choice, Source::Duty);
            // Who asks somebody round does not wander off.
            if let Some(out) = d.k.go_out {
                let t = self.tick;
                self.pm(pid).avoid.push((out, 0, t + 3_000));
            }
            if self.p(pid).mode() == Source::Auto && self.p(pid).pair == 0 && (self.p(pid).lot != mine || self.p(pid).acting() == d.act_named("go_out")) {
                self.interrupt(d, pid);
                let _ = self.send_to(d, pid, mine, Source::Duty);
            }
        } else {
            self.send_to(d, guest, lot, Source::Duty)?;
        }
        self.count.add("invited");
        Ok(())
    }

    fn send(&mut self, d: &Defs, pid: u32, act: ActKey, choice: String, source: Source) {
        let id = self.new_id();
        self.pm(pid).queue.insert(0, Order { id, act, source, choice, ..Default::default() });
        if self.p(pid).pair == 0 && (source == Source::Player || self.p(pid).mode() == Source::Auto) {
            self.interrupt(d, pid);
        }
        if self.p(pid).action.is_none() && self.p(pid).shift.is_none() && self.p(pid).walk.is_none() {
            self.pm(pid).next = self.tick + 1;
        }
    }

    /// Send a person to any lot in the right manner: home, visiting, or out.
    pub fn send_to(&mut self, d: &Defs, pid: u32, lot: u32, source: Source) -> Result<(), String> {
        self.alive(pid)?;
        let l = self.lot(lot).ok_or("There is no such place")?;
        let (act, choice) = if lot == self.home_lot(pid) {
            ("go_home", String::new())
        } else if l.kind == "home" {
            if self.home_on(lot).is_none() {
                return Err("Nobody lives there".into());
            }
            ("visit", lot.to_string())
        } else {
            ("go_out", lot.to_string())
        };
        let act = d.act_named(act).ok_or("Nobody knows how to walk")?;
        self.send(d, pid, act, choice, source);
        Ok(())
    }

    /// Several people set off together, at the pace of the slowest.
    pub fn travel(&mut self, d: &Defs, people: &[u32], lot: u32) -> Result<(), String> {
        if people.is_empty() || people.len() > 8 {
            return Err("Between one and eight people".into());
        }
        for p in people {
            let q = self.alive(*p)?;
            if q.out {
                return Err(format!("{} is away", q.first));
            }
        }
        // Babies go in somebody's arms, one each.
        let babies: Vec<u32> = people.iter().copied().filter(|p| self.p(*p).stage == Stage::Baby).collect();
        let mut arms = vec![];
        for b in &babies {
            let q = self.p(*b);
            let by = people.iter().copied().find(|p| {
                let r = self.p(*p);
                r.stage.grown() && r.lot == q.lot && !arms.iter().any(|a: &(u32, u32)| a.0 == *p) && (q.carrier == *p || q.carrier == 0 && self.in_arms(*p) == 0)
            });
            match by {
                Some(p) => arms.push((p, *b)),
                None => return Err(format!("{} would have to be carried, and nobody in the group has a free arm", q.first)),
            }
        }
        let people: Vec<u32> = people.iter().copied().filter(|p| !babies.contains(p)).collect();
        let people = &people[..];
        let slow = people.iter().map(|p| self.pace(d, *p)).fold(9.0, f32::min);
        for p in people {
            self.send_to(d, *p, lot, Source::Player)?;
            self.pm(*p).pace = slow;
        }
        for (p, b) in arms {
            let Some(act) = d.act_named("pick_up_small").filter(|_| self.p(b).carrier != p) else { continue };
            let id = self.new_id();
            self.pm(p).queue.insert(0, Order { id, act, target: Target::Person(b), source: Source::Player, ..Default::default() });
        }
        Ok(())
    }

    /// Step "phone": the talk itself, both ends. Result 0 = no answer.
    pub fn phone(&mut self, d: &Defs, pid: u32) -> Flow {
        let t = self.tick;
        let target = self.p(pid).action.as_ref().unwrap().order.target;
        let to = match target {
            Target::Person(q) => q,
            _ => {
                // Whoever comes to mind first.
                let mut best: Option<(f32, u32)> = None;
                for r in self.rels.iter().filter(|r| r.a == pid || r.b == pid) {
                    let q = if r.a == pid { r.b } else { r.a };
                    if self.may_invite(pid, q, "phone").is_err() || self.p(q).lot == self.p(pid).lot && !self.p(q).out || self.p(q).stage < Stage::Teen {
                        continue;
                    }
                    let s = r.friend + r.romance.max(0.0) + ((t / 600 + q * 7) % 30) as f32 + if self.is_kin(pid, q) { 15.0 } else { 0.0 };
                    if best.is_none_or(|b| s > b.0) {
                        best = Some((s, q));
                    }
                }
                best.map(|b| b.1).unwrap_or(0)
            }
        };
        let answers = to != 0 && self.may_invite(pid, to, "phone").is_ok() && {
            let q = self.p(to);
            !q.asleep && q.conv == 0 && !(q.out && self.on_duty(to))
        };
        self.pm(pid).action.as_mut().unwrap().n = answers as u8 as f32;
        if !answers {
            return Flow::Next;
        }
        self.count.add("calls");
        self.event(json!({"t": t, "k": "phone", "who": pid, "with": to}));
        self.befriend(d, pid, to, 2.2, 0.0);
        self.rel_mut(pid, to).last = t;
        self.add_need(to, Need::Company, 18.0);
        self.buff(d, pid, d.buff("call_home"), to, "");
        if self.rng.chance(0.4) {
            let (a, b) = (self.p(pid).first.clone(), self.p(to).first.clone());
            self.write_diary(pid, 1, format!("Rang {b}. We said goodbye four times and then talked for another half hour."));
            self.write_diary(to, 1, format!("{a} rang. I walked about the whole time. I think I was in the pantry at one point."));
        }
        Flow::Next
    }

    pub fn q_contacts(&self, d: &Defs, pid: u32) -> Result<Value, String> {
        self.alive(pid)?;
        let mut l: Vec<(f32, Value)> = vec![];
        for r in self.rels.iter().filter(|r| r.a == pid || r.b == pid) {
            let Some(q) = self.people.get(if r.a == pid { r.b } else { r.a }) else { continue };
            if q.dead || q.stage.small() {
                continue;
            }
            let can = |w: &str| self.may_invite(pid, q.id, w).is_ok();
            let place = if q.out {
                "away".to_string()
            } else if q.lot == 0 {
                "out in the street".into()
            } else if q.lot == self.home_lot(q.id) {
                "at home".into()
            } else {
                self.lot(q.lot).map(|l| l.name.clone()).unwrap_or_default()
            };
            let why = self.may_invite(pid, q.id, "invite").err();
            l.push((r.friend + r.romance.max(0.0), json!({"id": q.id, "name": q.name(), "label": self.label(pid, q.id), "friend": r.friend.round(), "romance": r.romance.round(),
                "where": place, "doing": self.doing(d, q.id), "can": {"call": can("phone"), "invite": can("invite"), "party": can("party"), "date": can("date"), "stay": can("stay"), "travel": q.home == self.p(pid).home || can("invite")}, "why": why})));
        }
        l.sort_by(|a, b| b.0.total_cmp(&a.0));
        Ok(Value::Array(l.into_iter().map(|x| x.1).collect()))
    }

    /// Commands about the front door.
    pub fn answer_door(&mut self, d: &Defs, pid: u32, guest: u32, yes: bool) -> Result<(), String> {
        let q = self.alive(guest)?;
        let Some(g) = q.guest.clone().filter(|g| g.state == 1) else { return Err(format!("{} is not at the door", q.first)) };
        let p = self.alive(pid)?;
        if p.lot != g.lot || !p.present() || p.home != g.home {
            return Err(format!("{} is not at home", p.first));
        }
        if p.stage.small() {
            return Err(format!("{} cannot reach the handle", p.first));
        }
        let act = d.act_named("answer_door").ok_or("There is no door")?;
        self.send_to_door(d, pid, guest, act, Source::Player, if yes { "yes" } else { "no" });
        Ok(())
    }
}
