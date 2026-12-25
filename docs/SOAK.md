# Soak runs

What happens when nobody plays. All numbers come from the commands named below; run them again after changing rules.
Machine: 4 cores, 3 threads, release build. One year is 28 days; a life is about 82 days.


## After Level 5 (newest numbers)

Ambitions, works, gardens, ghosts, feelings, upgrades, fears and lot traits are in these runs; the sections below are from before them.
`simcli townsoak --world alderwick`, 24 towns of 28 days (seeds 100 to 123) and 6 towns of 84 days = three game years (seeds 100 to 105).
Seeds 100 to 111 were also used to find and fix the faults listed here; 112 to 123 ran once, after the fixes, and look the same.

| | 24 x 28 days | 6 x 84 days |
|---|---|---|
| people at the end (start 28) | 30 to 35, never under 28, never over 37 | 26 to 32, never under 22, never over 36 |
| deaths | 116, all of old age | 174, all of old age |
| births | 170 | 86, and 61 lodgers and 12 newcomers fill the gap |
| partings | 1 | 0 |
| longest time without food | 2.9 h | 2.8 h |
| teleports, stuck | 0, 0 | 0, 0 |
| money of a household, median (90 %) | 12 000 (40 000) | 23 000 (69 000), nobody in debt |
| traits told from behaviour (50 % = chance) | 86 % | 72 % (fewer people per trait) |
| tick, average and worst | 0.016 ms, 14.7 ms | 0.018 ms, 19.3 ms |

Per town and day (28 days): 19.7 meals (1.0 burnt), 14.7 visits, 0.7 doorbells nobody opened, 0.9 ambition steps, 0.34 new fears and 0.20 beaten,
1.2 upgrades, 0.03 shocks, 0.7 ghosts (2.4 in the long runs, there are more dead), 0.1 paintings hung, 0.35 works published, 0.36 sold.

Found by these runs and fixed (the first three with a test of their own, the last only through the dinner replay):

- Leftovers were nobody's while being eaten. Others sat down to the same plate, or put it into the fridge empty, and "ate" it from there.
  About once a day somebody in town got nothing from a meal; one teenager ate 14 empty plates in a night (11.9 h without food).
- Whoever changed home while at work, and lived alone afterwards, stayed "at work" for the rest of their life.
- A baby whose carrier was gone lay in the street for 32 hours.
- The cook of a dinner party left the pan three times for an uninvited caller, and nobody got dinner. Still true: in 6 of 40 runs of the
  dinner replay with other seeds somebody goes without a plate (in 3 of the 40 it is one of the guests). The replay uses a seed where all eat.

One earlier "stuck" was a false alarm: a teacher who began the same lesson again on the same spot.

## Twelve towns, one year each

`simcli townsoak --world alderwick --towns 12 --days 28 --verbose` (seeds 100-111). The first two towns have their residents as shipped,
in the others every character was dealt new traits, so that reading traits does not mean recognising Percival.

