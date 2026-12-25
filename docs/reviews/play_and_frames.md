# Review: play and frames

Frozen copy `/home/user/review`, commit a31aeda. Software renderer, so frame rate and WebGPU on a real canvas are not judged.
Played with a real mouse at `?q=low`, 1280x720, new game with the Tully-Okafors, then a self-made family. Front-page games get a random seed, so part A has no fixed seed.
Frames: `?manual=1&noui=1&seed=3` at q=low, stepped tick by tick and drawn close. Town, interiors and two couples at q=high (`tools/shots/shot.mjs`).
Household ids at seed 3: Maren 1106, Dele 1107, Wren 1108, Joss 1128, Finn 1132.

"Cause" lines are what the code or data suggests. They were read, not proved by a fix.

## MAJOR

**1. Feed, cuddle and change a small one: the parent rocks thin air.** `02_baby_care_empty_arms.jpg`
- Do: seed 3, `{"cmd":"queue","person":1128,"interaction":"feed_baby","target":1132,"now":true}`, also `soothe_baby` and `change_baby`. Lower Finn's needs with `debug need` first, else "Not needed".
- Saw: Joss plays `comfort_baby` with empty arms. Finn stands beside him or strolls off, and is fed all the same. Same on day 1 (Finn a baby) and day 3 (a toddler).
- Expected: the child is lifted and held, or a crouching clip for a toddler. The child should wait.
- Cause: the three interactions in `data/interactions/kids.json` go to the person and loop `comfort_baby`; there is no picking up.

**2. Babies stand and walk.** `03_...jpg`, left
- Do: seed 3, look at Finn (1132, stage `baby`) at Beanstalk House in the first minutes.
- Saw: a small upright person in a white suit, walking alone across the kitchen at 0.4 m/s.
- Expected: carried, lying in the cot, or crawling.

**3. The book floats beside the reader.** `01_book_floats.jpg`
- Do: seed 3, `read_novel` on bookcase 9 with Maren; she sits down with it. Same with Wren on the sofa.
- Saw: both hands are raised in front of the face, holding nothing. The open book hangs beside the lap, turned away from the eyes.
- Expected: book between the hands, pages to the face. Reading is common, so players will see this daily.

**4. A child's legs go through the sofa.** `03_...jpg`, right
- Do: Wren (1108), `read_novel` on 9; she picks the three-seat sofa.
- Saw: the shins vanish into the cushion and the feet come out at the foot of the sofa.
- Expected: a child sits forward with the legs over the edge, or straight out on the seat.

## MEDIUM

**5. A coffee at the café ends with a shopping bag.** Phone > Town > Café > Maren > Go there. Click the counter > Order > Coffee. She drinks it, then does "Carry the shopping home" and walks off holding `grocery_bag`. Likely cause: in `order` (`venue.json`) the call `seat_for_food` overwrites the `result` that is tested again afterwards.

**6. The café has no staff and almost no guests.** Seed 3, day 1, counted on the hour from 8:00 to 21:00: empty at 8, 10-14 and 20, never more than three people, and nobody in a working pose. The Copper Kettle is open 7 to 22 with 4 staff in the data. In my own game Maren ordered at an unattended counter and was served. One day only; other days not checked.

**7. "Go there together" fails the first time.** Phone > Town > pick a place > Go there together. Toast: "Between one and eight people". Nobody is chosen and nothing says to choose. Cause: `phone.ts:60` tests `if (!this.going)`, but the set is created empty, so the default (the selected person) never applies.

**8. "The party is over: 1".** End of a house party. The toast and the log show the raw tier number (`live.ts:25`). This is the pay-off of the whole party. Expected the tier's name and a word about how it went.

**9. Both bathrooms of the first family are black at night.** `04_dark_bathrooms.jpg`. `shot.mjs --q=high --hour=21 --cam=13,11,8,.6,.8 --mode=down`. Maple Cottage has no lamp in either. People shower in silhouette. Check the other houses too.

**10. A room can be built that nobody can enter, without a word.** Build > Rooms, drag (4,4) to (9,8) behind Maple Cottage, front door in the wall at z=4, which is the edge of the plot. All accepted and charged. Only the bed's menu says "There is no way to get to it". A door in the side wall works. Expected a warning when the door is placed.

**11. Shredded waistlines.** `01`, `02`. Shirt hems over trousers end in white and skin-coloured teeth (Maren seated, Joss standing). Visible at normal close zoom at q=low; the two couples seen at q=high looked clean.

**12. Asleep with open eyes.** `05_...jpg`, right. Wren, `sleep` on bed 54: eyes wide open 6 s into the clip and still open at a second look. Maren's arm also pokes through the duvet (left). Adults' eyes not seen, hair in the way.

**13. The close camera cuts off heads.** The view turns about a point near the hips, so at 2 to 3 m faces leave the picture: the kiss at q=high, `--cam` distance 2.3, pitch .55, shows no faces. Expected the pivot to rise when zooming in.

**14. Nobody says where people go.** Within half an hour of a new game all three Tully-Okafors had left the house by themselves. The caption reads "Maren is off somewhere / Go somewhere", also when I sent her to the café, and still when she stood in it. Expected "going to the café".

**15. "Free" people take jobs.** My new character found work as a dish washer on the first afternoon, unasked. A decision this large should be the player's, at least for a household being played.

