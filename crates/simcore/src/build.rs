//! Building and buying: validation, cost, undo. Every edit is one command and one undo step.
use crate::defs::*;
use crate::keys::*;
use crate::math::*;
use crate::person::Posture;
use crate::place::*;
use crate::state::World;

/// A lot as it was before an edit.
pub struct Undo {
    lot: Lot,
    objects: Vec<Object>,
    home: u32,
    /// What the edit cost (negative: what it brought in).
    spent: i32,
    /// When it was made: an hour later things count as used.
    t: u32,
    why: String,
    /// Paintings that hung here.
    works: Vec<crate::works::Work>,
}
/// Undo gives everything back for one game hour (any time while the game is paused).
pub const UNDO_TICKS: u32 = 600;

const WALL_COST: i32 = 70;
const UNDO_MAX: usize = 60;

type Built = Result<(i32, Vec<u32>), String>;

/// Do two oriented rectangles overlap (separating axes)?
fn overlap(a: &[V2; 4], b: &[V2; 4]) -> bool {
    for (p, q) in [(a, b), (b, a)] {
        for i in 0..2 {
            let e = p[i + 1] - p[i];
            let n = v2(-e.z, e.x);
            let span = |r: &[V2; 4]| {
                r.iter().map(|v| v.dot(n)).fold((f32::MAX, f32::MIN), |m, v| (m.0.min(v), m.1.max(v)))
            };
            let _ = q;
            let (s, t) = (span(a), span(b));
            if s.1 <= t.0 || t.1 <= s.0 {
                return false;
            }
        }
    }
    true
}

impl World {
    fn before(&self, lot: u32) -> Result<Undo, String> {
        let l = self.lot(lot).ok_or("There is no such lot")?;
        let h = self.home_on(lot);
        Ok(Undo {
            lot: l.clone(),
            objects: self.objects.iter().filter(|o| o.lot == lot).cloned().collect(),
            home: h.map(|h| h.id).unwrap_or(0),
            spent: 0,
            t: self.tick,
            why: String::new(),
            works: self.works.iter().filter(|w| w.object != 0 && self.objects.get(w.object).is_some_and(|o| o.lot == lot)).cloned().collect(),
        })
    }

    /// Run an edit; charge for it or put everything back.
    pub fn edit(&mut self, d: &Defs, lot: u32, why: &str, f: impl FnOnce(&mut World) -> Built) -> Result<Vec<u32>, String> {
        let mut u = self.before(lot)?;
        let faults = self.faults(d, lot);
        let next = self.next_id;
        match f(self) {
            Ok((cost, ids)) => {
                let have = self.homes.get(u.home).map(|h| h.funds).unwrap_or(0);
                if u.home != 0 && cost > have {
                    self.put_back(u);
                    self.next_id = next;
                    self.rebuild_lot(d, lot);
                    return Err(format!("That costs {cost}, and there is only {have}"));
                }
                if u.home != 0 && cost != 0 {
                    self.money(u.home, -cost, why);
                }
                u.spent = cost;
                u.why = why.into();
                self.undo.push(u);
                if self.undo.len() > UNDO_MAX {
                    self.undo.remove(0);
                }
                self.redo.clear();
                self.after_edit(d, lot);
                self.warnings = World::news_of(&faults, self.faults(d, lot));
                Ok(ids)
            }
            Err(e) => {
                // As if nothing had been: things, numbers, and the map of the rooms.
                self.put_back(u);
                self.next_id = next;
                self.rebuild_lot(d, lot);
                Err(e)
            }
        }
    }

    fn put_back(&mut self, u: Undo) {
        let id = u.lot.id;
        // Keep what is happening at objects that exist before and after.
        let now: Vec<Object> = self.objects.iter().filter(|o| o.lot == id).cloned().collect();
        self.objects.0.retain(|o| o.lot != id);
        for mut o in u.objects {
            match now.iter().find(|n| n.id == o.id) {
                Some(n) => {
                    (o.used, o.state, o.dirt, o.wear, o.broken) =
                        (n.used.clone(), n.state.clone(), n.dirt, n.wear, n.broken);
                }
                // Whoever has not moved since still sits there.
                None => {
                    for (i, u) in o.used.iter_mut().enumerate() {
                        let there = self.people.get(*u).is_some_and(|p| p.slot == Some((o.id, i as u8)) || p.action.as_ref().is_some_and(|a| a.roles.iter().any(|b| b.obj == o.id && b.slot == i as u8)));
                        *u = if there { *u } else { 0 };
                    }
                }
            }
            self.objects.insert(o);
        }
        self.lots.insert(u.lot);
        for w in u.works {
            self.works.insert(w);
        }
    }

