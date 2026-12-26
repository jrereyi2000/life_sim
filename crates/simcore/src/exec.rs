//! The one executor that runs every interaction's steps, and what happens when they end or are interrupted.
use crate::body::Dest;
use crate::defs::*;
use crate::keys::*;
use crate::math::*;
use crate::person::*;
use crate::place::ItemLoc;
use crate::state::World;
use serde_json::json;

/// What a step says about when to go on.
pub enum Flow {
    Next,
    Jump(u16),
    /// Look again at this tick, same step.
    Wait(u32),
    /// Look again on arrival.
    Walk,
    Fail(String),
    Done,
}

const FAR: u32 = u32::MAX;

impl World {
    /// Called when `next` is due and the person is not walking.
    pub fn act(&mut self, d: &Defs, pid: u32) {
        let t = self.tick;
        let p = self.pm(pid);
        if let Some(s) = &p.shift {
            let end = s.t0 + s.dur;
            if t < end {
                p.next = end;
                return;
            }
            p.posture = s.to;
            p.shift = None;
            if p.posture == Posture::Stand {
                self.release_slot(pid);
            }
        }
        if self.p(pid).stage <= crate::defs::Stage::Child && self.waits(d, pid) {
            self.pm(pid).next = t + 10;
            return;
        }
        if self.p(pid).action.is_none() && !self.start_next(d, pid) {
            self.idle(d, pid);
            return;
        }
        for _ in 0..40 {
            let Some(a) = &self.p(pid).action else { return };
            if a.cancel {
                self.end_action(d, pid, false);
                self.pm(pid).next = t + 1;
                return;
            }
            let pc = a.pc;
            match self.run_op(d, pid) {
                Flow::Next => self.goto_pc(pid, pc + 1),
                Flow::Jump(to) => self.goto_pc(pid, to),
                Flow::Wait(until) => {
                    self.pm(pid).next = until.max(t + 1);
                    return;
                }
                Flow::Walk => {
                    self.pm(pid).next = FAR;
                    return;
                }
                Flow::Fail(why) => {
                    self.fail(d, pid, why);
                    return;
                }
                Flow::Done => {
                    self.end_action(d, pid, true);
                    self.pm(pid).next = t + 1;
                    return;
                }
            }
        }
        // A program that never waits: treat as finished.
        self.end_action(d, pid, true);
        self.pm(pid).next = t + 5;
    }

    fn goto_pc(&mut self, pid: u32, pc: u16) {
        let t = self.tick;
        if let Some(a) = &mut self.pm(pid).action {
            a.pc = pc;
            a.phase = 0;
            a.t0 = t;
        }
    }

    fn fail(&mut self, d: &Defs, pid: u32, why: String) {
        let t = self.tick;
        self.count.failed_actions += 1;
        let Some(a) = &self.p(pid).action else { return };
        let (act, target, src) = (a.order.act, a.order.target.id(), a.order.source);
        self.event(json!({"t": t, "k": "failed", "who": pid, "act": d.act(act).id, "why": why}));
        let p = self.pm(pid);
        // What has failed twice running gets a longer rest.
        p.avoid.retain(|x| x.2 + 1_200 > t);
        let again = p.avoid.iter().any(|x| x.0 == act && x.1 == target);
        p.avoid.retain(|x| x.0 != act || x.1 != target);
        p.avoid.push((act, target, t + if again { 2_400 } else { 600 }));
        if src == Source::Player || src == Source::Mind {
            let text = format!("{} could not {}: {}", self.p(pid).first, d.act(act).name.to_lowercase(), why);
            self.notice("failed", pid, text);
            self.emote(d, pid, "shrug");
        }
        let settle = d.act(act).id == "settle_small";
        self.end_action(d, pid, false);
        if settle {
            self.lay_baby(d, pid);
        }
        self.pm(pid).next = t + 3;
    }

    /// Play a short upper-body or emote clip without touching the action.
    pub fn emote(&mut self, d: &Defs, pid: u32, id: &str) {
        let a = d.anim(id);
        if a.is_none() {
            return;
        }
        let t = self.tick;
        let dur = d.anim_ticks(a);
        self.pm(pid).up = Some(Playing { id: a, t0: t, dur, looped: false, obj: 0, slot: 0 });
    }

