//! Family life beyond conversations: candles, vows, a last plea, funerals, wills, moving out, divorce, retiring.
use crate::clock::*;
use crate::defs::*;
use crate::exec::Flow;
use crate::keys::*;
use crate::math::*;
use crate::person::*;
use crate::place::ItemLoc;
use crate::state::*;
use serde_json::json;

impl World {
    /// Do the lives of this household move on by themselves?
    pub fn lives_on(&self, home: u32) -> bool {
        home == self.settings.active || self.settings.neighbours
    }
    /// Is it the player who decides the big things here?
    pub fn played(&self, home: u32) -> bool {
        home != 0 && home == self.settings.active
    }
    pub fn population(&self) -> usize {
        self.people.iter().filter(|p| !p.dead && p.regular.is_none()).count()
    }

    // ---- birthdays ----

    /// Send somebody to their candles.
    pub fn light_candles(&mut self, d: &Defs, pid: u32) {
        let Some(act) = d.act_named("blow_candles") else { return };
        let p = self.p(pid);
        let ok = p.present() && !p.asleep && p.pair == 0 && p.lot != 0 && p.stage > Stage::Toddler && p.guest.as_ref().is_none_or(|g| g.state == 2);
        let busy = p.acting() == Some(act) || p.queue.iter().any(|o| o.act == act) || matches!(p.mode(), Source::Player | Source::Mind);
        // Two birthdays in one house: one cake after the other, or each calls the other away from the candles for ever.
        let taken = self.others_here(pid).iter().any(|q| self.p(*q).acting() == Some(act));
        if ok && !busy && !taken {
            self.order_now(d, pid, act, Target::None, Source::Duty);
        }
    }

    /// Every few minutes for those whose birthday it is: cake towards evening, and no way round it by night.
    pub fn cake_minute(&mut self, d: &Defs, pid: u32) {
        let h = self.hour();
        let p = self.p(pid);
        if p.party != 0 && h < 21.0 {
            return;
        }
        // At the guest house, or late for whatever reason: the year turns without candles.
        if self.lodging(pid) || p.age > d.stages[p.stage as usize].days + 1.6 {
            self.birthday(d, pid);
            return;
        }
        let small = p.stage.small();
        let home = p.lot != 0 && p.lot == self.home_lot(pid);
        if (17.0..20.8).contains(&h) && home && !small {
            let soon = self.parties.iter().any(|q| q.state < 2 && q.kind == "birthday" && q.home == p.home);
            if !soon && self.autonomy_of(pid) > 0 {
                self.light_candles(d, pid);
            }
        } else if (small && h >= 9.0) || !(6.0..21.0).contains(&h) {
            if !p.out || small {
                self.birthday(d, pid);
            }
        }
    }

    /// Step "gather": everybody about comes to stand round. Step "share_cake": a slice for each.
    pub fn gather(&mut self, d: &Defs, pid: u32) -> Flow {
        let Some(act) = d.act_named("gather_round") else { return Flow::Next };
        let p = self.p(pid);
        let (lot, party) = (p.lot, p.party);
        self.say(d, pid, 0, "gather", "together");
        for q in self.others_here(pid) {
            let o = self.p(q);
            let mine = (party != 0 && o.party == party) || o.home == p_home(self, pid);
            if !mine || o.asleep || o.stage.small() || o.lot != lot || o.pair != 0 || self.autonomy_of(q) == 0 || matches!(o.mode(), Source::Player | Source::Mind) {
                continue;
            }
            if o.action.as_ref().is_some_and(|a| d.act(a.order.act).private) || o.guest.as_ref().is_some_and(|g| g.state != 2) {
                continue;
            }
            self.order_now(d, q, act, Target::Person(pid), Source::Duty);
        }
        Flow::Next
    }

