# Talking to the sim

The same C functions exist in the wasm build and in `crates/simffi/include/alderwick.h`. Everything is UTF-8 JSON.
Try any query without a client: `cargo run --release -p simcli -- ask '{"q":"person","id":114}' --days 0.6`
(`ask snapshot` prints a full snapshot). Ids below are those of `data/worlds/first_house.json`:
home 113, Maren 114, Dele 115, Wren 116 (child), lot 1.

## Starting
**Bundle** = one JSON object: every `data/**/*.json` keyed by its path under `data/`, plus `"world"`: either such a path or a world object.
```json
{"needs.json": [...], "objects/kitchen.json": [...], "interactions/cooking.json": [...], "world": "worlds/first_house.json"}
```
Files may come in any order; all files of one folder are joined. `simcli bundle out.json` writes one.
Put only `data/` in: unknown files are refused by name.

```js
const {instance:{exports:s}} = await WebAssembly.instantiateStreaming(fetch('simffi.wasm'), {}); // no imports
const put = t => { const b = new TextEncoder().encode(t), p = s.aw_alloc(b.length); new Uint8Array(s.memory.buffer, p, b.length).set(b); return [p, b.length]; };
const text = h => new TextDecoder().decode(new Uint8Array(s.memory.buffer, s.aw_text(h, 0), s.aw_text_len(h)));
const [p, n] = put(JSON.stringify(bundle)); const h = s.aw_new(p, n, 1n); s.aw_free(p, n);   // seed is a BigInt
if (!s.aw_ok(h)) throw Error(JSON.parse(text(h)).error);
```
Look at `memory.buffer` afresh after every call (memory can grow). `aw_text` is valid until the next call on that handle.

`aw_command`, `aw_query`, `aw_snapshot`, `aw_events`, `aw_save` return **0** = fine, answer in `aw_text`; **-1** = refused, `aw_text` is `{"error":"Maren is away"}` (written for the player, show it); **-2** = no such sim.
`aw_step(h, ticks)`: 10 ticks = 1 game minute. `aw_save` leaves the save; `aw_load(bundle, save)` continues from it bit for bit. `aw_hash` is a u64 (BigInt) of the whole state.
**Commands are the only way to change anything.** They are applied at once, also while paused (0 ticks).

All positions are in **town metres** (not lot-relative) except wall/floor/tile numbers, which count tiles from the lot's corner. Object `rot` = eighths of a turn. Time `t`, `t0` = ticks; `dur` = ticks.

## Snapshot
`aw_snapshot` → the drawn state now. `p` always lists every living person. `o` lists objects **changed since the last snapshot** (the first one lists all with a non-plain state). `f` always lists all loose floor items.
```json
{"tick":11688,"day":0,"min":1168.8,"rev":1,
 "p":[
  {"id":114,"x":5.612,"z":5.131,"l":0,"yaw":-1.107,"lot":1,"post":"stand","v":1.4,"mood":"happy","ms":3,"outfit":"everyday"},
  {"id":115,"x":5.9,"z":12.74,"l":0,"yaw":0,"lot":1,"post":"lie","v":0,"slot":[37,"b"],
   "anim":{"id":"sleep","t0":11076,"dur":60,"loop":true,"obj":37,"slot":"b"},"mood":"sad","ms":1,"outfit":"sleep"},
  {"id":116,"x":9.1,"z":3.2,"l":0,"yaw":3.14,"lot":1,"post":"stand","v":0,"slot":[21,"use"],
   "tr":{"to":"sit","t0":11680,"dur":12},
   "up":{"id":"talk_warm","t0":11670,"dur":30,"loop":false},
   "look":[8.1,1.5,3.0],"hold":["plate_food",null],
   "pair":{"id":7,"role":"a","with":114,"t0":11660},"conv":5,"mood":"happy","ms":2,"outfit":"everyday"}],
 "o":[{"id":18,"st":{"on":1},"items":[["top",0,"pan",201]],"dirt":13,"broken":false,"fire":0}],
 "f":[[230,"toy_block",1,0,4.2,6.1]]}
```
| field | meaning |
|---|---|
| `post` | `stand` `sit` `lie` `held`: where the body rests; `tr` = the change now under way (`to`, `t0`, `dur`) |
| `v` | ground speed m/s; >0 = walking (>2 = running): choose walk/run by it |
| `slot` | `[object id, slot name]` when using a slot. The position already is that slot's |
| `anim` | whole-body clip. Time in clip = (tick-t0)/10 s; `loop` repeats until replaced; otherwise plays over `dur` |
| `up` | upper-body clip over the rest (talking seated, carrying, phone) |
| `look` | point to turn the head to (x, y, z); left out = nothing |
| `hold` | item models in [right, left] hand |
| `pair` | a two-person clip: `id` shared by both, `role` a/b, both start at `t0` |
| `conv` | conversation id (same id = same circle) |
| `held` | `{"by":id}` + `post:"held"`: a baby or toddler in that person's arms, see Small ones (`by` alone is the old form, still sent) |
| `y` | only while on stairs: height above ground |
| `out` | true = away (work, school): do not draw |
| `ms` | mood strength 1..3 |
| `st` | object state numbers, by name: `on` (>0 = on), `open`, `growth` 0..1, `stage`, `water`, `lit` ... |
| `items` | `[surface, point, item model, item id]`. The item id can be used in `menu`/`queue` |
| `f` | `[item id, model, lot, level, x, z]` |
| `rev` | when it differs from the last one, ask `static` again |

