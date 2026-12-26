# Second review: play and frames

Frozen copy `/home/user/review`, commit 079a728. Software renderer, 4 cores: frame rate is not judged.
Merged from two sittings (the first was cut off). Default game with the Tully-Okafors, `?q=low&seed=3`, clicks with a real mouse through menus, phone and build mode, four days with them, then the Roe household to day 14. Time was stepped (`manual=1`), so waiting was quick. Some set-up used debug commands (needs, romance, money); it is said where it matters.

## MAJOR

**1. Stairs may open no hole in the floor above; people come up through solid boards.** `s2_stairs_no_hole.jpg` (left: Maren arrives upstairs; right: the same stairs half a metre on)
- Do: `?world=first_house`, Build > Rooms, a room; Roof > Add a floor; Things > "Up and Over Stairs", put down with the middle on a whole metre (x = 21.0); then a room upstairs.
- Saw: an unbroken floor over the stairs, no warning. The way works, so bodies rise through the planks. Moved to x = 20.5, the hole is there.
- Cause: `client/src/render/walls.ts`, `floors()`: a cell opens only if its centre lies strictly within half the width of the stairs. On a whole metre none does.
- Rank: borderline. Stairs flush to a wall (middle on a half metre) are fine; the build grid allows both, and nothing tells the player. The fix is small.

## MEDIUM

**2. A married couple cannot go on a date.** Telephone > Parties > Date with Maren: "Nobody to go out with yet. It takes some romance first." Husband Dele has romance 74. The rules allow it (`party.rs` 131-134; `host_party` with him was accepted, and the evening at the café was lovely, five goals of five). The phone hides him: `phone.ts:48` keeps only contacts with `can.date`.

**3. The player's order waits behind a self-chosen visit.** Maren had set off to the Tall House by herself. I clicked the café counter > Coffee. She rang the bell, chatted and ate a meal there first: about 62 game minutes before she left for the café. Expected: my order ends what she chose herself. Seen once.

## MINOR

- 4. The host sleeps through her own house party (invited 19:18 for 21:18, Maren in bed 19:18 to after 21:51). Nothing wakes her or tells the player.
- 5. Mood line and reason do not match: "Very flirty. Wanted to get better at music, and then did."; "A little embarrassed. It has been a good day for silliness."
- 6. A baby in the cot is "standing about".
- 7. The wedding form lets one pick guests, place and hour, and only then says "They would have to be engaged first".
- 8. "Cook: Needs a free counter nearby" at 16:31, with the breakfast leftovers still about; free again an hour later. It does not say what is in the way.
- 9. Two dark octagonal stains, about 0.9 m, on the floor of the new upper room, no object there (right edge of the picture).
- 10. The stairwell has no railing.
- 11. At speed 3 strides stretch to 1.1 m. Not at speeds 1 and 2.
- 12. "Introduce yourself" to one's husband or mother: still "They like each other too much for that".

## The first review, item by item

| # | Was | Now | Evidence |
|---|---|---|---|
| 1 | MAJOR: parent feeds thin air | fixed | Joss lifts Finn from the cot, holds him in both arms, feeds him (`s2_baby_and_bath.jpg`) |
| 2 | MAJOR: babies walk | fixed | Finn lies in the cot, or is carried |
| 3 | MAJOR: book floats | fixed | book on the lap between the hands, head bent to it (Maren, Dele, Wren) |
| 4 | MAJOR: child's legs through the sofa | fixed as far as seen | Wren reads on the sofa, thighs on the cushion; feet out of frame |
| 5 | coffee ends with a shopping bag | fixed | mug, table, then the piano; no bag in 60 looks |
| 6 | café empty | fixed | 3 at work both times I looked; Maren serves on her own shift; guests inside and out |
| 7 | "Go there together" fails | fixed | the selected person is chosen; "Send Maren there" |
| 8 | "The party is over: 1" | fixed | "A good party. 3 of 5 plans came off. The guests went home content." |
| 9 | black bathrooms | fixed | Maple Cottage 21:00, q=high; other houses not checked |
| 10 | room nobody can enter | probably fixed | a check for "a room without a way in" is in `build.ts:66`; not provoked in play |
| 11 | shredded waistlines | fixed | hems clean in every strip and at q=ultra |
| 12 | asleep, arm through duvet, eyes open | fixed | two adults and Wren under the duvet, nothing through; eyes look closed, not seen at very close range |
| 13 | camera cuts off heads | fixed by the code | the camera now rises to the head below 7.5 m (`camera.ts:76`); not tried by hand |
| 14 | nobody says where people go | fixed | "going to the café", "at the counter at the Copper Kettle" |
| 15 | free people take jobs | fixed by the code | `find_job` now asks (`wits.rs:282`); not met in play |
| 16 | the bus cannot be seen | not checked | |
| 17 | no sound control | fixed | on/off and volumes for music, voices, steps, nature |
| minor | hours printed raw | fixed | "Only between 20:30 and 24:00" |
| minor | job articles | fixed | "Rafe starts as a bug finder" |