    pub fn share_cake(&mut self, d: &Defs, pid: u32) -> Flow {
        let t = self.tick;
        let (Some(eat), Some(recipe)) = (d.act_named("eat_food"), RecipeKey::find(&d.names, "celebration_cake")) else { return Flow::Next };
        let lot = self.p(pid).lot;
        let made = self.p(pid).action.as_ref().unwrap().made.clone();
        let cake = made.into_iter().find(|i| self.items.get(*i).is_some());
        let table = cake.and_then(|i| match self.items.get(i)?.loc {
            ItemLoc::On(o, ..) => Some(o),
            _ => None,
        });
        if let Some(i) = cake {
            self.remove_item(i);
        }
        let mut who = self.others_here(pid);
        who.retain(|q| {
            let o = self.p(*q);
            o.acting().is_some() && o.acting() == d.act_named("gather_round")
        });
        who.push(pid);
        let recipe_plate = d.recipes[recipe.i()].plate;
        for q in who {
            let Some((o, s, p)) = table.and_then(|x| self.free_point(d, x, "").map(|f| (x, f.0, f.1))) else { break };
            let i = self.make_item(d, recipe_plate, ItemLoc::On(o, s, p), lot, q);
            let x = self.items.get_mut(i).unwrap();
            x.recipe = recipe;
            x.quality = 72.0;
            x.claim = q;
            let id = self.new_id();
            self.pm(q).queue.insert(0, Order { id, act: eat, target: Target::Item(i), source: Source::Duty, expires: t + 900, ..Default::default() });
            self.buff(d, q, d.buff("cake_day"), pid, "");
        }
        self.party_hit(d, pid, "candles", 1.0);
        self.event(json!({"t": t, "k": "cake", "who": pid, "lot": lot}));
        Flow::Next
    }

    // ---- vows ----

    /// Step "vows". Phases: 0 stand opposite and kiss, 1 wait for the scene, then they are married.
    pub fn vows(&mut self, d: &Defs, pid: u32, phase: u8) -> Flow {
        let t = self.tick;
        let Target::Person(q) = self.p(pid).action.as_ref().unwrap().order.target else { return Flow::Next };
        if self.rel(pid, q).is_none_or(|r| r.bond == Bond::Married) || !self.could_love(pid, q) || self.p(q).dead {
            return Flow::Next;
        }
        if phase == 0 {
            if self.p(q).posture == Posture::Stand && self.p(q).shift.is_none() {
                self.begin_pair(d, 0, pid, q, "kiss");
            }
            self.set_phase(pid, 1);
            return Flow::Wait(t + 5);
        }
        if self.p(pid).pair != 0 && t - self.p(pid).action.as_ref().unwrap().t0 < 200 {
            return Flow::Wait(t + 8);
        }
        let lot = self.p(pid).lot;
        self.social_event(d, "marry", pid, q, true);
        self.count.add("weddings");
        self.party_hit(d, pid, "vows", 1.0);
        self.party_hit(d, pid, "kiss", 1.0);
        self.event(json!({"t": t, "k": "wedding", "a": pid, "b": q, "lot": lot}));
        for g in self.others_here(pid) {
            if self.p(g).party == self.p(pid).party && self.p(g).party != 0 && g != q {
                self.emote(d, g, "cheer");
                self.buff(d, g, d.buff("saw_wedding"), pid, "");
            }
        }
        if self.p(q).acting().is_some() && self.p(q).acting() == d.act_named("await_vows") {
            self.interrupt(d, q);
        }
        Flow::Next
    }

    // ---- the last hour ----

    /// Death does not come out of nowhere: there is an hour or two in which somebody may plead, once in a life.
    pub fn start_dying(&mut self, d: &Defs, pid: u32, cause: &str) {
        let t = self.tick;
        let p = self.p(pid);
        if p.dead || p.dying != 0 {
            return;
        }
        if p.pled || p.out {
            self.die(d, pid, cause);
            return;
        }
        let until = t + 1_200;
        let p = self.pm(pid);
        p.dying = until;
        p.cause = cause.into();
        let lying = p.posture == Posture::Lie;
        if !lying {
            if let Some(act) = d.act_named("slip_away") {
                self.order_now(d, pid, act, Target::None, Source::Duty);
            }
        }
        self.event(json!({"t": t, "k": "plea", "who": pid, "until": until, "cause": cause}));
        let s = format!("{} is slipping away ({cause}). Somebody who loves them may plead for more time.", self.p(pid).first);
        self.notice("danger", pid, s);
    }

