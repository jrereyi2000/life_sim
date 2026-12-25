//! Turns the data bundle into `Defs`, with errors a content author can act on.
use super::*;
use crate::keys::*;
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::sync::Arc;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnimDef {
    pub id: String,
    pub group: String,
    pub seconds: f32,
    #[serde(rename = "loop")]
    pub looped: bool,
    #[serde(default)]
    pub desc: String,
    #[serde(default)]
    pub upper: bool,
    #[serde(default)]
    pub distance: f32,
    #[serde(default)]
    pub contact: bool,
}
impl AnimDef {
    pub fn ticks(&self) -> u32 {
        ((self.seconds * 10.0 + 0.5) as u32).max(1)
    }
}

/// What to do with an object tag: the interactions offered on it.
#[derive(Default, Debug)]
pub struct Defs {
    pub names: Arc<Names>,
    pub anims: Vec<AnimDef>,
    pub objects: Vec<ObjectDef>,
    pub interactions: Vec<InteractionDef>,
    pub socials: Vec<SocialDef>,
    pub traits: Vec<TraitDef>,
    pub skills: Vec<SkillDef>,
    pub careers: Vec<CareerDef>,
    pub venues: Vec<VenueDef>,
    pub parties: Vec<crate::party::PartyDef>,
    pub clubs: Vec<crate::clubs::ClubDef>,
    pub moods: Vec<MoodDef>,
    pub moodlets: Vec<MoodletDef>,
    pub needs: Vec<NeedDef>,
    pub stages: Vec<StageDef>,
    pub items: Vec<ItemDef>,
    pub recipes: Vec<RecipeDef>,
    pub activities: Vec<ActivityDef>,
    pub surfaces: Vec<SurfaceMat>,
    pub wants: Vec<WantDef>,
    pub ambitions: Vec<crate::ambition::AmbitionDef>,
    pub perks: Vec<crate::ambition::PerkDef>,
    pub finds: Vec<crate::finds::FindDef>,
    pub upgrades: Vec<crate::upgrades::UpgradeDef>,
    pub fears: Vec<crate::fears::FearDef>,
    pub lot_traits: Vec<crate::fears::LotTraitDef>,
    pub feelings: Vec<FeelingDef>,
    pub people_names: NameLists,
    /// Word lists for speech and diary, by key.
    pub texts: BTreeMap<String, Vec<String>>,
    pub tuning: BTreeMap<String, f32>,
    /// interactions by object tag, by item tag, and the rest
    pub by_tag: Vec<Vec<ActKey>>,
    pub on_person: Vec<ActKey>,
    pub on_me: Vec<ActKey>,
    pub on_broken: Vec<ActKey>,
    pub k: Known,
    pub world: Value,
    /// Blueprints (data/lots) and casts (data/casts), as they are in the files.
    pub lots: Vec<Value>,
    pub casts: Vec<Value>,
}

/// Names the code itself relies on, resolved once.
#[derive(Default, Debug)]
pub struct Known {
    acts: BTreeMap<String, ActKey>,
    pub fine: MoodKey,
    pub tag_seat: Tag,
    pub tag_table: Tag,
    pub tag_electric: Tag,
    pub tag_appliance: Tag,
    pub tag_plumbing: Tag,
    pub tag_child_only: Tag,
    pub tag_double: Tag,
    pub tag_food: Tag,
    pub tag_dirty: Tag,
    pub carry: AnimKey,
    pub listen: AnimKey,
    pub listen_bored: AnimKey,
    pub listen_hurt: AnimKey,
    pub idle_acts: ActivityKey,
    pub talk: ActivityKey,
    pub travel: ActivityKey,
    pub work: ActivityKey,
    pub school: ActivityKey,
    pub go_out: Option<ActKey>,
    pub go_home: Option<ActKey>,
}

struct Raw<'a> {
    files: BTreeMap<String, &'a Value>,
    errors: Vec<String>,
}

impl<'a> Raw<'a> {
    /// All entries of a file "x.json" or of every file in the folder "x/".
    fn list(&mut self, what: &str) -> Vec<(String, &'a Value)> {
        let single = format!("{what}.json");
        let folder = format!("{what}/");
        let mut out = vec![];
        for (path, v) in &self.files {
            if *path == single || path.starts_with(&folder) {
                match v.as_array() {
                    Some(a) => out.extend(a.iter().map(|x| (path.clone(), x))),
                    None => self.errors.push(format!("{path}: should be a list [ ... ]")),
                }
            }
        }
        if out.is_empty() && !matches!(what, "lots" | "casts") {
            self.errors.push(format!("no entries found for {what} (looked for {single} and {folder}*.json)"));
        }
        out
    }
}

