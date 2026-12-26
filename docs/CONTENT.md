# Adding content

Everything below is data in `data/`. No engine change, no compile: add an entry, then
```
target/release/simcli check                       # names every mistake by file, entry and field
target/release/simcli sweep --only my_interaction # does it run to the end on every object that offers it?
target/release/simcli watch --days 3 --family --seed 4   # do people use it?
target/release/simcli soak --households 40 --days 14     # does the town still live well?
```
Every file is a list `[{"id": ...}, ...]` (except `tuning`, `names`, `texts`). Ids are lower_snake_case and are what saves refer to: rename never, delete with care. Misspelt fields and unknown ids are refused.
`check` tells every mistake it can find at once (40 lines at most): file, entry, field, what stands there, what may stand there, and the nearest known word. Besides ids and fields it looks at
numbers (prices, sizes, factors, chances, levels 0 to 10, hours 0 to 24, weekdays 0 to 6, `[shortest, longest]` the right way round), words from a fixed set (tones, stages, seasons, kinds of place, recipe kinds,
stats, outfits, party `hit`s, lists in `texts.json`, words in braces), empty `steps`, branches, goals and lists, tags that nothing asks for, file names nobody reads, casts and worlds (people, traits, jobs, ties),
blueprints, and whether the models are in `assets/` (`--assets DIR` when they are elsewhere). It cannot see whether something is fun, or whether anybody will ever want to do it: that is what `sweep`, `watch` and `soak` are for.
The rules are the table at the top of `crates/simcore/src/defs/check.rs`. A tag that only describes a thing goes into `TAGS` there.
The exact field lists, with comments, are the structs in `crates/simcore/src/defs/`.

| File | One entry is |
|---|---|
| `needs.json` | how fast a meter falls per hour (awake, asleep, by stage) and which moodlet each band gives |
| `stages.json` | life stage: days, height, walking speed, number of traits |
| `moods.json` | mood: colour, idle and walk clip, skill gain, effect on talk; `weight` = how much its moodlets count |
| `moodlets.json` | `{id, name, mood, strength, hours, why, diary}`; `hours` 0 = lasts while its cause lasts; `why` may use `{who}` `{what}` |
| `traits.json` | multipliers: `activities`, `interactions`, `decay`, `moods`, `says` and `hears` (by tone), `skills`; plus `whims`, `after`, `during`, `swaps`, `bedtime`, `tidy`, `work`, `excludes` |
| `skills.json` | 10 `unlocks` lines, whether children can learn it |
| `careers.json` | 10 `ranks` (title, pay, hours, days, needs), `task`, ideal `mood`, `venue`, `stations`, `anecdotes`, `likes` by trait |
| `recipes.json` | `kind` (meal, snack, grill), `level`, `cost`, `filling`, `chop` and `cook` minutes, `plate` item |
| `items.json` | small things: `model`, `tags`, `spoils`, `leaves` (what remains), `mess`, `stack`, `abandon` |
| `wants.json` | small wishes: `goal`, `when`, `traits`, `weight`, `sparks` |
| `ambitions.json` | what people live for: `ages`, `traits` (who chooses it), `tools` (objects neighbours buy for it), `tiers` of `goals`, `perk` at the end |
| `perks.json` | lasting gifts: `cost` in sparks (0 = only by an ambition), `decay`, `skills`, `moods` (by feel), `charm` (by tone), `earn`, `bills`, `burn`, `work`, `quality`; or `once` with `now` |
| `finds.json` | fish, crops and finds: `worth`, `weight` (below 1 = rare, in the paper), `level`, `hours`, `seasons`, `size` in kilos, `days` to grow |
| `feelings.json` | lasting feelings about a person: `days`, `accept` (easier or harder to please), `moodlet`, `seek` (looks for them more or less), `tones`, `ends` (other feelings), `lines` by tone |
| `upgrades.json` | what clever hands do to things: `tags` it fits, repair `level`, `wear` and `dirt` (factors), `stat` (added to every quality), `bills` (none), `fire` (cannot burn) |
| `fears.json` | `from` {moodlet: chance}, `traits` (factors on the chance), `activities` and `interactions` (below 1 = avoided), `moodlet` when they do it all the same, `cure` (a goal as in `wants.json`), `cure_text` |
| `lot_traits.json` | `moodlet` while there (hours 0), `skills` (factors), `charm` by tone (added), `bills` `ghosts` `growth` `wear` (factors), `quality` of meals and works; worlds give them with `traits` on a lot |
| `activities.json` | groups of interactions; `stale` = hours until it feels fresh again |
| `socials.json` | things to say, see below |
| `interactions/*.json` | things to do, see below |
| `objects/*.json` | things to place; format in docs/ARCHITECTURE.md |
| `venues.json` | kind of public place: `hours`, `staff`, `private` tags (staff only), `stay` minutes, `offers`, `base`, `when` `[from, to, factor]`, `traits`, `stages`, `menu` (`item` or `recipe`, `price`) |
| `parties.json` | kind of party: `cost`, `hours`, `guests`, `where`, `goals` (`hit` = what counts, see below), `boost` (activity → factor), `tones`, `tiers` |
| `clubs.json` | weekly meeting: `at` (kind of lot), `day` (0 = Monday), `from`, `hours`, `does` (activity that counts) and `times`, `skill` it teaches, `boost`, `tones` as for parties, `traits` (who is drawn to it: factor, 1.4 and up joins), `evenings` (names of a poor, fair and great one). Each club becomes a kind of party with its own id |
| `casts/*.json` | people to add to a town: `households` (as in worlds, without lots), `ties` across them by name, `news` |
| `lots/*.json` | blueprints; written by `tools/town/make_town.py`, edit its .py files instead |
| `replays/*.json` | recorded scenes, see docs/API.md |
| `worlds/*.json` | lots with walls and furniture, households with people and ties |