    pub fn dying_minute(&mut self, d: &Defs, pid: u32) {
        let t = self.tick;
        let p = self.p(pid);
        let (until, lot, cause) = (p.dying, p.lot, p.cause.clone());
        if t >= until {
            self.pm(pid).dying = 0;
            self.die(d, pid, &cause);
            return;
        }
        if (t / 10) % 5 != 0 || self.p(pid).pled || (self.played(p.home) && until - t > 900) {
            return;
        }
        let Some(act) = d.act_named("plead") else { return };
        if self.people.iter().any(|q| q.queue.iter().any(|o| o.act == act) || q.acting() == Some(act)) {
            return;
        }
        let mut best: Option<(f32, u32)> = None;
        for s in self.spots.iter().filter(|s| s.here && s.lot == lot && s.id != pid) {
            let q = self.p(s.id);
            let love = self.friend(s.id, pid) + self.romance(s.id, pid).max(0.0) + if self.is_kin(s.id, pid) { 20.0 } else { 0.0 };
            if q.asleep && self.p(pid).stage != Stage::Elder {
                continue;
            }
            if love > 35.0 && q.stage >= Stage::Child && q.pair == 0 && self.autonomy_of(s.id) > 0 && q.mode() != Source::Player && best.is_none_or(|b| love > b.0) {
                best = Some((love, s.id));
            }
        }
        if let Some((_, q)) = best {
            self.order_now(d, q, act, Target::Person(pid), Source::Duty);
        }
    }

    /// Step "plead": one try, for one life.
    pub fn plead(&mut self, d: &Defs, pid: u32) -> Flow {
        let t = self.tick;
        let Target::Person(q) = self.p(pid).action.as_ref().unwrap().order.target else { return Flow::Next };
        let o = self.p(q);
        if o.dead || o.dying == 0 || o.pled {
            return Flow::Fail("there is nothing left to plead for".into());
        }
        let love = self.friend(pid, q) + self.romance(pid, q).max(0.0) * 0.5;
        let won = self.rng.chance((0.28 + love * 0.0035).clamp(0.2, 0.75));
        let more = self.rng.range(3.0, 6.0);
        self.count.add(if won { "pleas_won" } else { "pleas_lost" });
        let (na, nb) = (self.p(pid).first.clone(), self.p(q).first.clone());
        let x = self.pm(q);
        x.pled = true;
        if won {
            x.dying = 0;
            x.lifespan = x.lifespan.max(x.age + more);
            x.starving = 0.0;
            x.needs[0] = x.needs[0].max(45.0);
            x.needs[1] = x.needs[1].max(30.0);
            x.cause.clear();
            self.end_action(d, q, false);
            self.pm(q).next = t + 10;
            self.buff(d, q, d.buff("second_chance"), pid, "");
            self.buff(d, pid, d.buff("second_chance"), q, "");
            self.befriend(d, pid, q, 10.0, 0.0);
            self.notice("family", q, format!("{na} pleaded for {nb}, and was heard."));
            self.note(d, q, 5, "saw_door", pid, "");
            self.note(d, pid, 5, "pleaded", q, "");
        } else {
            x.dying = x.dying.min(t + 120);
            self.notice("danger", q, format!("{na} pleaded for {nb}. The answer was kind, but it was no."));
            self.note(d, pid, 5, "pleaded_lost", q, "");
        }
        Flow::Next
    }

