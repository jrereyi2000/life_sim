//! Conversations: who stands where, who speaks next, what they say, whether it lands.
use crate::defs::*;
use crate::keys::*;
use crate::math::*;
use crate::person::*;
use crate::state::*;
use serde_json::json;

pub const TONES: [&str; 7] = ["warm", "funny", "deep", "tense", "awkward", "flirty", "dull"];
pub const MAX_TALKERS: usize = 6;

impl World {
    /// Can this person be drawn into talk right now? "busy" people cannot; chatty ones talk while they work.
    pub fn can_talk(&self, d: &Defs, who: u32) -> bool {
        let p = self.p(who);
        if !p.present() || p.asleep || p.stage.small() || p.pair != 0 || p.lot == 0 {
            return false;
        }
        match &p.action {
            None => true,
            Some(a) => {
                let it = d.act(a.order.act);
                self.is_talk(d, a.order.act)
                    || it.chatty
                    || (a.order.source == Source::Auto && !it.private && p.needs[2] > 20.0 && p.needs[0] > 15.0)
            }
        }
    }

    /// Step of the "chat" action: open or join a conversation with the target, then stay until it is over.
    pub fn converse(&mut self, d: &Defs, pid: u32, phase: u8) -> Flow2 {
        let t = self.tick;
        if phase == 1 {
            return if self.p(pid).conv != 0 || self.p(pid).pair != 0 { Flow2::Wait(t + 30) } else { Flow2::Over };
        }
        let a = self.p(pid).action.as_ref().unwrap();
        let (social, src) = (a.order.social, a.order.source);
        let Target::Person(q) = a.order.target else {
            // The one being talked to: stays as long as the talk does.
            if self.p(pid).conv == 0 {
                return Flow2::Over;
            }
            self.set_phase(pid, 1);
            return Flow2::Wait(t + 30);
        };
        if self.p(pid).conv == 0 {
            if !self.can_talk(d, q) {
                // An order is worth waiting for: until they come out of the bathroom, say.
                let since = self.p(pid).action.as_ref().map(|a| a.started).unwrap_or(t);
                let o = self.p(q);
                if src == Source::Player && t < since + 500 && o.present() && !o.asleep && o.lot == self.p(pid).lot {
                    if o.l != self.p(pid).l || o.pos().dist(self.p(pid).pos()) > 2.4 {
                        self.pm(pid).action.as_mut().unwrap().pc = 0;
                    }
                    return Flow2::Wait(t + 15);
                }
                return Flow2::No("they are busy");
            }
            let their = self.p(q).conv;
            if their != 0 {
                if self.convs.get(their).is_none_or(|c| c.members.len() >= MAX_TALKERS) {
                    return Flow2::No("there is no room in that conversation");
                }
                self.join(d, their, pid);
            } else {
                self.open_conv(d, pid, q);
            }
        }
        let c = self.p(pid).conv;
        if !social.is_none() {
            if let Some(m) = self.convs.get_mut(c).and_then(|c| c.members.iter_mut().find(|m| m.id == pid)) {
                m.asked.push((social, q));
            }
        }
        if src == Source::Player {
            if let Some(c) = self.convs.get_mut(c) {
                c.ends = c.ends.max(t + 300);
            }
        }
        self.set_phase(pid, 1);
        Flow2::Wait(t + 30)
    }

    fn member(&self, d: &Defs, pid: u32) -> Member {
        let p = self.p(pid);
        let busy = p.posture != Posture::Stand
            || p.shift.is_some()
            || p.action.as_ref().is_some_and(|a| !self.is_talk(d, a.order.act));
        Member {
            id: pid,
            standing: !busy,
            x: p.x,
            z: p.z,
            since: self.tick,
            ready: true,
            asked: vec![],
            patience: 1.0,
        }
    }

    pub fn open_conv(&mut self, d: &Defs, a: u32, b: u32) -> u32 {
        // The one spoken to stops what cannot be done while talking.
        self.make_listen(d, b);
        let id = self.new_id();
        let span = self.rng.range(180.0, 420.0) as u32;
        let (pa, pb) = (self.p(a), self.p(b));
        let mid = pa.pos().lerp(pb.pos(), 0.5);
        let members = vec![self.member(d, a), self.member(d, b)];
        self.convs.insert(Conv {
            id,
            lot: pa.lot,
            level: pa.l,
            x: mid.x,
            z: mid.z,
            members,
            until: self.tick + 4,
            started: self.tick,
            ends: self.tick + span,
            speaker: b,
            ..Default::default()
        });
        self.pm(a).conv = id;
        self.pm(b).conv = id;
        let (x, y) = (self.p(a).pos(), self.p(b).pos());
        self.turn_to(d, a, y);
        self.turn_to(d, b, x);
        if self.rel(a, b).is_none() {
            self.rel_mut(a, b);
            self.event(json!({"t": self.tick, "k": "met", "who": a, "with": b}));
            let n = self.p(b).first.clone();
            self.write_diary(a, 1, format!("Met {n} today."));
            let n = self.p(a).first.clone();
            self.write_diary(b, 1, format!("Met {n} today."));
        }
        id
    }

