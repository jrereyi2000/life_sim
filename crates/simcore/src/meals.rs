//! Recipes, cooking quality, serving, calling people to the table, eating and leftovers.
use crate::defs::*;
use crate::exec::Flow;
use crate::keys::*;
use crate::person::*;
use crate::place::ItemLoc;
use crate::state::World;
use serde_json::json;

fn meal_name(h: f32) -> &'static str {
    if (4.0..11.0).contains(&h) {
        "breakfast"
    } else if (11.0..16.0).contains(&h) {
        "lunch"
    } else {
        "dinner"
    }
}

impl World {
    /// Household members at home who would eat.
    fn hungry_here(&self, pid: u32, below: f32) -> Vec<u32> {
        let p = self.p(pid);
        self.people
            .iter()
            .filter(|q| q.present() && q.lot == p.lot && q.stage > Stage::Toddler)
            .filter(|q| (q.home == p.home || q.conv != 0 || (p.party != 0 && q.party == p.party)) && q.needs[0] < below)
            .map(|q| q.id)
            .collect()
    }

    /// Recipes this person can make of a kind.
    pub fn recipes_for(&self, d: &Defs, pid: u32, kind: &str) -> Vec<RecipeKey> {
        let lv = self.p(pid).skill(d.skill("cooking"));
        (0..d.recipes.len()).filter(|i| d.recipes[*i].kind == kind && d.recipes[*i].level <= lv).map(|i| RecipeKey(i as u16)).collect()
    }

    pub fn meal_start(&mut self, d: &Defs, pid: u32, kind: &str) -> Flow {
        let choice = self.p(pid).action.as_ref().unwrap().order.choice.clone();
        let list = self.recipes_for(d, pid, kind);
        let serves = if kind == "snack" {
            1
        } else {
            (self.hungry_here(pid, 85.0).iter().filter(|q| !self.p(**q).asleep || **q == pid).count() + 1).clamp(2, 7) as i32
        };
        // Company is coming: count the guests.
        let party = self.party_at(self.p(pid).lot).map(|p| (p.guests.len() + self.homes.get(p.home).map(|h| h.members.len()).unwrap_or(1)) as i32);
        let serves = if kind == "meal" { serves.max(party.unwrap_or(0).min(10)) } else { serves };
        let funds = self.home_of(pid).map(|h| h.funds + h.pantry).unwrap_or(0);
        // When money is short, one cooks for fewer.
        let least = list.iter().map(|k| d.recipes[k.i()].cost).min().unwrap_or(0).max(1);
        let serves = if least * serves > funds { (funds / least).clamp(1, serves) } else { serves };
        let hour = meal_name(self.hour());
        let lv = self.p(pid).skill(d.skill("cooking"));
        let pick = match RecipeKey::find(&d.names, &choice).filter(|k| list.contains(k)) {
            Some(k) => k,
            None => {
                let w: Vec<f32> = list
                    .iter()
                    .map(|k| {
                        let r = &d.recipes[k.i()];
                        if r.cost * serves > funds.max(0) && r.cost > 0 {
                            return 0.0;
                        }
                        let time = if r.meals.is_empty() || r.meals.iter().any(|m| m == hour) { 1.0 } else { 0.05 };
                        time * (0.6 + 0.4 * r.level as f32) / (1.0 + (lv as f32 - r.level as f32) * 0.12)
                    })
                    .collect();
                match self.rng.weighted(&w) {
                    Some(i) => list[i],
                    None => return Flow::Fail("there is no money for groceries".into()),
                }
            }
        };
        let r = &d.recipes[pick.i()];
        let home = self.p(pid).home;
        // What is in the cupboards costs nothing now.
        let stock = self.homes.get(home).map(|h| h.pantry).unwrap_or(0).min(r.cost * serves);
        if let Some(h) = self.homes.get_mut(home) {
            h.pantry -= stock;
        }
        if r.cost * serves > stock && !self.money(home, stock - r.cost * serves, "groceries") {
            return Flow::Fail("there is no money for groceries".into());
        }
        let a = self.pm(pid).action.as_mut().unwrap();
        a.recipe = pick;
        a.tries = serves as u8;
        self.event(json!({"t": self.tick, "k": "recipe", "who": pid, "recipe": r.id, "name": r.name, "serves": serves}));
        Flow::Next
    }