fn id_of(v: &Value) -> &str {
    v.get("id").and_then(|i| i.as_str()).unwrap_or("?")
}

fn typed<T: DeserializeOwned>(list: &[(String, &Value)], errors: &mut Vec<String>) -> Vec<T> {
    let mut out = vec![];
    for (path, v) in list {
        take_missing();
        match serde_json::from_value::<T>((*v).clone()) {
            Ok(t) => out.push(t),
            Err(e) => errors.push(format!("{path} > {}: {e}", id_of(v))),
        }
        for m in take_missing() {
            errors.push(format!("{path} > {}: {m}", id_of(v)));
        }
    }
    out
}

impl Defs {
    pub fn from_bundle_str(s: &str) -> Result<Defs, String> {
        let v: Value = serde_json::from_str(s).map_err(|e| format!("the data bundle is not valid JSON: {e}"))?;
        Defs::from_bundle(v)
    }

    pub fn from_bundle(bundle: Value) -> Result<Defs, String> {
        let Value::Object(map) = bundle else { return Err("the data bundle must be an object of path: content".into()) };
        let map: Map<String, Value> = map;
        let mut raw = Raw { files: BTreeMap::new(), errors: vec![] };
        let mut world = Value::Null;
        for (k, v) in &map {
            let k = k.trim_start_matches("./").trim_start_matches("data/");
            if k == "world" {
                world = v.clone();
            } else {
                raw.files.insert(k.to_string(), v);
            }
        }
        if let Value::String(path) = &world {
            let key = path.trim_start_matches("data/").to_string();
            world = raw.files.get(&key).map(|v| (*v).clone()).unwrap_or(Value::Null);
        }

        // First pass: collect every id so later files can refer to earlier ones and the other way round.
        let mut n = Names::default();
        let l_anims = raw.list("anims");
        let l_objects = raw.list("objects");
        let l_inter = raw.list("interactions");
        let l_socials = raw.list("socials");
        let l_traits = raw.list("traits");
        let l_skills = raw.list("skills");
        let l_careers = raw.list("careers");
        let l_venues = raw.list("venues");
        let l_parties = raw.list("parties");
        let l_clubs = raw.list("clubs");
        let l_moods = raw.list("moods");
        let l_moodlets = raw.list("moodlets");
        let l_needs = raw.list("needs");
        let l_stages = raw.list("stages");
        let l_items = raw.list("items");
        let l_recipes = raw.list("recipes");
        let l_activities = raw.list("activities");
        let l_surfaces = raw.list("surfaces");
        let l_wants = raw.list("wants");
        let l_ambitions = raw.list("ambitions");
        let l_perks = raw.list("perks");
        let l_finds = raw.list("finds");
        let l_upgrades = raw.list("upgrades");
        let l_fears = raw.list("fears");
        let l_places = raw.list("lot_traits");
        let l_feelings = raw.list("feelings");
        let l_lots = raw.list("lots");
        let l_casts = raw.list("casts");
        let lots: Vec<Value> = l_lots.iter().map(|x| x.1.clone()).collect();
        let casts: Vec<Value> = l_casts.iter().map(|x| x.1.clone()).collect();
        {
            let mut add = |ix: &mut Index, l: &Vec<(String, &Value)>| {
                for (path, v) in l {
                    let id = id_of(v);
                    if id == "?" {
                        raw.errors.push(format!("{path}: an entry has no \"id\""));
                    } else if ix.find(id).is_some() {
                        raw.errors.push(format!("{path} > {id}: this id is used twice"));
                    } else {
                        ix.add(id);
                    }
                }
            };
            add(&mut n.anims, &l_anims);
            add(&mut n.objects, &l_objects);
            add(&mut n.interactions, &l_inter);
            add(&mut n.socials, &l_socials);
            add(&mut n.traits, &l_traits);
            add(&mut n.skills, &l_skills);
            add(&mut n.careers, &l_careers);
            add(&mut n.moods, &l_moods);
            add(&mut n.moodlets, &l_moodlets);
            add(&mut n.items, &l_items);
            add(&mut n.recipes, &l_recipes);
            add(&mut n.activities, &l_activities);
            add(&mut n.surfaces, &l_surfaces);
            add(&mut n.wants, &l_wants);
            add(&mut n.ambitions, &l_ambitions);
            add(&mut n.perks, &l_perks);
            add(&mut n.finds, &l_finds);
            add(&mut n.fears, &l_fears);
            add(&mut n.lot_traits, &l_places);
            add(&mut n.feelings, &l_feelings);
        }
        for (_, v) in l_objects.iter().chain(&l_items) {
            for t in v.get("tags").and_then(|t| t.as_array()).into_iter().flatten() {
                if let Some(t) = t.as_str() {
                    n.tags.add(t);
                }
            }
        }
        let names = Arc::new(n);
        let mut errors = std::mem::take(&mut raw.errors);

        let mut d = with_names(&names, || {
            let e = &mut errors;
            Defs {
                anims: typed(&l_anims, e),
                objects: typed(&l_objects, e),
                interactions: typed(&l_inter, e),
                socials: typed(&l_socials, e),
                traits: typed(&l_traits, e),
                skills: typed(&l_skills, e),
                careers: typed(&l_careers, e),
                venues: typed(&l_venues, e),
                parties: typed(&l_parties, e),
                clubs: typed(&l_clubs, e),
                moods: typed(&l_moods, e),
                moodlets: typed(&l_moodlets, e),
                needs: typed(&l_needs, e),
                stages: typed(&l_stages, e),
                items: typed(&l_items, e),
                recipes: typed(&l_recipes, e),
                activities: typed(&l_activities, e),
                surfaces: typed(&l_surfaces, e),
                wants: typed(&l_wants, e),
                ambitions: typed(&l_ambitions, e),
                perks: typed(&l_perks, e),
                finds: typed(&l_finds, e),
                upgrades: typed(&l_upgrades, e),
                fears: typed(&l_fears, e),
                lot_traits: typed(&l_places, e),
                feelings: typed(&l_feelings, e),
                ..Defs::default()
            }
        });
        d.names = names;
        d.world = world;
        d.lots = lots;
        d.casts = casts;
        fn single<T: DeserializeOwned + Default>(raw: &Raw, file: &str, e: &mut Vec<String>) -> T {
            match raw.files.get(file) {
                None => {
                    e.push(format!("missing file {file}"));
                    T::default()
                }
                Some(v) => serde_json::from_value((*v).clone()).unwrap_or_else(|x| {
                    e.push(format!("{file}: {x}"));
                    T::default()
                }),
            }
        }
        d.people_names = single(&raw, "names.json", &mut errors);
        d.texts = single(&raw, "texts.json", &mut errors);
        d.tuning = single(&raw, "tuning.json", &mut errors);
        let tables: BTreeMap<&str, &check::List> = [
            ("activities", &l_activities), ("ambitions", &l_ambitions), ("anims", &l_anims), ("careers", &l_careers), ("clubs", &l_clubs), ("fears", &l_fears),
            ("feelings", &l_feelings), ("finds", &l_finds), ("interactions", &l_inter), ("items", &l_items), ("lot_traits", &l_places), ("moodlets", &l_moodlets),
            ("moods", &l_moods), ("needs", &l_needs), ("objects", &l_objects), ("parties", &l_parties), ("perks", &l_perks), ("recipes", &l_recipes), ("skills", &l_skills),
            ("socials", &l_socials), ("stages", &l_stages), ("surfaces", &l_surfaces), ("traits", &l_traits), ("upgrades", &l_upgrades), ("venues", &l_venues),
            ("wants", &l_wants),
        ].into_iter().map(|(k, l)| (k, l.as_slice())).collect();
        let sound = errors.is_empty();
        check::tables(&tables, raw.files.get("texts.json").copied(), raw.files.get("tuning.json").copied(), &raw.files.keys().collect::<Vec<_>>(), &mut errors);
        if sound {
            let known = errors.len();
            d.link(&mut errors);
            // The entry is known by now; say which file it stands in.
            for x in &mut errors[known..] {
                let place = x.split_once(" > ").and_then(|(k, r)| Some((k, tables.get(k)?, r.split([':', ' ']).next()?)));
                if let Some((k, (file, _))) = place.and_then(|(k, l, id)| Some((k, l.iter().find(|e| id_of(e.1) == id)?))) {
                    *x = format!("{file}{}", &x[k.len()..]);
                } else if x.starts_with("texts > ") {
                    *x = x.replacen("texts", "texts.json", 1);
                }
            }
            if d.stages.len() == 7 {
                let worlds: Vec<&Value> = raw.files.iter().filter(|f| f.0.starts_with("worlds/")).map(|f| *f.1).chain([&d.world]).collect();
                with_names(&d.names.clone(), || d.guests(&l_lots, &l_casts, &worlds, &mut errors));
            }
        }
        if errors.is_empty() {
            Ok(d)
        } else {
            let more = errors.len().saturating_sub(40);
            errors.truncate(40);
            let mut s = errors.join("\n");
            if more > 0 {
                s += &format!("\n...and {more} more");
            }
            Err(s)
        }
    }

