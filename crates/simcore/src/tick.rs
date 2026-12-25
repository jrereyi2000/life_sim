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
        for k in 0..self.pairs.len() {
            if let Some(id) = self.pairs.0.get(k).map(|p| p.id) {
                self.pair_tick(d, id);
            }
        }
        for k in 0..self.convs.len() {
            if let Some((id, until)) = self.convs.0.get(k).map(|c| (c.id, c.until)) {
                if until <= t {
                    self.conv_step(d, id);
                }
            }
        }
        if t % TICKS_PER_HOUR == 0 {
            self.hour_items(d);
            self.hour_objects(d);
            if t % TICKS_PER_DAY == 5 * TICKS_PER_HOUR {
                self.venues_reset(d);
            }
            if t % TICKS_PER_DAY == 6 * TICKS_PER_HOUR {
                self.day_money(d);
                self.day_bonds(d);
                self.day_life(d);
            }
        }
    }

    /// Rarer personal business, spread out so no tick is heavy.
    fn minute_extras(&mut self, d: &Defs, i: usize) {
        let p = &self.people.0[i];
        if p.dead {
            return;
        }
        let (id, due, c) = (p.id, p.due, p.carrier);
        let m = self.tick / TICKS_PER_MIN + id;
        if due != 0 {
            self.check_due(d, id);
        }
        if c != 0 {
            // Carried babies go where their carrier goes.
            if let Some(q) = self.people.get(c) {
                let (lot, l, x, z) = (q.lot, q.l, q.x, q.z);
                let p = &mut self.people.0[i];
                (p.lot, p.l, p.x, p.z) = (lot, l, x, z);
                self.mark(i);
            }
        }
        if m % 4 == 0 {
            self.small_talk(d, id);
        }
        if m % 5 == 0 {
            self.venue_minute(d, id);
        }
        if m % 10 == 0 && self.people.0[i].stage <= crate::defs::Stage::Toddler {
            self.minder(d, id);
        }
        if m % 90 == 0 {
            self.new_wants(d, id);
        }
    }
}
