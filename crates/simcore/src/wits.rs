//! What people do when nobody tells them to: score every offer, pick among the best.
use crate::clock::*;
use crate::defs::*;
use crate::exec::Flow;
use crate::keys::*;
use crate::person::*;
use crate::place::ItemLoc;
use crate::state::*;

/// A thing one could do, with its appeal.
#[derive(Clone, Copy, Debug)]
pub struct Offer {
    pub act: ActKey,
    pub target: Target,
    pub score: f32,
}

struct Mind<'a> {
    p: &'a Person,
    hour: f32,
    /// How loud each need is.
    cry: [f32; 6],
    level: u8,
    at_home: bool,
    /// Multiplier for going to bed now.
    sleepy: f32,
    /// Dirty dishes and rubbish lying about here.
    mess: usize,
    /// Plates of good food standing about or in the fridge.
    ready: usize,
}

/// 0 for a full meter, about 1 at half, rising steeply when nearly empty.
pub fn urgency(v: f32) -> f32 {
    let x = (100.0 - v) / 100.0;
    let low = ((30.0 - v) / 30.0).max(0.0);
    x * x * 1.5 + low * low * 2.4
}

impl World {
    pub fn autonomy_of(&self, pid: u32) -> u8 {
        let p = self.p(pid);
        if self.settings.active != 0 && !self.played(p.home) {
            // Orders come to one household at a time; everybody else has to live by themselves.
            return 2;
        }
        if p.autonomy != 255 {
            return p.autonomy;
        }
        match self.homes.get(p.home) {
            Some(h) if h.autonomy != 255 => h.autonomy,
            _ => self.settings.autonomy,
        }
    }

    /// Nothing to do: think of something.
    pub fn idle(&mut self, d: &Defs, pid: u32) {
        let t = self.tick;
        let p = self.p(pid);
        if p.dead || p.out {
            self.pm(pid).next = t + 100;
            return;
        }
        if p.stage == Stage::Baby {
            self.pm(pid).next = t + 60;
            return;
        }
        if p.conv != 0 || p.pair != 0 {
            self.pm(pid).next = t + 15;
            return;
        }
        if p.job.as_ref().is_some_and(|j| j.until != 0) && self.on_shift(d, pid) {
            if let Some(o) = self.work_spot(d, pid) {
                self.pm(pid).queue.push(o);
                self.pm(pid).next = t + 1;
            } else {
                self.pm(pid).next = t + 100;
            }
            return;
        }
        let level = self.autonomy_of(pid);
        let minded = self.p(pid).minded;
        if level > 0 && !minded {
            if let Some(o) = self.think(d, pid) {
                let id = self.new_id();
                let p = self.pm(pid);
                p.queue.push(Order { id, act: o.act, target: o.target, source: Source::Auto, ..Default::default() });
                p.next = t + 1;
                return;
            }
        }
        // Even with nothing to do, nobody loiters in a doorway or inside somebody else.
        let p = self.p(pid);
        if p.posture == Posture::Stand && p.walk.is_none() && p.lot != 0 && !self.standable(p.lot, p.l, p.pos(), pid) {
            if self.area_of(pid) == 0 {
                self.rescue(d, pid);
                return;
            }
            if let Some(dest) = self.free_spot_near(pid, 0.5, 2.5, None) {
                if self.walk_to(d, pid, dest) {
                    self.release_slot(pid);
                    self.pm(pid).next = u32::MAX;
                    return;
                }
            }
        }
        let wait = 20 + self.rng.below(30) as u32;
        self.pm(pid).next = t + wait;
    }

