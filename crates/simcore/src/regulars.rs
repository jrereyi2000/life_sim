//! People from the next town: they come by bus, stand behind the counters nobody in Alderwick stands behind,
//! or have lunch at the café. They have names and tempers and can be befriended, but no house here: `home` is 0.
//! Away they are `out`, well looked after, and do not grow older.
use crate::clock::*;
use crate::defs::*;
use crate::exec::Flow;
use crate::person::*;
use crate::state::World;
use serde::{Deserialize, Serialize};

/// How many of them there are: for the counters, and for the tables in front of them.
const HANDS: usize = 12;
const GUESTS: usize = 12;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Regular {
    /// Comes to work, not to sit.
    pub hand: bool,
    /// Where to, and until when. 0 = at home in the next town.
    pub lot: u32,
    pub until: u32,
    /// Tick of the last ride home.
    pub left: u32,
}

/// Tables worth seeing: how many guests a place should have who are there or on the way, at the hour when they get off the bus.
/// The walk from the stop takes half an hour.
fn wanted(kind: &str, h: f32, weekend: bool) -> usize {
    match kind {
        "cafe" if in_span(h, 11.0, 13.2) => 6,
        "cafe" if in_span(h, 16.4, 19.3) => 6,
        "cafe" if in_span(h, 8.0, 21.0) => 2,
        "park" if weekend && in_span(h, 10.0, 18.0) => 2,
        "shop" if in_span(h, 9.0, 18.6) => 1,
        "library" if in_span(h, 10.0, 17.5) => 1,
        "gym" if in_span(h, 16.0, 19.5) => 1,
        _ => 0,
    }
}

impl World {
    fn bus_runs(&self) -> bool {
        self.settings.neighbours && !self.street.stops.is_empty() && self.lots.iter().filter(|l| l.kind != "home").count() > 2
    }
    /// See to it that the bus has its regulars. True when somebody new had to be found.
    pub fn fill_bus(&mut self, d: &Defs) -> bool {
        let mut new = false;
        if self.bus_runs() {
            for (hand, n) in [(true, HANDS), (false, GUESTS)] {
                let have = self.people.iter().filter(|p| !p.dead && p.regular.as_ref().is_some_and(|r| r.hand == hand)).count();
                for _ in have..n {
                    self.new_regular(d, hand);
                    new = true;
                }
            }
        }
        new
    }

    /// Every ten minutes: who has to come, and who has been here long enough.
    pub fn regulars(&mut self, d: &Defs) {
        let on = self.bus_runs();
        let t = self.tick;
        for pid in self.people.iter().filter(|p| p.regular.is_some() && !p.dead && !p.out).map(|p| p.id).collect::<Vec<_>>() {
            let p = self.p(pid);
            let r = p.regular.as_ref().unwrap();
            let working = p.job.as_ref().is_some_and(|j| j.until > t);
            if (r.until <= t || !on) && !working && p.party == 0 && p.pair == 0 && p.dying == 0 && p.conv == 0 {
                self.ride_home(d, pid);
            }
        }
        if !on {
            return;
        }
        if self.fill_bus(d) {
            self.rev += 1;
            self.event(serde_json::json!({"t": t, "k": "moved_in", "home": 0, "lot": 0}));
        }
        let (h, weekend) = (self.hour(), weekday(t) >= 5);
        for lot in self.lots.iter().filter(|l| l.kind != "home").map(|l| l.id).collect::<Vec<_>>() {
            let Some(v) = self.venue_of(d, lot) else { continue };
            if !v.days.is_empty() && !v.days.contains(&weekday(t)) {
                continue;
            }
            // Behind the counter from opening until closing time; whoever takes over comes before the other one goes.
            let close = (v.hours[1].min(24.0) * 600.0) as u32;
            let now = t % TICKS_PER_DAY;
            if v.staff > 0 && h > v.hours[0] - 1.2 && now + 600 < close {
                let there = self.people.iter().filter(|p| !p.dead && self.behind(d, p, lot, t + 700)).count();
                let career = d.careers.iter().position(|c| c.venue == v.id && c.kind == "adult").map(|i| crate::keys::CareerKey(i as u16));
                if let (true, Some(career)) = (there < if v.id == "cafe" { 2 } else { 1 }, career) {
                    // Two shifts in long days, one in short ones.
                    let until = if close - now < 7_200 { t - now + close } else { t + 5_400 };
                    if let Some(q) = self.waiting_regular(true, lot) {
                        let c = &d.careers[career.i()];
                        let rank = (1 + q as usize % 3).min(c.ranks.len() - 1);
                        self.pm(q).job = Some(Job { rank, performance: 50.0, until, came: t, last_day: day(t), ..Job::new(career, t) });
                        self.bus_in(d, q, lot, until, "work");
                    }
                }
            }
            if v.closed_to_guests || h < v.hours[0] - 0.5 || now + 500 > close {
                continue;
            }
            let here = self.people.iter().filter(|p| !p.dead && (p.lot == lot && !self.on_duty(p.id) && p.regular.as_ref().is_none_or(|r| r.until > t + 200) || p.lot == 0 && p.regular.as_ref().is_some_and(|r| r.lot == lot && !r.hand && !p.out))).count();
            // Rain and Mondays: not always all of them.
            if here < wanted(&v.id, h, weekend) && self.rng.chance(0.55) {
                let (lo, hi) = (v.stay[0].max(35.0), v.stay[1].max(55.0));
                if let Some(q) = self.waiting_regular(false, lot) {
                    let until = (t + 450 + (self.rng.range(lo, hi) * 10.0) as u32).min(t - now + close);
                    self.bus_in(d, q, lot, until, "everyday");
                }
            }
        }
    }