    /// What the last one of a household leaves: the funeral is paid, relations in town who kept in touch get a small share,
    /// week by week; the rest goes to people and causes outside the town.
    pub fn inherit(&mut self, d: &Defs, pid: u32) {
        let home = self.p(pid).home;
        let Some(h) = self.homes.get(home) else { return };
        if h.members.iter().any(|m| *m != pid && !self.p(*m).dead) || h.funds <= 0 {
            return;
        }
        let funds = h.funds;
        let near = |w: &World, q: u32| w.friend(pid, q) >= 25.0 && w.people.get(q).is_some_and(|q| !q.dead && q.home != home && q.home != 0 && q.stage > Stage::Toddler);
        let mut heirs: Vec<u32> = self.p(pid).children.iter().copied().filter(|c| near(self, *c)).collect();
        if heirs.is_empty() {
            heirs = self.people.iter().map(|q| q.id).filter(|q| near(self, *q) && self.is_kin(pid, *q)).take(3).collect();
        }
        self.money(home, -funds, "an estate settled");
        let n = self.p(pid).name();
        let rest = funds - d.tune("funeral_cost", 600.0) as i32;
        if heirs.is_empty() || rest < 400 {
            self.news("town", pid, home, format!("The estate of {n} paid for the flowers. What was left went to the pond."));
            return;
        }
        for x in heirs.iter().copied() {
            let close = (self.friend(pid, x) / 100.0).clamp(0.25, 1.0);
            let share = rest as f32 / heirs.len() as f32 * d.tune("estate_share", 0.2) * close;
            let part = (share.min(d.tune("estate_most", 1_200.0) * close) / 4.0) as i32;
            if part >= 10 {
                self.legacies.push(Legacy { heir: x, from: n.clone(), part, left: 4 });
                self.note(d, x, 3, "legacy", 0, &n);
            }
        }
        self.count.add("inheritances");
    }

    /// Every Monday a letter from the solicitor, while there are any.
    pub fn pay_legacies(&mut self) {
        let mut l = std::mem::take(&mut self.legacies);
        l.retain_mut(|x| {
            let Some(home) = self.people.get(x.heir).filter(|p| !p.dead).map(|p| p.home) else { return false };
            self.money(home, x.part, &format!("from the estate of {}", x.from));
            x.left = x.left.saturating_sub(1);
            x.left > 0
        });
        self.legacies = l;
    }

    /// Eleven in the morning after: whoever cared comes to the grave.
    pub fn funerals(&mut self, d: &Defs) {
        let t = self.tick;
        let due: Vec<(u32, u32, u32)> = self.rites.iter().copied().filter(|r| r.0 <= t).collect();
        self.rites.retain(|r| r.0 > t);
        for (_, grave, dead) in due {
            let Some(o) = self.objects.get(grave) else { continue };
            let lot = o.lot;
            let Some(act) = d.act_named("mourn_together") else { continue };
            let mut came = 0;
            for q in self.people.iter().map(|q| q.id).collect::<Vec<_>>() {
                let p = self.p(q);
                let love = self.friend(q, dead) + self.romance(q, dead).max(0.0) + if self.is_kin(q, dead) { 40.0 } else { 0.0 };
                if p.dead || p.out || p.asleep || self.on_duty(q) || p.stage < Stage::Child || love < 30.0 || self.autonomy_of(q) == 0 || self.last_minder(q) || p.party != 0 || p.dying != 0 {
                    continue;
                }
                if came >= 14 {
                    break;
                }
                came += 1;
                self.order_now(d, q, act, Target::Object(grave), Source::Duty);
            }
            self.count.add("funerals");
            let n = self.p(dead).name();
            let home = self.p(dead).home;
            self.event(json!({"t": t, "k": "funeral", "who": dead, "grave": grave, "lot": lot}));
            self.news("death", dead, home, format!("{n} was laid to rest. {came} people came, and it did not rain."));
        }
    }

    // ---- who lives with whom ----