    /// Begin an order, reserving what it needs.
    pub fn begin(&mut self, d: &Defs, pid: u32, order: Order) -> Result<(), String> {
        let roles = self.available(d, pid, order.act, order.target)?;
        for b in &roles {
            self.reserve(pid, b.obj, b.slot);
        }
        if let Target::Item(i) = order.target {
            if let Some(i) = self.items.get_mut(i) {
                i.claim = pid;
            }
        }
        let t = self.tick;
        let act = order.act;
        let item = if let Target::Item(i) = order.target { i } else { 0 };
        let target = order.target;
        let source = order.source;
        let p = self.pm(pid);
        p.up = None;
        p.action = Some(Action { order, started: t, t0: t, roles, item, ..Default::default() });
        p.next = t;
        // Talking while busy ends when the new thing leaves no room for it.
        let it = d.act(act);
        if self.p(pid).conv != 0 && !it.chatty && !self.is_talk(d, act) {
            self.leave_conv(d, pid);
        }
        self.event(json!({"t": t, "k": "start", "who": pid, "act": it.id, "doing": it.doing, "target": target.id(), "by": source}));
        Ok(())
    }

    pub fn is_talk(&self, d: &Defs, act: ActKey) -> bool {
        d.act(act).activity == d.k.talk
    }

    /// Neighbours who are still a long way off do not keep a place from an order of the player.
    fn first_come(&mut self, d: &Defs, pid: u32, target: Target) -> bool {
        let Target::Object(o) = target else { return false };
        let Some(o) = self.objects.get(o) else { return false };
        let far = o.used.iter().copied().find(|u| {
            let Some(q) = self.people.get(*u).filter(|q| *u != pid && q.pair == 0) else { return false };
            let near = (o.x - q.x) * (o.x - q.x) + (o.z - q.z) * (o.z - q.z) < 144.0;
            q.mode() == Source::Auto && q.slot.is_none() && !near && q.action.as_ref().is_some_and(|a| a.order.target == target)
        });
        if let Some(q) = far {
            self.interrupt(d, q);
        }
        far.is_some()
    }

    /// A walk to a thing that is far off and still in use by somebody else.
    fn nearer(&mut self, d: &Defs, pid: u32, target: Target) -> Option<Order> {
        let Target::Object(o) = target else { return None };
        let (o, p) = (self.objects.get(o)?, self.p(pid));
        if (o.x - p.x) * (o.x - p.x) + (o.z - p.z) * (o.z - p.z) < 64.0 && o.lot == p.lot {
            return None;
        }
        let (choice, act) = (format!("{},{},{}", o.x, o.z, o.level), d.act_named("go_here")?);
        let id = self.new_id();
        Some(Order { id, act, source: Source::Player, choice, ..Default::default() })
    }

    /// Take the next order from the queue. True if something began.
    fn start_next(&mut self, d: &Defs, pid: u32) -> bool {
        let t = self.tick;
        if let Some(o) = self.small_first(d, pid) {
            let settle = d.act(o.act).id == "settle_small";
            match self.begin(d, pid, o) {
                Ok(()) => return true,
                Err(_) if settle => self.lay_baby(d, pid),
                Err(_) => {}
            }
        }
        while !self.p(pid).queue.is_empty() {
            let o = self.pm(pid).queue.remove(0);
            if o.expires != 0 && o.expires < t {
                continue;
            }
            let (act, src) = (o.act, o.source);
            let again = (src == Source::Player).then(|| o.clone());
            match self.begin(d, pid, o) {
                Ok(()) => return true,
                Err(why) => {
                    if let Some(mut o) = again.filter(|_| World::just_taken(&why)) {
                        if o.expires == 0 {
                            o.expires = t + 1_200;
                        }
                        if t + 20 < o.expires {
                            if self.first_come(d, pid, o.target) {
                                let p = self.pm(pid);
                                p.queue.insert(0, o);
                                p.next = t + 1;
                                return true;
                            }
                            // Wait near it, not at the other end of town.
                            if let Some(near) = self.nearer(d, pid, o.target) {
                                self.pm(pid).queue.insert(0, o);
                                let _ = self.begin(d, pid, near);
                                return true;
                            }
                            let p = self.pm(pid);
                            p.queue.insert(0, o);
                            p.next = t + 20;
                            return true;
                        }
                    }
                    if src == Source::Player {
                        let text = format!("{} cannot {} now: {}", self.p(pid).first, d.act(act).name.to_lowercase(), why);
                        self.notice("refused", pid, text);
                    }
                }
            }
        }
        false
    }

