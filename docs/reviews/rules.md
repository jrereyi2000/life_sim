# Independent review of the rules engine

Reviewed: commit `a31aeda` (frozen copy). Nothing in the code was changed.
Reproductions are lists of `aw_command` JSON. `step N` = `aw_step(h, N)`, `until 9` = step to 09:00. World and seed are given for each.
In `first_house.json`: home 113, Maren 114, Dele 115, Wren 116. In `alderwick.json`: Caspian 1122 (home 1121), Yuki 1135 (home 1133).

## Verdict

The simulation underneath is solid. The game on top of it is thin.
About 390 fuzzed game days gave no panic and no save/load difference. Personalities really can be read from behaviour.
But the town plays itself. Doing nothing earns promotions, money and good moods, and never turning up for work costs nothing.
A few player-facing commands can also ruin a save or lose the player's family.

## MAJOR

**M1. One `go` order far off the map destroys the person and the save.**
`first_house`, seed 1: `until 9` · `{"cmd":"go","person":114,"x":3.5e38,"z":2,"level":0}` · `step 600`
- The order is accepted. Maren's position is NaN from then on, and the snapshot is no longer valid JSON.
- `aw_save` still writes a file, but loading it says "the save file is damaged: invalid type: null, expected f32". An autosave would overwrite a good save with it.
- The same unloadable save comes from `create_household` with a person of `"age":3.5e38` and a tie of `3.5e38` (sent together; not separated).
- Cause: a JSON number above the f32 range becomes infinity. Any non-finite f32 should be refused once, in `Sim::command`. `x: 1e30` is accepted too.

**M2. `move_out` leaves a family homeless, hungry and without any fallback.**
`first_house`, seed 1: `{"cmd":"move_out","home":113}` · `step 144000` (10 days)
- After 6 days food, bathroom and clean are at or near 0. By day 10, `counters.deaths` = `{"hunger":2}`.
- In Alderwick (seed 3, home 1105) nobody died in 12 days, because they can eat out, but Dele and Wren sat at food 0 for days.
- There is no warning. Moving house by "out, then in" is a normal thing for a player to do. Homeless people should be frozen, as in a household bin, or lodged somewhere.

**M3. The player's household can dissolve without the player being asked.**
Alderwick, seed 5, active home 1121, Caspian courting Yuki, no `ask_move_in` ordered:
- Day 5.0: "Caspian has moved in with Yuki."
- The active household is then empty, with 0 money, while `settings.active` still points at it. The player's only character lives in a six-person home they do not control.
- Offers that move, merge or split the active household need a yes from the player.

**M4. Never going to work has no consequence.**
Alderwick, seed 9, active 1121: cancel `go_to_work` (`cancel`, order 0) every time it starts.
- 28 days, 20 cancelled shifts: performance 45 → -11 (day 8) → -179 (day 24). Warnings 0, demotions 0, still rank 4 and employed.
- Cause: warnings, demotion and firing are only judged at the end of a shift that was worked (`job.rs`, around line 390).
- `fired` was also 0 in my 200 x 28-day household soak, so the firing path is close to dead.

**M5. Hands-off play already wins.**
Alderwick, home 1137 (two adults, both rank 6), 7 days, no orders at all:

| Seed | Money | Ranks | Good or neutral mood |
|---|---|---|---|
| 1 | 23 500 → 28 183 | 7, 7 | 80 % |
| 2 | 23 500 → 28 026 | 7, 7 | 80 % |
| 3 | 23 500 → 27 147 | 6, 6 | 76 % |

- Town-wide over 14 days with nobody playing, 11 of 14 workers gained a rank or two.
- With autonomy 0 and no orders at all, one of the two starved in each of 3 runs, and the household still gained about 3 800.
- So neglect is punished only by death. Money, work and mood hardly answer to what the player does.

## MEDIUM

**D1. A painting is paid for twice.** Hang a finished painting, `sell` the picture object, then `sell_work` the same work.
Quality 80, seed 1: 19 724 → 19 925 (+201) → 20 103 (+178). After the sale the work is still `hung` on an object that no longer exists.

**D2. `propose` repeats for ever while engaged.** Alderwick, seed 5, romance 70 and friendship 60 set by `debug`:
"Caspian and Yuki are engaged!" six times in 66 minutes. Each one gives friend +8, romance +12 and `love_glow` for both, and inflates the `engaged` counter used in the soaks.
The condition list lacks "not engaged".

**D3. Undo can push money below zero.** `first_house`: `sell` 28, spend everything (I set funds to 0 with `debug`), `undo` → funds -38.
Undo also moves money without a ledger line or a `money` event, so a client's counter goes wrong. So do `redo`, `split_household`, `move_person` and `merge_households`.

**D4. Undo is a full refund for ever.** Buy a yoga mat (40), use the house for 5 days, `undo`: 40 back; `sell` offers 34. Undo needs a time limit, or should end when time runs.

