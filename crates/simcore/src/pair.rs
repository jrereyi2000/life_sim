//! Two-person scenes: both walk to their marks, then one start tick drives both clips.
use crate::defs::*;
use crate::math::*;
use crate::person::*;
use crate::place::ItemLoc;
use crate::state::*;
use serde_json::json;

impl World {
    /// Set up a scene between two standing people. False if there is no room.
    pub fn begin_pair(&mut self, d: &Defs, conv: u32, a: u32, b: u32, base: &str) -> bool {
        let (ka, kb) = (d.anim(&format!("{base}_a")), d.anim(&format!("{base}_b")));
        if ka.is_none() || kb.is_none() {
            return false;
        }
        let dist = d.anims[ka.i()].distance.max(0.3);
        let (pa, pb) = (self.p(a), self.p(b));
        if pa.lot != pb.lot || pa.l != pb.l || pa.pair != 0 || pb.pair != 0 {
            return false;
        }
        let (lot, l) = (pa.lot, pa.l);
        let (qa, qb) = (pa.pos(), pb.pos());
        let line = yaw_of(qb - qa);
        let mid = qa.lerp(qb, 0.5);
        let mut found = None;
        'search: for shift in [0.0f32, 0.35, 0.7] {
            for k in 0..8 {
                let turn = [0.0, 0.4, -0.4, 0.8, -0.8, 1.57, -1.57, 3.14][k];
                let c = mid + forward(line + turn) * shift;
                let yaw = wrap(line + if shift == 0.0 { turn } else { 0.0 });
                let f = forward(yaw) * (dist / 2.0);
                if self.mark_ok(lot, l, c - f, a, b) && self.mark_ok(lot, l, c + f, a, b) {
                    found = Some((c, yaw));
                    break 'search;
                }
            }
        }
        let Some((c, yaw)) = found else { return false };
        let id = self.new_id();
        let looped = d.anims[ka.i()].looped;
        let dur = d.anim_ticks(ka) * if looped { 4 } else { 1 };
        self.pairs.insert(Pair {
            id,
            a,
            b,
            anim: [ka, kb],
            x: c.x,
            z: c.z,
            yaw,
            dist,
            begun: self.tick,
            t0: 0,
            dur,
            conv,
        });
        self.count.pairs += 1;
        let f = forward(yaw) * (dist / 2.0);
        let t = self.tick;
        for (q, at) in [(a, c - f), (b, c + f)] {
            let p = self.pm(q);
            p.pair = id;
            p.up = None;
            p.walk = Some(Walk {
                path: vec![Way { x: at.x, z: at.z, l, lot }],
                i: 0,
                speed: 1.1,
                squeeze: t + 200,
                ..Default::default()
            });
            self.mark_id(q);
        }
        true
    }

    fn mark_ok(&self, lot: u32, l: u8, p: V2, a: u32, b: u32) -> bool {
        let (Some(c), Some(lo)) = (self.cache(lot), self.lot(lot)) else { return false };
        c.nav.free(l, p - lo.origin())
            && !self
                .spots
                .iter()
                .any(|s| s.here && s.id != a && s.id != b && s.lot == lot && s.l == l && s.p.dist2(p) < 0.2)
    }

    pub fn pair_tick(&mut self, d: &Defs, id: u32) {
        let t = self.tick;
        let Some(q) = self.pairs.get(id).cloned() else { return };
        if q.t0 == 0 {
            let ready = |w: &World, x: u32| w.p(x).walk.is_none() && w.p(x).shift.is_none();
            if ready(self, q.a) && ready(self, q.b) {
                self.pairs.get_mut(id).unwrap().t0 = t;
                for (x, k, yaw) in [(q.a, q.anim[0], q.yaw), (q.b, q.anim[1], wrap(q.yaw + PI))] {
                    let looped = d.anims[k.i()].looped;
                    let p = self.pm(x);
                    p.yaw = yaw;
                    p.anim = Some(Playing { id: k, t0: t, dur: d.anim_ticks(k), looped, obj: 0, slot: 0 });
                    p.look = None;
                }
                if d.anims[q.anim[0].i()].id == "give_a" {
                    let lot = self.p(q.a).lot;
                    let i = self.make_item(d, d.item_key("gift"), ItemLoc::Hand(q.a), lot, q.a);
                    self.pm(q.a).hands[0] = i;
                }
                self.event(json!({"t": t, "k": "pair", "id": id, "a": q.a, "b": q.b, "anim": d.anims[q.anim[0].i()].id}));
            } else if t - q.begun > 80 {
                self.end_pair(d, id, false);
            }
            return;
        }
        if t == q.t0 + 11 && d.anims[q.anim[0].i()].id == "give_a" {
            let i = self.p(q.a).hands[0];
            if i != 0 {
                self.pm(q.a).hands[0] = 0;
                self.to_hand(q.b, i);
            }
        }
        if t >= q.t0 + q.dur {
            self.end_pair(d, id, true);
        }
    }

    /// Either leaving cancels both. `done` applies what the scene meant.
    pub fn end_pair(&mut self, d: &Defs, id: u32, done: bool) {
        let Some(q) = self.pairs.remove(id) else { return };
        for x in [q.a, q.b] {
            let p = self.pm(x);
            if p.pair != id {
                continue;
            }
            p.pair = 0;
            p.anim = None;
            p.walk = None;
            for h in p.hands {
                if h != 0 {
                    self.remove_item(h);
                }
            }
            self.mark_id(x);
        }
        let t = self.tick;
        if let Some(c) = self.convs.get_mut(q.conv) {
            c.phase = 2;
            c.until = t + 8;
            let (s, landed) = (c.social, c.landed);
            if done {
                self.apply_social(d, q.conv, q.a, q.b, s, landed);
            }
        }
    }
}