| Seed | People at start -> end (least-most) | Deaths | Births + adopted | Couples formed (now) | Weddings | Partings | Newcomers + lodgers | Teleports / stuck | Longest time at zero food |
|---|---|---|---|---|---|---|---|---|---|
| 100 | 28 -> 30 (28-35) | old age: 7 | 5 + 0 | 3 (10) | 0 | 0 | 1 + 0 | 0 / 0 | 0.8 h |
| 101 | 28 -> 34 (28-35) | old age: 6 | 8 + 1 | 2 (9) | 0 | 0 | 1 + 0 | 0 / 0 | 0.6 h |
| 102 | 28 -> 34 (28-36) | old age: 4 | 7 + 0 | 2 (8) | 0 | 1 | 1 + 0 | 0 / 0 | 1.4 h |
| 103 | 28 -> 34 (28-35) | old age: 5 | 7 + 0 | 2 (9) | 1 | 0 | 1 + 0 | 0 / 0 | 2.9 h |
| 104 | 28 -> 31 (28-35) | old age: 6 | 7 + 0 | 3 (9) | 1 | 0 | 1 + 0 | 0 / 0 | 2.6 h |
| 105 | 28 -> 31 (28-35) | old age: 7 | 5 + 0 | 2 (9) | 1 | 0 | 1 + 0 | 0 / 0 | 1.1 h |
| 106 | 28 -> 33 (28-35) | old age: 5 | 6 + 0 | 1 (8) | 1 | 0 | 1 + 0 | 0 / 0 | 1.0 h |
| 107 | 28 -> 34 (28-35) | old age: 5 | 8 + 1 | 3 (9) | 1 | 0 | 1 + 0 | 0 / 0 | 0.6 h |
| 108 | 28 -> 34 (28-35) | old age: 5 | 9 + 0 | 1 (8) | 1 | 0 | 1 + 0 | 0 / 0 | 2.5 h |
| 109 | 28 -> 33 (28-35) | old age: 5 | 9 + 0 | 3 (9) | 1 | 0 | 1 + 0 | 0 / 0 | 1.9 h |
| 110 | 28 -> 33 (28-34) | old age: 4 | 8 + 2 | 1 (7) | 1 | 0 | 1 + 0 | 0 / 0 | 1.9 h |
| 111 | 28 -> 33 (28-35) | old age: 5 | 8 + 0 | 1 (8) | 1 | 0 | 1 + 0 | 0 / 0 | 0.0 h |

Deaths by cause: old age 64. Nobody starved. The audit (things held by nobody, two people in one seat, birthdays forgotten, impossible numbers) ran every game hour and found nothing.

## Three towns, three years each

`simcli townsoak --world alderwick --towns 3 --days 84 --seed 300`

| Seed | People at start -> end (least-most) | Deaths | Births + adopted | Couples formed (now) | Weddings | Partings | Newcomers + lodgers | Teleports / stuck | Longest time at zero food |
|---|---|---|---|---|---|---|---|---|---|
| 300 | 28 -> 28 (24-35) | old age: 27 | 13 + 1 | 12 (19) | 2 | 0 | 1 + 11 | 0 / 0 | 2.2 h |
| 301 | 28 -> 23 (23-35) | old age: 33 | 8 + 0 | 8 (13) | 1 | 1 | 3 + 14 | 0 / 0 | 10.4 h |
| 302 | 28 -> 27 (23-33) | old age: 26 | 10 + 0 | 10 (15) | 2 | 1 | 2 + 14 | 0 / 0 | 2.1 h |

Deaths by cause: old age 86. In town 301 somebody went ten hours with an empty stomach.

## Per town and day

| | One year | Three years |
|---|---|---|
| Visits | 15.41 | 15.64 |
| Doorbells | 10.98 | 10.48 |
| of these nobody opened | 0.84 | 0.78 |
| Meals cooked | 19.27 | 20.43 |
| Meals burnt | 1.10 | 0.78 |
| Fires (all put out) | 0.08 | 0.05 |
| House parties | 0.35 | 0.46 |
| Dinner parties | 0.34 | 0.40 |
| Birthday parties | 0.48 | 0.38 |
| Weddings with guests | 0.04 | 0.02 |
| Dates | 0.34 | 0.30 |
| Trips to the café | 19.67 | 17.82 |
| Trips to the shop | 8.21 | 7.81 |
| Trips to the library | 4.68 | 4.13 |
| Trips to the gym | 4.57 | 3.96 |
| Trips to the park | 28.07 | 23.79 |
| Trips to the clinic | 0.33 | 0.38 |
| Phone calls | 0.05 | 0.04 |
| Furniture bought by families | 0.45 | 0.19 |
| No room for wanted furniture (per attempt) | 4.60 | 8.61 |
| Promotions | 1.21 | 1.16 |

Results of parties, one-year towns (worst / middle / best tier):

| Party | Share |
|---|---|
| House party | 3 % / 20 % / 77 % |
| Dinner party | 12 % / 53 % / 35 % |
| Birthday | 21 % / 42 % / 38 % |
| Wedding | 0 % / 25 % / 75 % |
| Date | 53 % / 18 % / 29 % |

## Who is where