## Story, builder, clicker

- **Story.** Breakfast cooked and eaten, Wren to school and home by herself, café shift, dinner party (5 of 5), house party (3 of 5), date (5 of 5), baby care, a new couple ("a couple now", then "Too soon: give it 3 days more"). Good rules, good words. **The wedding ceremony itself I did not get to see**: Caspian and Yuki kept missing each other between work days, and I ran out of time. Another couple married by themselves on the way.
- **Builder.** Ready house, new wing, second floor, hip roof, door, windows, bed, dresser, bookcase, desk, sofa, piano, easel, chess, all by mouse. Refusals name the reason. All three used the new things at once, on two floors.
- **Clicker.** Phone (all five pages), settings, log, saves ("Saved.", morning copies), households, book, creator: all open and read well. No console errors in any sitting. Loading a save was not tried by hand.
- `smoke.mjs`: phone, replay, and most of sound passed. Parts build2, saves, creator and bench stopped on time-outs, and one sound check failed ("steps, birds and music by day"). The machine was overloaded at the time, so this proves nothing either way, but somebody should run them again on a quiet one. The benchmark has therefore not been seen to finish.

## Movement

Strips, 0.3 to 0.7 s apart, camera 2 to 4 m.

| Action | Rating |
|---|---|
| Walk, start, turn | good; feet hold, no splits at speeds 1 and 2 (about 16,000 poses measured) |
| Dining chair, armchair: sit, rise | good; looks, reaches back, lowers |
| Eat, drink coffee | good; fork to the mouth |
| Cook: chop, carry the pan, stir | good |
| Bed: lie down, sleep | good; lazing in day clothes takes the shoes under the duvet |
| Toilet | good (partly hidden) |
| Bath, shower | good; undresses, steps over the rim, leans back |
| Read on the sofa, adult and child | good |
| Type, guitar, piano, paint | good; hands on the thing |
| Swing | good |
| Baby: lift, hold, feed | good |
| Talk standing and seated | good; faces and gestures fit |
| Hug, kiss, slow dance, hold hands | good; hands meet, bodies close |
| Stairs | good on the steps; see 1 |

Not seen this time: handshake, high five, adult-child hug, washing dishes by hand.
Replays: all five end with their recorded fingerprint. Judged only from contact sheets (8 pictures each), not in close strips; nothing wrong seen, though the camera often looks at an emptied room while speech bubbles hang at the edge.

## Looks (`s2_looks_high_ultra.jpg`)

Town at noon and at 22:00, kitchen, a face at the table, café, park, at high and ultra: warm, coherent, lit with care. Faces and hair hold up close. Weakest: large plain lawns and roofs.

## Verdict: is there a major problem left?

From the client side only; the rules are judged elsewhere. The brief does not define the ladder levels, so I name what I took each to mean.
1. Level 1, a home and a family: **no.** Everyday life holds up at close range. All four old MAJOR items are gone.
2. Level 2, building: **one**, the stairs without a hole (1), small to fix.
3. Level 3, town, work and friends: **no.** Dates for couples (2) and the waiting order (3) should be mended.
4. Level 4, stories, parties, replays, high quality: **none found**, but the wedding ceremony, a finished benchmark and close views of the replays are still unproved.
