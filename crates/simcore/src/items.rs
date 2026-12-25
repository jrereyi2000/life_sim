//! Loose items, object wear, dirt, and how a room looks.
use crate::defs::*;
use crate::keys::*;
use crate::math::*;
use crate::place::{Item, ItemLoc};
use crate::state::World;
use serde_json::json;

impl World {
    pub fn make_item(&mut self, d: &Defs, def: ItemKey, loc: ItemLoc, lot: u32, by: u32) -> u32 {
        let id = self.new_id();
        let k = d.item(def);
        let spoils = if k.spoils > 0.0 { self.tick + (k.spoils * 600.0) as u32 } else { 0 };
        if let ItemLoc::On(o, _, _) = loc {
            self.touched.insert(o);
        }
        self.items.insert(Item {
            id,
            def,
            loc,
            lot,
            quality: 50.0,
            left: 1.0,
            recipe: RecipeKey::NONE,
            made: self.tick,
            spoils,
            by,
            count: 1,
            claim: 0,
        });
        id
    }

    pub fn spawn_in_hand(&mut self, d: &Defs, pid: u32, def: ItemKey) -> u32 {
        let lot = self.p(pid).lot;
        // A free right hand first.
        let old = self.p(pid).hands[0];
        if old != 0 {
            self.abandon(d, pid, old);
        }
        let id = self.make_item(d, def, ItemLoc::Hand(pid), lot, pid);
        let p = self.pm(pid);
        p.hands[0] = id;
        if let Some(a) = &mut p.action {
            a.made.push(id);
            a.item = id;
        }
        id
    }

    pub fn to_hand(&mut self, pid: u32, item: u32) {
        let lot = self.p(pid).lot;
        self.touch_place(item);
        let Some(i) = self.items.get_mut(item) else { return };
        i.loc = ItemLoc::Hand(pid);
        i.lot = lot;
        self.pm(pid).hands[0] = item;
    }

    fn touch_place(&mut self, item: u32) {
        if let Some(Item { loc: ItemLoc::On(o, _, _) | ItemLoc::In(o), .. }) = self.items.get(item) {
            let o = *o;
            self.touched.insert(o);
        }
    }

    pub fn place_item(&mut self, item: u32, loc: ItemLoc) {
        self.touch_place(item);
        let holder = match self.items.get(item).map(|i| i.loc.clone()) {
            Some(ItemLoc::Hand(p)) => p,
            _ => 0,
        };
        if holder != 0 {
            if let Some(p) = self.people.get_mut(holder) {
                for h in &mut p.hands {
                    if *h == item {
                        *h = 0;
                    }
                }
            }
        }
        if let Some(i) = self.items.get_mut(item) {
            i.loc = loc;
        }
        self.touch_place(item);
    }

    pub fn remove_item(&mut self, item: u32) {
        if item == 0 {
            return;
        }
        self.place_item(item, ItemLoc::In(0));
        self.items.remove(item);
    }

    /// Put the held item on an object: a named surface, or "front" for the table before one's seat.
    pub fn put_down(&mut self, d: &Defs, pid: u32, obj: u32, surface: &str) {
        let item = self.p(pid).hands[0];
        if item == 0 {
            return;
        }
        if surface == "front" {
            if let Some((o, s)) = self.p(pid).slot {
                if let Some((t, a, b)) = self.table_front(d, o, s) {
                    self.place_item(item, ItemLoc::On(t, a, b));
                    return;
                }
            }
            // No free place: eat from the hand.
            return;
        }
        if surface == "inside" {
            self.place_item(item, ItemLoc::In(obj));
            return;
        }
        match self.free_point(d, obj, surface).or_else(|| self.free_point(d, obj, "")) {
            Some((s, p)) => self.place_item(item, ItemLoc::On(obj, s, p)),
            None => self.set_aside(d, pid, item),
        }
    }

