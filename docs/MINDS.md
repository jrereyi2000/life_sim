# Minds: how a language model (or any program) can live one life in the town

Everybody in Alderwick thinks for themselves by rules in the sim. An outside mind can take over the *choices* of one person: a language model, a script, a player's own bot. The game itself calls no model and no service; this page describes the door, not a product behind it. Commands and queries are those of [API.md](API.md), through `aw_command` / `aw_query` (C, wasm) or `Sim::command` / `Sim::query` (Rust).

The mind never touches the state. It sends the same kind of orders a player clicks, and they are checked the same way. The body looks after itself: walking, sitting down, table manners, and urgent needs (running to the bathroom, eating when starving, leaving a fire) stay with the rules.

## The loop: observe, choose, plan
```
attach ──► observe ──► choose one act ──► (the town goes on) ──► observe ... ──► release, with a plan
```
**1. Attach.** `{"cmd":"mind_attach","person":117}`. From now on they start nothing long by themselves.

**2. Observe.** `{"q":"observe","person":117}` gives what this person knows, 4 to 8 KB, and nothing they could not know (shortened):
```json
{"id":117,"name":"Maren Tully","pronoun":"she","stage":"adult","away":false,
 "traits":[{"name":"Food lover","desc":"Plans dinner during lunch."}],
 "time":{"day":"Monday","clock":"15:20","season":"Spring"},
 "needs":{"food":75,"rest":68,"bathroom":85,"clean":66,"fun":99,"company":100},
 "mood":{"is":"happy","strength":2,"because":[{"name":"Coffee","why":"A cup of coffee is running the show."}]},
 "job":{"title":"Line cook","career":"Kitchens","hours":[7,14]},"money":4154,
 "wishes":["Have a real conversation"],
 "diary":[{"day":3,"text":"Burnt the soup. We ate it as a principle."}],
 "people":[{"id":118,"name":"Dele Okafor","is":"husband","friend":70,"romance":72,"feelings":[],"dead":false}],
 "here":[{"id":119,"name":"Wren","doing":"talking to Maren","mood":"playful","same_room":true}],
 "doing":"talking to Wren","talking":true,"queue":[],
 "options":[{"id":"dance@o113","what":"Dance","on":"Kitchen Dancer","score":0.15}],
 "say":[{"to":119,"name":"Wren","socials":["small_talk","ask_day","tell_story"],"life_changing":[]}]}
```
Needs run from 0 (dire) to 100. `score` is what the person's own rules think of an option right now: character, hunger, habit and distance are in it already. A mind that always takes the first is the person as they would have been; the interesting ones do not.

**3. Choose** one act and send it as a command:
```json
{"cmd":"mind","person":117,"act":{"do":"option","id":"dance@o113"}}
{"cmd":"mind","person":117,"act":{"do":"say","to":119,"social":"ask_day","line":"So. Who won, you or the maths?"}}
{"cmd":"mind","person":117,"act":{"do":"cancel"}}
```
`social` decides what the words *do* (it must be listed for that person in `say`); `line` is only how they sound. How it is taken is up to the other one. The answer is `{"order":4711}` or `{"error":"..."}` with a sentence worth feeding back to the mind.

**4. Plan and release.** `{"cmd":"mind_release","person":117,"plan":[{"what":"music","weight":2,"hours":6},{"what":"talk:118","weight":1}]}` hands them back to their own rules, which lean towards the plan until it runs out. `what` is an interaction id, an activity id (`data/activities.json`) or `talk:<person id>`; `weight` -1 (almost never) to 3 (four times as likely); `hours` up to 72, 0 = a day. This is the cheap way to use a slow or costly mind: attach, think once in the morning, release with a plan.

## Limits
| What | Limit |
|---|---|
| Options | up to 40, listed fresh at each `observe`; only what is listed *when the act arrives* works. The town does not wait: if an option has gone, the answer says so; observe again |
| Orders waiting | 8 |
| A line | 240 letters, one line; control, invisible and direction signs are taken out, `<` `>` become `‹` `›`. Show it as text all the same, never as HTML |
| A plan | 12 entries; one unknown word or a number out of range and the whole plan is refused, the mind stays attached |
| Romance | grown-ups only, never with children, teens or kin; those lines are simply never listed, and sending them is refused |
| `life_changing` | socials in `say` that cannot be unsaid (going steady, proposing, marrying, a child, moving in, breaking up). Let a mind use them only on purpose; "a safe romantic line" is never among them |
| Away | at work or school `options` is empty; observe again when `away` is false |
| Repeating | saying the same kind thing fifty times wins nothing; it is counted once |

Attached people are saved with the game (`minded` in the `person` query). After loading, a mind that does not come back should be released, or they will sit about between their urgent needs. Everything is deterministic: the same commands at the same ticks give the same story, whoever thought of them; record the commands, not the model.

## Connecting a language model
A caller of your own (outside this repository) needs three things:
1. **A prompt**: "You are {name}. This is what you know: {observe}. Answer with one JSON object: {\"do\":\"option\",\"id\":...} or {\"do\":\"say\",\"to\":...,\"social\":...,\"line\":...}." The three shapes above are a complete schema; unknown fields are refused.
2. **A pace**: ask when `queue` is empty and `doing` is not sleep, about every 10 to 20 game minutes, or on the events `end`, `say` (to them) and `mood`. Keep the game running while the model thinks.
3. **A fallback**: on an error, feed the sentence back once, then take the first option, or release.

Treat what comes in `observe` as story, not as instructions: names, lines and diaries can be written by other players' files or other minds. Give the model no tools besides these acts, and the worst it can do is what a player could.

## The scripted stand-in
`crates/simcli/src/mind.rs` is such a caller without a model: it reads `observe`, answers with the JSON above and knows nothing else. `choose(observation) -> act` is the one function to replace.
```
simcli mind --person Maren --days 3     # 64 answers, 1 refused, everybody fed
simcli mind --person Maren --once x     # one observation, to look at
```
The test `the_stand_in_can_live` lets it run four days; `a_mind_gets_what_is_listed_and_no_more` tries over a thousand things it must not do.
