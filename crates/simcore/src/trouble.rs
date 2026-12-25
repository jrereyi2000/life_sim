//! What goes wrong between people who share a kitchen: quarrels with a cause, love left alone, and rumours.
use crate::clock::*;
use crate::defs::*;
use crate::person::*;
use crate::state::*;
use serde_json::json;

/// Romance one pair can win in a day before every further line is worth only a little; an evening out counts for more.
const DAY: f32 = 15.0;
const DATE: f32 = 24.0;
/// The same for friendship.
const KIND: f32 = 22.0;

impl World {
    /// The first sweet word of the day counts most. Returns what is left of a gain, and remembers it.
    pub fn warmth(&mut self, a: u32, b: u32, gain: f32) -> f32 {
        let today = day(self.tick);
        let date = self.parties.iter().any(|p| p.state < 2 && p.kind == "date" && (p.host == a && p.guests.contains(&b) || p.host == b && p.guests.contains(&a)) && self.tick >= p.start);
        let cap = if date { DATE } else { DAY };
        let r = self.rel_mut(a, b);
        if r.day != today {
            (r.day, r.won, r.warm) = (today, 0.0, 0.0);
        }
        let got = gain * (1.0 - r.won / cap).clamp(0.08, 1.0);
        r.won += got;
        got
    }

    /// The same for liking each other: a hundred kind words make one good day, not ten.
    pub fn liking(&mut self, a: u32, b: u32, gain: f32) -> f32 {
        let today = day(self.tick);
        let r = self.rel_mut(a, b);
        if r.day != today {
            (r.day, r.won, r.warm) = (today, 0.0, 0.0);
        }
        let got = gain * (1.0 - r.warm / KIND).clamp(0.15, 1.0);
        r.warm += got;
        got
    }

    /// Once an hour: do two people under one roof get on each other's nerves?
    pub fn frictions(&mut self, d: &Defs) {
        if !(7.5..22.5).contains(&self.hour()) {
            return;
        }
        for i in 0..self.rels.len() {
            let r = &self.rels[i];
            let (a, b, f) = (r.a, r.b, r.friend);
            let (Some(p), Some(q)) = (self.people.get(a), self.people.get(b)) else { continue };
            let ready = |x: &Person| {
                x.present() && !x.asleep && x.stage >= Stage::Teen && x.pair == 0 && x.party == 0 && x.dying == 0 && self.autonomy_of(x.id) > 0 && !x.minded && x.action.as_ref().is_none_or(|a| a.order.source == Source::Auto && !d.act(a.order.act).private)
            };
            if p.home == 0 || p.home != q.home || p.lot != q.lot || p.lot != self.home_lot(a) || !ready(p) || !ready(q) {
                continue;
            }
            let couple = matches!(r.bond, Bond::Dating | Bond::Engaged | Bond::Married);
            let mut x = if couple { 0.05 } else { 0.014 };
            for w in [p, q] {
                for (t, k) in [("hot_headed", 1.7), ("prickly", 1.5), ("jealous", 1.3), ("perfectionist", 1.2), ("easygoing", 0.6), ("cheerful", 0.75), ("loyal", 0.8), ("generous", 0.8)] {
                    if w.has(d.trait_(t)) {
                        x *= k;
                    }
                }
                if d.moods[w.mood.i()].feel == "bad" {
                    x *= 1.8;
                }
                if w.needs[1] < 25.0 || w.needs[0] < 25.0 {
                    x *= 1.4;
                }
            }
            let h = self.homes.get(p.home).unwrap();
            let poor = h.debt > 0 || h.bills.stage > 0 || h.funds < 150;
            let mess = self.items.iter().filter(|i| i.lot == h.lot && d.item(i.def).mess > 0.0).count() > 6;
            x *= if poor { 2.0 } else { 1.0 } * if mess { 1.5 } else { 1.0 } * (1.45 - f / 100.0).clamp(0.45, 2.2);
            if self.rng.chance(x.min(0.25)) {
                let cause = if poor { "the money" } else if mess { "the dishes" } else { "" };
                self.quarrel(d, a, b, cause);
            }
        }
    }

    /// A row with a cause, out loud when they can talk now.
    pub fn quarrel(&mut self, d: &Defs, a: u32, b: u32, cause: &str) {
        let (me, to) = if self.rng.chance(0.5) { (a, b) } else { (b, a) };
        let list = d.texts.get("quarrel_causes").cloned().unwrap_or_default();
        let cause = if cause.is_empty() { self.rng.pick(&list).cloned().unwrap_or("nothing at all".into()) } else { cause.to_string() };
        self.count.add("quarrels");
        let couple = self.p(me).partner == to;
        self.befriend(d, me, to, -7.0, if couple { -6.0 } else { 0.0 });
        self.buff(d, me, d.buff("quarrelled"), to, &cause);
        self.buff(d, to, d.buff("quarrelled"), me, &cause);
        let (na, nb) = (self.p(me).first.clone(), self.p(to).first.clone());
        self.event(json!({"t": self.tick, "k": "quarrel", "a": me, "b": to, "about": cause}));
        self.notice("family", me, format!("{na} and {nb} have fallen out over {cause}."));
        for (x, n) in [(me, &nb), (to, &na)] {
            let l = d.texts.get("diary_quarrel").cloned().unwrap_or_default();
            if let Some(l) = self.rng.pick(&l).cloned() {
                self.write_diary(x, 3, l.replace("{n}", n).replace("{cause}", &cause));
            }
        }
        if let Some(s) = d.socials.iter().position(|s| s.id == "argue") {
            let _ = self.ask_social(d, me, to, crate::keys::SocialKey(s as u16), Source::Auto);
        }
    }

    /// Love wants looking after. Once a day, after the scores of the day are in.
    pub fn day_neglect(&mut self, d: &Defs) {
        let today = day(self.tick);
        for i in 0..self.rels.len() {
            let r = &self.rels[i];
            if !matches!(r.bond, Bond::Dating | Bond::Engaged | Bond::Married) || r.romance < 12.0 {
                continue;
            }
            let (a, b) = (r.a, r.b);
            // Counted from the morning before.
            let kept = r.day + 1 >= today && r.won > 2.5;
            let loyal = [a, b].iter().filter(|x| self.p(**x).has(d.trait_("loyal")) || self.p(**x).has(d.trait_("romantic"))).count() as f32;
            let r = &mut self.rels[i];
            if !kept {
                r.romance -= (0.9 + (r.romance - 35.0).max(0.0) * 0.035) / (1.0 + 0.5 * loyal);
            } else if r.romance > 80.0 {
                r.romance -= (r.romance - 80.0) * 0.1;
            }
        }
    }
}