## An interaction
```json
{"id":"play_piano","name":"Play the piano","doing":"playing the piano","desc":"...","icon":"music","activity":"music",
 "on":{"tag":"piano"}, "ages":["child","teen","young_adult","adult","elder"], "chatty":true, "resume":true,
 "when":[{"if":"need","need":"rest","min":10,"why":"Too tired to play"}],
 "roles":{"seat":{"tag":["chair","seat"],"slot":"sit","within":3,"optional":true}},
 "steps":[{"do":"goto"},{"do":"loop","anim":"play_piano","minutes":[20,60],"until":{"fun":95},"per_hour":{"fun":26},"stat":"fun","skill":{"music":1}},{"do":"wear","amount":0.4}],
 "auto":{"offers":{"fun":30},"base":0.03,"hours":[[22,8,0.1]],"moods":{"inspired":1.6},"traits":{"musical":3},"cooldown":120,"skill":"music"}}
```
- `on`: `{"tag":...}` objects, `{"item":...}` loose things, `"person"`, `"me"`, `"broken"`. A new object with the tag gets the interaction at once.
- `ages` default: teen and older. `private`: others keep out of the room. `anyway`: works on broken or dirty objects. `cold`: works without power. `hidden`: never in menus. `choices`: `recipe:meal` or `career`.
- `roles`: further objects found nearby. `slot` a slot id or kind, `"near"` = stand beside it. `later` = a call step picks it. `table` = seat with a free place at a table.
- `auto`: left out = nobody does it unasked. `offers` = promised gain per need; `for_them` = for the person cared for; `base` = pull without need; `hours` `[from, to, factor]`, first match counts; `only_below`; `limit` per household and `group`. Typical `base`: 0.02 to 0.1 for hobbies, 0.2 to 0.4 for chores.

