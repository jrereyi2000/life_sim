//! The small text the client reads once per drawn step. Written by hand: it is made many times a second.
use crate::clock::*;
use crate::defs::Defs;
use crate::person::{Person, Playing, Posture};
use crate::place::ItemLoc;
use crate::state::World;
use std::fmt::Write;

fn f3(x: f32) -> f32 {
    let r = if x >= 0.0 { (x * 1000.0 + 0.5).floor() } else { -(-x * 1000.0 + 0.5).floor() } / 1000.0;
    if r == 0.0 {
        0.0
    } else {
        r
    }
}
fn quoted(s: &str) -> String {
    serde_json::Value::from(s).to_string()
}

impl World {
    /// `all`: list every object, not only those that changed since the last call.
    pub fn snapshot(&mut self, d: &Defs, all: bool) -> String {
        let mut s = String::with_capacity(4096);
        let _ = write!(
            s,
            "{{\"tick\":{},\"day\":{},\"min\":{},\"p\":[",
            self.tick,
            day(self.tick),
            f3((self.tick % TICKS_PER_DAY) as f32 / TICKS_PER_MIN as f32)
        );
        let mut first = true;
        for p in self.people.iter().filter(|p| !p.dead) {
            if !first {
                s.push(',');
            }
            first = false;
            self.snap_person(d, p, &mut s);
        }
        s.push_str("],\"o\":[");
        let ids: Vec<u32> =
            if all { self.objects.iter().map(|o| o.id).collect() } else { self.touched.iter().copied().collect() };
        self.touched.clear();
        let mut first = true;
        for id in ids {
            let Some(o) = self.objects.get(id) else { continue };
            let def = d.obj(o.def);
            let mut items = String::new();
            if !def.surfaces.is_empty() {
                for i in self.items_on(id) {
                    if let ItemLoc::On(_, a, b) = i.loc {
                        let _ = write!(
                            items,
                            "{}[{},{},{},{}]",
                            if items.is_empty() { "" } else { "," },
                            quoted(&def.surfaces[a as usize].id),
                            b,
                            quoted(&d.item(i.def).model),
                            i.id
                        );
                    }
                }
            }
            let plain = o.state.is_empty() && items.is_empty() && o.dirt < 1.0 && !o.broken && o.fire == 0.0;
            if all && plain {
                continue;
            }
            if !first {
                s.push(',');
            }
            first = false;
            let _ = write!(s, "{{\"id\":{id},\"st\":{{");
            for (n, (k, v)) in o.state.iter().enumerate() {
                let _ = write!(s, "{}{}:{}", if n > 0 { "," } else { "" }, quoted(k), f3(*v));
            }
            let _ = write!(
                s,
                "}},\"items\":[{items}],\"dirt\":{},\"broken\":{},\"fire\":{}}}",
                o.dirt as i32,
                o.broken,
                f3(o.fire)
            );
        }
        s.push_str("],\"f\":[");
        let mut first = true;
        for i in self.items.iter() {
            if let ItemLoc::Floor { lot, level, x, z } = i.loc {
                let _ = write!(
                    s,
                    "{}[{},{},{},{},{},{}]",
                    if first { "" } else { "," },
                    i.id,
                    quoted(&d.item(i.def).model),
                    lot,
                    level,
                    f3(x),
                    f3(z)
                );
                first = false;
            }
        }
        s.push(']');
        let mut first = true;
        for p in self.parties.iter().filter(|p| p.state < 2) {
            let _ = write!(s, "{}{{\"id\":{},\"kind\":\"{}\",\"lot\":{},\"on\":{}}}", if first { ",\"parties\":[" } else { "," }, p.id, p.kind, p.lot, p.state == 1);
            first = false;
        }
        if !first {
            s.push(']');
        }
        if !self.ghosts.is_empty() {
            let _ = write!(s, ",\"ghosts\":{}", self.ghosts_json());
        }
        let _ = write!(s, ",\"rev\":{}}}", self.rev);
        s
    }

