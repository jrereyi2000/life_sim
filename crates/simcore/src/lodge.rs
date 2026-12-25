//! Households without a house: the guest house by the station takes them in. Nobody there can be ordered about, nobody starves.
use crate::defs::*;
use crate::person::*;
use crate::state::World;
use serde_json::{json, Value};

/// A bed, a bowl of soup, per head and night. Whoever has nothing pays nothing.
pub const NIGHT: i32 = 12;

impl World {
    /// Without a house of their own: at the guest house, or not yet part of the town.
    pub fn lodging(&self, pid: u32) -> bool {
        self.home_of(pid).is_some_and(|h| h.lot == 0)
    }

    /// Whoever belongs to a household without a house, by whatever way they came to it, is at the guest house at once.
    pub fn shelter(&mut self, d: &Defs) {
        for i in 0..self.homes.len() {
            let Some(h) = self.homes.0.get(i).filter(|h| h.lot == 0 && !h.members.is_empty()) else { continue };
            let (id, l) = (h.id, h.members.clone());
            for pid in l {
                if self.people.get(pid).is_some_and(|p| !p.dead && !p.out && p.home == id) {
                    self.lodge(d, pid);
                }
            }
        }
    }

    /// Out of sight, fed and housed, until the household has a house.
    pub fn lodge(&mut self, d: &Defs, pid: u32) {
        if self.p(pid).dead {
            return;
        }
        if !self.p(pid).out {
            if self.p(pid).pair != 0 {
                let q = self.p(pid).pair;
                self.end_pair(d, q, false);
            }
            self.end_action(d, pid, false);
            self.leave_conv(d, pid);
            self.release_slot(pid);
            if self.in_arms(pid) != 0 {
                let b = self.in_arms(pid);
                self.pm(b).carrier = 0;
                if self.lodging(b) {
                    self.lodge(d, b);
                } else {
                    self.bring_home(d, b);
                }
            }
        }
        // Whoever is at work comes to the guest house afterwards.
        if self.p(pid).job.as_ref().is_some_and(|j| j.until != 0) && self.p(pid).out {
            return;
        }
        if let Some(j) = &mut self.pm(pid).job {
            j.until = 0;
        }
        let t = self.tick;
        let p = self.pm(pid);
        (p.out, p.lot, p.l, p.y) = (true, 0, 0, 0.0);
        (p.walk, p.shift, p.action, p.guest) = (None, None, None, None);
        (p.carrier, p.tended, p.party, p.stay) = (0, 0, 0, 0);
        p.posture = Posture::Stand;
        p.asleep = false;
        p.outfit = "everyday".into();
        p.queue.clear();
        p.next = t + 100;
        self.mark_id(pid);
    }

    /// Put a household into a house: everybody who is not away stands in it at once.
    pub fn move_into(&mut self, d: &Defs, home: u32, lot: u32) -> Result<(), String> {
        self.vacant(lot)?;
        let h = self.homes.get_mut(home).ok_or("There is no such household")?;
        let old = h.lot;
        h.lot = lot;
        h.lodging = false;
        for pid in self.homes.get(home).unwrap().members.clone() {
            let p = self.p(pid);
            let at_work = p.job.as_ref().is_some_and(|j| j.until != 0) && p.out;
            if p.dead || p.out && (at_work || old != 0 && p.stage >= Stage::Teen) {
                continue;
            }
            if p.lot == old || p.lot == 0 || p.out {
                self.stand_in(d, pid, lot);
            }
        }
        self.rev += 1;
        self.event(json!({"t": self.tick, "k": "moved_in", "home": home, "lot": lot}));
        Ok(())
    }

    fn stand_in(&mut self, d: &Defs, pid: u32, lot: u32) {
        let t = self.tick;
        if !self.p(pid).out {
            self.end_action(d, pid, false);
            self.leave_conv(d, pid);
            self.release_slot(pid);
        }
        let spot = self.random_spot(lot, Some(true)).or_else(|| self.random_spot(lot, None));
        let p = self.pm(pid);
        (p.out, p.y, p.carrier, p.tended) = (false, 0.0, 0, 0);
        (p.walk, p.shift, p.guest) = (None, None, None);
        p.posture = Posture::Stand;
        p.lot = lot;
        if let Some(x) = spot {
            (p.l, p.x, p.z) = (x.l, x.end.x, x.end.z);
        }
        p.next = t + 5;
        self.mark_id(pid);
        if self.p(pid).stage == Stage::Baby {
            self.bring_home(d, pid);
        }
    }

    /// Two ways to leave a house: for another one, or for the guest house, knowingly.
    pub fn move_out(&mut self, d: &Defs, home: u32, lot: u32, homeless: bool) -> Result<Value, String> {
        let h = self.homes.get(home).ok_or("There is no such household")?;
        let (name, n) = (h.name.clone(), h.members.len() as i32);
        if lot != 0 {
            self.move_into(d, home, lot)?;
            return Ok(json!({"ok": true}));
        }
        if !homeless {
            return Err(format!("Where to? The {name} household needs a \"lot\" to move to, or \"homeless\": true to stay at the guest house for {} a night", NIGHT * n));
        }
        let was = h.lot;
        let h = self.homes.get_mut(home).unwrap();
        h.lot = 0;
        h.lodging = true;
        for pid in h.members.clone() {
            self.lodge(d, pid);
        }
        self.rev += 1;
        self.event(json!({"t": self.tick, "k": "moved_out", "home": home, "lot": was}));
        let text = format!("The {name} household has no house now. They stay at the guest house for {} a night, cannot work or be visited, and wait for a door of their own.", NIGHT * n);
        self.notice_home("family", 0, home, text.clone());
        Ok(json!({"ok": true, "warning": text}))
    }

    /// The household of `home` and whoever lives on `lot` change places; without a house to offer, the others go to the guest house.
    pub fn swap_homes(&mut self, d: &Defs, home: u32, lot: u32) -> Result<(), String> {
        let old = self.homes.get(home).ok_or("There is no such household")?.lot;
        let l = self.lot(lot).ok_or("There is no such lot")?;
        if l.kind != "home" {
            return Err(format!("{} is not a home", l.name));
        }
        let other = self.home_on(lot).map(|h| h.id).unwrap_or(0);
        if other == home {
            return Err("They live there already".into());
        }
        if other == 0 {
            return self.move_into(d, home, lot);
        }
        // For a moment both are out of doors.
        self.homes.get_mut(home).unwrap().lot = 0;
        self.homes.get_mut(other).unwrap().lot = 0;
        for h in [home, other] {
            for pid in self.homes.get(h).unwrap().members.clone() {
                self.lodge(d, pid);
            }
        }
        self.move_into(d, home, lot)?;
        if old != 0 {
            self.move_into(d, other, old)?;
        } else {
            self.move_out(d, other, 0, true)?;
        }
        Ok(())
    }

    /// Six in the morning: the guest house sends its bill, and neighbours who stay there look for a house.
    pub fn day_lodging(&mut self, d: &Defs) {
        for id in self.homes.iter().filter(|h| h.lot == 0 && h.lodging && !h.members.is_empty()).map(|h| h.id).collect::<Vec<_>>() {
            let h = self.homes.get(id).unwrap();
            let cost = (NIGHT * h.members.len() as i32).min(h.funds);
            if cost > 0 {
                self.money(id, -cost, "the guest house");
            }
            if !self.played(id) && self.settings.neighbours {
                if let Some(lot) = self.vacant_lots().first().copied() {
                    let _ = self.move_into(d, id, lot);
                }
            }
        }
    }
}