    /// Standing or idle people turn; seated ones only move their eyes.
    fn turn_to(&mut self, d: &Defs, pid: u32, at: V2) {
        let p = self.p(pid);
        let free = p.posture == Posture::Stand
            && p.shift.is_none()
            && p.walk.is_none()
            && p.action.as_ref().is_none_or(|a| self.is_talk(d, a.order.act));
        if free {
            self.face(pid, at);
        }
        self.pm(pid).look = Some([at.x, 1.5, at.z]);
    }

    /// Give somebody the "being talked to" action unless they can talk while busy.
    fn make_listen(&mut self, d: &Defs, pid: u32) {
        let p = self.p(pid);
        let chatty = p.action.as_ref().is_some_and(|a| d.act(a.order.act).chatty || self.is_talk(d, a.order.act));
        if chatty {
            return;
        }
        if p.action.is_some() {
            self.interrupt(d, pid);
        }
        if let Some(k) = d.act_named("listen") {
            let id = self.new_id();
            let o = Order { id, act: k, source: Source::Auto, ..Default::default() };
            let _ = self.begin(d, pid, o);
        }
    }

    pub fn join(&mut self, d: &Defs, conv: u32, pid: u32) {
        let m = self.member(d, pid);
        let me = self.p(pid).pos();
        let Some(c) = self.convs.get_mut(conv) else { return };
        let old: Vec<u32> = c.members.iter().map(|m| m.id).collect();
        c.members.push(m);
        c.ends = c.ends.max(self.tick + 150);
        let mid = v2(c.x, c.z);
        let n = c.members.len() as f32;
        let nm = mid + (me - mid) * (1.0 / n);
        c.x = nm.x;
        c.z = nm.z;
        self.pm(pid).conv = conv;
        self.turn_to(d, pid, mid);
        for o in old {
            if self.rel(pid, o).is_none() {
                self.rel_mut(pid, o);
            }
        }
    }

    pub fn leave_conv(&mut self, d: &Defs, pid: u32) {
        let id = std::mem::take(&mut self.pm(pid).conv);
        let t = self.tick;
        let p = self.pm(pid);
        p.look = None;
        if p.up.as_ref().is_some_and(|u| u.looped) {
            p.up = None;
        }
        // The chat action notices and ends.
        if p.walk.is_none() && p.shift.is_none() {
            p.next = p.next.min(t + 1);
        }
        let Some(c) = self.convs.get_mut(id) else { return };
        c.members.retain(|m| m.id != pid);
        if c.members.len() < 2 {
            self.close_conv(d, id);
        }
    }

    pub fn close_conv(&mut self, d: &Defs, id: u32) {
        let Some(c) = self.convs.remove(id) else { return };
        let tone = tone_label(&c.tone);
        for m in &c.members {
            for (s, to) in &m.asked {
                self.ask_again(d, m.id, *to, *s);
            }
            if self.p(m.id).conv == id {
                self.pm(m.id).conv = 0;
                let t = self.tick;
                let p = self.pm(m.id);
                p.look = None;
                if p.up.as_ref().is_some_and(|u| u.looped) {
                    p.up = None;
                }
                if p.walk.is_none() && p.shift.is_none() {
                    p.next = p.next.min(t + 1 + m.id % 7);
                }
            }
        }
        if c.turns >= 4 {
            let b = match tone {
                "warm" | "funny" => "good_talk",
                "deep" => "deep_talk",
                "tense" => "tense_talk",
                "awkward" => "awkward_talk",
                "dull" => "dull_talk",
                _ => "",
            };
            for m in &c.members {
                let other = c.members.iter().find(|o| o.id != m.id).map(|o| o.id).unwrap_or(0);
                if tone == "dull" && c.turns >= 14 && c.members.len() == 2 && self.rng.chance(0.35) {
                    self.feel(d, m.id, other, d.feeling("sick_of"), "");
                }
                self.buff(d, m.id, d.buff(b), other, "");
            }
        }
    }