Average number of people per town, by hour (one-year towns; "away" = jobs out of town, "asleep" = anywhere):

```
  hour   asleep    homevisiting  street    away    cafe    shop  clinic  school     gym library  office    park
     0     30.8     1.5     0.0     0.0     0.0     0.0     0.0     0.0     0.0     0.0     0.0     0.0     0.0
     1     31.0     1.3     0.0     0.0     0.0     0.0     0.0     0.0     0.0     0.0     0.0     0.0     0.0
     2     30.8     1.4     0.0     0.0     0.0     0.0     0.0     0.0     0.0     0.0     0.0     0.0     0.0
     3     30.4     1.9     0.0     0.0     0.0     0.0     0.0     0.0     0.0     0.0     0.0     0.0     0.0
     4     28.8     3.5     0.0     0.0     0.0     0.0     0.0     0.0     0.0     0.0     0.0     0.0     0.0
     5     23.4     8.9     0.0     0.0     0.0     0.0     0.0     0.0     0.0     0.0     0.0     0.0     0.0
     6      9.0    22.4     0.0     0.8     0.0     0.0     0.0     0.0     0.0     0.0     0.0     0.0     0.0
     7      1.2    19.5     0.0     5.2     0.7     0.9     0.0     0.0     0.1     0.2     0.0     0.0     4.4
     8      0.6     8.5     0.0     3.5     1.0     1.1     1.5     0.7     5.1     1.8     0.0     0.0     8.3
     9      0.4     4.2     0.0     2.9     2.8     1.8     2.7     0.8     5.4     1.9     0.3     0.8     8.3
    10      0.2     6.1     0.2     3.8     3.9     1.7     1.7     1.0     5.3     1.2     0.8     1.6     4.8
    11      0.2     7.8     1.8     3.1     4.0     1.5     1.7     1.3     5.1     0.9     1.2     1.7     1.9
    12      0.1     7.2     2.4     2.9     4.0     1.2     1.8     1.3     5.1     1.0     1.7     1.7     1.9
    13      0.3     5.7     2.0     2.7     4.1     2.5     2.4     1.3     5.0     1.0     1.8     1.7     1.8
    14      0.3     6.1     1.6     4.0     4.2     3.0     2.3     1.3     3.4     1.1     1.6     1.7     1.6
    15      0.7    10.8     1.3     4.9     3.3     2.2     1.4     1.0     0.6     0.4     1.6     1.6     2.3
    16      1.0     9.3     2.3     5.1     2.4     2.2     1.5     0.7     0.1     0.5     1.8     1.2     4.1
    17      0.9     9.1     4.7     4.6     0.8     2.8     1.3     0.6     0.0     0.7     1.5     0.8     4.4
    18      0.9    10.5     6.5     3.7     0.5     3.0     1.1     0.0     0.0     0.7     1.2     0.5     3.5
    19      0.7    12.5     6.6     3.6     0.4     3.3     1.0     0.0     0.0     0.7     0.3     0.0     3.0
    20      1.3    12.2     5.2     3.9     0.3     4.5     0.1     0.0     0.0     1.0     0.0     0.0     3.6
    21      4.8    12.0     3.1     3.2     0.2     5.7     0.0     0.0     0.0     0.4     0.0     0.0     2.9
    22     14.5    10.7     0.9     3.8     0.0     1.3     0.0     0.0     0.0     0.0     0.0     0.0     1.0
    23     27.5     4.4     0.0     0.3     0.0     0.0     0.0     0.0     0.0     0.0     0.0     0.0     0.1
```

## Money

- One year: min 515 / 10% 2635 / median 11902 / 90% 39199 / max 99460; households in debt 0.
- Three years: min 3647 / 10% 5635 / median 26751 / 90% 60267 / max 112844; households in debt 0.

## Can one read traits?

A person is a row of numbers: share of time per activity, tone of what they say, to whom (partner, kin, housemate, friend, acquaintance, stranger, enemy),
where they spend free time, bedtimes, solitary habits. Moods are left out, because traits set them directly.
For each trait the test asks which half a person is closer to, holders or the rest, without having seen that person. 50 % is chance.

