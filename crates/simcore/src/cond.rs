//! Evaluating conditions, with a sentence for the menu when one fails.
use crate::clock::*;
use crate::defs::*;
use crate::keys::*;
use crate::person::{Person, Target};
use crate::state::{Bond, World};

impl World {
    pub fn all_met(&self, d: &Defs, pid: u32, t: Target, conds: &[Cond]) -> bool {
        conds.iter().all(|c| self.met(d, pid, t, &c.kind))
    }
    /// The first unmet condition, in words.
    pub fn unmet(&self, d: &Defs, pid: u32, t: Target, conds: &[Cond]) -> Option<String> {
        conds.iter().find(|c| !self.met(d, pid, t, &c.kind)).map(|c| self.explain(d, pid, t, c))
    }

    pub fn is_kin(&self, a: u32, b: u32) -> bool {
        self.kinship(a, b).is_some()
    }

    /// Could these two ever be a couple? Grown up, unrelated, and each open to the other's kind.
    pub fn could_love(&self, a: u32, b: u32) -> bool {
        let (Some(p), Some(q)) = (self.people.get(a), self.people.get(b)) else { return false };
        p.stage.grown()
            && q.stage.grown()
            && !self.is_kin(a, b)
            // Somebody waits for them in the next town.
            && p.regular.is_none()
            && q.regular.is_none()
            && p.likes.contains(&q.pronoun)
            && q.likes.contains(&p.pronoun)
    }

    pub fn met(&self, d: &Defs, pid: u32, t: Target, c: &CondKind) -> bool {
        let p = self.p(pid);
        let other: Option<&Person> = match t {
            Target::Person(i) => self.people.get(i),
            _ => None,
        };
        let rel = other.and_then(|o| self.rel(pid, o.id));
        let has_any = |p: &Person, l: &[TraitKey]| l.iter().any(|t| p.has(*t));
        let within = |v: f32, lo: f32, hi: f32| v >= lo && v <= hi;
        match c {
            CondKind::Not { cond } => !self.met(d, pid, t, &cond.kind),
            CondKind::Any { of } => of.iter().any(|c| self.met(d, pid, t, &c.kind)),
            CondKind::Need { need, min, max } => within(p.needs[need.i()], *min, *max),
            CondKind::Skill { skill, min } => p.skill(*skill) >= *min,
            CondKind::Trait { any, none } => (any.is_empty() || has_any(p, any)) && !has_any(p, none),
            CondKind::Hour { from, to } => in_span(self.hour(), *from, *to),
            CondKind::Season { any } => any.iter().any(|s| s.eq_ignore_ascii_case(SEASONS[season(self.tick)])),
            CondKind::Money { min, max } => {
                within(self.home_of(pid).map(|h| h.funds as f32).unwrap_or(0.0), *min, *max)
            }
            CondKind::Mood { any, none } => (any.is_empty() || any.contains(&p.mood)) && !none.contains(&p.mood),
            CondKind::Moodlet { any } => any.iter().any(|b| p.has_buff(*b)),
            CondKind::State { key, min, max } => match t {
                Target::Object(o) => self.objects.get(o).is_some_and(|o| {
                    let v = if key == "stock" { self.stock(d, o.id) as f32 } else { o.get(key) };
                    within(v, *min, *max)
                }),
                _ => false,
            },
            CondKind::Dirt { min, max } => match t {
                Target::Object(o) => self.objects.get(o).is_some_and(|o| within(o.dirt, *min, *max)),
                _ => false,
            },
            CondKind::HasTag { tag } => self.cache(p.lot).is_some_and(|c| !c.tagged(*tag).is_empty()),
            CondKind::Job { has } => p.job.is_some() == *has,
            CondKind::Homework { due } => p.job.as_ref().is_some_and(|j| j.homework > 0.0) == *due,
            CondKind::SomebodyIn { is } => {
                self.homes.iter().any(|h| {
                    h.lot != 0 && h.lot != p.lot && h.id != p.home && h.members.iter().any(|m| self.people.get(*m).is_some_and(|q| q.present() && q.lot == h.lot && !q.asleep && !q.stage.small()))
                }) == *is
            }
            CondKind::Birthday { is } => p.cake == *is,
            CondKind::Found { find } => p.finds.iter().any(|x| x.def == *find),
            CondKind::GhostHere {} => self.ghosts.iter().any(|g| g.lot == p.lot),
            CondKind::AtHome { is } => (p.lot != 0 && self.home_lot(pid) == p.lot) == *is,
            CondKind::Indoors { is } => !self.outside(p.lot, self.person_room(pid)) == *is,
            CondKind::BillsDue { is } => self.home_of(pid).is_some_and(|h| h.bills.due > 0) == *is,
            CondKind::Stage { any } => any.contains(&p.stage),
            CondKind::Alone { is } => {
                let room = self.person_room(pid);
                let alone = !self
                    .spots
                    .iter()
                    .any(|s| s.here && s.id != pid && s.lot == p.lot && self.room_of(s.lot, s.l, s.p) == room);
                alone == *is
            }
            CondKind::PeopleHome { min } => {
                self.spots.iter().filter(|s| s.here && s.lot == p.lot).count() >= *min
            }
            CondKind::Result { is } => p.action.as_ref().is_some_and(|a| a.n == *is),
            CondKind::ItemAge { min, max } => match t {
                Target::Item(i) => self
                    .items
                    .get(i)
                    .is_some_and(|i| within((self.tick - i.made) as f32 / TICKS_PER_MIN as f32, *min, *max)),
                _ => false,
            },
            CondKind::ItemOk { is } => match t {
                Target::Item(i) => {
                    self.items.get(i).is_some_and(|i| (i.spoils == 0 || i.spoils > self.tick) == *is)
                }
                _ => false,
            },
            CondKind::Friend { min, max } => other.is_some() && within(rel.map_or(0.0, |r| r.friend), *min, *max),
            CondKind::Romance { min, max } => other.is_some() && within(rel.map_or(0.0, |r| r.romance), *min, *max),
            CondKind::Met { is } => other.is_some() && rel.is_some() == *is,
            CondKind::Family { is } => other.is_some_and(|o| self.is_kin(pid, o.id)) == *is,
            CondKind::Partner { is } => {
                rel.is_some_and(|r| matches!(r.bond, Bond::Dating | Bond::Engaged | Bond::Married)) == *is
            }
            CondKind::Married { is } => rel.is_some_and(|r| r.bond == Bond::Married) == *is,
            CondKind::Engaged { is } => rel.is_some_and(|r| r.bond == Bond::Engaged) == *is,
            CondKind::BondDays { min } => rel.is_some_and(|r| r.bond_since == 0 || (self.tick - r.bond_since) as f32 >= *min * TICKS_PER_DAY as f32),
            CondKind::Single { is } => (p.partner == 0) == *is,
            CondKind::CouldLove { is } => other.is_some_and(|o| self.could_love(pid, o.id)) == *is,
            CondKind::SameHome { is } => other.is_some_and(|o| o.home == p.home) == *is,
            CondKind::TheirStage { any } => other.is_some_and(|o| any.contains(&o.stage)),
            CondKind::TheirMood { any } => other.is_some_and(|o| any.contains(&o.mood)),
            CondKind::TheirNeed { need, min, max } => other.is_some_and(|o| within(o.needs[need.i()], *min, *max)),
            CondKind::TheirSkill { skill, min } => other.is_some_and(|o| o.skill(*skill) >= *min),
            CondKind::TheyFeel { feeling, is } => {
                rel.is_some_and(|r| r.feelings.iter().any(|f| f.def == *feeling && f.of != pid)) == *is
            }
            CondKind::IFeel { feeling, is } => {
                rel.is_some_and(|r| r.feelings.iter().any(|f| f.def == *feeling && f.of == pid)) == *is
            }
        }
    }