    /// Two standing talkers in one spot shuffle apart, a few centimetres a tick.
    pub fn elbow_room(&mut self, id: u32) {
        let Some(c) = self.convs.get(id) else { return };
        let on_foot: Vec<(u32, V2)> = c
            .members
            .iter()
            .map(|m| self.p(m.id))
            .filter(|p| p.posture == Posture::Stand && p.walk.is_none() && p.shift.is_none() && p.pair == 0 && p.slot.is_none() && p.lot == c.lot && p.l == c.level)
            .map(|p| (p.id, p.pos()))
            .collect();
        let (lot, l) = (c.lot, c.level);
        for (i, a) in on_foot.iter().enumerate() {
            for b in &on_foot[i + 1..] {
                let gap = a.1.dist(b.1);
                if gap > 0.55 {
                    continue;
                }
                let away = if gap > 0.02 { (a.1 - b.1) * (1.0 / gap) } else { forward((a.0 % 7) as f32) };
                for (who, at, by) in [(a.0, a.1, 0.05), (b.0, b.1, -0.05)] {
                    let q = at + away * by;
                    let ok = self.lot(lot).zip(self.cache(lot)).is_some_and(|(x, c)| c.nav.free(l, q - x.origin()) && !c.nav.crosses_wall(l, at - x.origin(), q - x.origin()));
                    if ok {
                        let p = self.pm(who);
                        (p.x, p.z) = (q.x, q.z);
                        self.mark_id(who);
                    }
                }
            }
        }
    }

    /// Called when a conversation's timer runs out.
    pub fn conv_step(&mut self, d: &Defs, id: u32) {
        let t = self.tick;
        self.prune(d, id);
        let Some(c) = self.convs.get(id) else { return };
        match c.phase {
            0 => self.next_line(d, id),
            1 => self.land(d, id),
            2 => {
                let pause = 4 + self.rng.below(12) as u32;
                let c = self.convs.get_mut(id).unwrap();
                c.phase = 0;
                c.until = t + pause;
            }
            _ => {
                // A pair scene ends through its own path; this is only a safety net.
                let busy = c.members.iter().any(|m| self.p(m.id).pair != 0);
                let c = self.convs.get_mut(id).unwrap();
                if !busy {
                    c.phase = 0;
                }
                c.until = t + 10;
            }
        }
    }

    /// Drop members who wandered off, fell asleep or took up something that leaves no breath.
    fn prune(&mut self, d: &Defs, id: u32) {
        let Some(c) = self.convs.get(id) else { return };
        let mid = v2(c.x, c.z);
        let gone: Vec<u32> = c
            .members
            .iter()
            .filter(|m| {
                let p = self.p(m.id);
                p.dead
                    || p.out
                    || p.asleep
                    || p.lot != c.lot
                    || p.l != c.level
                    || p.pos().dist(mid) > 4.5
                    || p.action.as_ref().is_some_and(|a| {
                        !self.is_talk(d, a.order.act) && !d.act(a.order.act).chatty
                    })
            })
            .map(|m| m.id)
            .collect();
        for g in gone {
            self.leave_conv(d, g);
        }
    }

    /// Does somebody want to go? True when the conversation shrank or ended.
    fn farewells(&mut self, d: &Defs, id: u32) -> bool {
        let t = self.tick;
        let Some(c) = self.convs.get(id) else { return true };
        let label = tone_label(&c.tone);
        let list: Vec<Member> = c.members.clone();
        let (ends, turns) = (c.ends, c.turns);
        for m in list {
            if !m.asked.is_empty() {
                continue;
            }
            let p = self.p(m.id);
            let mut go = 0.0f32;
            if t > ends {
                go += 0.3;
            }
            if turns >= 3 {
                if p.needs[5] > 92.0 {
                    go += 0.10;
                }
                go += match label {
                    "tense" => 0.12,
                    "awkward" => 0.14,
                    "dull" => 0.12,
                    "funny" | "flirty" => -0.05,
                    _ => 0.0,
                };
            }
            if p.queue.iter().any(|o| o.source != Source::Auto) {
                go += if turns >= 1 { 0.7 } else { 0.0 };
            }
            if p.needs[2] < 22.0 || p.needs[0] < 15.0 || p.needs[1] < 12.0 {
                go += 0.45;
            }
            let by_player = p.mode() == Source::Player;
            if by_player && t < ends && go < 0.4 {
                go = 0.0;
            }
            if self.rng.chance(go) {
                self.emote(d, m.id, if label == "tense" { "shake_head" } else { "wave" });
                self.leave_conv(d, m.id);
                return true;
            }
        }
        false
    }