    /// Finish or abandon the current action and put everything in order.
    pub fn end_action(&mut self, d: &Defs, pid: u32, done: bool) {
        let t = self.tick;
        let Some(a) = self.pm(pid).action.take() else { return };
        let it = d.act(a.order.act);
        let p = self.pm(pid);
        p.anim = None;
        p.look = None;
        p.asleep = false;
        if p.walk.take().is_some() {
            p.y = 0.0;
        }
        if let Some(o) = a.outfit.clone() {
            p.outfit = o;
        }
        for (o, k, v) in a.undo.iter().rev() {
            // Held values add up over users, so the television stays on for whoever still watches.
            let left = self.objects.get(*o).map(|x| (x.get(k) - v).max(0.0)).unwrap_or(0.0);
            self.set_state(*o, k, left);
        }
        // Items: what is in the hands, then what was left lying about unfinished.
        for i in self.p(pid).hands {
            if i != 0 {
                self.abandon(d, pid, i);
            }
        }
        for i in &a.made {
            if let Some(x) = self.items.get_mut(*i) {
                x.claim = 0;
            }
            let loose = self.items.get(*i).is_some_and(|x| !matches!(x.loc, ItemLoc::Hand(_)));
            if !done && loose {
                self.abandon(d, pid, *i);
            }
        }
        if let Target::Item(i) = a.order.target {
            if let Some(i) = self.items.get_mut(i) {
                if i.claim == pid {
                    i.claim = 0;
                }
            }
        }
        let seat = self.p(pid).slot;
        for b in &a.roles {
            if seat != Some((b.obj, b.slot)) {
                self.unreserve(pid, b.obj, b.slot);
            }
        }
        // Standing places are given up at once; seats are kept until one gets up.
        if self.p(pid).posture == Posture::Stand && self.p(pid).shift.is_none() {
            self.release_slot(pid);
        }
        if self.p(pid).pair != 0 {
            let pr = self.p(pid).pair;
            self.end_pair(d, pr, false);
        }
        if self.p(pid).conv != 0 && self.is_talk(d, a.order.act) {
            self.leave_conv(d, pid);
        }
        let minutes = (t - a.started) as f32 / 10.0;
        if done || minutes > 5.0 {
            self.job_task(d, pid, a.order.act, a.order.source, minutes);
        }
        if done {
            self.count.finished_actions += 1;
            self.after_action(d, pid, &a, minutes);
            if a.order.source != Source::Player {
                self.remember_try(d, a.order.act, a.order.target.id(), a.started);
            }
        } else if it.resume && minutes > 8.0 {
            let p = self.pm(pid);
            p.unfinished.retain(|u| u.3 > t && u.0 != a.order.act);
            p.unfinished.push((a.order.act, a.order.target, minutes, t + 3000));
        }
        self.mark_id(pid);
        self.event(json!({"t": t, "k": "end", "who": pid, "act": it.id, "done": done}));
    }

    /// Stop what they do now. Used by orders, urgent needs and emergencies.
    pub fn interrupt(&mut self, d: &Defs, pid: u32) {
        if self.p(pid).action.is_none() {
            return;
        }
        self.end_action(d, pid, false);
        let t = self.tick;
        let p = self.pm(pid);
        p.next = match &p.shift {
            Some(s) => s.t0 + s.dur,
            None => t + 1,
        };
    }

    fn after_action(&mut self, d: &Defs, pid: u32, a: &Action, minutes: f32) {
        let t = self.tick;
        let act = a.order.act;
        let it = d.act(act);
        let p = self.pm(pid);
        p.unfinished.retain(|u| u.0 != act && u.3 > t);
        p.recent.push(Recent { act, activity: it.activity, t });
        if p.recent.len() > 24 {
            p.recent.remove(0);
        }
        for tr in p.traits.clone() {
            for x in &d.traits[tr.i()].after {
                let hit = (x.activity == it.activity && !x.activity.is_none()) || x.interaction == act;
                if hit && minutes >= 3.0 && self.rng.chance(if x.chance > 0.0 { x.chance } else { 1.0 }) {
                    self.buff(d, pid, x.moodlet, 0, "");
                }
            }
        }
        if self.p(pid).party != 0 && minutes > 2.0 {
            let id = format!("act:{}", d.activities[it.activity.i()].id);
            self.party_hit(d, pid, &id, 1.0);
        }
        self.face_fear(d, pid, act);
        self.want_done(d, pid, act, it.activity);
    }