    /// Something changed on this lot in another way: older edits can no longer be taken back cleanly.
    pub fn forget_edits(&mut self, lot: u32) {
        self.undo.retain(|u| u.lot.id != lot);
        self.redo.retain(|u| u.lot.id != lot);
    }

    /// Steps that can still be taken back, and taken again.
    pub fn undo_steps(&self) -> (usize, usize) {
        let fresh = |l: &[Undo]| l.iter().rev().take_while(|u| self.tick - u.t <= UNDO_TICKS).count();
        (fresh(&self.undo), fresh(&self.redo))
    }

    pub fn step_back(&mut self, d: &Defs, redo: bool) -> Result<(), String> {
        let (past, next) = self.undo_steps();
        if redo && next == 0 || !redo && past == 0 {
            let late = !if redo { self.redo.is_empty() } else { self.undo.is_empty() };
            return Err(if late { "That was too long ago: things have been used since".into() } else if redo { "Nothing to redo".into() } else { "Nothing to undo".into() });
        }
        let list = if redo { &self.redo } else { &self.undo };
        let u = list.last().unwrap();
        let (lot, home, t) = (u.lot.id, u.home, u.t);
        let (gain, why) = (if redo { -u.spent } else { u.spent }, format!("{}: {}", if redo { "again" } else { "undone" }, u.why));
        if self.homes.get(home).is_some_and(|h| h.funds + gain < 0) {
            return Err(format!("That would cost {}, and there is only {}", -gain, self.homes.get(home).unwrap().funds));
        }
        let mut now = self.before(lot)?;
        let u = if redo { self.redo.pop() } else { self.undo.pop() }.unwrap();
        (now.spent, now.t, now.home) = (u.spent, t, home);
        now.why = u.why.clone();
        if gain != 0 {
            self.money(home, gain, &why);
        }
        self.put_back(u);
        if redo {
            self.undo.push(now);
        } else {
            self.redo.push(now);
        }
        self.after_edit(d, lot);
        Ok(())
    }

