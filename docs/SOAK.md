# Soak runs

What happens when nobody plays, and what playing changes. All numbers come from the commands named here, on the rules of the last commit that
touched this file; run them again after changing rules. Machine: 4 cores, 2 threads, release build. One year is 28 days, a life about 82 days.

## The town

`simcli townsoak --world alderwick --threads 2 --verbose` with `--towns 6 --days 28 --seed 100` (after the second review) and `--towns 3 --days 84 --seed 300`
(**older rules**: before the second review's fixes, not run again).

| | 6 x 28 days | 3 x 84 days (older rules) |
|---|---|---|
| people at the end (start 28) | 29 to 34, never under 28, never over 37 | 26 to 31, never under 22, never over 34 |
| deaths | 26, all of old age | 88, all of old age |
| births, adoptions | 41, 1 | 37, 6; the gap is filled by 40 lodgers and 4 newcomers |
| couples: formed, weddings, partings | 8, 5, 1 | 24, 6, 1 |
| romance of couples, 10 % / median / 90 % | 40 / 55 / 77 | 21 / 32 / 55 |
| longest time without food | 2.5 h | 3.1 h |
| teleports, stuck | 0, 0 | 0, 0 |
| money of a household, 10 % / median / 90 % | 440 / 5 200 / 30 900 | 670 / 4 200 / 31 900 |
| households in debt at the end | 0 | 0 |
| traits told from behaviour (50 % = chance) | 74 % (fewer people than in 12 towns, where it was 81 %) | 68 % (73 people, few per trait) |
| tick, average and worst | 0.016 ms, 9.3 ms | 0.017 ms, 13.0 ms |

Per town and day (28 days): 18.2 meals (0.9 burnt), 15 visits, 1.5 parties and dates, 0.56 club evenings, 0.58 quarrels, 0.38 promotions,
0.36 retirements, 0.07 people who quit, 5.3 small mishaps, 0.05 fires, 0.27 fox visits, 0.35 fears learned and 0.21 beaten, 0.41 works published,
0.12 pleas won and 0.05 lost, 0.04 inheritances. The town simulation checks itself every game hour (things held by nobody, two people in one seat, people nowhere).

**In vain, again and again**: the report counts who does the same thing to the same target 8 times or more in a day. In 168 town days there were 5 cases (three long talks,
a song, a school day); before the second review's fixes 67, with one toddler put to bed 64 times in a day.

**Hunger**: the reviewer's longest case was 6.3 h. Causes found: a bed in the garden gate that locked people in, cooking without money for food, guests eating
what a starving cook had made. In twelve towns (seeds 100 to 105 and 42000 to 42005) nobody was over 2.5 h.

## Single homes

`simcli soak --threads 2` with `--households 100 --days 28` (after the second review) and `--households 30 --days 365` (**older rules**); families alone in an empty world, so nobody can move in.

| | 100 homes x 28 days | 30 homes x 365 days (older rules) |
|---|---|---|
| people | 271 | 84 deaths, nobody was left |
| deaths | 32, all of old age | 84, all of old age |
| births | 19 | 3 |
| promotions, fired | 163, 0 | 130, 6 |
| money at the end, 25 % / median / 75 % | 5 500 / 8 900 / 13 500, none in debt | the houses are empty, bills go on |
| time in a good or neutral mood, median | 85 % | 77 % |
| teleports | 0 | 0 |

## Playing beats watching

The same three people for 28 days, left alone or played with a few orders a day (`DAYS=28 cargo test --release -p simcli playing_beats -- --nocapture`):

| | alone | played |
|---|---|---|
| promotions | 3 | 13 |
| money at the end, three seeds together | 18 700 | 29 800 |

Before the change the promotions were 8 against 11 (an earlier run, whose length was not written down). What people do for their career by themselves counts a quarter of what they do when told to. In each of the three seeds the played household ends richer. An inheritance is now at most 1 200 per heir,
in four weekly parts, for those who kept in touch: the first household has 7 200 to 8 800 after 28 days alone (six seeds), where it was 12 500 to 15 700.

Love: a player who works at it every day brings two strangers to an engagement in 15 to 28 days, median 21 (11 of 12 seeds; the twelfth pair became
a couple on day 38 and was not engaged by day 40). Before: 11 to 39 days.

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

## Known weaknesses

- Births do not replace deaths over years; lodgers do.
- Unplayed people are hardly ever fired and nobody is in debt at the end. A town without a player has few disasters.
- Couples cool off over years (median 53 after one, 32 after three) but in the long runs only one of them parted.
- Engaged neighbours marry in about four towns of six within a month; the rest wait for a free afternoon.
- Rarely (once or twice in 340 town days) somebody stands still for 20 game minutes on the way to something and then goes on by themselves. Cause not found.
- Undo is not kept in a save: after loading there is nothing to take back.
- Clubs are small: most evenings are two or three people, and the lowest result is the most common one. The Slow Readers nearly always end there.
- Dinner parties (24 evenings, `ALL=1 cargo test --release -p simcli dinner`): at 20 three or more ate together; 16 were great, 6 fair, 2 poor.
- One replay in ten with another seed (`dinner_party`) leaves somebody without a plate. The recorded one uses a seed where all eat.
- Phone calls between neighbours are rare (0.04 a day).
- Traits that hardly show in behaviour: shy, kind, prickly, dreamy, night_owl (70 to 73 %), and in small groups tidy, loyal, gloomy, clumsy.