    pub fn vacant_lots(&self) -> Vec<u32> {
        self.lots.iter().filter(|l| l.kind == "home" && self.home_on(l.id).is_none()).map(|l| l.id).collect()
    }

    /// Some members start a household of their own, with a fair share of the money.
    pub fn split_household(&mut self, d: &Defs, people: &[u32], lot: u32, name: &str) -> Result<u32, String> {
        let first = *people.first().ok_or("Nobody was named")?;
        self.alive(first)?;
        // Named twice is one person.
        let mut people = people.to_vec();
        people.sort_unstable();
        people.dedup();
        let people = &people[..];
        let home = self.p(first).home;
        for p in people {
            if self.alive(*p)?.home != home {
                return Err("They have to live together now".into());
            }
        }
        let old = self.homes.get(home).ok_or("There is no such household")?;
        if old.members.len() <= people.len() {
            return Err("Somebody has to stay behind; move the whole household instead".into());
        }
        if !people.iter().any(|p| self.p(*p).stage >= Stage::Teen) {
            return Err("Somebody grown has to go along".into());
        }
        let lot = if lot == 0 { *self.vacant_lots().first().ok_or("No home is free")? } else { lot };
        self.vacant(lot)?;
        let (funds, all) = (old.funds, old.members.len() as i32);
        let share = funds / all * people.len() as i32;
        let name = if name.trim().is_empty() { self.p(first).last.clone() } else { name.trim().to_string() };
        let name = crate::sane::name(&name)?;
        let id = self.new_id();
        self.homes.insert(Household { id, name: name.clone(), lot, funds: 0, power: true, water: true, autonomy: 255, ..Default::default() });
        if share > 0 {
            self.money(home, -share, &format!("a share for {}", self.p(first).first));
            self.money(id, share, "a fair share of the savings");
        }
        for p in people {
            self.move_person(d, *p, id);
        }
        self.count.add("moved_out");
        self.rev += 1;
        self.event(json!({"t": self.tick, "k": "moved_in", "home": id, "lot": lot}));
        let place = self.lot(lot).map(|l| l.name.clone()).unwrap_or_default();
        self.notice("family", first, format!("{} has moved into {place}.", self.p(first).name()));
        Ok(id)
    }

    pub fn merge_households(&mut self, d: &Defs, from: u32, into: u32) -> Result<(), String> {
        let a = self.homes.get(from).ok_or("There is no such household")?.members.clone();
        self.homes.get(into).ok_or("There is no such household")?;
        if from == into {
            return Err("That is one household already".into());
        }
        if self.crowd(from) + self.crowd(into) > 8 {
            return Err("The house is full: eight is the most".into());
        }
        let debts = self.homes.get(from).map(|h| (h.bills.due, h.debt)).unwrap_or_default();
        for p in a {
            self.move_person(d, p, into);
        }
        let h = self.homes.get_mut(into).unwrap();
        h.debt += debts.0 + debts.1;
        self.sweep_homes();
        Ok(())
    }

    /// Households without members are struck off; their homes are free again.
    pub fn sweep_homes(&mut self) {
        let empty: Vec<(u32, u32)> = self.homes.iter().filter(|h| h.members.is_empty() && h.id != self.settings.active).map(|h| (h.id, h.lot)).collect();
        for (id, lot) in empty {
            self.homes.remove(id);
            self.rev += 1;
            self.event(json!({"t": self.tick, "k": "moved_out", "home": id, "lot": lot}));
        }
    }

