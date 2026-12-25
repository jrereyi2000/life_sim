//! Traits, skills, careers, moods, moodlets, needs, life stages, wants, feelings and name lists.
use super::activity::Cond;
use crate::keys::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Need {
    Food,
    Rest,
    Bathroom,
    Clean,
    Fun,
    Company,
}
pub const NEEDS: [Need; 6] = [Need::Food, Need::Rest, Need::Bathroom, Need::Clean, Need::Fun, Need::Company];
impl Need {
    pub fn i(self) -> usize {
        self as usize
    }
    pub fn id(self) -> &'static str {
        ["food", "rest", "bathroom", "clean", "fun", "company"][self.i()]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    Baby,
    Toddler,
    Child,
    Teen,
    YoungAdult,
    #[default]
    Adult,
    Elder,
}
impl Stage {
    pub fn id(self) -> &'static str {
        ["baby", "toddler", "child", "teen", "young_adult", "adult", "elder"][self as usize]
    }
    pub fn next(self) -> Option<Stage> {
        use Stage::*;
        match self {
            Baby => Some(Toddler),
            Toddler => Some(Child),
            Child => Some(Teen),
            Teen => Some(YoungAdult),
            YoungAdult => Some(Adult),
            Adult => Some(Elder),
            Elder => None,
        }
    }
    pub fn grown(self) -> bool {
        self >= Stage::YoungAdult
    }
    pub fn small(self) -> bool {
        self <= Stage::Toddler
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Band {
    pub below: f32,
    pub moodlet: BuffKey,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NeedDef {
    pub id: Need,
    pub name: String,
    #[serde(default)]
    pub desc: String,
    pub per_hour: f32,
    pub asleep: f32,
    /// Multiplier by life stage id.
    #[serde(default)]
    pub stages: BTreeMap<String, f32>,
    pub bands: Vec<Band>,
    /// Shown while the need is above `good_above`.
    pub good: Option<BuffKey>,
    #[serde(default)]
    pub good_above: f32,
    /// How loudly an empty meter shouts, for choosing what to do.
    #[serde(default = "one")]
    pub weight: f32,
}
fn one() -> f32 {
    1.0
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StageDef {
    pub id: Stage,
    pub name: String,
    pub days: f32,
    pub height: f32,
    pub walk: f32,
    pub traits: usize,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct MoodDef {
    /// How much its moodlets count against those of other moods.
    #[serde(default = "one")]
    pub weight: f32,
    pub id: String,
    pub name: String,
    /// "good", "bad" or "even"
    pub feel: String,
    pub color: String,
    #[serde(default)]
    pub desc: String,
    pub idle: AnimKey,
    pub walk: AnimKey,
    /// Multipliers on skill gain while in this mood ("all" applies to every skill).
    #[serde(default)]
    pub skills: BTreeMap<String, f32>,
    /// Added to the chance that a social of this tone lands when *listening* in this mood.
    #[serde(default)]
    pub tones: BTreeMap<String, f32>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MoodletDef {
    pub id: String,
    pub name: String,
    pub mood: MoodKey,
    #[serde(default = "one")]
    pub strength: f32,
    /// 0 = lasts as long as its source.
    #[serde(default)]
    pub hours: f32,
    /// The cause, in words. {who} and {what} are filled in when known.
    pub why: String,
    #[serde(default)]
    pub icon: String,
    /// Skip the diary unless above 0.
    #[serde(default)]
    pub diary: u8,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Whim {
    pub moodlet: BuffKey,
    pub per_day: f32,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct OnDone {
    pub activity: ActivityKey,
    pub interaction: ActKey,
    pub moodlet: BuffKey,
    pub chance: f32,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TraitDef {
    pub id: String,
    pub name: String,
    pub desc: String,
    /// "feelings", "social", "hobby" or "habits"
    pub group: String,
    #[serde(default)]
    pub excludes: Vec<TraitKey>,
    /// Need decay multipliers.
    #[serde(default)]
    pub decay: BTreeMap<Need, f32>,
    /// How much more or less they choose an activity.
    #[serde(default)]
    pub activities: BTreeMap<ActivityKey, f32>,
    #[serde(default)]
    pub interactions: BTreeMap<ActKey, f32>,
    #[serde(default)]
    pub skills: BTreeMap<SkillKey, f32>,
    /// Multiplier on moodlets of a mood.
    #[serde(default)]
    pub moods: BTreeMap<MoodKey, f32>,
    /// How much more or less they say things of a tone.
    #[serde(default)]
    pub says: BTreeMap<String, f32>,
    /// Added to acceptance when they hear a tone.
    #[serde(default)]
    pub hears: BTreeMap<String, f32>,
    /// Random moods from nowhere.
    #[serde(default)]
    pub whims: Vec<Whim>,
    /// Moods after doing something.
    #[serde(default)]
    pub after: Vec<OnDone>,
    /// Extra moodlets lasting while something is true: "outdoors", "crowd", "alone", "messy_room", "lovely_room", "night"
    #[serde(default)]
    pub during: BTreeMap<String, BuffKey>,
    /// Hours added to the usual bedtime.
    #[serde(default)]
    pub bedtime: f32,
    /// Added to the 0..1 chance of clearing up after themselves.
    #[serde(default)]
    pub tidy: f32,
    /// Added to daily work performance.
    #[serde(default)]
    pub work: f32,
    /// Moodlet id -> replacement when this person would get it.
    #[serde(default)]
    pub swaps: BTreeMap<BuffKey, BuffKey>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SkillDef {
    pub id: String,
    pub name: String,
    pub desc: String,
    /// What each level from 1 to 10 changes, in words.
    pub unlocks: Vec<String>,
    #[serde(default)]
    pub kids: bool,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RankDef {
    pub title: String,
    pub pay: f32,
    pub hours: [f32; 2],
    /// 0 = Monday
    pub days: Vec<usize>,
    /// Skill levels needed to be promoted *out of* this rank.
    #[serde(default)]
    pub needs: BTreeMap<SkillKey, u8>,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskDef {
    pub text: String,
    /// Any of these interactions or activities counts.
    #[serde(default)]
    pub interactions: Vec<ActKey>,
    #[serde(default)]
    pub activities: Vec<ActivityKey>,
    pub minutes: f32,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CareerDef {
    pub id: String,
    pub name: String,
    pub desc: String,
    /// "adult", "teen" (part time) or "school"
    pub kind: String,
    /// Lots with this tag are the workplace, if the town has one.
    pub venue: String,
    /// Tags of the objects they work at there.
    #[serde(default)]
    pub stations: Vec<Tag>,
    /// Hours and days that replace those of the ranks; colleagues are spread over them.
    #[serde(default)]
    pub shifts: Vec<ShiftDef>,
    pub mood: MoodKey,
    pub task: TaskDef,
    pub ranks: Vec<RankDef>,
    /// Things colleagues say happened, for the diary.
    #[serde(default)]
    pub anecdotes: Vec<String>,
    /// Trait id -> how appealing this job is.
    #[serde(default)]
    pub likes: BTreeMap<TraitKey, f32>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WantDef {
    pub id: String,
    pub text: String,
    #[serde(default)]
    pub sparks: u32,
    #[serde(default = "one")]
    pub weight: f32,
    #[serde(default)]
    pub when: Vec<Cond>,
    #[serde(default)]
    pub traits: BTreeMap<TraitKey, f32>,
    pub goal: Goal,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Goal {
    /// Do an interaction or activity n times.
    Do {
        #[serde(default)]
        interaction: ActKey,
        #[serde(default)]
        activity: ActivityKey,
        #[serde(default = "one_u")]
        times: u32,
    },
    /// Land a social of a tone (or a particular one).
    Say {
        #[serde(default)]
        tone: String,
        #[serde(default)]
        social: SocialKey,
        #[serde(default = "one_u")]
        times: u32,
    },
    /// Gain a level in a skill (any, if left out).
    Learn {
        #[serde(default)]
        skill: SkillKey,
    },
    /// Buy an object with this tag.
    Own { tag: Tag },
    Earn {
        amount: i32,
    },
    /// Reach a friendship value with someone.
    Befriend { value: f32 },
    Mood { mood: MoodKey },
    Promotion,
    // For ambitions: states of affairs, looked at when they matter
    Level { skill: SkillKey, level: u32 },
    Savings { amount: i32 },
    /// This many people liked at least this much.
    Friends { value: f32, count: u32 },
    Rank { rank: u32 },
    /// Children and grandchildren.
    Children { count: u32 },
    Partner {
        #[serde(default)]
        married: bool,
    },
    /// Host a party that ends in at least this tier (1 to 3).
    Party {
        #[serde(default)]
        party: String,
        tier: u8,
    },
    /// Finish a painting, novel, song or program of at least this quality.
    Make {
        piece: String,
        #[serde(default)]
        quality: f32,
        #[serde(default = "one_u")]
        times: u32,
    },
    /// Find or catch different things of a collection (any, if left out).
    Collect {
        #[serde(default)]
        what: String,
        count: u32,
    },
}
impl Goal {
    pub fn need(&self) -> u32 {
        match self {
            Goal::Do { times, .. } | Goal::Say { times, .. } | Goal::Make { times, .. } => *times,
            Goal::Earn { amount } | Goal::Savings { amount } => *amount as u32,
            Goal::Level { level, .. } => *level,
            Goal::Friends { count, .. } | Goal::Children { count } | Goal::Collect { count, .. } => *count,
            Goal::Rank { rank } => *rank,
            _ => 1,
        }
    }
}
fn one_u() -> u32 {
    1
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FeelingDef {
    pub id: String,
    pub name: String,
    /// Shown as: "{who}: " + this.
    pub why: String,
    pub days: f32,
    /// Shift of the acceptance chance for things the other person says.
    pub accept: f32,
    pub moodlet: BuffKey,
    /// Added to how much they look for that person's company (about 1 = twice as much).
    #[serde(default)]
    pub seek: f32,
    /// How much more or less they say things of a tone to them.
    #[serde(default)]
    pub tones: BTreeMap<String, f32>,
    /// Feelings about the same person that this one ends.
    #[serde(default)]
    pub ends: Vec<FeelKey>,
    /// Now and then said instead of the usual line, by tone.
    #[serde(default)]
    pub lines: BTreeMap<String, Vec<String>>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct NameLists {
    pub she: Vec<String>,
    pub he: Vec<String>,
    pub they: Vec<String>,
    pub last: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShiftDef {
    pub hours: [f32; 2],
    pub days: Vec<usize>,
}

/// A kind of public building or place (data/venues.json). Its id is the `kind` of lots.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct VenueDef {
    pub id: String,
    pub name: String,
    /// "going to the café"
    pub verb: String,
    /// Opening hours for customers; [0, 24] = always.
    pub hours: [f32; 2],
    /// Weekdays it is open, 0 = Monday; empty = all.
    pub days: Vec<usize>,
    /// Most people who can have a job here.
    pub staff: usize,
    /// Tags of things only the staff uses.
    pub private: Vec<Tag>,
    pub closed_to_guests: bool,
    /// How long people like to stay, in minutes.
    pub stay: [f32; 2],
    /// What draws people here on their own: needs, plain appeal, hours [from, to, factor], traits, stages.
    pub offers: BTreeMap<Need, f32>,
    pub base: f32,
    pub when: Vec<[f32; 3]>,
    pub traits: BTreeMap<TraitKey, f32>,
    pub stages: BTreeMap<Stage, f32>,
    pub menu: Vec<MenuDef>,
}
/// Something to order at the counter.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct MenuDef {
    pub id: String,
    pub name: String,
    /// "having a coffee": what they are doing once it is theirs.
    pub doing: String,
    pub price: i32,
    /// Handed over: an item, or a plate of a recipe.
    pub item: Option<ItemKey>,
    pub recipe: Option<RecipeKey>,
    /// Worth of groceries that go into the kitchen at home.
    pub pantry: i32,
}
