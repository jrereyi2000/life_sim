//! Public places: opening hours, who goes where, being served at a counter, and the people who work there.
use crate::clock::*;
use crate::defs::*;
use crate::exec::Flow;
use crate::keys::*;
use crate::person::*;
use crate::state::*;
use crate::wits::urgency;
use serde_json::json;

impl World {
    pub fn venue_of<'a>(&self, d: &'a Defs, lot: u32) -> Option<&'a VenueDef> {
        let l = self.lot(lot)?;
        if l.kind == "home" {
            return None;
        }
        d.venue(&l.kind)
    }
    pub fn is_open(&self, d: &Defs, lot: u32) -> bool {
        self.venue_of(d, lot).is_some_and(|v| (v.days.is_empty() || v.days.contains(&weekday(self.tick))) && in_span(self.hour(), v.hours[0], if v.hours[1] >= 24.0 { 24.1 } else { v.hours[1] }))
    }
    pub fn on_duty(&self, pid: u32) -> bool {
        self.people.get(pid).is_some_and(|p| p.job.as_ref().is_some_and(|j| j.until != 0))
    }
    /// Working at a visible place right now.
    pub fn on_duty_at(&self, d: &Defs, pid: u32, lot: u32) -> bool {
        self.on_duty(pid) && self.p(pid).job.as_ref().is_some_and(|j| lot != 0 && self.workplace(d, j.career) == lot)
    }
    /// People in a career and the most the town's building takes; None = it is not in town.
    pub fn posts(&self, d: &Defs, career: CareerKey) -> Option<(usize, usize)> {
        let lot = self.workplace(d, career);
        let v = self.venue_of(d, lot)?;
        let n = self.people.iter().filter(|q| !q.dead && q.regular.is_none() && q.job.as_ref().is_some_and(|j| d.careers[j.career.i()].venue == v.id && d.careers[j.career.i()].kind != "school")).count();
        let same = self.people.iter().filter(|q| !q.dead && q.regular.is_none() && q.job.as_ref().is_some_and(|j| j.career == career)).count();
        Some((same, if n >= v.staff { same } else { v.staff }))
    }

    /// May this person use a thing on this lot at all? Venues have hours and doors for the staff.
    pub fn may_use(&self, d: &Defs, pid: u32, o: &crate::place::Object) -> Result<(), String> {
        let Some(v) = self.venue_of(d, o.lot) else { return Ok(()) };
        if self.on_duty_at(d, pid, o.lot) {
            return Ok(());
        }
        let def = d.obj(o.def);
        if v.private.iter().any(|t| def.has(*t)) {
            return Err("That is for the staff".into());
        }
        if v.closed_to_guests && self.is_open(d, o.lot) && self.p(pid).party == 0 {
            return Err(format!("The {} is busy with its own", v.name.to_lowercase()));
        }
        if !self.is_open(d, o.lot) && self.p(pid).lot != o.lot {
            return Err(format!("It opens at {:.0}", v.hours[0].ceil()));
        }
        Ok(())
    }

    /// How much this person feels like going to a place now.
    fn outing_appeal(&self, d: &Defs, pid: u32, lot: u32, hour: f32) -> f32 {
        let Some(v) = self.venue_of(d, lot) else { return 0.0 };
        if !self.is_open(d, lot) || v.closed_to_guests || self.p(pid).lot == lot {
            return 0.0;
        }
        // Not just before closing.
        if v.hours[1] < 24.0 && hour > v.hours[1] - 0.7 {
            return 0.0;
        }
        let p = self.p(pid);
        let mut x = v.base;
        for (n, g) in &v.offers {
            x += urgency(p.needs[n.i()]) * g / 60.0;
        }
        let home = self.home_of(pid);
        let funds = home.map(|h| h.funds).unwrap_or(0);
        match v.id.as_str() {
            "shop" => {
                let (stock, heads) = home.map(|h| (h.pantry, h.members.len() as i32)).unwrap_or((0, 1));
                let sent = home.is_some_and(|h| h.members.iter().any(|m| *m != pid && self.p(*m).trips.last().is_some_and(|t| t.0 == lot && self.tick - t.1 < 2_400)));
                x = if stock < 14 * heads && !sent && funds > 30 && p.stage >= Stage::Teen { 1.7 } else { 0.10 };
            }
            "clinic" if p.has_buff(d.buff("unwell")) => x = 2.4,
            "office" if home.is_some_and(|h| h.bills.due > 0) => x = 0.3,
            "cafe" if funds < 40 => x *= 0.1,
            "cafe" if funds < 300 => x *= 0.5,
            _ => {}
        }
        if x <= 0.0 {
            return 0.0;
        }
        x *= v.when.iter().find(|h| in_span(hour, h[0], h[1])).map(|h| h[2]).unwrap_or(0.0);
        for t in &p.traits {
            x *= v.traits.get(t).copied().unwrap_or(1.0);
        }
        x *= v.stages.get(&p.stage).copied().unwrap_or(1.0);
        // Not the same place again at once, unless there is a reason.
        if let Some(t) = p.trips.iter().rev().find(|t| t.0 == lot) {
            let ago = (self.tick - t.1) as f32 / 14_400.0;
            x *= (ago / 1.1).clamp(0.04, 1.0);
        }
        // Nice to see friends there.
        for s in self.spots.iter().filter(|s| s.lot == lot && s.here && s.id != pid) {
            x *= 1.0 + (self.friend(pid, s.id) * 0.004).clamp(-0.12, 0.3);
        }
        x
    }

    /// Everything that could be visited now, with its pull.
    fn outings(&self, d: &Defs, pid: u32) -> Vec<(u32, f32)> {
        let h = self.hour();
        self.lots.iter().filter(|l| l.kind != "home").map(|l| (l.id, self.outing_appeal(d, pid, l.id, h))).filter(|x| x.1 > 0.05).collect()
    }
    /// Pull of the best outing, for the wits. Somebody has to stay with a baby.
    pub fn outing_pull(&self, d: &Defs, pid: u32) -> f32 {
        let p = self.p(pid);
        // Company is coming.
        if self.party_at(self.home_lot(pid)).is_some_and(|q| self.home_lot(q.host) == q.lot) {
            return 0.0;
        }
        // Somebody is on their way here.
        if self.expected(self.home_lot(pid)) || self.people.iter().any(|q| q.guest.as_ref().is_some_and(|g| (g.host == pid || g.host == 0 && g.home == p.home) && g.state == 2) && q.lot == self.home_lot(pid) && !q.dead) {
            return 0.0;
        }
        if self.last_minder(pid) || p.needs[1] < 24.0 || p.needs[2] < 30.0 || p.dying != 0 {
            return 0.0;
        }
        let hungry = if p.needs[0] < 35.0 && self.home_of(pid).is_none_or(|h| h.funds < 60) { 0.1 } else { 1.0 };
        let best = self.outings(d, pid).iter().map(|x| x.1).fold(0.0, f32::max);
        best * hungry * if weekday(self.tick) >= 5 { 0.66 } else { 0.46 }
    }
    /// Alone at home with a baby?
    pub fn last_minder(&self, pid: u32) -> bool {
        let p = self.p(pid);
        let Some(h) = self.homes.get(p.home) else { return false };
        let here = |q: &Person| q.present() && q.lot == h.lot;
        h.members.iter().any(|m| here(self.p(*m)) && self.p(*m).stage == Stage::Baby)
            && !h.members.iter().any(|m| *m != pid && here(self.p(*m)) && self.p(*m).stage >= Stage::Teen)
    }

    /// "go_out": to the chosen place (a lot id or a kind), or wherever they feel like. Children at home may come along.
    pub fn go_out(&mut self, d: &Defs, pid: u32, phase: u8) -> Flow {
        let t = self.tick;
        if phase == 1 {
            let p = self.pm(pid);
            let lot = p.lot;
            if let Some(a) = &mut p.action {
                a.caption = "looking round".into();
            }
            p.trips.retain(|x| t - x.1 < 60_000 && x.0 != lot);
            p.trips.push((lot, t));
            let span = self.venue_of(d, lot).map(|v| v.stay).unwrap_or([30.0, 80.0]);
            let mins = self.rng.range(span[0], span[1]);
            self.pm(pid).stay = t + (mins * 10.0) as u32;
            let kind = self.lot(lot).map(|l| l.kind.clone()).unwrap_or_default();
            self.count.add(&format!("trip_{kind}"));
            return Flow::Next;
        }
        let a = self.p(pid).action.as_ref().unwrap();
        let (choice, auto) = (a.order.choice.clone(), a.order.source == Source::Auto);
        let to = match choice.parse::<u32>() {
            Ok(id) if self.lot(id).is_some() => id,
            _ => match self.lots.iter().find(|l| l.kind == choice && l.kind != "home").map(|l| l.id) {
                Some(id) => id,
                None => {
                    let l = self.outings(d, pid);
                    let w: Vec<f32> = l.iter().map(|x| x.1 * x.1).collect();
                    match self.rng.weighted(&w) {
                        Some(i) => l[i].0,
                        None => return Flow::Fail("nothing is open".into()),
                    }
                }
            },
        };
        if self.p(pid).lot == to {
            self.set_phase(pid, 1);
            return self.go_out(d, pid, 1);
        }
        if let Some(end) = self.rise(d, pid) {
            return Flow::Wait(end);
        }
        let park = self.lot(to).is_some_and(|l| l.kind == "park");
        let inside = if park { Some(false) } else { Some(true) };
        let Some(dest) = self.random_spot(to, inside).or_else(|| self.random_spot(to, None)) else {
            return Flow::Fail("there is no way in".into());
        };
        if !self.walk_to(d, pid, dest) {
            return Flow::Fail("there is no way there".into());
        }
        self.release_slot(pid);
        self.set_phase(pid, 1);
        let going = self.going_to(d, to);
        let a = self.pm(pid).action.as_mut().unwrap();
        a.caption = going;
        a.order.choice = to.to_string();
        // Parents take the small ones along.
        if auto && self.p(pid).stage.grown() && (park || self.rng.chance(0.3)) {
            let (home, lot) = (self.p(pid).home, self.home_lot(pid));
            let kids: Vec<u32> = self
                .homes
                .get(home)
                .map(|h| h.members.clone())
                .unwrap_or_default()
                .into_iter()
                .filter(|m| {
                    let q = self.p(*m);
                    matches!(q.stage, Stage::Toddler | Stage::Child) && q.present() && q.lot == lot && !q.asleep && q.mode() == Source::Auto && q.needs[1] > 30.0 && !self.on_duty(*m)
                })
                .collect();
            for k in kids {
                self.send_out(d, k, to, Source::Auto);
            }
        }
        Flow::Walk
    }

    /// Queue a trip and start it now.
    pub fn send_out(&mut self, d: &Defs, pid: u32, lot: u32, source: Source) {
        let Some(act) = d.act_named("go_out") else { return };
        let id = self.new_id();
        self.pm(pid).queue.insert(0, Order { id, act, source, choice: lot.to_string(), ..Default::default() });
        if self.p(pid).mode() == Source::Auto && self.p(pid).pair == 0 {
            self.interrupt(d, pid);
        }
    }

    /// "the Copper Kettle", "Pocket & Daughters": a place in the middle of a sentence.
    pub fn place_name(&self, d: &Defs, lot: u32) -> String {
        let Some(l) = self.lot(lot) else { return "nowhere".into() };
        if let Some(rest) = l.name.strip_prefix("The ") {
            return format!("the {rest}");
        }
        match d.venue(&l.kind) {
            Some(v) if v.name.eq_ignore_ascii_case(&l.name) || l.name.is_empty() => format!("the {}", v.name.to_lowercase()),
            _ => l.name.clone(),
        }
    }
    /// "going to the café", "going to Maple Cottage".
    pub fn going_to(&self, d: &Defs, lot: u32) -> String {
        match self.venue_of(d, lot) {
            Some(v) if !v.verb.is_empty() => v.verb.clone(),
            _ => format!("going to {}", self.place_name(d, lot)),
        }
    }

    /// Who stands behind this counter.
    fn server_at(&self, d: &Defs, counter: u32) -> Option<u32> {
        let o = self.objects.get(counter)?;
        let i = o.slot_by(d, "staff").first().copied()?;
        let q = o.used[i];
        (q != 0 && self.p(q).slot == Some((counter, i as u8)) && self.on_duty(q)).then_some(q)
    }

    /// Fetch somebody on duty to serve at an object. False when nobody is there to come.
    fn call_staff(&mut self, d: &Defs, at: u32) -> bool {
        let Some(o) = self.objects.get(at) else { return false };
        let (lot, pos) = (o.lot, o.pos());
        let acts: Vec<ActKey> = d.obj(o.def).tags.iter().flat_map(|t| d.by_tag[t.i()].clone()).filter(|a| d.act(*a).hidden && d.act(*a).activity == d.k.work).collect();
        let mut best: Option<(f32, u32, ActKey)> = None;
        let mut any = false;
        for s in &self.spots {
            if s.lot != lot || !s.here || !self.on_duty_at(d, s.id, lot) {
                continue;
            }
            let p = self.p(s.id);
            if d.careers[p.job.as_ref().unwrap().career.i()].kind == "school" {
                continue;
            }
            any = true;
            let Some(act) = acts.iter().copied().find(|a| self.fits(d, *a, Target::Object(at))) else { continue };
            // Already coming, or serving somebody else.
            let coming = |o: &Order| o.target == Target::Object(at) && acts.contains(&o.act);
            if p.action.as_ref().is_some_and(|a| coming(&a.order)) || p.queue.first().is_some_and(coming) {
                return true;
            }
            let busy = p.action.as_ref().is_some_and(|a| d.act(a.order.act).private || a.order.source == Source::Player || d.act(a.order.act).id == "lunch_break");
            let waiting = p.slot.is_some_and(|(c, _)| self.objects.get(c).is_some_and(|o| o.get("waiting") > 0.0));
            if busy || waiting {
                continue;
            }
            let far = s.p.dist(pos);
            if best.is_none_or(|b| far < b.0) {
                best = Some((far, s.id, act));
            }
        }
        if let Some((_, q, act)) = best {
            let id = self.new_id();
            self.pm(q).queue.insert(0, Order { id, act, target: Target::Object(at), source: Source::Duty, ..Default::default() });
            if self.p(q).conv != 0 {
                self.leave_conv(d, q);
            }
            self.interrupt(d, q);
            if self.p(q).action.is_none() && self.p(q).shift.is_none() && self.p(q).walk.is_none() {
                self.pm(q).next = self.tick + 1;
            }
        }
        any
    }

    /// What this customer would like, given purse, hunger and character.
    fn wish_at<'a>(&mut self, d: &Defs, pid: u32, v: &'a VenueDef) -> Option<&'a MenuDef> {
        let p = self.p(pid);
        let h = self.home_of(pid);
        let (funds, stock, heads) = h.map(|h| (h.funds, h.pantry, h.members.len() as i32)).unwrap_or((if p.regular.is_some() { 60 } else { 0 }, 99, 1));
        let hungry = p.needs[0] < 62.0;
        let grown = p.stage >= Stage::Teen;
        let w: Vec<f32> = v
            .menu
            .iter()
            .map(|m| {
                if m.price > funds {
                    return 0.0;
                }
                let filling = m.recipe.map(|r| d.recipes[r.i()].filling).unwrap_or(0.0);
                if m.pantry > 0 {
                    return if stock < 14 * heads { if m.price * 4 < funds { m.price as f32 } else { 80.0 / m.price as f32 } } else { 0.02 };
                }
                if m.id == "coffee" && !grown {
                    return 0.0;
                }
                match (filling > 0.0, hungry) {
                    (true, true) => 3.0 * if funds < 400 { 8.0 / m.price as f32 } else { 1.0 },
                    (true, false) => if m.id == "cake" { 0.7 } else { 0.02 },
                    (false, true) => 0.4,
                    (false, false) => 1.0,
                }
            })
            .collect();
        self.rng.weighted(&w).map(|i| &v.menu[i])
    }

    /// Step "order": wait to be served, pay, get it. Result: 0 nothing to carry, 1 something to eat or drink in hand,
    /// 2 groceries to take home, 3 a lesson.
    pub fn order_at(&mut self, d: &Defs, pid: u32, phase: u8) -> Flow {
        let t = self.tick;
        let Some((counter, _)) = self.p(pid).slot else { return Flow::Fail("there is no counter".into()) };
        let lot = self.p(pid).lot;
        let Some(v) = self.venue_of(d, lot) else { return Flow::Fail("nothing is sold here".into()) };
        match phase {
            0 => {
                if !self.is_open(d, lot) {
                    return Flow::Fail("it is closed".into());
                }
                self.set_state(counter, "waiting", 1.0);
                self.pm(pid).action.as_mut().unwrap().undo.push((counter, "waiting".into(), 1.0));
                let staffed = self.call_staff(d, counter);
                self.pm(pid).action.as_mut().unwrap().tries = 0;
                self.set_phase(pid, 1);
                Flow::Wait(t + if staffed { 10 } else { 40 })
            }
            1 => {
                let a = self.pm(pid).action.as_mut().unwrap();
                a.tries += 1;
                let tries = a.tries;
                if let Some(q) = self.server_at(d, counter) {
                    let (me, them) = (self.p(pid).pos(), self.p(q).pos());
                    self.face(pid, them);
                    self.face(q, me);
                    self.emote(d, pid, "talk_warm");
                    self.play(d, q, d.anim("serve"), 0, true);
                    self.set_phase(pid, 2);
                    let mins = self.rng.range(2.0, 4.5);
                    return Flow::Wait(t + (mins * 10.0) as u32);
                }
                let staffed = if tries % 6 == 1 { self.call_staff(d, counter) } else { true };
                if !staffed || tries > 30 {
                    // Nobody about: there is a tin for the money.
                    self.set_phase(pid, 2);
                    return Flow::Wait(t + 15);
                }
                Flow::Wait(t + 15)
            }
            _ => {
                let choice = self.p(pid).action.as_ref().unwrap().order.choice.clone();
                let pick = match v.menu.iter().find(|m| m.id == choice) {
                    Some(m) => Some(m),
                    None => self.wish_at(d, pid, v),
                };
                let Some(m) = pick else { return Flow::Fail("there is nothing they can pay for".into()) };
                let home = self.p(pid).home;
                if m.price > 0 && !self.is_regular(pid) && !self.money(home, -m.price, &m.name.to_lowercase()) {
                    return Flow::Fail("there is not enough money".into());
                }
                let server = self.server_at(d, counter);
                self.count.add(&format!("sold_{}", v.id));
                self.event(json!({"t": t, "k": "order", "who": pid, "at": counter, "item": m.id, "server": server}));
                self.event(json!({"t": t, "k": "paid", "who": pid, "at": counter, "amount": m.price}));
                let mut res = 0.0;
                if m.pantry > 0 {
                    if let Some(h) = self.homes.get_mut(home) {
                        h.pantry += m.pantry;
                    }
                    res = 2.0;
                } else if let Some(k) = m.recipe.map(|r| d.recipes[r.i()].plate).or(m.item) {
                    let cook = self.p(server.unwrap_or(pid)).skill(d.skill("cooking")) as f32;
                    let id = self.spawn_in_hand(d, pid, k);
                    let i = self.items.get_mut(id).unwrap();
                    i.claim = pid;
                    if let Some(r) = m.recipe {
                        i.recipe = r;
                        i.quality = 46.0 + if server.is_some() { cook * 5.0 } else { 0.0 };
                    }
                    res = if d.item(k).tags.contains(&d.k.tag_food) || !d.item(k).gives.is_empty() { 1.0 } else { 4.0 };
                } else {
                    match m.id.as_str() {
                        "class" => res = 3.0,
                        "borrow" => self.buff(d, pid, d.buff("borrowed_book"), 0, ""),
                        "checkup" => self.buff(d, pid, d.buff("reassured"), 0, ""),
                        "complain" => self.buff(d, pid, d.buff("let_it_out"), 0, ""),
                        "permit" => self.buff(d, pid, d.buff("duty_done"), 0, ""),
                        _ => {}
                    }
                }
                if let Some(q) = server {
                    self.practise(d, q, d.skill("charm"), 1.5);
                    if self.rel(pid, q).is_none() || self.friend(pid, q).abs() < 20.0 {
                        self.befriend(d, pid, q, 0.8, 0.0);
                    }
                }
                let a = self.pm(pid).action.as_mut().unwrap();
                a.n = res;
                a.caption = m.doing.clone();
                Flow::Next
            }
        }
    }

    /// Step "medic": on the exam bed, wait for somebody in white, be looked at.
    pub fn see_medic(&mut self, d: &Defs, pid: u32, phase: u8) -> Flow {
        let t = self.tick;
        let Some((bed, _)) = self.p(pid).slot else { return Flow::Fail("there is no bed".into()) };
        match phase {
            0 => {
                if !self.money(self.p(pid).home, -15, "the clinic") {
                    return Flow::Fail("there is not enough money".into());
                }
                self.set_state(bed, "waiting", 1.0);
                self.pm(pid).action.as_mut().unwrap().undo.push((bed, "waiting".into(), 1.0));
                self.play(d, pid, d.anim("sit_idle"), 0, true);
                self.call_staff(d, bed);
                self.pm(pid).action.as_mut().unwrap().tries = 0;
                self.set_phase(pid, 1);
                Flow::Wait(t + 20)
            }
            1 => {
                let a = self.pm(pid).action.as_mut().unwrap();
                a.tries += 1;
                let tries = a.tries;
                if self.server_at(d, bed).is_some() {
                    self.set_phase(pid, 2);
                    return Flow::Wait(t + 130);
                }
                let any = if tries % 6 == 1 { self.call_staff(d, bed) } else { true };
                if !any || tries > 40 {
                    return Flow::Fail("nobody came".into());
                }
                Flow::Wait(t + 20)
            }
            _ => {
                self.unbuff(d, pid, d.buff("unwell"));
                self.buff(d, pid, d.buff("reassured"), 0, "");
                self.count.add("sold_clinic");
                self.write_diary(pid, 1, "Went to the clinic. I will live. I have it in writing.".into());
                Flow::Next
            }
        }
    }

    /// What to do next on duty: a customer first, then lunch, then whatever the place offers.
    pub fn work_spot(&mut self, d: &Defs, pid: u32) -> Option<Order> {
        let p = self.p(pid);
        let j = p.job.as_ref()?;
        let c = &d.careers[j.career.i()];
        let pupil = c.kind == "school";
        let (lot, h) = (p.lot, self.hour());
        if p.needs[2] < 34.0 {
            if let Some(o) = self.best_for(d, pid, Need::Bathroom) {
                return Some(Order { source: Source::Duty, ..o });
            }
        }
        let p = self.p(pid);
        p.job.as_ref()?;
        if p.needs[0] < 58.0 && (11.7..13.6).contains(&h) || p.needs[0] < 38.0 {
            if let Some(act) = d.act_named("lunch_break") {
                let id = self.new_id();
                return Some(Order { id, act, source: Source::Duty, ..Default::default() });
            }
        }
        let cache = self.cache(lot)?;
        let mut l = vec![];
        for (a, o) in &cache.offers {
            let it = d.act(*a);
            let kind = if pupil { it.activity == d.k.school } else { it.activity == d.k.work };
            if kind && it.hidden && it.on.tags().iter().any(|t| c.stations.contains(t)) {
                let ob = self.objects.get(*o).unwrap();
                let mut w = 1.0;
                if ob.get("waiting") > 0.0 {
                    w = 200.0;
                } else if d.obj(ob.def).id == "counter_cafe" {
                    w = if ob.slot_by(d, "staff").iter().all(|s| ob.used[*s] == 0) { 5.0 } else { 0.0 };
                } else if d.obj(ob.def).has(d.tag("exam_bed")) {
                    // Nobody on it: nothing to look at.
                    w = 0.05;
                }
                if p.recent.last().is_some_and(|r| r.act == *a) {
                    w *= 0.5;
                }
                l.push((*a, *o, w));
            }
        }
        for _ in 0..5 {
            let w: Vec<f32> = l.iter().map(|x| x.2).collect();
            let i = self.rng.weighted(&w)?;
            let (a, o, _) = l[i];
            if self.available(d, pid, a, Target::Object(o)).is_ok() {
                let id = self.new_id();
                return Some(Order { id, act: a, target: Target::Object(o), source: Source::Duty, ..Default::default() });
            }
            l[i].2 = 0.0;
        }
        None
    }

    /// Closing time: customers are sent home. Once a minute per person who is out.
    pub fn venue_minute(&mut self, d: &Defs, pid: u32) {
        let p = self.p(pid);
        let lot = p.lot;
        if lot == 0 || p.walk.is_some() || p.pair != 0 || p.home == 0 || self.home_lot(pid) == lot {
            return;
        }
        let Some(v) = self.venue_of(d, lot) else { return };
        if self.is_open(d, lot) || self.on_duty(pid) || p.party != 0 || v.hours[1] >= 24.0 {
            return;
        }
        let going = |o: &Order| d.act(o.act).activity == d.k.travel;
        if p.action.as_ref().is_some_and(|a| going(&a.order) || a.order.source == Source::Player) || p.queue.iter().any(going) {
            return;
        }
        self.send_home(d, pid);
    }

    /// Before dawn somebody mops, mends and restocks every public place.
    pub fn venues_reset(&mut self, d: &Defs) {
        let lots: Vec<u32> = self.lots.iter().filter(|l| l.kind != "home").map(|l| l.id).collect();
        for o in self.objects.iter_mut().filter(|o| lots.contains(&o.lot)) {
            if o.dirt > 0.0 || o.broken || o.wear > 0.0 {
                o.dirt = 0.0;
                o.broken = false;
                o.wear = 0.0;
                self.touched.insert(o.id);
            }
        }
        let junk: Vec<u32> = self.items.iter().filter(|i| lots.contains(&i.lot) && i.claim == 0 && !matches!(i.loc, crate::place::ItemLoc::Hand(_))).map(|i| i.id).collect();
        for i in junk {
            self.remove_item(i);
        }
        let _ = d;
    }

    pub fn q_venue(&self, d: &Defs, lot: u32, menu: bool) -> serde_json::Value {
        let l = self.lot(lot).unwrap();
        let v = d.venue(&l.kind);
        let staff: Vec<u32> = self.people.iter().filter(|p| !p.dead && p.job.as_ref().is_some_and(|j| self.workplace(d, j.career) == lot && d.careers[j.career.i()].kind != "school")).map(|p| p.id).collect();
        let here: Vec<u32> = self.spots.iter().filter(|s| s.here && s.lot == lot).map(|s| s.id).collect();
        let mut out = json!({"lot": lot, "kind": l.kind, "name": l.name, "open": self.is_open(d, lot), "hours": v.map(|v| v.hours), "days": v.map(|v| v.days.clone()), "staff": staff, "here": here});
        if menu {
            out["menu"] = v.map(|v| v.menu.iter().map(|m| json!({"id": m.id, "name": m.name, "price": m.price})).collect::<Vec<_>>()).unwrap_or_default().into();
        }
        out
    }

    /// Babies and toddlers whose household is all out go to the childminder until somebody is back.
    pub fn minder(&mut self, d: &Defs, pid: u32) {
        let p = self.p(pid);
        let Some(h) = self.homes.get(p.home) else { return };
        if h.lot == 0 {
            return;
        }
        // A grown-up who changed home while at work: they come back by themselves when the shift is over, even to an empty house.
        if p.out && p.stage >= Stage::Teen && p.action.is_none() {
            let until = p.job.as_ref().map(|j| j.until).unwrap_or(0);
            if until <= self.tick {
                self.come_back(d, pid);
                if until > 0 {
                    self.end_shift(d, pid);
                }
                self.pm(pid).next = self.tick + 5;
            }
            return;
        }
        // Out with somebody who still minds them. A guest who walked off with the baby does not count.
        if p.lot != h.lot && !p.out {
            let family = self.people.get(p.carrier).is_some_and(|q| q.home == p.home);
            let minded = family || p.walk.is_some() || h.members.iter().any(|m| self.p(*m).stage >= Stage::Teen && self.p(*m).present() && self.p(*m).lot == p.lot);
            // Whoever carried them moved away or died on the way: a baby in the street is fetched, whoever is home.
            let lost = p.stage == Stage::Baby && p.carrier == 0 && p.lot == 0;
            if !lost && (minded || p.pair != 0 || p.lot == 0) {
                return;
            }
        }
        let someone = h.members.iter().any(|m| {
            let q = self.p(*m);
            q.stage >= Stage::Teen && q.present() && q.lot == h.lot
        });
        if p.stage == Stage::Baby && !p.out && p.lot == h.lot && p.carrier == 0 {
            let p = self.p(pid);
            if p.needs[0] < 25.0 {
                self.call_carer(d, pid, "feed_baby");
            } else if p.needs[2] < 14.0 {
                self.call_carer(d, pid, "change_baby");
            }
        }
        let (p, h) = (self.p(pid), self.homes.get(self.p(pid).home).unwrap());
        if !p.out && !someone && h.members.iter().any(|m| self.p(*m).stage >= Stage::Teen) {
            self.end_action(d, pid, false);
            self.leave_conv(d, pid);
            self.release_slot(pid);
            let p = self.pm(pid);
            p.out = true;
            p.carrier = 0;
            p.tended = 0;
            p.asleep = false;
            p.walk = None;
            p.shift = None;
            p.posture = Posture::Stand;
            p.queue.clear();
            self.mark_id(pid);
            self.event(json!({"t": self.tick, "k": "minder", "who": pid, "away": true}));
        } else if (p.out || p.lot != h.lot) && someone {
            if !p.out {
                self.end_action(d, pid, false);
                self.leave_conv(d, pid);
                self.release_slot(pid);
            }
            self.come_back(d, pid);
            let t = self.tick;
            self.pm(pid).next = t + 5;
            self.event(json!({"t": t, "k": "minder", "who": pid, "away": false}));
        }
    }
}
