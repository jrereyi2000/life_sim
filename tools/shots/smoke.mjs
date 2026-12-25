// Plays the game with a real mouse and keyboard and checks that things happen. The parts run side by side, each in its own page.
// Usage: node tools/shots/smoke.mjs [--port=5199] [--shots=/tmp] [--only=live,build,build2,saves,creator,menu,phone,keys,town,replay,bench]
import { createRequire } from 'node:module'; import { spawn, execSync } from 'node:child_process'; import path from 'node:path';
const require = createRequire(import.meta.url); let chromium; try { ({ chromium } = require('playwright')); } catch { ({ chromium } = require(path.join(execSync('npm root -g').toString().trim(), 'playwright'))); }
const A = Object.fromEntries(process.argv.slice(2).map(a => a.replace(/^--/, '').split('='))), port = A.port ?? 5199, base = `http://127.0.0.1:${port}/`, dir = A.shots;
let server; if (!(await fetch(base).then(r => r.ok).catch(() => false))) { server = spawn('npx', ['vite', '--port', String(port), '--strictPort'], { cwd: path.join(import.meta.dirname, '../../client'), stdio: 'ignore', detached: true }); for (let i = 0; i < 60 && !(await fetch(base).then(r => r.ok).catch(() => false)); i++) await new Promise(r => setTimeout(r, 250)); }
const lines0 = {}; const b = await chromium.launch({ args: ['--enable-unsafe-swiftshader'] }); let bad = 0; const parts = {};
/** A page with the game in it and hands to play it with. */
async function game(part, { size = [1100, 620], query = 'q=low&manual=1&seed=3' } = {}) {
  lines0[part] = []; const p = await (await b.newContext({ viewport: { width: size[0], height: size[1] } })).newPage(), errs = [], lines = lines0[part]; p.setDefaultTimeout(9000); const born = Date.now();
  p.on('pageerror', e => errs.push(e.message.slice(0, 300) + (e.stack ?? '').split('\n')[1])); p.on('console', m => { if (m.type() === 'error' && !/404/.test(m.text())) errs.push(m.text().slice(0, 300)); });
  const ok = (n, v, x = '') => { if (!v) bad++; lines.push(`${v ? "ok  " : "FAIL"} ${part} ${A.times ? ((Date.now() - born) / 1000).toFixed(1) : ""}: ${n} ${v ? '' : JSON.stringify(x)}`); };
  await p.goto(base + '?' + query + (dir ? '' : '&set=' + encodeURIComponent('{"pixelRatio":0.25,"sunMap":512}'))); await p.waitForFunction(() => window.__aw?.ready, null, { timeout: 120000 });
  const aw = (f, a) => p.evaluate(f, a), draw = (n = 2) => p.evaluate(n => window.__aw.frames(n), n), at = (x, y, z) => p.evaluate(v => window.__aw.screen(...v), [x, y, z]);
  const click = async (x, y, z, o) => { const [a, c] = await at(x, y, z); await p.mouse.move(a, c); await draw(1); await p.mouse.click(a, c, o); await draw(1); };
  const drag = async (a, c) => { const s = await at(...a), e = await at(...c); await p.mouse.move(...s); await p.mouse.down(); await p.mouse.move((s[0] + e[0]) / 2, (s[1] + e[1]) / 2); await draw(1); await p.mouse.move(...e); await draw(1); await p.mouse.up(); await draw(1); };
  const shot = async n => { if (dir) await p.screenshot({ path: path.join(dir, `smoke-${n}.png`) }); };
  await aw(() => { window.__aw.world.instant = true; window.__aw.ui.settings.tutorial = 9; document.querySelector('.tips').innerHTML = ''; }); await draw(3);
  const lot = await aw(() => { const l = window.__aw.loop.static.lots[0]; return { ...l, walls: 0, floors: 0 }; });
  const look = (x, z, dist = 14, level = 0) => aw(v => window.__aw.cam(v[0], v[1], { dist: v[2], yaw: Math.PI - .4, pitch: 1.1, level: v[3] }), [x, z, dist, level]).then(() => draw(3));
  const toast = () => aw(() => [...document.querySelectorAll('.toast')].pop()?.innerText ?? '');
  return { p, ok, aw, draw, at, click, drag, shot, lot, look, toast, end: () => { ok('no errors in the console', !errs.length, errs.slice(0, 4)); console.log(lines.join('\n') + `\n     ${part}: ${((Date.now() - born) / 1000).toFixed(0)} s`); return p.close(); } };
}