    /// Pick speaker, listener and line.
    fn next_line(&mut self, d: &Defs, id: u32) {
        let t = self.tick;
        if self.farewells(d, id) && self.convs.get(id).is_none() {
            return;
        }
        let Some(c) = self.convs.get(id) else { return };
        // Requests from the player go first.
        let asked = c.members.iter().find_map(|m| m.asked.first().map(|a| (m.id, a.0, a.1)));
        let (me, to, social, ordered) = if let Some((me, s, to)) = asked {
            if !c.members.iter().any(|m| m.id == to) {
                self.pop_asked(id, me);
                self.ask_again(d, me, to, s);
                self.convs.get_mut(id).unwrap().until = t + 2;
                return;
            }
            (me, to, s, true)
        } else {
            let mut w = vec![];
            for m in &c.members {
                let p = self.p(m.id);
                let mut x = if m.id == c.speaker { 0.35 } else { 1.0 };
                x *= p.traits.iter().map(|t| d.traits[t.i()].says.get("any").copied().unwrap_or(1.0)).product::<f32>();
                if self.autonomy_of(m.id) == 0 {
                    x = 0.0;
                }
                w.push(x);
            }
            let Some(i) = self.rng.weighted(&w) else {
                self.convs.get_mut(id).unwrap().until = t + 40;
                return;
            };
            let c = self.convs.get(id).unwrap();
            let me = c.members[i].id;
            let others: Vec<u32> = c.members.iter().map(|m| m.id).filter(|m| *m != me).collect();
            let to = *self.rng.pick(&others).unwrap();
            let Some(s) = self.choose_social(d, id, me, to) else {
                self.convs.get_mut(id).unwrap().until = t + 30;
                return;
            };
            (me, to, s, false)
        };
        let s = &d.socials[social.i()];
        if ordered {
            if let Some(why) = self.unmet(d, me, Target::Person(to), &s.when) {
                self.pop_asked(id, me);
                let text = format!("{} cannot {}: {}", self.p(me).first, s.name.to_lowercase(), why);
                self.notice("refused", me, text);
                self.convs.get_mut(id).unwrap().until = t + 5;
                return;
            }
        }
        if !s.pair.is_empty() && !self.on_their_feet(d, id, me, to) {
            // Give them a moment to get up; ask again, but not for ever.
            let c = self.convs.get_mut(id).unwrap();
            c.until = t + 18;
            let m = c.members.iter_mut().find(|m| m.id == me).unwrap();
            m.patience -= 0.12;
            if m.patience <= 0.0 {
                m.patience = 1.0;
                self.pop_asked(id, me);
            }
            return;
        }
        if ordered {
            self.pop_asked(id, me);
        }
        let landed = self.lands(d, id, me, to, social);
        self.count.socials += 1;
        let (at_me, at_to) = (self.p(me).pos(), self.p(to).pos());
        self.turn_to(d, me, at_to);
        let members: Vec<u32> = self.convs.get(id).unwrap().members.iter().map(|m| m.id).collect();
        for m in &members {
            if *m != me {
                self.turn_to(d, *m, at_me);
            }
        }
        self.speak(d, me, to, social, true);
        let c = self.convs.get_mut(id).unwrap();
        c.speaker = me;
        c.to = to;
        c.social = social;
        c.landed = landed;
        c.ordered = ordered;
        c.turns += 1;
        if !s.pair.is_empty() && landed && self.begin_pair(d, id, me, to, &s.pair) {
            let c = self.convs.get_mut(id).unwrap();
            c.phase = 3;
            c.until = t + 150;
            return;
        }
        let dur = d.anim_ticks(s.anim);
        self.pm(me).up = Some(Playing { id: s.anim, t0: t, dur, looped: false, obj: 0, slot: 0 });
        for m in &members {
            if *m != me {
                let tense = s.tone == "mean" && *m == to;
                let id = if tense { d.k.listen_hurt } else { d.k.listen };
                self.pm(*m).up = Some(Playing { id, t0: t, dur: d.anim_ticks(id), looped: true, obj: 0, slot: 0 });
            }
        }
        let c = self.convs.get_mut(id).unwrap();
        c.phase = 1;
        c.until = t + dur + 2;
    }

    /// The other one got away before it was said: go after them.
    fn ask_again(&mut self, d: &Defs, me: u32, to: u32, social: SocialKey) {
        let Some(act) = d.act_named("chat") else { return };
        if self.people.get(to).is_none_or(|q| q.dead) || self.p(me).dead {
            return;
        }
        let id = self.new_id();
        let expires = self.tick + 900;
        self.pm(me).queue.push(Order { id, act, target: Target::Person(to), source: Source::Player, social, expires, ..Default::default() });
    }

    fn pop_asked(&mut self, conv: u32, who: u32) {
        if let Some(m) = self.convs.get_mut(conv).and_then(|c| c.members.iter_mut().find(|m| m.id == who)) {
            if !m.asked.is_empty() {
                m.asked.remove(0);
            }
        }
    }

