//! Which interactions can be started, and finding the objects and slots they need.
use crate::defs::*;
use crate::keys::*;
use crate::math::*;
use crate::person::*;
use crate::place::{ItemLoc, Object};
use crate::state::{Bond, World};

fn stat_of(s: &Stats, name: &str) -> f32 {
    match name {
        "comfort" => s.comfort,
        "decor" => s.decor,
        "reliability" => s.reliability,
        "energy" => s.energy,
        "fun" => s.fun,
        "skill" => s.skill,
        "food" => s.food,
        "cook" => s.cook,
        "clean" => s.clean,
        _ => 0.0,
    }
}

impl World {
    /// Value (0..10) of an object's stat; 5 when it has none.
    pub fn stat(&self, d: &Defs, obj: u32, name: &str) -> f32 {
        if name.is_empty() {
            return 5.0;
        }
        self.objects.get(obj).map(|o| stat_of(&d.obj(o.def).stats, name) + self.upgrades(d, o).map(|u| u.stat).sum::<f32>()).unwrap_or(5.0)
    }

    /// Does this object work for ordinary use? Otherwise why not.
    pub fn usable(&self, d: &Defs, o: &Object) -> Result<(), String> {
        let def = d.obj(o.def);
        if o.broken {
            return Err("It is broken".into());
        }
        if o.fire > 0.0 {
            return Err("It is on fire".into());
        }
        if let Some(h) = self.home_on(o.lot) {
            if !h.power && (def.has(d.k.tag_electric) || def.has(d.k.tag_appliance)) {
                return Err("The power is off until the bills are paid".into());
            }
            if !h.water && def.has(d.k.tag_plumbing) {
                return Err("The water is off until the bills are paid".into());
            }
        }
        Ok(())
    }

    /// The slot an interaction wants on its target object: found by looking at its first walking step.
    pub fn target_want(it: &InteractionDef) -> Option<&str> {
        it.ops.iter().find_map(|o| match o {
            Op::Goto { role: 0, slot } if slot != "near" => Some(slot.as_str()),
            _ => None,
        })
    }

    /// Everything but the search for role objects. Cheap; used by the wits.
    pub fn allowed(&self, d: &Defs, pid: u32, act: ActKey, t: Target) -> Result<(), String> {
        let it = d.act(act);
        let p = self.p(pid);
        if p.dead || p.out {
            return Err(format!("{} is away", p.first));
        }
        if !it.ages.contains(&p.stage) {
            return Err(if p.stage < it.ages.iter().copied().min().unwrap_or_default() {
                format!("{} is too young", p.first)
            } else {
                format!("{} is too old for that", p.first)
            });
        }
        match t {
            Target::Object(o) => {
                let o = self.objects.get(o).ok_or("It is gone")?;
                let def = d.obj(o.def);
                let small = p.stage <= Stage::Child;
                if def.has(d.k.tag_child_only) && !small && it.activity != d.activity("clean") {
                    return Err("Built for somebody much smaller".into());
                }
                if !it.anyway {
                    match self.usable(d, o) {
                        Err(why) if it.cold && why.starts_with("The power") => {}
                        r => r?,
                    }
                }
                self.may_use(d, pid, o)?;
                if let Some(want) = World::target_want(it) {
                    let mine = p.slot.map(|s| s.0) == Some(o.id);
                    let slots = o.slot_by(d, want);
                    if slots.is_empty() || (!mine && slots.iter().all(|s| o.used[*s] != 0 && o.used[*s] != pid)) {
                        return Err(self.busy_text(d, o));
                    }
                }
                if it.private {
                    if let Some(q) = self.intruder(d, pid, o) {
                        return Err(format!("{} is in there", self.p(q).first));
                    }
                }
            }
            Target::Item(i) => {
                let i = self.items.get(i).ok_or("It is gone")?;
                if i.claim != 0 && i.claim != pid {
                    return Err("Somebody else has it".into());
                }
                if let ItemLoc::Hand(h) = i.loc {
                    if h != pid {
                        return Err("Somebody else has it".into());
                    }
                }
            }
            Target::Person(q) => {
                let q = self.people.get(q).ok_or("Nobody there")?;
                if q.id == pid {
                    return Err("That is themselves".into());
                }
                if q.dead {
                    return Err(format!("{} has passed on", q.first));
                }
                if q.out {
                    return Err(format!("{} is not here", q.first));
                }
                if q.carrier != 0 && q.carrier != pid && self.is_care(d, act) {
                    return Err(format!("{} is holding {}", self.p(q.carrier).first, q.first));
                }
                if it.id == "put_to_bed" && q.carrier == 0 && q.slot.is_some() && q.posture == Posture::Lie {
                    return Err(format!("{} is in bed", q.first));
                }
            }
            Target::None => {}
        }
        match self.unmet(d, pid, t, &it.when) {
            Some(why) => Err(why),
            None => Ok(()),
        }
    }