    fn run_op(&mut self, d: &Defs, pid: u32) -> Flow {
        let t = self.tick;
        let p = self.p(pid);
        let a = p.action.as_ref().unwrap();
        let phase = a.phase;
        let target = a.order.target;
        if let Target::Object(o) = target {
            if self.objects.get(o).is_none() {
                return Flow::Fail("it is gone".into());
            }
        }
        let it = d.act(a.order.act);
        let Some(op) = it.ops.get(a.pc as usize) else { return Flow::Done };
        let role = |r: RoleIx| a.roles.get(r as usize).copied().unwrap_or(Bound { obj: 0, slot: 255 });
        match op {
            Op::Goto { role: r, .. } => {
                let b = role(*r);
                self.op_goto(d, pid, b, phase)
            }
            Op::GotoItem => self.op_goto_item(d, pid, phase),
            Op::GotoPerson(near) => self.op_goto_person(d, pid, phase, *near),
            Op::Wander(to) => self.op_wander(d, pid, phase, to),
            Op::Stand => match phase {
                0 => match self.rise(d, pid) {
                    Some(end) => {
                        self.set_phase(pid, 1);
                        Flow::Wait(end)
                    }
                    None => Flow::Next,
                },
                _ => Flow::Next,
            },
            Op::Anim { ids, times, upper } => {
                if phase == 0 {
                    let id = *self.rng.pick(ids).unwrap();
                    let dur = ((d.anim_ticks(id) as f32 * times) as u32).max(1);
                    if *upper {
                        self.pm(pid).up = Some(Playing { id, t0: t, dur, looped: false, obj: 0, slot: 0 });
                    } else {
                        self.play(d, pid, id, dur, *times > 1.5);
                    }
                    self.set_phase(pid, 1);
                    Flow::Wait(t + dur)
                } else {
                    self.pm(pid).anim = None;
                    Flow::Next
                }
            }
            Op::Loop(l) => self.op_loop(d, pid, phase, l),
            Op::Spawn(i) => {
                self.spawn_in_hand(d, pid, *i);
                Flow::Next
            }
            Op::Take(more) => self.op_take(d, pid, phase, *more),
            Op::LetGo(r) => {
                let b = role(*r);
                if b.slot != 255 && self.p(pid).slot != Some((b.obj, b.slot)) {
                    self.unreserve(pid, b.obj, b.slot);
                    if let Some(x) = self.pm(pid).action.as_mut().and_then(|a| a.roles.iter_mut().find(|x| **x == b)) {
                        x.slot = 255;
                    }
                }
                Flow::Next
            }
            Op::TakeBack => {
                if phase == 0 {
                    self.play(d, pid, d.anim("pick_up"), 12, false);
                    self.set_phase(pid, 1);
                    return Flow::Wait(t + 12);
                }
                let last = a.made.last().copied().unwrap_or(0);
                if self.items.get(last).is_some() {
                    self.to_hand(pid, last);
                }
                Flow::Next
            }
            Op::Put { role: r, surface } => {
                if phase == 0 {
                    if self.p(pid).hands[0] == 0 {
                        return Flow::Next;
                    }
                    self.play(d, pid, d.anim("put_down"), 12, false);
                    self.set_phase(pid, 1);
                    return Flow::Wait(t + 12);
                }
                let b = role(*r);
                self.put_down(d, pid, b.obj, surface);
                Flow::Next
            }
            Op::Turn(k) => {
                let i = if self.p(pid).hands[0] != 0 {
                    self.p(pid).hands[0]
                } else {
                    a.item
                };
                self.turn_item(d, i, *k);
                Flow::Next
            }
            Op::Discard => {
                let i = if self.p(pid).hands[0] != 0 { self.p(pid).hands[0] } else { a.item };
                self.remove_item(i);
                Flow::Next
            }
            Op::Set { role: r, key, value, hold } => {
                let b = role(*r);
                if let Some(o) = self.objects.get(b.obj) {
                    let mut v = *value;
                    if *hold {
                        v += o.get(key);
                        self.pm(pid).action.as_mut().unwrap().undo.push((b.obj, key.clone(), *value));
                    }
                    self.set_state(b.obj, key, v);
                }
                Flow::Next
            }
            Op::Add { role: r, key, value } => {
                let b = role(*r);
                if let Some(o) = self.objects.get(b.obj) {
                    let v = o.get(key) + value;
                    self.set_state(b.obj, key, v);
                }
                Flow::Next
            }
            Op::Dirty { role: r, add } => {
                let b = role(*r);
                let k = self.mess_factor(d, pid) * self.objects.get(b.obj).map(|o| self.upgrades(d, o).filter_map(|u| u.dirt).product::<f32>()).unwrap_or(1.0);
                if let Some(o) = self.objects.get_mut(b.obj) {
                    o.dirt = (o.dirt + if *add > 0.0 { add * k } else { *add }).clamp(0.0, 100.0);
                    self.touched.insert(b.obj);
                }
                Flow::Next
            }
            Op::Wear { role: r, amount } => {
                let b = role(*r);
                self.wear_out(d, pid, b.obj, *amount);
                Flow::Next
            }
            Op::Unless { cond, to } => {
                if self.met(d, pid, target, &cond.kind) {
                    Flow::Next
                } else {
                    Flow::Jump(*to)
                }
            }
            Op::UnlessChance { p: base, skill, per_level, traits, to } => {
                let me = self.p(pid);
                let mut q = *base;
                if !skill.is_none() {
                    q += per_level * me.skill(*skill) as f32;
                }
                for (tr, add) in traits {
                    if me.has(*tr) {
                        q += add;
                    }
                }
                if self.rng.chance(q) {
                    Flow::Next
                } else {
                    Flow::Jump(*to)
                }
            }
            Op::Jump(to) => Flow::Jump(*to),
            Op::Buff { id, who } => {
                for q in self.audience(pid, who) {
                    self.buff(d, q, *id, if q == pid { target_person(target) } else { pid }, "");
                }
                Flow::Next
            }
            Op::Need { who, add } => {
                for q in self.audience(pid, who) {
                    for (n, v) in add {
                        self.add_need(q, *n, *v);
                    }
                }
                Flow::Next
            }
            Op::Skill { id, minutes } => {
                self.practise(d, pid, *id, *minutes);
                Flow::Next
            }
            Op::Money { amount, why } => {
                let h = self.p(pid).home;
                self.money(h, *amount, why);
                Flow::Next
            }
            Op::Friend(x) => {
                if let Target::Person(q) = target {
                    self.befriend(d, pid, q, *x, 0.0);
                }
                Flow::Next
            }
            Op::Outfit(o) => {
                let p = self.pm(pid);
                let old = std::mem::replace(&mut p.outfit, o.clone());
                let a = p.action.as_mut().unwrap();
                if a.outfit.is_none() {
                    a.outfit = Some(old);
                }
                Flow::Next
            }
            Op::Then { act, p: chance, tidy } => {
                let q = if *tidy { (chance + self.tidiness(d, pid)).clamp(0.02, 1.0) } else { *chance };
                if self.rng.chance(q) {
                    let src = self.p(pid).mode();
                    let id = self.new_id();
                    let t2 = if a_item_target(d, *act) { Target::Item(self.last_item(pid)) } else { target };
                    // What follows never outranks what the player asked for next.
                    let o = Order { id, act: *act, target: t2, source: if src == Source::Player { Source::Auto } else { src }, ..Default::default() };
                    // The player's waiting orders go before tidying up.
                    let n = self.pm(pid);
                    if !(*tidy && n.queue.iter().any(|q| q.source == Source::Player)) {
                        n.queue.insert(0, o);
                    }
                }
                Flow::Next
            }
            Op::Invite { act, wait } => self.op_invite(d, pid, phase, *act, *wait),
            Op::Say { line, icon } => {
                self.say(d, pid, 0, line, icon);
                Flow::Next
            }
            Op::Diary { text, weight } => {
                let s = self.fill(d, pid, target_person(target), text);
                self.write_diary(pid, *weight, s);
                Flow::Next
            }
            Op::Event(name) => {
                self.event(json!({"t": t, "k": name, "who": pid, "target": target.id()}));
                Flow::Next
            }
            Op::Call { name, arg, n } => self.call(d, pid, name, arg, *n, phase),
            Op::End => Flow::Done,
        }
    }