    /// Compile programs, build lookup tables, and check what serde cannot.
    fn link(&mut self, e: &mut Vec<String>) {
        // A club's evening is a kind of party.
        for c in &self.clubs {
            if c.does.is_none() || c.skill.is_none() || c.day > 6 || c.hours <= 0.0 || !self.venues.iter().any(|v| v.id == c.at) {
                e.push(format!("clubs > {}: needs `at` (a venue), `day` 0 to 6, `hours`, `does` and `skill`", c.id));
                continue;
            }
            if self.parties.iter().any(|p| p.id == c.id) {
                e.push(format!("clubs > {}: a kind of party has that id", c.id));
            }
            let buffs = ["party_flat", "party_good", "party_great"].map(|b| BuffKey::find(&self.names, b).unwrap_or_default());
            let m = c.meeting(&self.activities[c.does.i()].id, buffs);
            self.parties.push(m);
        }
        self.by_tag = vec![vec![]; self.names.tags.len()];
        for i in 0..self.interactions.len() {
            let key = ActKey(i as u16);
            let it = &mut self.interactions[i];
            let roles: Vec<(String, RoleDef)> = it.roles.iter().map(|(a, b)| (a.clone(), b.clone())).collect();
            let role_names: Vec<String> = roles.iter().map(|r| r.0.clone()).collect();
            it.role_list = roles;
            match compile(&it.steps, &role_names) {
                Ok(ops) => {
                    it.piece = ops.iter().find_map(|o| if let Op::Loop(l) = o { Some(l.piece.clone()).filter(|p| !p.is_empty()) } else { None }).unwrap_or_default();
                    it.ops = ops
                }
                Err(x) => e.push(format!("interactions > {}: {x}", it.id)),
            }
            match &it.on {
                On::Person => self.on_person.push(key),
                On::Me => self.on_me.push(key),
                On::Broken => self.on_broken.push(key),
                o => {
                    for t in o.tags() {
                        self.by_tag[t.i()].push(key);
                    }
                }
            }
        }
        for o in &self.objects {
            for s in &o.slots {
                let edge = o.size[0].max(o.size[2]) / 2.0 + 1.6;
                if s.p().len() > edge {
                    e.push(format!("objects > {}: slot \"{}\" is too far from the object", o.id, s.id));
                }
            }
            if o.swatches.is_empty() {
                e.push(format!("objects > {}: needs at least one swatch", o.id));
            }
        }
        for t in &self.traits {
            if !["feelings", "hobby", "social", "habits"].contains(&t.group.as_str()) {
                e.push(format!("traits > {}: group \"{}\" is none of feelings, hobby, social, habits", t.id, t.group));
            }
            for x in &t.excludes {
                let back = &self.traits[x.i()];
                let me = TraitKey::find(&self.names, &t.id).unwrap_or_default();
                if !back.excludes.contains(&me) {
                    e.push(format!("traits > {}: excludes {}, but not the other way round", t.id, back.id));
                }
            }
        }
        for c in &self.careers {
            let most = if c.kind == "adult" { 10 } else { 5 };
            if c.ranks.is_empty() || c.ranks.len() > most || c.kind == "adult" && c.ranks.len() != most {
                e.push(format!("careers > {}: has {} ranks; a career for adults has 10, one for teens and school 1 to 5", c.id, c.ranks.len()));
            }
        }
        for k in self.texts.keys() {
            if let Some((_, t)) = k.split_once('@') {
                if !self.traits.iter().any(|x| x.id == t) {
                    e.push(format!("texts > {k}: there is no trait \"{t}\""));
                }
            }
        }
        for s in &self.socials {
            if !s.pair.is_empty() {
                for r in ["a", "b"] {
                    let id = format!("{}_{r}", s.pair);
                    if self.names.anims.find(&id).is_none() {
                        e.push(format!("socials > {}: no animation called {id}", s.id));
                    }
                }
            }
            if s.lines.is_empty() {
                e.push(format!("socials > {}: needs at least one line", s.id));
            }
        }
        if self.needs.len() != 6 {
            e.push("needs.json: all six needs must be there, once each".into());
        }
        self.needs.sort_by_key(|x| x.id);
        self.stages.sort_by_key(|x| x.id);
        if self.stages.len() != 7 {
            e.push("stages.json: all seven life stages must be there, once each".into());
        }
        let n = self.names.clone();
        let tag = |s: &str| Tag::find(&n, s).unwrap_or_default();
        let mut k = Known {
            acts: n.interactions.names.iter().enumerate().map(|(i, s)| (s.clone(), ActKey(i as u16))).collect(),
            tag_seat: tag("seat"),
            tag_table: tag("dining_table"),
            tag_electric: tag("electric"),
            tag_appliance: tag("appliance"),
            tag_plumbing: tag("plumbing"),
            tag_child_only: tag("child_only"),
            tag_double: tag("double"),
            tag_food: tag("food"),
            tag_dirty: tag("dirty_dish"),
            ..Known::default()
        };
        let mut need = |ix: &Index, what: &str, s: &str| match ix.find(s) {
            Some(i) => i,
            None => {
                e.push(format!("the game needs a {what} called \"{s}\""));
                0
            }
        };
        k.fine = MoodKey(need(&n.moods, "mood", "fine"));
        k.carry = AnimKey(need(&n.anims, "animation", "walk_carry"));
        k.listen = AnimKey(need(&n.anims, "animation", "listen"));
        k.listen_bored = AnimKey(need(&n.anims, "animation", "listen_bored"));
        k.listen_hurt = AnimKey(need(&n.anims, "animation", "listen_hurt"));
        k.idle_acts = ActivityKey(need(&n.activities, "activity", "idle"));
        k.talk = ActivityKey(need(&n.activities, "activity", "talk"));
        k.travel = ActivityKey(need(&n.activities, "activity", "travel"));
        k.work = ActivityKey(need(&n.activities, "activity", "work"));
        k.school = ActivityKey(need(&n.activities, "activity", "school"));
        k.go_out = k.acts.get("go_out").copied();
        k.go_home = k.acts.get("go_home").copied();
        self.k = k;
    }