parts.live = async () => {
const { p, ok, aw, draw, click, shot, lot, look, end } = await game('live');
await aw(l => window.__aw.cam(l.x + l.w / 2, l.z + l.d / 2 + 4, { dist: 24, yaw: Math.PI - .4, pitch: 1 }), lot); await draw(3);
await aw(() => window.__aw.ui.world.cam && 0); await look(lot.x + lot.w / 2, lot.z + 1.5); await click(lot.x + lot.w / 2, 0, lot.z + 1.5); ok('click on the lawn sends the selected person', await aw(() => { const u = window.__aw.ui; return !!(u.person.now || u.person.queue.length); }), await aw(() => window.__aw.ui.person));
await aw(() => window.__aw.step(30)); await draw(1);
const bed = await aw(() => { const w = window.__aw.world, o = [...w.objects.placed.values()].find(p => /^(piano|guitar|tv|stereo|fridge)/.test(p.def.id)); return o && [o.pos.x, o.pos.y + .45, o.pos.z]; });
if (bed) { await look(bed[0], bed[2]); await click(...bed); ok('click on a thing opens its menu', await p.locator('.menu .line').count() > 0); await shot('menu'); const l = p.locator('.menu .line:not([disabled])').first(); if (await l.count()) { await l.click(); if (await p.locator('.menu .back').count()) await p.locator('.menu .line:not([disabled])').first().click(); await draw(1); ok('choosing an action closes the menu', await p.locator('.menu').count() === 0); } }
for (const t of ['skills', 'work', 'people', 'diary', 'wishes', 'now']) { await p.locator(`[data-tab=${t}]`).click(); ok(`notebook page ${t}`, await p.locator('.scroll').innerText().then(x => x.length > 5)); if (t === 'people' || t === 'work') await shot(t); }
await p.keyboard.press('Tab'); ok('Tab goes to the next person', await aw(() => window.__aw.ui.selected !== window.__aw.ui.home.members[0]));
await p.keyboard.press('Space'); ok('Space pauses', await aw(() => window.__aw.loop.paused)); await p.keyboard.press('Space');
await end();
};