    pub fn set_phase(&mut self, pid: u32, ph: u8) {
        let t = self.tick;
        if let Some(a) = &mut self.pm(pid).action {
            a.phase = ph;
            a.t0 = t;
        }
    }

    pub fn audience(&self, pid: u32, who: &str) -> Vec<u32> {
        let p = self.p(pid);
        match who {
            "me" => vec![pid],
            "target" => match p.action.as_ref().map(|a| a.order.target) {
                Some(Target::Person(q)) => vec![q],
                _ => vec![],
            },
            "room" => {
                let r = self.person_room(pid);
                self.others_here(pid)
                    .into_iter()
                    .filter(|q| self.person_room(*q) == r && !self.p(*q).asleep)
                    .collect()
            }
            "home" => self.others_here(pid).into_iter().filter(|q| self.p(*q).home == p.home).collect(),
            _ => vec![],
        }
    }

    /// Walk to a slot and take it. Phases: 0 get up, 1 plan, 2 arrive, 3 settle.
    pub fn op_goto(&mut self, d: &Defs, pid: u32, b: Bound, phase: u8) -> Flow {
        if b.obj == 0 {
            return Flow::Next;
        }
        if self.objects.get(b.obj).is_none() {
            return Flow::Fail("it is gone".into());
        }
        let p = self.p(pid);
        if b.slot == 255 {
            // No slot: stand within reach of the object.
            return self.op_goto_near(d, pid, b.obj, phase);
        }
        let there = p.slot == Some((b.obj, b.slot));
        match phase {
            0 => {
                if there && p.shift.is_none() {
                    return Flow::Next;
                }
                if !self.reserve(pid, b.obj, b.slot) {
                    return Flow::Fail("somebody took the place".into());
                }
                if let Some(end) = self.rise(d, pid) {
                    self.set_phase(pid, 1);
                    return Flow::Wait(end);
                }
                self.set_phase(pid, 1);
                self.op_goto(d, pid, b, 1)
            }
            1 => {
                let Some(dest) = self.dest_for_slot(d, pid, b.obj, b.slot) else {
                    return Flow::Fail("there is no way to it".into());
                };
                if !self.walk_to(d, pid, dest) {
                    return Flow::Fail("there is no way to it".into());
                }
                self.release_slot(pid);
                self.set_phase(pid, 2);
                Flow::Walk
            }
            2 => {
                let o = self.objects.get(b.obj).unwrap();
                let spot = o.slot_pos(d, b.slot as usize);
                let kind = d.obj(o.def).slots[b.slot as usize].kind;
                let (lot, l) = (o.lot, o.level);
                let mine = self.p(pid).pos();
                let blocker = self
                    .spots
                    .iter()
                    .find(|s| s.here && s.id != pid && s.lot == lot && s.l == l && s.p.dist2(mine) < 0.09 && !s.moving)
                    .map(|s| s.id);
                let tries = self.p(pid).action.as_ref().unwrap().tries;
                if let (Some(q), true) = (blocker, tries < 5) {
                    self.nudge(d, q, pid);
                    self.pm(pid).action.as_mut().unwrap().tries += 1;
                    return Flow::Wait(self.tick + 8);
                }
                self.reserve(pid, b.obj, b.slot);
                match self.settle(d, pid, b.obj, b.slot) {
                    Some(end) => {
                        self.set_phase(pid, 3);
                        Flow::Wait(end)
                    }
                    None => {
                        if kind == SlotKind::Stand {
                            let p = self.pm(pid);
                            p.x = spot.x;
                            p.z = spot.z;
                            self.mark_id(pid);
                        }
                        Flow::Next
                    }
                }
            }
            _ => Flow::Next,
        }
    }

