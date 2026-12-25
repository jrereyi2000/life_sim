//! Finished paintings, novels, songs and programs: sell them, publish them, or hang them on the wall.
use crate::clock::*;
use crate::defs::*;
use crate::keys::*;
use crate::state::World;
use crate::table::HasId;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fate {
    /// In a drawer, waiting for a decision.
    #[default]
    Kept,
    Hung,
    Sold,
    Published,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Work {
    pub id: u32,
    pub kind: String,
    pub title: String,
    pub by: u32,
    pub home: u32,
    pub quality: f32,
    pub made: u32,
    pub fate: Fate,
    /// The picture on the wall.
    pub object: u32,
    /// Days royalties still come in, and what the first of them brought.
    pub days: u8,
    pub royalty: f32,
    pub earned: i32,
}
impl HasId for Work {
    fn id(&self) -> u32 {
        self.id
    }
}

const ROYALTY_DAYS: u8 = 14;

pub fn verdict(q: f32) -> &'static str {
    match q {
        q if q < 30.0 => "brave",
        q if q < 55.0 => "decent",
        q if q < 80.0 => "very good",
        _ => "a masterpiece",
    }
}

impl World {
    /// What somebody pays for it today. A good name helps.
    pub fn work_price(&self, w: &Work) -> i32 {
        let hours = match w.kind.as_str() {
            "painting" => 4.0,
            "novel" => 9.0,
            "song" => 6.0,
            _ => 7.0,
        };
        ((w.quality * w.quality * 0.030 * hours / 4.0 + 8.0) * self.fame(w.by)) as i32
    }
    /// 1 to 1.6, from good work that is out in the world.
    fn fame(&self, by: u32) -> f32 {
        let n = self.works.iter().filter(|w| w.by == by && w.quality >= 55.0 && matches!(w.fate, Fate::Sold | Fate::Published)).count();
        1.0 + (n as f32 * 0.05).min(0.6)
    }

    pub fn finish_work(&mut self, d: &Defs, pid: u32, kind: &str, title: String, quality: f32) {
        let id = self.new_id();
        let home = self.p(pid).home;
        let w = Work { id, kind: kind.into(), title: title.clone(), by: pid, home, quality, made: self.tick, ..Default::default() };
        let worth = self.work_price(&w);
        self.works.insert(w);
        if self.works.len() > 400 {
            let old = self.works.iter().find(|w| w.fate == Fate::Sold || w.fate == Fate::Published && w.days == 0).map(|w| w.id);
            if let Some(o) = old {
                self.works.remove(o);
            }
        }
        self.count.add(&format!("made_{kind}"));
        self.note(d, pid, 2, if quality > 75.0 { "work_great" } else if quality > 40.0 { "work_fair" } else { "work_poor" }, 0, &format!("\"{title}\""));
        self.buff(d, pid, d.buff(if quality > 75.0 { "made_masterpiece" } else { "finished_piece" }), 0, &format!("\"{title}\""));
        self.want_made(d, pid, kind, quality);
        self.event(json!({"t": self.tick, "k": "piece", "who": pid, "work": id, "kind": kind, "title": title, "quality": quality.round(), "worth": worth}));
        if home == self.settings.active {
            let first = self.p(pid).first.clone();
            let what = if kind == "painting" { "Hang it or sell it" } else { "Publish it or sell it" };
            self.notice("piece", pid, format!("{first} finished a {kind}, \"{title}\". It is {}. {what}: {worth}.", verdict(quality)));
        } else {
            self.decide_work(d, id);
        }
    }

    /// What its maker does with it when nobody tells them.
    fn decide_work(&mut self, d: &Defs, id: u32) {
        let w = self.works.get(id).unwrap();
        let on_walls = self.works.iter().filter(|x| x.home == w.home && x.fate == Fate::Hung).count();
        let proud = w.quality >= 45.0 || self.p(w.by).stage == Stage::Child;
        let done = if w.kind == "painting" {
            proud && on_walls < 4 && self.rng.chance(0.4) && self.hang_work(d, id, None).is_ok()
        } else {
            proud && self.publish_work(d, id).is_ok()
        };
        if !done {
            let _ = self.sell_work(d, id);
        }
    }

    fn work_free(&self, id: u32) -> Result<&Work, String> {
        let w = self.works.get(id).ok_or("There is no such work")?;
        match w.fate {
            Fate::Sold => Err(format!("\"{}\" is sold already", w.title)),
            Fate::Published => Err(format!("\"{}\" is out in the world already", w.title)),
            _ => Ok(w),
        }
    }

    pub fn sell_work(&mut self, d: &Defs, id: u32) -> Result<i32, String> {
        let w = self.work_free(id)?.clone();
        let pay = (self.work_price(&w) as f32 * self.rng.range(0.85, 1.2)) as i32;
        self.unhang(d, &w);
        let x = self.works.get_mut(id).unwrap();
        (x.fate, x.object, x.earned) = (Fate::Sold, 0, x.earned + pay);
        self.pay_maker(d, &w, pay, &format!("{} sold", w.kind));
        self.count.add("works_sold");
        self.event(json!({"t": self.tick, "k": "work_sold", "who": w.by, "work": id, "title": w.title, "pay": pay}));
        Ok(pay)
    }

    pub fn publish_work(&mut self, d: &Defs, id: u32) -> Result<i32, String> {
        let w = self.work_free(id)?.clone();
        if w.kind == "painting" {
            return Err("A painting can be sold or hung on a wall".into());
        }
        // More in the end than a quick sale, but slowly.
        let total = self.work_price(&w) as f32 * self.rng.range(1.2, 1.9);
        let advance = (total * 0.15) as i32;
        let x = self.works.get_mut(id).unwrap();
        (x.fate, x.days, x.earned) = (Fate::Published, ROYALTY_DAYS, advance);
        x.royalty = total * 0.85 * 2.0 / (ROYALTY_DAYS as f32 + 1.0);
        self.pay_maker(d, &w, advance, "an advance");
        self.count.add("works_published");
        self.event(json!({"t": self.tick, "k": "work_published", "who": w.by, "work": id, "title": w.title, "pay": advance}));
        Ok(advance)
    }

