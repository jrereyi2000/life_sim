//! Filling in sentences, speech bubbles without a conversation, and diaries.
use crate::defs::Defs;
use crate::person::Entry;
use crate::state::World;
use serde_json::json;

const DIARY_MAX: usize = 120;

impl World {
    /// A stable pick from a word list: no dice are used, so reading or not reading text never changes the world.
    fn word<'a>(&self, d: &'a Defs, list: &str, salt: u32) -> &'a str {
        match d.texts.get(list) {
            Some(l) if !l.is_empty() => {
                let h = (self.tick ^ salt.wrapping_mul(2_654_435_761)).wrapping_mul(0x9E37_79B1);
                &l[(h >> 7) as usize % l.len()]
            }
            _ => "something",
        }
    }

    /// Replace {me}, {you}, {they}, {them}, {their}, {who}, {topic}, {thing}, {dish}, {place}, {job}, {day}.
    pub fn fill(&self, d: &Defs, me: u32, you: u32, text: &str) -> String {
        if !text.contains('{') {
            return text.to_string();
        }
        let mut s = text.to_string();
        let mine = self.people.get(me);
        let theirs = self.people.get(you);
        if let Some(p) = mine {
            s = s.replace("{me}", &p.first);
        }
        let you_name = theirs.map(|p| p.first.clone()).unwrap_or_else(|| "somebody".into());
        s = s.replace("{you}", &you_name).replace("{who}", &you_name);
        let (a, b, c) = theirs.map(|p| p.relation_words()).unwrap_or(("they", "them", "their"));
        s = s.replace("{they}", a).replace("{them}", b).replace("{their}", c);
        for (k, list) in [
            ("{topic}", "topics"),
            ("{thing}", "things"),
            ("{dish}", "dishes"),
            ("{place}", "places"),
            ("{animal}", "animals"),
        ] {
            if s.contains(k) {
                s = s.replace(k, self.word(d, list, me ^ (you << 8)));
            }
        }
        if s.contains("{job}") {
            let j = mine
                .and_then(|p| p.job.as_ref())
                .filter(|j| d.careers[j.career.i()].kind != "school")
                .map(|j| d.careers[j.career.i()].ranks[j.rank].title.to_lowercase())
                .unwrap_or_else(|| "professional optimist".into());
            s = s.replace("{job}", &j);
        }
        if s.contains("{day}") {
            s = s.replace("{day}", crate::clock::DAY_NAMES[crate::clock::weekday(self.tick)]);
        }
        s
    }

    /// Say something from texts.json outside a conversation.
    pub fn say(&mut self, d: &Defs, pid: u32, to: u32, list: &str, icon: &str) {
        let text = self.word(d, list, pid).to_string();
        let text = self.fill(d, pid, to, &text);
        self.event(json!({"t": self.tick, "k": "say", "who": pid, "to": to, "icon": icon, "text": text, "tone": "", "social": ""}));
    }

    pub fn write_diary(&mut self, pid: u32, weight: u8, text: String) {
        let t = self.tick;
        let Some(p) = self.people.get_mut(pid) else { return };
        if p.stage <= crate::defs::Stage::Toddler {
            return;
        }
        // The same thought twice in a day is one thought.
        if p.diary.iter().rev().take(6).any(|e| e.text == text && t - e.t < 14_400) {
            return;
        }
        p.diary.push(Entry { t, w: weight.max(1), text });
        if p.diary.len() > DIARY_MAX {
            // Forget the least important old thing.
            let keep_new = p.diary.len() - 20;
            let i = (0..keep_new).min_by_key(|i| (p.diary[*i].w, p.diary[*i].t)).unwrap();
            p.diary.remove(i);
        }
    }
}