    fn op_goto_near(&mut self, d: &Defs, pid: u32, obj: u32, phase: u8) -> Flow {
        match phase {
            0 => {
                let o = self.objects.get(obj).unwrap();
                let p = self.p(pid);
                if p.lot == o.lot && p.l == o.level && o.dist_to(d, p.pos()) < 0.75 && p.posture == Posture::Stand {
                    let at = o.pos();
                    self.face(pid, at);
                    return Flow::Next;
                }
                if let Some(end) = self.rise(d, pid) {
                    self.set_phase(pid, 1);
                    return Flow::Wait(end);
                }
                self.op_goto_near(d, pid, obj, 1)
            }
            1 => {
                let o = self.objects.get(obj).unwrap();
                let (lot, l, at) = (o.lot, o.level, o.pos());
                let reach = d.obj(o.def).half().len() + 1.0;
                let Some(dest) = self.stand_by(pid, lot, l, at, reach) else {
                    return Flow::Fail("there is no way to it".into());
                };
                if !self.walk_to(d, pid, dest) {
                    return Flow::Fail("there is no way to it".into());
                }
                self.release_slot(pid);
                self.set_phase(pid, 2);
                Flow::Walk
            }
            _ => {
                let at = self.objects.get(obj).unwrap().pos();
                self.face(pid, at);
                Flow::Next
            }
        }
    }

    /// Nearest free cell to a point, as a destination.
    pub fn stand_by(&self, pid: u32, lot: u32, l: u8, at: V2, reach: f32) -> Option<Dest> {
        let c = self.cache(lot)?;
        let org = self.lot(lot)?.origin();
        let area = if self.people.get(pid).is_some_and(|p| p.lot == lot) { self.area_of(pid) } else { 0 };
        let cell = c.nav.snap_in(l, at - org, reach, area)?;
        let q = c.nav.spot(cell).p + org;
        Some(Dest { lot, l, near: q, end: q })
    }

    fn op_goto_item(&mut self, d: &Defs, pid: u32, phase: u8) -> Flow {
        let iid = self.p(pid).action.as_ref().unwrap().item;
        let Some(it) = self.items.get(iid) else { return Flow::Fail("it is gone".into()) };
        if it.loc == ItemLoc::Hand(pid) {
            return Flow::Next;
        }
        if let ItemLoc::In(o) = it.loc {
            return self.op_goto_near(d, pid, o, phase);
        }
        let Some((lot, l, at, _)) = self.item_place(d, it) else { return Flow::Fail("it is gone".into()) };
        match phase {
            0 => {
                let p = self.p(pid);
                // Already within reach, also from a chair.
                let reach = if p.posture == Posture::Sit { 0.8 } else { 0.7 };
                if p.lot == lot && p.l == l && p.pos().dist(at) < reach && p.shift.is_none() {
                    return Flow::Next;
                }
                if let Some(end) = self.rise(d, pid) {
                    self.set_phase(pid, 1);
                    return Flow::Wait(end);
                }
                self.op_goto_item(d, pid, 1)
            }
            1 => {
                let Some(dest) = self.stand_by(pid, lot, l, at, 1.25) else {
                    return Flow::Fail("it is out of reach".into());
                };
                if !self.walk_to(d, pid, dest) {
                    return Flow::Fail("it is out of reach".into());
                }
                self.release_slot(pid);
                self.set_phase(pid, 2);
                Flow::Walk
            }
            _ => {
                self.face(pid, at);
                Flow::Next
            }
        }
    }

