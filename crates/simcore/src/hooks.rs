//! The native actions a "call" step can name. Everything here is listed in docs/CONTENT.md.
use crate::defs::*;
use crate::exec::Flow;
use crate::keys::RecipeKey;
use crate::math::*;
use crate::person::*;
use crate::state::World;
use crate::talk::Flow2;
use serde_json::json;

/// Names accepted by "call" steps, checked by the tests against the data.
pub const CALLS: &[&str] = &[
    "converse", "seat_beside", "meal_start", "meal_cook", "meal_plate", "call_table", "seat_for_food", "take_leftover",
    "chill", "commute", "odd_jobs", "pay_bills", "find_job", "repaired", "claim_bed", "chess", "fish", "harvest",
    "pick_baby", "lay_baby", "visit", "go_home", "put_out", "wash_up", "clean_done", "birthday", "wait_mate",
    "check_homework", "lamp", "upgrade", "tips", "go_point", "meal_make", "mopped", "greet_host",
    "go_out", "order", "medic", "lunch_box", "let_in", "phone", "gather", "share_cake", "vows", "plead",
];

impl World {
    pub fn call(&mut self, d: &Defs, pid: u32, name: &str, arg: &str, n: f32, phase: u8) -> Flow {
        let t = self.tick;
        let target = self.p(pid).action.as_ref().unwrap().order.target;
        let obj = if let Target::Object(o) = target { o } else { 0 };
        match name {
            "converse" => match self.converse(d, pid, phase) {
                Flow2::Wait(x) => Flow::Wait(x),
                Flow2::Over => Flow::Next,
                Flow2::No(why) => Flow::Fail(why.into()),
            },
            "seat_beside" => self.seat_beside(d, pid, arg),
            "meal_start" => self.meal_start(d, pid, arg),
            "meal_cook" => {
                let stove = self.p(pid).slot.map(|s| s.0).unwrap_or(0);
                let stat = self.stat(d, stove, "cook");
                self.meal_cook(d, pid, stat)
            }
            "meal_make" => self.meal_make(d, pid),
            "mopped" => {
                let i = self.p(pid).hands[0];
                self.remove_item(i);
                if let Target::Item(i) = target {
                    self.remove_item(i);
                }
                Flow::Next
            }
            "meal_plate" => self.meal_plate(d, pid),
            "call_table" => self.call_table(d, pid),
            "seat_for_food" => self.seat_for_food(d, pid, arg),
            "take_leftover" => self.take_leftover(d, pid),
            "chill" => self.chill(d, pid),
            "commute" => self.commute(d, pid, phase),
            "odd_jobs" => self.odd_jobs(d, pid, phase, n),
            "pay_bills" => {
                let home = self.p(pid).home;
                match self.pay_bills(d, home) {
                    Ok(x) => {
                        self.buff(d, pid, d.buff("paid_bills"), 0, "");
                        let s = format!("{} paid {x} in bills.", self.p(pid).first);
                        self.notice("bills", pid, s);
                        Flow::Next
                    }
                    Err(why) => Flow::Fail(why),
                }
            }
            "find_job" => {
                let choice = self.p(pid).action.as_ref().unwrap().order.choice.clone();
                let list = self.job_offers(d, pid);
                let pick = list.iter().find(|x| d.careers[x.0.i()].id == choice).copied().or_else(|| {
                    // Chance decides a little; suitability decides more.
                    let w: Vec<f32> = list.iter().map(|x| x.1 * x.1).collect();
                    self.rng.weighted(&w).map(|i| list[i])
                });
                match pick {
                    Some((k, _)) => match self.hire(d, pid, k) {
                        Ok(()) => Flow::Next,
                        Err(why) => Flow::Fail(why),
                    },
                    None => Flow::Fail("nobody is hiring".into()),
                }
            }
            "repaired" => {
                let mut name = String::new();
                if let Some(o) = self.objects.get_mut(obj) {
                    o.broken = false;
                    o.wear = 0.0;
                    name = d.obj(o.def).name.clone();
                }
                self.touched.insert(obj);
                self.buff(d, pid, d.buff("fixed_it"), 0, &name);
                self.write_diary(pid, 2, format!("Fixed {name}. There was one screw left over. We do not talk about the screw."));
                self.event(json!({"t": t, "k": "fixed", "who": pid, "object": obj}));
                Flow::Next
            }
            "upgrade" => {
                if let Some(o) = self.objects.get_mut(obj) {
                    o.wear = -120.0;
                }
                self.set_state(obj, "upgraded", 1.0);
                Flow::Next
            }
            "claim_bed" => {
                self.claim_bed(d, pid, obj);
                Flow::Next
            }
            "wait_mate" => self.wait_mate(d, pid, phase, n),
            "chess" => self.chess(d, pid, phase, n),
            "fish" => {
                let lv = self.p(pid).skill(d.skill("fishing")) as f32;
                let p = 0.42 + 0.05 * lv;
                let got = self.rng.chance(p);
                self.pm(pid).action.as_mut().unwrap().n = got as u8 as f32;
                if got {
                    let size = self.rng.range(0.3, 1.2) * (1.0 + lv * 0.25);
                    let pay = (6.0 + size * 14.0) as i32;
                    let home = self.p(pid).home;
                    self.money(home, pay, "fish sold");
                    self.buff(d, pid, d.buff("caught_fish"), 0, "");
                    self.write_diary(pid, 1, format!("Caught one of {size:.1} kilos. By tonight it will be {:.1}.", size * 2.0));
                }
                Flow::Next
            }
            "harvest" => {
                let lv = self.p(pid).skill(d.skill("gardening")) as f32;
                let care = self.objects.get(obj).map(|o| o.get("care")).unwrap_or(0.0);
                let pay = (10.0 + 4.0 * lv + care * 3.0 + self.rng.range(0.0, 8.0)) as i32;
                let home = self.p(pid).home;
                self.money(home, pay, "vegetables");
                for k in ["growth", "care", "planted", "ripe", "stage"] {
                    self.set_state(obj, k, 0.0);
                }
                self.buff(d, pid, d.buff("harvested"), 0, "");
                self.write_diary(pid, 1, "Harvested. I grew that. From dirt. Like a wizard with bad knees.".into());
                Flow::Next
            }
            "pick_baby" => {
                if let Target::Person(b) = target {
                    if self.p(b).stage == Stage::Baby && self.p(b).carrier != pid {
                        self.pm(b).carrier = pid;
                        self.mark_id(b);
                    }
                }
                Flow::Next
            }
            "lay_baby" => {
                self.lay_baby(d, pid);
                Flow::Next
            }
            "go_out" => self.go_out(d, pid, phase),
            "order" => self.order_at(d, pid, phase),
            "lunch_box" => {
                // From home, in a tin.
                let i = self.p(pid).hands[0];
                if let Some(i) = self.items.get_mut(i) {
                    i.recipe = RecipeKey::find(&d.names, "cheese_sandwich").unwrap_or_default();
                    i.quality = 52.0;
                    i.claim = pid;
                }
                Flow::Next
            }
            "medic" => self.see_medic(d, pid, phase),
            "visit" => self.visit(d, pid, phase),
            "let_in" => self.let_in(d, pid),
            "phone" => self.phone(d, pid),
            "gather" => self.gather(d, pid),
            "share_cake" => self.share_cake(d, pid),
            "vows" => self.vows(d, pid, phase),
            "plead" => self.plead(d, pid),
            "greet_host" => self.greet_host(d, pid),
            "go_home" => self.go_home(d, pid, phase),
            "put_out" => {
                self.douse(d, obj, pid);
                Flow::Next
            }
            "wash_up" => {
                // The stack in hand is clean now.
                let i = self.p(pid).hands[0];
                self.remove_item(i);
                Flow::Next
            }
            "clean_done" => {
                if let Some(o) = self.objects.get_mut(obj) {
                    o.dirt = 0.0;
                }
                self.touched.insert(obj);
                Flow::Next
            }
            "check_homework" => {
                if let Some(j) = &self.p(pid).job {
                    self.pm(pid).action.as_mut().unwrap().n = (j.homework > 0.0) as u8 as f32;
                }
                Flow::Next
            }
            "lamp" => {
                let on = self.objects.get(obj).map(|o| o.get("off")).unwrap_or(0.0);
                self.set_state(obj, "off", if on > 0.0 { 0.0 } else { 1.0 });
                Flow::Next
            }
            "tips" => {
                let lv = self.p(pid).skill(d.skill(arg)) as f32;
                let pay = (lv * 6.0 + self.rng.range(0.0, 12.0)) as i32;
                let home = self.p(pid).home;
                self.money(home, pay, "tips");
                Flow::Next
            }
            "go_point" => {
                if phase == 1 {
                    return Flow::Next;
                }
                let c = self.p(pid).action.as_ref().unwrap().order.choice.clone();
                let v: Vec<f32> = c.split(',').filter_map(|x| x.parse().ok()).collect();
                if v.len() != 3 {
                    return Flow::Fail("that is nowhere".into());
                }
                if let Some(end) = self.rise(d, pid) {
                    return Flow::Wait(end);
                }
                let at = v2(v[0], v[1]);
                let lot = self
                    .lots
                    .iter()
                    .find(|l| at.x >= l.x && at.z >= l.z && at.x < l.x + l.w as f32 && at.z < l.z + l.d as f32)
                    .map(|l| l.id)
                    .unwrap_or(0);
                let dest = if lot == 0 {
                    Some(crate::body::Dest { lot: 0, l: 0, near: at, end: at })
                } else {
                    self.stand_by(pid, lot, v[2] as u8, at, 1.0)
                };
                match dest {
                    Some(x) if self.walk_to(d, pid, x) => {
                        self.release_slot(pid);
                        self.set_phase(pid, 1);
                        Flow::Walk
                    }
                    _ => Flow::Fail("there is no way there".into()),
                }
            }
            "birthday" => {
                self.birthday(d, pid);
                Flow::Next
            }
            _ => Flow::Next,
        }
    }