    pub fn tune(&self, key: &str, default: f32) -> f32 {
        self.tuning.get(key).copied().unwrap_or(default)
    }
    pub fn act(&self, k: ActKey) -> &InteractionDef {
        &self.interactions[k.i()]
    }
    /// Look up an interaction the code itself starts.
    pub fn venue(&self, kind: &str) -> Option<&VenueDef> {
        self.venues.iter().find(|v| v.id == kind)
    }
    pub fn act_named(&self, id: &str) -> Option<ActKey> {
        self.k.acts.get(id).copied()
    }
    pub fn obj(&self, k: ObjKey) -> &ObjectDef {
        &self.objects[k.i()]
    }
    pub fn item(&self, k: ItemKey) -> &ItemDef {
        &self.items[k.i()]
    }
    pub fn buff(&self, id: &str) -> BuffKey {
        BuffKey::find(&self.names, id).unwrap_or_default()
    }
    pub fn skill(&self, id: &str) -> SkillKey {
        SkillKey::find(&self.names, id).unwrap_or_default()
    }
    pub fn trait_(&self, id: &str) -> TraitKey {
        TraitKey::find(&self.names, id).unwrap_or_default()
    }
    pub fn tag(&self, id: &str) -> Tag {
        Tag::find(&self.names, id).unwrap_or_default()
    }
    pub fn anim(&self, id: &str) -> AnimKey {
        AnimKey::find(&self.names, id).unwrap_or_default()
    }
    pub fn item_key(&self, id: &str) -> ItemKey {
        ItemKey::find(&self.names, id).unwrap_or_default()
    }
    pub fn activity(&self, id: &str) -> ActivityKey {
        ActivityKey::find(&self.names, id).unwrap_or_default()
    }
    pub fn feeling(&self, id: &str) -> FeelKey {
        FeelKey::find(&self.names, id).unwrap_or_default()
    }
    pub fn anim_ticks(&self, k: AnimKey) -> u32 {
        self.anims.get(k.i()).map(|a| a.ticks()).unwrap_or(10)
    }
}
