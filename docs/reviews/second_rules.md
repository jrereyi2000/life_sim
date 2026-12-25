# Second independent review: rules engine

Reviewed: commit `079a728` (frozen copy), shipped `simcli` and wasm, plus my own build with overflow checks. No code was changed.
I did not build this. My tools were a new fuzzer in Rust, scripts over the C interface (native and wasm) and a scripted mind in node.
World `alderwick` unless stated. Ids: home Tully-Okafor 1108 (Maren 1109, Dele 1110, Wren 1111), Caspian 1125 (home 1124), Yuki 1138.
`step N` = `aw_step(h, N)`; 14 400 ticks = one day.

## Verdict

**No major problem left that I could find in the rules.** All five earlier MAJOR findings are answered, four fully and one partly.
What remains is medium: a parent stuck in a bedtime loop, a windfall that decides the first household's month, and a data checker that promises more than it does.

## Earlier findings, checked again

| Item | Now | Evidence |
|---|---|---|
| M1 `go` off the map ruins the save | **fixed** | `3.5e38` and `1e30`: "out of all proportion"; `x:900`: "far outside the town". `create_household` with age `3.5e38` refused. The save still loads |
| M2 `move_out` starves the family | **fixed** | Refused without a target. With `homeless`: a warning, 10 days at the guest house for 36 a night, nobody hungry, `move_in` brings them back |
| M3 household dissolves unasked | **fixed** | 12 homes x 20 days with nobody playing: no move, wedding, new love or grown-up's job in the active home without a `decision` |
| M4 no consequence for missing work | **fixed** | Seed 9, `go_to_work` cancelled daily: 2 days off, warning, a fifth less pay, demotion, then sacked on day 7. Each step has a clear notice |
| M5 hands-off play wins | **partly** | See below |
| D1 painting paid twice | **fixed** | `sell` the object 338, then `sell_work`: "is sold already". Undo and redo do not double it either |
| D2 endless `propose` | **fixed** | Needs a couple, 3 days, not engaged. Checked in `socials.json` and in 4 courtships |
| D3 undo below zero, no ledger | **fixed** | "That would cost 347, and there is only 0". The fuzzer found no order or step whose money change differed from its `money` events (imports not compared) |
| D4 undo for ever | **fixed** | Ends after one game hour |
| D5 half a household left | **fixed** | Nothing left but one used id number |
| D6 talking to oneself | **fixed** | Refused, also inside a running talk |
| D7 love too quick | **fixed** | 4 courtships that take every safe chance: couple on day 4 to 5, engaged day 8 to 9, married day 9 to 12 |
| D8 diary like a log | **fixed** | No level numbers, no "with somebody", no missing subject in 142 entries of 10 people; 3 % identical entries |
| D9 replies wear out | **mostly** | One week, whole town: 4 073 lines, 1 128 different. The most frequent reply came 29 times among 2 016 |
| D10 little drama | **better** | About 0.8 quarrels a day; a flirt meets jealousy, a betrayed ex and a cold marriage |
| Minor list | **fixed**, one left | Funds, empty names, length, control characters, outfit, roof, children alone and half-applied settings are all refused. Undo is still not in the save (1 step before, 0 after loading) |

**M5 in numbers.** Workers who gained a rank in 14 days with nobody playing: 5 of 15 on average (three towns), was 11 of 14.

| 28 days | Caring player | Nobody plays | Neglect (needs only, work called off) |
|---|---|---|---|
| Tully-Okafor, seed 51 | Maren rank 6, funds 13 205 | Maren rank 4, funds 15 074 | both sacked, 8 959 left, 1 399 in debt |
| Caspian, seed 52 | rank 7, funds 14 463, 88 % good moods | rank 7, funds 10 505 | sacked, 808 left, power and water off |

Care now pays in rank and neglect hurts, so the game has stakes. For a single person with one skill, doing nothing still gets the same rank.
In the family it even earned more money. The reason is the first new finding.

## New findings

### MAJOR
None.

### MEDIUM