    /// Both standing free, ready for a hug? If not, start getting them up.
    fn on_their_feet(&mut self, d: &Defs, conv: u32, a: u32, b: u32) -> bool {
        let mut ok = true;
        for q in [a, b] {
            let p = self.p(q);
            let talking = p.action.as_ref().is_some_and(|x| self.is_talk(d, x.order.act));
            if talking && p.posture == Posture::Stand && p.shift.is_none() && p.walk.is_none() {
                continue;
            }
            ok = false;
            if p.shift.is_some() || p.walk.is_some() {
                continue;
            }
            if !talking {
                // Put the plate down first.
                if p.mode() == Source::Player && p.action.is_some() {
                    continue;
                }
                self.pm(q).conv = 0;
                self.interrupt(d, q);
                self.pm(q).conv = conv;
                if let Some(k) = d.act_named("listen") {
                    let id = self.new_id();
                    let _ = self.begin(d, q, Order { id, act: k, ..Default::default() });
                }
            }
            if let Some(end) = self.rise(d, q) {
                self.pm(q).next = end;
            }
        }
        ok
    }

    /// The chance that a line lands.
    pub fn chance_of(&self, d: &Defs, conv: u32, me: u32, to: u32, s: SocialKey) -> f32 {
        let def = &d.socials[s.i()];
        let (p, q) = (self.p(me), self.p(to));
        let mut c = def.chance;
        let rel = self.rel(me, to);
        let (f, r) = rel.map(|r| (r.friend, r.romance)).unwrap_or((0.0, 0.0));
        let mean = def.tone == "mean";
        if !mean {
            c += f * 0.0035;
        }
        if def.tone == "romantic" {
            c += r * 0.005 + self.attraction(d, to, me) * 0.25;
            if q.partner != 0 && q.partner != me {
                c -= if q.has(d.trait_("loyal")) { 0.8 } else { 0.35 };
            }
        }
        c += d.moods[q.mood.i()].tones.get(&def.tone).copied().unwrap_or(0.0) * (0.6 + 0.2 * q.ms as f32);
        for t in &q.traits {
            c += d.traits[t.i()].hears.get(&def.tone).copied().unwrap_or(0.0);
        }
        if !def.skill.is_none() {
            c += 0.025 * p.skill(def.skill) as f32;
        }
        c += 0.01 * p.skill(d.skill("charm")) as f32;
        for x in self.perks(d, me) {
            c += x.charm.get(&def.tone).or(x.charm.get("all")).copied().unwrap_or(0.0);
        }
        for x in self.lot_traits(d, p.lot) {
            c += x.charm.get(&def.tone).or(x.charm.get("all")).copied().unwrap_or(0.0);
        }
        if let Some(cv) = self.convs.get(conv) {
            let tone = tone_label(&cv.tone);
            c += match (tone, def.tone.as_str()) {
                ("tense", "friendly") => -0.12,
                ("tense", "funny") => -0.18,
                ("tense", "romantic") => -0.3,
                ("awkward", "romantic") => -0.2,
                ("awkward", _) => -0.06,
                ("funny", "funny") => 0.10,
                ("warm", "friendly") | ("warm", "deep") | ("warm", "family") => 0.08,
                ("flirty", "romantic") => 0.15,
                ("deep", "deep") => 0.12,
                ("dull", _) => -0.05,
                _ => 0.0,
            };
        }
        if let Some(r) = rel {
            for fe in r.feelings.iter().filter(|x| x.of == to) {
                c += d.feelings[fe.def.i()].accept;
            }
            if let Some(x) = r.recent.iter().find(|x| x.0 == s) {
                c -= 0.16 * worn(x, self.tick);
            }
        }
        c.clamp(0.03, 0.97)
    }

    fn lands(&mut self, d: &Defs, conv: u32, me: u32, to: u32, s: SocialKey) -> bool {
        let c = self.chance_of(d, conv, me, to, s);
        self.rng.chance(c)
    }

    /// Apply what was said.
    fn land(&mut self, d: &Defs, id: u32) {
        let c = self.convs.get(id).unwrap();
        let (me, to, s, landed) = (c.speaker, c.to, c.social, c.landed);
        let t = self.tick;
        let c = self.convs.get_mut(id).unwrap();
        c.phase = 2;
        c.until = t + 16;
        if s.is_none() || !c.members.iter().any(|m| m.id == me) || !c.members.iter().any(|m| m.id == to) {
            return;
        }
        self.apply_social(d, id, me, to, s, landed);
    }