    /// Is there anything in the cupboard, or money for the simplest dish?
    pub fn can_shop(&self, d: &Defs, pid: u32, kind: &str) -> bool {
        let least = d.recipes.iter().filter(|r| r.level == 0 && r.kind == kind).map(|r| r.cost).min().unwrap_or(0);
        self.home_of(pid).is_none_or(|h| h.funds + h.pantry >= least)
    }

    /// Decide how it turned out. Result: 1 fine, 2 burnt.
    pub fn meal_cook(&mut self, d: &Defs, pid: u32, stat: f32) -> Flow {
        let p = self.p(pid);
        let k = d.skill("cooking");
        let lv = p.skill(k) as f32;
        let mood = d.moods[p.mood.i()].id.as_str();
        let recipe = p.action.as_ref().unwrap().recipe;
        let hard = d.recipes.get(recipe.i()).map(|r| r.level as f32).unwrap_or(0.0);
        let mut burn = 0.08 - 0.01 * lv - 0.004 * stat;
        if p.conv != 0 {
            burn += 0.02;
        }
        if p.has(d.trait_("clumsy")) {
            burn += 0.07;
        }
        if p.has(d.trait_("forgetful")) {
            burn += 0.05;
        }
        burn *= self.perks(d, pid).filter_map(|x| x.burn).fold(1.0, |a, b| a * b);
        let mut q = self.perks(d, pid).map(|x| x.quality).sum::<f32>() + self.lot_traits(d, self.p(pid).lot).map(|x| x.quality).sum::<f32>() + 34.0 + (lv - hard * 0.5) * 6.5 + stat * 1.8 + self.rng.range(-13.0, 13.0);
        q += match mood {
            "inspired" => 12.0,
            "focused" => 7.0,
            "happy" => 4.0,
            "tense" | "angry" => -6.0,
            _ => 0.0,
        };
        let burnt = self.rng.chance(burn.clamp(0.0, 1.0).max(if burn == 0.0 { 0.0 } else { 0.004 }));
        if burnt {
            q *= 0.3;
            self.count.burnt += 1;
            let name = d.recipes.get(recipe.i()).map(|r| crate::diary::as_dish(&r.name)).unwrap_or_default();
            self.event(json!({"t": self.tick, "k": "burnt", "who": pid}));
            self.buff(d, pid, d.buff("burnt_dinner"), 0, &name);
            self.note(d, pid, 2, "burnt", 0, &name);
            self.emote(d, pid, "facepalm");
            let stove = self.p(pid).slot.map(|s| s.0).unwrap_or(0);
            self.maybe_fire(d, pid, stove);
        }
        let a = self.pm(pid).action.as_mut().unwrap();
        a.n = if burnt { 2.0 } else { 1.0 };
        let item = a.item;
        if let Some(i) = self.items.get_mut(item) {
            i.quality = q.clamp(3.0, 100.0);
            i.recipe = recipe;
        }
        Flow::Next
    }