Optional fields are left out, never null. Dead people are left out. There is no `speed` or `ghost`: speed belongs to the client.

## Events
`aw_events` → array of everything since the last call, oldest first; each has `t` and `k`. Call it every frame you step, even if unused (it only drains).
```json
[{"t":8960,"k":"start","who":114,"act":"cook_meal","doing":"cooking","target":18,"by":"auto"},
 {"t":8990,"k":"say","who":114,"to":115,"icon":"talk","text":"Did you see that sky?","tone":"friendly","social":"small_talk"},
 {"t":9020,"k":"say","who":115,"to":114,"icon":"yes","text":"Ha! Yes.","tone":"friendly","reply":true,"landed":true,"social":"small_talk"},
 {"t":9100,"k":"notice","kind":"skill","who":114,"home":113,"text":"Maren reached Music level 2. Can play for others."}]
```
| k | fields | use |
|---|---|---|
| `start` / `end` / `failed` | who, act, doing, target, by (`auto` `player` `mind` `duty`) / done / why | sound, progress |
| `say` | who, to, icon, text, tone, social, reply?, landed? | speech bubble |
| `notice` | kind, who, home, text | toast. kinds: love failed refused danger birthday baby death family accident rescue skill bills piece job broke |
| `quarrel` | a, b, about | two people of one house fall out (also a `notice` of kind `family`) |
| `moodlet` | who, id, name, why, mood | small float |
| `mood` | who, mood, ms | |
| `rel` / `label` / `bond` / `feeling` / `met` | a, b, friend, romance (changes) / label / bond / who, about, id, why / who, with | +/- hearts |
| `pair` | id, a, b, anim | |
| `recipe` `served` `burnt` | who, recipe, name, serves / name, quality, plates | |
| `money` | home, amount, why | coin sound |
| `hired` `work_start` `work_end` `promoted` `demoted` `fired` | who + career, title, pay, bonus, performance | |
| `skill` | who, skill, level, unlock | |
| `want` / `want_done` | who, id, text, sparks | |
| `piece` `game` | who, kind, title, quality, pay / winner, loser | |
| `broke` `fixed` | object, who | |
| `born` `birthday` `died` `moved` | who + parents, adopted / stage / cause / home | |

## Queries
`aw_query({"q": ...})`. All are read-only.

**static** (`lot` optional): the still world. Ask again when `rev` changes.
```json
{"name":"Fern Row","rev":1,
 "street":{"nodes":[[-20,-1.5],[7.5,-1.5],[40,-1.5]],"edges":[[0,1],[1,2]]},
 "lots":[{"id":1,"name":"3 Fern Row","kind":"home","x":0,"z":0,"w":23,"d":18,"levels":1,"gate":[7.5,0.4],"land":2400,
   "roof":{"style":"gable","pitch":30,"overhang":0.45,"color":"#8a4a3a"},
   "palette":["","floor_oak","floor_tile_checker"],
   "floors":[[0,0,1,1]],
   "walls":[{"l":0,"dir":0,"x":3,"z":4,"paint":["wall_siding","wall_sage"]},
            {"l":0,"dir":0,"x":4,"z":4,"paint":["wall_siding","wall_sage"],"open":{"def":"window_tall","swatch":"white","flip":false}}]}],
 "objects":[{"id":2,"def":"tv_stand","lot":1,"level":0,"x":3.28,"y":0,"z":6.5,"rot":2,"swatch":"oak","parent":0,"label":""}]}
```
Wall: one metre on tile edge (x,z); `dir` 0 runs along x, 1 along z; `paint` = [side of smaller z (dir 0) or x (dir 1), other side]; `open` = door/window in it. Floors: per level `w*d` palette numbers, row by row (`z*w+x`), 0 = none. `y` = height of the base above the level's floor (things on tables, on walls); `parent` = the object it stands on.

**world** → `{clock, day, weekday, season, tick, rev, name, settings:{active,autonomy,death,lifespan,neighbours}, homes:[{id,name,lot,funds,members}], people:[{id,first,last,home,stage,pronoun,partner,parents,dead,appearance}]}`. Build characters from `appearance`; ask again on `born`, `moved`, `birthday`, or after set_looks.

**home** `{"q":"home","id":113}` → `{id,name,lot,funds,debt,value,power,water,autonomy,members,bills:{due,since,stage},ledger:[{t,amount,why}]}` (`autonomy` 255 = town setting).