    /// Out of town for good. They stay in the family tree.
    pub fn leave_town(&mut self, d: &Defs, pid: u32, why: &str) {
        let t = self.tick;
        if self.p(pid).dead {
            return;
        }
        self.end_action(d, pid, false);
        self.leave_conv(d, pid);
        self.release_slot(pid);
        self.lay_baby(d, pid);
        let home = self.p(pid).home;
        let p = self.pm(pid);
        p.dead = true;
        p.gone = true;
        p.died = t;
        p.cause = "moved away".into();
        p.queue.clear();
        p.walk = None;
        p.shift = None;
        p.job = None;
        p.due = 0;
        p.party = 0;
        p.guest = None;
        let partner = std::mem::take(&mut p.partner);
        if partner != 0 {
            self.pm(partner).partner = 0;
            self.rel_mut(pid, partner).bond = Bond::Ex;
        }
        self.mark_id(pid);
        if let Some(h) = self.homes.get_mut(home) {
            h.members.retain(|m| *m != pid);
        }
        for o in self.objects.iter_mut() {
            o.owners.retain(|w| *w != pid);
        }
        self.count.add("left_town");
        self.event(json!({"t": t, "k": "left_town", "who": pid}));
        let n = self.p(pid).name();
        self.news("moved", pid, home, format!("{n} has left Alderwick{why}."));
    }

    /// Two who are over do not share a roof for long.
    fn separate(&mut self, d: &Defs, a: u32, b: u32) {
        let home = self.p(a).home;
        let kids = |w: &World, x: u32| w.homes.get(home).map(|h| h.members.iter().filter(|m| w.p(**m).parents.contains(&x)).count()).unwrap_or(0);
        let (ka, kb) = (kids(self, a), kids(self, b));
        let go = if ka != kb { if ka < kb { a } else { b } } else if self.rng.chance(0.5) { a } else { b };
        let mut with = vec![go];
        // Children who are only theirs come along.
        let other = if go == a { b } else { a };
        for m in self.homes.get(home).map(|h| h.members.clone()).unwrap_or_default() {
            let q = self.p(m);
            if q.parents.contains(&go) && !q.parents.contains(&other) && !q.stage.grown() {
                with.push(m);
            }
        }
        if self.homes.get(home).is_none_or(|h| h.members.len() <= with.len()) {
            return;
        }
        self.count.add("separations");
        if self.split_household(d, &with, 0, "").is_ok() {
            return;
        }
        // No empty home: a sofa with kin or friends, or a train.
        let mut best: Option<(f32, u32)> = None;
        for q in self.people.iter().filter(|q| !q.dead && q.home != home && q.home != 0 && q.stage.grown()) {
            if self.homes.get(q.home).is_none_or(|h| h.lot == 0 || h.members.len() + with.len() > 6 || self.played(h.id)) {
                continue;
            }
            let s = self.friend(go, q.id) + if self.is_kin(go, q.id) { 60.0 } else { 0.0 };
            if s > 40.0 && best.is_none_or(|b| s > b.0) {
                best = Some((s, q.home));
            }
        }
        match best {
            Some((_, h)) => {
                for x in with {
                    self.move_person(d, x, h);
                }
                let s = format!("{} has moved in with the {} household for now.", self.p(go).first, self.homes.get(h).unwrap().name);
                self.notice("family", go, s);
            }
            None => {
                for x in with {
                    self.leave_town(d, x, " to start over");
                }
            }
        }
    }

    pub fn retire(&mut self, d: &Defs, pid: u32) -> Result<(), String> {
        let p = self.alive(pid)?;
        if p.stage != Stage::Elder {
            return Err(format!("{} is too young to retire", p.first));
        }
        let j = p.job.as_ref().ok_or("There is no job to retire from")?;
        if j.until != 0 {
            return Err("Not in the middle of a shift".into());
        }
        let c = &d.careers[j.career.i()];
        let pay = self.rank(d, j).pay;
        let title = self.rank(d, j).title.clone();
        let p = self.pm(pid);
        p.job = None;
        p.pension = (pay * 3.2) as i32 + 12;
        let pension = p.pension;
        self.count.add("retired");
        self.buff(d, pid, d.buff("retired"), 0, "");
        self.notice("job", pid, format!("{} has retired from {}. Pension: {pension} a day.", self.p(pid).first, c.name));
        self.write_diary(pid, 4, format!("Last day as {title}. They gave me a clock. I have never had less use for one."));
        self.event(json!({"t": self.tick, "k": "retired", "who": pid, "pension": pension}));
        Ok(())
    }