    /// Turn the held dish into plates: table places with chairs first, then the table, then any surface near.
    pub fn meal_plate(&mut self, d: &Defs, pid: u32) -> Flow {
        let a = self.p(pid).action.as_ref().unwrap();
        let (recipe, n, table) = (a.recipe, a.tries.max(1), a.roles.iter().rev().find(|b| b.obj != 0).map(|b| b.obj).unwrap_or(0));
        let burnt = a.n == 2.0;
        let held = self.p(pid).hands[0];
        let quality = self.items.get(held).map(|i| i.quality).unwrap_or(40.0);
        self.remove_item(held);
        let def = d.recipes.get(recipe.i()).map(|r| r.plate).unwrap_or_default();
        let def = if burnt { d.item_key("plate_burnt") } else { def };
        let lot = self.p(pid).lot;
        let mut spots: Vec<(u32, u8, u8)> = vec![];
        if table != 0 {
            self.clear_table(d, table);
            for (_, _, places) in self.dining_seats(d, lot) {
                if let Some(p) = places.iter().find(|p| p.0 == table && self.point_free(p.0, p.1, p.2) && !spots.contains(p)) {
                    spots.push(*p);
                }
            }
            let ob = self.objects.get(table).unwrap();
            for (s, x) in d.obj(ob.def).surfaces.iter().enumerate() {
                for p in 0..x.points.len() {
                    let q = (table, s as u8, p as u8);
                    if !spots.contains(&q) && self.point_free(q.0, q.1, q.2) {
                        spots.push(q);
                    }
                }
            }
        }
        for i in 0..n {
            let id = match spots.get(i as usize) {
                Some((o, s, p)) => self.make_item(d, def, ItemLoc::On(*o, *s, *p), lot, pid),
                None => {
                    // Out of room: whatever surface is within reach.
                    let id = self.make_item(d, def, ItemLoc::Hand(pid), lot, pid);
                    self.set_aside(d, pid, id);
                    if matches!(self.items.get(id).map(|i| &i.loc), Some(ItemLoc::Floor { .. })) {
                        self.remove_item(id);
                        break;
                    }
                    id
                }
            };
            let it = self.items.get_mut(id).unwrap();
            it.quality = quality;
            it.recipe = recipe;
        }
        self.count.meals += 1;
        let name = d.recipes.get(recipe.i()).map(|r| r.name.as_str()).unwrap_or("food");
        self.event(json!({"t": self.tick, "k": "served", "who": pid, "name": name, "quality": quality, "plates": n}));
        if quality >= 82.0 {
            let name = crate::diary::as_dish(name);
            self.note(d, pid, 2, "good_meal", 0, &name);
        }
        Flow::Next
    }

    /// Old plates make room for new ones: they land on the floor beside the table.
    fn clear_table(&mut self, d: &Defs, table: u32) {
        let old: Vec<u32> = self
            .items_on(table)
            .filter(|i| i.claim == 0 && !d.item(i.def).tags.contains(&d.k.tag_food) && d.item(i.def).mess > 0.0)
            .map(|i| i.id)
            .collect();
        if old.len() < 3 {
            return;
        }
        let o = self.objects.get(table).unwrap();
        let (lot, level, at) = (o.lot, o.level, o.pos());
        let org = self.lot(lot).unwrap().origin();
        for (k, id) in old.into_iter().enumerate() {
            let side = at + crate::math::forward(k as f32 * 2.1) * 1.0;
            let cell = self.cache(lot).and_then(|c| c.nav.snap_in(level, side - org, 1.4, c.main).map(|i| c.nav.spot(i).p + org));
            let q = cell.unwrap_or(side);
            self.place_item(id, ItemLoc::Floor { lot, level, x: q.x, z: q.z });
        }
    }