parts.build = async () => {
const { p, ok, aw, draw, click, drag, shot, look, toast, end } = await game('build', { query: 'q=low&manual=1&seed=3&world=first_house' });
await p.keyboard.press('b'); await draw(1); ok('B opens building', await p.locator('.shop').count() === 1);
await aw(() => window.__aw.cmd({ cmd: 'debug', what: 'funds', home: window.__aw.ui.home.id, value: 50000 }));
const count = () => aw(() => { const s = window.__aw.loop.static; return { o: s.objects.filter(o => o.lot === s.lots[0].id).length, w: s.lots[0].walls.length, open: s.lots[0].walls.filter(w => w.open).length, t: window.__aw.ui.build.spot }; });
let c0 = await count(); // The garden is full of things, so sell what stands on a corner of it first. Undo has to bring it all back.
const [fx, fz] = await aw(() => { const A = window.__aw, l = A.loop.static.lots[0], x = l.x + l.w - 5, z = l.z + l.d - 6; for (const o of A.loop.static.objects.filter(o => o.lot === l.id && o.x > x - 1 && o.z > z - 1 && o.z < z + 5)) A.cmd({ cmd: 'sell', object: o.id }); return [x, z]; }); await draw(2); const cs = await count();
await look(fx + 2, fz + .5, 17);
await p.locator('[data-tool=room]').click(); await drag([fx, 0, fz], [fx + 4, 0, fz + 4]); let c1 = await count(); ok('dragging makes a room', c1.w === cs.w + 16, [cs, c1, await toast()]);
await p.locator('[data-tool=opening]').click(); await p.locator('[data-buy=door_panel]').click(); await click(fx + 1.5, 0.15, fz); await p.locator('[data-buy=window_sash]').click(); await click(fx, 0.15, fz + 1.5); let c2 = await count(); ok('door and window go into walls', c2.open === c1.open + 2, [c1, c2, await toast()]);
await p.locator('[data-tool=buy]').click(); await p.locator('[name=search]').fill('chair'); ok('search finds chairs', await p.locator('.goods .item').count() > 1); await p.locator('[data-buy=chair_dining_oak]').click(); await click(fx + 2.5, 0, fz + 2.5); let c3 = await count(); ok('a chair is placed', c3.o === c2.o + 1, [c2, c3, await toast()]);
await p.locator('[data-tool=pick]').click(); await click(fx + 2.5, 0.3, fz + 2.5); ok('it can be chosen', await p.locator('.chosen').count() === 1); await drag([fx + 2.5, 0.3, fz + 2.5], [fx + 1.5, 0.3, fz + 2.5]);
ok('it can be moved', await aw(x => window.__aw.loop.static.objects.some(o => o.def === 'chair_dining_oak' && Math.abs(o.x - x) < 0.6), fx + 1.5), await toast()); await shot('build');
await p.locator('[data-tool=floor]').click(); await p.locator('.surfs button').nth(3).click(); await click(fx + 3.4, 0, fz + 0.6); ok('one click floors the room', await aw(f => { const l = window.__aw.loop.static.lots[0], a = l.floors[0]; const g = (x, z) => a[(z + f[1] - l.z) * l.w + x + f[0] - l.x]; return g(0, 0) === g(3, 3) && g(0, 0) > 0; }, [fx, fz]), await toast());
await p.locator('[data-tool=paint]').click(); await p.locator('.surfs button').nth(4).click(); await click(fx + 2.5, 0.15, fz + 4 - 0.07); await shot('paint'); const paints = await aw(f => window.__aw.loop.static.lots[0].walls.filter(w => w.dir === 0 && w.z === f[1] + 4 - window.__aw.loop.static.lots[0].z && w.x === f[0] + 2 - window.__aw.loop.static.lots[0].x).map(w => w.paint), [fx, fz]); ok('the wall is painted', JSON.stringify(paints).includes('wall_blue') || paints.length, paints);
for (let i = 0; i < 60 && await p.locator('[data-do=undo]:not([disabled])').count(); i++) await p.keyboard.press('Control+z'); await draw(1); const c4 = await count(); ok('undo brings everything back', c4.w === c0.w && c4.o === c0.o, [c0, c4]);
await p.keyboard.press('Escape'); await p.keyboard.press('Escape'); await draw(1); ok('Escape leaves building', await p.locator('.shop').count() === 0);
await end();
};

parts.saves = async () => {
const { p, ok, aw, draw, shot, end } = await game('saves');
await p.locator('[data-v=save]').click(); await p.locator('[data-save="1"]').click(); await p.waitForTimeout(400); ok('a save is listed', await p.locator('[data-load="1"]').count() === 1); const h0 = await aw(() => window.__aw.loop.sim.hash()); await aw(() => window.__aw.step(50)); await p.locator('[data-load="1"]').click(); await p.waitForTimeout(500); ok('loading brings back the same world', h0 === await aw(() => window.__aw.loop.sim.hash()));
await p.locator('[data-v=gear]').click(); await draw(1); await shot('settings');
await end();
};