    fn mind<'a>(&'a self, d: &Defs, pid: u32) -> Mind<'a> {
        let p = self.p(pid);
        let mut cry = [0.0; 6];
        for n in 0..6 {
            cry[n] = urgency(p.needs[n]) * d.needs[n].weight;
        }
        let hour = self.hour();
        Mind {
            p,
            hour,
            cry,
            level: self.autonomy_of(pid),
            at_home: p.lot != 0 && self.home_lot(pid) == p.lot,
            sleepy: self.sleepiness(d, pid, hour),
            ready: self.items.iter().filter(|i| i.lot == p.lot && i.claim == 0 && !matches!(i.loc, ItemLoc::Hand(_)) && d.item(i.def).tags.contains(&d.k.tag_food)).count(),
            mess: self.items.iter().filter(|i| i.lot == p.lot && d.item(i.def).mess > 0.0 && !matches!(i.loc, ItemLoc::Hand(_))).count(),
        }
    }

    /// Hour at which this person likes to be in bed.
    pub fn bedtime(&self, d: &Defs, pid: u32) -> f32 {
        let p = self.p(pid);
        let mut bed = 22.6
            + match p.stage {
                Stage::Toddler => -3.0,
                Stage::Child => -1.8,
                Stage::Teen => 0.2,
                Stage::Elder => -0.7,
                _ => 0.0,
            };
        for t in &p.traits {
            bed += d.traits[t.i()].bedtime;
        }
        if let Some(j) = &p.job {
            let (hours, _) = self.hours_of(d, j);
            let start = hours[0];
            let needed = start - 9.6 + 24.0;
            if start >= 12.0 {
                // Evening and night shifts turn the day around.
                let end = if hours[1] < start { hours[1] + 24.0 } else { hours[1] };
                bed = bed.max(end + 1.2);
            } else if needed < bed {
                bed = needed;
            }
        }
        bed % 24.0
    }

    /// Rested or not, one turns over once more until about seven and a half hours after bedtime.
    pub fn still_night(&self, d: &Defs, pid: u32) -> bool {
        let night = match self.p(pid).stage {
            Stage::Baby | Stage::Toddler => 9.6,
            Stage::Child => 8.8,
            Stage::Teen => 7.9,
            _ => 7.4,
        };
        (self.hour() - self.bedtime(d, pid) + 24.0) % 24.0 < night + (pid % 7) as f32 * 0.12
    }

    fn sleepiness(&self, d: &Defs, pid: u32, hour: f32) -> f32 {
        let since = (hour - self.bedtime(d, pid) + 24.0) % 24.0;
        if self.time_to_rise(d, pid) {
            // Up now.
            0.01
        } else if since < 7.5 {
            2.8
        } else if since > 23.2 {
            1.0
        } else if since < 9.0 {
            0.8
        } else if since > 22.0 {
            0.25
        } else {
            // By day a nap does it.
            0.05
        }
    }

    /// Everything on offer with its score, best first, at most `keep`.
    pub fn offers(&self, d: &Defs, pid: u32, keep: usize) -> Vec<Offer> {
        let m = self.mind(d, pid);
        let mut out: Vec<Offer> = vec![];
        let mut add = |act: ActKey, target: Target, score: f32| {
            if score > 0.02 {
                out.push(Offer { act, target, score });
            }
        };
        let lot = m.p.lot;
        if let Some(c) = self.cache(lot) {
            for (a, o) in &c.offers {
                let it = d.act(*a);
                if it.auto.is_none() || it.hidden {
                    continue;
                }
                let ob = self.objects.get(*o).unwrap();
                let dist = ob.pos().dist(m.p.pos()) + if ob.level != m.p.l { 6.0 } else { 0.0 };
                add(*a, Target::Object(*o), self.appeal(d, &m, *a, Target::Object(*o), dist));
            }
            for a in &d.on_broken {
                if d.act(*a).auto.is_none() {
                    continue;
                }
                for (o, _) in &c.objects {
                    let ob = self.objects.get(*o).unwrap();
                    if ob.broken {
                        let dist = ob.pos().dist(m.p.pos());
                        add(*a, Target::Object(*o), self.appeal(d, &m, *a, Target::Object(*o), dist));
                    }
                }
            }
        }
        for i in self.items.iter().filter(|i| i.lot == lot && (i.claim == 0 || i.claim == pid) && !matches!(i.loc, ItemLoc::In(_) | ItemLoc::Hand(_))) {
            for tag in &d.item(i.def).tags {
                for a in &d.by_tag[tag.i()] {
                    let it = d.act(*a);
                    if !matches!(it.on, On::Item(_)) || it.auto.is_none() || it.hidden {
                        continue;
                    }
                    let t = Target::Item(i.id);
                    add(*a, t, self.appeal(d, &m, *a, t, 4.0));
                }
            }
        }
        for a in &d.on_me {
            if d.act(*a).auto.is_some() && !d.act(*a).hidden {
                add(*a, Target::None, self.appeal(d, &m, *a, Target::None, 0.0));
            }
        }
        for s in &self.spots {
            if !(s.lot == lot && s.id != pid && lot != 0) {
                continue;
            }
            for a in &d.on_person {
                if d.act(*a).auto.is_none() || d.act(*a).hidden {
                    continue;
                }
                let t = Target::Person(s.id);
                let dist = s.p.dist(m.p.pos()) + if s.l != m.p.l { 6.0 } else { 0.0 };
                add(*a, t, self.appeal(d, &m, *a, t, dist));
            }
        }
        out.sort_by(|a, b| b.score.total_cmp(&a.score).then(a.act.cmp(&b.act)).then(a.target.id().cmp(&b.target.id())));
        out.truncate(keep);
        out
    }

    fn appeal(&self, d: &Defs, m: &Mind, act: ActKey, target: Target, dist: f32) -> f32 {
        let it = d.act(act);
        let au = it.auto.as_ref().unwrap();
        let p = m.p;
        if !it.ages.contains(&p.stage) {
            return 0.0;
        }
        for (n, v) in &au.only_below {
            if p.needs[n.i()] >= *v {
                return 0.0;
            }
        }
        // What the needs say.
        let mut s = 0.0;
        for (n, gain) in &au.offers {
            let room = 108.0 - p.needs[n.i()];
            s += m.cry[n.i()] * gain.min(room) / 60.0 * if *n == Need::Food { 1.0 + p.starving.min(6.0) * 0.5 } else { 1.0 };
        }
        if let Target::Person(q) = target {
            let q = self.p(q);
            if it.id == "put_to_bed" && !self.sleepy_time(q.id) {
                return 0.0;
            }
            for (n, gain) in &au.for_them {
                let mine = q.parents.contains(&p.id);
                let k = if mine { 2.4 } else if q.home == p.home { 1.4 } else { 0.0 };
                s += urgency(q.needs[n.i()]) * gain / 60.0 * k;
            }
        }
        if it.id == "find_job" && self.guarded(p.id) && self.asked_lately("job", p.id, 0) {
            return 0.0;
        }
        let like = p.like[it.activity.i()];
        let mut x = s * (0.55 + 0.45 * like.min(2.5));
        if m.level >= 2 {
            x += au.base * like;
            if Some(act) == d.k.go_out {
                x = self.outing_pull(d, p.id) * like;
            }
        }
        if it.activity == d.activity("visit") && (p.party != 0 || self.expected(self.home_lot(p.id)) || self.party_at(self.home_lot(p.id)).is_some()) {
            // Somebody is on their way here.
            return 0.0;
        }
        if Some(act) == d.k.go_out && self.people.iter().any(|q| q.guest.as_ref().is_some_and(|g| g.host == p.id && g.state < 2)) {
            // One does not go out on somebody one has asked round.
            return 0.0;
        }
        if (it.activity == d.activity("visit") || Some(act) == d.k.go_out) && (p.needs[2] < 22.0 || self.party_soon(p.id, 2_700, 1_500)) {
            return 0.0;
        }
        // Nothing left to improve, or not with these hands.
        if it.choices == "upgrade" && self.upgrade_choices(d, p.id, target.id()).iter().all(|c| c.1.is_some()) {
            return 0.0;
        }
        if it.choices.strip_prefix("recipe:").is_some_and(|k| !self.can_shop(d, p.id, k)) {
            return 0.0;
        }
        if p.party == 0 && p.needs[0] > 30.0 && matches!(d.activities[it.activity.i()].id.as_str(), "eat" | "cook") && self.party_soon(p.id, 1_800, 1_500) {
            // There will be crisps, at the very least.
            return 0.0;
        }
        if p.party != 0 {
            let elsewhere = p.lot != self.home_lot(p.id) && self.parties.get(p.party).is_some_and(|q| q.lot == self.home_lot(p.id));
            if Some(act) == d.k.go_home && !elsewhere || Some(act) == d.k.go_out {
                return 0.0;
            }
            x *= self.party_boost(d, p.party, it.activity);
            if p.needs[0] > 18.0 && (it.group == "cook" || matches!(d.activities[it.activity.i()].id.as_str(), "eat" | "cook") || matches!(target, Target::Item(i) if self.items.get(i).is_some_and(|i| d.item(i.def).tags.contains(&d.k.tag_food)))) && self.dinner_waits(d, p.party) {
                // Nobody spoils a dinner that is about to happen.
                return 0.0;
            }
            if self.party_at(p.lot).is_some_and(|q| q.id == p.party) {
                // Not now, there are people here.
                x *= match d.activities[it.activity.i()].id.as_str() {
                    "sleep" | "nap" => if p.needs[1] < 10.0 { 1.0 } else { 0.03 },
                    "wash" | "groom" | "homework" | "study" | "read" | "computer" | "code" | "write" | "admin" | "idle_think" | "exercise" => 0.2,
                    "clean" => 0.4,
                    _ => 1.0,
                };
            }
        }
        if Some(act) == d.k.go_home {
            // Stay a while, then feel like leaving.
            let late = (self.tick as f32 - p.stay as f32) / 600.0;
            x = if late < 0.0 { x * 0.12 } else { (x + 0.25) * (1.0 + late) };
        }
        if x <= 0.0 {
            return 0.0;
        }
        for t in &p.traits {
            if let Some(v) = au.traits.get(t) {
                x *= v;
            }
            if let Some(v) = d.traits[t.i()].interactions.get(&act) {
                x *= v;
            }
        }
        if !au.moods.is_empty() {
            x *= au.moods.get(&p.mood).copied().unwrap_or(1.0);
        }
        x *= au.stages.get(&p.stage).copied().unwrap_or(1.0);
        if let Some(h) = au.hours.iter().find(|h| in_span(m.hour, h[0], h[1])) {
            x *= h[2];
        }
        let sleeping = it.id == "sleep";
        if sleeping {
            x *= m.sleepy;
            if p.needs[1] < 7.0 {
                x = x.max(1.2);
            } else if p.needs[0] < 14.0 && p.stage > Stage::Toddler {
                // Nobody sleeps well on an empty stomach.
                x *= 0.2;
            }
        }
        if !au.skill.is_none() {
            // People drift towards what they are good at.
            x *= 1.0 + 0.05 * p.skill(au.skill) as f32;
        }
        x *= 1.0 / (1.0 + dist / 22.0);
        if x < 0.05 {
            return 0.0;
        }
        // Variety and patience.
        let act_def = &d.activities[it.activity.i()];
        let (mut first, mut today) = (true, 0);
        for r in p.recent.iter().rev() {
            let ago = (self.tick - r.t) as f32 / 10.0;
            if r.act == act {
                if ago < au.cooldown {
                    return 0.0;
                }
                today += (ago < 900.0) as u32;
            }
            if first && r.activity == it.activity && act_def.stale > 0.0 {
                first = false;
                let k = ago / (act_def.stale * 60.0);
                if k < 1.0 {
                    x *= 0.22 + 0.78 * k;
                }
            }
        }
        if act_def.stale > 0.0 {
            // The third time in a day is never as good as the first.
            x /= 1.0 + 0.3 * today as f32;
        }
        if !m.at_home {
            x *= self.manners(d, p, it);
            if x < 0.05 {
                return 0.0;
            }
        }
        if !m.at_home && matches!(act_def.id.as_str(), "clean" | "garden" | "repair") {
            // Guests may dry a plate, but nobody scrubs a stranger's bath.
            x *= 0.12;
        }
        if it.group == "cook" {
            // Why cook when there is dinner in the fridge?
            x /= 1.0 + 0.6 * m.ready as f32;
        }
        if matches!(target, Target::Item(_)) && act_def.id == "clean" {
            // One plate can wait; eight plates are a situation.
            x *= 1.0 + 0.22 * m.mess.saturating_sub(1).min(9) as f32;
        }
        if p.avoid.iter().any(|a| a.0 == act && (a.1 == target.id()) && a.2 > self.tick) {
            return 0.0;
        }
        let urgent = matches!(target, Target::Person(q) if au.for_them.keys().any(|n| *n != Need::Rest && self.p(q).needs[n.i()] < 25.0));
        if self.just_did(act, target.id(), urgent) {
            return 0.0;
        }
        if !it.group.is_empty() && au.limit > 0 {
            let same_lot = |q: &Person| q.home == p.home && q.id != p.id && q.lot == p.lot && q.present();
            let busy = self
                .homes
                .get(p.home)
                .map(|h| {
                    h.members
                        .iter()
                        .map(|m| self.p(*m))
                        .filter(|q| same_lot(q))
                        .filter(|q| {
                            q.acting().is_some_and(|k| d.act(k).group == it.group)
                                || q.queue.iter().any(|o| d.act(o.act).group == it.group)
                        })
                        .count()
                })
                .unwrap_or(0);
            if busy >= au.limit {
                return 0.0;
            }
        }
        if let Target::Object(o) = target {
            let o = self.objects.get(o).unwrap();
            if sleeping && !o.owners.is_empty() {
                let mine = o.owners.contains(&p.id);
                let shared = p.partner != 0 && o.owners.contains(&p.partner) && o.used.len() > 1;
                x *= if mine {
                    2.0
                } else if shared {
                    1.8
                } else if o.owners.iter().all(|w| self.people.get(*w).is_none_or(|q| q.dead || q.home != p.home)) {
                    1.0
                } else {
                    0.07
                };
            } else if sleeping && p.partner != 0 && o.used.len() > 1 {
                x *= 1.5;
            }
            // Good things beat poor ones.
            let st = &d.obj(o.def).stats;
            let q = st.fun.max(st.skill).max(st.comfort).max(st.energy).max(st.cook).max(st.clean);
            x *= 0.85 + 0.03 * q;
        }
        if let Target::Person(q) = target {
            if it.activity == d.k.talk {
                x *= self.wants_company_of(d, p, q);
            }
        }
        x *= self.wished(d, p.id, act, it.activity) * self.dread(d, p.id, act);
        if let Some(j) = &p.job {
            let c = &d.careers[j.career.i()];
            if j.task < c.task.minutes && (c.task.interactions.contains(&act) || c.task.activities.contains(&it.activity)) {
                x *= 1.3 + if p.has(d.trait_("ambitious")) { 0.5 } else { 0.0 };
            }
        }
        if p.unfinished.iter().any(|u| u.0 == act && u.3 > self.tick) {
            x *= 1.6;
        }
        for w in &p.plan {
            if w.until > self.tick {
                let talk = matches!(target, Target::Person(q) if w.what == format!("talk:{q}")) && it.activity == d.k.talk;
                if w.what == it.id || w.what == act_def.id || talk {
                    x *= 1.0 + w.weight.clamp(-0.95, 3.0);
                }
            }
        }
        if !m.at_home && it.on.tags().iter().any(|t| *t == d.tag("fridge")) {
            x *= 0.3;
        }
        if x < 0.05 {
            return 0.0;
        }
        if self.allowed(d, p.id, act, target).is_err() {
            return 0.0;
        }
        x
    }

    fn wants_company_of(&self, d: &Defs, p: &Person, q: u32) -> f32 {
        let o = self.p(q);
        if !self.can_talk(d, q) {
            return 0.0;
        }
        let r = self.rel(p.id, q);
        let f = r.map(|r| r.friend).unwrap_or(5.0);
        let ro = r.map(|r| r.romance).unwrap_or(0.0);
        let mut k = 0.95 + f * 0.005 + ro.max(0.0) * 0.005;
        if p.partner == q {
            k += 0.35;
        } else if p.partner == 0 && o.partner == 0 && self.could_love(p.id, q) {
            k += 1.1 * self.attraction(d, p.id, q).max(0.0);
        }
        k += r.map(|r| r.feelings.iter().filter(|f| f.of == p.id).map(|f| d.feelings[f.def.i()].seek).sum::<f32>()).unwrap_or(0.0);
        if f < -30.0 {
            // Some people go looking for a fight.
            k = if p.has(d.trait_("hot_headed")) || p.has(d.trait_("prickly")) { 0.7 } else { 0.12 };
        }
        if o.action.as_ref().is_some_and(|a| a.order.source == Source::Player) {
            k *= 0.4;
        }
        // Leave people be just after a long talk.
        if r.is_some_and(|r| self.tick - r.last < 500 && r.last > 1) {
            k *= 0.35;
        }
        k.max(0.02)
    }

    /// Choose among the best offers, with a little whim.
    fn think(&mut self, d: &Defs, pid: u32) -> Option<Offer> {
        let mut list = self.offers(d, pid, 7);
        let top = list.first()?.score;
        list.retain(|o| o.score > top * 0.45);
        while !list.is_empty() {
            let w: Vec<f32> = list.iter().map(|o| o.score * o.score * o.score).collect();
            let i = self.rng.weighted(&w)?;
            let o = list[i];
            if self.available(d, pid, o.act, o.target).is_ok() {
                return Some(o);
            }
            let t = self.tick;
            let p = self.pm(pid);
            p.avoid.retain(|x| x.2 > t);
            p.avoid.push((o.act, o.target.id(), t + 300));
            list.remove(i);
        }
        None
    }

    /// The best thing to do about one screaming need, whatever the hour.
    pub fn best_for(&mut self, d: &Defs, pid: u32, need: Need) -> Option<Order> {
        let p = self.p(pid);
        let lot = p.lot;
        let mut l: Vec<Offer> = vec![];
        let gain = |a: ActKey| {
            let it = d.act(a);
            if it.hidden || !it.ages.contains(&p.stage) || self.manners(d, p, it) <= 0.0 {
                return 0.0;
            }
            it.auto.as_ref().and_then(|x| x.offers.get(&need)).copied().unwrap_or(0.0)
        };
        if let Some(c) = self.cache(lot) {
            for (a, o) in &c.offers {
                let g = gain(*a);
                if g > 0.0 {
                    let dist = self.objects.get(*o).unwrap().pos().dist(p.pos());
                    l.push(Offer { act: *a, target: Target::Object(*o), score: g / (1.0 + dist / 10.0) });
                }
            }
        }
        for i in self.items.iter().filter(|i| i.lot == lot && !matches!(i.loc, ItemLoc::In(_) | ItemLoc::Hand(_))) {
            for tag in &d.item(i.def).tags {
                for a in &d.by_tag[tag.i()] {
                    let g = gain(*a);
                    if g > 0.0 && matches!(d.act(*a).on, On::Item(_)) {
                        l.push(Offer { act: *a, target: Target::Item(i.id), score: g * 1.4 });
                    }
                }
            }
        }
        for a in &d.on_me {
            let g = gain(*a);
            if g > 0.0 {
                l.push(Offer { act: *a, target: Target::None, score: g * 0.4 });
            }
        }
        l.sort_by(|a, b| b.score.total_cmp(&a.score).then(a.act.cmp(&b.act)).then(a.target.id().cmp(&b.target.id())));
        // When starving, quick beats good.
        if need == Need::Food {
            l.sort_by_key(|o| d.act(o.act).group == "cook");
        }
        for o in l.into_iter().take(12) {
            if self.available(d, pid, o.act, o.target).is_ok() {
                let id = self.new_id();
                return Some(Order { id, act: o.act, target: o.target, source: Source::Auto, ..Default::default() });
            }
        }
        None
    }

    /// Ask somebody nearby to join in on the same object, and wait for them a little.
    pub fn op_invite(&mut self, d: &Defs, pid: u32, phase: u8, act: ActKey, wait: f32) -> Flow {
        let t = self.tick;
        if phase == 0 {
            let p = self.p(pid);
            let target = p.action.as_ref().unwrap().order.target;
            let (lot, at) = (p.lot, p.pos());
            let mut best: Option<(f32, u32)> = None;
            for s in &self.spots {
                if !s.here || s.lot != lot || s.id == pid || s.p.dist(at) > 14.0 {
                    continue;
                }
                let q = self.p(s.id);
                let free = match &q.action {
                    None => true,
                    Some(a) => a.order.source == Source::Auto && !d.act(a.order.act).private && !q.asleep,
                };
                if !free || q.asleep || q.needs[0] < 20.0 || q.needs[2] < 25.0 || q.needs[1] < 20.0 {
                    continue;
                }
                if self.available(d, s.id, act, target).is_err() {
                    continue;
                }
                let score = 0.6 * q.like[d.act(act).activity.i()] + self.friend(pid, s.id) * 0.01 + (100.0 - q.needs[4]) * 0.01;
                if score > 0.45 && best.is_none_or(|b| score > b.0) {
                    best = Some((score, s.id));
                }
            }
            let Some((_, q)) = best else {
                self.pm(pid).action.as_mut().unwrap().n = 0.0;
                return Flow::Next;
            };
            let id = self.new_id();
            self.pm(q).queue.insert(0, Order { id, act, target, source: Source::Auto, expires: t + 600, ..Default::default() });
            self.interrupt(d, q);
            self.say(d, pid, q, "join_me", "together");
            self.set_phase(pid, 1);
            return Flow::Wait(t + 20);
        }
        let a = self.p(pid).action.as_ref().unwrap();
        let (obj, t0) = (a.order.target, a.t0);
        let here = self
            .people
            .iter()
            .any(|q| {
                q.id != pid
                    && q.action.as_ref().is_some_and(|x| {
                        x.order.act == act
                            && x.order.target == obj
                            && (x.looping || (q.posture == Posture::Sit && q.shift.is_none()))
                    })
            });
        let coming = self.people.iter().any(|q| {
            q.id != pid
                && (q.action.as_ref().is_some_and(|x| x.order.act == act && x.order.target == obj)
                    || q.queue.iter().any(|o| o.act == act && o.target == obj))
        });
        if here || !coming || t - t0 > (wait * 10.0) as u32 {
            self.pm(pid).action.as_mut().unwrap().n = if here { 1.0 } else { 0.0 };
            return Flow::Next;
        }
        Flow::Wait(t + 20)
    }
}
