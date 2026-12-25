//! One step of the world.
use crate::clock::*;
use crate::defs::Defs;
use crate::state::World;

impl World {
    pub fn step(&mut self, d: &Defs, ticks: u32) {
        for _ in 0..ticks {
            self.tick(d);
        }
    }

    fn tick(&mut self, d: &Defs) {
        self.tick += 1;
        let t = self.tick;
        for i in 0..self.people.0.len() {
            let p = &self.people.0[i];
            if p.dead {
                continue;
            }
            if p.walk.is_some() {
                self.walk_tick(d, i);
            } else if p.next <= t {
                let id = p.id;
                self.act(d, id);
            }
            if (t + i as u32 * 3) % TICKS_PER_MIN == 0 {
                self.minute(d, i);
                self.minute_extras(d, i);
            }
        }
        self.carry_tick(d);
        for k in 0..self.pairs.len() {
            if let Some(id) = self.pairs.0.get(k).map(|p| p.id) {
                self.pair_tick(d, id);
            }
        }
        for k in 0..self.convs.len() {
            if let Some((id, until)) = self.convs.0.get(k).map(|c| (c.id, c.until)) {
                self.elbow_room(id);
                if until <= t {
                    self.conv_step(d, id);
                }
            }
        }
        if t % TICKS_PER_MIN == 0 {
            self.party_minute(d);
            if (361..440).contains(&minute(t)) {
                self.shop_minute(d);
            }
            self.fire_minute(d);
            self.ghost_minute(d);
            if t % 100 == 0 {
                self.regulars(d);
            }
        }
        if t % TICKS_PER_HOUR == 0 {
            let h = t % TICKS_PER_DAY / TICKS_PER_HOUR;
            match h {
                3 => self.fox(d),
                9 => {
                    self.plan_clubs(d);
                    self.plan_parties(d);
                }
                10 => self.newcomers(d),
                11 => self.funerals(d),
                18 => {
                    for h in self.homes.iter().map(|h| h.id).collect::<Vec<_>>() {
                        self.share_beds(d, h);
                    }
                }
                _ => {}
            }
            self.stale_decisions();
            self.evenings(d);
            self.mishaps(d);
            self.frictions(d);
            self.ghost_hour(d);
            self.hour_items(d);
            self.hour_objects(d);
            if t % TICKS_PER_DAY == 5 * TICKS_PER_HOUR {
                self.venues_reset(d);
            }
            if t % TICKS_PER_DAY == 6 * TICKS_PER_HOUR {
                self.day_money(d);
                self.day_lodging(d);
                self.day_bonds(d);
                self.day_neglect(d);
                self.day_works(d);
                self.day_life(d);
                self.day_ambitions(d);
                self.day_family(d);
            }
        }
        self.shelter(d);
    }

    /// Rarer personal business, spread out so no tick is heavy.
    fn minute_extras(&mut self, d: &Defs, i: usize) {
        let p = &self.people.0[i];
        if p.dead || p.out && p.regular.is_some() {
            return;
        }
        let (id, due) = (p.id, p.due);
        let m = self.tick / TICKS_PER_MIN + id;
        if due != 0 {
            self.check_due(d, id);
        }
        self.baby_minute(d, id);
        if self.people.0[i].dying != 0 {
            self.dying_minute(d, id);
            if self.people.0[i].dead {
                return;
            }
        }
        if m % 5 == 1 && self.people.0[i].cake {
            self.cake_minute(d, id);
        }
        if m % 4 == 0 {
            self.small_talk(d, id);
        }
        if m % 5 == 0 {
            self.venue_minute(d, id);
            self.guest_minute(d, id);
        }
        if m % 10 == 0 && (self.people.0[i].stage <= crate::defs::Stage::Toddler || self.people.0[i].out && self.people.0[i].action.is_none()) {
            self.minder(d, id);
        }
        if m % 90 == 0 && self.people.0[i].regular.is_none() {
            self.new_wants(d, id);
            self.ambition_check(d, id);
        }
    }
}