    /// Onto the nearest surface within reach, else the floor.
    pub fn set_aside(&mut self, d: &Defs, pid: u32, item: u32) {
        let p = self.p(pid);
        let (lot, l, at, yaw) = (p.lot, p.l, p.pos(), p.yaw);
        let mut best: Option<(f32, ItemLoc)> = None;
        if let Some(c) = self.cache(lot) {
            for (o, _) in &c.objects {
                let ob = self.objects.get(*o).unwrap();
                let def = d.obj(ob.def);
                if ob.level != l || def.surfaces.is_empty() || ob.dist_to(d, at) > 1.0 || def.has(d.tag("crib")) {
                    continue;
                }
                for s in 0..def.surfaces.len() {
                    for q in 0..def.surfaces[s].points.len() {
                        let Some((v, _)) = ob.surface_point(d, s, q) else { continue };
                        let dist = v.dist(at);
                        if dist < 1.3 && best.as_ref().is_none_or(|b| dist < b.0) && self.point_free(*o, s as u8, q as u8) {
                            best = Some((dist, ItemLoc::On(*o, s as u8, q as u8)));
                        }
                    }
                }
            }
        }
        let loc = best.map(|b| b.1).unwrap_or_else(|| {
            let q = at + forward(yaw) * 0.35;
            ItemLoc::Floor { lot, level: l, x: q.x, z: q.z }
        });
        self.place_item(item, loc);
    }

    pub fn turn_item(&mut self, d: &Defs, item: u32, to: ItemKey) {
        self.touch_place(item);
        let t = self.tick;
        if let Some(i) = self.items.get_mut(item) {
            let k = d.item(to);
            i.def = to;
            i.made = t;
            i.left = 1.0;
            i.spoils = if k.spoils > 0.0 { t + (k.spoils * 600.0) as u32 } else { 0 };
        }
    }

    /// What becomes of an item when its action stops: by its definition.
    pub fn abandon(&mut self, d: &Defs, pid: u32, item: u32) {
        let Some(i) = self.items.get(item) else {
            for h in &mut self.pm(pid).hands {
                if *h == item {
                    *h = 0;
                }
            }
            return;
        };
        let held = matches!(i.loc, ItemLoc::Hand(_));
        match d.item(i.def).abandon.clone() {
            Abandon::Vanish => self.remove_item(item),
            Abandon::Stay => {
                if held {
                    self.set_aside(d, pid, item);
                }
            }
            Abandon::Turn(k) => {
                self.turn_item(d, item, k);
                if held {
                    self.set_aside(d, pid, item);
                }
            }
        }
    }

    pub fn last_item(&self, pid: u32) -> u32 {
        self.p(pid).action.as_ref().map(|a| a.item).unwrap_or(0)
    }

    pub fn set_state(&mut self, obj: u32, key: &str, v: f32) {
        if let Some(o) = self.objects.get_mut(obj) {
            match o.state.get_mut(key) {
                Some(x) => *x = v,
                None => {
                    o.state.insert(key.to_string(), v);
                }
            }
            if v == 0.0 {
                o.state.remove(key);
            }
            self.touched.insert(obj);
        }
    }

    /// Use wears things; cheap ones give up sooner.
    pub fn wear_out(&mut self, d: &Defs, pid: u32, obj: u32, amount: f32) {
        let clumsy = if self.p(pid).has(d.trait_("clumsy")) { 1.7 } else { 1.0 };
        let Some(o) = self.objects.get(obj) else { return };
        let clumsy = clumsy * self.lot_traits(d, o.lot).filter_map(|x| x.wear).product::<f32>();
        let amount = amount * self.upgrades(d, o).filter_map(|u| u.wear).product::<f32>();
        let Some(o) = self.objects.get_mut(obj) else { return };
        let def = d.obj(o.def);
        let rel = def.stats.reliability;
        if rel <= 0.0 || o.broken {
            return;
        }
        o.wear += amount;
        let risk = (0.012 / (1.0 + rel * 0.55)) * (o.wear / 40.0).min(3.0) * amount * clumsy;
        if self.rng.chance(risk) {
            self.break_object(d, pid, obj);
        }
    }