    /// Consequences of a social action, spoken or acted out.
    pub fn apply_social(&mut self, d: &Defs, conv: u32, me: u32, to: u32, s: SocialKey, landed: bool) {
        let def = &d.socials[s.i()];
        let ordered = self.convs.get(conv).is_some_and(|c| c.ordered);
        if self.defer(d, &def.event, me, to, ordered) {
            // The answer is the player's; until then, a deep breath.
            let t = self.tick;
            let l = d.texts.get("let_me_think").cloned().unwrap_or_default();
            if let Some(l) = self.rng.pick(&l).cloned() {
                let text = self.fill(d, to, me, &l);
                self.event(json!({"t": t, "k": "say", "who": to, "to": me, "icon": "think", "text": text, "tone": def.tone, "reply": true, "social": def.id}));
            }
            let r = self.rel_mut(me, to);
            r.recent.retain(|x| x.0 != s);
            r.recent.push((s, t, 1));
            r.last = t;
            return;
        }
        self.take_effect(d, conv, me, to, s, landed);
    }

    /// What was said has happened.
    pub fn take_effect(&mut self, d: &Defs, conv: u32, me: u32, to: u32, s: SocialKey, landed: bool) {
        let t = self.tick;
        let def = &d.socials[s.i()];
        let o = if landed { &def.good } else { &def.bad };
        // Doing the same thing again and again wears thin.
        let rel = self.rel_mut(me, to);
        rel.recent.retain(|x| t - x.1 < 14_400);
        let again = match rel.recent.iter_mut().find(|x| x.0 == s) {
            Some(x) => {
                x.2 = (worn(x, t) + 0.5) as u8 + 1;
                x.1 = t;
                x.2
            }
            None => {
                rel.recent.push((s, t, 1));
                1
            }
        };
        rel.last = t;
        let fade = 1.0 / (0.7 + 0.3 * again as f32);
        self.befriend(d, me, to, o.friend * if o.friend > 0.0 { fade } else { 1.0 }, o.romance * if o.romance > 0.0 { fade } else { 1.0 });
        for q in [me, to] {
            self.add_need(q, Need::Company, o.company.max(if landed { 3.0 } else { 1.0 }));
            self.add_need(q, Need::Fun, o.fun);
        }
        self.buff(d, me, o.me, to, "");
        self.buff(d, to, o.you, me, "");
        self.feel(d, me, to, o.feel_me, &def.name);
        self.feel(d, to, me, o.feel_you, &def.name);
        if !def.skill.is_none() {
            self.practise(d, me, def.skill, if landed { 5.0 } else { 3.0 });
        }
        self.practise(d, me, d.skill("charm"), if landed { 1.6 } else { 1.0 });
        if !o.react.is_none() {
            let react = d.names.anims.names[o.react.i()].clone();
            self.emote(d, to, &react);
        }
        // What was answered.
        let reply = if o.lines.is_empty() {
            let key = if landed { format!("yes_{}", def.tone) } else { format!("no_{}", def.tone) };
            d.texts.get(&key).cloned().unwrap_or_default()
        } else {
            o.lines.clone()
        };
        if let Some(l) = self.rng.pick(&reply).cloned() {
            let text = self.fill(d, to, me, &l);
            self.event(json!({"t": t, "k": "say", "who": to, "to": me, "icon": if landed { "yes" } else { "no" }, "text": text, "tone": def.tone, "reply": true, "landed": landed, "social": def.id}));
        }
        // The mood of the whole talk.
        if let Some(c) = self.convs.get_mut(conv) {
            for x in &mut c.tone {
                *x *= 0.8;
            }
            let (i, v) = match (def.tone.as_str(), landed) {
                ("friendly", true) | ("family", true) | ("kid", true) => (0, 1.0),
                ("funny", true) => (1, 1.2),
                ("deep", true) => (2, 1.2),
                ("mean", _) => (3, 1.7),
                ("romantic", true) => (5, 1.4),
                ("romantic", false) => (4, 1.6),
                ("friendly", false) | ("kid", false) => (6, 0.9),
                _ => (4, 0.9),
            };
            c.tone[i] += v;
        }
        // Bystanders in the circle.
        let rest: Vec<u32> = self
            .convs
            .get(conv)
            .map(|c| c.members.iter().map(|m| m.id).filter(|m| *m != me && *m != to).collect())
            .unwrap_or_default();
        for q in rest {
            self.add_need(q, Need::Company, 2.0);
            if def.tone != "romantic" {
                self.befriend(d, me, q, o.friend * 0.3, 0.0);
            }
        }
        if def.tone == "romantic" {
            self.jealous_eyes(d, me, to, def.pair == "kiss");
        }
        if self.p(me).party != 0 && landed {
            if def.tone != "mean" {
                self.party_hit(d, me, "talk", 1.0);
            }
            self.party_hit(d, me, &format!("tone:{}", def.tone), 1.0);
            match def.event.as_str() {
                "kiss" => self.party_hit(d, me, "kiss", 1.0),
                "gift" => self.party_hit(d, me, "gift", 1.0),
                "marry" => self.party_hit(d, me, "vows", 1.0),
                _ => {}
            }
        }
        self.want_said(d, me, s, &def.tone, landed, to);
        if !def.event.is_empty() {
            self.social_event(d, &def.event, me, to, landed);
        }
    }