    /// `at`: x, z, eighths of a turn, level; without it a good place is looked for.
    pub fn hang_work(&mut self, d: &Defs, id: u32, at: Option<(f32, f32, u8, u8)>) -> Result<u32, String> {
        let w = self.work_free(id)?.clone();
        if w.kind != "painting" {
            return Err("Only paintings hang on walls".into());
        }
        if w.fate == Fate::Hung {
            return Err("It hangs already; move it like any other picture".into());
        }
        let lot = self.homes.get(w.home).map(|h| h.lot).filter(|l| *l != 0).ok_or("There is no wall of their own")?;
        let def = ObjKey::find(&d.names, if w.quality >= 65.0 { "painting_large" } else { "painting_small" }).ok_or("There is no frame")?;
        let o = match at {
            Some((x, z, rot, level)) => {
                let ids = self.place(d, lot, def, level, x, z, rot, "")?.1;
                self.rebuild_lot(d, lot);
                ids[0]
            }
            None => self.put_somewhere(d, lot, def).ok_or("There is no free piece of wall")?,
        };
        let swatches = &d.obj(def).swatches;
        let s = swatches[id as usize % swatches.len()].clone();
        let label = format!("\"{}\" by {}", w.title, self.p(w.by).name());
        let x = self.objects.get_mut(o).unwrap();
        (x.swatch, x.label) = (s, label);
        self.set_state(o, "art", w.quality.round());
        let x = self.works.get_mut(id).unwrap();
        (x.fate, x.object) = (Fate::Hung, o);
        self.forget_edits(lot);
        self.rev += 1;
        self.count.add("works_hung");
        self.event(json!({"t": self.tick, "k": "work_hung", "who": w.by, "work": id, "title": w.title, "object": o}));
        Ok(o)
    }

    fn unhang(&mut self, d: &Defs, w: &Work) {
        if w.object != 0 {
            if let Some(o) = self.objects.remove(w.object) {
                self.rebuild_lot(d, o.lot);
                self.forget_edits(o.lot);
                self.rev += 1;
            }
        }
    }

    /// Money goes to the maker, or to the household when they are gone.
    fn pay_maker(&mut self, d: &Defs, w: &Work, pay: i32, why: &str) {
        if self.people.get(w.by).is_some_and(|p| !p.dead) {
            self.earn(d, w.by, pay, why);
        } else {
            self.money(w.home, pay, why);
        }
    }

    /// Once a day: royalties, the first reviews, and drawers that fill up.
    pub fn day_works(&mut self, d: &Defs) {
        let t = self.tick;
        for id in self.works.iter().filter(|w| w.fate == Fate::Published && w.days > 0 || w.fate == Fate::Kept || w.fate == Fate::Hung).map(|w| w.id).collect::<Vec<_>>() {
            let w = self.works.get(id).unwrap().clone();
            match w.fate {
                Fate::Hung if self.objects.get(w.object).is_none() => {
                    // Sold with the furniture.
                    let x = self.works.get_mut(id).unwrap();
                    (x.fate, x.object) = (Fate::Sold, 0);
                }
                Fate::Kept => {
                    let left = self.p(w.by).dead || self.homes.get(w.home).is_none();
                    if !left && t - w.made > 2 * TICKS_PER_DAY && self.autonomy_of(w.by) == 2 {
                        self.decide_work(d, id);
                    }
                }
                Fate::Published => {
                    let pay = (w.royalty * w.days as f32 / ROYALTY_DAYS as f32).round() as i32;
                    let x = self.works.get_mut(id).unwrap();
                    x.days -= 1;
                    x.earned += pay;
                    self.pay_maker(d, &w, pay, &format!("royalties for \"{}\"", w.title));
                    if w.days == ROYALTY_DAYS && !self.p(w.by).dead {
                        self.review(d, &w);
                    }
                }
                _ => {}
            }
        }
    }

    fn review(&mut self, d: &Defs, w: &Work) {
        let good = w.quality + self.rng.range(-18.0, 18.0) >= 48.0;
        let l = d.texts.get(if good { "reviews_good" } else { "reviews_bad" }).cloned().unwrap_or_default();
        let say = self.rng.pick(&l).cloned().unwrap_or_default();
        self.buff(d, w.by, d.buff(if good { "good_review" } else { "bad_review" }), 0, &format!("\"{}\"", w.title));
        self.write_diary(w.by, 2, format!("The paper about \"{}\": \"{say}\"", w.title));
        let name = self.p(w.by).name();
        self.news("review", w.by, w.home, format!("New: \"{}\" by {name}. {say}", w.title));
    }

    pub fn work_json(&self, w: &Work) -> Value {
        json!({"id": w.id, "kind": w.kind, "title": w.title, "by": w.by, "home": w.home, "quality": w.quality.round(), "verdict": verdict(w.quality), "day": day(w.made),
            "fate": w.fate, "object": w.object, "worth": self.work_price(w), "earned": w.earned, "royalty_days": w.days})
    }
    /// Everything made by a person, or by the people of a home; newest first.
    pub fn q_works(&self, person: u32, home: u32) -> Value {
        json!(self.works.iter().rev().filter(|w| (person == 0 || w.by == person) && (home == 0 || w.home == home)).map(|w| self.work_json(w)).collect::<Vec<_>>())
    }
}
