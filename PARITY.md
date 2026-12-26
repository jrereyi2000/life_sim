# Parity plan

Goal: match the *core systems* of a modern life sim's base game, not its amount of content. Research notes and sources: docs/RESEARCH.md. All names, writing, art and rules-of-thumb here are our own.

Status: `todo` not started, `part` works in part, `done` works and is tested; `(sim)` = the rules are tested by this table's owner, how it looks on screen is the client's matter; `(client)` = taken from the client sections and smoke tests of PROGRESS.md, not judged here. Priority: P0 = no game without it, P1 = makes it good, P2 = depth, P3 = extras. Level = ladder level.

| # | System | Why it is fun | How ours works | Pri | Lvl | Status |
|---|---|---|---|---|---|---|
| 1 | Needs | Readable, constant triage; joy of combining errands | Six meters 0-100 (food, rest, bathroom, clean, fun, company). Rates vary by age, trait, activity. Below 25 = bad mood and refusal of long tasks; only food at 0 for about a day and a half can kill | P0 | 1 | done |
| 2 | Objects own interactions | A chair tells you what it is for | Data files: slots, hands, steps, effects. One generic step runner | P0 | 1 | done |
| 3 | Path-finding, reservations, unstuck | Believability | 0.25 m grid A*, slot reservations with expiry, yielding, three-stage unstuck, counted in tests | P0 | 1 | done |
| 4 | Autonomy | "They have their own mind" | Offers scored by need curve x benefit x trait x mood x distance, with memory of recent actions; daily rhythm; three autonomy levels | P0 | 1 | done |
| 5 | Action queue | Direct them like an orchestra | Up to 8 queued, cancel any, player orders beat self-chosen ones | P0 | 1 | done |
| 6 | Clock and speeds | Control of pace | 1 game minute per second; pause, 1x, 3x, 8x; auto-fast while all sleep | P0 | 1 | done |
| 7 | Camera, cutaway | See into the dollhouse | Orbit, pan, zoom, follow; walls up / cutaway / down; floor switch | P0 | 2 | done (client) |
| 8 | Character animation | Feelings visible at a glance | Shared skeleton, clip + IK + foot lock, mood walks, faces | P0 | 2 | done (client) |
| 9 | Character creator | Attachment starts here | Body and face sliders, hair, clothes per occasion, voice, walk, traits, randomise, family links | P0 | 3 | done (client) |
| 10 | Traits | A few tags make stories | 30+ traits as data; each changes choices, rates, moods, reactions, and adds actions | P0 | 1 | done |
| 11 | Moodlets and moods | Bad days are playable, causes are clear | Moodlets push one of 12 moods; strongest total wins, with strength 1-3; each says why | P0 | 1 | done |
| 12 | Conversation | Small readable negotiation | Talks have a tone (warm, funny, tense, awkward, flirty, dull); each line is accepted or not by tone, traits, mood, history; repeats bore | P0 | 1 | done |
| 13 | Friendship and romance | Two axes give messy stories | Two tracks -100..100, decay, labels by threshold and by event | P0 | 1 | done |
| 14 | Build: walls, floors, doors, windows | A game of its own | Drag rooms and walls, paint, floor, openings; cost and undo | P0 | 3 | done |
| 15 | Buy mode | House as scoreboard | Catalogue by room and function, search, place, rotate, sell, recolour, clone, undo; works at once | P0 | 3 | done |
| 16 | Money, wages, bills | Tomorrow's shift gives today purpose | Start 20,000; weekly bills by property value; unpaid = power, then water off; debt recovery so nobody is stuck | P0 | 1 | done |
| 17 | Save and load | Trust | Versioned JSON, several slots, autosave with backup, file export; a damaged save is refused in a few words | P0 | 2 | done |
| 18 | Skills | Visible growth, new things to do | 14 skills, 10 levels; each level changes output or unlocks an action, recipe or line | P1 | 1 | done |
| 19 | Careers | Clear ladder | 8+ jobs, 10 ranks, schedules, ideal mood, daily task, skill gates, promotions, firing; done in real buildings where the town has one | P1 | 1/4 | done (sim) |
| 20 | Doing two things at once | Efficiency joy | Talk while eating, watching, bathing nearby; phone while seated | P1 | 1 | done |
| 21 | Wants (small wishes) | "What now?" | 3 wishes from mood, traits, job, people; pin, drop; pay sparks | P1 | 1 | done |
| 22 | Life ambitions and perks | Long arc | Tiered goals; completion gives a permanent perk; sparks shop | P1 | 5 | done (sim) |
| 23 | Life stages and ageing | A clock on everything | Baby, toddler, child, teen, young adult, adult, elder; short / normal / long / off | P1 | 1/4 | done |
| 24 | Pregnancy, children, genetics, family tree | Generations | 3-day pregnancy; looks and traits inherited; kinship by permanent ids; adoption | P1 | 4 | done (sim) |
| 25 | School and homework | Childhood stakes | School as a job with grades and homework | P1 | 4 | done |
| 26 | Object quality, breakage, repair | Price tiers mean something | Reliability, wear, repair by skill, upgrades, replace | P1 | 1 | done |
| 27 | Cooking | Food as reward | Recipes by skill, quality tiers, servings, leftovers, spoilage, burning | P1 | 1 | done |
| 28 | Cleanliness and décor | Rooms change moods | Dirt, dishes, puddles; room score | P1 | 1 | done (sim) |
| 29 | Upper floors, stairs, roofs | Real houses | Two storeys, stairs, generated roofs | P1 | 3 | done (sim) |
| 30 | Neighbours who visit | New faces | Visitors, welcome, invite, ask to leave, overnight guests | P1 | 4 | done (sim) |
| 31 | Phone | Hub | Call, invite, travel, jobs, bills, parties, services | P1 | 4 | done (sim) |
| 32 | Household management | Many families | Switch household, move in/out, merge | P1 | 4 | done (sim) |
| 33 | Death, grief, a plea | Weight, dark comedy | Age, hunger, fire, shock, over-exertion; warnings; one plea per death; grief; graves | P1 | 4 | done (sim) |
| 34 | Tutorial, options, accessibility | Welcome | Short guided start; remap keys, UI scale, reduced motion, colour-blind safe meters, text log | P1 | 3+ | done (client) |
| 35 | Town venues and travel | Go out | Cafe, shop, gym, library, clinic, school, office, park | P2 | 4 | done (sim) |
| 36 | Parties and dates | Time-boxed challenge | Host, guest list, scored goals, three tiers, reward | P2 | 4 | done (sim) |
| 37 | Lasting feelings, attraction, jealousy | Why, not just how much | Named feelings with causes ("betrayed: saw the kiss"), attraction by taste, jealousy | P2 | 4 | done (sim) |
| 38 | Painting, writing, music, code income | Creative living | Works with quality and mood; sell or keep; royalties | P2 | 5 | done (sim) |
| 39 | Gardening, fishing, collecting | Calm loops | Plants grow, harvest, cook or sell; fishing spot; finds | P2 | 5 | done (sim) |
| 40 | Neighbour life goes on | Town feels alive | Jobs, love, babies, moves, deaths for unplayed homes; toggles; town news | P2 | 4/5 | done (sim) |
| 41 | Garden and landscaping tools | Curb appeal | Outdoor objects, paths, fences, styled rooms; pools later | P2 | 5 | done (paths and beds by floor paint, a paddling pool; fences are bought piece by piece; no pools to swim in) |
| 42 | Fire and small emergencies | Enlivening disaster | Fire spreads slowly, alarm, extinguish, fire crew | P2 | 5 | done (sim) |
| 43 | Ghosts | Loss is not the end | Visit at night near graves, coloured by mood | P2 | 5 | done (sim) |
| 44 | Diaries and minds | Our own twist | Everyone keeps a diary; optional outside mind drives a person through the same actions | P1 | 1 | done (diaries in eight voices; a scripted mind can lead a person, with its plan on show; how to connect a language model: docs/MINDS.md, none is connected) |
| 45 | Cast import, sharing files | Bring your own people | Cast files with people, histories, ties, models; household and lot export | P2 | 4 | done (sim) |
| 46 | Fears, lot traits, clubs, burglars, secret places | Extras | Later | P3 | 5 | part (fears, lot traits, clubs with a page on the phone, a fox in the bins and one secret place done; no burglars) |