    /// Speech bubble: an event with an icon and a line.
    pub fn speak(&mut self, d: &Defs, me: u32, to: u32, s: SocialKey, _open: bool) {
        if !self.listen {
            // Keep the dice in step whether or not anybody is watching.
            self.rng.u32();
            self.pm(me).line.clear();
            return;
        }
        let def = &d.socials[s.i()];
        // One throw, as above: which line, and whether it is what they really wanted to say.
        let r = self.rng.u32();
        let i = r as usize % def.lines.len();
        let heart: Vec<&String> = self.rel(me, to).into_iter().flat_map(|r| r.feelings.iter()).filter(|f| f.of == me).filter_map(|f| d.feelings[f.def.i()].lines.get(&def.tone)).flatten().collect();
        let line = if !heart.is_empty() && (r >> 20) % 10 < 3 { heart[(r >> 8) as usize % heart.len()].clone() } else { def.lines[i].clone() };
        let own = std::mem::take(&mut self.pm(me).line);
        let text = if own.is_empty() { self.fill(d, me, to, &line) } else { own };
        self.event(json!({"t": self.tick, "k": "say", "who": me, "to": to, "icon": def.icon, "text": text, "tone": def.tone, "social": def.id}));
    }

    /// What this person feels like saying to that one.
    fn choose_social(&mut self, d: &Defs, conv: u32, me: u32, to: u32) -> Option<SocialKey> {
        let t = self.tick;
        let p = self.p(me);
        let q = self.p(to);
        let rel = self.rel(me, to);
        let (f, r) = rel.map(|r| (r.friend, r.romance)).unwrap_or((0.0, 0.0));
        let pull = if self.could_love(me, to) { self.attraction(d, me, to) } else { -1.0 };
        let partner = rel.is_some_and(|r| matches!(r.bond, Bond::Dating | Bond::Engaged | Bond::Married));
        let c = self.convs.get(conv)?;
        let label = tone_label(&c.tone);
        let on_foot = |x: u32| c.members.iter().any(|m| m.id == x && m.standing);
        let pair_ok = on_foot(me) && on_foot(to);
        let grudge = rel.is_some_and(|r| {
            r.feelings.iter().any(|x| x.of == me && d.feelings[x.def.i()].accept < -0.05)
        });
        let feel = d.moods[p.mood.i()].id.as_str();
        let dreams: Vec<(&str, SocialKey)> = self.open_goals(d, me).filter_map(|g| if let Goal::Say { tone, social, .. } = g { Some((tone.as_str(), *social)) } else { None }).collect();
        let heart: Vec<FeelKey> = rel.map(|r| r.feelings.iter().filter(|f| f.of == me).map(|f| f.def).collect()).unwrap_or_default();
        let mut w = vec![0.0f32; d.socials.len()];
        for (i, s) in d.socials.iter().enumerate() {
            if s.weight <= 0.0 || !s.ages.contains(&p.stage) || !s.to.contains(&q.stage) {
                continue;
            }
            if !s.pair.is_empty() && !pair_ok {
                continue;
            }
            // Their lives stand still when the player has switched that off.
            if matches!(s.event.as_str(), "move_in" | "marry" | "propose" | "try_baby" | "break_up" | "go_steady") && !(self.lives_on(p.home) && self.lives_on(q.home)) {
                continue;
            }
            let mut x = s.weight;
            for tr in &p.traits {
                x *= d.traits[tr.i()].says.get(&s.tone).copied().unwrap_or(1.0);
                x *= s.traits.get(tr).copied().unwrap_or(1.0);
            }
            x *= s.moods.get(&p.mood).copied().unwrap_or(1.0);
            x *= heart.iter().map(|k| d.feelings[k.i()].tones.get(&s.tone).copied().unwrap_or(1.0)).product::<f32>();
            x *= self.fear_of_words(d, me, &s.tone);
            if dreams.iter().any(|(tone, social)| social.is_none() && *tone == s.tone || social.i() == i) {
                x *= 1.5;
            }
            if p.party != 0 {
                x *= self.party_tone(d, p.party, &s.tone);
                if s.event == "gift" {
                    x *= 8.0;
                }
            }
            x *= match s.tone.as_str() {
                "mean" => {
                    let mut m = 0.03 + (-f).max(0.0) * 0.012;
                    if feel == "angry" {
                        m += 0.35 * p.ms as f32;
                    }
                    if grudge {
                        m += 0.35;
                    }
                    if label == "tense" {
                        m *= 2.0;
                    }
                    m
                }
                "romantic" => {
                    if partner {
                        0.9 + r * 0.006
                    } else if p.partner != 0 {
                        // Straying is rare, and depends on who they are.
                        if p.has(d.trait_("loyal")) {
                            0.0
                        } else {
                            // More so when there is not much left at home.
                            let left = self.romance(me, p.partner);
                            0.06 * pull.max(0.0) * if left < 35.0 { 2.5 } else { 1.0 }
                        }
                    } else {
                        // Free hearts look about.
                        let free = if q.partner == 0 { 1.0 } else { 0.1 };
                        (pull * 6.0 + r * 0.09).clamp(0.0, 7.0) * free
                    }
                }
                "deep" => 0.25 + (f * 0.01).clamp(0.0, 0.9),
                "family" => 1.0,
                _ => 1.0,
            };
            if x <= 0.0 {
                continue;
            }
            if label == "tense" && s.tone == "funny" {
                x *= 0.5;
            }
            if s.cooldown > 0.0 {
                if let Some(u) = rel.and_then(|r| r.recent.iter().find(|u| u.0 == SocialKey(i as u16))) {
                    if ((t - u.1) as f32) < s.cooldown * 600.0 {
                        continue;
                    }
                }
            }
            if let Some(u) = rel.and_then(|r| r.recent.iter().find(|u| u.0 == SocialKey(i as u16))) {
                x /= 1.0 + 1.5 * worn(u, t);
            }
            if !self.all_met(d, me, Target::Person(to), &s.when) || !self.all_met(d, me, Target::Person(to), &s.own_when) {
                continue;
            }
            w[i] = x;
        }
        let i = self.rng.weighted(&w)?;
        if self.guarded(me) && crate::decide::LIFE.contains(&d.socials[i].event.as_str()) {
            // Not without the player.
            self.wish_to(&d.socials[i].event, me, to);
            for (k, s) in d.socials.iter().enumerate() {
                if crate::decide::LIFE.contains(&s.event.as_str()) {
                    w[k] = 0.0;
                }
            }
            return self.rng.weighted(&w).map(|i| SocialKey(i as u16));
        }
        Some(SocialKey(i as u16))
    }