    /// Is this person at work in a place, or on the way there, and still will be at `at`?
    fn behind(&self, d: &Defs, p: &Person, lot: u32, at: u32) -> bool {
        p.job.as_ref().is_some_and(|j| j.until > at && d.careers[j.career.i()].kind != "school" && self.workplace(d, j.career) == lot)
    }

    /// Whoever has been at home longest; the same faces at the same counters if possible.
    fn waiting_regular(&self, hand: bool, lot: u32) -> Option<u32> {
        let t = self.tick;
        self.people
            .iter()
            .filter(|p| !p.dead && p.out && p.regular.as_ref().is_some_and(|r| r.hand == hand && (r.left == 0 || t - r.left > 900)))
            .min_by_key(|p| {
                let r = p.regular.as_ref().unwrap();
                (hand && r.lot != lot && r.lot != 0, r.left, p.id)
            })
            .map(|p| p.id)
    }

    fn bus_in(&mut self, d: &Defs, pid: u32, lot: u32, until: u32, outfit: &str) {
        let Some(gate) = self.lot(lot).map(|l| l.gate_world()) else { return };
        if let Some(r) = &mut self.pm(pid).regular {
            (r.lot, r.until) = (lot, until);
        }
        self.arrive_by_bus(pid, gate);
        self.pm(pid).outfit = outfit.into();
        self.pm(pid).next = self.tick + 1;
        self.send_out(d, pid, lot, Source::Duty);
        self.count.add(if outfit == "work" { "hands_came" } else { "guests_came" });
    }

    fn ride_home(&mut self, d: &Defs, pid: u32) {
        let Some(k) = d.act_named("go_home") else { return };
        let p = self.p(pid);
        if p.acting() == Some(k) || p.queue.iter().any(|o| o.act == k) {
            return;
        }
        self.send_home(d, pid);
    }

    /// "go_home" for those without a house here: to the stop, and gone.
    pub fn go_to_bus(&mut self, d: &Defs, pid: u32, phase: u8) -> Flow {
        if phase == 0 {
            if let Some(end) = self.rise(d, pid) {
                return Flow::Wait(end);
            }
            let ok = match self.bus_queue(pid) {
                Some(x) => self.walk_to(d, pid, x),
                None => false,
            };
            self.set_phase(pid, 1);
            if ok {
                self.release_slot(pid);
                return Flow::Walk;
            }
        }
        let t = self.tick;
        self.release_slot(pid);
        self.board(pid);
        let p = self.pm(pid);
        p.needs = [88.0, 90.0, 90.0, 92.0, 78.0, 80.0];
        p.job = None;
        (p.lot, p.l) = (0, 0);
        p.guest = None;
        if let Some(r) = &mut p.regular {
            (r.until, r.left) = (0, t);
        }
        p.next = t + 100;
        Flow::Next
    }

    fn new_regular(&mut self, d: &Defs, hand: bool) {
        let stage = if hand || self.rng.chance(0.75) { Stage::Adult } else { Stage::Elder };
        let mut p = self.random_person(d, stage, "");
        let id = self.new_id();
        p.id = id;
        p.regular = Some(Regular { hand, ..Default::default() });
        p.out = true;
        p.next = self.tick + 100;
        if hand {
            for s in ["cooking", "charm", "logic"] {
                let k = d.skill(s).i();
                p.skills[k] = p.skills[k].max(400.0);
            }
        }
        self.add_person(d, p);
    }

    pub fn is_regular(&self, pid: u32) -> bool {
        self.people.get(pid).is_some_and(|p| p.regular.is_some())
    }
}
