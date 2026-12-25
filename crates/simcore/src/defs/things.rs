//! Objects, items, recipes and surfaces.
use crate::keys::*;
use crate::math::{v2, V2};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Place {
    Floor,
    Wall,
    Surface,
    Rug,
    Ceiling,
    Opening,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SlotKind {
    Stand,
    Sit,
    Lie,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SlotDef {
    pub id: String,
    pub kind: SlotKind,
    pub pos: [f32; 3],
    #[serde(default)]
    pub yaw: f32,
    #[serde(default)]
    pub enter: Vec<[f32; 2]>,
    #[serde(default)]
    pub hands: Value,
    pub look: Option<[f32; 3]>,
    pub feet: Option<[f32; 3]>,
}
impl SlotDef {
    pub fn p(&self) -> V2 {
        v2(self.pos[0], self.pos[2])
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SurfaceDef {
    pub id: String,
    pub points: Vec<[f32; 3]>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Stats {
    pub comfort: f32,
    pub decor: f32,
    pub reliability: f32,
    pub energy: f32,
    pub fun: f32,
    pub skill: f32,
    pub food: f32,
    pub cook: f32,
    pub clean: f32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StairsDef {
    pub bottom: [f32; 2],
    pub top: [f32; 2],
    #[serde(default)]
    pub steps: u32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObjectDef {
    pub id: String,
    pub name: String,
    pub category: String,
    pub room: String,
    pub price: i32,
    #[serde(default)]
    pub desc: String,
    pub model: String,
    /// x, height, z
    pub size: [f32; 3],
    pub place: Place,
    #[serde(default)]
    pub mount: f32,
    pub tags: Vec<Tag>,
    #[serde(default)]
    pub stats: Stats,
    pub swatches: Vec<String>,
    #[serde(default)]
    pub scoot: f32,
    #[serde(default)]
    pub slots: Vec<SlotDef>,
    #[serde(default)]
    pub surfaces: Vec<SurfaceDef>,
    #[serde(default)]
    pub light: Value,
    pub stairs: Option<StairsDef>,
    /// People walk on it, also over water: a dock.
    #[serde(default)]
    pub walk: bool,
    #[serde(default)]
    pub note: String,
}
impl ObjectDef {
    pub fn has(&self, t: Tag) -> bool {
        self.tags.contains(&t)
    }
    /// Does it stand in the way of walking people?
    pub fn blocks(&self) -> bool {
        self.place == Place::Floor && self.size[1] > 0.1 && !self.walk
    }
    pub fn half(&self) -> V2 {
        v2(self.size[0] / 2.0, self.size[2] / 2.0)
    }
}

/// What becomes of an item when the person holding or making it is interrupted.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Abandon {
    #[default]
    Vanish,
    Stay,
    Turn(ItemKey),
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ItemDef {
    pub id: String,
    pub name: String,
    pub model: String,
    #[serde(default)]
    pub tags: Vec<Tag>,
    #[serde(default)]
    pub abandon: Abandon,
    /// Food only: hours until it spoils outside and inside a fridge.
    #[serde(default)]
    pub spoils: f32,
    #[serde(default)]
    pub spoils_cold: f32,
    /// What an eaten or used item leaves behind.
    pub leaves: Option<ItemKey>,
    /// How much it drags down the look of a room.
    #[serde(default)]
    pub mess: f32,
    /// How many of these one pair of hands can stack.
    #[serde(default = "one")]
    pub stack: u8,
    /// Eating or drinking all of it changes these needs (recipes add their own filling).
    #[serde(default)]
    pub gives: BTreeMap<super::people::Need, f32>,
    /// Moodlet when finished.
    #[serde(default)]
    pub moodlet: BuffKey,
}
fn one() -> u8 {
    1
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecipeDef {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub desc: String,
    /// Which interactions can make it: "meal", "snack", "grill", "bake"
    pub kind: String,
    #[serde(default)]
    pub level: u8,
    /// Money per serving.
    pub cost: i32,
    /// 0..100 food per serving.
    pub filling: f32,
    #[serde(default)]
    pub meals: Vec<String>,
    pub plate: ItemKey,
    #[serde(default)]
    pub chop: f32,
    #[serde(default)]
    pub cook: f32,
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SurfaceMat {
    pub id: String,
    pub name: String,
    /// "floor" or "wall"
    pub kind: String,
    pub price: i32,
    #[serde(default)]
    pub color: String,
    #[serde(default)]
    pub decor: f32,
}