    /// Dinner is ready: everyone hungry at home comes, each to a plate of their own.
    pub fn call_table(&mut self, d: &Defs, pid: u32) -> Flow {
        let t = self.tick;
        let lot = self.p(pid).lot;
        if self.party_at(lot).is_some_and(|p| self.party_kind(d, p).cook) {
            // A dinner party sits down together, when everybody is there.
            return Flow::Next;
        }
        let Some(eat) = d.act_named("eat_food") else { return Flow::Next };
        let mut plates: Vec<u32> = self
            .items
            .iter()
            .filter(|i| i.lot == lot && i.claim == 0 && t - i.made < 600)
            .filter(|i| d.item(i.def).tags.contains(&d.k.tag_food) && matches!(i.loc, ItemLoc::On(..)))
            .map(|i| i.id)
            .collect();
        let mut who = self.hungry_here(pid, 88.0);
        who.retain(|q| *q != pid);
        // The cook serves the others first, unless the cook is starving.
        let at = if self.p(pid).needs[0] < 35.0 { 0 } else { who.len() };
        who.insert(at, pid);
        self.say(d, pid, 0, "dinner_call", "food");
        for q in who {
            if plates.is_empty() {
                break;
            }
            let p = self.p(q);
            if p.asleep || (q != pid && p.needs[0] > 88.0) {
                continue;
            }
            if p.action.as_ref().is_some_and(|a| {
                let it = d.act(a.order.act);
                q != pid && (it.private || it.group == "cook" || a.order.source == Source::Duty)
            }) {
                continue;
            }
            let plate = plates.remove(0);
            if let Some(i) = self.items.get_mut(plate) {
                i.claim = q;
            }
            let id = self.new_id();
            let o = Order { id, act: eat, target: Target::Item(plate), source: Source::Auto, expires: t + 900, ..Default::default() };
            self.pm(q).queue.insert(0, o);
            if q != pid && self.autonomy_of(q) > 0 && self.p(q).mode() == Source::Auto && self.p(q).pair == 0 {
                self.interrupt(d, q);
            }
        }
        Flow::Next
    }

    /// Bind the seat to eat this item at. Result: 1 food is already before a seat, 2 carry it to a table,
    /// 3 carry it to some other seat, 0 eat standing.
    pub fn seat_for_food(&mut self, d: &Defs, pid: u32, role: &str) -> Flow {
        let p = self.p(pid);
        let (lot, area) = (p.lot, self.area_of(pid));
        let a = p.action.as_ref().unwrap();
        let ix = d.act(a.order.act).role_list.iter().position(|r| r.0 == role).map(|i| i + 1).unwrap_or(0);
        let item = a.item;
        let place = match self.items.get(item).map(|i| i.loc.clone()) {
            Some(ItemLoc::On(o, s, q)) => Some((o, s, q)),
            _ => None,
        };
        let me = p.pos();
        let room = self.person_room(pid);
        let free = |o: u32, s: u8| {
            let ob = self.objects.get(o).unwrap();
            let u = ob.used[s as usize];
            (u == 0 || u == pid) && !ob.broken && (p.slot == Some((o, s)) || self.reachable(d, area, o, s))
        };
        let seats = self.dining_seats(d, lot);
        let mut got: Option<(f32, u32, u8, f32)> = None;
        if let Some(pl) = place {
            if let Some((o, s, _)) = seats.iter().find(|x| x.2.contains(&pl) && free(x.0, x.1)) {
                got = Some((0.0, *o, *s, 1.0));
            }
        }
        if got.is_none() {
            for (o, s, places) in &seats {
                if places.iter().any(|q| self.point_free(q.0, q.1, q.2)) && free(*o, *s) {
                    let ob = self.objects.get(*o).unwrap();
                    let far = ob.pos().dist(me) + if ob.level != p.l { 20.0 } else { 0.0 };
                    if far < 25.0 && got.is_none_or(|g| far < g.0) {
                        got = Some((far, *o, *s, 2.0));
                    }
                }
            }
        }
        if got.is_none() {
            if let Some(c) = self.cache(lot) {
                for o in c.tagged(d.k.tag_seat) {
                    let ob = self.objects.get(*o).unwrap();
                    for s in ob.slot_by(d, "sit") {
                        if free(*o, s as u8) {
                            let far = ob.pos().dist(me) + if self.room_of(lot, ob.level, ob.pos()) != room { 6.0 } else { 0.0 };
                            if far < 18.0 && got.is_none_or(|g| far < g.0) {
                                got = Some((far, *o, s as u8, 3.0));
                            }
                        }
                    }
                }
            }
        }
        let n = got.map(|g| g.3).unwrap_or(0.0);
        if let Some((_, o, s, _)) = got {
            self.reserve(pid, o, s);
            let a = self.pm(pid).action.as_mut().unwrap();
            if let Some(b) = a.roles.get_mut(ix) {
                *b = Bound { obj: o, slot: s };
            }
        }
        self.pm(pid).action.as_mut().unwrap().n = n;
        Flow::Next
    }