    /// Rebuild what depends on the lot and get people out of the way of the change.
    pub fn after_edit(&mut self, d: &Defs, lot: u32) {
        self.rev += 1;
        self.rebuild_lot(d, lot);
        // Items on things that are gone.
        let lost: Vec<u32> = self
            .items
            .iter()
            .filter(|i| match i.loc {
                ItemLoc::On(o, _, _) | ItemLoc::In(o) => self.objects.get(o).is_none(),
                _ => false,
            })
            .map(|i| i.id)
            .collect();
        for i in lost {
            self.items.remove(i);
        }
        // Talks and scenes on a floor that is gone end.
        let levels = self.lot(lot).map_or(1, |l| l.levels);
        for c in self.convs.iter().filter(|c| c.lot == lot && c.level >= levels).map(|c| c.id).collect::<Vec<_>>() {
            self.close_conv(d, c);
        }
        for pid in self.people.iter().filter(|p| p.present() && p.carrier == 0).map(|p| p.id).collect::<Vec<_>>() {
            let p = self.p(pid);
            if p.lot != lot {
                // On the way here along a path that the building work has cut.
                if self.way_is_cut(pid, lot) {
                    self.walk_anew(d, pid);
                }
                continue;
            }
            let fell = p.l >= levels;
            if fell && p.pair != 0 {
                self.end_pair(d, p.pair, false);
            }
            let p = self.p(pid);
            let uses_gone = p.action.as_ref().is_some_and(|a| {
                a.roles.iter().any(|b| b.obj != 0 && self.objects.get(b.obj).is_none())
                    || matches!(a.order.target, crate::person::Target::Object(o) if self.objects.get(o).is_none())
            });
            let displaced = p.slot.is_some_and(|(o, s)| {
                self.objects.get(o).is_none_or(|x| x.slot_pos(d, s as usize).dist(p.pos()) > 0.2 && p.posture != Posture::Stand)
            });
            if p.pair == 0 {
                if p.walk.is_some() && !uses_gone && !fell {
                    self.walk_anew(d, pid);
                } else if uses_gone || displaced || fell {
                    self.interrupt(d, pid);
                }
            }
            if displaced {
                let p = self.pm(pid);
                p.slot = None;
                p.posture = Posture::Stand;
                p.shift = None;
            }
            // The floor under them is gone: they find themselves downstairs.
            if fell {
                let p = self.pm(pid);
                (p.l, p.y, p.walk, p.shift, p.slot, p.posture) = (0, 0.0, None, None, None, Posture::Stand);
            }
            let p = self.p(pid);
            if p.posture == Posture::Stand && p.slot.is_none() {
                let (l, at) = (p.l, p.pos());
                let local = self.lot(lot).unwrap().local(at);
                if !self.cache(lot).unwrap().nav.free(l, local) {
                    self.rescue(d, pid);
                    self.count.teleports -= 1; // builders move people; that is not being stuck
                }
            }
            self.mark_id(pid);
        }
        // Nobody goes on along a path that is cut, not even two on the way to each other.
        for pid in self.people.iter().filter(|p| p.walk.is_some()).map(|p| p.id).collect::<Vec<_>>() {
            if !self.way_is_cut(pid, lot) {
                continue;
            }
            if self.p(pid).pair != 0 {
                self.end_pair(d, self.p(pid).pair, false);
            }
            let t = self.tick;
            let p = self.pm(pid);
            p.walk = None;
            p.next = t + 1;
            self.mark_id(pid);
        }
        // Those at work, and the dead, were last seen on a floor that is gone.
        for pid in self.people.iter().filter(|p| !p.present() && p.lot == lot && p.l >= levels).map(|p| p.id).collect::<Vec<_>>() {
            self.pm(pid).l = 0;
            self.mark_id(pid);
        }
        // Whoever is carried goes where the carrier went.
        for pid in self.people.iter().filter(|p| p.carrier != 0 && p.lot == lot).map(|p| p.id).collect::<Vec<_>>() {
            let c = self.p(self.p(pid).carrier);
            let c = (c.x, c.z, c.l, c.y);
            let p = self.pm(pid);
            (p.x, p.z, p.l, p.y) = c;
            self.mark_id(pid);
        }
        for i in self.items.iter_mut() {
            if let ItemLoc::Floor { lot: at, level, .. } = &mut i.loc {
                if *at == lot {
                    *level = (*level).min(levels - 1);
                }
            }
        }
        for g in self.ghosts.iter_mut().filter(|g| g.lot == lot) {
            g.l = g.l.min(levels - 1);
        }
        // Free reservations of people who are no longer there.
        let ids: Vec<u32> = self.objects.iter().filter(|o| o.lot == lot).map(|o| o.id).collect();
        for id in ids {
            for s in 0..self.objects.get(id).unwrap().used.len() {
                let u = self.objects.get(id).unwrap().used[s];
                if u == 0 {
                    continue;
                }
                let q = self.p(u);
                let holds = q.slot == Some((id, s as u8))
                    || q.action.as_ref().is_some_and(|a| a.roles.iter().any(|b| b.obj == id && b.slot == s as u8));
                if !holds {
                    self.objects.get_mut(id).unwrap().used[s] = 0;
                }
            }
        }
    }

    /// Does the rest of somebody's path lead over a floor that is gone or through a new wall of this lot?
    fn way_is_cut(&self, pid: u32, lot: u32) -> bool {
        let (Some(w), Some(c), Some(l)) = (&self.p(pid).walk, self.cache(lot), self.lot(lot)) else { return false };
        let on = |a: &crate::person::Way| a.lot == lot;
        let at = |a: &crate::person::Way| l.local(v2(a.x, a.z));
        let rest = &w.path[w.i.min(w.path.len())..];
        rest.iter().any(|a| on(a) && a.l >= l.levels)
            || rest.windows(2).any(|p| on(&p[0]) && on(&p[1]) && p[0].l == p[1].l && c.nav.crosses_wall(p[0].l, at(&p[0]), at(&p[1])))
            || rest.iter().rev().skip(1).any(|a| on(a) && !c.nav.free(a.l, at(a)))
            || rest.last().is_some_and(|a| on(a) && c.nav.snap(a.l, at(a), 0.6).is_none())
    }

    /// Stop walking, and begin what they were about to do again from here.
    fn walk_anew(&mut self, d: &Defs, pid: u32) {
        let order = self.p(pid).action.as_ref().map(|a| a.order.clone());
        self.interrupt(d, pid);
        if let Some(o) = order {
            let p = self.pm(pid);
            if !p.queue.iter().any(|q| q.id == o.id) {
                p.queue.insert(0, o);
            }
        }
    }

