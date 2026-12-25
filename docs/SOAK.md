# Soak runs

What happens when nobody plays, and what playing changes. All numbers come from the commands named here, on the rules of the last commit that
touched this file; run them again after changing rules. Machine: 4 cores, 2 threads, release build. One year is 28 days, a life about 82 days.

## The town

`simcli townsoak --world alderwick --threads 2 --verbose` with `--towns 12 --days 28 --seed 100` and `--towns 3 --days 84 --seed 300`.

| | 12 x 28 days | 3 x 84 days |
|---|---|---|
| people at the end (start 28) | 30 to 36, never under 28, never over 37 | 26 to 31, never under 22, never over 34 |
| deaths | 67, all of old age | 88, all of old age |
| births, adoptions | 74, 1 | 37, 6; the gap is filled by 40 lodgers and 4 newcomers |
| couples: formed, weddings, partings | 17, 11, 8 | 24, 6, 1 |
| romance of couples, 10 % / median / 90 % | 41 / 53 / 78 | 21 / 32 / 55 |
| longest time without food | 2.9 h | 3.1 h |
| teleports, stuck | 0, 0 | 0, 0 |
| money of a household, 10 % / median / 90 % | 540 / 5 400 / 30 400 | 670 / 4 200 / 31 900 |
| households in debt at the end | 0 | 0 |
| traits told from behaviour (50 % = chance) | 81 % | 68 % (73 people, few per trait) |
| tick, average and worst | 0.018 ms, 10.8 ms | 0.017 ms, 13.0 ms |

Per town and day (28 days): 18.5 meals (1.0 burnt), 15 visits, 1.5 parties and dates, 0.6 club evenings, 0.78 quarrels, 0.35 promotions,
0.38 retirements, 0.07 people who quit, 5.3 small mishaps, 0.13 fires, 0.26 fox visits, 0.5 fears learned and 0.3 beaten, 0.35 works published,
0.12 pleas won and 0.08 lost. The town simulation checks itself every game hour (things held by nobody, two people in one seat, people nowhere).

## Single homes

`simcli soak --threads 2` with `--households 300 --days 28` and `--households 30 --days 365` (families alone in an empty world, so nobody can move in).

| | 300 homes x 28 days | 30 homes x 365 days |
|---|---|---|
| people | 825 | 84 deaths, nobody was left |
| deaths | 95, all of old age | 84, all of old age |
| births | 44 | 3 |
| promotions, fired | 546, 1 | 130, 6 |
| money at the end, 25 % / median / 75 % | 4 800 / 9 100 / 13 100, 6 in debt | the houses are empty, bills go on |
| time in a good or neutral mood, median | 85 % | 77 % |
| teleports | 0 | 0 |

## Playing beats watching

The same three people for 28 days, left alone or played with a few orders a day (`DAYS=28 cargo test --release -p simcli playing_beats -- --nocapture`):

| | alone | played |
|---|---|---|
| promotions | 4 | 14 |
| money earned | 28 000 | 35 900 |

Before the change the promotions were 8 against 11 (an earlier run, whose length was not written down). What people do for their career by themselves counts a quarter of what they do when told to. The weak spot: Priya hardly differs (3 against 4).

Love: a player who works at it every day brings two strangers to an engagement in 15 to 28 days, median 21 (11 of 12 seeds; the twelfth pair became
a couple on day 38 and was not engaged by day 40). Before: 11 to 39 days.

## Writing

One week of talk in town: 3 832 lines, 1 100 different ones (the review counted 245 of 727), 4 lines heard twice within a pair's last 12.
Two weeks of diaries: 476 entries, 465 different. The talk was counted before the clubs came, the diaries after.

## Random orders

`simcli fuzz --world W --seeds N --first K`: 300 random orders per seed (queue, build, buy, travel, parties, clubs, death, save and load, nonsense),
with the audit after every order and every step of time. Before the fixes 13 to 18 of 40 seeds ended in a fault. Now 0 of 170 seeds on the two worlds (378 game days);
earlier rounds of 50 to 110 seeds were clean too. Of the orders 22 % are accepted, the others must be refused with a sentence.
`random_orders_break_nothing` runs a short round with the tests.

## Known weaknesses

- Births do not replace deaths over years; lodgers do.
- Unplayed people are hardly ever fired and nobody is in debt at the end. A town without a player has few disasters.
- Couples cool off over years (median 53 after one, 32 after three) but in the long runs only one of them parted.
- Clubs are small: most evenings are two or three people, and the lowest result is the most common one. The Slow Readers nearly always end there.
- Dinner parties (24 evenings, `ALL=1 cargo test --release -p simcli dinner`): at 20 three or more ate together; 16 were great, 6 fair, 2 poor.
- One replay in ten with another seed (`dinner_party`) leaves somebody without a plate. The recorded one uses a seed where all eat.
- Phone calls between neighbours are rare (0.04 a day).
- Traits that hardly show in behaviour: shy, kind, prickly, dreamy, night_owl (70 to 73 %), and in small groups tidy, loyal, gloomy, clumsy.
