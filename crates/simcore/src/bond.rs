//! Relationships: two scores, labels, lasting feelings, attraction, jealousy, kinship and the big romantic moments.
use crate::defs::*;
use crate::keys::*;
use crate::state::*;
use serde_json::json;

impl World {
    /// What `b` is to `a`, by blood or adoption.
    pub fn kinship(&self, a: u32, b: u32) -> Option<&'static str> {
        let (p, q) = (self.people.get(a)?, self.people.get(b)?);
        let word = |she, he, they| match q.pronoun.as_str() {
            "she" => she,
            "he" => he,
            _ => they,
        };
        if p.parents.contains(&b) {
            return Some(word("mother", "father", "parent"));
        }
        if q.parents.contains(&a) {
            return Some(word("daughter", "son", "child"));
        }
        if p.parents.iter().any(|x| q.parents.contains(x)) {
            return Some(word("sister", "brother", "sibling"));
        }
        let up = |x: &[u32]| -> Vec<u32> {
            x.iter().filter_map(|i| self.people.get(*i)).flat_map(|p| p.parents.clone()).collect()
        };
        let (pg, qg) = (up(&p.parents), up(&q.parents));
        if pg.contains(&b) {
            return Some(word("grandmother", "grandfather", "grandparent"));
        }
        if qg.contains(&a) {
            return Some(word("granddaughter", "grandson", "grandchild"));
        }
        if q.parents.iter().any(|x| pg.contains(x)) && !pg.is_empty() {
            return Some("cousin");
        }
        if pg.iter().any(|x| q.parents.contains(x)) {
            return Some(word("aunt", "uncle", "aunt or uncle"));
        }
        if qg.iter().any(|x| p.parents.contains(x)) {
            return Some(word("niece", "nephew", "nibling"));
        }
        if pg.iter().any(|x| qg.contains(x)) {
            return Some("cousin");
        }
        None
    }

    /// The word for a relationship, seen from `a`.
    pub fn label(&self, a: u32, b: u32) -> String {
        let r = self.rel(a, b);
        let word = |she: &str, he: &str, they: &str| match self.people.get(b).map(|p| p.pronoun.as_str()) {
            Some("she") => she.to_string(),
            Some("he") => he.to_string(),
            _ => they.to_string(),
        };
        if let Some(r) = r {
            match r.bond {
                Bond::Married => return word("wife", "husband", "spouse"),
                Bond::Engaged => return "engaged".into(),
                Bond::Dating => return word("girlfriend", "boyfriend", "partner"),
                Bond::Ex if r.friend > -30.0 && r.friend < 50.0 => return "ex".into(),
                Bond::Ex if r.friend <= -30.0 => return "bitter ex".into(),
                _ => {}
            }
        }
        if let Some(k) = self.kinship(a, b) {
            return k.into();
        }
        let Some(r) = r else { return "stranger".into() };
        if r.romance > 35.0 {
            return if r.friend > 40.0 { "sweetheart" } else { "crush" }.into();
        }
        match r.friend {
            f if f >= 80.0 => "best friend",
            f if f >= 50.0 => "good friend",
            f if f >= 22.0 => "friend",
            f if f > -12.0 => "acquaintance",
            f if f > -40.0 => "sore spot",
            f if f > -70.0 => "rival",
            _ => "sworn enemy",
        }
        .into()
    }

    pub fn both_grown(&self, a: u32, b: u32) -> bool {
        [a, b].iter().all(|p| self.people.get(*p).is_some_and(|p| p.stage.grown()))
    }

    pub fn befriend(&mut self, d: &Defs, a: u32, b: u32, friend: f32, romance: f32) {
        if friend == 0.0 && romance == 0.0 {
            return;
        }
        // Love is for grown-ups; the data already says so, this makes sure.
        let romance = if self.both_grown(a, b) { romance } else { 0.0 };
        let friend = if friend > 0.0 { self.liking(a, b, friend) } else { friend };
        let romance = if romance > 0.0 { self.warmth(a, b, romance) } else { romance };
        let before = self.label(a, b);
        let r = self.rel_mut(a, b);
        // The last stretch to either end is the hardest.
        let ease = |x: f32, v: f32| if x * v > 0.0 { v * (1.02 - x * x / 10_000.0) } else { v };
        r.friend = (r.friend + ease(r.friend, friend)).clamp(-100.0, 100.0);
        r.romance = (r.romance + ease(r.romance, romance)).clamp(-100.0, 100.0);
        r.last = r.last.max(1);
        let (f, ro) = (r.friend, r.romance);
        self.event(json!({"t": self.tick, "k": "rel", "a": a, "b": b, "friend": friend, "romance": romance}));
        let after = self.label(a, b);
        if before != after && self.kinship(a, b).is_none() {
            self.event(json!({"t": self.tick, "k": "label", "a": a, "b": b, "label": after}));
            let (na, nb) = (self.p(a).first.clone(), self.p(b).first.clone());
            let line = match after.as_str() {
                "best friend" => Some("{n} is my best friend now. I am not crying, it is the onions."),
                "good friend" => Some("I think {n} and I are proper friends."),
                "rival" => Some("{n} and I are not on good terms."),
                "sworn enemy" => Some("{n}. The nerve of {n}."),
                "crush" => Some("I keep thinking about {n}. How inconvenient."),
                _ => None,
            };
            if let Some(l) = line {
                self.write_diary(a, 3, l.replace("{n}", &nb));
                self.write_diary(b, 3, l.replace("{n}", &na));
            }
        }
        if friend > 0.0 {
            self.want_friend(d, a, f);
            self.want_friend(d, b, f);
        }
        let _ = ro;
    }

    /// A named lasting feeling `of` holds about `about`.
    pub fn feel(&mut self, d: &Defs, of: u32, about: u32, key: FeelKey, cause: &str) {
        if key.is_none() {
            return;
        }
        let def = &d.feelings[key.i()];
        let until = self.tick + (def.days * 14_400.0) as u32;
        let why = self.fill(d, of, about, &def.why);
        let cause = if cause.is_empty() { why.clone() } else { format!("{why} ({})", cause.to_lowercase()) };
        let r = self.rel_mut(of, about);
        r.feelings.retain(|f| f.of != of || !def.ends.contains(&f.def));
        match r.feelings.iter_mut().find(|f| f.of == of && f.def == key) {
            Some(f) => f.until = until,
            None => {
                r.feelings.push(Feeling { def: key, of, until, cause });
                self.event(json!({"t": self.tick, "k": "feeling", "who": of, "about": about, "id": def.id, "why": why}));
                let n = self.p(about).first.clone();
                self.write_diary(of, 2, format!("About {n}: {why}."));
            }
        }
        self.buff(d, of, def.moodlet, about, "");
    }
    pub fn unfeel(&mut self, of: u32, about: u32, keys: &[FeelKey]) {
        if let Ok(i) = self.rel_ix(of, about) {
            self.rels[i].feelings.retain(|f| !(f.of == of && keys.contains(&f.def)));
        }
    }

    /// -1..1: how taken `me` is with `to`, from taste, looks after themselves, mood and shared traits.
    pub fn attraction(&self, d: &Defs, me: u32, to: u32) -> f32 {
        let (p, q) = (self.p(me), self.p(to));
        let mut a = 0.05;
        a += 0.3 * q.traits.iter().filter(|t| p.turn_ons.contains(t)).count() as f32;
        a -= 0.35 * q.traits.iter().filter(|t| p.turn_offs.contains(t)).count() as f32;
        a += 0.12 * q.traits.iter().filter(|t| p.traits.contains(t)).count() as f32;
        a += 0.03 * q.skill(d.skill("charm")) as f32;
        if q.needs[3] < 25.0 {
            a -= 0.25;
        }
        // A quirk nobody can explain, fixed for the pair.
        let h = (me.min(to).wrapping_mul(73_856_093) ^ me.max(to).wrapping_mul(19_349_663)) >> 5;
        a += (h % 100) as f32 / 100.0 * 0.5 - 0.22;
        a.clamp(-1.0, 1.0)
    }

    /// Partners who see something they should not.
    pub fn jealous_eyes(&mut self, d: &Defs, me: u32, to: u32, serious: bool) {
        for (guilty, with) in [(me, to), (to, me)] {
            let hurt = self.p(guilty).partner;
            if hurt == 0 || hurt == with {
                continue;
            }
            let Some(h) = self.people.get(hurt) else { continue };
            let saw = h.present() && !h.asleep && h.lot == self.p(guilty).lot && self.person_room(hurt) == self.person_room(guilty);
            // This is a small town with a café in the middle.
            if !saw && (h.dead || !self.rng.chance(if serious { 0.3 } else { 0.08 })) {
                continue;
            }
            let h = self.p(hurt);
            if h.has(d.trait_("easygoing")) && !serious {
                continue;
            }
            let k = if h.has(d.trait_("jealous")) { 1.6 } else { 1.0 };
            self.count.add("jealousy");
            let cause = match (saw, serious) {
                (true, true) => "saw the kiss",
                (true, false) => "saw the flirting",
                (false, true) => "heard about a kiss",
                _ => "heard about some flirting",
            };
            self.feel(d, hurt, guilty, d.feeling(if serious { "betrayed" } else { "jealous" }), cause);
            self.feel(d, hurt, with, d.feeling("jealous"), cause);
            self.befriend(d, hurt, guilty, -12.0 * k, -14.0 * k);
            self.befriend(d, hurt, with, -10.0 * k, 0.0);
            if saw {
                self.emote(d, hurt, "startle");
            }
        }
    }

    fn set_bond(&mut self, a: u32, b: u32, bond: Bond) {
        let t = self.tick;
        let r = self.rel_mut(a, b);
        (r.bond, r.bond_since) = (bond, t);
        let on = matches!(bond, Bond::Dating | Bond::Engaged | Bond::Married);
        self.pm(a).partner = if on { b } else { 0 };
        self.pm(b).partner = if on { a } else { 0 };
        self.event(json!({"t": self.tick, "k": "bond", "a": a, "b": b, "bond": bond}));
    }

    /// Native consequences of particular socials.
    pub fn social_event(&mut self, d: &Defs, event: &str, a: u32, b: u32, landed: bool) {
        let (na, nb) = (self.p(a).first.clone(), self.p(b).first.clone());
        let love = self.could_love(a, b);
        match event {
            "kiss" if landed && love => {
                if !self.rel(a, b).is_some_and(|r| r.kissed) {
                    self.rel_mut(a, b).kissed = true;
                    self.write_diary(a, 4, format!("I kissed {nb}. The world carried on, which seemed rude."));
                    self.write_diary(b, 4, format!("{na} kissed me. I have replayed it eleven times."));
                }
            }
            "go_steady" if landed && love => {
                for (x, y) in [(a, b), (b, a)] {
                    let old = self.p(x).partner;
                    if old != 0 && old != y {
                        self.part(d, x, old, "left for somebody else");
                    }
                }
                self.count.add("couples");
                self.set_bond(a, b, Bond::Dating);
                self.notice("love", a, format!("{na} and {nb} are a couple now."));
                self.write_diary(a, 4, format!("{nb} and I are together. Officially."));
                self.write_diary(b, 4, format!("{na} asked. I said yes before the sentence was over."));
            }
            "propose" => {
                if landed && love {
                    self.count.add("engaged");
                    self.set_bond(a, b, Bond::Engaged);
                    self.notice("love", a, format!("{na} and {nb} are engaged!"));
                    self.write_diary(a, 5, format!("{nb} said yes. My knee hurts. Worth it."));
                    self.write_diary(b, 5, format!("{na} proposed and I said yes, loudly."));
                } else {
                    self.write_diary(a, 5, format!("I asked {nb} to marry me. The answer was quiet and it was no."));
                }
            }
            "marry" if landed && love => {
                self.set_bond(a, b, Bond::Married);
                self.notice("love", a, format!("{na} and {nb} are married!"));
                self.write_diary(a, 5, format!("Married {nb} today. Wore the good shoes."));
                self.write_diary(b, 5, format!("Married {na} today. Nobody fainted."));
                for x in [a, b] {
                    self.buff(d, x, d.buff("just_married"), if x == a { b } else { a }, "");
                }
                self.move_together(d, a, b);
            }
            "break_up" => self.part(d, a, b, "it ended"),
            "apologize" if landed => {
                let keys: Vec<FeelKey> = d
                    .feelings
                    .iter()
                    .enumerate()
                    .filter(|(_, f)| f.accept < 0.0 && f.id != "grieving")
                    .map(|(i, _)| FeelKey(i as u16))
                    .collect();
                self.unfeel(b, a, &keys);
            }
            "move_in" if landed => self.move_together(d, a, b),
            "try_baby" if landed && love => self.try_for_baby(d, a, b),
            "gift" if landed => {
                let h = self.p(a).home;
                self.money(h, -20, "a small gift");
            }
            "teach" => {
                // Pass on whatever they know best.
                let best = (0..d.skills.len())
                    .map(|i| SkillKey(i as u16))
                    .max_by_key(|k| self.p(a).skill(*k).saturating_sub(self.p(b).skill(*k)))
                    .unwrap_or_default();
                if landed && !best.is_none() {
                    let l = self.p(a).skill(best) as f32;
                    self.practise(d, b, best, 8.0 + 3.0 * l);
                    self.practise(d, a, d.skill("parenting"), 3.0);
                }
            }
            "homework_help" if landed => {
                if let Some(j) = &mut self.pm(b).job {
                    j.homework = (j.homework - 18.0).max(0.0);
                }
                self.practise(d, a, d.skill("parenting"), 8.0);
            }
            "ask_leave" => {
                if self.p(b).home != self.p(a).home {
                    self.send_home(d, b);
                }
            }
            _ => {}
        }
    }

    /// End a couple.
    pub fn part(&mut self, d: &Defs, a: u32, b: u32, why: &str) {
        self.count.add(if self.rel(a, b).is_some_and(|r| r.bond == Bond::Married) { "divorces" } else { "break_ups" });
        self.set_bond(a, b, Bond::Ex);
        let (na, nb) = (self.p(a).first.clone(), self.p(b).first.clone());
        let r = self.rel_mut(a, b);
        r.romance = (r.romance - 45.0).clamp(-100.0, 10.0);
        r.friend = (r.friend - 25.0).max(-100.0);
        self.feel(d, b, a, d.feeling("heartbroken"), why);
        self.buff(d, a, d.buff("broke_it_off"), b, "");
        self.notice("love", a, format!("{na} and {nb} are no longer together."));
        self.write_diary(a, 5, format!("It is over with {nb}. The flat is very quiet when you listen."));
        self.write_diary(b, 5, format!("{na} ended it. I have eaten toast for two meals."));
    }

    /// Friendships cool without contact; feelings run out. Once a day.
    pub fn day_bonds(&mut self, d: &Defs) {
        let t = self.tick;
        for i in 0..self.rels.len() {
            let (a, b) = (self.rels[i].a, self.rels[i].b);
            let kin = self.kinship(a, b).is_some();
            let same = self.people.get(a).map(|p| p.home) == self.people.get(b).map(|p| p.home);
            let r = &mut self.rels[i];
            r.feelings.retain(|f| f.until > t);
            let idle = (t - r.last.min(t)) as f32 / 14_400.0;
            if same && r.friend > 78.0 {
                // Living together takes the shine off a little.
                r.friend -= (r.friend - 78.0) * 0.08;
            }
            if idle > 1.0 && !same {
                let k = if kin { 0.4 } else { 1.0 };
                let pull = |x: f32, by: f32| if x > 0.0 { (x - by).max(0.0) } else { (x + by * 0.6).min(0.0) };
                r.friend = pull(r.friend, 0.5 * k);
                r.romance = pull(r.romance, 0.5 * k);
            }
        }
        self.day_feelings(d);
    }

    /// Feelings that come by themselves: missing somebody, and a crush.
    fn day_feelings(&mut self, d: &Defs) {
        let t = self.tick;
        for i in 0..self.rels.len() {
            let r = &self.rels[i];
            let (a, b, f, ro) = (r.a, r.b, r.friend, r.romance);
            let idle = (t - r.last.min(t)) as f32 / 14_400.0;
            if f < 12.0 || self.p(a).dead || self.p(b).dead {
                continue;
            }
            let apart = self.p(a).home != self.p(b).home;
            for (x, y) in [(a, b), (b, a)] {
                if self.p(x).stage < Stage::Child {
                    continue;
                }
                if apart && idle > 3.0 && idle < 12.0 && (f > 50.0 || self.p(x).partner == y || self.is_kin(x, y) && f > 30.0) && self.rng.chance(0.25) {
                    self.feel(d, x, y, d.feeling("misses"), "");
                } else if ro < 25.0 && idle < 3.0 && self.p(x).partner == 0 && self.could_love(x, y) && self.attraction(d, x, y) > 0.4 && self.rng.chance(0.12) {
                    self.feel(d, x, y, d.feeling("crush"), "");
                }
            }
        }
    }

    /// Whoever loves them shares in their good news.
    pub fn proud_kin(&mut self, d: &Defs, pid: u32, what: &str) {
        let l: Vec<u32> = self.people.iter().filter(|q| !q.dead && q.id != pid && q.stage >= Stage::Child && (q.partner == pid || self.is_kin(q.id, pid)) && self.friend(q.id, pid) > 20.0).map(|q| q.id).collect();
        for q in l {
            self.feel(d, q, pid, d.feeling("proud"), what);
        }
    }
}