    pub fn explain(&self, d: &Defs, pid: u32, t: Target, c: &Cond) -> String {
        if let Some(w) = &c.why {
            return w.clone();
        }
        let p = self.p(pid);
        let them = match t {
            Target::Person(i) => self.people.get(i).map(|q| q.first.clone()).unwrap_or_default(),
            _ => String::new(),
        };
        let names = |l: &[TraitKey]| l.iter().map(|t| d.traits[t.i()].name.as_str()).collect::<Vec<_>>().join(" or ");
        match &c.kind {
            CondKind::Not { .. } | CondKind::Any { .. } | CondKind::Result { .. } => "Not right now".into(),
            CondKind::Need { need, min, .. } => {
                let n = &d.needs[need.i()].name;
                if p.needs[need.i()] < *min {
                    format!("{} needs more {}", p.first, n.to_lowercase())
                } else {
                    format!("{} has enough {} already", p.first, n.to_lowercase())
                }
            }
            CondKind::Skill { skill, min } => format!("Needs {} level {}", d.skills[skill.i()].name, min),
            CondKind::Trait { any, none } => {
                if any.is_empty() {
                    format!("Not something for the {}", names(none))
                } else {
                    format!("Only for the {}", names(any))
                }
            }
            CondKind::Hour { from, to } => {
                let clock = |h: f32| format!("{:02}:{:02}", h as u32, (h.fract() * 60.0).round() as u32);
                format!("Only between {} and {}", clock(*from), clock(*to))
            }
            CondKind::Season { any } => format!("Only in {}", any.join(" or ")),
            CondKind::Money { min, .. } => format!("Costs {}", *min as i32),
            CondKind::Mood { any, .. } => format!(
                "Has to feel {}",
                any.iter().map(|m| d.moods[m.i()].name.to_lowercase()).collect::<Vec<_>>().join(" or ")
            ),
            CondKind::Moodlet { .. } => "Not in the right state for that".into(),
            CondKind::State { .. } => "Not possible with it right now".into(),
            CondKind::Dirt { .. } => "It is clean enough".into(),
            CondKind::HasTag { tag } => format!("Needs a {} here", tag.name(&d.names).replace('_', " ")),
            CondKind::Job { has: true } => "Needs a job first".into(),
            CondKind::Job { has: false } => format!("{} has a job already", p.first),
            CondKind::Homework { .. } => "No homework to do".into(),
            CondKind::SomebodyIn { .. } => "Nobody is at home anywhere".into(),
            CondKind::Birthday { .. } => "Not their birthday".into(),
            CondKind::Found { .. } => "There is something they have not noticed yet".into(),
            CondKind::GhostHere {} => "Nobody is there. Probably".into(),
            CondKind::AtHome { is: true } => "Only at home".into(),
            CondKind::AtHome { .. } => "Not at home".into(),
            CondKind::Indoors { is: true } => "Only indoors".into(),
            CondKind::Indoors { .. } => "Only outdoors".into(),
            CondKind::BillsDue { .. } => "Nothing to pay".into(),
            CondKind::Stage { .. } => format!("{} is the wrong age for that", p.first),
            CondKind::Alone { is: true } => "Wants to be alone for that".into(),
            CondKind::Alone { .. } => "Needs company".into(),
            CondKind::PeopleHome { .. } => "Not enough people here".into(),
            CondKind::ItemAge { .. } => "Not yet".into(),
            CondKind::ItemOk { is: true } => "It has gone off".into(),
            CondKind::ItemOk { .. } => "It is still good".into(),
            CondKind::Friend { min, .. } => {
                if self.friend(pid, t.id()) < *min {
                    format!("They do not know each other well enough ({:.0} friendship needed)", min)
                } else {
                    format!("They like each other too much for that")
                }
            }
            CondKind::Romance { min, .. } => {
                if self.romance(pid, t.id()) < *min {
                    format!("There is not enough of a spark ({:.0} romance needed)", min)
                } else {
                    "They are past that".into()
                }
            }
            CondKind::Met { is: true } => format!("{} has not met {}", p.first, them),
            CondKind::Met { .. } => format!("{} already knows {}", p.first, them),
            CondKind::Family { is: true } => "Only within the family".into(),
            CondKind::Family { .. } => "They are family".into(),
            CondKind::Partner { is: true } => "They are not together".into(),
            CondKind::Partner { .. } => "They are together already".into(),
            CondKind::Married { is: true } => "They are not married".into(),
            CondKind::Married { .. } => "They are married already".into(),
            CondKind::Engaged { is: true } => "They are not engaged".into(),
            CondKind::Engaged { .. } => "They are engaged already".into(),
            CondKind::BondDays { min } => {
                let had = self.rel(pid, t.id()).map(|r| (self.tick - r.bond_since) as f32 / TICKS_PER_DAY as f32).unwrap_or(0.0);
                let left = (min - had).max(0.0).ceil();
                format!("Too soon: give it {} more", if left <= 1.0 { "a day".into() } else { format!("{left:.0} days") })
            }
            CondKind::Single { is: true } => format!("{} is with somebody", p.first),
            CondKind::Single { .. } => format!("{} is single", p.first),
            CondKind::CouldLove { .. } => "That is not on the cards for these two".into(),
            CondKind::SameHome { is: true } => format!("{} does not live here", them),
            CondKind::SameHome { .. } => "They live together already".into(),
            CondKind::TheirStage { .. } => format!("{} is the wrong age for that", them),
            CondKind::TheirMood { .. } => format!("{} is not in the mood", them),
            CondKind::TheirNeed { .. } => format!("{} does not need that", them),
            CondKind::TheirSkill { skill, min } => {
                format!("{} would need {} level {}", them, d.skills[skill.i()].name, min)
            }
            CondKind::TheyFeel { feeling, .. } | CondKind::IFeel { feeling, .. } => {
                format!("It is not about \"{}\"", d.feelings[feeling.i()].name.to_lowercase())
            }
        }
    }

    /// Good leftovers in a fridge.
    pub fn stock(&self, d: &Defs, fridge: u32) -> usize {
        self.items_in(fridge).filter(|i| d.item(i.def).tags.contains(&d.k.tag_food) && i.claim == 0).count()
    }
}