    /// The papers are signed; a child arrives tomorrow.
    pub fn adopt(&mut self, d: &Defs, pid: u32, stage: Stage) -> Result<(), String> {
        let p = self.alive(pid)?;
        if !p.stage.grown() {
            return Err(format!("{} is too young for that", p.first));
        }
        if p.stage > Stage::Child && stage > Stage::Teen {
            return Err("Only children need adopting".into());
        }
        if p.due != 0 {
            return Err("One child at a time".into());
        }
        let (home, partner) = (p.home, p.partner);
        if self.homes.get(home).is_none_or(|h| h.lot == 0) {
            return Err("They need a home first".into());
        }
        if self.full_house(home) {
            return Err("The house is full: eight is the most".into());
        }
        if !self.money(home, -150, "adoption papers") {
            return Err("Costs 150".into());
        }
        let together = partner != 0 && self.p(partner).home == home;
        let t = self.tick;
        let p = self.pm(pid);
        p.due = t + 14_400;
        p.other_parent = if together { partner } else { 0 };
        p.adopting = Some(stage);
        self.count.add("adoptions");
        self.notice("baby", pid, format!("{} has been approved to adopt. Somebody small arrives tomorrow.", self.p(pid).first));
        self.buff(d, pid, d.buff("expecting"), partner, "");
        self.write_diary(pid, 5, "The papers are signed. I have hidden everything sharp and bought a night light. It is for me.".into());
        Ok(())
    }

