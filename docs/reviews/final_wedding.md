# Second look at the wedding (independent)

Commit d5f3ee7, software renderer, q=low (speed not judged). The reviewer did not build the game. Couple Jonah and Ines, world alderwick; friendship, romance and needs topped up by debug, weddings planned by command (`host_party`), proposals answered yes by script. The wedding day itself was left alone. Pictures and scripts: `/tmp/rev4` (p5.jpg, h2.jpg, g8.jpg; not in the repository).

**In short:** MAJOR A is fixed. MEDIUM B is fixed for weddings. For dates it is only half fixed: 1 MEDIUM is left. 6 MINOR. No crash, no page error.

## 1. Three weddings, all planned for 13:30

| | seed 5, the Green, Monday | seed 2, at home, Saturday (Ines' working day) | seed 8, the Green, Sunday |
|---|---|---|---|
| Place | stage, by the microphone | front lawn, between hedge and house | stage, by the microphone |
| Couple's clothes | suit, dress | suit, dress | suit, dress |
| Vow begins (both in place) | 14:11 | 14:26 | 14:19 |
| Married, after the start | 14:39, 66 min | 14:51, 79 min | 14:44, 74 min |
| Guests there at the kiss | 10 of 12 | 5 of 7 | 11 of 15 |
| Watching | 10, all on the benches | 3, standing round | 11, 10 of them on the benches |
| Somebody between the two | no | no | no |

- **Believable now: yes.** In all three the two face each other, embrace and kiss with nobody in the way; on the Green the filled benches behind them look like a wedding. It was 141 and 152 minutes to the marriage before; now 66 to 79.
- Before: both are there, dressed, by about 13:10. In the first half hour they sing, dance, paint or read; when the vow begins the benches are still empty, and the guests sit down during the first 15 to 25 minutes of it. In seed 8 a child still crouches beside the couple at the first moment, and is gone a few minutes later.
- After: guests stay on the benches a while, others dance, play the guitar or talk. Good.
- Seed 8 fell on a Sunday, so only seeds 5 and 2 test a working day.

## 2. What the change may have broken

- **Everyday clothes the same evening: yes, with one exception.** 18 of the 19 people whose way home I saw changed soon after coming home, or when the party at their house ended (seeds 5, 8: everybody). The exception is MINOR 1.
- **Warnings at work: none.** No "stayed away", no "did not turn up", and the performance of everybody who kept their job was the same the next morning. Those who had not yet begun get "has the day off, to go to a wedding"; Ines, already at the till, was let go about 11:05 to 11:20.
- **Shops staffed: yes, with a short gap.** Seed 5, with five shop and café workers invited (Ines, Maren, Ezra, Lorcan, Alder): the Copper Kettle always had 1 to 3 at work. Pocket & Daughters had 1, but nobody at 11:24 (MINOR 2). The next day everything was as usual.
- **Dates: only partly.** See MEDIUM 1.

## 3. The earlier MINORs

| | Result |
|---|---|
| Stairs ending at an outer wall | **fixed**: "These stairs end at a wall or in the air. Turn them, move them, or build a floor at the top." Two good stairs do not get it |
| "Everybody is asleep" for an empty household | **fixed after the death**, but see MINOR 3 |
| Tip card 4 | **fixed**: it never named anybody who was out. Fenwick, first morning: Marigold leaves at 06:47, and it says "Click on somebody" |
| "Not expected there today" | **fixed**: seen on Maren's Work page. The query says the same for Joss Fenwick and for a cook (07:00) in a household Teasdale that I made; a 09:00 job there is rightly without it. I found no ready-made household Teasdale |

## Findings

**MAJOR:** none.

**MEDIUM 1. A date in the middle of somebody's shift is still accepted, and they never come.**
Seed 3, 06:30 Monday, Maren asks Dele (works 09:00 to 17:00) to the Copper Kettle.
- 08:00: refused, "Dele has to be at work at 09:00". Right.
- 10:30, 12:30 and 14:30: "yes". By mouse too: "Dele said yes: at 12:30, The Copper Kettle."
- Played on for 12:30: Maren goes there and eats soup alone, Dele is at work the whole time, and at 15:02 it ends as "Well, that was an evening", 15 points. No message says why he did not come.
- 17:30 and later: accepted, which is right.
- Cause: `shift_between` (`job.rs`) only finds a shift that *begins* inside the date, not one that is already running. Mend: compare the whole shift with the whole date. The host's own shift is not checked either.
- Rank: it blocks nothing and costs one evening, but the game says yes to something that cannot happen.

**MINOR**
1. One guest kept her wedding clothes on. Seed 2: Saskia was in formal clothes at home for 9.5 hours in all, put them on again after her bath at 22:24, and went to the park in them at 06:50. `undress` runs only at the end of "go home" or when the party closes; probably she came home another way (cause not traced).
2. The shop lets everybody go up to 2.5 hours before the wedding, all at once. Pocket & Daughters was open with nobody working at 11:24 (seed 5, Ines and Ezra invited; somebody was there again at the next look, 12:12).
3. "Everybody is asleep. Time runs faster until somebody wakes." now comes *before* the death: Roe, `debug dying`, shown 07:31 to 07:55 while Caspian is "slipping away". Time should not run faster then.
4. The refusal of a date appears as a notice at the top right, mostly hidden behind the open Telephone window: at 960x540 only "...ork at 09:00" can be read. The sentence itself is clear.
5. Straight after the kiss the bride goes back to what she did before: "reading aloud" in seed 5 (within a minute), "reading a story" in seed 8. A few minutes together would suit the moment.
6. A few guests are not dressed up or do not come: in seed 8 two visitors from out of town sit there in everyday clothes, and four others stay away (at least two of them at work); in seed 2 Tilda, of the bride's household, comes late in everyday clothes.

Not tested: the wedding form by mouse, a wedding in a small house without a garden, rain, night, high quality, other towns than alderwick (the three "towns" are three seeds of it).

## Is there a major problem left in level 4?

**No.** The wedding is now a scene one can look at. MEDIUM 1 (dates during a shift) should be mended next.

Answer of the builder: the medium finding is fixed (`shift_between` in job.rs, test `nobody_says_yes_to_a_date_at_work`); the minor ones that remain are listed in REPORT.md.