    fn op_goto_person(&mut self, d: &Defs, pid: u32, phase: u8, near: f32) -> Flow {
        let Some(Target::Person(q)) = self.p(pid).action.as_ref().map(|a| a.order.target) else {
            return Flow::Fail("nobody to go to".into());
        };
        let Some(o) = self.people.get(q) else { return Flow::Fail("they are gone".into()) };
        if !o.present() {
            return Flow::Fail(format!("{} has left", o.first));
        }
        if o.stage <= crate::defs::Stage::Child && o.tended != pid && o.lot == self.p(pid).lot && self.is_care(d, self.p(pid).acting().unwrap_or(ActKey::NONE)) && o.pos().dist(self.p(pid).pos()) < 7.0 {
            self.wait_for(d, q, pid);
        }
        let o = self.p(q);
        let p = self.p(pid);
        if o.carrier == pid {
            return Flow::Next;
        }
        let dist = p.pos().dist(o.pos());
        let same = p.lot == o.lot && p.l == o.l;
        let clear = same && !self.wall_between(p.lot, p.l, p.pos(), o.pos());
        match phase {
            0 => {
                if clear && dist < near + 0.7 {
                    return Flow::Next;
                }
                if let Some(end) = self.rise(d, pid) {
                    self.set_phase(pid, 1);
                    return Flow::Wait(end);
                }
                self.op_goto_person(d, pid, 1, near)
            }
            1 => {
                let (lot, l, at) = (o.lot, o.l, o.pos());
                let from = if same { p.pos() } else { at + v2(0.0, 1.0) };
                let ahead = (from - at).norm();
                // Try the near side first, then around them.
                let mut dest = None;
                for k in 0..8 {
                    let turn = [0.0, 0.8, -0.8, 1.6, -1.6, 2.4, -2.4, 3.14][k];
                    let (s, c) = (sin(turn), cos(turn));
                    let dir = v2(ahead.x * c + ahead.z * s, -ahead.x * s + ahead.z * c);
                    let q2 = at + dir * near;
                    if self.standable(lot, l, q2, pid) && !self.wall_between(lot, l, q2, at) {
                        dest = Some(Dest { lot, l, near: q2, end: q2 });
                        break;
                    }
                }
                // Somebody in a crib is reached from its open side.
                if let Some((c, _)) = o.slot.filter(|_| o.stage == crate::defs::Stage::Baby) {
                    dest = self.dest_for_slot(d, pid, c, 0).or(dest);
                }
                let dest = match dest.or_else(|| self.stand_by(pid, lot, l, at, 2.2)) {
                    Some(x) => x,
                    None => return Flow::Fail("there is no way to them".into()),
                };
                if !self.walk_to(d, pid, dest) {
                    return Flow::Fail("there is no way to them".into());
                }
                self.release_slot(pid);
                self.set_phase(pid, 2);
                Flow::Walk
            }
            _ => {
                let at = o.pos();
                self.face(pid, at);
                if clear && dist < near + 1.0 {
                    return Flow::Next;
                }
                let a = self.pm(pid).action.as_mut().unwrap();
                a.tries += 1;
                if a.tries > 5 {
                    return Flow::Fail("they keep walking away".into());
                }
                self.set_phase(pid, 1);
                self.op_goto_person(d, pid, 1, near)
            }
        }
    }

    fn op_wander(&mut self, d: &Defs, pid: u32, phase: u8, to: &str) -> Flow {
        match phase {
            0 => {
                if let Some(end) = self.rise(d, pid) {
                    self.set_phase(pid, 1);
                    return Flow::Wait(end);
                }
                self.op_wander(d, pid, 1, to)
            }
            1 => {
                let p = self.p(pid);
                let dest = match to {
                    "near" => self.free_spot_near(pid, 0.8, 3.0, None),
                    "gate" => {
                        let lot = if p.lot == 0 { self.home_lot(pid) } else { p.lot };
                        self.lot(lot).map(|l| l.gate_world()).and_then(|g| self.stand_by(pid, lot, 0, g, 1.0))
                    }
                    "home" => self.random_spot(self.home_lot(pid), Some(true)),
                    "outdoors" => self.random_spot(p.lot, Some(false)),
                    _ => self.random_spot(p.lot, Some(true)),
                };
                // No room to roam: right here will do.
                let Some(dest) = dest else { return Flow::Next };
                if !self.walk_to(d, pid, dest) {
                    return Flow::Fail("there is no way".into());
                }
                self.release_slot(pid);
                self.set_phase(pid, 2);
                Flow::Walk
            }
            _ => Flow::Next,
        }
    }