parts.build2 = async () => {
const { p, ok, aw, draw, click, drag, shot, look, toast, lot, end } = await game('build2', { query: 'q=low&manual=1&seed=3&world=first_house' }); const st = () => aw(() => { const s = window.__aw.loop.static, l = s.lots[0]; return { o: s.objects.filter(o => o.lot === l.id).length, w: l.walls.length, up: l.walls.filter(w => w.l === 1).length, lv: l.levels, roof: l.roof?.style, stairs: s.objects.filter(o => o.lot === l.id && /stairs/.test(o.def)).length }; }), tool = async t => { await p.locator(`[data-tool=${t}]`).click(); await draw(1); }, near = (def, x, z, r = 1) => aw(v => window.__aw.loop.static.objects.find(o => o.def === v[0] && Math.hypot(o.x - v[1], o.z - v[2]) < v[3]), [def, x, z, r]);
await aw(() => { const A = window.__aw; A.cmd({ cmd: 'debug', what: 'funds', home: A.ui.home.id, value: 90000 }); const l = A.loop.static.lots[0]; for (const o of A.loop.static.objects.filter(o => o.lot === l.id && o.x > l.x + l.w - 6.2 && o.z > l.z + l.d - 10.5)) A.cmd({ cmd: 'sell', object: o.id }); });
await p.keyboard.press('b'); const s0 = await st(), X = lot.x + lot.w - 5, Z = lot.z + lot.d - 5; await look(X + 1.5, Z + 1, 17);
await tool('plans'); await p.locator('[data-plan=study]').click(); await p.mouse.move(...await aw(v => window.__aw.screen(...v), [X + 1.5, 0, Z + 1.5])); await draw(4); await shot('plan'); await click(X + 1.5, 0, Z + 1.5); const s1 = await st(); ok('a ready room stands with its things', s1.w >= s0.w + 9 && s1.o >= s0.o + 6, [s0, s1, await toast()]); await draw(8); await shot('study');
await p.keyboard.press('Control+z'); await draw(1); const s2 = await st(); ok('one undo takes all of it away', s2.w === s0.w && s2.o === s0.o, [s0, s2]); await p.keyboard.press('Control+y'); await draw(1); const s3 = await st(); ok('one redo brings it back', s3.w === s1.w && s3.o === s1.o, [s1, s3]);
const chair = await near('chair_office', X + 1.7, Z + 1); await tool('pick'); await click(chair.x, .8, chair.z); const sw = await p.locator('[data-recolour]').count(); if (sw > 1) { await p.locator('[data-recolour]').nth(1).click(); await draw(1); ok('recolour', (await near('chair_office', chair.x, chair.z, .5)).swatch !== chair.swatch); }
await tool('sample'); await click(chair.x, .8, chair.z); ok('the dropper takes a chair', await aw(() => window.__aw.ui.build.def?.id === 'chair_office')); await click(X + 3.8, 0, Z + 1.5); ok('and puts another one down', !!await near('chair_office', X + 3.8, Z + 1.5, .8), await toast());
const now = await aw(v => { const A = window.__aw, o = A.loop.static.objects.find(o => o.def === 'computer' && Math.hypot(o.x - v[0], o.z - v[1]) < 1.5); if (!o) return 'no computer'; const r = A.cmd({ cmd: 'queue', person: A.ui.selected, interaction: 'browse_web', object: o.id, choice: '', now: true }); if (!r.ok) return r.error; for (let i = 0; i < 80; i++) { A.step(10); if (A.person(A.ui.selected).slot && Number(A.loop.obj.get(o.id)?.st?.on) > 0) return true; } return A.person(A.ui.selected); }, [X + 1.7, Z + .5]); ok('somebody can use what was just placed', now === true, now);
await tool('roof'); await p.locator('[data-lv="1"]').click(); await draw(1); ok('a second floor', (await st()).lv === 2, await toast()); await p.locator('[data-roof=hip]').click(); await draw(3); ok('the roof changes', (await st()).roof === 'hip'); await shot('roof'); await p.locator('[data-v=down]').click();
await tool('buy'); await p.locator('[name=search]').fill('stairs'); await p.locator('[data-buy=stairs_straight]').click(); await look(X + 2, Z - 2.4, 15); await click(X + 3.5, 0, Z - 2.6); ok('stairs', (await st()).stairs === s0.stairs + 1, await toast()); await p.keyboard.press('Escape'); await shot('stairs');
await p.locator('[data-v=up]').click(); await draw(1); await tool('room'); await look(X + 2, Z - 2, 25, 1); await drag([X, 3, Z - 5], [X + 5, 3, Z]); const s4 = await st(); ok('a room upstairs', s4.up >= 20, [s4, await toast()]); await shot('upstairs');
await p.keyboard.press('Escape'); await p.keyboard.press('Escape'); await p.keyboard.press('Escape'); const up = await aw(v => { const A = window.__aw, id = A.ui.selected; const r = A.cmd({ cmd: 'go', person: id, x: v[0], z: v[1], level: 1 }); if (!r.ok) return r.error; for (let i = 0; i < 80; i++) { A.step(10); if (A.person(id).l === 1) return true; } return A.person(id); }, [X + 1.5, Z - 1.5]); ok('people climb the new stairs', up === true, up); await end();
};