**person** `{"q":"person","id":114}` → everything the panels show (shortened):
```json
{"id":114,"first":"Maren","last":"Tully","pronoun":"she","stage":"adult","stage_name":"Adult","age":4,"days_in_stage":24,"home":113,"lot":1,
 "doing":"sleeping","out":false,"outfit":"sleep","minded":false,"autonomy":2,"sparks":105,"dead":false,"cause":"","due_in":null,
 "needs":{"food":76.7,"rest":47.5,"bathroom":71.9,"clean":79.9,"fun":98.5,"company":96},
 "mood":{"id":"happy","name":"Happy","color":"#f2c14e","strength":3},
 "moodlets":[{"id":"having_fun","name":"Having fun","why":"It has been a good day for silliness.","mood":"happy","icon":"","strength":1.2,"left":null}],
 "now":{"id":210,"act":"sleep","name":"Sleep","icon":"bed","by":"auto","on":"Shared Blanket Bed","target":37},
 "queue":[],
 "skills":[{"id":"cooking","name":"Cooking","level":3,"progress":0.94,"next":"New recipe: pancakes that flip.","unlocked":["..."]}],
 "traits":[{"id":"foodie","name":"Food lover","desc":"Plans dinner during lunch."}],
 "wants":[{"id":"learn_fitness","text":"Get better at fitness","why":"The next step at work asks for it.","sparks":40,"pinned":false,"got":0}],
 "ties":[{"id":115,"name":"Dele Okafor","label":"husband","bond":"married","friend":70.9,"romance":70,"feelings":[],"dead":false}],
 "job":{"career":"kitchen","name":"Kitchens","kind":"adult","title":"Line cook","rank":3,"ranks":10,"pay":22.5,"hours":[10,18],"days":[1,2,3,4,5],"at_work":false,
        "performance":45,"warnings":0,"days_off":2,"free_today":false,"next_title":"Sauce person","needs":[{"skill":"Cooking","level":2,"have":3}],
        "best_mood":"Inspired","task":{"text":"Cook something at home","done":20,"of":20},"homework":0},
 "diary":[{"t":8960,"day":0,"clock":"14:56","text":"Music level 2! I can feel it.","weight":1}],
 "partner":115,"children":[116],"parents":[],"conversation":null,"pieces":[],"appearance":{}}
```
`queue` entries look like `now`; `left` = minutes or null; `job` null = none; children have `"career":"school"`. `days` 0 = Monday. `job.best_mood` counts on arriving at work (or at the end, whichever is better), so it can be prepared for. `job.task` fills at full speed when the player orders the activity and at a quarter when they do it by themselves. `job.warnings` 0..3 = trouble: missing a shift first uses up `days_off`, then brings a warning, a fifth less pay, a demotion and the sack; five good shifts in a row take one step back. Calling off `go_to_work` (`cancel`) counts as missing it. A well prepared day pays up to a tenth more, an unprepared one a little less.

**menu** for a click on an `object`, `item` or person (`target`): show `actions`, for people also `socials`.
```json
{"title":"First Flat Stove","actions":[
  {"id":"cook_meal","name":"Cook","desc":"A real meal, for everybody at home.","icon":"pot","enabled":true,"why":null,
   "choices":[{"id":"porridge","name":"Porridge","desc":"Beige, warm, reliable.","cost":3,"enabled":true,"why":null}]},
  {"id":"improve_it","name":"Improve it","desc":"Now with fewer sparks.","icon":"wrench","enabled":false,"why":"Needs Repair level 4"}],
 "socials":[{"id":"small_talk","name":"Small talk","desc":"The weather and its friends.","tone":"friendly","icon":"talk","enabled":false,"why":"Dele is asleep","hint":"sure"}]}
```
Grey out `enabled:false` with `why` as tooltip. `hint` = chance it lands: `sure` `likely` `risky` `unlikely`. With `choices`, open a second list and send its id as `choice` (recipes have `cost`, jobs in `find_job` have `pay`). Actions with no object (`{"q":"menu","person":114,"target":114}`, click on oneself): walks, dances, phone.

**object** `{"q":"object","id":28}` → `{id,def,name,desc,swatch,swatches,sell,wear,dirt,broken,problem,state,items,users,owners,label}`.
**fit** `{"q":"fit","lot":1,"def":"sofa_three","x":6.5,"z":8.5,"rot":0,"level":0,"object":0}` → `{"ok":false,"why":"Read Half of Them is in the way"}`; when ok `{"ok":true,"x":..,"z":..,"y":..,"parent":0}`, the snapped place. `object` = the one being moved. For the ghost while dragging.
**jobs** `{"q":"jobs","person":114}` → `[{id,name,desc,title,pay,hours,days,suits}]`, best first.
**family** `{"q":"family","id":114}` → `{person, people:[{id,name,is,stage,pronoun,partner,parents,children,dead}]}`.
**notices** → last 60 `[{t,kind,who,home,text}]`. **undo** → `{undo:3,redo:0}` steps available. **counters** → totals for tests.
**observe** `{"q":"observe","person":114}` → what a mind gets to see (see Minds).

## Commands
`aw_command({"cmd": ...})`. Unknown or misspelt fields are refused. Answer `{"ok":true}` unless noted.