    /// Big steps people take without being told. Once a day, before breakfast.
    pub fn day_family(&mut self, d: &Defs) {
        let t = self.tick;
        self.sweep_homes();
        // Pensions first.
        for pid in self.people.iter().filter(|p| !p.dead && p.pension > 0).map(|p| p.id).collect::<Vec<_>>() {
            let x = self.p(pid).pension;
            self.earn(d, pid, x, "pension");
        }
        // Couples who have run out of road.
        for i in 0..self.rels.len() {
            let r = &self.rels[i];
            let (a, b, f, ro, bond) = (r.a, r.b, r.friend, r.romance, r.bond);
            let (Some(p), Some(q)) = (self.people.get(a), self.people.get(b)) else { continue };
            if p.dead || q.dead || !self.lives_on(p.home) || self.played(p.home) || self.played(q.home) {
                continue;
            }
            let loyal = (p.has(d.trait_("loyal")) as u8 + q.has(d.trait_("loyal")) as u8) as f32;
            match bond {
                Bond::Dating | Bond::Engaged | Bond::Married => {
                    let sour = (3.0 - f).max(0.0) * 0.014 + (36.0 - ro).max(0.0) * if bond == Bond::Married { 0.010 } else { 0.02 };
                    if sour > 0.0 && self.rng.chance((sour / (1.0 + loyal)).min(0.5)) {
                        let (x, y) = if self.rng.chance(0.5) { (a, b) } else { (b, a) };
                        self.part(d, x, y, if f < -5.0 { "too many slammed doors" } else { "it had gone quiet" });
                    }
                }
                Bond::Ex if p.home == q.home && p.home != 0 => self.separate(d, a, b),
                _ => {}
            }
        }
        let crowded = self.population() >= 34;
        for pid in self.people.iter().filter(|p| !p.dead).map(|p| p.id).collect::<Vec<_>>() {
            let p = self.p(pid);
            let home = p.home;
            if p.dead || home == 0 || !p.stage.grown() || self.played(home) || !self.lives_on(home) || p.minded {
                continue;
            }
            let (stage, age, partner) = (p.stage, p.age, p.partner);
            let adult_job = p.job.as_ref().is_some_and(|j| d.careers[j.career.i()].kind != "school");
            // Grey hair, warm slippers.
            if stage == Stage::Elder && adult_job && age > 1.0 && self.rng.chance(0.4) {
                let _ = self.retire(d, pid);
                continue;
            }
            // Out of work, or out of patience with it.
            if !adult_job && self.p(pid).pension == 0 && stage != Stage::Elder && self.rng.chance(0.45) {
                let l = self.job_offers(d, pid);
                let w: Vec<f32> = l.iter().map(|x| x.1 * x.1).collect();
                if let Some(i) = self.rng.weighted(&w) {
                    let _ = self.hire(d, pid, l[i].0);
                    self.count.add("hired");
                }
            } else if adult_job && t > self.p(pid).job.as_ref().unwrap().hired + 100_000 && self.p(pid).job.as_ref().unwrap().performance < 25.0 && self.rng.chance(0.1) {
                let _ = self.quit(d, pid);
                self.count.add("quit");
            }
            // Grown children look at the door.
            let nest = self.p(pid).parents.iter().any(|x| self.people.get(*x).is_some_and(|q| !q.dead && q.home == home));
            if nest && partner == 0 && (stage == Stage::Adult || age > 4.0) && self.homes.get(home).is_some_and(|h| h.funds > 1_200) && self.rng.chance(0.12) {
                if self.split_household(d, &[pid], 0, "").is_ok() {
                    self.write_diary(pid, 4, "I have my own front door. I have opened and closed it nine times.".into());
                    continue;
                }
            }
            // A child, some other way.
            let couple = partner != 0 && self.p(partner).home == home;
            let keen = if self.p(pid).has(d.trait_("family_minded")) { 3.0 } else { 1.0 };
            let kids = self.homes.get(home).map(|h| h.members.iter().filter(|m| !self.p(**m).stage.grown()).count()).unwrap_or(0);
            if !crowded && kids < 3 && self.p(pid).due == 0 && stage != Stage::Elder && self.homes.get(home).is_some_and(|h| h.funds > 900 && h.members.len() < 6) {
                let ask = if couple { 0.2 } else { 0.008 } * keen / (1.0 + kids as f32);
                if self.rng.chance(ask) {
                    if couple && self.rel(pid, partner).is_some_and(|r| r.romance > 40.0 && r.friend > 20.0) && self.p(partner).due == 0 {
                        self.try_for_baby(d, pid, partner);
                    } else if !couple && self.p(pid).has(d.trait_("family_minded")) {
                        let st = if self.rng.chance(0.5) { Stage::Child } else { Stage::Toddler };
                        let _ = self.adopt(d, pid, st);
                    }
                }
            }
        }
        self.sweep_homes();
    }
}

fn p_home(w: &World, pid: u32) -> u32 {
    w.p(pid).home
}

impl World {
    /// The next free plot in the town's burial ground, in rows; the oldest makes room when it is full.
    pub fn plot(&mut self, d: &Defs) -> Option<(u32, V2)> {
        let (lot, org, r) = self.lots.iter().find(|l| l.graves[2] > 0.0).map(|l| (l.id, l.origin(), l.graves))?;
        let stone = d.tag("grave");
        let (nx, nz) = (((r[2] - 0.6) / 1.4) as i32, ((r[3] - 0.6) / 1.9) as i32);
        for k in 0..nx * nz {
            let at = org + v2(r[0] + 0.9 + (k % nx) as f32 * 1.4, r[1] + 1.0 + (k / nx) as f32 * 1.9);
            let taken = self.objects.iter().any(|o| o.lot == lot && o.pos().dist(at) < 0.9 && d.obj(o.def).size[1] > 0.1);
            if !taken {
                return Some((lot, at));
            }
        }
        let old = self.objects.iter().filter(|o| o.lot == lot && d.obj(o.def).has(stone) && o.used.iter().all(|u| *u == 0)).map(|o| (o.id, o.pos())).next()?;
        self.objects.remove(old.0);
        Some((lot, old.1))
    }

    pub fn day_of(&self, t: u32) -> u32 {
        day(t)
    }
}
