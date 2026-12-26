# Soak runs

What happens when nobody plays, and what playing changes. All numbers come from the commands named here, on the rules of the last commit that
touched this file; run them again after changing rules. Machine: 4 cores, 2 threads, release build. One year is 28 days, a life about 82 days.

## The town

`simcli townsoak --world alderwick --threads 2 --verbose` with `--towns 6 --days 28 --seed 100` (after the second review) and `--towns 4 --days 84 --seed 700`
(final rules).

| | 6 x 28 days | 4 x 84 days (final rules) |
|---|---|---|
| people at the end (start 28) | 29 to 34, never under 28, never over 37 | 24 to 31, never under 24, never over 36 |
| deaths | 26, all of old age | 118, all of old age |
| births, adoptions | 41, 1 | 42, 2; the gap is filled by 47 lodgers and 10 newcomers |
| couples: formed, weddings, partings | 8, 5, 1 | 25, 5, 2 |
| romance of couples, 10 % / median / 90 % | 40 / 55 / 77 | 22 / 33 / 59 |
| longest time without food | 2.5 h | 2.7 h |
| teleports, stuck | 0, 0 | 0, 0 |
| money of a household, 10 % / median / 90 % | 440 / 5 200 / 30 900 | 280 / 4 600 / 36 900 |
| households in debt at the end | 0 | 1 |
| traits told from behaviour (50 % = chance) | 74 % (fewer people than in 12 towns, where it was 81 %) | 66 % (few people per trait) |
| tick, average and worst | 0.016 ms, 9.3 ms | 0.016 ms, 9.9 ms |

Per town and day (28 days): 18.2 meals (0.9 burnt), 15 visits, 1.5 parties and dates, 0.56 club evenings, 0.58 quarrels, 0.38 promotions,
0.36 retirements, 0.07 people who quit, 5.3 small mishaps, 0.05 fires, 0.27 fox visits, 0.35 fears learned and 0.21 beaten, 0.41 works published,
0.12 pleas won and 0.05 lost, 0.04 inheritances. The town simulation checks itself every game hour (things held by nobody, two people in one seat, people nowhere).

**In vain, again and again**: the report counts who does the same thing to the same target 8 times or more in a day. In 168 town days there were 5 cases (three long talks,
a song, a school day); before the second review's fixes 67, with one toddler put to bed 64 times in a day.

**Hunger**: the reviewer's longest case was 6.3 h. Causes found: a bed in the garden gate that locked people in, cooking without money for food, guests eating
what a starving cook had made. In twelve towns (seeds 100 to 105 and 42000 to 42005) nobody was over 2.5 h.

## Single homes

`simcli soak --threads 2` with `--households 100 --days 28` (after the second review) and `--households 300 --days 84 --seed 9000` (final rules, 55 s); families alone in an empty world, so nobody can move in.

| | 100 homes x 28 days | 300 homes x 84 days (final rules) |
|---|---|---|
| people | 271 | 871, of whom 63 are left |
| deaths | 32, all of old age | 808, all of old age |
| births | 19 | 59 |
| promotions, fired | 163, 0 | 1 539, 19 |
| money at the end, 25 % / median / 75 % | 5 500 / 8 900 / 13 500, none in debt | 0 / 54 / 1 300; 140 in debt, most of them empty houses where bills go on |
| time in a good or neutral mood, median | 85 % | 81 % |
| teleports | 0 | 0 |

The first long run on the final rules found two deaths by hunger in 867 people (seed 9124): a gravestone had been set right behind the garden door, and the two who were
left could not get to their kitchen. Graves now keep 2 m from doors and gates and are set only where they shut nobody in or out (`graves_shut_nobody_in`); the table shows the run after the fix.
The traits people have can be told from what they do in 84 % of cases (43 traits, 50 % = chance). Weakest: family_minded 60 %, easygoing_heart 61 %, loyal 62 %, forgetful 63 %, kind 65 %.