People
```json
{"cmd":"queue","person":114,"interaction":"cook_meal","object":18,"choice":"porridge","now":false}
{"cmd":"queue","person":114,"interaction":"eat_food","item":230}
{"cmd":"social","person":114,"target":115,"social":"small_talk"}
{"cmd":"go","person":114,"x":6.0,"z":2.0,"level":0}
{"cmd":"cancel","person":114,"order":0}
{"cmd":"cancel_all","person":114}
{"cmd":"invite","person":114,"guest":140}
{"cmd":"accept_job","person":114,"career":"studio"}
{"cmd":"quit_job","person":114}
{"cmd":"pay_bills","home":113}
{"cmd":"pin_want","person":114,"want":"learn_fitness","pinned":true}
{"cmd":"drop_want","person":114,"want":"learn_fitness"}
{"cmd":"set_looks","person":114,"appearance":{},"outfit":"everyday","first":"Maren","last":"Tully"}
```
`queue`, `social`, `go` answer `{"order":231}`, the id in `now.id`/`queue[].id`. `now:true` drops everything else first. Up to 8 may wait. `cancel` with order 0 = what they do now. `pay_bills` answers `{"paid":214}`. Player orders always beat self-chosen ones.

Settings: `{"cmd":"set_autonomy","home":113,"level":1}` or `"person":114` (0 = only obeys, 1 = needs only, 2 = full; all three levels hold for the played household only, everybody else lives by themselves); `{"cmd":"settings","autonomy":2,"lifespan":"normal","death":true,"neighbours":true,"active":113}` (any subset; lifespan `short` `normal` `long` `off`).

Households. `person` is the format of world files; everything but `stage` may be left out and is filled in by chance.
```json
{"cmd":"random_person","stage":"adult"}
{"cmd":"create_household","name":"Fox","lot":2,"funds":5000,"people":[{"first":"Ada","last":"Fox","pronoun":"she","stage":"adult","traits":["curious","tidy"],"skills":{"logic":2},"career":"","appearance":{}}]}
{"cmd":"create_person","home":113,"person":{"stage":"child"}}
{"cmd":"move_in","home":150,"lot":2}   {"cmd":"move_in","home":150,"lot":2,"swap":true}
{"cmd":"move_out","home":150,"lot":3}   {"cmd":"move_out","home":150,"homeless":true}
{"cmd":"move_person","person":114,"home":150}
```
`random_person` answers a filled `person` to edit and send back; `create_household` answers `{"home":150,"people":[151]}` and may carry `ties` between the people of the list: `"ties":[{"between":[0,1],"friend":60,"romance":70,"bond":"married","parent":false}]` (numbers = place in `people`; bond `none` `dating` `engaged` `married` `ex`; `parent` true = the first is a parent of the second); `create_person` `{"person":152}`. Homes hold up to 8.

**Moving.** `swap` = whoever lives on the lot moves to the house left behind (or to the guest house when there is none). `move_out` alone is refused: say where to (`lot`) or `"homeless":true`; the answer then holds `warning` (show it). A household without a house (`lot` 0) stays at the guest house: everybody is `out`, fed, cannot be ordered or work, costs 12 a head and night, and comes back with `move_in`. A household made with `lot` 0 waits there free of charge. Households need somebody of at least teen age, `funds` 0 to 1000000, names of at most 40 letters; a refused household leaves nothing behind.

**Numbers.** Any command or query with a number out of proportion (or a text beyond 4000 letters) is refused. `aw_save` answers -1 when the world holds nonsense, so a good file is never overwritten; `aw_load` refuses such files and says what is wrong.

Building and buying (money comes off the household on the lot; every one of these can be undone):
```json
{"cmd":"place","lot":1,"def":"sofa_three","x":6.5,"z":8.5,"rot":0,"level":0,"swatch":"sage"}
{"cmd":"move","object":28,"x":6.5,"z":8.5,"rot":2,"level":0}
{"cmd":"sell","object":28}
{"cmd":"recolour","object":28,"swatch":"walnut"}
{"cmd":"wall","lot":1,"from":[3,4],"to":[9,4],"level":0,"paint":["wall_siding","wall_sage"]}
{"cmd":"room","lot":1,"rect":[3,4,6,4],"level":0,"paint":["wall_siding","wall_sage"],"floor":"floor_oak"}
{"cmd":"delete_wall","lot":1,"from":[3,4],"to":[9,4],"level":0}
{"cmd":"opening","lot":1,"at":[4,4],"along":"x","def":"window_tall","swatch":"white","level":0}
{"cmd":"delete_opening","lot":1,"at":[4,4],"along":"x","level":0}
{"cmd":"floor","lot":1,"rect":[3,4,6,4],"mat":"floor_oak","level":0}
{"cmd":"paint_wall","lot":1,"from":[3,4],"to":[9,4],"side":1,"mat":"wall_sage","level":0}
{"cmd":"paint_room","lot":1,"at":[5,6],"mat":"wall_sage","level":0}
{"cmd":"roof","lot":1,"roof":{"style":"gable","pitch":30,"overhang":0.45,"color":"#8a4a3a"}}
{"cmd":"levels","lot":1,"levels":2}   {"cmd":"rename_lot","lot":1,"name":"Fern House"}
{"cmd":"undo"}   {"cmd":"redo"}
```
Nonsense is allowed, but not without a word: any of these may answer with `"warnings":[{"level":0,"at":[4,4],"text":"This door opens onto the edge of the plot, so nobody can use it. Try another wall."}]` (`at` = tile on the lot): doors without use, rooms without a door or stairs, things nobody can get to any more. Only what this command has caused is named; show it as a toast.
`undo` gives everything back for one game hour (as long as one likes while paused); after that the thing counts as used. The query `undo` counts only steps that still work. Undo and redo send `money` events and are refused when the purse cannot pay for them.
`place` answers `{"object":260}`. Walls go between tile corners in a straight line; `rect` = [x, z, width, depth] in tiles. Material ids are in `data/surfaces.json`.