### Steps
| step | does |
|---|---|
| `goto {role, slot}` | walk to a slot and take its posture (`role` left out = the target) |
| `goto_item`, `goto_person {near}`, `wander {to: near, indoors, outdoors, gate}`, `stand` | moving |
| `anim {id, times, upper}` | play a clip (a list = one at random) |
| `loop {anim, minutes, until, per_hour, stat, skill, eat, asleep, piece, buff, care, recipe}` | go on doing something |
| `spawn {item}`, `take {more}`, `put {role, surface}`, `take_back`, `let_go {role}` (others may have its place), `turn {item}`, `discard` | things in the hands |
| `set {role, key, value, hold}`, `add`, `dirty {add}`, `wear {amount}` | change the object; `hold` is taken back when the action ends in any way |
| `if {cond, then, else}`, `chance {p, skill, per_level, traits, then, else}` | branches |
| `buff {id, who}`, `need {who, add}`, `skill {id, minutes}`, `money {amount, why}`, `friend {add}` | consequences; `who`: me, target, room, home |
| `outfit {set}`, `say {line, icon}`, `diary {text, weight}`, `event {name}` | looks and words; `line` = a list in `texts.json` |
| `then {interaction, p, tidy}`, `invite {interaction, wait}` | what follows, who joins |
| `call {name, arg, n}` | native code, below |
| `end` | stop here |

An interruption at any step cleans up: held slots and `hold` values are given back, items follow their `abandon` rule.

### Conditions
`{"if": kind, ..., "why": "shown in the menu"}`. Mine: `need` `skill` `trait` `money` `mood` `moodlet` `job` `homework` `at_home` `somebody_in` `indoors` `bills_due` `birthday` `ghost_here` `stage` `alone` `people_home`. World: `hour` `season`. Target object: `state` `dirt` `has_tag`; item: `item_age` `item_ok`. Target person: `friend` `romance` `met` `family` `partner` `married` `single` `could_love` `same_home` `their_stage` `their_mood` `their_need` `their_skill` `they_feel` `i_feel`. Logic: `not {cond}`, `any {of}`; after a call, `result {is}`.

### Calls
Food: `meal_start` `meal_cook` `meal_plate` `call_table` `meal_make` `seat_for_food` `take_leftover` `chill` `wash_up`. Home: `clean_done` `mopped` `repaired` `upgrade` `lamp` `claim_bed` `pay_bills` `put_out`. Work: `commute` `find_job` `odd_jobs` `tips` `check_homework`. Hobbies: `chess` `wait_mate` `fish` `plant` `harvest` `search`. People: `converse` `seat_beside` `pick_baby` `lay_baby` `visit` `greet_host` `go_home` `birthday` `go_point`. New ones: a function in `hooks.rs` plus its name in `CALLS`.

## A social
```json
{"id":"tell_joke","name":"Tell a joke","desc":"...","tone":"funny","icon":"joke","anim":"talk_joke","chance":0.52,"skill":"humour","weight":1.4,
 "traits":{"playful":2},"moods":{"playful":1.5},"cooldown":3,"when":[],
 "good":{"friend":4,"fun":8,"company":6,"me":"told_joke","you":"laughed","react":"laugh","lines":["Stop, I have a stitch!"]},
 "bad":{"friend":-2,"me":"joke_died","react":"shrug","lines":["Was that the end?"]},
 "lines":["I used to be a {job}. Then I sat down."]}
```
`own_when`: like `when`, but only for people deciding on their own; the player may always ask for it.
Tones: friendly, funny, deep, mean, romantic, family, kid. `chance` is for a neutral stranger; tone of the talk, traits, moods, skill, friendship and feelings move it. `pair` plays a two-person clip. **Romantic socials must have `ages` and `to` of young_adult and older only**: a test checks the data, and the core refuses romance that involves anyone younger whatever the data says. Lines may use `{you} {me} {they} {them} {their} {who} {topic} {thing} {dish} {place} {animal} {job} {day}`. All writing is our own.

## Words
`texts.json` is a list of lines per key. Whatever has been said between two people, or written by one, does not come back until about 60 (talk) or 90 (diary) other lines were used, so ten lines per common thing are few and fifteen are good. `key@trait` holds lines only people with that trait use; they get two turns in five. `key~voice` holds lines of one of the eight ways people write their diaries (`terse` `gushing` `dry` `anxious` `grumpy` `dreamy` `practical`, and `child` for children); who writes how follows from their first trait that decides it (table `VOICES` in `crates/simcore/src/diary.rs`). Such lines get four turns in five while there is a fresh one; `day_end` `day_quiet` `day_good` `day_bad` `note_met` `note_skill` have them in every voice.