    /// People who are near each other and only half busy strike up a talk without getting up.
    pub fn small_talk(&mut self, d: &Defs, pid: u32) {
        let p = self.p(pid);
        if p.conv != 0 || p.asleep || p.out || p.lot == 0 || p.stage.small() || p.pair != 0 {
            return;
        }
        let Some(a) = &p.action else { return };
        if !d.act(a.order.act).chatty || !a.looping || self.autonomy_of(pid) < 1 {
            return;
        }
        let (lot, l, at) = (p.lot, p.l, p.pos());
        let shy: f32 = p.traits.iter().map(|t| d.traits[t.i()].says.get("any").copied().unwrap_or(1.0)).product();
        let want = (0.16 + (100.0 - p.needs[5]) * 0.006) * shy;
        if !self.rng.chance(want) {
            return;
        }
        let room = self.room_of(lot, l, at);
        let near: Vec<(u32, u32)> = self
            .spots
            .iter()
            .filter(|s| s.here && s.id != pid && s.lot == lot && s.l == l && !s.moving && s.p.dist(at) < 3.6)
            .filter(|s| self.room_of(lot, l, s.p) == room)
            .map(|s| (s.id, self.p(s.id).conv))
            .collect();
        for (q, conv) in near {
            if conv != 0 {
                if self.convs.get(conv).is_some_and(|c| c.members.len() < MAX_TALKERS) {
                    self.join(d, conv, pid);
                    return;
                }
                continue;
            }
            let o = self.p(q);
            let half_busy = o.action.as_ref().is_some_and(|a| d.act(a.order.act).chatty && a.looping);
            if half_busy && self.can_talk(d, q) && self.friend(pid, q) > -35.0 {
                self.open_conv(d, pid, q);
                return;
            }
        }
    }
}

pub enum Flow2 {
    Wait(u32),
    Over,
    No(&'static str),
}

/// How worn a line still is between two people: one use is forgotten in an hour and a half.
fn worn(x: &(SocialKey, u32, u8), t: u32) -> f32 {
    (x.2 as f32 - (t - x.1.min(t)) as f32 / 900.0).max(0.0)
}

/// The word for how a conversation feels.
pub fn tone_label(t: &[f32; 7]) -> &'static str {
    let mut best = 0;
    for i in 1..7 {
        if t[i] > t[best] {
            best = i;
        }
    }
    if t[best] < 0.9 {
        "easy"
    } else {
        TONES[best]
    }
}