Cheats and tests: `{"cmd":"debug","what":"need","person":114,"key":"food","value":20}`; what = need, skill, funds (home), moodlet, performance (job), birthday, dying, die, cake, fire (key = object id), due, friend, romance (key = other id), break (key = object id).

## Decisions
In the played household nobody marries, moves, takes or leaves a job, starts a family or ends a relationship on their own (`{"cmd":"settings","free_life_choices":true}` allows it). They ask, by event and query:
```json
{"t":9000,"k":"decision","id":412,"kind":"offer_propose","who":114,"other":140,"text":"Yuki is on one knee. Will Caspian marry them?",
 "options":[{"id":"yes","text":"Yes"},{"id":"later","text":"Not yet"},{"id":"no","text":"No"}],"neutral":"later","since":9000,"until":23400}
```
- `{"q":"decisions"}` → the open ones, same fields. `{"cmd":"decide","decision":412,"option":"yes"}` answers. After a day the `neutral` answer counts. Event `decided` {id, option, expired?} when one is closed: take it off the screen.
- `kind`: `offer_<x>` = somebody asks `who` (x = `go_steady` `propose` `marry` `try_baby`); `wish_<x>` = `who` would like to (also `move_in` `break_up`), "yes" makes it their next order, which needs both in one place; `move_in` = two want to live together, options `here` `there` `no`, also asked after a wedding or when an order "ask to move in" is answered with yes; `job` = options are career ids or `no`.
- When the whole played household moves in with somebody, `settings.active` follows; event `active` {home}. When nobody of it is left: event `house_empty` {home, name} and a notice; `settings.active` stays until the player chooses another household.

## Minds
An outside mind (a language model or a script) may steer one person. `mind_attach` stops their own long-term choices (reflexes and urgent needs stay); ask `observe`, answer with one `mind` command; `mind_release` hands them back, optionally with a plan.
```json
{"cmd":"mind_attach","person":114}
{"cmd":"mind","person":114,"act":{"do":"option","id":"sleep@o37"}}
{"cmd":"mind","person":114,"act":{"do":"say","to":115,"social":"small_talk","line":"I kept you some soup."}}
{"cmd":"mind","person":114,"act":{"do":"cancel"}}
{"cmd":"mind_release","person":114,"plan":[{"what":"music","weight":1.0,"hours":6}]}
```
`observe` lists up to 40 `options:[{id,what,on,score}]`, likeliest first, and `say:[{to,name,socials,life_changing}]`. Only what is listed at that moment works; anything else is refused with a reason. A `line` loses control and direction signs, `<` `>` become `‹` `›`, 240 letters at most; still show it as text, not as HTML. A plan has at most 12 entries: `what` is an interaction id, an activity id (`data/activities.json`) or `talk:116`, `weight` -1..3, `hours` 0..72 (0 = a day); a plan with one wrong entry is refused as a whole. How to connect a language model, with examples: [MINDS.md](MINDS.md).

# Small ones
Babies never stand or walk. Three states in the snapshot:
- `"post":"held","held":{"by":1128}`: in somebody's arms. `x`,`z`,`l`,`y`,`yaw` = those of the carrier. Draw the child at the carrier's arms, not at its own place. Asleep in the arms: `anim` `sleep`. The carrier always has a clip for it: `anim` `comfort_baby` while caring, or `up` `comfort_baby` (standing) / `walk_carry` (walking) over whatever the body does.
- `"post":"lie","slot":[id,"..."]`: in a crib (toddlers: in a bed). `anim` `sleep` when asleep, else awake and looking about.
- `"post":"lie"` without `slot`: awake (or nodding off) on a rug or a free piece of floor.

Toddlers walk, but stand still, facing the grown-up, while somebody comes to care for them; then they are held as above and set down on their feet or into a bed.
Feed, cuddle, change, wash and put to bed all run: walk to the child, `pick_floor` (from the floor) or `pick_up` (from a crib), `comfort_baby` with the child held, walk to the crib or rug, `put_down` or `pick_floor`.
Events: `lifted` {who, by}: the child is in the arms from this tick; `put_down` {who, by, in}: `in` = crib or bed id, 0 = floor.
New orders on a person: `put_to_bed`, `hold_small` (pick up). `travel` may list babies when a grown-up on the same lot goes along: they are picked up first, one per grown-up.