    /// One minute of eating or drinking. True when the plate is empty.
    pub fn eat_minute(&mut self, d: &Defs, pid: u32, item: u32) -> bool {
        let Some(i) = self.items.get(item) else { return true };
        let def = d.item(i.def);
        // Company makes a dinner twice as long.
        let feast = self.parties.get(self.p(pid).party).is_some_and(|p| p.state == 1 && self.party_kind(d, p).cook);
        let pace = 1.0 / d.tune("eat_minutes", 14.0) * if feast { 0.5 } else { 1.0 };
        let bite = pace.min(i.left);
        let food = def.tags.contains(&d.k.tag_food);
        if !food && def.gives.is_empty() {
            // An empty plate stays empty, however long one sits over it.
            return true;
        }
        // Food of no recipe is a cake whose candles were interrupted.
        let filling = d.recipes.get(i.recipe.i()).map(|r| r.filling).unwrap_or(if food { 40.0 } else { 0.0 });
        let (quality, recipe, cook) = (i.quality, i.recipe, i.by);
        let foodie = self.p(pid).has(d.trait_("foodie"));
        if filling > 0.0 {
            self.add_need(pid, Need::Food, filling * bite);
            self.add_need(pid, Need::Fun, (quality - 45.0) * 0.06 * bite * if foodie { 2.0 } else { 1.0 });
        }
        for (n, v) in &def.gives {
            self.add_need(pid, *n, v * bite);
        }
        let i = self.items.get_mut(item).unwrap();
        i.left -= bite;
        if i.left > 0.001 {
            return false;
        }
        let name = d.recipes.get(recipe.i()).map(|r| crate::diary::as_dish(&r.name)).unwrap_or_else(|| def.name.to_lowercase());
        if !def.moodlet.is_none() {
            self.buff(d, pid, def.moodlet, 0, &name);
        } else if filling > 0.0 {
            let picky = if foodie { 12.0 } else { 0.0 };
            let b = match quality - picky {
                q if q < 18.0 => "ate_awful",
                q if q < 38.0 => "",
                q if q < 66.0 => "ate_well",
                q if q < 88.0 => "ate_great",
                _ => "ate_masterpiece",
            };
            self.buff(d, pid, d.buff(b), 0, &name);
            // Who cooked it hears how it went down.
            if cook != 0 && cook != pid && self.people.get(cook).is_some_and(|c| !c.dead) && self.p(pid).stage > Stage::Toddler {
                if quality < 24.0 {
                    self.note(d, cook, 2, "ate_mine_badly", pid, &name);
                    self.note(d, pid, 1, "ate_theirs_badly", cook, &name);
                } else if quality > 84.0 && self.p(pid).home == self.p(cook).home {
                    self.note(d, pid, 1, "ate_theirs_well", cook, &name);
                }
            }
        }
        if filling > 0.0 {
            self.party_hit(d, pid, "eat", 1.0);
        }
        // Eating with others is more than eating.
        let room = self.person_room(pid);
        let mates = self
            .others_here(pid)
            .into_iter()
            .filter(|q| self.person_room(*q) == room && self.p(*q).acting() == self.p(pid).acting())
            .count();
        if mates > 0 {
            self.buff(d, pid, d.buff("ate_together"), 0, "");
        }
        match def.leaves {
            Some(k) => {
                self.turn_item(d, item, k);
                // A drink on the go: nobody owns the empty mug any more.
                if let Some(i) = self.items.get_mut(item) {
                    i.recipe = RecipeKey::NONE;
                }
            }
            None => self.remove_item(item),
        }
        true
    }