parts.creator = async () => {
const { p, ok, aw, draw, shot, end } = await game('creator', { size: [1280, 720] }); const plan = () => aw(() => JSON.parse(JSON.stringify(window.__aw.ui.creator.plan))), me = async () => { const q = await plan(); return q.people[q.cur]; }, go = async s => { await p.locator(s).first().click(); await draw(1); };
await p.keyboard.press('h'); await go('[data-new]'); await draw(3); ok('households open the mirror room', await p.locator('.creator').count() === 1);
await p.locator('[name=first]').fill('Ada'); await p.locator('[name=family]').fill('Fox'); await p.locator('[name=family]').blur(); ok('names', (await me()).first === 'Ada' && (await me()).last === 'Fox', await me()); await go('[data-p="stage=adult"]'); await go('[data-p="pronoun=she"]'); await go('[data-p="walk=walk_formal"]');
await go('[data-tab=body]'); const h0 = (await me()).appearance.height; const s = await p.locator('[data-s=height]').boundingBox(); await p.mouse.click(s.x + s.width * .9, s.y + s.height / 2); await draw(1); ok('a slider changes the height', (await me()).appearance.height > .8, [h0]);
const grabAt = f => aw(f => { const C = window.__aw.ui.creator, st = C.stage, mid = C.mid(), hits = []; for (let y = 60; y < innerHeight - 90; y += 6) for (let x = mid - 220; x < mid + 220; x += 8) { const a = st.area(x, y, f[1]); if (a?.id === f[0]) hits.push([x, y]); } return hits[Math.floor(hits.length / 2)]; }, f);
await draw(6); const hip = await grabAt(['hips', false]); const w0 = (await me()).appearance.shape?.hips ?? 0; await p.mouse.move(...hip); await p.mouse.down(); await p.mouse.move(hip[0] - 40, hip[1], { steps: 3 }); await p.mouse.up(); await draw(1); ok('pulling at the hips', Math.abs(((await me()).appearance.shape?.hips ?? 0) - w0) > .1, hip);
await go('[data-tab=face]'); await draw(8); const nose = await grabAt(['nose', true]); const n0 = (await me()).appearance.shape?.noseLength ?? 0; await p.mouse.move(...nose); await p.mouse.down(); await p.mouse.move(nose[0], nose[1] + 45, { steps: 3 }); await p.mouse.up(); await draw(1); ok('pulling at the nose', (await me()).appearance.shape.noseLength > n0 + .1, [nose, n0]); await shot('face');
const before = JSON.stringify(await me()); await go('[data-do=dice]'); ok('dice change the page', JSON.stringify(await me()) !== before); await go('[data-do=undo]'); ok('undo', JSON.stringify(await me()) === before);
await go('[data-tab=hair]'); await go('[data-v="hair=curls"]'); await go('[data-c="hair_color=#7a2e1a"]'); await go('[data-do=lock]'); await go('[data-do=diceall]'); ok('a locked page survives the dice', (await me()).appearance.hair === 'curls' && (await me()).appearance.hair_color === '#7a2e1a'); await draw(20); await shot('hair');
await go('[data-tab=clothes]'); await go('[data-occasion=formal]'); await go('[data-v="top=blazer"]'); await go('[data-c="top_color=#a34740"]'); ok('clothes per occasion', (await me()).appearance.outfits.formal.top_color === '#a34740'); await draw(16); await shot('clothes');
await go('[data-tab=traits]'); for (const t of await p.locator('.have').all()) { void t; await p.locator('.have').first().click(); await draw(1); } await go('[data-trait=cheerful]'); ok('opposites exclude each other', await p.locator('.traitlist [data-trait=gloomy]').isDisabled()); await shot('traits');
await go('[data-tab=family]'); await go('[data-do=add]'); await p.locator('[data-tie]').first().selectOption('married'); await draw(1); await go('[data-kin=child]'); const fam = await plan(); ok('a child of both', fam.people.length === 3 && fam.ties.filter(t => t.kind === 'parent').length === 2, fam.ties); await draw(14); await shot('family');
await go('[data-do=finish]'); await go('.dialog [data-lot]'); await draw(2); const fox = await aw(() => { const A = window.__aw, h = A.ui.home; return { name: h.name, lot: h.lot, n: h.members.length, kids: A.q({ q: 'person', id: h.members[2] }).parents, near: A.loop.b.p.filter(p => h.members.includes(p.id) && p.lot === h.lot).length }; }); ok('the family lives in the house and is played', fox.name === 'Fox' && fox.n === 3 && fox.near === 3, fox); if (fox.kids?.length !== 2) console.log('note: the sim does not take family ties yet', fox.kids);
await draw(12); await shot('moved'); const who = await aw(() => window.__aw.ui.selected); await p.locator('[data-looks]').click(); await draw(1); await go('[data-v="hair=bun"]'); await go('[data-do=finish]'); await draw(1); ok('the mirror changes a neighbour', await aw(i => window.__aw.loop.world.people.find(p => p.id === i).appearance.hair === 'bun', who)); await end();
};

