//! Checks a town's plan: every place reachable from the gate, walkways wide enough, streets connected.
use simcore::math::*;
use simcore::Sim;
use std::collections::BTreeMap;

/// Free half-width of the main routes: 0.75 m walkways.
const WIDE: f32 = 0.375;

pub fn problems(s: &Sim, only: &str) -> Vec<String> {
    let (d, w) = (&s.d, &s.w);
    let mut out = vec![];
    for l in w.lots.iter().filter(|l| only.is_empty() || l.name.to_lowercase().contains(&only.to_lowercase()) || l.blueprint == only) {
        let Some(c) = w.cache(l.id) else { continue };
        let org = l.origin();
        if c.main == 0 {
            out.push(format!("{}: the gate leads nowhere", l.name));
            continue;
        }
        let near = w.street.nodes.iter().map(|n| v2(n[0], n[1]).dist(l.gate_world())).fold(f32::MAX, f32::min);
        if near > 2.5 {
            out.push(format!("{}: the nearest street corner is {near:.1} m from the gate", l.name));
        }
        // Doors and rooms: every room must be part of the main area.
        let mut rooms: BTreeMap<u16, bool> = BTreeMap::new();
        for lv in 0..l.levels {
            for z in 0..l.d as usize * 4 {
                for x in 0..l.w as usize * 4 {
                    let p = v2(x as f32 * 0.25 + 0.125, z as f32 * 0.25 + 0.125);
                    if let Some(i) = c.nav.cell(lv, p) {
                        let r = c.room_at(lv, p);
                        *rooms.entry(r).or_default() |= c.nav.free(lv, p) && c.nav.area[i] == c.main;
                    }
                }
            }
        }
        for (r, ok) in &rooms {
            if !ok && *r != 0 {
                let i = (0..l.levels as usize).find_map(|k| c.room_of[k].iter().position(|x| x == r).map(|i| (k, i % l.w as usize, i / l.w as usize)));
                out.push(format!("{}: no way into the room at {i:?}", l.name));
            }
        }
        // Wide routes: flood from the gate over cells with elbow room, doors excepted.
        let wide = wide_cells(s, l.id);
        for (id, _) in &c.objects {
            let o = w.objects.get(*id).unwrap();
            let def = d.obj(o.def);
            for i in 0..def.slots.len() {
                let doors = w.slot_doors(d, *id, i as u8);
                let name = format!("{}: {}.{} at {:.1},{:.1} level {}", l.name, def.id, def.slots[i].id, o.x - org.x, o.z - org.z, o.level);
                if !doors.iter().any(|x| c.nav.area[x.1] == c.main) {
                    out.push(format!("{name} cannot be reached"));
                } else if !doors.iter().any(|x| wide.iter().any(|p| p.0 == o.level && p.1.dist(c.nav.spot(x.1).p) < 0.8)) {
                    out.push(format!("{name} is reached only through a gap under 0.75 m"));
                }
            }
        }
    }
    out
}

fn wide_cells(s: &Sim, lot: u32) -> Vec<(u8, V2)> {
    let (d, w) = (&s.d, &s.w);
    let c = w.cache(lot).unwrap();
    let l = w.lot(lot).unwrap();
    let org = l.origin();
    let (cw, cd) = (l.w as usize * 4, l.d as usize * 4);
    let layer = cw * cd;
    let blockers: Vec<_> = c.objects.iter().map(|x| w.objects.get(x.0).unwrap()).filter(|o| d.obj(o.def).blocks() && d.obj(o.def).stairs.is_none()).collect();
    let ok: Vec<bool> = (0..layer * l.levels as usize)
        .map(|i| {
            let sp = c.nav.spot(i);
            let (lv, p) = (sp.l, sp.p);
            if !c.nav.free(lv, p) {
                return false;
            }
            if c.nav.doorway(lv, p) {
                return true;
            }
            let q = p + org;
            !blockers.iter().any(|o| o.level == lv && o.dist_to(d, q) < WIDE - 0.06)
                && !l.walls.iter().any(|x| x.l == lv && { let (a, b) = x.ends(); seg(p, a, b) < WIDE - 0.06 })
        })
        .collect();
    let mut seen = vec![false; ok.len()];
    let gate = v2(l.gate[0], l.gate[1]);
    let start = (0..layer).filter(|i| ok[*i]).min_by(|a, b| c.nav.spot(*a).p.dist2(gate).total_cmp(&c.nav.spot(*b).p.dist2(gate)));
    let mut stack: Vec<usize> = start.into_iter().collect();
    let mut out = vec![];
    while let Some(i) = stack.pop() {
        if seen[i] {
            continue;
        }
        seen[i] = true;
        let sp = c.nav.spot(i);
        out.push((sp.l, sp.p));
        let (x, z, b) = (i % layer % cw, i % layer / cw, i / layer * layer);
        if x > 0 { stack.extend(ok[i - 1].then_some(i - 1)) }
        if x + 1 < cw { stack.extend(ok[i + 1].then_some(i + 1)) }
        if z > 0 { stack.extend(ok[i - cw].then_some(i - cw)) }
        if z + 1 < cd { stack.extend(ok[i + cw].then_some(i + cw)) }
        for k in &c.nav.links {
            for (p, q) in [(k.foot, k.head), (k.head, k.foot)] {
                if c.nav.spot(p).l == c.nav.spot(i).l && c.nav.spot(p).p.dist(c.nav.spot(i).p) < 0.6 {
                    stack.extend((0..1).flat_map(|_| (0..ok.len()).filter(|j| ok[*j] && c.nav.spot(*j).l == c.nav.spot(q).l && c.nav.spot(*j).p.dist(c.nav.spot(q).p) < 0.6)));
                }
            }
        }
        let _ = b;
    }
    out
}
fn seg(p: V2, a: V2, b: V2) -> f32 {
    simcore::nav::seg_dist(p, a, b)
}

pub fn report(s: &Sim, only: &str) -> Result<(), String> {
    for l in s.w.lots.iter() {
        let n = s.w.objects.iter().filter(|o| o.lot == l.id).count();
        let who: Vec<String> = s.w.home_on(l.id).map(|h| h.members.iter().map(|m| s.w.p(*m).first.clone()).collect()).unwrap_or_default();
        println!("{:>4} {:<22} {:<8} {:>5.1},{:<5.1} {}x{} {} levels, {n} things, value {} {}", l.id, l.name, l.kind, l.x, l.z, l.w, l.d, l.levels, s.w.property_value(&s.d, l.id), who.join(", "));
    }
    let p = problems(s, only);
    for x in &p {
        println!("  !! {x}");
    }
    if p.is_empty() { Ok(()) } else { Err(format!("{} problems", p.len())) }
}
