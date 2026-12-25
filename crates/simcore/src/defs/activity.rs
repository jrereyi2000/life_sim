//! Interactions, social actions, activities and the conditions that gate them.
use super::people::{Need, Stage};
use super::steps::{Op, StepDef};
use crate::keys::*;
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;

/// A broad kind of doing, used for variety, traits, wants and time-use reports.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActivityDef {
    pub id: String,
    pub name: String,
    /// Hours until doing it again feels fresh. 0 = never stale (sleep, toilet...).
    #[serde(default)]
    pub stale: f32,
    /// Counts as free time for telling people apart.
    #[serde(default)]
    pub leisure: bool,
    /// Moves energy and hygiene faster (1 = normal).
    #[serde(default = "one")]
    pub effort: f32,
}
fn one() -> f32 {
    1.0
}
fn lo() -> f32 {
    -1e9
}
fn hi() -> f32 {
    1e9
}
fn yes() -> bool {
    true
}

/// A condition plus the sentence shown when it is not met.
#[derive(Clone, Debug, Deserialize)]
#[serde(try_from = "Value")]
pub struct Cond {
    pub kind: CondKind,
    pub why: Option<String>,
}
impl TryFrom<Value> for Cond {
    type Error = String;
    fn try_from(mut v: Value) -> Result<Self, String> {
        let why = v
            .as_object_mut()
            .ok_or("a condition must look like {\"if\": ...}")?
            .remove("why")
            .and_then(|w| w.as_str().map(|s| s.to_string()));
        let kind = serde_json::from_value(v).map_err(|e| format!("in a condition: {e}"))?;
        Ok(Cond { kind, why })
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "if", rename_all = "snake_case", deny_unknown_fields)]
pub enum CondKind {
    Not { cond: Box<Cond> },
    Any { of: Vec<Cond> },
    /// My need is between min and max.
    Need { need: Need, #[serde(default = "lo")] min: f32, #[serde(default = "hi")] max: f32 },
    Skill { skill: SkillKey, min: u8 },
    /// I have any of these traits (or none of those).
    Trait { #[serde(default)] any: Vec<TraitKey>, #[serde(default)] none: Vec<TraitKey> },
    Hour { from: f32, to: f32 },
    Season { any: Vec<String> },
    Money { #[serde(default = "lo")] min: f32, #[serde(default = "hi")] max: f32 },
    Mood { #[serde(default)] any: Vec<MoodKey>, #[serde(default)] none: Vec<MoodKey> },
    Moodlet { any: Vec<BuffKey> },
    /// A number stored on the target object ("on", "growth", "stock"...).
    State { key: String, #[serde(default = "lo")] min: f32, #[serde(default = "hi")] max: f32 },
    Dirt { #[serde(default = "lo")] min: f32, #[serde(default = "hi")] max: f32 },
    /// There is an object with this tag on the lot.
    HasTag { tag: Tag },
    Job { has: bool },
    Homework { due: bool },
    AtHome { is: bool },
    /// It is my birthday and the candles are not out yet.
    Birthday { is: bool },
    /// A ghost is about on this lot. The menu does not mention it otherwise.
    GhostHere {},
    /// I have this on my shelf (data/finds.json). The menu does not mention it otherwise.
    Found { find: FindKey },
    /// Somebody awake is at home on another lot.
    SomebodyIn { is: bool },
    Indoors { is: bool },
    BillsDue { is: bool },
    Stage { any: Vec<Stage> },
    Alone { is: bool },
    PeopleHome { min: usize },
    /// The number the last "call" step left behind.
    Result { is: f32 },
    /// About the target item.
    ItemAge { #[serde(default = "lo")] min: f32, #[serde(default = "hi")] max: f32 },
    ItemOk { is: bool },
    /// About the target person.
    Friend { #[serde(default = "lo")] min: f32, #[serde(default = "hi")] max: f32 },
    Romance { #[serde(default = "lo")] min: f32, #[serde(default = "hi")] max: f32 },
    Met { is: bool },
    Family { is: bool },
    Partner { is: bool },
    Married { is: bool },
    Engaged { is: bool },
    /// Days since they became what they are to each other (a couple, engaged).
    BondDays { min: f32 },
    Single { is: bool },
    /// Both grown up, not related, and open to someone like the other.
    CouldLove { is: bool },
    SameHome { is: bool },
    TheirStage { any: Vec<Stage> },
    TheirMood { any: Vec<MoodKey> },
    TheirNeed { need: Need, #[serde(default = "lo")] min: f32, #[serde(default = "hi")] max: f32 },
    TheirSkill { skill: SkillKey, min: u8 },
    TheyFeel { feeling: FeelKey, #[serde(default = "yes")] is: bool },
    IFeel { feeling: FeelKey, #[serde(default = "yes")] is: bool },
}

#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
pub enum OneOrMany<T> {
    One(T),
    Many(Vec<T>),
}
impl<T> Default for OneOrMany<T> {
    fn default() -> Self {
        OneOrMany::Many(vec![])
    }
}
impl<T: Clone> OneOrMany<T> {
    pub fn list(&self) -> Vec<T> {
        match self {
            OneOrMany::One(t) => vec![t.clone()],
            OneOrMany::Many(v) => v.clone(),
        }
    }
}

/// What an interaction is offered on.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum On {
    /// Objects with any of these tags.
    Tag(OneOrMany<Tag>),
    /// Items with any of these tags.
    Item(OneOrMany<Tag>),
    /// Another person.
    Person,
    /// Oneself: needs no object.
    Me,
    /// Any broken object.
    Broken,
}
impl On {
    pub fn tags(&self) -> Vec<Tag> {
        match self {
            On::Tag(t) | On::Item(t) => t.list(),
            _ => vec![],
        }
    }
}

/// An extra object an interaction needs, found near its target.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct RoleDef {
    pub tag: OneOrMany<Tag>,
    /// Slot id or kind ("stand", "sit", "lie"). Empty = no slot is taken.
    pub slot: String,
    /// Greatest distance in metres from the target (or from me when there is no target).
    pub within: f32,
    /// The slot must look towards the target.
    pub facing: bool,
    /// The seat must have a free place on a table in front of it.
    pub table: bool,
    pub optional: bool,
    /// Prefer a high value of this stat.
    pub best: String,
    /// It must have a free surface point.
    pub surface: bool,
    /// Not looked for at the start: a "call" step picks it.
    pub later: bool,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AutoDef {
    /// Rough total gain, 0..100 per need. This is the advertisement.
    pub offers: BTreeMap<Need, f32>,
    /// The same for the target person's needs: caring for somebody.
    pub for_them: BTreeMap<Need, f32>,
    /// Appeal even when no need asks for it.
    pub base: f32,
    /// [from hour, to hour, multiplier]
    pub hours: Vec<[f32; 3]>,
    pub moods: BTreeMap<MoodKey, f32>,
    pub traits: BTreeMap<TraitKey, f32>,
    pub stages: BTreeMap<Stage, f32>,
    /// Only considered while the need is below the value.
    pub only_below: BTreeMap<Need, f32>,
    /// Minutes before the same person does it on their own again.
    pub cooldown: f32,
    /// How many of a household may do things of this `group` at once.
    pub limit: usize,
    /// Practising this skill is part of the point: people prefer skills they are good at.
    pub skill: SkillKey,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InteractionDef {
    pub id: String,
    /// Menu text.
    pub name: String,
    /// "cooking dinner": what the person is doing, for panels and logs.
    pub doing: String,
    #[serde(default)]
    pub desc: String,
    #[serde(default)]
    pub icon: String,
    pub activity: ActivityKey,
    pub on: On,
    #[serde(default = "grown_ages")]
    pub ages: Vec<Stage>,
    #[serde(default)]
    pub when: Vec<Cond>,
    /// Others keep out of the room, and there is embarrassment if they do not.
    #[serde(default)]
    pub private: bool,
    /// People can talk while doing this.
    #[serde(default)]
    pub chatty: bool,
    /// Never shown in menus: run by the game itself.
    #[serde(default)]
    pub hidden: bool,
    /// Household coordination group, see auto.limit.
    #[serde(default)]
    pub group: String,
    /// Usable although the object is broken, dirty or unpowered.
    #[serde(default)]
    pub anyway: bool,
    /// Works without power: bread does not need a plug.
    #[serde(default)]
    pub cold: bool,
    #[serde(default)]
    pub roles: BTreeMap<String, RoleDef>,
    pub steps: Vec<StepDef>,
    /// "recipe:meal" etc: the menu lists one line per choice.
    #[serde(default)]
    pub choices: String,
    /// Offered again (with its progress) after an interruption.
    #[serde(default)]
    pub resume: bool,
    pub auto: Option<AutoDef>,
    #[serde(skip)]
    pub role_list: Vec<(String, RoleDef)>,
    #[serde(skip)]
    pub ops: Vec<Op>,
    /// The kind of work a step of it makes, if any.
    #[serde(skip)]
    pub piece: String,
}
pub fn grown_ages() -> Vec<Stage> {
    vec![Stage::Teen, Stage::YoungAdult, Stage::Adult, Stage::Elder]
}
fn talkers() -> Vec<Stage> {
    vec![Stage::Child, Stage::Teen, Stage::YoungAdult, Stage::Adult, Stage::Elder]
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Outcome {
    pub friend: f32,
    pub romance: f32,
    pub company: f32,
    pub fun: f32,
    /// Moodlet for the speaker / the listener.
    pub me: BuffKey,
    pub you: BuffKey,
    /// Lasting feeling the speaker / listener holds about the other.
    pub feel_me: FeelKey,
    pub feel_you: FeelKey,
    /// How the listener answers.
    pub react: AnimKey,
    pub lines: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SocialDef {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub desc: String,
    /// friendly, funny, deep, mean, romantic, family, kid
    pub tone: String,
    pub icon: String,
    pub anim: AnimKey,
    /// Base name of a pair clip ("hug" -> hug_a, hug_b); people then stand for it.
    #[serde(default)]
    pub pair: String,
    #[serde(default = "talkers")]
    pub ages: Vec<Stage>,
    #[serde(default = "talkers")]
    pub to: Vec<Stage>,
    #[serde(default)]
    pub when: Vec<Cond>,
    /// More conditions that hold only when people think of it themselves.
    #[serde(default)]
    pub own_when: Vec<Cond>,
    /// 0..1 chance to land with a neutral stranger in a neutral mood.
    pub chance: f32,
    #[serde(default)]
    pub skill: SkillKey,
    #[serde(default = "one")]
    pub weight: f32,
    #[serde(default)]
    pub traits: BTreeMap<TraitKey, f32>,
    #[serde(default)]
    pub moods: BTreeMap<MoodKey, f32>,
    /// Hours before the same pair does it again on their own.
    #[serde(default)]
    pub cooldown: f32,
    pub good: Outcome,
    #[serde(default)]
    pub bad: Outcome,
    /// Native consequence: "propose", "marry", "go_steady", "break_up", "first_kiss", "try_baby", "move_in", "secret", "teach"
    #[serde(default)]
    pub event: String,
    pub lines: Vec<String>,
}
