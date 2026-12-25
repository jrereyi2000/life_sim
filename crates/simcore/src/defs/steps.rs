//! The step language of interactions, and its compilation into a flat program.
use super::activity::{Cond, OneOrMany};
use super::people::Need;
use crate::keys::*;
use serde::Deserialize;
use std::collections::BTreeMap;

fn target() -> String {
    "target".into()
}
fn one() -> f32 {
    1.0
}
fn me() -> String {
    "me".into()
}

#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "do", rename_all = "snake_case", deny_unknown_fields)]
pub enum StepDef {
    /// Walk to a role's object, take a slot and its posture.
    Goto { #[serde(default = "target")] role: String, #[serde(default)] slot: String },
    /// Walk within reach of the target item.
    GotoItem {},
    /// Walk to the target person (they are free to move off).
    GotoPerson { #[serde(default = "one")] near: f32 },
    /// Walk to a free spot: "near" (a few steps), "indoors", "outdoors", "gate"
    Wander { to: String },
    /// Get up from a seat or bed.
    Stand {},
    /// Play a clip once (or `times`).
    Anim { id: OneOrMany<AnimKey>, #[serde(default = "one")] times: f32, #[serde(default)] upper: bool },
    /// Keep doing something.
    Loop(Box<LoopDef>),
    /// Make an item appear in the hands.
    Spawn { item: ItemKey },
    /// Pick up the target item, and others like it within reach if `more` names a tag.
    Take { #[serde(default)] more: Option<Tag> },
    /// Take back into the hands what this action put on a role's surface.
    TakeBack {},
    /// Done with a role: somebody else may have its place.
    LetGo { role: String },
    /// Put the held item on a role's surface.
    Put { #[serde(default = "target")] role: String, #[serde(default)] surface: String },
    /// Change the held (or last placed) item into another.
    Turn { item: ItemKey },
    /// The held item is gone.
    Discard {},
    /// Set a value on a role's object; with `hold` it is undone when the action ends.
    Set { #[serde(default = "target")] role: String, key: String, value: f32, #[serde(default)] hold: bool },
    Add { #[serde(default = "target")] role: String, key: String, value: f32 },
    Dirty { #[serde(default = "target")] role: String, add: f32 },
    /// Wear and tear: may break the object.
    Wear { #[serde(default = "target")] role: String, amount: f32 },
    If { cond: Cond, #[serde(default)] then: Vec<StepDef>, #[serde(default, rename = "else")] or: Vec<StepDef> },
    Chance {
        p: f32,
        #[serde(default)]
        skill: SkillKey,
        #[serde(default)]
        per_level: f32,
        #[serde(default)]
        traits: BTreeMap<TraitKey, f32>,
        #[serde(default)]
        then: Vec<StepDef>,
        #[serde(default, rename = "else")]
        or: Vec<StepDef>,
    },
    /// who: me, target, room, home
    Buff { id: BuffKey, #[serde(default = "me")] who: String },
    Need { #[serde(default = "me")] who: String, add: BTreeMap<Need, f32> },
    Skill { id: SkillKey, minutes: f32 },
    Money { amount: i32, why: String },
    Friend { add: f32 },
    /// Wear an outfit ("towel", "sleep", "sport"...) until the action ends.
    Outfit { set: String },
    /// Run another interaction on the same target afterwards.
    Then { interaction: ActKey, #[serde(default = "one")] p: f32, #[serde(default)] tidy: bool },
    /// Ask somebody nearby to join in with `interaction` on the same target, and wait a little for them.
    Invite { interaction: ActKey, #[serde(default)] wait: f32 },
    /// Say a line from texts.json.
    Say { line: String, #[serde(default)] icon: String },
    Diary { text: String, #[serde(default)] weight: u8 },
    Event { name: String },
    /// One of the native actions listed in docs/CONTENT.md.
    Call { name: String, #[serde(default)] arg: String, #[serde(default)] n: f32 },
    /// Stop here.
    End {},
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LoopDef {
    pub anim: OneOrMany<AnimKey>,
    /// [shortest, longest] in game minutes.
    pub minutes: [f32; 2],
    /// Stop early once these are reached.
    pub until: BTreeMap<Need, f32>,
    pub per_hour: BTreeMap<Need, f32>,
    /// Object stat (0..10) that scales per_hour from x0.7 to x1.4.
    pub stat: String,
    /// Practice rate per skill, 1 = one minute of practice a minute.
    pub skill: BTreeMap<SkillKey, f32>,
    /// Eat or drink the held or placed item; the loop ends when it is finished.
    pub eat: bool,
    /// Asleep: needs slow down, noise may wake them.
    pub asleep: bool,
    /// Progress on a piece of work ("painting", "novel", "song", "program", "homework").
    pub piece: String,
    /// Moodlet refreshed while it lasts.
    pub buff: BuffKey,
    /// The effects go to the target person: caring for somebody.
    pub care: bool,
    /// "chop" or "cook": the length comes from the recipe, within `minutes`.
    pub recipe: String,
}

pub type RoleIx = u8;
pub const NO_ROLE: RoleIx = 255;

/// One instruction of a compiled program.
#[derive(Clone, Debug)]
pub enum Op {
    Goto { role: RoleIx, slot: String },
    GotoItem,
    GotoPerson(f32),
    Wander(String),
    Stand,
    Anim { ids: Vec<AnimKey>, times: f32, upper: bool },
    Loop(Box<LoopOp>),
    Spawn(ItemKey),
    Take(Option<Tag>),
    TakeBack,
    LetGo(RoleIx),
    Put { role: RoleIx, surface: String },
    Turn(ItemKey),
    Discard,
    Set { role: RoleIx, key: String, value: f32, hold: bool },
    Add { role: RoleIx, key: String, value: f32 },
    Dirty { role: RoleIx, add: f32 },
    Wear { role: RoleIx, amount: f32 },
    /// Jump when the condition is false.
    Unless { cond: Cond, to: u16 },
    /// Jump when the dice say no.
    UnlessChance { p: f32, skill: SkillKey, per_level: f32, traits: Vec<(TraitKey, f32)>, to: u16 },
    /// Skip an optional part whose object was not found.
    Jump(u16),
    Buff { id: BuffKey, who: String },
    Need { who: String, add: Vec<(Need, f32)> },
    Skill { id: SkillKey, minutes: f32 },
    Money { amount: i32, why: String },
    Friend(f32),
    Outfit(String),
    Then { act: ActKey, p: f32, tidy: bool },
    Invite { act: ActKey, wait: f32 },
    Say { line: String, icon: String },
    Diary { text: String, weight: u8 },
    Event(String),
    Call { name: String, arg: String, n: f32 },
    End,
}

#[derive(Clone, Debug)]
pub struct LoopOp {
    pub anims: Vec<AnimKey>,
    pub minutes: [f32; 2],
    pub until: Vec<(Need, f32)>,
    pub per_hour: [f32; 6],
    pub stat: String,
    pub skill: Vec<(SkillKey, f32)>,
    pub eat: bool,
    pub asleep: bool,
    pub piece: String,
    pub buff: BuffKey,
    pub care: bool,
    pub recipe: String,
}

/// Flatten nested steps. `roles` are the names a step may refer to besides "target".
pub fn compile(steps: &[StepDef], roles: &[String]) -> Result<Vec<Op>, String> {
    let mut out = Vec::new();
    emit(steps, roles, &mut out)?;
    out.push(Op::End);
    Ok(out)
}

fn role_ix(name: &str, roles: &[String]) -> Result<RoleIx, String> {
    if name == "target" {
        return Ok(0);
    }
    roles
        .iter()
        .position(|r| r == name)
        .map(|i| i as RoleIx + 1)
        .ok_or_else(|| format!("a step uses the role \"{name}\", but \"roles\" does not list it"))
}

fn emit(steps: &[StepDef], roles: &[String], out: &mut Vec<Op>) -> Result<(), String> {
    for s in steps {
        let op = match s {
            StepDef::If { cond, then, or } => {
                branch(|to| Op::Unless { cond: cond.clone(), to }, then, or, roles, out)?;
                continue;
            }
            StepDef::Chance { p, skill, per_level, traits, then, or } => {
                let traits: Vec<_> = traits.iter().map(|(k, v)| (*k, *v)).collect();
                branch(
                    |to| Op::UnlessChance { p: *p, skill: *skill, per_level: *per_level, traits: traits.clone(), to },
                    then,
                    or,
                    roles,
                    out,
                )?;
                continue;
            }
            StepDef::Goto { role, slot } => Op::Goto { role: role_ix(role, roles)?, slot: slot.clone() },
            StepDef::GotoItem {} => Op::GotoItem,
            StepDef::GotoPerson { near } => Op::GotoPerson(*near),
            StepDef::Wander { to } => Op::Wander(to.clone()),
            StepDef::Stand {} => Op::Stand,
            StepDef::Anim { id, times, upper } => Op::Anim { ids: id.list(), times: *times, upper: *upper },
            StepDef::Loop(l) => {
                if l.anim.list().is_empty() {
                    return Err("a loop step needs an \"anim\"".into());
                }
                if l.minutes[1] < l.minutes[0] || l.minutes[1] <= 0.0 {
                    return Err("a loop step needs \"minutes\": [shortest, longest]".into());
                }
                let mut per = [0.0; 6];
                for (n, v) in &l.per_hour {
                    per[n.i()] = *v;
                }
                Op::Loop(Box::new(LoopOp {
                    anims: l.anim.list(),
                    minutes: l.minutes,
                    until: l.until.iter().map(|(a, b)| (*a, *b)).collect(),
                    per_hour: per,
                    stat: l.stat.clone(),
                    skill: l.skill.iter().map(|(a, b)| (*a, *b)).collect(),
                    eat: l.eat,
                    asleep: l.asleep,
                    piece: l.piece.clone(),
                    buff: l.buff,
                    care: l.care,
                    recipe: l.recipe.clone(),
                }))
            }
            StepDef::Spawn { item } => Op::Spawn(*item),
            StepDef::Take { more } => Op::Take(*more),
            StepDef::TakeBack {} => Op::TakeBack,
            StepDef::LetGo { role } => Op::LetGo(role_ix(role, roles)?),
            StepDef::Put { role, surface } => Op::Put { role: role_ix(role, roles)?, surface: surface.clone() },
            StepDef::Turn { item } => Op::Turn(*item),
            StepDef::Discard {} => Op::Discard,
            StepDef::Set { role, key, value, hold } => {
                Op::Set { role: role_ix(role, roles)?, key: key.clone(), value: *value, hold: *hold }
            }
            StepDef::Add { role, key, value } => Op::Add { role: role_ix(role, roles)?, key: key.clone(), value: *value },
            StepDef::Dirty { role, add } => Op::Dirty { role: role_ix(role, roles)?, add: *add },
            StepDef::Wear { role, amount } => Op::Wear { role: role_ix(role, roles)?, amount: *amount },
            StepDef::Buff { id, who } => Op::Buff { id: *id, who: who.clone() },
            StepDef::Need { who, add } => {
                Op::Need { who: who.clone(), add: add.iter().map(|(a, b)| (*a, *b)).collect() }
            }
            StepDef::Skill { id, minutes } => Op::Skill { id: *id, minutes: *minutes },
            StepDef::Money { amount, why } => Op::Money { amount: *amount, why: why.clone() },
            StepDef::Friend { add } => Op::Friend(*add),
            StepDef::Outfit { set } => Op::Outfit(set.clone()),
            StepDef::Then { interaction, p, tidy } => Op::Then { act: *interaction, p: *p, tidy: *tidy },
            StepDef::Invite { interaction, wait } => Op::Invite { act: *interaction, wait: *wait },
            StepDef::Say { line, icon } => Op::Say { line: line.clone(), icon: icon.clone() },
            StepDef::Diary { text, weight } => Op::Diary { text: text.clone(), weight: *weight },
            StepDef::Event { name } => Op::Event(name.clone()),
            StepDef::Call { name, arg, n } => Op::Call { name: name.clone(), arg: arg.clone(), n: *n },
            StepDef::End {} => Op::End,
        };
        out.push(op);
    }
    Ok(())
}

fn branch(
    make: impl Fn(u16) -> Op,
    then: &[StepDef],
    or: &[StepDef],
    roles: &[String],
    out: &mut Vec<Op>,
) -> Result<(), String> {
    let at = out.len();
    out.push(Op::End); // replaced below
    emit(then, roles, out)?;
    if or.is_empty() {
        out[at] = make(out.len() as u16);
    } else {
        let skip = out.len();
        out.push(Op::End);
        out[at] = make(out.len() as u16);
        emit(or, roles, out)?;
        out[skip] = Op::Jump(out.len() as u16);
    }
    Ok(())
}