    pub fn break_object(&mut self, d: &Defs, pid: u32, obj: u32) {
        let Some(o) = self.objects.get_mut(obj) else { return };
        o.broken = true;
        let (lot, l, at, rot, def) = (o.lot, o.level, o.pos(), o.rot, d.obj(o.def));
        self.touched.insert(obj);
        self.event(json!({"t": self.tick, "k": "broke", "object": obj, "who": pid}));
        let name = def.name.clone();
        if def.has(d.k.tag_plumbing) {
            let q = at + rotate(rot, v2(0.1, def.half().z + 0.35));
            self.make_item(d, d.item_key("puddle"), ItemLoc::Floor { lot, level: l, x: q.x, z: q.z }, lot, 0);
        }
        self.notice("broke", pid, format!("{name} has stopped working."));
        self.buff(d, pid, d.buff("something_broke"), 0, &name);
        self.write_diary(pid, 1, format!("{name} broke while I was using it. I maintain it was like that already."));
    }

    /// Chance (added) of tidying up after oneself.
    pub fn tidiness(&self, d: &Defs, pid: u32) -> f32 {
        let p = self.p(pid);
        let t: f32 = p.traits.iter().map(|t| d.traits[t.i()].tidy).sum();
        t - if p.stage <= Stage::Teen { 0.15 } else { 0.0 } - if p.needs[1] < 25.0 { 0.2 } else { 0.0 }
    }
    /// How much dirt a person makes.
    pub fn mess_factor(&self, d: &Defs, pid: u32) -> f32 {
        (1.0 - self.tidiness(d, pid)).clamp(0.4, 2.0)
    }

    /// (looks, mess) of a room: looks from objects and finishes, mess from dirt and things lying about.
    pub fn room_score(&self, d: &Defs, lot: u32, room: u16) -> (f32, f32) {
        let Some(c) = self.cache(lot) else { return (0.0, 0.0) };
        let (mut looks, mut mess) = (0.0f32, 0.0f32);
        for (o, r) in &c.objects {
            if *r != room {
                continue;
            }
            let ob = self.objects.get(*o).unwrap();
            // Something they made themselves is worth more than its frame.
            looks += d.obj(ob.def).stats.decor + ob.get("art") * 0.05;
            if ob.dirt > 45.0 {
                mess += (ob.dirt - 45.0) * 0.08;
            }
            if ob.broken {
                mess += 2.0;
            }
        }
        for i in self.items.iter() {
            if i.lot != lot {
                continue;
            }
            let m = d.item(i.def).mess;
            if m > 0.0 {
                if let Some((_, l, p, _)) = self.item_place(d, i) {
                    if self.room_of(lot, l, p) == room {
                        mess += m * i.count.max(1) as f32;
                    }
                }
            }
        }
        // Big rooms need more to look furnished.
        let tiles = c.rooms.get(room as usize).map(|r| r.tiles).unwrap_or(1) as f32;
        (looks * 20.0 / (tiles + 8.0), mess)
    }

    /// Food goes off; forgotten mess gathers. Once an hour.
    pub fn hour_items(&mut self, d: &Defs) {
        let t = self.tick;
        let rotten = d.item_key("food_rotten");
        let list: Vec<(u32, bool)> = self
            .items
            .iter()
            .filter(|i| i.spoils != 0 && i.spoils <= t && i.claim == 0)
            .map(|i| (i.id, matches!(i.loc, ItemLoc::In(_))))
            .collect();
        // Plates kept for people who found something else to do.
        for k in 0..self.items.0.len() {
            let i = &self.items.0[k];
            if i.claim != 0 {
                let wanted = self.people.get(i.claim).is_some_and(|p| {
                    let same = |o: &crate::person::Order| o.target == crate::person::Target::Item(i.id);
                    !p.dead && (p.queue.iter().any(same) || p.action.as_ref().is_some_and(|a| same(&a.order) || a.item == i.id))
                });
                if !wanted {
                    self.items.0[k].claim = 0;
                }
            }
        }
        for (i, inside) in list {
            if inside {
                // The fridge is cleared out quietly.
                self.remove_item(i);
            } else {
                self.turn_item(d, i, rotten);
            }
        }
    }
}