# Level 4: the town (everything below works)

Start world: `worlds/alderwick.json`. Everything of level 1 stays as it is; fields below are additions.

## Street data
`static` → `street` gains (all in town metres; missing = none):
```json
{"nodes":[[36,33]],"edges":[[0,1]],
 "bounds":[0,0,150,110],
 "roads":[{"name":"Fern Row","width":6,"points":[[0,27],[150,27]]}],
 "sidewalks":[[0,22,150,2]],
 "crossings":[{"at":[40,27],"rot":0,"length":6,"width":2.4}],
 "water":[{"points":[[60,50],[66,48]],"depth":0.6}],
 "paths":[{"width":1.6,"mat":"floor_stone","points":[[75,32],[75,74]]}],
 "props":[["tree_oak",12.5,22.7,0,1.0]]}
```
Draw roads first, then crossings (zebra stripes across the road; `rot` 0 = one walks along z), then sidewalks (rects [x,z,w,d], 0.12 m kerb is only for looks: people walk at height 0). `props` = [model or object id, x, z, yaw in degrees, scale], pure decoration: `tree_oak tree_birch bush flower_patch lamp_street bench_park fence_wood`. `water` and `paths` are flat polygons / strips. `nodes`/`edges` is what people walk on.
Lots gain `kind` (`home`, `cafe`, `shop`, `clinic`, `school`, `gym`, `library`, `office`, `park`), `turn`, `open` (bool now), `hours` `[from,to]`, `blueprint`, `for_rent` (home nobody lives in).

## Snapshot additions
People: `guest` (lot id they are visiting), `door` true (waiting at the front door), `party` (party id), `panic` true, `duty` true (working in a visible venue). Objects: `fire` 0..100. Top level: `parties:[{id,kind,lot,on}]` while one is planned or on (`on` false = planned). `dying` true = can still be pleaded for. In town everybody walks. Who works out of town walks to the bus stop (`street.stops:[[x,z],...]`, two in Alderwick, on the pavement at x 66) and rides from there: event `{"k":"bus","who","to":"out"|"home","at":[x,z]}` in the tick they get on (`out` from then on) or off (they stand at the stop and walk home). A bus may be drawn for it. `to:"home"` also means people coming to town: about two dozen regulars from the next town (`regular:true` in the queries `world` and `person`, `home` 0, `lot` 0 and `out` while away) stand behind counters nobody in town stands behind, and sit in the café at noon and after work. They can be talked to and befriended, not married, hired out or edited into households. Captions (`doing`) name the place: "going to the café", "having a coffee at the Copper Kettle".

## New events
| k | fields | use |
|---|---|---|
| `doorbell` | who, lot, home | sound, camera hint. The player may answer or not |
| `let_in` / `turned_away` | who (guest), by, lot | |
| `order` / `paid` | who, at, item / amount | counter of a venue |
| `party` | id, kind, state (`planned` `begins` `goal` `ends`), goal?, tier?, score? | party panel |
| `cake` | who, lot | birthday candles |
| `wedding` | a, b, lot | |
| `plea` | who, until, cause | a dying person may be pleaded for once |
| `fire` / `alarm` / `fire_out` | object, lot / lot / object, lot, by | |
| `news` | kind, text, who, home | town paper |
| `moved_in` / `moved_out` | home, lot, who? | rebuild people list. `who` without a new household = a lodger joined `home` |

## New queries
- `{"q":"town"}` → `{name, clock, population, homes, empty_lots:[ids], venues:[{lot,kind,name,open,hours,days,staff:[ids],here:[ids]}]}`.
- `{"q":"venue","lot":9}` → one of those plus `menu:[{id,name,price}]`.
- `{"q":"news","since":0}` → `[{t,day,kind,who,home,text}]`, oldest first (last 200).
- `{"q":"clubs","person":114}` (person may be left out) → `[{id,name,desc,kind,lot,place,day,from,hours,skill,next,members:[ids],mine,suits,why}]`: `day` 0 = Monday, `from` hour of day, `next` tick of the next meeting, `suits` = their traits like it, `why` = a sentence why they cannot join (null = they can). A meeting is a party of kind `<club id>` with `club: true` in `parties.list`; it cannot be hosted by command and is left out of `parties.kinds`. Events: `{"k":"club","id","who","state":"joined"|"left"}` and the usual `party` events.
- `{"q":"parties"}` → `{kinds:[{id,name,desc,cost,costs:{kind of lot: price},hours,guests:[min,max],goals:[{id,text,points}],tiers,where:[lot kinds],needs}], list:[{id,kind,name,host,lot,guests,start,end,state,score,goals:[{id,text,got,need,done,points}],tier}]}`.
- `{"q":"contacts","person":114}` → people this one can call: `[{id,name,label,friend,romance,where,can:{invite,date,stay,travel},why}]`.
- `{"q":"casts"}`, `{"q":"blueprints"}` → what can be imported: `[{id,name,about,people|size}]`.
- `person` gains `guest:{lot,host,until,stay}|null`, `party`, `birthday` (true: candles today), `dying` (tick it ends)|null, `exes:[ids]`, `retired` + `pension` (per day), `adopting` (tick the child comes, 0 = no), `gone` (moved away from town).
- `home` gains `pantry` (groceries in stock, money worth), `guests:[ids]`.