    /// A random free place on a lot, indoors or out.
    pub fn random_spot(&mut self, lot: u32, indoors: Option<bool>) -> Option<Dest> {
        let (w, dd, levels, org) = self.lot(lot).map(|l| (l.w as f32, l.d as f32, l.levels, l.origin()))?;
        for _ in 0..40 {
            let l = self.rng.below(levels as usize) as u8;
            let q = org + v2(self.rng.range(0.5, w - 0.5), self.rng.range(0.5, dd - 0.5));
            let room = self.room_of(lot, l, q);
            let area = self.cache(lot).and_then(|c| c.nav.cell(l, q - org).map(|i| c.nav.area[i])).unwrap_or(0);
            let gate = self.cache(lot).map(|c| c.main).unwrap_or(0);
            if room != 0
                && indoors.is_none_or(|i| i != self.outside(lot, room))
                && area == gate
                && self.standable(lot, l, q, 0)
            {
                return Some(Dest { lot, l, near: q, end: q });
            }
        }
        None
    }

    fn op_loop(&mut self, d: &Defs, pid: u32, phase: u8, l: &LoopOp) -> Flow {
        let t = self.tick;
        if phase == 0 {
            let id = *self.rng.pick(&l.anims).unwrap();
            self.play(d, pid, id, 0, true);
            let mut span = self.rng.range(l.minutes[0], l.minutes[1]);
            if !l.recipe.is_empty() {
                let r = d.recipes.get(self.p(pid).action.as_ref().unwrap().recipe.i());
                let want = r.map(|r| if l.recipe == "chop" { r.chop } else { r.cook }).unwrap_or(l.minutes[0]);
                span = want.clamp(l.minutes[0], l.minutes[1]);
            }
            let hi = if l.until.is_empty() && !l.eat { span } else { l.minutes[1] };
            // Pick up where an interrupted attempt left off.
            let act = self.p(pid).action.as_ref().unwrap().order.act;
            let credit = self.p(pid).unfinished.iter().find(|u| u.0 == act).map(|u| u.2).unwrap_or(0.0);
            let hi = (hi - credit).max(l.minutes[0].min(hi)).max(1.0);
            let p = self.pm(pid);
            p.asleep = l.asleep;
            let a = p.action.as_mut().unwrap();
            a.looping = true;
            a.lo = t + (l.minutes[0] * 10.0) as u32;
            a.hi = t + (hi * 10.0) as u32;
            let hi = a.hi;
            self.set_phase(pid, 1);
            return Flow::Wait(hi);
        }
        let a = self.p(pid).action.as_ref().unwrap();
        if t < a.hi {
            return Flow::Wait(a.hi);
        }
        let p = self.pm(pid);
        p.asleep = false;
        p.anim = None;
        p.action.as_mut().unwrap().looping = false;
        Flow::Next
    }

    fn op_take(&mut self, d: &Defs, pid: u32, phase: u8, more: Option<Tag>) -> Flow {
        let t = self.tick;
        let iid = self.p(pid).action.as_ref().unwrap().item;
        let Some(it) = self.items.get(iid) else { return Flow::Fail("it is gone".into()) };
        if it.loc == ItemLoc::Hand(pid) {
            return Flow::Next;
        }
        if phase == 0 {
            let floor = matches!(it.loc, ItemLoc::Floor { .. });
            let clip = d.anim(if floor { "pick_floor" } else { "pick_up" });
            let dur = d.anim_ticks(clip);
            self.play(d, pid, clip, dur, false);
            self.set_phase(pid, 1);
            return Flow::Wait(t + dur);
        }
        if let ItemLoc::Hand(_) = it.loc {
            return Flow::Fail("somebody else took it".into());
        }
        let (def, place) = (it.def, self.item_place(d, it));
        self.to_hand(pid, iid);
        if let (Some(tag), Some((lot, l, at, _))) = (more, place) {
            let room = d.item(def).stack.max(1);
            let extra: Vec<u32> = self
                .items
                .iter()
                .filter(|x| x.id != iid && x.claim == 0 && x.lot == lot && d.item(x.def).tags.contains(&tag))
                .filter(|x| !matches!(x.loc, ItemLoc::Hand(_) | ItemLoc::In(_)))
                .filter(|x| self.item_place(d, x).is_some_and(|y| y.1 == l && y.2.dist(at) < 2.2))
                .map(|x| x.id)
                .take(room as usize - 1)
                .collect();
            let n = extra.len() as u8;
            for x in extra {
                self.remove_item(x);
            }
            if let Some(i) = self.items.get_mut(iid) {
                i.count = 1 + n;
            }
        }
        Flow::Next
    }
}

fn target_person(t: Target) -> u32 {
    if let Target::Person(q) = t {
        q
    } else {
        0
    }
}
fn a_item_target(d: &Defs, act: ActKey) -> bool {
    matches!(d.act(act).on, On::Item(_))
}
