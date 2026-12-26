# Report

Alderwick is an original life simulator in the browser: make people, build homes, and live out their days, work and love in a small town. Start it with `npm start` (README.md).
This report says what works, how that was tested, and what is missing or feels wrong. Status per system: PARITY.md (45 of 46 rows done, the last in part).

**Not tested: how fast it runs on a real graphics card.** The machine it was made on has none, so no frame rate is claimed anywhere. See "Performance".

## What works

- **Life.** Six needs, 43 traits, moodlets and moods with reasons, 14 skills, 17 careers, 32 recipes, wishes, 16 ambitions, talk with a tone, friendship, romance, jealousy, lasting feelings. People run their own day; a player's orders come first.
- **Build and create.** Creator with body, face, clothes, voice, walk and traits. Rooms, walls, two storeys, stairs, roofs, paint, 112 kinds of object with undo. People use a new thing as soon as it is placed.
- **Town.** Eight places that can be entered and are staffed, 28 residents and staff from out of town, visits, parties, dates, weddings, babies, school, ageing, death with a plea, graves, inheritance. Saves in several slots, with backups and files.
- **Extras (level 5).** Paintings, books, songs and programs to sell; gardening, fishing, finds; fires; ghosts; fears; clubs; traits of a plot; cast, household and house files; family tree; town paper.
- **Minds.** Cheap rules drive everybody; each person keeps a diary. Another mind can lead a person through a fixed list of choices and never touches the world itself. A scripted stand-in shows it. No language model is connected (docs/MINDS.md).
- **New content without code.** docs/CONTENT.md explains the data files; `simcli check` names every mistake.

## What was tested

| What | Result |
|---|---|
| Rust tests (`cargo test --release`) | 93 pass, 1 is skipped on purpose (a long measurement) |
| Same seed, same life | native and WebAssembly give the same fingerprints over 3 days; the five recorded scenes (morning, dinner party, breakup, promotion, crowded kitchen) replay exactly, in the browser too |
| 300 households, 3 game years, no player | 808 deaths, all of old age; nobody starved, nobody had to be freed by a jump; traits can be told from behaviour in 84 % of cases (50 % = chance) |
| 4 towns, 3 game years, no player | 24 to 31 people at the end (start 28); nobody stuck; longest time without food 2.7 h; one household in debt |
| Random orders and spoiled saves | 300 orders a seed without a fault; spoiled saves are refused or can be played |
| Browser (`tools/shots/smoke.mjs`) | 17 parts played with a real mouse and keyboard: all pass (one needed a second run, alone, after a time-out on the busy machine) |
| Reviews | two rounds and two last looks by reviewers who had not built what they judged (docs/reviews); all major findings are fixed |

One simulated year has 28 days, a life about 82. The long runs earned their keep: the last one found a gravestone that blocked a garden door, and a family starved behind it. That is fixed and has a test.
All measurements: docs/SOAK.md.

## Performance

| Budget at Ultra | Counted | |
|---|---|---|
| 3,000 draw calls | 1,211 in the busiest scene | counted |
| 12 million visible triangles | 3.4 million | counted |
| 8 GB of graphics memory | 0.63 GB, about 1.2 GB at 1440p | the second number is an estimate |
| 4 ms of simulation per frame | 0.016 ms per tick on average, 9.9 ms at worst, in a thread of its own | measured on this machine |
| 12 ms of GPU time | **unknown** | needs a real card |

A single tick can take longer than 4 ms (about 1 in 9,000). That is why the simulation runs in its own thread, where it does not hold up a picture.

To find out: open the game with `?bench=1`, or press the button in the settings. It flies three fixed routes at each quality and saves a JSON file.
If Ultra misses 12 ms, turn off first: pixel ratio 1.25 to 1, then bounced light, then soft lamps (PROGRESS.md, "Rendering").

## Missing or feels wrong

**Never seen or heard by a person**
- All pictures were judged from a software renderer. Noise in the soft shadows, WebGPU on a real screen and smoothness are unproved.
- All sound is made by the program and was measured, not listened to.

**Missing**
- No burglars, no pools to swim in, no railing round a stairwell. Fences are bought piece by piece.
- Undo is forgotten when a game is loaded.
- Cloth and hair move with the body; they are not simulated.

**Feels wrong**
- After the kiss the couple soon go back to whatever they like doing; a guest or two may come in everyday clothes, or wear the good ones until morning.
- While the last member of a household is dying, a note may say that everybody is asleep.
- On a small window an open telephone hides part of the messages.
- A town left alone has little drama: few couples part, almost nobody is fired. Old couples cool off.
- Births do not replace deaths; lodgers and newcomers fill the houses.
- Two people who like to talk may talk twenty times in one day.
- Some traits hardly show: family minded, easygoing in love, loyal, forgetful, kind.
- At a wedding the promise is made about an hour after the start, and a few guests always miss the moment.
- The wedding form tells you what is wrong only at the last click.
- At the highest speed steps get long. A few very dressed-up people are slightly over 20,000 triangles close up.
- Papers on fridges smear a little at Ultra; big lawns and roofs look plain.
- Once or twice in 340 town days somebody stands still for 20 game minutes and then goes on. The cause was not found.

## Where things come from

People's movements start from the two CC0 animation packs named in the brief; everything else (models, textures, words, sounds) was made here. Research used ea.com pages only (docs/RESEARCH.md).