**D5. A refused `create_household` leaves half a household behind.**
`{"cmd":"create_household","name":"Half","people":[{"first":"A","stage":"adult"},{"first":"","stage":"adult"}]}` → refused, but home "Half" exists with 22 000.
A child with `"career":"kitchen"` does the same. Only a bad tie is cleaned up. docs/API.md promises "refused whole" for files.

**D6. People can talk to themselves.** `first_house`, seed 171: `{"cmd":"social","person":116,"social":"ask_day","target":114}` · `step 273` · `{"cmd":"social","person":114,"social":"complain","target":114}` · `step 278`.
Maren complains to Maren, answers herself, and gets a relationship with herself (friend -2). The check is skipped when both are already in the same talk.

**D7. Love is far too quick.** Friendly lines, plus one romantic line every two hours, took Caspian and Yuki from acquaintance (friend 20, romance 14) to engaged:

| Seed | Couple | Engaged |
|---|---|---|
| 5 | day 1, 11:00 | day 1, 15:00 |
| 6 | day 3, 16:00 | day 4, 12:00 |
| 7 | day 1, 16:00 | day 2, 12:00 |

Spamming flirts fails properly: 125 flirts at Ines gave romance -59. That part is good.

**D8. The diary reads like a log.** 2 914 entries from two towns over 14 days (28 people each at the start):
- 22 % are "X level N! I can feel it."; 12 % are "About X: ..."; 7 % are "Met X today."
- "About Emil: told Emil things nobody else knows." is third person without a subject, in a first-person diary. It arrives in the same minute as "Talked with Emil about things that matter."
- "Talked with somebody about things that matter" (45 times) and "Words were had with somebody" (11 times) are fallbacks showing through.
- Work lines come from tiny lists: Tobias wrote "They took notes and then ran a marathon" three times in five days.

**D9. Conversation replies wear out.** One week, eight people: 727 lines, 245 different. "Ha, yes. Exactly that." 34 times, "Tell me more." 28, "I was just thinking the same." 27.
Reply lists hold 3 to 6 lines per tone. They also miss the question: "How was your day?" gets "You always notice the good things."

**D10. Not much drama.** 6 towns x 56 days: 2 partings, 0.02 jealousy events a day, 0 fired, 0 in debt, every one of 116 deaths of old age.

## MINOR

- Titles that start with a place are not capitalised: "the north road, Rain Expected". Same for jokes: "a goose walks into a bakery".
- `create_household` accepts funds of -5000 or 2147483647, an empty name with no people, and a household of one child and a baby.
- Names have no length limit (20 000 letters work) and may hold control characters. `outfit` takes any word, `roof` any object.
- `settings` applies the other fields before it refuses a bad `lifespan` (from reading the code).
- Undo history is not saved, so a log with an undo after a load ends differently (from reading the code).
- The notice "is now Illustrator" is good, but `promoted` events carry no text; the paper and notices are mostly birthdays and skill level 1.
- About a dozen trait labels (Clumsy, Loner, Gloomy, Perfectionist, Hot-headed ...) and the word "moodlet" are also used by The Sims 4. I found no names, places or lines copied from it: a search for 20 known names and terms found only `moodlet`, `whim` and ordinary words. Keep "moodlet" out of anything the player reads.

## A. Fuzzing

A Rust program against `simcore`, with overflow checks and debug assertions on, sent random commands and checked the world after every one.

| World | Runs x steps | Accepted / refused | Game days |
|---|---|---|---|
| Alderwick (all commands) | 60 x 500 | 4 712 / 10 010 | 132 |
| First house (orders and cancels only) | 100 x 600 | 8 157 / 21 477 | 262 |

- Held in every run: no panic; same hash straight after save/load and 300 ticks later, also in the middle of actions; no two people in one slot; no lost or floating items; no minor with a romance, bond, partner, pregnancy or adult job; two runs of one log gave the same hash.
- The checks that failed are M1, D3 (also from negative starting funds) and D6, plus ledger gaps.
- Two more I did not explain: the audit's "waiting for a birthday since long ago" in 6 of 60 runs (random ages and birthday cheats were in play), and refusals longer than 400 characters in 35 of 60, too long to show a player.
- `debug` can set friendship above 100. It is a cheat, but the value is kept.
- Three runs had money change during a plain step without a `money` event. I did not get this down to a small case; the likely source is a household move or inheritance.
- Not covered: long minimising of the "starving > 12 h" runs (11 of 60). They include autonomy 0, `move_out` and `debug`, so I do not count them as a fault.
- Not covered: `import_lot` and `import_household` with damaged files, stairs and upper floors beyond random hits, and the wasm build.

## B. Is personality visible?

Yes, clearly. Seed 41, Alderwick as shipped, 7 days. I guessed three traits each from action counts, lines and diaries before looking.

