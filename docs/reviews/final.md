# Final look (independent)

Commit cc6f2fb, main version, software renderer (no GPU, so speed is not judged). Written while playing; reviewer did not build the game.

**In short:** 4 of the 5 asked checks fixed, the wedding partly. 1 MAJOR, 1 MEDIUM, 7 MINOR. No crash, no block, no lost data.

## Asked checks

**1. Hole in the upper floor at stairs: FIXED.** `?world=first_house&seed=3`, house cleared, second floor, four "Up and Over Stairs" on whole metres in all four directions (x,z = 4,6 / 7,6.5 / 12,5 / 12,8). All four wells are open from above, boards cut exactly to the stairs; so are the wells of the Tall House, Larkspur House and Number Nine. Maren went up one (turned 270) and down another (turned 180), Wren down a third: bodies pass through the opening, none through boards.
   - MINOR (new): stairs whose upper end meets an outer wall can be placed without a clear word (same world, stairs at 4,6 facing 0, room wall at z=4). The only hint is "This room has no door yet."; an order to go upstairs is accepted and then nothing happens (600 ticks, she stays below).

**2. Couple plans a date while both at home: FIXED.** `?world=alderwick&seed=3`, 06:30: Telephone > Dele > Date > The Copper Kettle > 08:00 > Ask them out, all by mouse. "Dele said yes: at 08:00, The Copper Kettle." Both left home at 07:00, arrived 07:30, talked and ate cake together.
   - MINOR (new): he said yes to 08:00 on Monday although his work begins at 09:00; he left at 08:31 and the date ran on without him to 10:30 (40 points). Nothing in the form or answer warns of it.
   - MINOR (new): on the very first Monday Maren never goes to her 07:00-14:00 shift (her Work page says Mon-Sat); no word, no day off used, no warning. Happens with and without a date (seed 3, start 06:30).

**3. Order at a busy counter or fridge: FIXED.** Café at 15:48, three guests ordered cake just before; Maren (order given by command) walked up, waited beside the counter, was served after 26 game minutes and had her coffee after 34. Fridge at home, all three ordered "make a snack" in the same tick: Maren began after 1 minute, Dele after 16, Wren after 27; they waited close by.

**4. A wedding on the Green: PARTLY.** The way there works: sweethearts, "Too soon: give it 3 days more", proposal, engaged, planned by `host_party`, guests come (8 of 10 in seed 5), both end up married in all three, the goals count. Jonah and Ines, three towns (seeds 5, 2, 8), planned by command, romance and needs topped up by debug; the wedding day itself was left alone. The picture is not a wedding: `final_wedding_before.jpg`.

**MAJOR A. The ceremony happens wherever the partner happens to stand, and the bride wears jeans.**
   - Seed 5: they marry at 15:54 **in the doorway of the park toilet**, a child standing between them, the toilets in front. Seed 2: at 16:05 beside the swings, a child swinging into them, another guest doing leg stretches. Seed 8: the vow began on the stage planks beside the piano, guests round them (acceptable; the moment of marrying itself, 14:25, I did not catch).
   - Only the host changes to formal clothes; the partner stays in everyday clothes (jeans) at the kiss in seeds 5 and 2; the rule gives only the host an outfit step.
   - The benches facing the stage are empty in every picture. Guests within 7 m at the vow: 5 of 10 (seed 2), 7 of 11 (seed 8).
   - Cause: `take_vows` in `data/interactions/occasions.json` is "outfit, goto_person, vows": no place is chosen and the partner gets no order. `party.rs` `party_vows`.
   - Rank: it blocks nothing, but a wedding is the scene a player looks at closest, and this breaks belief.

**MEDIUM B. The partner goes on working through the first hour of the wedding.** Seeds 5 and 2: the wedding starts about 13:33 on a workday and Ines is serving customers at Pocket & Daughters; in seed 5 she leaves the shop at 14:34, while Jonah writes songs among the guests. They marry 2 h 21 min and 2 h 32 min after the start. `host_party` accepts the hour without a word about her shift (I did not open the wedding form itself), nor does the shop let her go. (REPORT.md admits "over an hour".) Same root as Dele leaving his date for work.

**5. Last member of the household dies: FIXED.** Household Roe (one person), `debug dying`: at 08:33 two cards, "Caspian Roe is gone" and "Nobody is left of Roe. The town goes on; whose life comes next?" with Choose a family / Just look around. The first opens the households page with a Play button for each family (Play on the front page's list works; I did not confirm the one here).
   - MINOR (new): at the same moment the notice "Everybody is asleep. Time runs faster until somebody wakes." appears, although nobody is left.

## Ordinary play (front page, Fenwick family, real mouse, time running)

Front page, "Who will you be?", ten families, first cards: clear and good-looking. Cards 1 to 3 notice what was done and move on; floor click, table, bookcase all open the right list.
Cards 4 to 7, speeds, wishes, build mode: fine. Bought a Sunday Armchair (320; 5,200 to 4,880), it stands where the mouse was. Invited Walter by telephone at 07:39: he came at 09:06, Joss went to the door, cooked, ate and talked with him. Baby Finn was fed, changed and cuddled, and was gone from the house whenever everybody was out, so he seems to be taken along; alone for three minutes at most (looked every 3 minutes, 15:00 to 24:00). The day ends with all five at home and nobody hungry (food 31 or more). No console errors.
   - MINOR (new): card 4 says "Click on Marigold" at a moment when she has just left for work (07:00, first morning, Fenwick family). "Skip this" helps.
Save by the slot's button, page reloaded: "Continue: Fenwick, day 2" on the front page brings back the same family, funds (4,931), the bought chair and the hour. A morning copy was made without asking.

Nothing blocked play, crashed or lost data. The page logged no console errors in any sitting.

## REPORT.md: six claims tested

| Claim | Result |
|---|---|
| 91 Rust tests pass, 1 skipped | true (own build in a scratch folder: 91 passed, 1 ignored) |
| 43 traits, 14 skills, 17 careers, 32 recipes, 16 ambitions, 112 kinds of object, eight places, 28 residents | true, counted in `data/` |
| Recorded scenes replay exactly, in the browser too | true for the two I ran, dinner_party and breakup ("ok"); the other three not run |
| `simcli check` names every mistake | true: three planted mistakes (unknown field, text for a number, unknown place) all named by file, entry and field, with "did you mean" |
| Saves in several slots, with backups | true: five slots, morning copy, file; save and reload tested. Opening a file was not tried |
| "People use a new thing", stairs, two storeys, undo; "all their major findings are fixed" | true for the stairs (second review, finding 1). Undo by hand I did not see come through: Escape had already closed build mode in my test, so this part is untested |

- MINOR: the Reviews row of REPORT.md ends with a leftover word, "FINAL_REVIEW".
- MINOR: "Weddings" stands under "What works" without a word about the ceremony (MAJOR A). The late partner is admitted ("over an hour"); in two of three runs it was more than two hours after the start.
- Not tested: frame rate, sound, the 300-household and 4-town long runs, high and ultra quality.

## Verdict: is a major problem left?

1. Level 1, life core: **no.**
2. Level 2, one living house: **no.**
3. Level 3, build and create: **no** (the stairs are mended; the creator was not opened this time).
4. Level 4, small town: **yes, one**: the wedding ceremony (MAJOR A). Suggested mend: choose a spot first (the stage on the Green, a clear place at home), send both there in formal clothes, let the guests come before the vow, and free the partner from work for that day (MEDIUM B).
