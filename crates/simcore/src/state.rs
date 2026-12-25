//! The whole world: everything that is saved, plus derived data that is not.
use crate::cache::LotCache;
use crate::clock::*;
use crate::defs::Defs;
use crate::keys::*;
use crate::math::*;
use crate::nav::Scratch;
use crate::person::Person;
use crate::place::{Item, ItemLoc, Lot, Object};
use crate::rng::Rng;
use crate::table::{HasId, Table};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub const SAVE_VERSION: u32 = 1;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// 0 none, 1 needs only, 2 full
    pub autonomy: u8,
    /// "short", "normal", "long", "off"
    pub lifespan: String,
    /// Can people die of hunger, age...
    pub death: bool,
    /// Neighbours' lives move on by themselves (babies, moves).
    pub neighbours: bool,
    /// How fast people age, on top of `lifespan`: 1 = normal, 0 = not at all.
    pub ageing: f32,
    pub fires: bool,
    #[serde(default = "yes")]
    pub ghosts: bool,
    /// The household the player looks after.
    pub active: u32,
    /// The played household marries, moves, takes jobs and has children without asking.
    pub free_life_choices: bool,
}
fn yes() -> bool {
    true
}
impl Default for Settings {
    fn default() -> Self {
        Settings { autonomy: 2, lifespan: "normal".into(), death: true, neighbours: true, ageing: 1.0, fires: true, ghosts: true, active: 0, free_life_choices: false }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Bills {
    pub due: i32,
    /// Tick the oldest unpaid bill arrived.
    pub since: u32,
    /// 0 fine, 1 reminded, 2 power off, 3 water off, 4 repayment plan
    pub stage: u8,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Household {
    pub id: u32,
    pub name: String,
    pub lot: u32,
    pub members: Vec<u32>,
    pub funds: i32,
    pub bills: Bills,
    pub power: bool,
    pub water: bool,
    #[serde(default = "auto")]
    pub autonomy: u8,
    /// Money still owed to the council's repayment plan, taken from wages.
    #[serde(default)]
    pub debt: i32,
    /// Last money movements: tick, amount, why.
    #[serde(default)]
    pub ledger: Vec<(u32, i32, String)>,
    #[serde(default)]
    pub meals: u32,
    /// Groceries in the house, in money's worth; cooking uses them before it costs anything.
    #[serde(default)]
    pub pantry: i32,
    /// At the guest house, paying by the night.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub lodging: bool,
    /// Furniture they wanted but found no place for, and when to look again.
    #[serde(default)]
    pub no_room: Vec<(ObjKey, u32)>,
}
fn auto() -> u8 {
    255
}
impl HasId for Household {
    fn id(&self) -> u32 {
        self.id
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Bond {
    #[default]
    None,
    Dating,
    Engaged,
    Married,
    Ex,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Feeling {
    pub def: FeelKey,
    /// Who feels it (about the other one).
    pub of: u32,
    pub until: u32,
    pub cause: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Rel {
    /// a < b
    pub a: u32,
    pub b: u32,
    pub friend: f32,
    pub romance: f32,
    pub met: u32,
    pub last: u32,
    pub bond: Bond,
    pub kissed: bool,
    /// When they became what they are to each other; 0 = before the story began.
    #[serde(default)]
    pub bond_since: u32,
    /// Romance and friendship won on day `day`.
    #[serde(default)]
    pub day: u32,
    #[serde(default)]
    pub won: f32,
    #[serde(default)]
    pub warm: f32,
    /// Lines these two have used lately.
    #[serde(default)]
    pub said: Vec<u32>,
    #[serde(default)]
    pub feelings: Vec<Feeling>,
    /// Socials used lately: which, when, how often in a row.
    #[serde(default)]
    pub recent: Vec<(SocialKey, u32, u8)>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Member {
    pub id: u32,
    /// Standing in the circle, or busy with something and only talking.
    pub standing: bool,
    pub x: f32,
    pub z: f32,
    pub since: u32,
    pub ready: bool,
    /// Socials the player asked for.
    #[serde(default)]
    pub asked: Vec<(SocialKey, u32)>,
    #[serde(default)]
    pub patience: f32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Conv {
    pub id: u32,
    pub lot: u32,
    pub level: u8,
    pub x: f32,
    pub z: f32,
    pub members: Vec<Member>,
    pub speaker: u32,
    pub to: u32,
    pub social: SocialKey,
    /// 0 pause, 1 speaking, 2 reaction, 3 pair scene
    pub phase: u8,
    pub until: u32,
    pub started: u32,
    pub turns: u32,
    /// warm, funny, deep, tense, awkward, flirty, dull
    pub tone: [f32; 7],
    pub landed: bool,
    pub ends: u32,
    /// The line being said was asked for by the player.
    #[serde(default)]
    pub ordered: bool,
}
impl HasId for Conv {
    fn id(&self) -> u32 {
        self.id
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Pair {
    pub id: u32,
    pub a: u32,
    pub b: u32,
    pub anim: [AnimKey; 2],
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
    pub dist: f32,
    pub begun: u32,
    /// Start tick of both clips, 0 while they walk to their marks.
    pub t0: u32,
    pub dur: u32,
    pub conv: u32,
}
impl HasId for Pair {
    fn id(&self) -> u32 {
        self.id
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Street {
    pub nodes: Vec<[f32; 2]>,
    pub edges: Vec<[u32; 2]>,
    /// Where people wait for the bus out of town. None: they vanish at their own gate.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stops: Vec<[f32; 2]>,
    /// How the streets look: roads, sidewalks, crossings, props... Passed through to clients, see docs/API.md.
    #[serde(flatten)]
    pub looks: std::collections::BTreeMap<String, Value>,
}

/// Counted, never acted upon.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Counters {
    pub waits: u32,
    pub detours: u32,
    pub squeezes: u32,
    pub nudges: u32,
    pub teleports: u32,
    pub failed_paths: u32,
    pub failed_actions: u32,
    pub finished_actions: u32,
    pub meals: u32,
    pub burnt: u32,
    pub accidents: u32,
    pub deaths: std::collections::BTreeMap<String, u32>,
    pub births: u32,
    pub fired: u32,
    pub promotions: u32,
    pub socials: u32,
    pub pairs: u32,
    pub cutoffs: u32,
    pub rescues: u32,
    /// Level 4: orders at counters, visits, guests turned away, parties by kind and tier, weddings, break-ups...
    pub more: std::collections::BTreeMap<String, u32>,
}
impl Counters {
    pub fn add(&mut self, key: &str) {
        *self.more.entry(key.to_string()).or_insert(0) += 1;
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Notice {
    pub t: u32,
    pub kind: String,
    pub text: String,
    #[serde(default)]
    pub who: u32,
    pub home: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Legacy {
    pub heir: u32,
    /// Name of the one who left it.
    pub from: String,
    pub part: i32,
    /// Parts still to come.
    pub left: u8,
}

/// Something done to somebody or something unasked: whose turn it was does not matter, only that it was done.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Tried {
    pub act: ActKey,
    pub target: u32,
    pub t: u32,
    /// How often in a row it was called for again soon after.
    pub n: u8,
}

#[derive(Default, Serialize, Deserialize)]
pub struct World {
    pub version: u32,
    pub name: String,
    pub tick: u32,
    pub rng: Rng,
    pub next_id: u32,
    /// Static world revision: walls, floors, placements.
    pub rev: u32,
    pub settings: Settings,
    pub street: Street,
    pub lots: Table<Lot>,
    pub homes: Table<Household>,
    pub people: Table<Person>,
    pub objects: Table<Object>,
    pub items: Table<Item>,
    pub convs: Table<Conv>,
    pub pairs: Table<Pair>,
    pub rels: Vec<Rel>,
    pub notices: Vec<Notice>,
    #[serde(default)]
    pub parties: Table<crate::party::Party>,
    #[serde(default)]
    pub clubs: Vec<crate::clubs::Club>,
    /// Paintings, novels, songs, programs.
    #[serde(default)]
    pub works: Table<crate::works::Work>,
    #[serde(default)]
    pub ghosts: Vec<crate::ghosts::Ghost>,
    /// The town paper, last 200 lines.
    #[serde(default)]
    pub paper: Vec<Notice>,
    /// Funerals to come: tick, grave, who.
    #[serde(default)]
    pub rites: Vec<(u32, u32, u32)>,
    /// Questions waiting for the player, and what was asked lately: kind, who, other, until.
    #[serde(default)]
    pub decisions: Vec<crate::decide::Decision>,
    #[serde(default)]
    pub asked: Vec<(String, u32, u32, u32)>,
    /// What the dead have left to somebody in town, paid in weekly parts.
    #[serde(default)]
    pub legacies: Vec<Legacy>,
    /// Caring and tidying done lately, so that nobody does in vain what was done a moment ago.
    #[serde(default)]
    pub tried: Vec<Tried>,
    pub count: Counters,

    /// What the last build command has spoilt.
    #[serde(skip)]
    pub warnings: Vec<Value>,
    #[serde(skip)]
    pub cache: Vec<LotCache>,
    #[serde(skip)]
    pub scratch: Scratch,
    #[serde(skip)]
    pub events: Vec<Value>,
    /// Objects whose moving parts changed since the last snapshot.
    #[serde(skip)]
    pub touched: std::collections::BTreeSet<u32>,
    #[serde(skip)]
    pub undo: Vec<crate::build::Undo>,
    #[serde(skip)]
    pub redo: Vec<crate::build::Undo>,
    /// Where everyone is, for cheap closeness checks. Parallel to `people`.
    #[serde(skip)]
    pub spots: Vec<Whereabouts>,
    /// Keep events for a reader (off in soak runs).
    #[serde(skip)]
    pub listen: bool,
}
impl Default for Rng {
    fn default() -> Self {
        Rng::new(1)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Whereabouts {
    pub id: u32,
    pub lot: u32,
    pub l: u8,
    pub here: bool,
    pub moving: bool,
    pub p: V2,
}

impl World {
    pub fn new_id(&mut self) -> u32 {
        self.next_id += 1;
        self.next_id
    }
    pub fn p(&self, id: u32) -> &Person {
        self.people.get(id).expect("person id")
    }
    pub fn pm(&mut self, id: u32) -> &mut Person {
        self.people.get_mut(id).expect("person id")
    }
    pub fn hour(&self) -> f32 {
        hour(self.tick)
    }
    pub fn lot(&self, id: u32) -> Option<&Lot> {
        self.lots.get(id)
    }
    pub fn cache(&self, lot: u32) -> Option<&LotCache> {
        self.cache.iter().find(|c| c.lot == lot)
    }
    pub fn home_of(&self, pid: u32) -> Option<&Household> {
        self.people.get(pid).and_then(|p| self.homes.get(p.home))
    }
    pub fn home_lot(&self, pid: u32) -> u32 {
        self.home_of(pid).map(|h| h.lot).unwrap_or(0)
    }
    /// The household living on a lot.
    pub fn home_on(&self, lot: u32) -> Option<&Household> {
        self.homes.iter().find(|h| h.lot == lot && lot != 0)
    }

    pub fn rebuild_lot(&mut self, d: &Defs, lot: u32) {
        let Some(l) = self.lots.get(lot) else { return };
        let objs: Vec<&Object> = self.objects.iter().filter(|o| o.lot == lot).collect();
        let c = LotCache::build(d, l, &objs);
        match self.cache.iter().position(|c| c.lot == lot) {
            Some(i) => self.cache[i] = c,
            None => self.cache.push(c),
        }
    }
    /// Everything derived, from scratch. After loading and after creating a world.
    pub fn rebuild(&mut self, d: &Defs) {
        self.cache.clear();
        for id in self.lots.iter().map(|l| l.id).collect::<Vec<_>>() {
            self.rebuild_lot(d, id);
        }
        self.spots.clear();
        for i in 0..self.people.0.len() {
            self.spots.push(Whereabouts::default());
            self.mark(i);
        }
        for p in self.people.iter_mut() {
            p.time_use.resize(d.activities.len(), 0);
            p.skills.resize(d.skills.len(), 0.0);
        }
    }
    /// Copy a person's place into the compact list. Call after any change of place.
    pub fn mark(&mut self, i: usize) {
        let p = &self.people.0[i];
        self.spots[i] = Whereabouts {
            id: p.id,
            lot: p.lot,
            l: p.l,
            here: p.present() && p.carrier == 0,
            moving: p.walk.is_some(),
            p: p.pos(),
        };
    }
    pub fn mark_id(&mut self, id: u32) {
        if let Some(i) = self.people.index(id) {
            self.mark(i);
        }
    }

    pub fn room_of(&self, lot: u32, l: u8, p: V2) -> u16 {
        match (self.cache(lot), self.lot(lot)) {
            (Some(c), Some(o)) => c.room_at(l, o.local(p)),
            _ => 0,
        }
    }
    pub fn indoors(&self, lot: u32, l: u8, p: V2) -> bool {
        let r = self.room_of(lot, l, p) as usize;
        self.cache(lot).and_then(|c| c.rooms.get(r)).is_some_and(|r| !r.outside)
    }
    pub fn person_room(&self, pid: u32) -> u16 {
        let p = self.p(pid);
        self.room_of(p.lot, p.l, p.pos())
    }
    pub fn outside(&self, lot: u32, room: u16) -> bool {
        self.cache(lot).and_then(|c| c.rooms.get(room as usize)).is_none_or(|r| r.outside)
    }

    pub fn event(&mut self, v: Value) {
        if self.listen {
            self.events.push(v);
        }
    }
    pub fn notice(&mut self, kind: &str, who: u32, text: String) {
        let home = self.people.get(who).map(|p| p.home).unwrap_or(0);
        self.notice_home(kind, who, home, text);
    }
    pub fn notice_home(&mut self, kind: &str, who: u32, home: u32, text: String) {
        self.event(json!({"t": self.tick, "k": "notice", "kind": kind, "who": who, "home": home, "text": text}));
        if matches!(kind, "love" | "baby" | "birthday" | "death" | "family") {
            self.news(kind, who, home, text.clone());
        }
        self.notices.push(Notice { t: self.tick, kind: kind.into(), text, who, home });
        if self.notices.len() > 60 {
            self.notices.remove(0);
        }
    }

    /// Items resting on an object's surfaces.
    pub fn items_on(&self, obj: u32) -> impl Iterator<Item = &Item> {
        self.items.iter().filter(move |i| matches!(i.loc, ItemLoc::On(o, _, _) if o == obj))
    }
    pub fn items_in(&self, obj: u32) -> impl Iterator<Item = &Item> {
        self.items.iter().filter(move |i| i.loc == ItemLoc::In(obj))
    }
    /// Is a surface point free of items and of small objects?
    pub fn point_free(&self, obj: u32, s: u8, p: u8) -> bool {
        !self.items.iter().any(|i| i.loc == ItemLoc::On(obj, s, p))
            && !self
                .objects
                .get(obj)
                .and_then(|o| self.cache(o.lot))
                .is_some_and(|c| c.perched.contains(&(obj, s, p)))
    }
    /// Place, level and height of an item.
    pub fn item_place(&self, d: &Defs, it: &Item) -> Option<(u32, u8, V2, f32)> {
        match &it.loc {
            ItemLoc::Hand(p) => self.people.get(*p).map(|p| (p.lot, p.l, p.pos(), 1.0)),
            ItemLoc::On(o, s, q) => {
                let o = self.objects.get(*o)?;
                let (p, y) = o.surface_point(d, *s as usize, *q as usize)?;
                Some((o.lot, o.level, p, y))
            }
            ItemLoc::In(o) => self.objects.get(*o).map(|o| (o.lot, o.level, o.pos(), 1.0)),
            ItemLoc::Floor { lot, level, x, z } => Some((*lot, *level, v2(*x, *z), 0.0)),
        }
    }

    pub fn rel_ix(&self, a: u32, b: u32) -> Result<usize, usize> {
        let k = (a.min(b), a.max(b));
        self.rels.binary_search_by(|r| (r.a, r.b).cmp(&k))
    }
    pub fn rel(&self, a: u32, b: u32) -> Option<&Rel> {
        self.rel_ix(a, b).ok().map(|i| &self.rels[i])
    }
    pub fn friend(&self, a: u32, b: u32) -> f32 {
        self.rel(a, b).map(|r| r.friend).unwrap_or(0.0)
    }
    pub fn romance(&self, a: u32, b: u32) -> f32 {
        self.rel(a, b).map(|r| r.romance).unwrap_or(0.0)
    }
    /// The relationship, created on first contact.
    pub fn rel_mut(&mut self, a: u32, b: u32) -> &mut Rel {
        debug_assert!(a != b);
        let i = match self.rel_ix(a, b) {
            Ok(i) => i,
            Err(i) => {
                let r = Rel { a: a.min(b), b: a.max(b), met: self.tick, last: self.tick, ..Default::default() };
                self.rels.insert(i, r);
                i
            }
        };
        &mut self.rels[i]
    }

    /// Whoever else is on the same lot and visible.
    pub fn others_here(&self, pid: u32) -> Vec<u32> {
        let lot = self.p(pid).lot;
        self.spots.iter().filter(|s| s.here && s.lot == lot && s.id != pid).map(|s| s.id).collect()
    }
}