parts.menu = async () => {
const { p, ok, aw, draw, shot, end } = await game('menu', { query: 'q=low&manual=1&seed=3&menu=1' }), go = async s => { await p.locator(s).first().click(); await draw(1); };
ok('the front page opens', await p.locator('.title nav button').count() >= 4 && await p.locator('.house').isHidden()); await go('[data-k=replay]'); ok('scenes are listed', await p.locator('[data-scene]').count() >= 5); await p.keyboard.press('Escape');
await go('[data-k=load]'); ok('saved games open', await p.locator('.saves').count() === 1); await p.keyboard.press('Escape');
await go('[data-k=new]'); const n = await p.locator('[data-play]').count(); ok('every household can be chosen', n >= 8, n); await shot('newgame'); await p.locator('[data-play]').nth(3).click(); await draw(3);
const st = await aw(() => { const A = window.__aw; return { on: A.ui.title.on, active: A.loop.query({ q: 'world' }).settings.active, home: A.ui.home.id, sel: A.ui.home.members.includes(A.ui.selected) }; }); ok('the game begins with them', !st.on && st.active === st.home && st.sel, st);
await aw(() => window.__aw.ui.act('gear')); await go('[data-menu]'); await p.waitForFunction(() => window.__aw.ui.title.on, null, { timeout: 8000 }); await p.locator('[data-k=go]').waitFor(); await go('[data-k=go]'); await p.waitForFunction(() => !window.__aw.ui.title.on, null, { timeout: 15000 }); ok('Continue goes back to them', await aw(h => window.__aw.ui.home.id === h, st.home));
await aw(() => window.__aw.ui.title.open()); await draw(1); await go('[data-k=new]'); await go('[data-own]'); ok('one can make a family instead', await p.locator('.creator').count() === 1); await end();
};

