//! Every way to change the world from outside. See docs/API.md for examples.
use crate::defs::*;
use crate::keys::*;
use crate::person::*;
use crate::state::*;
use crate::worldfile::{HomeFile, PersonFile, TieFile};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

fn plain() -> [SurfKey; 2] {
    [SurfKey::NONE; 2]
}
fn times() -> f32 {
    1.0
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case", deny_unknown_fields)]
pub enum Command {
    // People
    Queue {
        person: u32,
        interaction: String,
        #[serde(default)]
        object: u32,
        #[serde(default)]
        item: u32,
        #[serde(default)]
        target: u32,
        #[serde(default)]
        choice: String,
        /// Drop everything else first.
        #[serde(default)]
        now: bool,
    },
    Social { person: u32, target: u32, social: String },
    Go { person: u32, x: f32, z: f32, #[serde(default)] level: u8 },
    /// order 0 or left out = what they do now; otherwise an id from the queue.
    Cancel { person: u32, #[serde(default)] order: u32 },
    CancelAll { person: u32 },
    /// `lot` 0 = to my home; another lot = meet there.
    Invite { person: u32, guest: u32, #[serde(default)] lot: u32, #[serde(default)] stay: bool },
    AnswerDoor { person: u32, guest: u32 },
    TurnAway { person: u32, guest: u32 },
    AskLeave { person: u32, guest: u32 },
    Call { person: u32, target: u32 },
    Travel { people: Vec<u32>, lot: u32 },
    HostParty { person: u32, kind: String, #[serde(default)] guests: Vec<u32>, #[serde(default)] hours_from_now: f32, #[serde(default)] lot: u32 },
    CancelParty { party: u32 },
    JoinClub { person: u32, club: String },
    LeaveClub { person: u32, club: String },
    Plead { person: u32, target: u32 },
    Extinguish { person: u32, object: u32 },
    Adopt { person: u32, stage: Stage },
    Retire { person: u32 },
    SplitHousehold { people: Vec<u32>, #[serde(default)] lot: u32, #[serde(default)] name: String },
    MergeHouseholds { from: u32, into: u32 },
    AcceptJob { person: u32, career: String },
    QuitJob { person: u32 },
    PayBills { home: u32 },
    /// Answer a question of the query `decisions`.
    Decide { decision: u32, option: String },
    PinWant { person: u32, want: String, pinned: bool },
    DropWant { person: u32, want: String },
    SetAmbition { person: u32, ambition: String },
    /// What a lot is like, up to three (data/lot_traits.json).
    SetLotTraits { lot: u32, traits: Vec<String> },
    SellWork { work: u32 },
    PublishWork { work: u32 },
    /// Without `at` ([x, z], town metres) a free piece of wall is looked for.
    HangWork { work: u32, #[serde(default)] at: Option<[f32; 2]>, #[serde(default)] rot: u8, #[serde(default)] level: u8 },
    /// `drop`: for a new leaf, the trait to give up.
    BuyPerk { person: u32, perk: String, #[serde(default)] drop: String },
    SetLooks { person: u32, #[serde(default)] appearance: Value, #[serde(default)] outfit: String, #[serde(default)] first: String, #[serde(default)] last: String },
    // Settings
    SetAutonomy { #[serde(default)] person: u32, #[serde(default)] home: u32, level: u8 },
    Settings { #[serde(default)] autonomy: Option<u8>, #[serde(default)] lifespan: Option<String>, #[serde(default)] death: Option<bool>, #[serde(default)] neighbours: Option<bool>, #[serde(default)] active: Option<u32>, #[serde(default)] ageing: Option<f32>, #[serde(default)] fires: Option<bool>, #[serde(default)] ghosts: Option<bool>, #[serde(default)] free_life_choices: Option<bool> },
    // Households
    CreatePerson { #[serde(default)] home: u32, person: Box<PersonIn> },
    CreateHousehold { name: String, #[serde(default)] lot: u32, #[serde(default)] funds: Option<i32>, #[serde(default)] people: Vec<PersonIn>, #[serde(default)] ties: Vec<TieIn> },
    ImportCast { #[serde(default)] cast: String, #[serde(default)] file: Option<Value>, #[serde(default)] homes: std::collections::BTreeMap<String, u32> },
    ImportHousehold { file: Value, #[serde(default)] lot: u32 },
    ImportLot { file: Value, lot: u32 },
    RandomPerson { stage: Stage },
    /// `swap`: whoever lives there moves to the house left behind (or to the guest house).
    MoveIn { home: u32, lot: u32, #[serde(default)] swap: bool },
    /// `lot` = where to; without one, only with `homeless`: true (see lodge.rs).
    MoveOut { home: u32, #[serde(default)] lot: u32, #[serde(default)] homeless: bool },
    MovePerson { person: u32, home: u32 },
    // Building and buying
    Place { lot: u32, def: ObjKey, x: f32, z: f32, #[serde(default)] rot: u8, #[serde(default)] level: u8, #[serde(default)] swatch: String },
    Move { object: u32, x: f32, z: f32, #[serde(default)] rot: u8, #[serde(default)] level: u8 },
    Sell { object: u32 },
    Recolour { object: u32, swatch: String },
    Wall { lot: u32, from: [i32; 2], to: [i32; 2], #[serde(default)] level: u8, #[serde(default = "plain")] paint: [SurfKey; 2] },
    Room { lot: u32, rect: [i32; 4], #[serde(default)] level: u8, #[serde(default = "plain")] paint: [SurfKey; 2], #[serde(default)] floor: SurfKey },
    DeleteWall { lot: u32, from: [i32; 2], to: [i32; 2], #[serde(default)] level: u8 },
    /// along: "x" or "z"
    Opening { lot: u32, at: [i32; 2], along: String, def: ObjKey, #[serde(default)] swatch: String, #[serde(default)] level: u8 },
    DeleteOpening { lot: u32, at: [i32; 2], along: String, #[serde(default)] level: u8 },
    Floor { lot: u32, rect: [i32; 4], #[serde(default)] mat: SurfKey, #[serde(default)] level: u8 },
    PaintWall { lot: u32, from: [i32; 2], to: [i32; 2], side: usize, mat: SurfKey, #[serde(default)] level: u8 },
    PaintRoom { lot: u32, at: [i32; 2], mat: SurfKey, #[serde(default)] level: u8 },
    Roof { lot: u32, roof: Value },
    Levels { lot: u32, levels: u8 },
    RenameLot { lot: u32, name: String },
    Undo {},
    Redo {},
    // Minds
    MindAttach { person: u32 },
    MindRelease { person: u32, #[serde(default)] plan: Vec<IntentionIn> },
    Mind { person: u32, act: crate::mind::MindAct },
    // For tests and tools
    Debug { what: String, #[serde(default)] person: u32, #[serde(default)] home: u32, #[serde(default)] key: String, #[serde(default = "times")] value: f32 },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IntentionIn {
    pub what: String,
    pub weight: f32,
    #[serde(default)]
    pub hours: f32,
}

/// A person as the creator sends it: the same format as in world files, kept as JSON for the log.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PersonIn(pub Value);

/// A tie inside the household being made, by number in `people`.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TieIn {
    pub between: [usize; 2],
    pub friend: f32,
    pub romance: f32,
    pub bond: Bond,
    pub parent: bool,
}

fn roof_ok(r: &Value) -> bool {
    r.as_object().is_some_and(|m| {
        m.iter().all(|(k, v)| match k.as_str() {
            "pitch" => v.as_f64().is_some_and(|x| (0.0..=70.0).contains(&x)),
            "overhang" => v.as_f64().is_some_and(|x| (0.0..=3.0).contains(&x)),
            "color" => v.as_str().is_some_and(|c| c.len() == 7 && c.starts_with('#') && c[1..].chars().all(|x| x.is_ascii_hexdigit())),
            _ => k.len() < 24 && (v.is_string() && v.as_str().unwrap().len() < 24 || v.is_number() || v.is_boolean()),
        })
    })
}

impl PersonIn {
    fn read(&self) -> Result<PersonFile, String> {
        take_missing();
        let p: PersonFile = serde_json::from_value(self.0.clone()).map_err(|e| format!("person: {e}"))?;
        match take_missing().first() {
            Some(m) => Err(format!("person: {m}")),
            None => Ok(p),
        }
    }
}

const QUEUE_MAX: usize = 8;
const OUTFITS: [&str; 8] = ["everyday", "work", "sleep", "sport", "swim", "bath", "formal", "party"];

impl World {
    pub fn alive(&self, pid: u32) -> Result<&Person, String> {
        match self.people.get(pid) {
            Some(p) if !p.dead => Ok(p),
            Some(p) => Err(format!("{} has passed on", p.first)),
            None => Err("There is no such person".into()),
        }
    }

    /// Add an order from the player or an outside mind.
    pub fn enqueue(&mut self, d: &Defs, pid: u32, mut o: Order, now: bool) -> Result<u32, String> {
        self.alive(pid)?;
        let p = self.p(pid);
        let waiting = p.queue.iter().filter(|q| q.source == o.source).count();
        if waiting >= QUEUE_MAX {
            return Err(format!("{} has enough to do already", p.first));
        }
        if p.out {
            return Err(format!("{} is away", p.first));
        }
        if p.stage == Stage::Baby {
            return Err(format!("{} is a baby and does as they please", p.first));
        }
        match self.allowed(d, pid, o.act, o.target) {
            // They will stand in line.
            Err(why) if o.source == Source::Player && World::just_taken(&why) => o.expires = self.tick + 1_200,
            r => r?,
        }
        let id = self.new_id();
        o.id = id;
        let src = o.source;
        if now {
            self.pm(pid).queue.clear();
        }
        let p = self.pm(pid);
        // Orders outrank whatever they thought of themselves, but wait for duties already waiting.
        p.queue.retain(|q| q.source != Source::Auto);
        p.queue.push(o);
        let own_idea = p.action.is_some() && matches!(p.mode(), Source::Auto) && p.pair == 0;
        if own_idea || now {
            self.interrupt(d, pid);
        }
        let t = self.tick;
        let p = self.pm(pid);
        if p.action.is_none() && p.shift.is_none() {
            // An idle stroll stops too.
            if p.walk.take().is_some() {
                p.y = 0.0;
            }
            p.next = t + 1;
        }
        self.mark_id(pid);
        let _ = src;
        Ok(id)
    }

    /// Ask for a particular social action: at once if they are already talking, else walk over first.
    pub fn ask_social(&mut self, d: &Defs, pid: u32, to: u32, s: SocialKey, source: Source) -> Result<u32, String> {
        self.alive(pid)?;
        self.alive(to)?;
        if pid == to {
            return Err("Talking to oneself needs no help".into());
        }
        let def = &d.socials[s.i()];
        let (p, q) = (self.p(pid), self.p(to));
        if !def.ages.contains(&p.stage) || !def.to.contains(&q.stage) {
            return Err("They are the wrong age for that".into());
        }
        if let Some(why) = self.unmet(d, pid, Target::Person(to), &def.when) {
            return Err(why);
        }
        if p.conv != 0 && p.conv == q.conv {
            if let Some(m) = self.convs.get_mut(p.conv).and_then(|c| c.members.iter_mut().find(|m| m.id == pid)) {
                if m.asked.len() >= QUEUE_MAX {
                    return Err("One thing at a time".into());
                }
                m.asked.push((s, to));
                return Ok(0);
            }
        }
        let act = d.act_named("chat").ok_or("Nobody knows how to talk")?;
        let o = Order { act, target: Target::Person(to), source, social: s, ..Default::default() };
        self.enqueue(d, pid, o, false)
    }

    pub fn cancel(&mut self, d: &Defs, pid: u32, order: u32) -> Result<(), String> {
        self.alive(pid)?;
        let p = self.p(pid);
        let current = p.action.as_ref().map(|a| a.order.id);
        if order == 0 || current == Some(order) {
            if p.out {
                return Err(format!("{} is away", p.first));
            }
            if current.is_none() {
                return Err(format!("{} is not doing anything", p.first));
            }
            // Calling off work means staying at home.
            let duty = p.mode() == Source::Duty;
            let act = p.acting();
            self.interrupt(d, pid);
            if self.p(pid).conv != 0 {
                self.leave_conv(d, pid);
            }
            if duty && act.is_some() && (act == d.act_named("go_to_work") || act == d.act_named("go_to_school")) {
                self.pm(pid).job.as_mut().map(|j| j.until = 0);
                self.missed_shift(d, pid);
            }
            return Ok(());
        }
        let p = self.pm(pid);
        let n = p.queue.len();
        p.queue.retain(|o| o.id != order);
        if p.queue.len() == n {
            return Err("That is not in the queue".into());
        }
        Ok(())
    }

    pub fn run(&mut self, d: &Defs, c: Command) -> Result<Value, String> {
        let ok = Ok(json!({"ok": true}));
        match c {
            Command::Queue { person, interaction, object, item, target, choice, now } => {
                let act = d.act_named(&interaction).ok_or(format!("There is no interaction called \"{interaction}\""))?;
                if d.act(act).hidden {
                    return Err("That cannot be ordered".into());
                }
                let t = match (object, item, target) {
                    (0, 0, 0) => Target::None,
                    (o, 0, 0) => Target::Object(o),
                    (0, i, 0) => Target::Item(i),
                    (0, 0, p) => Target::Person(p),
                    _ => return Err("Give one of object, item or target".into()),
                };
                let fits = self.fits(d, act, t);
                if !fits {
                    return Err(format!("\"{}\" does not work on that", d.act(act).name));
                }
                let o = Order { act, target: t, source: Source::Player, choice, ..Default::default() };
                Ok(json!({"order": self.enqueue(d, person, o, now)?}))
            }
            Command::Social { person, target, social } => {
                let s = SocialKey::find(&d.names, &social).ok_or(format!("There is no social action called \"{social}\""))?;
                Ok(json!({"order": self.ask_social(d, person, target, s, Source::Player)?}))
            }
            Command::Go { person, x, z, level } => {
                let (x0, z0, x1, z1) = self.lots.iter().fold((f32::MAX, f32::MAX, f32::MIN, f32::MIN), |b, l| (b.0.min(l.x), b.1.min(l.z), b.2.max(l.x + l.w as f32), b.3.max(l.z + l.d as f32)));
                if x < x0 - 60.0 || z < z0 - 60.0 || x > x1 + 60.0 || z > z1 + 60.0 {
                    return Err("That is far outside the town".into());
                }
                let act = d.act_named("go_here").ok_or("Nobody knows how to walk")?;
                let o = Order { act, source: Source::Player, choice: format!("{x},{z},{level}"), ..Default::default() };
                Ok(json!({"order": self.enqueue(d, person, o, false)?}))
            }
            Command::Cancel { person, order } => {
                self.cancel(d, person, order)?;
                ok
            }
            Command::CancelAll { person } => {
                self.alive(person)?;
                self.pm(person).queue.clear();
                let _ = self.cancel(d, person, 0);
                ok
            }
            Command::Invite { person, guest, lot, stay } => {
                self.invite(d, person, guest, lot, stay)?;
                ok
            }
            Command::AnswerDoor { person, guest } => {
                self.answer_door(d, person, guest, true)?;
                ok
            }
            Command::TurnAway { person, guest } => {
                self.answer_door(d, person, guest, false)?;
                ok
            }
            Command::AskLeave { person, guest } => {
                let s = SocialKey::find(&d.names, "ask_leave").ok_or("Nobody is that rude")?;
                Ok(json!({"order": self.ask_social(d, person, guest, s, Source::Player)?}))
            }
            Command::Call { person, target } => {
                self.may_invite(person, target, "phone")?;
                let act = d.act_named("phone_up").ok_or("There is no telephone")?;
                let o = Order { act, target: Target::Person(target), source: Source::Player, ..Default::default() };
                Ok(json!({"order": self.enqueue(d, person, o, false)?}))
            }
            Command::Travel { people, lot } => {
                self.travel(d, &people, lot)?;
                ok
            }
            Command::HostParty { person, kind, guests, hours_from_now, lot } => Ok(json!({"party": self.host_party(d, person, &kind, guests, hours_from_now, lot)?})),
            Command::JoinClub { person, club } => {
                self.join_club(d, person, &club)?;
                ok
            }
            Command::LeaveClub { person, club } => {
                self.leave_club(d, person, &club)?;
                ok
            }
            Command::CancelParty { party } => {
                self.cancel_party(d, party)?;
                ok
            }
            Command::Plead { person, target } => {
                let q = self.alive(target)?;
                if q.dying == 0 || q.pled {
                    return Err("There is nothing to plead for".into());
                }
                let act = d.act_named("plead").ok_or("Nobody listens")?;
                self.alive(person)?;
                if self.p(person).lot != self.p(target).lot || !self.p(person).present() {
                    return Err(format!("{} is not there", self.p(person).first));
                }
                self.order_now(d, person, act, Target::Person(target), Source::Player);
                ok
            }
            Command::Extinguish { person, object } => {
                let o = self.objects.get(object).ok_or("There is no such object")?;
                if o.fire <= 0.0 {
                    return Err("It is not on fire".into());
                }
                let lot = o.lot;
                let act = d.act_named("extinguish").ok_or("There is no extinguisher")?;
                if self.alive(person)?.lot != lot || self.p(person).stage < Stage::Teen {
                    return Err(format!("{} cannot help", self.p(person).first));
                }
                self.order_now(d, person, act, Target::Object(object), Source::Player);
                ok
            }
            Command::Adopt { person, stage } => {
                self.adopt(d, person, stage)?;
                ok
            }
            Command::Retire { person } => {
                self.retire(d, person)?;
                ok
            }
            Command::SplitHousehold { people, lot, name } => Ok(json!({"home": self.split_household(d, &people, lot, &name)?})),
            Command::MergeHouseholds { from, into } => {
                self.merge_households(d, from, into)?;
                ok
            }
            Command::AcceptJob { person, career } => {
                self.alive(person)?;
                let k = CareerKey::find(&d.names, &career).ok_or(format!("There is no career called \"{career}\""))?;
                if d.careers[k.i()].kind == "school" {
                    return Err("School finds its own pupils".into());
                }
                self.hire(d, person, k)?;
                ok
            }
            Command::QuitJob { person } => {
                self.alive(person)?;
                self.quit(d, person)?;
                ok
            }
            Command::Decide { decision, option } => {
                self.decide(d, decision, &option)?;
                ok
            }
            Command::PayBills { home } => Ok(json!({"paid": self.pay_bills(d, home)?})),
            Command::PinWant { person, want, pinned } => {
                self.alive(person)?;
                let k = WantKey::find(&d.names, &want).ok_or("There is no such wish")?;
                let w = self.pm(person).wants.iter_mut().find(|w| w.def == k).ok_or("They do not wish for that")?;
                w.pinned = pinned;
                ok
            }
            Command::DropWant { person, want } => {
                self.alive(person)?;
                let k = WantKey::find(&d.names, &want).ok_or("There is no such wish")?;
                self.pm(person).wants.retain(|w| w.def != k);
                ok
            }
            Command::SetAmbition { person, ambition } => {
                self.alive(person)?;
                self.set_ambition(d, person, &ambition)?;
                ok
            }
            Command::BuyPerk { person, perk, drop } => {
                self.alive(person)?;
                self.buy_perk(d, person, &perk, &drop)
            }
            Command::SetLotTraits { lot, traits } => {
                self.set_lot_traits(d, lot, &traits)?;
                ok
            }
            Command::SellWork { work } => Ok(json!({"pay": self.sell_work(d, work)?})),
            Command::PublishWork { work } => Ok(json!({"pay": self.publish_work(d, work)?})),
            Command::HangWork { work, at, rot, level } => Ok(json!({"object": self.hang_work(d, work, at.map(|a| (a[0], a[1], rot, level)))?})),
            Command::SetLooks { person, appearance, outfit, first, last } => {
                self.alive(person)?;
                let (first, last) = (crate::sane::name(&first)?, crate::sane::name(&last)?);
                if !appearance.is_null() && !appearance.is_object() {
                    return Err("That is not a description of somebody's looks".into());
                }
                if !outfit.is_empty() && !OUTFITS.contains(&outfit.as_str()) {
                    return Err(format!("Clothes are for {}", OUTFITS.join(", ")));
                }
                let p = self.pm(person);
                if !appearance.is_null() {
                    p.appearance = appearance;
                }
                if !outfit.is_empty() {
                    p.outfit = outfit;
                }
                if !first.trim().is_empty() {
                    p.first = first.trim().into();
                }
                if !last.trim().is_empty() {
                    p.last = last.trim().into();
                }
                ok
            }
            Command::SetAutonomy { person, home, level } => {
                if level > 2 && level != 255 {
                    return Err("Autonomy is 0 (none), 1 (needs only) or 2 (full)".into());
                }
                if person != 0 {
                    self.alive(person)?;
                    self.pm(person).autonomy = level;
                } else {
                    self.homes.get_mut(home).ok_or("There is no such household")?.autonomy = level;
                }
                ok
            }
            Command::Settings { autonomy, lifespan, death, neighbours, active, ageing, fires, ghosts, free_life_choices } => {
                if lifespan.as_ref().is_some_and(|l| !["short", "normal", "long", "off"].contains(&l.as_str())) {
                    return Err("Lifespan is short, normal, long or off".into());
                }
                if active.is_some_and(|a| a != 0 && self.homes.get(a).is_none()) {
                    return Err("There is no such household".into());
                }
                let s = &mut self.settings;
                s.ageing = ageing.map(|a| a.clamp(0.0, 10.0)).unwrap_or(s.ageing);
                s.fires = fires.unwrap_or(s.fires);
                s.ghosts = ghosts.unwrap_or(s.ghosts);
                s.free_life_choices = free_life_choices.unwrap_or(s.free_life_choices);
                if let Some(a) = autonomy {
                    s.autonomy = a.min(2);
                }
                s.lifespan = lifespan.unwrap_or(std::mem::take(&mut s.lifespan));
                s.death = death.unwrap_or(s.death);
                s.neighbours = neighbours.unwrap_or(s.neighbours);
                self.settings.active = active.unwrap_or(self.settings.active);
                ok
            }
            Command::CreatePerson { home, person } => {
                let f = person.read()?;
                if home != 0 && self.homes.get(home).is_none() {
                    return Err("There is no such household".into());
                }
                if self.homes.get(home).is_some_and(|h| h.members.len() >= 8) {
                    return Err("The house is full: eight is the most".into());
                }
                let id = self.add_from_file(d, &f, home)?;
                if self.lodging(id) {
                    self.lodge(d, id);
                }
                self.rev += 1;
                Ok(json!({"person": id}))
            }
            Command::CreateHousehold { name, lot, funds, people, ties } => {
                if people.len() > 8 {
                    return Err("Eight people at most".into());
                }
                let files = people.iter().map(|p| p.read()).collect::<Result<Vec<_>, _>>()?;
                if files.is_empty() {
                    return Err("A household needs somebody in it".into());
                }
                if !files.iter().any(|f| f.stage >= Stage::Teen) {
                    return Err("Somebody in the household has to be at least a teenager".into());
                }
                if funds.is_some_and(|f| !(0..=1_000_000).contains(&f)) {
                    return Err("A household starts with between 0 and 1000000".into());
                }
                let mut name = crate::sane::name(&name)?;
                if name.is_empty() {
                    name = files.iter().map(|f| f.last.trim()).find(|l| !l.is_empty()).unwrap_or("New").to_string();
                }
                if lot != 0 {
                    self.vacant(lot)?;
                }
                let funds = funds.unwrap_or(20_000 + 2_000 * (files.len() as i32 - 1).max(0));
                let ties = ties.into_iter().map(|t| TieFile { between: t.between, friend: t.friend, romance: t.romance, bond: t.bond, parent: t.parent }).collect();
                let id = self.add_home(d, &HomeFile { name, funds, people: files, ties, ..Default::default() }, lot)?;
                let ids = self.homes.get(id).unwrap().members.clone();
                if lot == 0 {
                    for x in &ids {
                        self.lodge(d, *x);
                    }
                }
                self.rev += 1;
                Ok(json!({"home": id, "people": ids}))
            }
            Command::ImportCast { cast, file, homes } => self.import_cast(d, &cast, file, &homes),
            Command::ImportHousehold { file, lot } => self.import_household(d, &file, lot),
            Command::ImportLot { file, lot } => {
                self.import_lot(d, &file, lot)?;
                ok
            }
            Command::RandomPerson { stage } => {
                // Only a suggestion for the creator: nothing is placed.
                let p = self.random_person(d, stage, "");
                Ok(json!({"first": p.first, "last": p.last, "pronoun": p.pronoun, "stage": p.stage, "traits": p.traits,
                    "likes": p.likes, "turn_ons": p.turn_ons, "turn_offs": p.turn_offs, "appearance": p.appearance}))
            }
            Command::MoveIn { home, lot, swap } => {
                if swap {
                    self.swap_homes(d, home, lot)?;
                } else {
                    self.move_into(d, home, lot)?;
                }
                ok
            }
            Command::MoveOut { home, lot, homeless } => self.move_out(d, home, lot, homeless),
            Command::MovePerson { person, home } => {
                self.alive(person)?;
                if self.homes.get(home).ok_or("There is no such household")?.members.len() >= 8 {
                    return Err("The house is full: eight is the most".into());
                }
                self.move_person(d, person, home);
                ok
            }
            Command::Place { lot, def, x, z, rot, level, swatch } => {
                if def.is_none() {
                    return Err("There is no such object".into());
                }
                let name = d.obj(def).name.clone();
                let home = self.home_on(lot).map(|h| h.id).unwrap_or(0);
                let ids = self.edit(d, lot, &name, |w| w.place(d, lot, def, level, x, z, rot, &swatch))?;
                self.want_own(d, home, def);
                Ok(json!({"object": ids[0]}))
            }
            Command::Move { object, x, z, rot, level } => {
                let lot = self.objects.get(object).ok_or("There is no such object")?.lot;
                self.edit(d, lot, "moving", |w| w.move_object(d, object, level, x, z, rot))?;
                ok
            }
            Command::Sell { object } => {
                let o = self.objects.get(object).ok_or("There is no such object")?;
                let (lot, name) = (o.lot, format!("sold {}", d.obj(o.def).name));
                self.edit(d, lot, &name, |w| w.sell(d, object))?;
                ok
            }
            Command::Recolour { object, swatch } => {
                let lot = self.objects.get(object).ok_or("There is no such object")?.lot;
                self.edit(d, lot, "new colour", |w| w.recolour(d, object, &swatch))?;
                ok
            }
            Command::Wall { lot, from, to, level, paint } => {
                self.edit(d, lot, "walls", |w| w.build_wall(d, lot, level, from, to, paint))?;
                ok
            }
            Command::Room { lot, rect, level, paint, floor } => {
                self.edit(d, lot, "a room", |w| w.build_room(d, lot, level, rect, paint, floor))?;
                ok
            }
            Command::DeleteWall { lot, from, to, level } => {
                self.edit(d, lot, "walls removed", |w| w.unbuild_wall(d, lot, level, from, to))?;
                ok
            }
            Command::Opening { lot, at, along, def, swatch, level } => {
                if def.is_none() {
                    return Err("There is no such door or window".into());
                }
                let dir = (along == "z") as u8;
                self.edit(d, lot, "doors and windows", |w| w.open_wall(d, lot, level, at, dir, def, &swatch))?;
                ok
            }
            Command::DeleteOpening { lot, at, along, level } => {
                let dir = (along == "z") as u8;
                self.edit(d, lot, "doors and windows", |w| w.close_wall(d, lot, level, at, dir))?;
                ok
            }
            Command::Floor { lot, rect, mat, level } => {
                self.edit(d, lot, "flooring", |w| w.lay_floor(d, lot, level, rect, mat))?;
                ok
            }
            Command::PaintWall { lot, from, to, side, mat, level } => {
                self.edit(d, lot, "paint", |w| w.paint_run(d, lot, level, from, to, side, mat))?;
                ok
            }
            Command::PaintRoom { lot, at, mat, level } => {
                self.edit(d, lot, "paint", |w| w.paint_room(d, lot, level, at, mat))?;
                ok
            }
            Command::Roof { lot, roof } => {
                if !roof_ok(&roof) {
                    return Err("A roof has a style (gable, hip, flat ...), a pitch from 0 to 70, an overhang from 0 to 3 and a color like #8a4a3a".into());
                }
                self.edit(d, lot, "roof", |w| {
                    w.lots.get_mut(lot).ok_or("There is no such lot")?.roof = roof;
                    Ok((0, vec![]))
                })?;
                ok
            }
            Command::Levels { lot, levels } => {
                self.edit(d, lot, "storeys", |w| w.set_levels(lot, levels))?;
                ok
            }
            Command::RenameLot { lot, name } => {
                let name = crate::sane::name(&name)?;
                if name.is_empty() {
                    return Err("A place needs a name".into());
                }
                self.lots.get_mut(lot).ok_or("There is no such lot")?.name = name;
                self.rev += 1;
                ok
            }
            Command::Undo {} => {
                self.step_back(d, false)?;
                ok
            }
            Command::Redo {} => {
                self.step_back(d, true)?;
                ok
            }
            Command::MindAttach { person } => {
                self.alive(person)?;
                self.pm(person).minded = true;
                ok
            }
            Command::MindRelease { person, plan } => {
                self.alive(person)?;
                let t = self.tick;
                let p = self.pm(person);
                p.minded = false;
                p.plan = plan
                    .into_iter()
                    .take(12)
                    .map(|i| Intention {
                        what: i.what,
                        weight: i.weight.clamp(-1.0, 3.0),
                        until: t + (if i.hours > 0.0 { i.hours.min(72.0) } else { 24.0 } * 600.0) as u32,
                    })
                    .collect();
                p.next = p.next.min(t + 1);
                ok
            }
            Command::Mind { person, act } => self.mind_act(d, person, act),
            Command::Debug { what, person, home, key, value } => self.debug(d, &what, person, home, &key, value),
        }
    }

    /// Is this the kind of thing the interaction works on?
    pub fn fits(&self, d: &Defs, act: ActKey, t: Target) -> bool {
        match (&d.act(act).on, t) {
            (On::Me, Target::None) | (On::Person, Target::Person(_)) => true,
            (On::Broken, Target::Object(o)) => self.objects.get(o).is_some_and(|o| o.broken),
            (On::Tag(l), Target::Object(o)) => {
                self.objects.get(o).is_some_and(|o| l.list().iter().any(|x| d.obj(o.def).has(*x)))
            }
            (On::Item(l), Target::Item(i)) => {
                self.items.get(i).is_some_and(|i| l.list().iter().any(|x| d.item(i.def).tags.contains(x)))
            }
            _ => false,
        }
    }

    pub fn vacant(&self, lot: u32) -> Result<(), String> {
        let l = self.lot(lot).ok_or("There is no such lot")?;
        if l.kind != "home" {
            return Err(format!("{} is not a home", l.name));
        }
        match self.home_on(lot) {
            Some(h) => Err(format!("The {} household lives there", h.name)),
            None => Ok(()),
        }
    }

    /// Set-up shortcuts for tests, tools and cheats.
    fn debug(&mut self, d: &Defs, what: &str, pid: u32, home: u32, key: &str, v: f32) -> Result<Value, String> {
        if what != "ghost" && pid != 0 || ["need", "skill", "moodlet", "performance", "birthday", "die", "due", "friend", "romance", "break"].contains(&what) {
            self.alive(pid)?;
        }
        match what {
            "fire" => {
                let id: u32 = key.parse().map_err(|_| "key must be an object id")?;
                if !self.ignite(d, id) {
                    return Err("That does not burn".into());
                }
            }
            "dying" => self.start_dying(d, pid, if key.is_empty() { "old age" } else { key }),
            "ghost" => {
                if !self.raise_ghost(d, pid) {
                    return Err("They have no reason to come back".into());
                }
            }
            "fear" => {
                let k = FearKey::find(&d.names, key).ok_or("There is no such fear")?;
                if !self.p(pid).fears.iter().any(|f| f.def == k) {
                    self.give_fear(d, pid, k);
                }
            }
            "cake" => self.pm(pid).cake = true,
            "need" => {
                let n = NEEDS.iter().find(|n| n.id() == key).ok_or("There is no such need")?;
                self.pm(pid).needs[n.i()] = v.clamp(0.0, 100.0);
            }
            "skill" => {
                let k = SkillKey::find(&d.names, key).ok_or("There is no such skill")?;
                let l = (v as usize).min(10);
                self.pm(pid).skills[k.i()] = if l == 0 { 0.0 } else { LEVELS[l - 1] + 1.0 };
            }
            "funds" => self.homes.get_mut(home).ok_or("There is no such household")?.funds = v as i32,
            "moodlet" => {
                let k = BuffKey::find(&d.names, key).ok_or("There is no such moodlet")?;
                self.buff(d, pid, k, 0, "");
            }
            "performance" => self.pm(pid).job.as_mut().ok_or("They have no job")?.performance = v.clamp(0.0, 100.0),
            "birthday" => self.birthday(d, pid),
            "die" => self.die(d, pid, if key.is_empty() { "old age" } else { key }),
            "due" => {
                let other = self.p(pid).partner;
                if other == 0 {
                    return Err("There is no partner".into());
                }
                self.try_for_baby(d, pid, other);
                let t = self.tick;
                for q in [pid, other] {
                    if let Some(p) = self.people.get_mut(q) {
                        if p.due != 0 {
                            p.due = t + 1;
                        }
                    }
                }
            }
            "friend" | "romance" => {
                let to: u32 = key.parse().map_err(|_| "key must be the other person's id")?;
                self.alive(to)?;
                if what == "romance" && !self.both_grown(pid, to) {
                    return Err("Only between grown-ups".into());
                }
                let r = self.rel_mut(pid, to);
                if what == "friend" {
                    r.friend = v.clamp(-100.0, 100.0);
                } else {
                    r.romance = v.clamp(-100.0, 100.0);
                }
            }
            "break" => {
                let id: u32 = key.parse().map_err(|_| "key must be an object id")?;
                self.objects.get(id).ok_or("There is no such object")?;
                self.break_object(d, pid, id);
            }
            _ => return Err(format!("Unknown debug command \"{what}\"")),
        }
        Ok(json!({"ok": true}))
    }
}