**N1. A parent puts a wide-awake toddler to bed again and again.**
- `simcli watch --family --seed 41155 --days 17`: on day 16 Dmitri starts "putting somebody small to bed" every 5 to 6 minutes from 20:32 to 01:58. The soak counts 63 times in one day.
- In the town: seed 3, the days numbered 11 to 13, 17 to 20 times a day (1119, 1118). In 6 towns x 21 days, 7 of 158 parent-days had 10 or more, the worst 50.
- Seen in seed 3: Tariq napped in the afternoon, has rest 97, is laid down, gets up at once, and is laid down again.
- Likely cure: do not offer it for a child with high rest, and give it a cooldown per child.

**N2. The first household inherits about 7 000 in its third week, every time.**
- Seeds 201 to 206, home 1108: 7 080, 7 355, 7 391, 7 530, 6 110, 7 219, on day 15 to 21. They start with 4 200, and 28 days of wages are about 6 000.
- It is the largest income of the month and hides good or bad housekeeping. It is why a sacked family can live on for weeks.
- A smaller estate, a funeral bill, or heirs outside the town would do.

**N3. `simcli check` misses many mistakes, though CONTENT.md says it "names every mistake".** With my own files, these pass as "fine":
- All of a cast file: unknown trait, unknown stage, tie to person 7 of 2, unknown key.
- Object: tag `chiar`, price -5, size 0, unknown model.
- Career: weekday 9, end hour 30, skill level 12, unknown venue. Recipe: level 50, kind `pudding`.
- Trait factor -3. Interaction without any step.

What it does catch, it explains very well (file, entry, field, near match). Clip names are answered with a poor guess ("hum": did you mean "chop"?).

**N4. Everybody writes with the same voice.** (Taste, but it is what a reader notices next.)
I read five diaries over two weeks. Sentence by sentence they are funny and human, and I found one slip ("Minnow, 0.0 kilos"). But gloomy, bold and shy people share one dry narrator and the same closing lines:
- "The dishes can wait. They have never once left." 6 times in 10 diaries, "Now the hot water bottle, and then silence." 6, "Nobody has noticed. I have." 8, "Good handshake, odd shoes." 5.
- `key@trait` lists exist. The closing lines and the lines for a skill or a new face would gain most from them.

### MINOR
- **A save is not always continued bit for bit.** Once in about 2 400 save/load pairs, after an `import_lot`: seed 120 of my fuzzer, Yuki's action starts 5 ticks later in the live game than in the loaded one. I did not find the cause. It matters for replays, not for players.
- **Somebody can stand on level 1 of a one-storey lot** after `import_lot` (6 fuzz runs). In three direct trials with sleepers upstairs everybody was put down safely, so it is a rarer path.
- Damaged saves: 20 of about 430 that were accepted panicked within 900 ticks in my checked build. Most are number overflows; three sites also stop the shipped build (`items.rs:264`, `party.rs:275`, `town.rs:15`). Only a file spoiled by hand or by the disk gets there. The other 2 900 were refused with a reason, in one case of 9 000 letters.
- When everybody in the played household has died, `settings.active` still names the empty home and I saw no `active` event or special notice (seed 63, home 1121, day 18). I did not look at what the client shows.
- A birth can make a household of nine or ten; the limit is eight.
- Children old enough for work ask about jobs every two to three days, also after "not now" (Wren, seed 51: 5 times in 11 days).
- `ask_move_in` was "sure" less than a day after becoming a couple.
- `break_up` stands among the romantic lines with the hint "sure". An outside mind picking "a safe romantic line" ended two engagements for me.
- Minds: see below. C interface: a handle used after `aw_drop` traps instead of answering -2.

## Fuzzing

| Part | Runs | Orders accepted / refused |
|---|---|---|
| building: upper floor, stairs, furniture and people upstairs, undo | 52 | 5 500 / 8 900 |
| babies and toddlers: held, carried, moved, adopted, born, carrier dies | 77 | 7 100 / 11 200 |
| decisions, clubs, parties, deaths of hosts, mergers | 77 | 6 600 / 12 200 |
| damaged lot, household, cast and save files | 97 | 4 000 / 19 600 |

