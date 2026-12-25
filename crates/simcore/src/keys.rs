//! Definitions are referred to by small numbers while running and by their text ids in every file.
//! `Names` holds the tables; the thread-local lets serde translate in both directions.
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::sync::Arc;

#[derive(Default, Debug, Clone)]
pub struct Index {
    pub names: Vec<String>,
    map: BTreeMap<String, u16>,
}

impl Index {
    pub fn add(&mut self, name: &str) -> u16 {
        if let Some(i) = self.map.get(name) {
            return *i;
        }
        let i = self.names.len() as u16;
        self.names.push(name.to_string());
        self.map.insert(name.to_string(), i);
        i
    }
    pub fn find(&self, name: &str) -> Option<u16> {
        self.map.get(name).copied()
    }
    pub fn len(&self) -> usize {
        self.names.len()
    }
    pub fn is_empty(&self) -> bool {
        self.names.is_empty()
    }
    /// The known name closest to a misspelt one.
    pub fn nearest(&self, name: &str) -> Option<&str> {
        self.names
            .iter()
            .map(|n| (edit_distance(n, name), n))
            .min()
            // One slip in a short word, three in a long one: "hum" is not a misspelt "chop".
            .filter(|(d, _)| *d <= match name.chars().count() { 0..=4 => 1, 5..=7 => 2, _ => 3 })
            .map(|(_, n)| n.as_str())
    }
}

/// Letters to add, drop, change or swap with their neighbour.
fn edit_distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut t = vec![vec![0; b.len() + 1]; a.len() + 1];
    for i in 0..=a.len() {
        for j in 0..=b.len() {
            t[i][j] = if i == 0 || j == 0 {
                i + j
            } else {
                let mut x = (t[i - 1][j - 1] + (a[i - 1] != b[j - 1]) as usize).min(t[i - 1][j] + 1).min(t[i][j - 1] + 1);
                if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                    x = x.min(t[i - 2][j - 2] + 1);
                }
                x
            };
        }
    }
    t[a.len()][b.len()]
}

macro_rules! keys {
    ($($key:ident $table:ident $label:literal),* $(,)?) => {
        /// One name table per kind of definition.
        #[derive(Default, Debug, Clone)]
        pub struct Names { $(pub $table: Index),* }

        $(
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
        pub struct $key(pub u16);
        impl $key {
            pub const NONE: $key = $key(u16::MAX);
            pub fn i(self) -> usize { self.0 as usize }
            pub fn is_none(self) -> bool { self.0 == u16::MAX }
            pub fn some(self) -> Option<$key> { if self.is_none() { None } else { Some(self) } }
            pub fn name(self, n: &Names) -> &str { n.$table.names.get(self.i()).map(|s| s.as_str()).unwrap_or("") }
            pub fn find(n: &Names, s: &str) -> Option<$key> { n.$table.find(s).map($key) }
        }
        impl Default for $key { fn default() -> Self { $key::NONE } }
        impl Serialize for $key {
            fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                NAMES.with(|n| {
                    let n = n.borrow();
                    s.serialize_str(n.as_ref().map(|n| self.name(n)).unwrap_or(""))
                })
            }
        }
        impl<'de> Deserialize<'de> for $key {
            fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                let s = std::borrow::Cow::<str>::deserialize(d)?;
                if s.is_empty() { return Ok($key::NONE); }
                Ok(NAMES.with(|n| {
                    let n = n.borrow();
                    let Some(n) = n.as_ref() else { return $key::NONE };
                    match n.$table.find(&s) {
                        Some(i) => $key(i),
                        None => {
                            let hint = n.$table.nearest(&s).map(|h| format!(" (did you mean \"{h}\"?)")).unwrap_or_default();
                            MISSING.with(|m| m.borrow_mut().push(format!("there is no {} called \"{}\"{}", $label, s, hint)));
                            $key::NONE
                        }
                    }
                }))
            }
        }
        )*
    };
}

keys! {
    ObjKey objects "object",
    ActKey interactions "interaction",
    SocialKey socials "social action",
    TraitKey traits "trait",
    SkillKey skills "skill",
    CareerKey careers "career",
    MoodKey moods "mood",
    BuffKey moodlets "moodlet",
    ItemKey items "item",
    RecipeKey recipes "recipe",
    AnimKey anims "animation",
    ActivityKey activities "activity",
    Tag tags "object or item tag",
    SurfKey surfaces "floor or wall surface",
    WantKey wants "want",
    AmbitionKey ambitions "ambition",
    PerkKey perks "perk",
    FindKey finds "find",
    FearKey fears "fear",
    LotTraitKey lot_traits "lot trait",
    FeelKey feelings "feeling",
}

thread_local! {
    static NAMES: RefCell<Option<Arc<Names>>> = const { RefCell::new(None) };
    static MISSING: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// Run `f` with these name tables in force for (de)serialising keys.
pub fn with_names<R>(names: &Arc<Names>, f: impl FnOnce() -> R) -> R {
    let old = NAMES.with(|n| n.borrow_mut().replace(names.clone()));
    let r = f();
    NAMES.with(|n| *n.borrow_mut() = old);
    r
}
/// Names that could not be resolved since the last call.
pub fn take_missing() -> Vec<String> {
    MISSING.with(|m| std::mem::take(&mut *m.borrow_mut()))
}