    /// A quick dish without a stove: straight onto a plate in the hand.
    pub fn meal_make(&mut self, d: &Defs, pid: u32) -> Flow {
        let recipe = self.p(pid).action.as_ref().unwrap().recipe;
        let Some(r) = d.recipes.get(recipe.i()) else { return Flow::Fail("nobody knows the recipe".into()) };
        let lv = self.p(pid).skill(d.skill("cooking")) as f32;
        let q = (36.0 + lv * 4.0 + self.rng.range(-8.0, 10.0)).clamp(5.0, 80.0);
        let id = self.spawn_in_hand(d, pid, r.plate);
        let i = self.items.get_mut(id).unwrap();
        i.quality = q;
        i.recipe = recipe;
        i.claim = pid;
        Flow::Next
    }

    /// Take the best leftovers out of the target fridge.
    pub fn take_leftover(&mut self, d: &Defs, pid: u32) -> Flow {
        let Target::Object(f) = self.p(pid).action.as_ref().unwrap().order.target else { return Flow::Next };
        let best = self
            .items_in(f)
            .filter(|i| (i.claim == 0 || i.claim == pid) && d.item(i.def).tags.contains(&d.k.tag_food))
            .max_by(|a, b| a.quality.total_cmp(&b.quality).then(b.id.cmp(&a.id)))
            .map(|i| i.id);
        let Some(i) = best else { return Flow::Fail("the fridge is empty".into()) };
        self.to_hand(pid, i);
        // Theirs now: nobody else sits down to it or clears it away.
        self.items.get_mut(i).unwrap().claim = pid;
        let a = self.pm(pid).action.as_mut().unwrap();
        a.item = i;
        Flow::Next
    }

    /// Food just put in a fridge keeps longer.
    pub fn chill(&mut self, d: &Defs, pid: u32) -> Flow {
        let item = self.last_item(pid);
        let t = self.tick;
        if let Some(i) = self.items.get_mut(item) {
            let k = d.item(i.def);
            i.claim = 0;
            if k.spoils_cold > 0.0 {
                i.spoils = t + (k.spoils_cold * 600.0) as u32;
            }
        }
        Flow::Next
    }

    /// A free seat beside somebody who is sitting, to talk without looming over them. Result 1 if found.
    pub fn seat_beside(&mut self, d: &Defs, pid: u32, role: &str) -> Flow {
        let a = self.p(pid).action.as_ref().unwrap();
        let ix = d.act(a.order.act).role_list.iter().position(|r| r.0 == role).map(|i| i + 1).unwrap_or(0);
        let Target::Person(q) = a.order.target else { return Flow::Next };
        let area = self.area_of(pid);
        let o = self.p(q);
        let mut got: Option<(f32, u32, u8)> = None;
        if o.posture == Posture::Sit && o.lot == self.p(pid).lot {
            let room = self.person_room(q);
            if let Some(c) = self.cache(o.lot) {
                for s in c.tagged(d.k.tag_seat) {
                    let ob = self.objects.get(*s).unwrap();
                    if ob.level != o.l || self.room_of(o.lot, o.l, ob.pos()) != room {
                        continue;
                    }
                    for k in ob.slot_by(d, "sit") {
                        let at = ob.slot_pos(d, k);
                        let far = at.dist(o.pos());
                        let mine = self.p(pid).slot == Some((*s, k as u8));
                        if far < 2.8 && far > 0.4 && (ob.used[k] == 0 || mine) && got.is_none_or(|g| far < g.0) {
                            if mine || self.reachable(d, area, *s, k as u8) {
                                got = Some((far, *s, k as u8));
                            }
                        }
                    }
                }
            }
        }
        if let Some((_, s, k)) = got {
            self.reserve(pid, s, k);
        }
        let a = self.pm(pid).action.as_mut().unwrap();
        a.n = if got.is_some() { 1.0 } else { 0.0 };
        if let (Some((_, s, k)), Some(b)) = (got, a.roles.get_mut(ix)) {
            *b = Bound { obj: s, slot: k };
        }
        Flow::Next
    }
}