    /// Only somebody else's turn stands in the way: an order may wait for that.
    pub fn just_taken(why: &str) -> bool {
        why.ends_with(" is using it")
    }

    fn busy_text(&self, d: &Defs, o: &Object) -> String {
        let _ = d;
        match o.used.iter().find(|u| **u != 0) {
            Some(u) => format!("{} is using it", self.people.get(*u).map(|p| p.first.as_str()).unwrap_or("Somebody")),
            None => "There is no place at it".into(),
        }
    }

    /// Somebody whose privacy a visit to this object would spoil.
    pub fn intruder(&self, d: &Defs, pid: u32, o: &Object) -> Option<u32> {
        let room = self.room_of(o.lot, o.level, o.pos());
        if self.outside(o.lot, room) {
            return None;
        }
        self.people
            .iter()
            .filter(|q| q.id != pid && q.present() && q.lot == o.lot)
            .find(|q| {
                let Some(a) = &q.action else { return false };
                if !d.act(a.order.act).private {
                    return false;
                }
                let target_room = match a.order.target {
                    Target::Object(t) => self.objects.get(t).map(|t| self.room_of(t.lot, t.level, t.pos())),
                    _ => None,
                };
                target_room == Some(room) && !self.close_enough(pid, q.id)
            })
            .map(|q| q.id)
    }
    /// Partners, and parents with small children, do not mind each other.
    pub fn close_enough(&self, a: u32, b: u32) -> bool {
        let bond = self.rel(a, b).map(|r| r.bond).unwrap_or_default();
        let kid = self.p(a).stage <= Stage::Toddler || self.p(b).stage <= Stage::Toddler;
        matches!(bond, Bond::Dating | Bond::Engaged | Bond::Married) || (kid && self.p(a).home == self.p(b).home)
    }

    /// Can it be started now? `allowed` plus reachable slots for the target and every needed role.
    pub fn available(&self, d: &Defs, pid: u32, act: ActKey, t: Target) -> Result<Vec<Bound>, String> {
        self.allowed(d, pid, act, t)?;
        self.find_roles(d, pid, act, t)
    }

    /// Pick the target slot and role objects; index 0 is the target.
    pub fn find_roles(&self, d: &Defs, pid: u32, act: ActKey, t: Target) -> Result<Vec<Bound>, String> {
        let it = d.act(act);
        let p = self.p(pid);
        let area = self.area_of(pid);
        let mut out = vec![];
        let mut anchor: Option<(u32, u8, V2)> = None;
        match t {
            Target::Object(id) => {
                let o = self.objects.get(id).ok_or("It is gone")?;
                anchor = Some((o.lot, o.level, o.pos()));
                let mut b = Bound { obj: id, slot: 255 };
                if let Some(want) = World::target_want(it) {
                    let same_lot = o.lot == p.lot;
                    let slot = o
                        .slot_by(d, want)
                        .into_iter()
                        .filter(|s| o.used[*s] == 0 || o.used[*s] == pid)
                        .filter(|s| p.slot == Some((id, *s as u8)) || !same_lot || self.reachable(d, area, id, *s as u8))
                        .min_by(|a, b| o.slot_pos(d, *a).dist2(p.pos()).total_cmp(&o.slot_pos(d, *b).dist2(p.pos())))
                        .ok_or("There is no way to get to it")?;
                    b.slot = slot as u8;
                }
                out.push(b);
            }
            Target::Item(i) => {
                out.push(Bound { obj: 0, slot: 255 });
                if let Some(i) = self.items.get(i) {
                    anchor = self.item_place(d, i).map(|x| (x.0, x.1, x.2));
                }
            }
            _ => out.push(Bound { obj: 0, slot: 255 }),
        }
        let anchor = anchor.unwrap_or((p.lot, p.l, p.pos()));
        for (name, r) in &it.role_list {
            if r.later {
                out.push(Bound { obj: 0, slot: 255 });
                continue;
            }
            match self.find_role(d, pid, area, r, anchor, &out) {
                Some(b) => out.push(b),
                None if r.optional => out.push(Bound { obj: 0, slot: 255 }),
                None => {
                    let what = r.tag.list().first().map(|t| t.name(&d.names).replace('_', " ")).unwrap_or(name.clone());
                    return Err(format!("Needs a free {what} nearby"));
                }
            }
        }
        Ok(out)
    }