    /// Can this object stand here? Returns the final (x, z, y, parent, point).
    #[allow(clippy::too_many_arguments)]
    pub fn fit(
        &self,
        d: &Defs,
        lot: u32,
        def: ObjKey,
        level: u8,
        x: f32,
        z: f32,
        rot: u8,
        me: u32,
    ) -> Result<(f32, f32, f32, u32, [u8; 2]), String> {
        let l = self.lot(lot).ok_or("There is no such lot")?;
        let o = d.obj(def);
        if level >= l.levels {
            return Err("There is no floor at that height".into());
        }
        let mut t = Object { id: me, def, lot, level, x, z, rot, ..Default::default() };
        match o.place {
            Place::Opening if o.stairs.is_none() => {
                return Err("Doors and windows go into walls: use the opening tool".into());
            }
            Place::Surface => {
                let mut best: Option<(f32, u32, u8, u8, V2, f32)> = None;
                for p in self.objects.iter().filter(|p| p.lot == lot && p.level == level && p.id != me) {
                    let pd = d.obj(p.def);
                    if pd.has(d.tag("crib")) || pd.has(d.tag("garden_bed")) {
                        continue;
                    }
                    for si in 0..pd.surfaces.len() {
                        if matches!(pd.surfaces[si].id.as_str(), "hob" | "basin") {
                            continue;
                        }
                        for pi in 0..pd.surfaces[si].points.len() {
                            let (q, y) = p.surface_point(d, si, pi).unwrap();
                            let far = q.dist(v2(x, z));
                            let mine = self.objects.get(me).is_some_and(|m| m.parent == p.id && m.point == [si as u8, pi as u8]);
                            let clear = mine || self.point_free(p.id, si as u8, pi as u8);
                            if clear && far < 0.6 && best.is_none_or(|b| far < b.0) {
                                best = Some((far, p.id, si as u8, pi as u8, q, y));
                            }
                        }
                    }
                }
                let b = best.ok_or(format!("{} needs a free spot on a table or counter", o.name))?;
                return Ok((b.4.x, b.4.z, b.5, b.1, [b.2, b.3]));
            }
            _ => {}
        }
        // Inside the lot, on a floor.
        let org = l.origin();
        let corners = t.corners(d, 0.03);
        for c in corners {
            let q = c - org;
            if q.x < 0.0 || q.z < 0.0 || q.x > l.w as f32 || q.z > l.d as f32 {
                return Err("That is outside the lot".into());
            }
            if level > 0 && o.stairs.is_none() && l.floor_at(level, q.x as i32, q.z as i32) == 0 {
                return Err("There is no floor under it".into());
            }
        }
        if level == 0 && o.blocks() && l.gates.iter().chain([&l.gate]).any(|g| t.dist_to(d, org + v2(g[0], g[1])) < 0.55) {
            return Err("That would stand in the way in from the street".into());
        }
        let nav = &self.cache(lot).ok_or("There is no such lot")?.nav;
        let mut y = 0.0;
        match o.place {
            Place::Wall => {
                y = o.mount;
                let half = o.half();
                let back = |s: f32| t.at(v2(s, -half.z - 0.02)) - org;
                let mut found = false;
                // Try to snap onto a wall right behind it.
                let centre = back(0.0);
                for w in l.walls.iter().filter(|w| w.l == level) {
                    let along_x = w.dir == 0;
                    if (rot % 4 == 0) != along_x || rot % 2 == 1 {
                        continue;
                    }
                    let gap = if along_x { centre.z - w.z as f32 } else { centre.x - w.x as f32 };
                    let (a, b) = if along_x { (w.x as f32, centre.x) } else { (w.z as f32, centre.z) };
                    if gap.abs() < 0.35 && b >= a && b <= a + 1.0 {
                        let f = forward(t.yaw());
                        // Rest against the wall's face, 5 cm off its middle.
                        let move_by = if along_x { -gap + f.z * 0.05 } else { -gap + f.x * 0.05 };
                        if along_x {
                            t.z += move_by;
                        } else {
                            t.x += move_by;
                        }
                        found = true;
                        break;
                    }
                }
                if !found {
                    return Err(format!("{} has to hang on a wall", o.name));
                }
                for s in [-half.x + 0.05, 0.0, half.x - 0.05] {
                    let q = t.at(v2(s, -half.z - 0.05)) - org;
                    let ok = l.walls.iter().any(|w| {
                        let (a, b) = w.ends();
                        let covers_window = w.open.is_some() && !o.has(d.tag("curtains"));
                        w.l == level && !covers_window && crate::nav::seg_dist(q, a, b) < 0.12
                    });
                    if !ok {
                        return Err("There is not enough wall behind it".into());
                    }
                }
                for p in self.objects.iter().filter(|p| p.lot == lot && p.level == level && p.id != me) {
                    let pd = d.obj(p.def);
                    let above = |a: f32, ah: f32, b: f32, bh: f32| a < b + bh && b < a + ah;
                    if pd.place == Place::Wall
                        && above(y, o.size[1], p.y, pd.size[1])
                        && overlap(&t.corners(d, 0.01), &p.corners(d, 0.01))
                    {
                        return Err(format!("{} is in the way", pd.name));
                    }
                }
            }
            Place::Ceiling => y = STOREY,
            Place::Rug => {}
            _ => {
                for i in 0..4 {
                    let (a, b) = (corners[i] - org, corners[(i + 1) % 4] - org);
                    if self.wall_hits(lot, level, a, b) || nav.crosses_wall(level, t.pos() - org, a) {
                        return Err("A wall is in the way".into());
                    }
                }
                let levels: Vec<u8> = if o.stairs.is_some() { vec![level, level + 1] } else { vec![level] };
                for p in self.objects.iter().filter(|p| p.lot == lot && p.id != me && p.parent == 0) {
                    let pd = d.obj(p.def);
                    let there = levels.contains(&p.level) || (pd.stairs.is_some() && levels.contains(&(p.level + 1)));
                    if !there || !(pd.blocks() || pd.stairs.is_some()) {
                        continue;
                    }
                    // Chairs may be pushed a little under tables.
                    let tuck = |a: &ObjectDef, b: &ObjectDef| a.scoot > 0.0 && b.has(d.k.tag_table) || a.scoot > 0.0 && b.has(d.tag("desk")) || a.scoot > 0.0 && b.has(d.tag("table"));
                    let slack = if tuck(o, pd) || tuck(pd, o) { 0.14 } else { 0.03 };
                    if overlap(&t.corners(d, slack), &p.corners(d, 0.03)) {
                        return Err(format!("{} is in the way", pd.name));
                    }
                }
            }
        }
        Ok((t.x, t.z, y, 0, [0, 0]))
    }