| key | used for |
|---|---|
| `say_<social>` | more lines for a social, besides its own `lines` |
| `yes_<social>`, `no_<social>` | answers to that very social (two times in three), else `yes_<tone>`, `no_<tone>` |
| `note_<what>` | one sentence for tonight's diary: `note_buff_<moodlet>` (for moodlets with `diary`), `note_feel_<feeling>`, `note_label_<label>`, `note_skill_<skill>`, `note_party_great` ... |
| `day_end`, `day_quiet`, `day_<mood>`, `day_love_new` ... | the last line of a day |

A diary entry is the two or three heaviest notes of the day (`weight` 1 to 3) in the order they happened, plus a last line; weight 4 and 5 are entries of their own at once. Notes may use `{you}` (first person: "I told {you}"), `{what}` and all words of socials. Write in the first person, never a number or a label. After `{they}` use only verbs that are the same for "she" and "they" ("{they} would laugh").

## A trait
`group` (`feelings`, `hobby`, `social`, `habits`) is required, and `excludes` has to stand on both traits.
Give it at least one thing that shows from outside: an `activities` factor of 2.5 or more, a `during` or `after` moodlet, or another bedtime. The soak prints how well each trait can be told from behaviour; under 60 % it is only a word on a panel.

Small habits (`interactions/self.json`: humming, straightening pictures, practising a wink) are the cheapest way: a short interaction on `"me"` with `base` near 0 and one or two traits at 10 or more. `simcli townsoak --towns 6 --days 14` prints the readability per trait in the town.

## A career
```json
{"id":"bakery","name":"Bakery","desc":"Up at four, home by noon.","kind":"adult","venue":"","mood":"happy",
 "task":{"text":"Cook something at home","activities":["cook"],"interactions":[],"minutes":20},
 "ranks":[{"title":"Flour carrier","pay":10,"hours":[5,12],"days":[0,1,2,3,4],"needs":{}}],
 "anecdotes":["The bread rose. So did I, eventually."],"likes":{"early_bird":2,"foodie":2}}
```
`kind` `adult` has exactly 10 `ranks` (the example shows one), `teen` up to 5. `needs` = skills for the step to this rank. `venue` = kind of lot where the work is seen (then `stations` = tags of the things they work at), `"out_of_town"` or `""` = by bus. Titles stand in sentences ("I am a flour carrier now"): begin them with a noun, or add the first word to `as_job` in `diary.rs`. The daily `task` counts fully when the player orders it, a quarter when they do it by themselves.

## A cast
`data/casts/harbour_folk.json` is the example to copy: `households` with `people` (`key` = short name for `ties`, everything but `stage` and `first` may be left out), `ties` by key or by the full name of somebody in the town, `news` for the paper. Alderwick has one free home; households without one are named in `left_out` of the answer, so move somebody out or give `homes` first.

## Clips
`data/anims.json` lists every clip with its `group`, `seconds` and a description; `simcli check` refuses others. Pair clips end in `_a` and `_b`.

## A party goal
`{"id","text","hit","need","points"}`. `hit`: `arrive` `eat` `together` (most people at the table at once) `talk` (exchanges that went well) `tone:funny` `act:dance` (an activity or interaction) `candles` `gift` `kiss` `vows`. Points of all goals add to 100; `tiers` are chosen by `score`.

## A goal (wishes and ambitions)
`{"kind": ...}`: `do {interaction | activity, times}` `say {tone | social, times}` `learn {skill}` `own {tag}` `earn {amount}` `befriend {value}` `mood {mood}` `promotion` `party {party, tier}` `make {piece, quality, times}`; and states of affairs, for ambitions only: `level {skill, level}` `savings {amount}` `friends {value, count}` `rank {rank}` `children {count}` `partner {married}` `collect {what, count}`.