    fn find_role(
        &self,
        d: &Defs,
        pid: u32,
        area: u16,
        r: &RoleDef,
        anchor: (u32, u8, V2),
        taken: &[Bound],
    ) -> Option<Bound> {
        let c = self.cache(anchor.0)?;
        let far = if r.within > 0.0 { r.within } else { 40.0 };
        let mut best: Option<(f32, Bound)> = None;
        for t in r.tag.list() {
            for id in c.tagged(t) {
                let o = self.objects.get(*id)?;
                let dist = o.dist_to(d, anchor.2) + if o.level != anchor.1 { 8.0 } else { 0.0 };
                if dist > far || taken.iter().any(|b| b.obj == *id && b.slot != 255) || self.usable(d, o).is_err() {
                    continue;
                }
                if r.surface && self.free_point(d, *id, "").is_none() {
                    continue;
                }
                let mut score = dist - stat_of(&d.obj(o.def).stats, &r.best) * 0.35;
                if r.slot.is_empty() {
                    if best.is_none_or(|b| score < b.0) {
                        best = Some((score, Bound { obj: *id, slot: 255 }));
                    }
                    continue;
                }
                for s in o.slot_by(d, &r.slot) {
                    if o.used[s] != 0 && o.used[s] != pid {
                        continue;
                    }
                    if r.facing {
                        let to = (anchor.2 - o.slot_pos(d, s)).norm();
                        let f = forward(o.slot_yaw(d, s)).dot(to);
                        if f < 0.55 || self.wall_between(o.lot, o.level, o.slot_pos(d, s), anchor.2) {
                            continue;
                        }
                        score += (1.0 - f) * 2.0;
                    }
                    if r.table && self.table_front(d, *id, s as u8).is_none() {
                        continue;
                    }
                    let in_it = self.p(pid).slot == Some((*id, s as u8));
                    let sc = score + o.slot_pos(d, s).dist(anchor.2) * 0.2 - if in_it { 4.0 } else { 0.0 };
                    if best.is_none_or(|b| sc < b.0) && (in_it || self.reachable(d, area, *id, s as u8)) {
                        best = Some((sc, Bound { obj: *id, slot: s as u8 }));
                    }
                }
            }
        }
        best.map(|b| b.1)
    }

    pub fn wall_between(&self, lot: u32, l: u8, a: V2, b: V2) -> bool {
        match (self.cache(lot), self.lot(lot)) {
            (Some(c), Some(lo)) => {
                // Stop just short of b: wall-mounted things sit on the wall line itself.
                let v = b - a;
                let len = v.len();
                let end = if len > 0.4 { a + v * ((len - 0.3) / len) } else { a };
                c.nav.crosses_wall(l, lo.local(a), lo.local(end))
            }
            _ => false,
        }
    }

    /// First free point on a surface (any surface when `name` is empty).
    pub fn free_point(&self, d: &Defs, obj: u32, name: &str) -> Option<(u8, u8)> {
        let o = self.objects.get(obj)?;
        for (si, s) in d.obj(o.def).surfaces.iter().enumerate() {
            if !name.is_empty() && s.id != name {
                continue;
            }
            for pi in 0..s.points.len() {
                if self.point_free(obj, si as u8, pi as u8) {
                    return Some((si as u8, pi as u8));
                }
            }
        }
        None
    }

    /// The free table place in front of a seat: table, surface, point.
    pub fn table_front(&self, d: &Defs, seat: u32, slot: u8) -> Option<(u32, u8, u8)> {
        self.table_places(d, seat, slot).into_iter().find(|(t, s, p)| self.point_free(*t, *s, *p))
    }

    /// Table places within easy reach of a seat, best first.
    pub fn table_places(&self, d: &Defs, seat: u32, slot: u8) -> Vec<(u32, u8, u8)> {
        let Some(o) = self.objects.get(seat) else { return vec![] };
        let Some(c) = self.cache(o.lot) else { return vec![] };
        let hip = o.slot_pos(d, slot as usize);
        let f = forward(o.slot_yaw(d, slot as usize));
        let mut l: Vec<(f32, (u32, u8, u8))> = vec![];
        for t in c.tagged(d.k.tag_table) {
            let Some(tb) = self.objects.get(*t) else { continue };
            if tb.level != o.level || tb.dist_to(d, hip) > 0.8 {
                continue;
            }
            for (si, s) in d.obj(tb.def).surfaces.iter().enumerate() {
                for pi in 0..s.points.len() {
                    let Some((q, _)) = tb.surface_point(d, si, pi) else { continue };
                    let v = q - hip;
                    let along = v.dot(f);
                    let side = (v - f * along).len();
                    if (0.2..0.85).contains(&along) && side < 0.3 {
                        l.push((side + (along - 0.45).abs(), (*t, si as u8, pi as u8)));
                    }
                }
            }
        }
        l.sort_by(|a, b| a.0.total_cmp(&b.0));
        l.into_iter().map(|x| x.1).collect()
    }

    /// Every seat at a dining table with its places.
    pub fn dining_seats(&self, d: &Defs, lot: u32) -> Vec<(u32, u8, Vec<(u32, u8, u8)>)> {
        let Some(c) = self.cache(lot) else { return vec![] };
        let mut out = vec![];
        for s in c.tagged(d.k.tag_seat) {
            let Some(o) = self.objects.get(*s) else { continue };
            for i in o.slot_by(d, "sit") {
                let t = self.table_places(d, *s, i as u8);
                if !t.is_empty() {
                    out.push((*s, i as u8, t));
                }
            }
        }
        out
    }
}
