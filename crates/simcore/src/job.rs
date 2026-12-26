//! Work and school: getting there, being there, performance, promotion, dismissal, homework.
use crate::clock::*;
use crate::defs::*;
use crate::exec::Flow;
use crate::keys::*;
use crate::math::*;
use crate::person::*;
use crate::state::World;
use serde_json::json;

fn shift_minutes(h: [f32; 2]) -> u32 {
    let span = if h[1] > h[0] { h[1] - h[0] } else { h[1] + 24.0 - h[0] };
    (span * 60.0) as u32
}

impl World {
    pub fn rank<'a>(&self, d: &'a Defs, j: &Job) -> &'a RankDef {
        let c = &d.careers[j.career.i()];
        &c.ranks[j.rank.min(c.ranks.len() - 1)]
    }

    /// Working hours and days of a job.
    pub fn hours_of<'a>(&self, d: &'a Defs, j: &Job) -> ([f32; 2], &'a [usize]) {
        let c = &d.careers[j.career.i()];
        match c.shifts.get(j.shift as usize) {
            Some(s) => (s.hours, &s.days),
            None => {
                let r = self.rank(d, j);
                (r.hours, &r.days)
            }
        }
    }

    pub fn hire(&mut self, d: &Defs, pid: u32, career: CareerKey) -> Result<(), String> {
        let c = d.careers.get(career.i()).ok_or("There is no such job")?;
        let p = self.p(pid);
        let ok = match c.kind.as_str() {
            "school" => matches!(p.stage, Stage::Child | Stage::Teen),
            "teen" => p.stage >= Stage::Teen,
            _ => p.stage.grown(),
        };
        if !ok {
            return Err(format!("{} is the wrong age for that", p.first));
        }
        if p.job.as_ref().is_some_and(|j| j.career == career) {
            return Err(format!("{} already works there", p.first));
        }
        let (t, today) = (self.tick, day(self.tick));
        // The shift with the fewest colleagues.
        let shift = (0..c.shifts.len())
            .min_by_key(|i| self.people.iter().filter(|q| !q.dead && q.job.as_ref().is_some_and(|j| j.career == career && j.shift as usize == *i)).count())
            .unwrap_or(0);
        let start = c.shifts.get(shift).map(|s| s.hours[0]).unwrap_or(c.ranks[0].hours[0]);
        // Starting tomorrow if today's shift has begun.
        let last = if self.hour() + 1.5 > start { today } else { today.wrapping_sub(1) };
        self.pm(pid).job = Some(Job { last_day: last, shift: shift as u8, ..Job::new(career, t) });
        self.event(json!({"t": t, "k": "hired", "who": pid, "career": c.id, "title": c.ranks[0].title}));
        if c.kind != "school" {
            let text = format!("{} starts as {} ({}).", self.p(pid).first, crate::diary::as_job(&c.ranks[0].title), c.name);
            self.notice("job", pid, text);
            self.note(d, pid, 3, "hired", 0, &crate::diary::as_job(&c.ranks[0].title));
        }
        Ok(())
    }

    pub fn quit(&mut self, d: &Defs, pid: u32) -> Result<(), String> {
        let j = self.p(pid).job.clone().ok_or("There is no job to quit")?;
        let c = &d.careers[j.career.i()];
        if c.kind == "school" {
            return Err("School is not optional".into());
        }
        if j.until != 0 {
            return Err("Not in the middle of a shift".into());
        }
        self.pm(pid).job = None;
        self.write_diary(pid, 3, format!("I quit {}. The badge is still in my pocket.", c.name));
        let text = format!("{} has left {}.", self.p(pid).first, c.name);
        self.notice("job", pid, text);
        Ok(())
    }

    /// The lot where this career works, if the town has one.
    pub fn workplace(&self, d: &Defs, career: CareerKey) -> u32 {
        let v = &d.careers[career.i()].venue;
        self.lots.iter().find(|l| l.kind == *v).map(|l| l.id).unwrap_or(0)
    }

    /// Once a minute for everyone with a job: wake up, set off, or be marked absent.
    pub fn job_minute(&mut self, d: &Defs, pid: u32) {
        let t = self.tick;
        let p = self.p(pid);
        let j = p.job.as_ref().unwrap();
        if j.until != 0 || p.regular.is_some() {
            return;
        }
        let today = day(t);
        if j.last_day == today {
            return;
        }
        let (hours, days) = self.hours_of(d, j);
        if !days.contains(&weekday(t)) {
            return;
        }
        let start = (hours[0] * 60.0) as i32;
        let now = minute(t) as i32;
        let school = d.careers[j.career.i()].kind == "school";
        let lead = self.lead(d, pid);
        let away = p.out;
        if away {
            return;
        }
        if self.wedding_leave(d, pid) {
            let first = self.p(pid).first.clone();
            self.pm(pid).job.as_mut().unwrap().last_day = today;
            let own = self.parties.iter().any(|p| p.kind == "wedding" && p.state < 2 && (p.host == pid || self.p(pid).partner == p.host));
            self.notice("job", pid, format!("{first} has the day off, {}.", if own { "to get married" } else { "to go to a wedding" }));
            return;
        }
        // The alarm clock.
        if p.asleep && now >= start - 55 - lead && now < start && p.needs[1] > 30.0 {
            self.interrupt(d, pid);
            if self.p(pid).needs[1] < 55.0 {
                self.buff(d, pid, d.buff("groggy"), 0, "");
            }
            return;
        }
        let act = d.act_named(if school { "go_to_school" } else { "go_to_work" });
        let Some(act) = act else { return };
        if now >= start - lead && now < start + 150 {
            let p = self.p(pid);
            if p.acting() == Some(act) || p.queue.iter().any(|o| o.act == act) {
                return;
            }
            let id = self.new_id();
            self.pm(pid).queue.insert(0, Order { id, act, source: Source::Duty, ..Default::default() });
            // Drop what they chose themselves; finish what the player asked for.
            if self.p(pid).mode() == Source::Auto && self.p(pid).pair == 0 {
                self.interrupt(d, pid);
            }
        } else if now >= start + 150 {
            self.missed_shift(d, pid);
        }
    }

    /// Not at work today, whatever the reason: a day off while there are any, then trouble.
    pub fn missed_shift(&mut self, d: &Defs, pid: u32) {
        let today = day(self.tick);
        let first = self.p(pid).first.clone();
        let Some(j) = self.pm(pid).job.as_mut() else { return };
        j.last_day = today;
        let school = d.careers[j.career.i()].kind == "school";
        if j.leave > 0 && !school {
            j.leave -= 1;
            let left = j.leave;
            self.notice("job", pid, format!("{first} stayed away from work and used a day off ({}).", if left == 0 { "that was the last one".into() } else { format!("{left} left") }));
            return;
        }
        j.performance -= 14.0;
        self.count.add("missed_shifts");
        self.buff(d, pid, d.buff("skipped_work"), 0, "");
        if school {
            self.notice("job", pid, format!("{first} did not turn up at school."));
            self.judge(d, pid);
        } else {
            self.strike(d, pid, "did not turn up at work");
        }
    }

    /// One more reason for the boss to frown: warning, less pay, demotion, the door.
    fn strike(&mut self, d: &Defs, pid: u32, why: &str) {
        let first = self.p(pid).first.clone();
        let Some(j) = self.pm(pid).job.as_mut() else { return };
        let c = &d.careers[j.career.i()];
        j.strikes += 1;
        j.good = 0;
        let (n, rank) = (j.strikes, j.rank);
        match n {
            1 => {
                j.warnings = 1;
                self.notice("job", pid, format!("{first} {why} and got a warning. Next time it costs money."));
                self.buff(d, pid, d.buff("told_off"), 0, "work");
                self.write_diary(pid, 2, "Had a Conversation with the boss. The capital C was audible.".into());
            }
            2 => {
                j.warnings = 2;
                self.notice("job", pid, format!("{first} {why}: a fifth less pay until five good shifts in a row."));
                self.buff(d, pid, d.buff("told_off"), 0, "work");
                self.write_diary(pid, 3, "They have cut my pay. The boss drew a small pair of scissors in the air.".into());
            }
            3 if rank > 0 => {
                j.rank -= 1;
                j.warnings = 3;
                j.performance = j.performance.max(25.0);
                let title = c.ranks[rank - 1].title.clone();
                self.count.add("demotions");
                self.event(json!({"t": self.tick, "k": "demoted", "who": pid, "title": title}));
                self.notice("job", pid, format!("{first} {why} and is {title} again. Once more and it is the door."));
                self.write_diary(pid, 3, format!("I am {} again. I have kept the business cards for bookmarks.", crate::diary::as_job(&title)));
                self.buff(d, pid, d.buff("demoted"), 0, "");
            }
            _ => {
                self.pm(pid).job = None;
                self.count.fired += 1;
                self.event(json!({"t": self.tick, "k": "fired", "who": pid, "career": c.id}));
                self.notice("job", pid, format!("{first} {why} once too often and was let go by {}.", c.name));
                self.write_diary(pid, 4, format!("They let me go. {} will have to manage without my jokes.", c.name));
                self.buff(d, pid, d.buff("fired"), 0, "");
            }
        }
    }

    /// Minutes one leaves before work begins.
    fn lead(&self, d: &Defs, pid: u32) -> i32 {
        let p = self.p(pid);
        let shop = p.job.as_ref().map(|j| self.workplace(d, j.career)).unwrap_or(0);
        d.tune("commute_minutes", 25.0) as i32 + self.trip_minutes(p.lot, shop)
    }

    /// Too late to lie down again: the alarm has rung, or is about to.
    pub fn time_to_rise(&self, d: &Defs, pid: u32) -> bool {
        self.work_in(d, pid).is_some_and(|h| h < 1.7 || h < 4.0 && h * 60.0 <= (self.lead(d, pid) + 60) as f32)
    }

    /// Hours until their next shift begins today, if there is one still to come.
    pub fn work_in(&self, d: &Defs, pid: u32) -> Option<f32> {
        let j = self.p(pid).job.as_ref()?;
        let (hours, days) = self.hours_of(d, j);
        (j.until == 0 && j.last_day != day(self.tick) && days.contains(&weekday(self.tick)) && self.hour() < hours[0]).then(|| hours[0] - self.hour())
    }

    /// What keeps somebody at work between so and so many hours from now, in words; None = they are free.
    pub fn shift_between(&self, d: &Defs, pid: u32, from: f32, to: f32) -> Option<String> {
        let p = self.p(pid);
        let j = p.job.as_ref()?;
        let (hours, days) = self.hours_of(d, j);
        let length = shift_minutes(hours) as f32 / 60.0;
        // Yesterday counts too: some work through the night.
        (-1..3).find_map(|n: i32| {
            let that = day(self.tick) as i32 + n;
            if that < 0 || !days.contains(&weekday(that as u32 * TICKS_PER_DAY)) {
                return None;
            }
            let begins = that as f32 * 24.0 + hours[0] - self.tick as f32 / TICKS_PER_HOUR as f32;
            // Done for the day, or not expected.
            let off = j.last_day as i32 >= that && j.until == 0;
            if off || begins >= to + 0.5 || begins + length <= from {
                return None;
            }
            let at = |h: f32| hhmm(((h % 24.0) * TICKS_PER_HOUR as f32) as u32);
            Some(if begins > from { format!("{} has to be at work at {}", p.first, at(hours[0])) } else { format!("{} is at work until {}", p.first, at(hours[1])) })
        })
    }

    /// The step behind "go to work" and "go to school": commute, be away (or work at the venue), come home.
    pub fn commute(&mut self, d: &Defs, pid: u32, phase: u8) -> Flow {
        let t = self.tick;
        let Some(j) = self.p(pid).job.clone() else { return Flow::Fail("there is no job to go to".into()) };
        let venue = self.workplace(d, j.career);
        match phase {
            0 => {
                if let Some(end) = self.rise(d, pid) {
                    self.set_phase(pid, 1);
                    return Flow::Wait(end);
                }
                self.commute(d, pid, 1)
            }
            1 => {
                let dest = if venue != 0 {
                    self.random_spot(venue, Some(true)).or_else(|| self.random_spot(venue, None))
                } else {
                    let lot = if self.p(pid).lot != 0 { self.p(pid).lot } else { self.home_lot(pid) };
                    self.bus_queue(pid).or_else(|| self.lot(lot).map(|l| l.gate_world()).and_then(|g| self.stand_by(pid, lot, 0, g, 1.2)))
                };
                self.pm(pid).outfit = "work".into();
                match dest {
                    Some(x) if self.walk_to(d, pid, x) => {
                        self.release_slot(pid);
                        self.set_phase(pid, 2);
                        Flow::Walk
                    }
                    // Walled in? They still have to go.
                    _ => {
                        self.set_phase(pid, 2);
                        Flow::Wait(t + 5)
                    }
                }
            }
            2 => {
                let (hours, _) = self.hours_of(d, &j);
                let mins = shift_minutes(hours);
                let start = (hours[0] * 60.0) as u32;
                let now = minute(t);
                let late = now.saturating_sub(start).min(mins);
                let left = if now < start { mins + (start - now) } else { mins - late };
                let end = t + left * 10;
                let today = day(t);
                let p = self.pm(pid);
                let right = if p.mood == d.careers[j.career.i()].mood { p.ms.max(1) } else { 0 };
                let j = p.job.as_mut().unwrap();
                j.right = right;
                j.until = end;
                j.came = t;
                j.last_day = today;
                if late > 12 {
                    j.performance -= 3.0 + late as f32 * 0.03;
                }
                self.event(json!({"t": t, "k": "work_start", "who": pid}));
                if venue != 0 {
                    // Hand over to visible work; the shift ends through `shift_check`.
                    return Flow::Next;
                }
                self.board(pid);
                self.set_phase(pid, 3);
                Flow::Wait(end)
            }
            _ => {
                if t < j.until {
                    return Flow::Wait(j.until);
                }
                self.alight(d, pid);
                self.end_shift(d, pid);
                Flow::Next
            }
        }
    }

    /// Reappear at the gate of one's home.
    pub fn come_back(&mut self, d: &Defs, pid: u32) {
        let t = self.tick;
        if self.p(pid).stage == Stage::Baby {
            self.bring_home(d, pid);
            return;
        }
        let lot = self.home_lot(pid);
        if self.lodging(pid) {
            if let Some(j) = self.pm(pid).job.as_mut().filter(|j| j.until <= t) {
                j.until = 0;
            }
            self.lodge(d, pid);
            return;
        }
        let p = self.pm(pid);
        p.out = false;
        p.outfit = "everyday".into();
        if let Some(l) = self.lot(lot) {
            let g = l.gate_world();
            let spot = self.stand_by(0, lot, 0, g, 1.2).map(|x| x.end).unwrap_or(g);
            let p = self.pm(pid);
            (p.lot, p.l, p.x, p.z) = (lot, 0, spot.x, spot.z);
        }
        self.mark_id(pid);
        let _ = d;
    }

    /// Needs while away: there is a canteen, a bathroom, and people.
    pub fn out_minute(&mut self, _d: &Defs, pid: u32) {
        let t = self.tick;
        let lodging = self.lodging(pid);
        let p = self.pm(pid);
        if lodging {
            for n in 0..6 {
                p.needs[n] = p.needs[n].max(55.0);
            }
            return;
        }
        p.needs[2] = p.needs[2].max(45.0);
        p.needs[5] = (p.needs[5] + 0.12).min(100.0);
        let h = hour(t);
        if (12.0..13.0).contains(&h) || (18.0..18.5).contains(&h) || p.needs[0] < 25.0 {
            p.needs[0] = (p.needs[0] + 1.0).min(85.0);
        }
    }

    /// At a visible workplace: end the shift when its time is up. True while still on duty.
    pub fn on_shift(&mut self, d: &Defs, pid: u32) -> bool {
        let t = self.tick;
        let Some(j) = &self.p(pid).job else { return false };
        if j.until == 0 {
            return false;
        }
        if t < j.until {
            return true;
        }
        self.pm(pid).outfit = "everyday".into();
        if self.is_regular(pid) {
            self.pm(pid).job = None;
        } else {
            self.end_shift(d, pid);
        }
        if let Some(k) = d.act_named("go_home") {
            let id = self.new_id();
            self.pm(pid).queue.push(Order { id, act: k, source: Source::Duty, ..Default::default() });
        }
        false
    }

    /// Pay, performance, a story to tell.
    pub(crate) fn end_shift(&mut self, d: &Defs, pid: u32) {
        let t = self.tick;
        let luck = self.rng.range(-2.5, 3.0);
        let p = self.p(pid);
        let j = p.job.clone().unwrap();
        let c = &d.careers[j.career.i()];
        let r = self.rank(d, &j);
        let hours = (t - j.came) as f32 / TICKS_PER_HOUR as f32;
        let school = c.kind == "school";
        let feel = d.moods[p.mood.i()].feel.as_str();
        // Turning up is not enough to get on: the daily task, the right mood and the skills for the next step are.
        let mut perf = 1.0;
        let right = j.right.max(if p.mood == c.mood { p.ms.max(1) } else { 0 });
        if right > 0 {
            perf += 4.0 + 1.5 * right as f32;
        } else if feel == "good" {
            perf += 0.5;
        } else if feel == "bad" {
            perf -= 2.5 + p.ms as f32;
        }
        if p.needs[1] < 25.0 {
            perf -= 3.0;
        }
        let done = clamp01(j.task / c.task.minutes);
        perf += 8.0 * done - 1.0;
        for tr in &p.traits {
            perf += d.traits[tr.i()].work;
        }
        perf += self.perks(d, pid).map(|x| x.work).sum::<f32>();
        if school && j.homework > 0.0 {
            perf -= 6.0;
        }
        perf += luck;
        // Skills asked for by the next step make the work go well.
        for (s, l) in &r.needs {
            perf += if p.skill(*s) >= *l { 0.6 } else { 0.0 };
        }
        // The day's task well prepared is paid for; coming unprepared costs a little.
        let pay = (r.pay * hours * (0.92 + 0.2 * done) * if j.strikes >= 2 { 0.8 } else { 1.0 } + 0.5) as i32;
        let p = self.pm(pid);
        let job = p.job.as_mut().unwrap();
        job.performance = (job.performance + perf).min(100.0);
        job.until = 0;
        job.task = 0.0;
        // Turning up and doing it properly is what makes a boss forget.
        job.good = if perf >= 0.0 { job.good.saturating_add(1) } else { 0 };
        if job.good >= 5 && job.strikes > 0 {
            job.good = 0;
            job.strikes -= 1;
            job.warnings = job.strikes;
        }
        if school {
            job.homework = 45.0;
        }
        if !school && pay > 0 {
            self.earn(d, pid, pay, "wages");
        }
        self.event(json!({"t": t, "k": "work_end", "who": pid, "pay": pay, "performance": self.p(pid).job.as_ref().unwrap().performance}));
        let b = if perf >= 8.0 {
            "good_shift"
        } else if perf <= -1.0 {
            "bad_shift"
        } else {
            "shift_done"
        };
        let what = if school { "school" } else { "work" };
        self.buff(d, pid, d.buff(b), 0, what);
        let dice = self.rng.u32();
        let left: Vec<&String> = c.anecdotes.iter().filter(|a| !self.p(pid).said.contains(&crate::diary::mark(a))).collect();
        if !left.is_empty() && dice % 5 < 3 {
            let a = left[(dice >> 8) as usize % left.len()].clone();
            self.pm(pid).said.push(crate::diary::mark(&a));
            let s = self.fill(d, pid, 0, &a);
            self.jot(pid, 1, s);
        }
        if school {
            self.practise(d, pid, d.skill("logic"), 22.0);
            self.practise(d, pid, d.skill("writing"), 12.0);
        } else if let Some(s) = r.needs.keys().next() {
            self.practise(d, pid, *s, 14.0);
        }
        self.judge(d, pid);
    }

    /// Promotion, warning, demotion, dismissal.
    fn judge(&mut self, d: &Defs, pid: u32) {
        let p = self.p(pid);
        let Some(j) = p.job.clone() else { return };
        let c = &d.careers[j.career.i()];
        let first = p.first.clone();
        let school = c.kind == "school";
        if j.performance >= 100.0 {
            let ready = self.rank(d, &j).needs.iter().all(|(s, l)| p.skill(*s) >= *l);
            if j.rank + 1 < c.ranks.len() && ready {
                let next = &c.ranks[j.rank + 1];
                let bonus = if school { 25 } else { (next.pay * 8.0) as i32 };
                let job = self.pm(pid).job.as_mut().unwrap();
                job.rank += 1;
                job.performance = 40.0;
                (job.warnings, job.strikes, job.good) = (0, 0, 0);
                job.leave = (job.leave + 1).min(20);
                self.count.promotions += 1;
                self.earn(d, pid, bonus, if school { "good marks" } else { "promotion bonus" });
                self.event(json!({"t": self.tick, "k": "promoted", "who": pid, "title": next.title, "bonus": bonus, "text": format!("{first} is now {} in {}.", crate::diary::as_job(&next.title), c.name)}));
                self.notice("job", pid, format!("{first} is now {} in {}. Bonus: {bonus}.", crate::diary::as_job(&next.title), c.name));
                self.note(d, pid, 4, if school { "good_report" } else { "promoted" }, 0, &if school { next.title.clone() } else { crate::diary::as_job(&next.title) });
                self.buff(d, pid, d.buff("promoted"), 0, &next.title);
                self.want_promo(d, pid);
                self.proud_kin(d, pid, &next.title);
            }
            return;
        }
        if j.performance > 0.0 {
            return;
        }
        if school {
            let job = self.pm(pid).job.as_mut().unwrap();
            job.performance = 22.0;
            job.warnings += 1;
            if job.rank > 0 {
                job.rank -= 1;
            }
            self.notice("job", pid, format!("{first}'s marks are slipping."));
            self.buff(d, pid, d.buff("told_off"), 0, "school");
            return;
        }
        self.pm(pid).job.as_mut().unwrap().performance = 22.0;
        self.strike(d, pid, "has not been much use lately");
    }

    /// Time spent on the daily task counts, and so does the kind of practice the next rank asks for.
    /// Told to, they mean it; by themselves they only half do it.
    pub fn job_task(&mut self, d: &Defs, pid: u32, act: ActKey, by: Source, minutes: f32) {
        let Some(j) = &self.p(pid).job else { return };
        let task = &d.careers[j.career.i()].task;
        if task.interactions.contains(&act) || task.activities.contains(&d.act(act).activity) {
            let part = if matches!(by, Source::Player | Source::Mind) { 1.0 } else { 0.25 };
            self.pm(pid).job.as_mut().unwrap().task += minutes * part;
        }
    }

    /// Jobs one could take, best suited first.
    pub fn job_offers(&self, d: &Defs, pid: u32) -> Vec<(CareerKey, f32)> {
        let p = self.p(pid);
        let mut l: Vec<(CareerKey, f32)> = vec![];
        for (i, c) in d.careers.iter().enumerate() {
            let fits = match c.kind.as_str() {
                "school" => false,
                "teen" => p.stage == Stage::Teen || p.stage == Stage::Elder,
                _ => p.stage.grown(),
            };
            if !fits || p.job.as_ref().is_some_and(|j| j.career.i() == i) {
                continue;
            }
            // Places in town have so many posts, and look for people when nobody stands at the counter.
            let mut x = match self.posts(d, CareerKey(i as u16)) {
                Some((0, _)) => 3.0,
                Some((n, max)) if n >= max => continue,
                _ => 1.0,
            };
            for t in &p.traits {
                x *= c.likes.get(t).copied().unwrap_or(1.0);
            }
            for s in c.ranks.iter().flat_map(|r| r.needs.keys()).collect::<std::collections::BTreeSet<_>>() {
                x += 0.15 * p.skill(*s) as f32;
            }
            l.push((CareerKey(i as u16), x));
        }
        l.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        l
    }

    /// Everybody of school age belongs to a school.
    pub fn enrol(&mut self, d: &Defs, pid: u32) {
        let st = self.p(pid).stage;
        let school = d.careers.iter().position(|c| c.kind == "school").map(|i| CareerKey(i as u16));
        let Some(k) = school else { return };
        let in_school = self.p(pid).job.as_ref().is_some_and(|j| j.career == k);
        match st {
            Stage::Child | Stage::Teen if !in_school && self.p(pid).job.is_none() => {
                let _ = self.hire(d, pid, k);
            }
            Stage::Child | Stage::Teen => {}
            _ if in_school => self.pm(pid).job = None,
            _ => {}
        }
    }
}