- One-year towns: 2% right on average over 43 traits (50% = chance)
- 300 single households, 28 days (moods included): 6% right on average over 43 traits (50% = chance)

Every trait, with the two habits that give it away most (in standard deviations):

- jealous 100% (11: keep_watch +2.8, idle_think +2.5)
- outdoorsy 99% (19: outdoors +2.5, go_for_walk +2.4)
- playful 98% (23: says funny +2.6, small_prank +2.4)
- clumsy 97% (23: trip_over +2.7, idle_think +1.7)
- curious 97% (21: look_underneath +2.8, study +1.6)
- active 96% (15: at gym +2.4, exercise +2.4)
- easygoing 94% (18: do_nothing_well +2.8, relax +2.7)
- perfectionist 92% (19: straighten_things +2.4, clean +1.8)
- bored_by_books 91% (19: fidget +2.7, play +1.1)
- bookish 90% (19: read +2.5, at library +2.1)
- romantic 90% (36: love_letter +2.3, write +1.6)
- hot_headed 89% (21: vent +2.5, says mean +1.5)
- shy 88% (17: rehearse_hello +2.7, visit -1.2)
- anxious 88% (23: check_locks +2.2, admin +2.2)
- sharp_minded 87% (24: chess +2.1, study +1.6)
- musical 87% (26: music +2.5, at park +0.9)
- ambitious 87% (24: make_list +2.5, admin +1.3)
- frugal 87% (26: count_savings +2.2, at cafe -1.5)
- bold 87% (16: show_off +2.6, exercise +1.0)
- easygoing_heart 86% (20: practise_wink +2.3, dance_anyway +0.8)
- handy 86% (20: repair +2.3, study +1.8)
- aloof 85% (15: look_past_people +2.6, visit -1.1)
- loner 85% (16: visit -1.2, visit -1.2)
- gloomy 82% (19: cry_a_bit +1.9, says deep +1.5)
- foodie 81% (17: tv +1.9, cook +1.1)
- dreamy 80% (22: think_a_while +2.0, at park +0.7)
- homebody 80% (25: drink +1.2, at park -1.0)
- sociable 79% (20: talk +1.2, talkative +0.9)
- early_bird 78% (23: early to bed +1.1, sleeps in -1.0)
- vain 78% (23: groom +1.8, at gym +0.7)
- lazy 78% (22: stretch_a_bit +1.0, clean -0.8)
- prickly 76% (27: says friendly -1.6, says funny +0.8)
- kind 75% (23: says friendly +1.2, says funny -0.9)
- cheerful 72% (29: dance_anyway +1.2, dance +1.1)
- night_owl 72% (19: sleeps in +1.3, early to bed -0.7)
- geeky 71% (23: code +1.2, gaming +1.1)
- tidy 69% (25: clean +1.1, at library -0.5)
- creative 66% (19: paint +1.3, write +0.9)
- forgetful 65% (32: wander_about +1.4, idle_think +0.5)
- loyal 64% (24: says deep +0.8, talk +0.8)
- family_minded 62% (22: says family +1.3, says deep -0.5)
- green_fingered 61% (23: garden +1.1, idle_think -0.4)
- messy 52% (13: clean -1.2, shop +0.6)

## Time per tick

- One year: average 0.0188 ms, worst 27.9 ms; by ms <1 4831300 <2 1627 <4 1279 <8 3690 <16 453 more 51
- Three years: average 0.0165 ms, worst 23.2 ms; by ms <1 3624363 <2 1062 <4 950 <8 2106 <16 306 more 13

The slow ticks are families trying out where new furniture fits, between 6:00 and 7:20.

## Single households

`simcli soak --households 300 --days 28 --threads 3`: one random family alone on one lot.