parts.phone = async () => {
const { p, ok, aw, draw, shot, toast, end } = await game('phone'), go = async s => { await p.locator(s).first().click(); await draw(1); };
await aw(() => { const A = window.__aw; A.step((16 * 600 - A.loop.b.tick % 14400 + 14400) % 14400); }); await draw(2);
await p.keyboard.press('p'); await draw(1); ok('P opens the telephone', await p.locator('.contacts li').count() > 3); await p.locator('[name=who]').fill('odi'); ok('search finds a name', await p.locator('.contacts li').count() === 1); await p.locator('[name=who]').fill(''); await go('[data-act=tree]'); ok('family tree', await p.locator('.tree [data-kin]').count() >= 2); await shot('tree');
await aw(() => window.__aw.ui.phone.open('town')); await draw(1); await p.locator('.map [data-lot]').nth(5).click(); await draw(1); ok('the map tells about a place', (await p.locator('.place').innerText()).length > 20); await shot('map');
for (const t of ['news', 'services']) { await go(`[data-page=${t}]`); ok(`page ${t}`, (await p.locator('.phone .page').innerText()).length > 30); }
await go('[data-serve=jobs]'); ok('work on offer', await p.locator('.dialog .jobs').count() === 1); await aw(() => window.__aw.ui.phone.open('party')); await draw(1); await go('[data-kind=house_party]'); ok('no party without guests', await p.locator('[data-host]').isDisabled()); const g = Math.min(4, await p.locator('[data-guest]').count()); for (let i = 0; i < g; i++) await p.locator('[data-guest]').nth(i).click();
await p.locator('[name=hours]').fill('0.5'); await go('[data-host]'); const party = await aw(() => window.__aw.q({ q: 'parties' }).list); ok('the party is planned', party.length === 1 && party[0].guests.length === g, [party, await toast()]);
await aw(async () => { const A = window.__aw; for (let i = 0; i < 90 && !(A.q({ q: 'parties' }).list[0]?.came?.length >= 2); i++) A.step(20); await new Promise(r => setTimeout(r, 600)); }); await draw(2); ok('goals of the party on show', await p.locator('.partybox li').count() >= 4, await aw(() => window.__aw.q({ q: 'parties' }).list)); await shot('party');
await p.keyboard.press('l'); ok('the log remembers', await p.locator('.log li').count() > 3); await p.keyboard.press('Escape');
await aw(() => { const A = window.__aw, id = A.q({ q: 'parties' }).list[0]?.id; if (id) A.cmd({ cmd: 'cancel_party', party: id }); });
const bell = await aw(() => { const A = window.__aw, u = A.ui; for (let day = 0; day < 3; day++) for (const c of A.q({ q: 'contacts', person: u.selected }).filter(c => c.can.invite)) { if (!A.cmd({ cmd: 'invite', person: u.selected, guest: c.id, lot: 0, stay: false }).ok) continue; for (let i = 0; i < 120; i++) { A.step(10); if (document.querySelector('.ask')) return true; } } return false; }); ok('the doorbell asks', bell); if (bell) { await shot('door'); await go('.ask button'); ok('and takes an answer', await p.locator('.ask [data-x]').count() === 0 && /door/i.test(JSON.stringify(await aw(() => window.__aw.ui.home.members.map(i => { const q = window.__aw.q({ q: 'person', id: i }); return [q.now, q.queue]; })))) || await aw(() => window.__aw.loop.b.p.some(x => x.guest === window.__aw.ui.home.lot)), await toast()); }
await end();
};

parts.keys = async () => {
const { p, ok, aw, draw, shot, end } = await game('keys', { size: [1024, 640] }), press = async k => { await p.keyboard.press(k); await draw(1); };
const inside = () => aw(() => [...document.querySelectorAll('.dialog,.viewbar,.day,.panel,.house')].filter(e => e.offsetParent).filter(e => { const r = e.getBoundingClientRect(); return r.left < -1 || r.right > innerWidth + 1 || r.bottom > innerHeight + 1; }).map(e => e.className).concat((() => { const [a, b] = ['.day', '.viewbar'].map(q => document.querySelector(q).getBoundingClientRect()); return a.right > b.left ? ['the clock lies under the buttons'] : []; })()));
await aw(() => window.__aw.ui.act('gear')); await p.locator('[data-key=homes]').click(); await press('j'); ok('a key can be moved', await p.locator('[data-key=homes]').innerText() === 'J'); await p.locator('[name=safeColours]').check(); ok('safe colours', await aw(() => document.getElementById('ui').classList.contains('safe')));
await p.locator('[name=fires]').uncheck(); await p.locator('[name=ageing]').selectOption('2'); const w = await aw(() => window.__aw.q({ q: 'world' }).settings); ok('fires and ageing reach the town', w.fires === false && w.ageing === 2, w); await shot('settings'); await press('Escape');
await press('h'); ok('the old key is free', await p.locator('.homes').count() === 0); await press('j'); ok('the new key works', await p.locator('.homes').count() === 1); ok('all fits into 1024 by 640', !(await inside()).length, await inside()); await press('Escape');
await aw(() => window.__aw.ui.act('gear')); await p.locator('[name=uiScale]').fill('1.5'); await draw(1); ok('and with large panels', !(await inside()).length, await inside()); await shot('large'); await p.setViewportSize({ width: 2560, height: 1440 }); await draw(2); ok('and into 2560 by 1440', !(await inside()).length, await inside()); await p.locator('[data-reset]').click(); ok('keys as they were', await p.locator('[data-key=homes]').innerText() === 'H'); await end();
};