    /// Beds remember whose they are; the first sleeper claims a free one.
    fn claim_bed(&mut self, d: &Defs, pid: u32, bed: u32) {
        let (partner, home) = (self.p(pid).partner, self.p(pid).home);
        let Some(o) = self.objects.get(bed) else { return };
        let gone: Vec<u32> = o
            .owners
            .iter()
            .copied()
            .filter(|w| self.people.get(*w).is_none_or(|q| q.dead || q.home != home))
            .collect();
        let double = o.used.len() > 1;
        let others = o.owners.iter().any(|w| !gone.contains(w) && *w != pid && *w != partner);
        if others {
            return;
        }
        for o in self.objects.iter_mut() {
            o.owners.retain(|w| !(*w == pid || gone.contains(w)) || o.id == bed);
        }
        let o = self.objects.get_mut(bed).unwrap();
        o.owners.retain(|w| !gone.contains(w));
        if !o.owners.contains(&pid) {
            o.owners.push(pid);
        }
        if double && partner != 0 && !o.owners.contains(&partner) {
            o.owners.push(partner);
        }
        let _ = d;
    }

    /// Six in the evening: everybody has a bed of their own, as far as there are beds. Children make way for grown-ups.
    pub fn share_beds(&mut self, d: &Defs, home: u32) {
        let Some(h) = self.homes.get(home).filter(|h| h.lot != 0) else { return };
        let (lot, members) = (h.lot, h.members.clone());
        let beds: Vec<(u32, bool, usize)> = self.objects.iter().filter(|o| o.lot == lot && !o.broken && d.obj(o.def).has(d.tag("bed")) && d.obj(o.def).has(d.tag("sleepable"))).map(|o| (o.id, d.obj(o.def).has(d.k.tag_child_only), o.used.len())).collect();
        for b in &beds {
            let gone: Vec<u32> = self.objects.get(b.0).unwrap().owners.iter().copied().filter(|w| !members.contains(w)).collect();
            self.objects.get_mut(b.0).unwrap().owners.retain(|w| !gone.contains(w));
        }
        let has = |w: &World, p: u32| beds.iter().any(|b| w.objects.get(b.0).unwrap().owners.contains(&p));
        let mut who: Vec<u32> = members.iter().copied().filter(|m| self.p(*m).stage > Stage::Baby).collect();
        who.sort_by_key(|m| (std::cmp::Reverse(self.p(*m).stage), *m));
        for p in who {
            if has(self, p) {
                continue;
            }
            let q = self.p(p);
            let kid = q.stage <= Stage::Child;
            let couple = q.partner != 0 && members.contains(&q.partner);
            let kin: Vec<u32> = members.iter().copied().filter(|m| *m != p && (*m == q.partner || self.is_kin(p, *m) && (self.p(*m).stage <= Stage::Child) == kid)).collect();
            let mut best: Option<(i32, u32)> = None;
            for (b, small, n) in &beds {
                let o = self.objects.get(*b).unwrap();
                if *small && !kid {
                    continue;
                }
                let score = if o.owners.is_empty() {
                    match (kid, *small, couple, *n > 1) {
                        (true, true, ..) => 10,
                        (true, ..) => 6 - *n as i32,
                        (_, _, true, true) => 10,
                        (_, _, true, _) => 5,
                        (_, _, _, true) => 7,
                        _ => 9,
                    }
                } else if *n > o.owners.len() && o.owners.iter().all(|w| kin.contains(w)) {
                    if o.owners.contains(&q.partner) { 12 } else { 3 }
                } else if !kid && o.owners.iter().all(|w| self.p(*w).stage <= Stage::Child) {
                    2
                } else {
                    continue;
                };
                if best.is_none_or(|x| score > x.0) {
                    best = Some((score, *b));
                }
            }
            if let Some((score, b)) = best {
                let o = self.objects.get_mut(b).unwrap();
                if score == 2 {
                    o.owners.clear();
                }
                o.owners.push(p);
            }
        }
    }