```
300 households, 844 people, 28 days
speed: 0.31 us per person-tick; slowest tick per household: median 5188 us, max 12174 us; save 107 kB
deaths: 84 by cause {"old age": 84}
counters: {"accidents": 0, "births": 61, "burnt": 744, "cutoffs": 2, "detours": 72592, "failed_actions": 4247, "failed_paths": 10, "finished_actions": 544644, "fired": 0, "meals": 13498, "nudges": 46060, "pairs": 9682, "promotions": 1335, "rescues": 0, "socials": 213608, "squeezes": 43755, "teleports": 0, "waits": 960600}
hours a day with a need under 12: food 0.00 (worst Zora Bellweather 0.1), rest 0.00 (worst Dov Lindqvist 0.9), bathroom 0.00 (worst Tobias Castellan 0.1), clean 0.00 (worst Wren Castellan 0.1), fun 0.06 (worst Kenji Wickham 1.9), company 0.00 (worst Bram Eklund 0.1)
funds at the end: min 0 / 25% 10690 / median 14412 / 75% 19000 / max 32634
change of funds:  min -13500 / 25% 4238 / median 6121 / 75% 8113 / max 17634  in debt: 9
job ranks: {1: 164, 2: 180, 3: 180, 4: 130, 5: 45, 6: 3}; grown-ups without a job: 0
moods: happy 41%, confident 13%, lively 11%, flirty 8%, fine 7%, sad 5%, inspired 5%, tense 3%, playful 2%, angry 2%, bored 1%, focused 1%, embarrassed 1%
time in a good or neutral mood, %: min 27 / 25% 84 / median 91 / 75% 95 / max 100
asleep by hour, % (teens and up): 99 100 100 100 98 92 63 4 1 0 0 0 0 1 2 2 3 5 6 5 2 14 55 91
```

`simcli soak --households 30 --days 365 --threads 3`: thirteen years.

```
30 households, 83 people, 365 days
speed: 0.63 us per person-tick; slowest tick per household: median 8059 us, max 12066 us; save 112 kB
deaths: 83 by cause {"old age": 83}
counters: {"accidents": 0, "births": 4, "burnt": 115, "cutoffs": 0, "detours": 11568, "failed_actions": 748, "failed_paths": 2, "finished_actions": 102248, "fired": 0, "meals": 2659, "nudges": 7110, "pairs": 1458, "promotions": 310, "rescues": 0, "socials": 35956, "squeezes": 6807, "teleports": 0, "
hours a day with a need under 12: food 0.00 (worst Bram Kettle 0.0), rest 0.00 (worst Bram Kettle 0.0), bathroom 0.00 (worst Elio Iversen 0.0), clean 0.00 (worst Idris Underhill 0.0), fun 0.03 (worst Idris Underhill 0.2), company 0.00 (worst Xavi Lovage 0.0)
funds at the end: min 0 / 25% 0 / median 0 / 75% 0 / max 0
change of funds:  min -15000 / 25% -12000 / median -9000 / 75% -6000 / max -1500  in debt: 30
job ranks: {}; grown-ups without a job: 0
```

All 83 people of these families (four were born during the run) died of old age: a world with one house and nobody to meet has no next
generation, and the player's own family seldom has children unasked. The run only shows that nothing crashes, nobody starves and nobody had to be
teleported on the way there. "In debt" counts households without money; here these are the houses left empty.

## What these runs found and what was fixed

- A person who collapsed while busy got the order to collapse once a minute, and then slept on the gym floor for two days until they starved.
- Children who turned from toddler to child while at the childminder were never sent home. Some were 39 days old and still in first form.
- Babies were left behind at the gym, or carried home by guests. The childminder now fetches them, and a hungry baby wakes somebody.
- Unplayed households with money forgot to pay bills, lost power, and could not even eat bread. They pay now, and cold food needs no power.
- A line said to somebody wore out for ever, so that courting failed after a day. It recovers within an hour and a half.
- A line ordered by the player was lost when the conversation ended first.

## Known weaknesses

- Over three years births (0.12 a day) do not make up for deaths; lodgers who take spare rooms do. The town stays between 23 and 36 people.
- Few couples part: 1 in twelve town-years. Affairs hardly exist.
- Dates often end in the worst tier, because the two get up to do something else.
- Phone calls are rare. The office is only used by those who work there.
- Money piles up: after a year the median household has more than it can use, because unplayed families only buy what they need.
- The weakest traits to read are at the end of the list above.