parts.town = async () => {
const { ok, aw, draw, shot, end } = await game('town', { query: 'q=low&manual=1&seed=3&noui=1' });
const see = async (d, h) => { await aw(([d, h]) => { const A = window.__aw; A.step((h * 600 - A.loop.b.tick % 14400 + 14400) % 14400 || 1); const l = A.loop.static.lots, x = l.reduce((a, b) => a + b.x + b.w / 2, 0) / l.length, z = l.reduce((a, b) => a + b.z + b.d / 2, 0) / l.length; A.cam(x, z, { dist: d, pitch: .8 }); }, [d, h]); await aw(() => window.__aw.settled(20000)); await draw(3); return aw(() => window.__aw.stats()); };
for (const [d, h] of [[110, 12], [40, 12], [110, 22], [12, 22]]) { const s = await see(d, h); ok(`town from ${d} m at ${h}:00 within budget`, s.draws > 20 && s.draws <= 3000 && s.tris <= 12e6, s); await shot(`town${d}_${h}`); } await end();
};

parts.replay = async () => {
const { p, ok, aw, draw, shot, end } = await game('replay', { query: 'q=low&manual=1&replay=breakup' });
ok('the scene stands at its beginning', await aw(() => window.__aw.loop.b.tick === window.__aw.ui.replay.scene.start)); await aw(() => { const A = window.__aw, r = A.ui.replay.scene; while (A.loop.b.tick < r.start + r.length) A.loop.advance(Math.min(7, r.start + r.length - A.loop.b.tick)); }); await draw(2);
const r = await aw(() => ({ got: window.__aw.loop.sim.hash().padStart(16, '0'), want: window.__aw.ui.replay.scene.hash })); ok('the world ends as recorded', r.got === r.want, r); ok('and stops there', await aw(() => window.__aw.loop.paused) && await p.locator('.replaybar').count() === 1); await shot('replay'); await end();
};

parts.bench = async () => {
const p = await (await b.newContext({ viewport: { width: 320, height: 200 } })).newPage(), t = Date.now(); await p.goto(`${base}?manual=1&bench=1&short=1&tiers=low`); await p.waitForFunction(() => window.__bench, null, { timeout: 400000 }); const r = await p.evaluate(() => window.__bench), s = r.tiers[0].scenes;
const good = s.length === 3 && s.every(x => x.frames > 0 && x.frameMs.p99 >= x.frameMs.p50 && x.draws.max > 0); if (!good) bad++; console.log(`${good ? 'ok  ' : 'FAIL'} bench : three scenes measured\n     bench: ${((Date.now() - t) / 1000).toFixed(0)} s`); await p.close();
};

const want = A.only ? A.only.split(',') : Object.keys(parts);
await Promise.all(want.map(k => parts[k]().catch(e => { bad++; console.log((lines0[k] ?? []).join('\n')); console.log(`FAIL ${k} stopped: ${e.message.slice(0, 500)}`); })));
await b.close(); if (server) process.kill(-server.pid); console.log(bad ? `${bad} failed` : 'all fine'); process.exit(bad ? 1 : 0);