    fn mate_at(&self, pid: u32) -> Option<u32> {
        let a = self.p(pid).action.as_ref()?;
        self.people
            .iter()
            .find(|q| {
                q.id != pid
                    && q.action.as_ref().is_some_and(|x| x.order.target == a.order.target && x.order.target != Target::None)
                    && q.posture == Posture::Sit
                    && q.shift.is_none()
            })
            .map(|q| q.id)
    }

    /// For the one invited: sit and wait until the inviter is in place.
    fn wait_mate(&mut self, _d: &Defs, pid: u32, phase: u8, n: f32) -> Flow {
        let t = self.tick;
        if phase == 0 {
            self.set_phase(pid, 1);
        }
        let began = self.p(pid).action.as_ref().unwrap().t0;
        if self.mate_at(pid).is_some() || (phase == 1 && t - began > (n * 10.0) as u32) {
            return Flow::Next;
        }
        Flow::Wait(t + 15)
    }

    /// A game between the two sitting at the board. The one who calls this decides the end for both.
    fn chess(&mut self, d: &Defs, pid: u32, phase: u8, n: f32) -> Flow {
        let t = self.tick;
        if phase == 0 {
            self.play(d, pid, d.anim("sit_game"), 0, true);
            self.set_phase(pid, 1);
            return Flow::Wait(t + 10);
        }
        let began = self.p(pid).action.as_ref().unwrap().t0;
        let mate = self.mate_at(pid);
        let logic = d.skill("logic");
        if (t - began) % 10 < 5 {
            self.practise(d, pid, logic, if mate.is_some() { 1.3 } else { 0.9 });
            self.add_need(pid, Need::Fun, if mate.is_some() { 0.55 } else { 0.32 });
            if mate.is_some() {
                self.add_need(pid, Need::Company, 0.35);
            }
        }
        let enough = t - began > (n * 10.0) as u32;
        if !enough {
            return Flow::Wait(t + 10);
        }
        if let Some(q) = mate {
            // Decided once, by whoever's clock runs out first.
            let (a, b) = (self.p(pid).skill(logic) as f32, self.p(q).skill(logic) as f32);
            let win = self.rng.chance((0.5 + (a - b) * 0.07).clamp(0.08, 0.92));
            let (w, l) = if win { (pid, q) } else { (q, pid) };
            self.buff(d, w, d.buff("won_game"), l, "");
            self.buff(d, l, d.buff("lost_game"), w, "");
            self.befriend(d, pid, q, 4.0, 0.0);
            let ln = self.p(l).first.clone();
            self.write_diary(w, 1, format!("Beat {ln} at chess and was very gracious about it, twice."));
            self.event(json!({"t": t, "k": "game", "winner": w, "loser": l}));
            if let Some(x) = &mut self.pm(q).action {
                x.phase = 1;
                x.t0 = 0;
                x.n = 9.0;
            }
            let steps = self.p(q).action.as_ref().map(|a| a.order.act);
            if steps.is_some() {
                self.end_action(d, q, true);
                self.pm(q).next = t + 5;
            }
        }
        self.pm(pid).anim = None;
        Flow::Next
    }