| Person | Guess | Truth | Right |
|---|---|---|---|
| Maren | foodie, musical, cheerful | foodie, cheerful, musical | 3 |
| Ines | sociable, kind, family_minded | kind, forgetful, family_minded | 2 |
| Tobias | perfectionist, tidy, kind | kind, perfectionist, early_bird | 2 |
| Caspian | creative, dreamy, loner | creative, loner, dreamy | 3 |
| Percival | clumsy, curious, romantic | romantic, curious, clumsy | 3 |
| Nadia | easygoing, active | sharp_minded, easygoing, active | 2 |
| Otto | bored_by_books, active, curious | active, bored_by_books, curious | 3 |
| Tomasz | active, foodie, playful | active, loyal, foodie | 2 |

20 of 24. Two cautions: the residents' names and diaries were written to fit them, and many traits show through one signature habit ("doing nothing, expertly") rather than through different choices.

Writing: the best lines are original, dry and funny ("There was a clock. I got to know it."). Pronouns were right in all I read, and I saw no raw placeholders. The weakness is repetition, not quality.

## C. Is it a game?

- **Promotion:** comes by itself (M5).
- **Date:** easy, and over too soon (D7). Dates cost nothing.
- **Sofa:** `sofa_three` costs 780. Caspian earns about 165 a shift and starts with 2 100, so there is nothing to save for.
- **What works:** the hint on a social is honest (133 "sure" lines: 96 % landed; 23 "likely": 65 %), flirting too often backfires, and hunger does kill.
- **What is missing:** a reason to choose. Wishes finish by themselves: about 165 in a week across the town.

### Money, measured
Two towns x 28 days, per household and day: wages 265, pension 47, works sold 33, bonus 33, inheritance 26. Against that: bills 21, groceries 32.

I tried one tuning in a copy of the data: `bill_rate` 0.0065 → 0.03, all pay x 0.75, recipe costs x 2.5. 4 towns x 28 days, seeds 8800 to 8803:

| | Now | Tuned |
|---|---|---|
| median household | 13 367 | 7 015 |
| poorest 10 % | 3 149 | 1 170 |
| in debt | 0 | 0 |
| longest hunger | 0.7 h | 1.4 h |

It is safe, and still generous. Going further is possible.

### Suggested numbers (the money row is tested, the rest are proposals)
| What | Now | Try |
|---|---|---|
| `bill_rate`, pay, recipe cost | 0.0065, x1, x1 | 0.03, x0.75, x2.5 |
| missed shift | performance -14, never judged | judge at the end of every missed shift; warning at 0, demotion at the second, fired from rank 1 or after 5 absences in a row |
| promotion with nobody playing | 11 of 14 workers in 14 days | passive gain x 0.5; the daily task and the right mood make up the rest |
| romance per landed flirt | +5 | +3, and at most one step (dating, engaged) per day |
| `propose` | any time from romance 62 | not while engaged, and 3 days as a couple first |
| dates | free | 30 to 80 by place |
| reply lines per tone | 3 to 6 | 15 or more, some tied to the social answered |

## D. Long runs against docs/SOAK.md

`townsoak --world alderwick --towns 6 --days 56 --seed 7700` and `soak --households 200 --days 28 --seed 9100`.

| | Mine | SOAK.md |
|---|---|---|
| people at the end (from 28) | 27 to 32, never under 24, never over 36 | 26 to 35 |
| longest hunger | 2.1 h | 2.8 to 2.9 h |
| teleports, stuck | 0, 0 | 0, 0 |
| partings | 2 in 336 town-days | 1 in 24 towns |
| median money of a household | 22 735 | 12 000 (28 days), 23 000 (84 days) |
| traits told, towns | 73 % | 86 % (28 days), 72 % (84 days) |

The numbers in SOAK.md are honest and repeat well. Where they mislead:
- "Nobody starved" holds only for homes nobody touches. See M2 and M5.
- `fired: 0` is printed without comment. It is a missing rule (M4), not a sign of health.
- Monotony is not reported. Grown-ups at home spend 27 % of their free time talking and 24 % on cleaning, washing and the toilet. One person chatted 23 times in a day.
- "Money piles up because families only buy what they need" plays it down: income is about seven times bills and food.
- Two lines are garbled: "2% right on average over 43 traits" and "6% right". The lists below them imply figures in the eighties.
- The trait score counts signature habits, which exist only to be recognised.

## E. Adding content from docs/CONTENT.md

All five worked without touching the engine. The chair was accepted by `check` (not tried in a room), the new trait's owner whistled 10 times in 3 days, and the cast of two moved in. I did not confirm that the new job is worked.
The error messages are very good: they name the file, the entry and the field, and suggest a near match.

Where the docs fall short:
- Traits: `group` is required and not mentioned. Any word is accepted, so a typo passes.
- Traits: `excludes` must be written on both traits. Only the error says so.
- Careers: `desc` and `venue` are required, `venue` may be empty, and `task` takes `text`, `interactions`, `activities`, `minutes`. None of this is in the document.
- Careers: "10 ranks" is not enforced. Three pass `check`.
- Clips: no list of animation names. "hum" was answered with "did you mean chop?".
- Casts: there is no example, and Alderwick has one free home. A second import is refused until somebody moves out.