    fn wall_hits(&self, lot: u32, level: u8, a: V2, b: V2) -> bool {
        // Walls and doors both count: furniture may not stand in a doorway.
        let Some(l) = self.lot(lot) else { return false };
        let n = (a.dist(b) / 0.1) as usize + 1;
        l.walls.iter().filter(|w| w.l == level).any(|w| {
            let (p, q) = w.ends();
            (0..=n).any(|i| crate::nav::seg_dist(a.lerp(b, i as f32 / n as f32), p, q) < 0.02)
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn place(&mut self, d: &Defs, lot: u32, def: ObjKey, level: u8, x: f32, z: f32, rot: u8, swatch: &str) -> Built {
        let o = d.obj(def);
        let (x, z, y, parent, point) = self.fit(d, lot, def, level, x, z, rot, 0)?;
        let id = self.new_id();
        let sw = if o.swatches.iter().any(|s| s == swatch) { swatch.to_string() } else { o.swatches[0].clone() };
        self.objects.insert(Object {
            id,
            def,
            lot,
            level,
            x,
            z,
            y,
            rot: rot % 8,
            swatch: sw,
            parent,
            point,
            used: vec![0; o.slots.len()],
            ..Default::default()
        });
        Ok((o.price, vec![id]))
    }

    pub fn move_object(&mut self, d: &Defs, id: u32, level: u8, x: f32, z: f32, rot: u8) -> Built {
        let o = self.objects.get(id).ok_or("There is no such object")?.clone();
        let (nx, nz, y, parent, point) = self.fit(d, o.lot, o.def, level, x, z, rot, id)?;
        // Small things on top ride along.
        let riders: Vec<u32> = self.objects.iter().filter(|r| r.parent == id).map(|r| r.id).collect();
        let m = self.objects.get_mut(id).unwrap();
        (m.x, m.z, m.y, m.level, m.rot, m.parent, m.point) = (nx, nz, y, level, rot % 8, parent, point);
        let turn = (rot % 8 + 8 - o.rot) % 8;
        for r in riders {
            let pt = self.objects.get(r).unwrap().point;
            let (q, qy) = self.objects.get(id).unwrap().surface_point(d, pt[0] as usize, pt[1] as usize).unwrap();
            let m = self.objects.get_mut(r).unwrap();
            (m.x, m.z, m.y, m.level, m.rot) = (q.x, q.z, qy, level, (m.rot + turn) % 8);
        }
        Ok((0, vec![id]))
    }

    pub fn sell_price(&self, d: &Defs, o: &Object) -> i32 {
        if let Some(w) = self.works.iter().find(|w| w.object == o.id && o.id != 0) {
            return self.work_price(w);
        }
        let worn = 1.0 - (o.wear.max(0.0) / 600.0).min(0.5) - if o.broken { 0.25 } else { 0.0 };
        (d.obj(o.def).price as f32 * 0.85 * worn) as i32
    }

    pub fn sell(&mut self, d: &Defs, id: u32) -> Built {
        let mut back = 0;
        let mut gone = vec![id];
        gone.extend(self.objects.iter().filter(|r| r.parent == id).map(|r| r.id));
        for g in &gone {
            let o = self.objects.get(*g).ok_or("There is no such object")?;
            back += self.sell_price(d, o);
        }
        for g in &gone {
            self.objects.remove(*g);
            // A picture is sold once: the work goes with it.
            if let Some(w) = self.works.iter_mut().find(|w| w.object == *g) {
                let pay = if *g == id { back } else { 0 };
                (w.fate, w.object, w.earned) = (crate::works::Fate::Sold, 0, w.earned + pay);
            }
        }
        Ok((-back, gone))
    }

    pub fn recolour(&mut self, d: &Defs, id: u32, swatch: &str) -> Built {
        let o = self.objects.get_mut(id).ok_or("There is no such object")?;
        let def = d.obj(o.def);
        if !def.swatches.iter().any(|s| s == swatch) {
            return Err(format!("{} comes in {}", def.name, def.swatches.join(", ")));
        }
        o.swatch = swatch.into();
        Ok((0, vec![id]))
    }

    /// Edges of a straight run between two grid corners.
    fn edges(&self, lot: u32, from: [i32; 2], to: [i32; 2]) -> Result<Vec<(u8, u16, u16)>, String> {
        let l = self.lot(lot).ok_or("There is no such lot")?;
        let ok = |p: [i32; 2]| p[0] >= 0 && p[1] >= 0 && p[0] <= l.w as i32 && p[1] <= l.d as i32;
        if !ok(from) || !ok(to) {
            return Err("That is outside the lot".into());
        }
        if from[0] != to[0] && from[1] != to[1] {
            return Err("Walls run along the grid".into());
        }
        if from == to {
            return Err("A wall needs some length".into());
        }
        Ok(if from[1] == to[1] {
            (from[0].min(to[0])..from[0].max(to[0])).map(|x| (0, x as u16, from[1] as u16)).collect()
        } else {
            (from[1].min(to[1])..from[1].max(to[1])).map(|z| (1, from[0] as u16, z as u16)).collect()
        })
    }

    pub fn build_wall(&mut self, d: &Defs, lot: u32, level: u8, from: [i32; 2], to: [i32; 2], paint: [SurfKey; 2]) -> Built {
        let edges = self.edges(lot, from, to)?;
        let l = self.lot(lot).unwrap();
        if level >= l.levels {
            return Err("There is no floor at that height".into());
        }
        let org = l.origin();
        let mut cost = 0;
        for (dir, x, z) in edges {
            if self.lot(lot).unwrap().wall(level, dir, x, z).is_some() {
                continue;
            }
            let w = Wall { l: level, dir, x, z, paint, open: None };
            let (a, b) = w.ends();
            for o in self.objects.iter().filter(|o| o.lot == lot && o.level == level) {
                let def = d.obj(o.def);
                if (def.blocks() || def.stairs.is_some())
                    && (0..=10).any(|i| o.dist_to(d, a.lerp(b, i as f32 / 10.0) + org) <= 0.0 && o.half_hit(d, a.lerp(b, i as f32 / 10.0) + org))
                {
                    return Err(format!("{} is in the way", def.name));
                }
            }
            self.lots.get_mut(lot).unwrap().put_wall(w);
            cost += WALL_COST;
        }
        Ok((cost, vec![]))
    }

    pub fn unbuild_wall(&mut self, d: &Defs, lot: u32, level: u8, from: [i32; 2], to: [i32; 2]) -> Built {
        let edges = self.edges(lot, from, to)?;
        let mut back = 0;
        let mut any = false;
        for (dir, x, z) in edges {
            let l = self.lots.get_mut(lot).unwrap();
            if let Ok(i) = l.wall_ix(level, dir, x, z) {
                let w = l.walls.remove(i);
                back += WALL_COST / 2 + w.open.map(|o| d.obj(o.def).price * 8 / 10).unwrap_or(0);
                any = true;
            }
        }
        if !any {
            return Err("There is no wall there".into());
        }
        back += self.drop_hangings(d, lot);
        Ok((-back, vec![]))
    }

    /// Sell pictures and shelves that lost their wall.
    fn drop_hangings(&mut self, d: &Defs, lot: u32) -> i32 {
        let mut back = 0;
        let list: Vec<u32> =
            self.objects.iter().filter(|o| o.lot == lot && d.obj(o.def).place == Place::Wall).map(|o| o.id).collect();
        for id in list {
            let o = self.objects.get(id).unwrap();
            let l = self.lot(lot).unwrap();
            let q = o.at(v2(0.0, -d.obj(o.def).half().z - 0.05)) - l.origin();
            let holds = l.walls.iter().any(|w| {
                let (a, b) = w.ends();
                w.l == o.level && crate::nav::seg_dist(q, a, b) < 0.15
            });
            if !holds {
                let price = self.sell_price(d, o);
                back += price;
                self.objects.remove(id);
                if let Some(w) = self.works.iter_mut().find(|w| w.object == id) {
                    (w.fate, w.object, w.earned) = (crate::works::Fate::Sold, 0, w.earned + price);
                }
            }
        }
        back
    }

    #[allow(clippy::too_many_arguments)]
    pub fn build_room(
        &mut self,
        d: &Defs,
        lot: u32,
        level: u8,
        rect: [i32; 4],
        paint: [SurfKey; 2],
        floor: SurfKey,
    ) -> Built {
        let [x, z, w, dd] = rect;
        if w < 1 || dd < 1 {
            return Err("A room needs some width".into());
        }
        let mut cost = 0;
        let flip = [paint[1], paint[0]];
        // Paint pairs are (smaller side, larger side): inside is the larger side on the near walls.
        cost += self.build_wall(d, lot, level, [x, z], [x + w, z], paint)?.0;
        cost += self.build_wall(d, lot, level, [x, z + dd], [x + w, z + dd], flip)?.0;
        cost += self.build_wall(d, lot, level, [x, z], [x, z + dd], paint)?.0;
        cost += self.build_wall(d, lot, level, [x + w, z], [x + w, z + dd], flip)?.0;
        if !floor.is_none() {
            cost += self.lay_floor(d, lot, level, rect, floor)?.0;
        }
        Ok((cost, vec![]))
    }

    pub fn open_wall(&mut self, d: &Defs, lot: u32, level: u8, at: [i32; 2], dir: u8, def: ObjKey, swatch: &str) -> Built {
        let o = d.obj(def);
        if o.place != Place::Opening || o.stairs.is_some() {
            return Err(format!("{} does not go into a wall", o.name));
        }
        let l = self.lots.get_mut(lot).ok_or("There is no such lot")?;
        let i = l.wall_ix(level, dir, at[0] as u16, at[1] as u16).map_err(|_| "There is no wall there")?;
        let old = l.walls[i].open.as_ref().map(|o| d.obj(o.def).price * 8 / 10).unwrap_or(0);
        let sw = if o.swatches.iter().any(|s| s == swatch) { swatch.to_string() } else { o.swatches[0].clone() };
        l.walls[i].open = Some(Opening { def, swatch: sw, flip: false });
        Ok((o.price - old, vec![]))
    }

    pub fn close_wall(&mut self, d: &Defs, lot: u32, level: u8, at: [i32; 2], dir: u8) -> Built {
        let l = self.lots.get_mut(lot).ok_or("There is no such lot")?;
        let i = l.wall_ix(level, dir, at[0] as u16, at[1] as u16).map_err(|_| "There is no wall there")?;
        let o = l.walls[i].open.take().ok_or("There is no door or window there")?;
        Ok((-(d.obj(o.def).price * 8 / 10), vec![]))
    }

    pub fn lay_floor(&mut self, d: &Defs, lot: u32, level: u8, rect: [i32; 4], mat: SurfKey) -> Built {
        let l = self.lots.get_mut(lot).ok_or("There is no such lot")?;
        if level >= l.levels {
            return Err("There is no floor at that height".into());
        }
        let [x, z, w, dd] = rect;
        if x < 0 || z < 0 || w < 1 || dd < 1 || x + w > l.w as i32 || z + dd > l.d as i32 {
            return Err("That is outside the lot".into());
        }
        let price = match d.surfaces.get(mat.i()) {
            Some(s) if s.kind != "floor" => return Err(format!("{} is for walls", s.name)),
            Some(s) => s.price,
            None => 0,
        };
        let ix = if mat.is_none() { 0 } else { l.palette_ix(mat) };
        let width = l.w as i32;
        let mut cost = 0;
        for tz in z..z + dd {
            for tx in x..x + w {
                let f = &mut l.floors[level as usize][(tz * width + tx) as usize];
                if *f != ix {
                    *f = ix;
                    cost += price;
                }
            }
        }
        Ok((cost, vec![]))
    }

    /// Paint one side of the walls of a run, or every wall face looking into a room.
    pub fn paint_run(&mut self, d: &Defs, lot: u32, level: u8, from: [i32; 2], to: [i32; 2], side: usize, mat: SurfKey) -> Built {
        let price = self.wall_paint(d, mat)?;
        let mut cost = 0;
        for (dir, x, z) in self.edges(lot, from, to)? {
            let l = self.lots.get_mut(lot).unwrap();
            if let Ok(i) = l.wall_ix(level, dir, x, z) {
                if l.walls[i].paint[side.min(1)] != mat {
                    l.walls[i].paint[side.min(1)] = mat;
                    cost += price;
                }
            }
        }
        Ok((cost, vec![]))
    }

    pub fn paint_room(&mut self, d: &Defs, lot: u32, level: u8, at: [i32; 2], mat: SurfKey) -> Built {
        let price = self.wall_paint(d, mat)?;
        let c = self.cache(lot).ok_or("There is no such lot")?;
        let room = c.room_at(level, v2(at[0] as f32 + 0.5, at[1] as f32 + 0.5));
        if room == 0 {
            return Err("There is no room there".into());
        }
        let l = self.lot(lot).unwrap();
        let mut faces = vec![];
        for (i, w) in l.walls.iter().enumerate().filter(|(_, w)| w.l == level) {
            let m = w.mid();
            let off = if w.dir == 0 { v2(0.0, 0.5) } else { v2(0.5, 0.0) };
            for (side, q) in [(0, m - off), (1, m + off)] {
                if c.room_at(level, q) == room {
                    faces.push((i, side));
                }
            }
        }
        let l = self.lots.get_mut(lot).unwrap();
        let mut cost = 0;
        for (i, s) in faces {
            if l.walls[i].paint[s] != mat {
                l.walls[i].paint[s] = mat;
                cost += price;
            }
        }
        Ok((cost, vec![]))
    }

    fn wall_paint(&self, d: &Defs, mat: SurfKey) -> Result<i32, String> {
        match d.surfaces.get(mat.i()) {
            Some(s) if s.kind == "wall" => Ok(s.price),
            Some(s) => Err(format!("{} is for floors", s.name)),
            None => Err("There is no such paint".into()),
        }
    }

    pub fn set_levels(&mut self, lot: u32, levels: u8) -> Built {
        let l = self.lots.get_mut(lot).ok_or("There is no such lot")?;
        if !(1..=2).contains(&levels) {
            return Err("One or two storeys".into());
        }
        if levels < l.levels && (l.walls.iter().any(|w| w.l >= levels) || l.floors[1].iter().any(|f| *f != 0)) {
            return Err("Clear the upper floor first".into());
        }
        l.levels = levels;
        l.floors.resize(levels as usize, vec![0; l.w as usize * l.d as usize]);
        Ok((0, vec![]))
    }
}

impl Object {
    /// Strictly inside the footprint (touching an edge is fine).
    fn half_hit(&self, d: &Defs, p: V2) -> bool {
        let h = d.obj(self.def).half();
        let q = unrotate(self.rot, p - self.pos());
        q.x.abs() < h.x - 0.05 && q.z.abs() < h.z - 0.05
    }
}