    fn snap_person(&self, d: &Defs, p: &Person, s: &mut String) {
        let _ = write!(
            s,
            "{{\"id\":{},\"x\":{},\"z\":{},\"l\":{},\"yaw\":{},\"lot\":{},\"post\":\"{}\"",
            p.id,
            f3(p.x),
            f3(p.z),
            p.l,
            f3(p.yaw),
            p.lot,
            if p.carrier != 0 { "held" } else { p.posture.id() }
        );
        if p.y != 0.0 {
            let _ = write!(s, ",\"y\":{}", f3(p.y));
        }
        if let Some(w) = &p.walk {
            let _ = write!(s, ",\"v\":{}", f3(if w.wait > 0 || (w.bus_at > self.tick && !w.aboard) { 0.0 } else if w.aboard { crate::town::BUS } else if p.lot == 0 { w.speed * crate::body::STRIDE } else { w.speed }));
        } else {
            s.push_str(",\"v\":0");
        }
        if p.walk.as_ref().is_some_and(|w| w.aboard) {
            s.push_str(",\"out\":true,\"bus\":true");
        }
        if p.out {
            s.push_str(",\"out\":true");
        }
        if p.carrier != 0 {
            let _ = write!(s, ",\"held\":{{\"by\":{0}}},\"by\":{0}", p.carrier);
        }
        if let Some((o, k)) = p.slot {
            if let Some(ob) = self.objects.get(o) {
                let id = &d.obj(ob.def).slots[k as usize].id;
                let _ = write!(s, ",\"slot\":[{o},{}]", quoted(id));
            }
        }
        if let Some(x) = &p.shift {
            let _ = write!(s, ",\"tr\":{{\"to\":\"{}\",\"t0\":{},\"dur\":{}}}", x.to.id(), x.t0, x.dur);
        }
        if let Some(a) = &p.anim {
            self.snap_anim(d, "anim", a, s);
        } else if p.asleep && p.posture == Posture::Lie || p.asleep && p.carrier != 0 {
            let _ = write!(s, ",\"anim\":{{\"id\":\"sleep\",\"t0\":0,\"dur\":60,\"loop\":true}}");
        }
        if let Some(a) = &p.up {
            self.snap_anim(d, "up", a, s);
        } else if p.stage > crate::defs::Stage::Child && self.in_arms(p.id) != 0 {
            let _ = write!(s, ",\"up\":{{\"id\":\"{}\",\"t0\":0,\"dur\":30,\"loop\":true}}", if p.walk.is_some() { "walk_carry" } else { "comfort_baby" });
        }
        if let Some(l) = p.look {
            let _ = write!(s, ",\"look\":[{},{},{}]", f3(l[0]), f3(l[1]), f3(l[2]));
        }
        if p.holding() {
            s.push_str(",\"hold\":[");
            for (n, h) in p.hands.iter().enumerate() {
                if n > 0 {
                    s.push(',');
                }
                match self.items.get(*h) {
                    Some(i) => s.push_str(&quoted(&d.item(i.def).model)),
                    None => s.push_str("null"),
                }
            }
            s.push(']');
        }
        if let Some(q) = self.pairs.get(p.pair) {
            let (role, with) = if q.a == p.id { ("a", q.b) } else { ("b", q.a) };
            let _ = write!(s, ",\"pair\":{{\"id\":{},\"role\":\"{role}\",\"with\":{with},\"t0\":{}}}", q.id, q.t0);
        }
        if p.conv != 0 {
            let _ = write!(s, ",\"conv\":{}", p.conv);
        }
        if let Some(g) = &p.guest {
            let _ = write!(s, ",\"guest\":{}", g.lot);
            if g.state == 1 {
                s.push_str(",\"door\":true");
            }
        }
        if p.party != 0 {
            let _ = write!(s, ",\"party\":{}", p.party);
        }
        if p.lot != 0 && self.on_duty(p.id) {
            s.push_str(",\"duty\":true");
        }
        if p.dying != 0 {
            s.push_str(",\"dying\":true");
        }
        if p.action.as_ref().is_some_and(|a| d.act(a.order.act).id == "panic") {
            s.push_str(",\"panic\":true");
        }
        let _ = write!(s, ",\"mood\":\"{}\",\"ms\":{},\"outfit\":{}}}", d.moods[p.mood.i()].id, p.ms, quoted(&p.outfit));
    }

    fn snap_anim(&self, d: &Defs, key: &str, a: &Playing, s: &mut String) {
        let _ = write!(
            s,
            ",\"{key}\":{{\"id\":\"{}\",\"t0\":{},\"dur\":{},\"loop\":{}",
            d.anims[a.id.i()].id,
            a.t0,
            a.dur,
            a.looped
        );
        if let Some(o) = self.objects.get(a.obj) {
            if let Some(k) = d.obj(o.def).slots.get(a.slot as usize) {
                let _ = write!(s, ",\"obj\":{},\"slot\":{}", a.obj, quoted(&k.id));
            }
        }
        s.push('}');
    }
}