    /// Half a day of small jobs around town for whoever needs the money.
    fn odd_jobs(&mut self, d: &Defs, pid: u32, phase: u8, hours: f32) -> Flow {
        let t = self.tick;
        match phase {
            0 => {
                let lot = self.home_lot(pid);
                let g = self.lot(lot).map(|l| l.gate_world());
                if let Some(end) = self.rise(d, pid) {
                    return Flow::Wait(end);
                }
                self.set_phase(pid, 1);
                if let Some(x) = g.and_then(|g| self.stand_by(pid, lot, 0, g, 1.2)) {
                    if self.walk_to(d, pid, x) {
                        self.release_slot(pid);
                        return Flow::Walk;
                    }
                }
                Flow::Wait(t + 5)
            }
            1 => {
                self.pm(pid).out = true;
                self.mark_id(pid);
                self.set_phase(pid, 2);
                Flow::Wait(t + (hours * 600.0) as u32)
            }
            _ => {
                self.come_back(d, pid);
                let pay = (hours * self.rng.range(9.0, 15.0)) as i32;
                self.earn(d, pid, pay, "odd jobs");
                self.write_diary(pid, 1, "Did odd jobs. The odd part was the goose.".into());
                Flow::Next
            }
        }
    }

    /// A visitor's first words go to whoever they like best here; a while later they may think of leaving.
    fn greet_host(&mut self, d: &Defs, pid: u32) -> Flow {
        let lot = self.p(pid).lot;
        let host = self
            .people
            .iter()
            .filter(|q| q.present() && q.lot == lot && q.home != self.p(pid).home && self.home_lot(q.id) == lot && !q.asleep && !q.stage.small())
            .map(|q| (self.friend(pid, q.id), q.id))
            .max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)));
        let (Some((_, q)), Some(chat)) = (host, d.act_named("chat")) else { return Flow::Next };
        let id = self.new_id();
        let source = self.p(pid).mode();
        let t = self.tick;
        let p = self.pm(pid);
        p.queue.insert(0, Order { id, act: chat, target: Target::Person(q), source, ..Default::default() });
        if let Some(home) = d.act_named("go_home") {
            p.avoid.push((home, 0, t + 1_500));
        }
        Flow::Next
    }

    fn go_home(&mut self, d: &Defs, pid: u32, phase: u8) -> Flow {
        if phase == 1 {
            return Flow::Next;
        }
        let lot = self.home_lot(pid);
        if lot == 0 {
            return Flow::Fail("there is no home to go to".into());
        }
        if self.p(pid).lot == lot {
            return Flow::Next;
        }
        if let Some(end) = self.rise(d, pid) {
            return Flow::Wait(end);
        }
        let dest = self.random_spot(lot, Some(true)).or_else(|| self.random_spot(lot, None));
        match dest {
            Some(x) if self.walk_to(d, pid, x) => {
                self.release_slot(pid);
                self.set_phase(pid, 1);
                Flow::Walk
            }
            _ => Flow::Fail("there is no way home".into()),
        }
    }

    pub fn send_home(&mut self, d: &Defs, pid: u32) {
        self.pm(pid).guest = None;
        if let Some(k) = d.act_named("go_home") {
            let id = self.new_id();
            self.pm(pid).queue.clear();
            self.pm(pid).queue.push(Order { id, act: k, source: Source::Duty, ..Default::default() });
            self.interrupt(d, pid);
        }
    }

    /// Put a carried baby into the nearest free crib, or on the floor.
    pub fn lay_baby(&mut self, d: &Defs, pid: u32) {
        let Some(b) = self.people.iter().find(|q| q.carrier == pid).map(|q| q.id) else { return };
        let p = self.p(pid);
        let (lot, l, at, yaw) = (p.lot, p.l, p.pos(), p.yaw);
        let crib = self.cache(lot).and_then(|c| {
            c.tagged(d.tag("crib")).iter().copied().find(|c| !self.people.iter().any(|q| q.carrier == *c))
        });
        let (c, cl, pos) = match crib.and_then(|c| self.objects.get(c)) {
            Some(o) => (o.id, o.level, o.pos()),
            None => {
                // On the floor, where there is room to kneel down beside them.
                let ahead = at + forward(yaw) * 0.4;
                let spot = if self.standable(lot, l, ahead, pid) && !self.wall_between(lot, l, ahead, at) { Some(ahead) } else { self.free_spot_near(pid, 0.35, 1.6, None).map(|x| x.end) };
                (0, l, spot.unwrap_or(at))
            }
        };
        let q = self.pm(b);
        (q.carrier, q.lot, q.l, q.x, q.z) = (c, lot, cl, pos.x, pos.z);
        self.mark_id(b);
    }

    /// Work on a painting, novel, song, program or homework. True when it is finished.
    pub fn piece_minute(&mut self, d: &Defs, pid: u32, kind: &str) -> bool {
        if kind == "homework" {
            let quick = 1.0 + 0.08 * self.p(pid).skill(d.skill("logic")) as f32;
            let Some(j) = &mut self.pm(pid).job else { return true };
            j.homework -= quick;
            if j.homework > 0.0 {
                return false;
            }
            j.homework = 0.0;
            self.buff(d, pid, d.buff("homework_done"), 0, "");
            return true;
        }
        let (skill, hours) = match kind {
            "painting" => ("painting", 4.0),
            "novel" => ("writing", 9.0),
            "song" => ("music", 6.0),
            _ => ("coding", 7.0),
        };
        let lv = self.p(pid).skill(d.skill(skill)) as f32;
        let boost = match (d.moods[self.p(pid).mood.i()].id.as_str(), kind) {
            ("inspired", _) => 1.3,
            ("focused", "program" | "novel") => 1.3,
            _ => 1.0,
        };
        let step = (1.0 + lv * 0.05) / (hours * 60.0);
        let q = (18.0 + lv * 7.0 + self.rng.range(-10.0, 14.0)) * boost;
        let p = self.pm(pid);
        let i = match p.pieces.iter().position(|x| x.kind == kind) {
            Some(i) => i,
            None => {
                p.pieces.push(Piece { kind: kind.into(), progress: 0.0, quality: q, label: String::new() });
                p.pieces.len() - 1
            }
        };
        let w = &mut p.pieces[i];
        w.progress += step;
        w.quality += (q - w.quality) * 0.01;
        if w.progress < 1.0 {
            return false;
        }
        let quality = w.quality.clamp(5.0, 100.0);
        p.pieces.remove(i);
        let title = match d.texts.get(&format!("titles_{kind}")) {
            Some(l) if !l.is_empty() => l[self.rng.below(l.len())].clone(),
            _ => "Untitled".into(),
        };
        let title = self.fill(d, pid, 0, &title);
        let worth = quality * quality * 0.030 * hours / 4.0 + 8.0;
        let pay = (worth * self.rng.range(0.8, 1.25)) as i32;
        self.earn(d, pid, pay, &format!("{kind} sold"));
        let word = match quality {
            q if q < 30.0 => "brave",
            q if q < 55.0 => "decent",
            q if q < 80.0 => "very good",
            _ => "a masterpiece",
        };
        self.write_diary(pid, 2, format!("Finished a {kind}: \"{title}\". It is {word}. Sold it for {pay}."));
        self.buff(d, pid, d.buff(if quality > 75.0 { "made_masterpiece" } else { "finished_piece" }), 0, &format!("\"{title}\""));
        self.event(json!({"t": self.tick, "k": "piece", "who": pid, "kind": kind, "title": title, "quality": quality, "pay": pay}));
        let first = self.p(pid).first.clone();
        self.notice("piece", pid, format!("{first} finished a {kind}, \"{title}\", and sold it for {pay}."));
        true
    }

    /// Once an hour: plants grow, dust settles, puddles dry a little.
    pub fn hour_objects(&mut self, d: &Defs) {
        let bed = d.tag("garden_bed");
        let mut out = vec![];
        for o in self.objects.iter() {
            if d.obj(o.def).has(bed) && o.get("planted") > 0.0 {
                let wet = o.get("water");
                let g = (o.get("growth") + if wet > 0.0 { 1.0 / 40.0 } else { 1.0 / 160.0 }).min(1.0);
                out.push((o.id, g, (wet - 1.0).max(0.0), (o.get("weeds") + 0.012).min(1.0)));
            }
        }
        for (id, g, wet, weeds) in out {
            self.set_state(id, "growth", g);
            self.set_state(id, "water", wet);
            self.set_state(id, "weeds", weeds);
            self.set_state(id, "stage", (g * 3.0).floor() + 1.0);
            if g >= 1.0 {
                self.set_state(id, "ripe", 1.0);
            }
        }
    }
}