**16. The bus cannot be seen.** Walkers stop at the kerb for 3 s, vanish, and appear some 10 to 26 m or more away. The sim calls it a bus (`town.rs`, BUS = 14 m/s); nothing is drawn. Expected a bus, or a cut off screen.

**17. No sound control.** People babble at volume 0.5 (`voice.ts`), and Settings has no volume or mute.

## MINOR

- Hours are printed raw: "Only between 20.5:00 and 24:00" (Say good night; `cond.rs:155`).
- A Romantic page opens for one's own mother, with Kiss, Propose and the rest greyed out. Hide it for relatives.
- "Maren is Line cook now" (phone > Services); "Ivo starts as Dish washer". Article and capitals.
- "It started with the first flat stove": the product name read as a phrase.
- "Have you noticed holidays that went wrong?" The topic does not fit the sentence.
- Introduce yourself to one's mother: "They like each other too much for that".
- The guitar stays on its stand while the same guitar is being played (guitar_stand 10).
- The café awning stays up when walls are cut away and hides guests at the front tables.
- Gym floor: a hard-edged blue-grey stain several metres long that reads as a flood. No puddle object there. `06_gym_floor_stain.jpg`
- Brass ceiling lamps, the same model in every venue seen, hang in mid-air over the grass when walls are down.
- Catalogue opens with the cheapest things: a fishing spot and a gravestone, both 0.
- New portraits stay blank for a while (slow machine; may be quick on a real one).
- On the first load the park was black for some seconds until room light was computed (same caveat).
- Walkers sometimes pass through each other on the pavement: 46 person-ticks closer than 28 cm in 15 game hours.
- Notebook covers the living room of Maple Cottage in the opening view.
- Tutorial is five cards of text; none asks for or notices an action.
- New child in the creator is only "at home with" the adult, not a child of the adult, unless one finds the Family page.
- Saved game shows the family name twice.
- One click on Continue after a reload did nothing, the second worked. Not reproduced.

## B. Movement

Feet were also measured over 9000 ticks (15 game hours) for everybody drawn. Only the ball of the foot, when low, was counted. "Slide" = more than 6 cm in one tick. Standing work (stir, chop, guitar, grill): none. Walking: 18 % of samples; this includes rolling off the toe and turning, so it is an upper limit.
Walking bodies overlapped furniture in about 50 of 38,550 person-ticks, awning and bus stop aside. All were brushes under 25 cm, except the bathtub (39 cm) and the shower doorway (47 cm).

| Action | Rating | Evidence |
|---|---|---|
| Armchair, sit and stand | good | turns, reaches back, lowers; leans forward to rise |
| Dining chair, stand | good | chair moves back, body clears the table |
| Dining chair, sit down | not seen | my wait caught the bathtub instead |
| Toilet | good | clean both ways, though trousers stay up |
| Bed, in | good | sits on the edge, then lies |
| Bed, out | good | props on an elbow, swings the legs |
| Asleep | bad | arm through duvet; child's eyes open |
| Walk through openings, round furniture | good | no cut corners seen; natural stride |
| Stairs (Tall House) | acceptable | climbs in step; feet partly hidden by the side board |
| Chop | good | hand on the board |
| Stir | good | feet still, hand over the pan |
| Eat at table | acceptable | leans far over the plate; no fork made out |
| Wash dishes | good | hands in the sink |
| Shower | acceptable | pose reads, steam works; room is black |
| Bath, get in | acceptable | steps in fully dressed |
| Type | good | hands on keys, chair fits |
| Read, seated | bad | book floats (3) |
| Watch TV | good | faces the screen, picture moves |
| Paint | good | brush on canvas |
| Guitar | acceptable | hands fit; second guitar on the stand |
| Piano | good | hands on keys, feet under |
| Hold a baby (feed, cuddle, change) | bad | no baby (1) |
| Swing | good | child seated, moves with it |
| Talk, standing | acceptable | face each other at 0.8 m; gestures not caught |
| Talk, seated | not seen | could not get both on the sofa |
| Give an object | good | passes from hand to hand |
| Hug, two adults | not seen | order refused, partner away |
| Handshake | acceptable | seen adult to child only; hands meet, adult bends knees oddly |
| Kiss | good | bodies meet at 36 cm, hands on shoulder and waist; faces out of frame |
| Hold hands, slow dance | good | hands and waist meet |
| Adult-child hug | good | adult kneels, arms close round the child |
| High five, adult-child | good | palms at the same height |

## C. Looks

- Town at noon and at 22:00 (q=high): the best part. Lamps make warm pools and windows glow. The flat, empty green beyond the last houses looks unfinished.
- Interiors seen: Maple Cottage, café, gym, library. Maple Cottage is lived-in. The venues are large floors with little on them; the gym has five machines and a shop counter. More people would help most (see 6).
- People: friendly faces, good cloth and hair at the usual distance. Up close the waistlines (11) spoil it.
- Build mode: clear and handsome. "Plain white" walls look dark brown-grey in a new room without windows.
- No z-fighting and no light leaks seen in these views.

## Not tested

Weddings, birthdays, fire at home, death, the replays, ultra quality, sound, other families in depth, more than one full day of real play.

## Judgement

Fun: yes. Writing, menus and build mode invite one to go on, and unasked events (a fire at the grandparents' home just after the party) made real stories. Believable: mostly, for grown-ups at home. Not yet for babies, reading, or the café, and these come up in ordinary play.
