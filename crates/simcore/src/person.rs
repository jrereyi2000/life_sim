//! One person's state. Behaviour lives in the other modules.
use crate::defs::Stage;
use crate::keys::*;
use crate::math::*;
use crate::table::HasId;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Posture {
    #[default]
    Stand,
    Sit,
    Lie,
}
impl Posture {
    pub fn id(self) -> &'static str {
        ["stand", "sit", "lie"][self as usize]
    }
}

/// A corner of a walk, in world metres. `lot` 0 is the street.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub struct Way {
    pub x: f32,
    pub z: f32,
    pub l: u8,
    pub lot: u32,
}
impl Way {
    pub fn at(p: V2, l: u8, lot: u32) -> Way {
        Way { x: p.x, z: p.z, l, lot }
    }
    pub fn p(&self) -> V2 {
        v2(self.x, self.z)
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Walk {
    pub path: Vec<Way>,
    pub i: usize,
    /// Metres per second.
    pub speed: f32,
    /// Ticks spent waiting for somebody.
    pub wait: u16,
    /// Stages of getting unstuck used on this walk.
    pub stuck: u8,
    /// Passing through people is allowed until this tick (last resort before moving them).
    pub squeeze: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Playing {
    pub id: AnimKey,
    pub t0: u32,
    pub dur: u32,
    #[serde(rename = "loop")]
    pub looped: bool,
    /// Object whose hands/look targets apply, with slot.
    #[serde(default)]
    pub obj: u32,
    #[serde(default)]
    pub slot: u8,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Shift {
    pub to: Posture,
    pub t0: u32,
    pub dur: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Buff {
    pub def: BuffKey,
    /// 0 = until its source ends.
    pub until: u32,
    pub since: u32,
    pub n: f32,
    /// Fills {who} / {what} in the cause.
    #[serde(default)]
    pub who: u32,
    #[serde(default)]
    pub what: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    Player,
    Mind,
    /// Work, school, being called to dinner.
    Duty,
    #[default]
    Auto,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Target {
    #[default]
    None,
    Object(u32),
    Item(u32),
    Person(u32),
}
impl Target {
    pub fn id(self) -> u32 {
        match self {
            Target::None => 0,
            Target::Object(i) | Target::Item(i) | Target::Person(i) => i,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Order {
    pub id: u32,
    pub act: ActKey,
    pub target: Target,
    pub source: Source,
    /// Recipe id, career id... whatever the interaction's `choices` offers.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub choice: String,
    /// For talking: what to say first.
    #[serde(default)]
    pub social: SocialKey,
    /// Dropped if not begun by then (0 = never).
    #[serde(default)]
    pub expires: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Bound {
    pub obj: u32,
    /// 255 = no slot
    pub slot: u8,
}

/// The interaction being carried out.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Action {
    pub order: Order,
    pub pc: u16,
    pub phase: u8,
    pub started: u32,
    pub t0: u32,
    /// Objects for the roles; index 0 is the target object.
    pub roles: Vec<Bound>,
    /// Item in use, and all items this action made.
    pub item: u32,
    pub made: Vec<u32>,
    /// Object values to put back at the end.
    pub undo: Vec<(u32, String, f32)>,
    /// While a loop runs: earliest and latest end.
    pub looping: bool,
    pub lo: u32,
    pub hi: u32,
    pub recipe: RecipeKey,
    pub n: f32,
    pub outfit: Option<String>,
    pub cancel: bool,
    pub tries: u8,
    /// What it has turned into, for captions: "going to the café". Empty = as the interaction says.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub caption: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Job {
    pub career: CareerKey,
    pub rank: usize,
    /// 0..100; promotion at 100, trouble at 0.
    pub performance: f32,
    pub hired: u32,
    /// Day index of the last shift attended or missed.
    pub last_day: u32,
    pub warnings: u8,
    /// Minutes of the daily task done since the last shift.
    pub task: f32,
    /// Tick at which today's shift ends while at work, else 0.
    pub until: u32,
    pub came: u32,
    /// Days off taken in a row / still owed.
    #[serde(default)]
    pub leave: u8,
    #[serde(default)]
    pub homework: f32,
    /// Which of the career's shifts.
    #[serde(default)]
    pub shift: u8,
    /// Trouble so far: 1 warned, 2 paid less, 3 demoted, then the door. Good shifts wear it off.
    #[serde(default)]
    pub strikes: u8,
    #[serde(default)]
    pub good: u8,
    /// How strong the career's own mood was on arriving (0 = another mood): that is what one can prepare for.
    #[serde(default)]
    pub right: u8,
}
impl Job {
    /// The first day on the lowest step.
    pub fn new(career: CareerKey, hired: u32) -> Job {
        Job { career, rank: 0, performance: 45.0, hired, last_day: 0, warnings: 0, task: 0.0, until: 0, came: 0, leave: 2, homework: 0.0, shift: 0, strikes: 0, good: 0, right: 0 }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Want {
    pub def: WantKey,
    pub got: u32,
    #[serde(default)]
    pub who: u32,
    #[serde(default)]
    pub pinned: bool,
    pub since: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Entry {
    pub t: u32,
    /// 1 small, 5 life-changing
    pub w: u8,
    pub text: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Recent {
    pub act: ActKey,
    pub activity: ActivityKey,
    pub t: u32,
}

/// Being in somebody else's home.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Guest {
    pub lot: u32,
    /// The household visited, and the person they came for (0 = whoever opens).
    pub home: u32,
    pub host: u32,
    /// 0 on the way, 1 at the door, 2 let in, 3 turned away
    pub state: u8,
    /// When they rang, or came in.
    pub since: u32,
    /// Time to think of leaving, once in.
    pub until: u32,
    /// Staying the night.
    #[serde(default)]
    pub night: bool,
}

/// A leaning an outside mind left behind.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Intention {
    /// Interaction id, activity id, or "talk:<person id>"
    pub what: String,
    pub weight: f32,
    pub until: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Piece {
    pub kind: String,
    pub progress: f32,
    pub quality: f32,
    pub label: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Person {
    pub id: u32,
    pub first: String,
    pub last: String,
    /// "she", "he" or "they"
    pub pronoun: String,
    pub home: u32,
    pub stage: Stage,
    /// Days lived in this stage.
    pub age: f32,
    /// Day of life (in the elder stage) at which the light goes out.
    pub lifespan: f32,
    pub dead: bool,
    #[serde(default)]
    pub died: u32,
    #[serde(default)]
    pub cause: String,
    pub appearance: Value,
    pub outfit: String,
    /// Pronouns this person can fall for; empty = nobody.
    pub likes: Vec<String>,
    /// Traits that charm / annoy this person.
    pub turn_ons: Vec<TraitKey>,
    pub turn_offs: Vec<TraitKey>,
    pub traits: Vec<TraitKey>,

    pub lot: u32,
    pub l: u8,
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
    /// Height offset while on stairs.
    #[serde(default)]
    pub y: f32,
    /// At work or away: not in the visible town.
    pub out: bool,
    pub posture: Posture,
    /// Object and slot taken.
    pub slot: Option<(u32, u8)>,
    pub shift: Option<Shift>,
    pub walk: Option<Walk>,
    pub anim: Option<Playing>,
    pub up: Option<Playing>,
    pub look: Option<[f32; 3]>,
    /// Item ids in the right and left hand; babies are carried through `carrier`.
    pub hands: [u32; 2],
    /// Babies and toddlers: the person holding them.
    #[serde(default)]
    pub carrier: u32,
    /// Children: waiting for this person, who is looking after them.
    #[serde(default)]
    pub tended: u32,

    pub needs: [f32; 6],
    pub buffs: Vec<Buff>,
    pub mood: MoodKey,
    pub ms: u8,
    /// Hours spent with an empty stomach.
    pub starving: f32,
    /// Which band each need is in, 255 = the good one.
    #[serde(default)]
    pub band: [u8; 6],
    /// No urgent interruptions before this tick.
    #[serde(default)]
    pub urged: u32,
    pub asleep: bool,

    /// Practice minutes per skill.
    #[serde(with = "skill_map")]
    pub skills: Vec<f32>,
    pub job: Option<Job>,
    pub sparks: u32,
    pub wants: Vec<Want>,
    /// Ambitions taken up; the last one is the current one.
    #[serde(default)]
    pub lives: Vec<crate::ambition::Life>,
    #[serde(default)]
    pub perks: Vec<PerkKey>,
    #[serde(default)]
    pub finds: Vec<crate::finds::Found>,
    #[serde(default)]
    pub fears: Vec<crate::fears::Fear>,
    pub diary: Vec<Entry>,
    /// For tonight's diary, the lines used lately (hashes), and the last day written about.
    #[serde(default)]
    pub notes: Vec<crate::diary::Note>,
    #[serde(default)]
    pub said: Vec<u32>,
    #[serde(default)]
    pub wrote: u32,
    pub pieces: Vec<Piece>,

    pub parents: Vec<u32>,
    pub children: Vec<u32>,
    pub partner: u32,
    /// Ticks: baby due, 0 = no.
    pub due: u32,
    #[serde(default)]
    pub other_parent: u32,

    pub queue: Vec<Order>,
    pub action: Option<Action>,
    pub conv: u32,
    pub pair: u32,
    pub recent: Vec<Recent>,
    /// Interactions that failed lately: do not try again until.
    pub avoid: Vec<(ActKey, u32, u32)>,
    pub plan: Vec<Intention>,
    /// Driven from outside through the mind interface.
    pub minded: bool,
    /// 0 none, 1 needs only, 2 full, 255 = as the household setting
    pub autonomy: u8,
    /// Words an outside mind wants said next.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub line: String,
    /// Next tick at which the action or the wits need attention.
    pub next: u32,
    /// Out visiting or in a venue: not before this tick will they think of going home.
    #[serde(default)]
    pub stay: u32,
    /// The party they are invited to and attending, 0 = none.
    #[serde(default)]
    pub party: u32,
    #[serde(default)]
    pub guest: Option<Guest>,
    /// Lives in the next town and comes by bus.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub regular: Option<crate::regulars::Regular>,
    /// Walking with others: nobody faster than this (0 = own pace). Ends on arrival.
    #[serde(default)]
    pub pace: f32,
    /// Grown a stage older today: candles are due.
    #[serde(default)]
    pub cake: bool,
    /// Tick at which they die unless somebody pleads for them, 0 = not dying.
    #[serde(default)]
    pub dying: u32,
    /// The one plea has been used.
    #[serde(default)]
    pub pled: bool,
    /// Left town for good (`dead` is set too, so nothing looks for them).
    #[serde(default)]
    pub gone: bool,
    /// Daily pension after retiring, 0 = not retired.
    #[serde(default)]
    pub pension: i32,
    /// Life stage of the child being adopted, when `due` is an adoption.
    #[serde(default)]
    pub adopting: Option<Stage>,
    /// Lots visited lately, for variety: lot, tick.
    #[serde(default)]
    pub trips: Vec<(u32, u32)>,
    /// Work that was interrupted: interaction, target, minutes already done, expiry.
    pub unfinished: Vec<(ActKey, Target, f32, u32)>,

    /// Need decay per minute awake and asleep, from life stage and traits.
    #[serde(skip)]
    pub rate: [[f32; 6]; 2],
    /// How much this person likes each activity, from traits.
    #[serde(skip)]
    pub like: Vec<f32>,
    /// Minutes per activity, for reports only.
    #[serde(skip)]
    pub time_use: Vec<u32>,
}

impl HasId for Person {
    fn id(&self) -> u32 {
        self.id
    }
}

impl Person {
    pub fn pos(&self) -> V2 {
        v2(self.x, self.z)
    }
    pub fn name(&self) -> String {
        format!("{} {}", self.first, self.last)
    }
    pub fn has(&self, t: TraitKey) -> bool {
        !t.is_none() && self.traits.contains(&t)
    }
    pub fn has_buff(&self, b: BuffKey) -> bool {
        self.buffs.iter().any(|x| x.def == b)
    }
    pub fn present(&self) -> bool {
        !self.dead && !self.out
    }
    pub fn moving(&self) -> bool {
        self.walk.is_some()
    }
    pub fn acting(&self) -> Option<ActKey> {
        self.action.as_ref().map(|a| a.order.act)
    }
    pub fn mode(&self) -> Source {
        self.action.as_ref().map(|a| a.order.source).unwrap_or(Source::Auto)
    }
    pub fn holding(&self) -> bool {
        self.hands[0] != 0 || self.hands[1] != 0
    }
    pub fn skill_minutes(&self, k: SkillKey) -> f32 {
        self.skills.get(k.i()).copied().unwrap_or(0.0)
    }
    pub fn skill(&self, k: SkillKey) -> u8 {
        level_of(self.skill_minutes(k))
    }
    pub fn relation_words(&self) -> (&'static str, &'static str, &'static str) {
        match self.pronoun.as_str() {
            "she" => ("she", "her", "her"),
            "he" => ("he", "him", "his"),
            _ => ("they", "them", "their"),
        }
    }
}

/// Minutes of practice needed for levels 1 to 10.
pub const LEVELS: [f32; 10] = [40.0, 120.0, 260.0, 470.0, 760.0, 1150.0, 1650.0, 2300.0, 3100.0, 4100.0];
pub fn level_of(minutes: f32) -> u8 {
    LEVELS.iter().take_while(|m| minutes >= **m).count() as u8
}

/// Skills are saved by name, so adding or removing one does not scramble old files.
mod skill_map {
    use crate::keys::SkillKey;
    use serde::{Deserialize, Deserializer, Serializer};
    pub fn serialize<S: Serializer>(v: &[f32], s: S) -> Result<S::Ok, S::Error> {
        s.collect_seq(v.iter().enumerate().filter(|(_, x)| **x > 0.0).map(|(i, x)| (SkillKey(i as u16), *x)))
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<f32>, D::Error> {
        let l = Vec::<(SkillKey, f32)>::deserialize(d)?;
        let mut out = vec![];
        for (k, x) in l {
            if !k.is_none() {
                if out.len() <= k.i() {
                    out.resize(k.i() + 1, 0.0);
                }
                out[k.i()] = x;
            }
        }
        Ok(out)
    }
}