## Playing beats watching

The same three people for 28 days, left alone or played with a few orders a day (`DAYS=28 cargo test --release -p simcli playing_beats -- --nocapture`):

| | alone | played |
|---|---|---|
| promotions | 3 | 13 |
| money at the end, three seeds together | 18 700 | 29 800 |

Before the change the promotions were 8 against 11 (an earlier run, whose length was not written down). What people do for their career by themselves counts a quarter of what they do when told to. In each of the three seeds the played household ends richer. An inheritance is now at most 1 200 per heir,
in four weekly parts, for those who kept in touch: the first household has 7 200 to 8 800 after 28 days alone (six seeds), where it was 12 500 to 15 700.

Love: a player who works at it every day brings two strangers to an engagement on day 10 to 32, median 18 (all of 12 seeds,
`ALL=1 cargo test --release -p simcli love_takes -- --nocapture`).

## Writing

One week of talk in town: 3 832 lines, 1 100 different ones (the review counted 245 of 727), 4 lines heard twice within a pair's last 12.
Two weeks of diaries: 476 entries, 465 different. The talk was counted before the clubs came, the diaries after.
Since the second review eight voices write them (terse, gushing, dry, anxious, grumpy, dreamy, practical, child): in twelve days of one town, 387 entries, the most common
sentence stands 7 times (`diaries_have_voices`; `AW_DIARY=1` with `--nocapture` prints samples).

## Random orders

`simcli fuzz --world W --seeds N --first K`: 300 random orders per seed (queue, build, buy, travel, parties, clubs, death, save and load, nonsense),
with the audit after every order and every step of time, and a comparison of everything derived with a fresh calculation. `--files 0.25` sends many house and household files.
Last rounds: 80 seeds of 300 orders on both worlds and 120 seeds of 200 orders with more files, 0 faults (353 game days). Of the orders 19 to 25 % are accepted, the others must be refused with a sentence and leave no trace.
`random_orders_break_nothing` runs a short round with the tests.

`simcli fuzz --spoiled 700 --seeds 6` spoils saves in one to three places, loads them and plays 90 minutes. In a build with overflow checks (`--profile careful`):
8 400 spoiled saves in the last large round, 1 161 could be played on, the others were refused in a few words, none stopped the game.

## Weddings

`SHOW=1 cargo test --release -p simcli a_wedding_looks -- --nocapture`: eight weddings on a working day, half of them on the Green. The promise is made 47 to 69 minutes after the start,
by the stage and in formal clothes; 6 to 9 of the invited come, 3 to 8 watch the moment itself, on the Green 2 to 6 of them from the benches.

## Known weaknesses

- Births do not replace deaths over years; lodgers do.
- Unplayed people are hardly ever fired and few households are in debt at the end. A town without a player has few disasters.
- Couples cool off over years (median 53 after one, 32 after three) but they seldom part (2 couples in 336 town days).
- Engaged neighbours marry in about four towns of six within a month; the rest wait for a free afternoon.
- Rarely (once or twice in 340 town days) somebody stands still for 20 game minutes on the way to something and then goes on by themselves. Cause not found.
- Undo is not kept in a save: after loading there is nothing to take back.
- Clubs are small: most evenings are two or three people, and the lowest result is the most common one. The Slow Readers nearly always end there.
- Dinner parties (24 evenings, `ALL=1 cargo test --release -p simcli dinner`): at 20 three or more ate together; 16 were great, 6 fair, 2 poor.
- One replay in ten with another seed (`dinner_party`) leaves somebody without a plate. The recorded one uses a seed where all eat.
- Phone calls between neighbours are rare (0.04 a day).
- Traits that hardly show in behaviour: family_minded, easygoing_heart, loyal, forgetful, kind (60 to 65 %), and to a lesser degree romantic, night_owl, prickly, tidy, homebody (66 to 74 %).