## New commands
```json
{"cmd":"answer_door","person":114,"guest":140}
{"cmd":"turn_away","person":114,"guest":140}
{"cmd":"ask_leave","person":114,"guest":140}
{"cmd":"invite","person":114,"guest":140,"lot":9,"stay":false}
{"cmd":"call","person":114,"target":140}
{"cmd":"travel","people":[114,115],"lot":9}
{"cmd":"host_party","person":114,"kind":"dinner_party","guests":[140,141],"hours_from_now":3,"lot":0}
{"cmd":"cancel_party","party":300}
{"cmd":"join_club","person":114,"club":"slow_readers"}
{"cmd":"leave_club","person":114,"club":"slow_readers"}
{"cmd":"plead","person":114,"target":115}
{"cmd":"adopt","person":114,"stage":"child"}
{"cmd":"split_household","people":[116],"lot":0,"name":"Tully"}
{"cmd":"merge_households","from":150,"into":113}
{"cmd":"retire","person":114}
{"cmd":"settings","ageing":1.0,"neighbours":true,"fires":true}
{"cmd":"import_cast","cast":"harbour_folk","file":null,"homes":{}}
{"cmd":"import_household","file":{},"lot":0}      {"cmd":"import_lot","file":{},"lot":5}
{"cmd":"extinguish","person":114,"object":18}
```
Clubs: teens and older, at most two clubs each, seven to a club. Members set off by themselves unless they have orders or their autonomy is off.

`invite` with `lot` 0 or left out = to my home; another lot = meet there; `stay` = until tomorrow. Dates are parties of kind `date` with one guest. `lot` 0 in `host_party` = at home. A wedding is refused, with the reason, as long as the two may not marry yet ("Too soon: give it a day more"). Queries `{"q":"export_household","home":113}` and `{"q":"export_lot","lot":1}` give files that the import commands take.

Answers: `host_party` `{"party":300}`; `import_household` `{"home","lot","people"}` (`lot` 0 = the first free home); `import_cast` `{"homes":[...],"left_out":[names of households for which no home was free]}`; `homes` = household name → lot id for those who should live somewhere special. A cast file has the form of `data/casts/harbour_folk.json`. A refused file is refused whole, with a reason for the player.

**Things in use.** A player order for an object somebody else is using waits in line for up to two hours. The menu shows it `enabled:true` with `hint` = "Dele is using it; they will wait". A chat ordered with a busy person waits up to 50 minutes. Lines asked for with `social` are not lost when the other one walks off: they are said at the next chance.

## Replays
`data/replays/*.json`: `normal_morning`, `dinner_party`, `breakup`, `promotion`, `crowded_kitchen`. For playing one, only the generated fields matter:
```json
{"id":"breakup","name":"It is over","desc":"...","world":"alderwick","seed":3,
 "start":10800,"length":2100,
 "commands":[{"tick":3600,"cmd":{"cmd":"settings","active":1137}}],
 "camera":[{"tick":10800,"lot":662,"follow":1138,"yaw":0.8,"pitch":0.6,"dist":8}],
 "milestones":[{"tick":11201,"text":"Priya starts it","event":{"k":"say","social":"argue","who":1138}}],
 "hash":"1509004cf61c42f8"}
```
`world` = file in `data/worlds/` without ending; angles are radians; `hash` is hexadecimal. Load the world with `seed`, step to `start` unseen (commands before it included, each at its own tick), then show `length` ticks. `hash` = `aw_hash` at the end. `script`, `views`, `expect`, `from`, `to` are the source these come from: edit them, then `simcli replay breakup --record`. `simcli replay all` checks all of them. Any change of rules or data asks for a new recording.

# Level 5: a longer life
Everything here works.

## Ambitions, gifts, sparks
Everybody from child up lives for something: an ambition with two or three steps, each with goals. A finished step pays sparks; the last one also gives a lasting gift (perk). Neighbours choose, progress and spend by themselves; the player's people get one by their traits and may be given another at any time (progress is kept).
- `{"q":"ambitions","person":114}` → `{person, sparks, current, list:[{id,name,desc,step,done,steps:[{name,sparks,done,goals:[{text,got,need,done}]}],perk:{id,name,desc}}], perks:[{id,name,desc}], shop:[{id,name,desc,cost,once,have,enabled,why}]}`. `step` = how many are finished. The list holds those for this age.
- `person` gains `ambition: {id,name,step}|null` (null once fulfilled).
```json
{"cmd":"set_ambition","person":114,"ambition":"kitchen_legend"}
{"cmd":"buy_perk","person":114,"perk":"new_leaf","drop":"tidy"}
```
`drop` only for `new_leaf` (the trait to give up; answer `{"gave_up","trait"}`). Events: `ambition` {who,id,name,step,tier,tiers,sparks,done}, `perk` {who,id,name}. `create_household` people and household files may carry `ambition`, `perks`, `sparks`.

