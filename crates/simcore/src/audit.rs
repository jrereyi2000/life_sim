//! Checks that must hold at every moment. Used by tests, the sweep and soaks; never by the game itself.
use crate::defs::{Defs, Stage};
use crate::place::ItemLoc;
use crate::state::World;

impl World {
    /// Everything that contradicts itself right now, in words.
    pub fn audit(&self, d: &Defs) -> Vec<String> {
        let mut out = vec![];
        for o in self.objects.iter() {
            for (s, who) in o.used.iter().enumerate().filter(|x| *x.1 != 0) {
                let name = &d.obj(o.def).id;
                match self.people.get(*who) {
                    None => out.push(format!("{name} slot {s} is held by nobody we know")),
                    Some(p) if p.dead || p.out => out.push(format!("{} is gone but holds {name}", p.first)),
                    Some(p) if p.slot != Some((o.id, s as u8)) => {
                        let bound = p.action.as_ref().is_some_and(|a| a.roles.iter().any(|b| b.obj == o.id && b.slot == s as u8));
                        if !bound {
                            out.push(format!("{} holds {name} slot {s} without need", p.first));
                        }
                    }
                    _ => {}
                }
            }
        }
        let here: Vec<_> = self.people.iter().filter(|p| p.present()).collect();
        for (i, p) in here.iter().enumerate() {
            if let Some((o, s)) = p.slot {
                match self.objects.get(o) {
                    None => out.push(format!("{} uses an object that is gone", p.first)),
                    Some(ob) if ob.used.get(s as usize) != Some(&p.id) => out.push(format!("{} sits in a slot held by {:?}", p.first, ob.used.get(s as usize))),
                    _ => {}
                }
            }
            if !(p.x.is_finite() && p.z.is_finite() && p.yaw.is_finite()) || p.needs.iter().any(|n| !(0.0..=100.0).contains(n)) {
                out.push(format!("{} has impossible numbers: {} {} {:?}", p.first, p.x, p.z, p.needs));
            }
            for h in p.hands.iter().filter(|h| **h != 0) {
                if self.items.get(*h).is_none_or(|i| i.loc != ItemLoc::Hand(p.id)) {
                    out.push(format!("{} holds an item that is elsewhere", p.first));
                }
            }
            for q in &here[i + 1..] {
                if p.slot.is_some() && p.slot == q.slot {
                    out.push(format!("{} and {} share a slot", p.first, q.first));
                }
            }
        }
        for p in self.people.iter().filter(|p| !p.dead && p.cake && p.stage < Stage::Elder) {
            if p.age > d.stages[p.stage as usize].days + 3.0 {
                out.push(format!("{} has been waiting for a birthday since long ago", p.first));
            }
        }
        let mut seen = std::collections::BTreeSet::new();
        for i in self.items.iter() {
            match &i.loc {
                ItemLoc::Hand(p) => {
                    if self.people.get(*p).is_none_or(|p| !p.hands.contains(&i.id)) {
                        out.push(format!("{} floats beside a hand", d.item(i.def).id));
                    }
                }
                ItemLoc::On(o, s, p) => {
                    if self.objects.get(*o).is_none() {
                        out.push(format!("{} lies on an object that is gone", d.item(i.def).id));
                    }
                    if !seen.insert((*o, *s, *p)) {
                        out.push(format!("two items on one spot, one is {}", d.item(i.def).id));
                    }
                }
                _ => {}
            }
        }
        out
    }

    /// Pairs of people standing in each other: closer than a body, neither using furniture, not holding each other.
    pub fn overlaps(&self) -> Vec<(u32, u32)> {
        let l: Vec<_> = self.people.iter().filter(|p| p.present() && p.slot.is_none() && p.carrier == 0 && p.pair == 0).collect();
        let mut out = vec![];
        for (i, p) in l.iter().enumerate() {
            for q in &l[i + 1..] {
                if p.lot == q.lot && p.l == q.l && p.pos().dist2(q.pos()) < 0.2 * 0.2 {
                    out.push((p.id, q.id));
                }
            }
        }
        out
    }
}
