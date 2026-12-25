//! Household money: wages in, groceries and weekly bills out, and what happens when it runs dry.
use crate::clock::*;
use crate::defs::*;
use crate::state::World;
use serde_json::json;

impl World {
    /// Move money. Returns false (and moves nothing) if a cost cannot be met.
    pub fn money(&mut self, home: u32, amount: i32, why: &str) -> bool {
        let t = self.tick;
        let Some(h) = self.homes.get_mut(home) else { return false };
        if amount < 0 && h.funds + amount < 0 {
            return false;
        }
        h.funds += amount;
        h.ledger.push((t, amount, why.to_string()));
        if h.ledger.len() > 40 {
            h.ledger.remove(0);
        }
        self.event(json!({"t": t, "k": "money", "home": home, "amount": amount, "why": why}));
        true
    }

    /// What the house and everything in it is worth.
    pub fn property_value(&self, d: &Defs, lot: u32) -> i32 {
        let Some(l) = self.lot(lot) else { return 0 };
        let mut v = l.land + l.walls.len() as i32 * 35;
        for w in &l.walls {
            if let Some(o) = &w.open {
                v += d.obj(o.def).price;
            }
        }
        for f in &l.floors {
            v += f.iter().filter(|x| **x != 0).count() as i32 * 12;
        }
        for o in self.objects.iter().filter(|o| o.lot == lot) {
            v += (d.obj(o.def).price as f32 * (1.0 - (o.wear / 800.0).min(0.6))) as i32;
        }
        v
    }

    /// Weekly bill: a share of the property's value plus something per head.
    fn bill(&self, d: &Defs, home: u32) -> i32 {
        let Some(h) = self.homes.get(home) else { return 0 };
        let spared: i32 = self.objects.iter().filter(|o| o.lot == h.lot && self.upgrades(d, o).any(|u| u.bills)).map(|o| d.obj(o.def).price).sum();
        let v = (self.property_value(d, h.lot) - spared).max(0) as f32;
        (v * d.tune("bill_rate", 0.009)) as i32 + 18 * h.members.len() as i32
    }

    /// Morning post and reminders.
    pub fn day_money(&mut self, d: &Defs) {
        let t = self.tick;
        let monday = weekday(t) == 0 && day(t) > 0;
        if monday {
            self.pay_legacies();
        }
        for id in self.homes.iter().map(|h| h.id).collect::<Vec<_>>() {
            if self.homes.get(id).unwrap().members.is_empty() || self.homes.get(id).unwrap().lot == 0 {
                continue;
            }
            if monday {
                let less = self.homes.get(id).unwrap().members.iter().flat_map(|m| self.perks(d, *m)).filter_map(|x| x.bills).fold(1.0f32, |a, b| a.min(b));
                let due = (self.bill(d, id) as f32 * less * self.lot_traits(d, self.homes.get(id).unwrap().lot).filter_map(|x| x.bills).product::<f32>()) as i32;
                let h = self.homes.get_mut(id).unwrap();
                if h.bills.due == 0 {
                    h.bills.since = t;
                }
                h.bills.due += due;
                let total = h.bills.due;
                self.notice_home("bills", 0, id, format!("The post has brought bills for {total}."));
                self.hardship(d, id);
            }
            self.chase(d, id);
        }
    }

    /// Unpaid bills: reminder, power off, water off, then a repayment plan, so nobody is stuck for good.
    fn chase(&mut self, d: &Defs, id: u32) {
        let t = self.tick;
        let h = self.homes.get(id).unwrap();
        if h.bills.due == 0 {
            return;
        }
        let days = (t - h.bills.since) as f32 / TICKS_PER_DAY as f32;
        // Neighbours post their cheques themselves, sooner or later.
        if days >= 2.0 && id != self.settings.active && h.funds >= h.bills.due + 20 {
            let _ = self.pay_bills(d, id);
            return;
        }
        let want = if days >= d.tune("plan_days", 10.0) {
            4
        } else if days >= d.tune("water_days", 7.0) {
            3
        } else if days >= d.tune("power_days", 5.0) {
            2
        } else if days >= 3.0 {
            1
        } else {
            0
        };
        if want <= h.bills.stage {
            return;
        }
        let h = self.homes.get_mut(id).unwrap();
        h.bills.stage = want;
        let text = match want {
            1 => "A reminder has arrived. It is printed in a firmer font.",
            2 => {
                h.power = false;
                self.count.cutoffs += 1;
                "The power has been cut off until the bills are paid."
            }
            3 => {
                h.water = false;
                self.count.cutoffs += 1;
                "The water has been cut off too."
            }
            _ => {
                h.debt += h.bills.due;
                h.bills = Default::default();
                h.power = true;
                h.water = true;
                "The council has set up a repayment plan. Power and water are back; part of every wage goes to the debt."
            }
        };
        self.notice_home("bills", 0, id, text.into());
        for m in self.homes.get(id).unwrap().members.clone() {
            if self.p(m).stage.grown() {
                self.buff(d, m, d.buff("bills_overdue"), 0, "");
            }
        }
    }

    /// A small weekly grant when nobody earns and the tin is empty.
    fn hardship(&mut self, d: &Defs, id: u32) {
        let h = self.homes.get(id).unwrap();
        if h.funds >= 150 {
            return;
        }
        let earns = h.members.iter().any(|m| {
            self.p(*m).job.as_ref().is_some_and(|j| d.careers[j.career.i()].kind != "school")
        });
        let heads = h.members.len() as i32;
        let amount = if earns { 60 } else { 140 } + 40 * heads;
        self.money(id, amount, "hardship grant");
        self.notice_home("money", 0, id, format!("The town's kindness fund sent {amount}."));
        self.count.rescues += 1;
    }

    /// Pay what can be paid, keeping a little for bread.
    pub fn pay_bills(&mut self, _d: &Defs, home: u32) -> Result<i32, String> {
        let Some(h) = self.homes.get(home) else { return Err("nobody lives there".into()) };
        let due = h.bills.due;
        if due == 0 {
            return Err("There is nothing to pay".into());
        }
        let can = if h.funds >= due { due } else { (h.funds - 40).max(0) };
        if can == 0 {
            return Err("There is not enough money".into());
        }
        self.money(home, -can, "bills");
        let h = self.homes.get_mut(home).unwrap();
        h.bills.due -= can;
        if h.bills.due == 0 {
            h.bills = Default::default();
            h.power = true;
            h.water = true;
        }
        Ok(can)
    }

    /// Wages, less what a repayment plan takes.
    pub fn earn(&mut self, d: &Defs, pid: u32, amount: i32, why: &str) {
        let more = self.perks(d, pid).filter_map(|x| x.earn).fold(1.0, |a, b| a * b);
        let amount = (amount as f32 * more) as i32;
        let home = self.p(pid).home;
        let Some(h) = self.homes.get_mut(home) else { return };
        let cut = ((amount as f32 * 0.35) as i32).min(h.debt);
        if cut > 0 {
            h.debt -= cut;
            if h.debt == 0 {
                self.notice_home("bills", 0, home, "The debt is paid off. Somebody dances in the kitchen.".into());
            }
        }
        self.money(home, amount - cut, why);
        self.want_earn(d, pid, amount);
    }
}