## Works
A finished painting, novel, song or program of the player's household is **kept until somebody decides** (after two days a person with full autonomy decides alone). `{"q":"works","person":114}` or `"home":113` → `[{id,kind,title,by,home,quality,verdict,day,fate,object,worth,earned,royalty_days}]`, newest first; `fate`: `kept` `hung` `sold` `published`.
```json
{"cmd":"sell_work","work":300}
{"cmd":"publish_work","work":300}
{"cmd":"hang_work","work":300}
{"cmd":"hang_work","work":300,"at":[6.5,8.0],"rot":0,"level":0}
```
Sell = money now. Publish (not paintings) = a small advance, then falling royalties for 14 days, more in all. Hang (paintings) = a real picture on the wall: `move` it like any other, `sell` takes the price of the work; the `object` query has `work` and `label` (title and maker), its state `art` is the quality. Events: `piece` {who,work,kind,title,quality,worth}, `work_sold`, `work_published` {who,work,title,pay}, `work_hung` {who,work,title,object}. Reviews appear in the news (`kind` `review`).

## Garden, pond and pockets
Fish, vegetables and small things from the ground (`data/finds.json`). Food goes into the larder (`home.pantry`, used before groceries cost anything) and is sold when that is full; doubles of small things are sold.
- `{"q":"collection","person":114}` → every fish, crop and find: `[{id,kind,name,desc,n,best,day,rare,level,seasons}]`; `kind` `fish` `crop` `find`; `name` and `desc` are null while they have never had it (show a question mark).
- Menu of a garden bed: `plant_seeds` has `choices` (crop ids with `days`). `object` query of a bed: `plant: {id,name,growth,ripe,dry,weeds,hours_left}|null`. In the snapshot `st.crop` = 1.. in the order of the file, `st.stage` 1..4, `st.ripe`.
- `search_ground` (on themselves, outdoors) looks for things; `go_fishing` at the pond.
- Event `find` {who,id,kind,name,size,n,new,rare,record,worth}: toast when `new`, fanfare when `rare`.

## Ghosts
Some nights (23:00 to about 5:30) somebody who has died comes back to a home or to their stone, drifts through walls, puts something straight, and frightens or comforts whoever is awake. Snapshot: top level `ghosts:[{id,lot,l,x,z,yaw,v,mood}]` (only while there are any): draw the person `id` (query `person` for the looks) see-through; `mood` `calm` `playful` `sad` `angry` gives the colour; use the clip `walk` slowly, or `idle` when `v` is 0. Events: `ghost` {who,lot,state `comes`/`goes`,mood}, `ghost_seen` {who,ghost,dear}, `ghost_deed` {who,object,what `cleans`/`switches`/`rattles`}, `ghost_says` {who,to,text}. The menu of a person on that lot then offers `greet_ghost` (on themselves).
```json
{"cmd":"settings","ghosts":true}
{"cmd":"debug","what":"ghost","person":114}
```

## Upgrades, fears, and what a place is like

`improve_it` on an appliance, a tap, a bed or a chair takes a `choice`: the menu entry has `choices` made from data/upgrades.json (`sturdy` `better` `easy_clean` `thrifty` `fireproof`), each with `enabled` and `why`. One upgrade from repair level 4, two from 6, three from 8. The query `object` lists what was done under `upgrades`. Events: `upgrade` {who,object,id,name}, `zap` {who,object}: a failed repair on something electric can give a shock (moodlet `zapped`); a second one while it lasts can kill.

A bad day can leave a fear (data/fears.json; at most two). The query `person` has `fears:[{id,name,desc,cure,got,need}]`: show `cure` with `got`/`need`. People avoid what they fear when they choose for themselves; ordered to do it, they do it with a loud heart. Practice ends the fear: 80 sparks. Event `fear` {who,id,name,state `begins`/`over`}, and a notice of kind `fear`.

A lot has up to three `traits` (data/lot_traits.json), listed with the lot. `{"q":"lot_traits"}` → `[{id,name,desc}]`.

```json
{"cmd":"set_lot_traits","lot":1,"traits":["good_light","quiet_street"]}
{"cmd":"debug","what":"fear","person":114,"key":"flames"}
```

## Lasting feelings
`person.ties[].feelings`: `[{id,name,mine,why,left}]`; `why` is a sentence with its cause ("is furious with Dele (argue)"), `left` in days, `mine` false = the other one feels it. New: `crush`, `awkward_about`, `proud`, `misses`, `rematch`, `sick_of` beside `grieving` `heartbroken` `jealous` `betrayed` `in_love` `hurt` `furious` `grateful` `admires` `close`. Feelings change whom people look for, what they say (some lines belong to a feeling) and how it is taken. Event `feeling` {who,about,id,why} when one begins.