About 850 game days, with checks after every order and between steps. **No panic from any order or any imported file.**
Building found nothing at all. Babies were never left floating and never held by somebody dead or elsewhere. Clubs and parties kept their limits. A dead club member stays on the list until the next day.

**Wasm:** same hashes as native after 4 days and after 20 000 more ticks, from a native save in wasm and a wasm save in native. 20 kinds of bad JSON to commands and queries all got an answer; bad bundles, bad saves and handle 0 too. 4 days take 1.1 s; memory stays at 12.5 MB in a run and did not run away with 30 new and dropped games (39 MB).

## Can one tell people apart?
Ten random strangers, traits hidden, 14 days, guessed from what they did, their tone and a few diary lines: **18 of 30 traits right**, where guessing blindly gives about 2.
Easy: easygoing, clumsy, bookish, vain, anxious, shy, hot-headed, curious, foodie. Invisible to me: bored by books, loner, forgetful, loyal. One person gave me nothing.
It is lower than the first review's 20 of 24 because these were not the written residents.

## Playing for 28 days
- **Caring:** satisfying. Tasks and ranks answer to orders, notices say why, selling pictures helps. Money stops mattering after two weeks.
- **Neglect:** a clear and fair slide: warnings, sack, power, water, then the council takes furniture.
- **Autonomy 0 and no orders** (Caspian, seed 52): he collapses nightly, lives on lunches at work, gets two hunger warnings and dies on day 6, a workless Saturday. Fair, and announced.
- **Only romance** (seed 61, every romantic line at every neighbour): 132 landed, 85 failed. Ines became a couple, felt betrayed on day 9 and is now a "bitter ex" at -75. Yuki married him on day 15; by day 28 her romance is 3. Neighbours' partners grew jealous. This is the best part of the game.

## Long runs with new seeds

| | Mine | SOAK.md |
|---|---|---|
| 200 households x 28 days (seed 41000) | 56 deaths, all old age; median funds 10 261; 6 in debt; 1 fired | same picture |
| 6 towns x 56 days (seed 42000) | 27 to 29 people at the end, least 25, most 36; no stuck, no teleport | in line |
| 1 town x 112 days (seed 43000) | 28 people, least 22, most 35; 13 couples; tick 0.021 ms, save 2.8 MB | in line |
| longest hunger | **6.3 h** (seed 42002, day 52: Uma goes to bed hungry, then cries at home with food 0 and 3 848 in hand) | 2.9 and 3.1 h |
| traits told | 82 % households, 73 % towns | 81 % and 68 % for towns |

SOAK.md is honest. Couples in old towns are lukewarm: median romance 40 after 56 days, 26 after 112.

## Adding content
Chair, job, trait, interaction, recipe and cast all passed `check` from the document alone, and much faster than the first review describes. In the town the cast moved in, Ada took the bus to the new bakery and was paid 71, whistled 22 times in a week, and the chair could be placed. I did not see the new recipe cooked. For the traps see N3.

## The mind interface
My scripted mind played Caspian for 10 days: 164 choices, none refused, job performance 45 to 89, nobody starved. `observe` is about 6 KB and enough to live by.
Attempts to cheat failed: unknown options, stale objects, other people, a romantic line to a child, extra fields. Fifty repeated kind lines did not move friendship. Eight orders is the limit.
- "Only listed ids work" is not true: 50 ids that `observe` had not listed were accepted at home (`go_for_walk@`, `lamp@o377`, `visit@`). None was more than a player may order.
- A plan takes unknown words ("fly") and 5 000 entries without complaint; it keeps 12, and limits weight and hours silently.
- A mind's own line goes out unchanged, including `<b>` and signs that turn the writing direction. Whoever shows it must escape it.

## Is there any major problem left?
Levels as in PARITY.md. Rules only; the picture is for the other reviewers.
1. **One home, one day:** no. Needs, work, love, talk and money hold together, and choices count. N2 is the thing to change first.
2. **Saves:** no. Native and wasm agree and bad saves are refused.
3. **Building:** no. Two storeys, stairs and undo survived everything I did to them.
4. **The town:** no major one. N1 will be noticed by anybody who plays a family with a toddler for a month; fix it before calling this level finished.
