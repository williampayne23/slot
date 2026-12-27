/* Gym Climb on a handheld: the page's screens redrawn for a 720x480 panel and a controller.
   The left 440 pixels are the page, laid out as ui.js lays it out; the right 280 are what the
   page shows as a sheet. Rules and battles are logic.js and the simulator, unchanged; art comes
   from rom.js and art.js. Drawing and buttons come from the `slot` object. */
(function () {
'use strict';
const BTN = { B: 1, Y: 2, SELECT: 4, START: 8, UP: 16, DOWN: 32, LEFT: 64, RIGHT: 128, A: 256, X: 512, L: 1024, R: 2048 };
const K = 1.5, PW = 480, SW = 400, SCREEN_H = 320, BAR = 50;
const C = { bg: 0x14182b, panel: 0x1f2540, panel2: 0x1a1f37, deep: 0x0e1120, line: 0x4a5280, text: 0xf3ecd8, dim: 0xa9b0cc, soft: 0xd5d9ea, gold: 0xf2b84b, good: 0x4fc3b0, bad: 0xff8f7a, ink: 0x14182b, cream: 0xf4f1e4, navy: 0x1d2340, slate: 0x4c537a, black: 0x0b0e1a, rust: 0xb5412c, shade: 0x9c6f1f };
const TCH = { Normal: '#c9c6b5', Fire: '#f07a52', Water: '#6aa6ea', Electric: '#ecc93f', Grass: '#74c46e', Ice: '#8ad4e8', Fighting: '#cf8f6f', Poison: '#b98fdb', Ground: '#d9b36c', Flying: '#a9c0f5', Psychic: '#ef8cb3', Bug: '#b3c94a', Rock: '#c2a878', Ghost: '#a895c9', Dragon: '#9b8cf5', Dark: '#a39a96', Steel: '#b2bbc9' };
const hexn = h => parseInt(h.slice(1), 16);
const TC = {}; Object.keys(TCH).forEach(k => { TC[k] = hexn(TCH[k]); });
const BADGE = { tidewater: 'Water', scrapyard: 'Steel', pockets: 'Normal', soloace: 'Dark', menagerie: 'Grass', scholars: 'Psychic' };
const KIND = { egg: ['Egg', '#f3e3b0'], mon: ['Team member', '#8fd9c9'], evo: ['Evolution', '#c9a0f5'], move: ['Move', '#d9c9a3'], item: ['Held item', '#d9c9a3'], train: ['Training', '#b2bbc9'], vitamin: ['Vitamin', '#f5c2d6'] };

const ui = { root: '', sheet: null, toast: '', toastUntil: 0, starter: 'tidewater', mode: 'standard', gymType: '', gens: [1, 2, 3], gymName: 'My Gym', trainerPic: 0, moveSel: 1, play: null, dirty: true, hold: 0, rolls: {} };

// art.js draws on a canvas. This is as much of one as it uses, kept as plain pixels.
if (!globalThis.document) globalThis.document = { createElement: () => ({ width: 0, height: 0, px: null, getContext() { const cv = this; return { fillStyle: '#000000', fillRect(x, y, w, h) { if (!cv.px) cv.px = new Uint8ClampedArray(cv.width * cv.height * 4); const n = hexn(this.fillStyle); for (let j = y; j < y + h; j++) for (let i = x; i < x + w; i++) { const p = (j * cv.width + i) * 4; cv.px[p] = n >> 16; cv.px[p + 1] = n >> 8 & 255; cv.px[p + 2] = n & 255; cv.px[p + 3] = 255; } } }; }, toDataURL: () => '' }) };

// ---------- drawing ----------
let OX = 0, OY = 0, Z = null;
const sc = v => Math.round(v * K);
const rect = (x, y, w, h, c, r, a) => { const x0 = sc(OX + x), y0 = sc(OY + y); slot.rect(x0, y0, sc(OX + x + w) - x0, sc(OY + y + h) - y0, c, sc(r || 0), a === undefined ? 1 : a); };
const stroke = (x, y, w, h, c, r, t) => { const x0 = sc(OX + x), y0 = sc(OY + y); slot.stroke(x0, y0, sc(OX + x + w) - x0, sc(OY + y + h) - y0, c, sc(r || 0), Math.max(1, sc(t || 1))); };
const clipTo = (x, y, w, h) => slot.clip(sc(x), sc(y), sc(x + w) - sc(x), sc(y + h) - sc(y));
const img = (buf, w, h, x, y, size, flip) => slot.blit(buf, w, h, sc(OX + x), sc(OY + y), (flip ? -1 : 1) * sc(size), sc(size));
const SUBS = { px: [['…', '...'], ['½', '1/2'], ['✦ ', ''], ['✦', ''], ['→', '>'], ['×', 'x'], ['★ ', '']], sans: [['→', '›'], ['✦ ', ''], ['✦', ''], ['★ ', '']] };
const clean = (s, f) => { s = String(s); if (!/[…½✦→×★]/.test(s)) return s; for (const p of SUBS[f.slice(0, 2) === 'px' ? 'px' : 'sans']) s = s.split(p[0]).join(p[1]); return s; };
const widths = new Map();
function tw(s, f, z, sp) { const k = f + z + '|' + (sp || 0) + '|' + s; let w = widths.get(k); if (w === undefined) { w = slot.textWidth(clean(s, f), f, sc(z), (sp || 0) * K) / K; widths.set(k, w); } return w; }
const text = (s, x, y, c, f, z, sp) => slot.text(clean(s, f), sc(OX + x), sc(OY + y), c, f, sc(z), (sp || 0) * K) / K;
const textR = (s, xr, y, c, f, z, sp) => text(s, xr - tw(String(s), f, z, sp), y, c, f, z, sp);
const textC = (s, xc, y, c, f, z, sp) => text(s, xc - tw(String(s), f, z, sp) / 2, y, c, f, z, sp);
// Silkscreen, as the page's .px: capitals, slightly spaced.
const px = (s, x, y, c, z, bold) => text(String(s).toUpperCase(), x, y, c, bold ? 'pxb' : 'px', z, 0);
const pxR = (s, xr, y, c, z, bold) => px(s, xr - pxw(s, z, bold), y, c, z, bold);
const pxC = (s, xc, y, c, z, bold) => px(s, xc - pxw(s, z, bold) / 2, y, c, z, bold);
const pxw = (s, z, bold) => tw(String(s).toUpperCase(), bold ? 'pxb' : 'px', z, 0);
function fit(s, w, f, z) { s = String(s); if (tw(s, f, z) <= w) return s; while (s.length > 1 && tw(s + '…', f, z) > w) s = s.slice(0, -1); return s + '…'; }
const fitpx = (s, w, z, bold) => fit(String(s).toUpperCase(), w, bold ? 'pxb' : 'px', z);
const wraps = new Map();
function wrap(s, w, f, z) {
  const k = f + z + '|' + w + '|' + s; let out = wraps.get(k); if (out) return out;
  out = []; let line = '';
  for (const word of String(s).split(/\s+/)) { const next = line ? line + ' ' + word : word; if (line && tw(next, f, z) > w) { out.push(line); line = word; } else line = next; }
  if (line) out.push(line);
  wraps.set(k, out); return out;
}
// A paragraph; returns its height. `max` cuts it to that many lines.
function para(s, x, y, w, c, f, z, max) {
  let lines = wrap(s, w, f, z); const lh = Math.round(z * 1.38);
  if (max && lines.length > max) { lines = lines.slice(0, max); lines[max - 1] = fit(lines[max - 1] + ' …', w, f, z); }
  lines.forEach((l, i) => text(l, x, y + i * lh, c, f, z));
  return lines.length * lh;
}
const paraH = (s, w, f, z, max) => Math.min(max || 99, wrap(s, w, f, z).length) * Math.round(z * 1.38);
const seen = (y, h) => { const sy = OY + y; return sy + h > Z.top && sy < Z.top + Z.viewH; };
function shadowBox(x, y, w, h, fill, r, edge, t, sx, sy) { rect(x + sx, y + sy, w, h, C.black, r); rect(x, y, w, h, edge, r); rect(x + t, y + t, w - 2 * t, h - 2 * t, fill, Math.max(0, r - t)); }
function dotted(x, y, w, c) { for (let i = 0; i < w; i += 4) rect(x + i, y, 2, 2, c); }
function ring(x, y, w, h, r) { stroke(x - 3, y - 3, w + 6, h + 6, C.gold, (r || 0) + 3, 3); }
function chip(label, colour, x, y, small) { const z = small ? 10 : 11, w = tw(label, 'sansb', z) + (small ? 12 : 14), h = small ? 15 : 18; rect(x, y, w, h, colour, h / 2); text(label, x + (small ? 6 : 7), y + (small ? 1 : 2), C.ink, 'sansb', z); return w; }
function chips(types, x, y, small) { let at = x; (types || []).forEach(t => { at += chip(t, TC[t] || 0xcccccc, at, y, small) + 4; }); return at - x; }

// ---------- art ----------
const pics = {};
function romPixels(id, kind, shiny) { const key = id + '|' + kind + (shiny ? '|s' : ''); if (!(key in pics)) { const p = Rom.loaded ? Rom.pixels(id, kind, !!shiny) : null; pics[key] = p ? { w: p.w, h: p.h, buf: p.data.buffer } : null; } return pics[key]; }
const blitc = (c, x, y, size, flip) => { if (c && c.px) img(c.px.buffer, c.width, c.height, x, y, size, flip); };
function icon(name, colour, x, y, size) { blitc(Art.iconCanvas(name, colour), x, y, size || 32); }
// A creature: its sprite from the cartridge, or the page's tinted placeholder.
function mon(id, kind, shiny, x, y, size) {
  const want = kind === 'back' ? 'back' : size <= 32 ? 'icon' : 'front', p = romPixels(id, want, shiny);
  if (p) { img(p.buf, p.w, p.h, x, y, size); return; }
  const s = G.sp(id); blitc(Art.blobCanvas(TCH[s.types[0]] || '#cccccc', s.types[1] ? TCH[s.types[1]] : '', kind === 'back'), x, y, size);
}
function egg(x, y, size) { const p = romPixels('egg', 'icon'); if (p) img(p.buf, p.w, p.h, x, y, size); else icon('egg', '#f3e3b0', x, y, size); }
function trainer(i, x, y, size) {
  const n = Rom.loaded ? Rom.trainerCount() : 0, key = 'trainer|' + i;
  if (n && !(key in pics)) { const p = Rom.trainerPixels(i % n); pics[key] = p ? { w: p.w, h: p.h, buf: p.data.buffer } : null; }
  const p = n ? pics[key] : null;
  if (p) img(p.buf, p.w, p.h, x, y, size); else blitc(Art.trainerCanvas(), x, y, size);
}

// ---------- words, as ui.js has them ----------
const num = n => String(Math.round(n)).replace(/\B(?=(\d{3})+$)/g, ',');
const evoText = id => { const d = G.evoDepth(id); return d === 0 ? 'Fully evolved' : d === 1 ? 'Can evolve' : 'Can evolve twice'; };
const movePower = id => { const m = G.moveInfo(id); return (m.cat === 'Status' ? 'Status' : (m.cat === 'Physical' ? 'Physical' : 'Special') + ' ' + (m.power || 'varies')) + (m.acc ? ' · ' + m.acc + '%' : ''); };
function offerWords(o) {
  let name, desc, band = KIND[o.kind][1], label = KIND[o.kind][0];
  if (o.kind === 'mon') { const s = G.sp(o.mon.sp); name = (o.mon.shiny ? '✦ ' : '') + s.name; if (o.mon.shiny) { band = '#ffe27a'; label = 'Shiny team member'; } desc = (o.guest ? 'Guest · ' : '') + (o.legend ? 'One of a kind' : evoText(o.mon.sp)) + ' · ' + s.types.join('/'); if (o.legend) { band = '#f2b84b'; label = o.mon.shiny ? 'Shiny legendary' : 'Legendary'; } }
  else if (o.kind === 'vitamin') { const V = G.VITAMINS[o.vit]; name = V.name; desc = 'Raises ' + V.label + ' for one team member'; }
  else if (o.kind === 'evo') { name = 'Evolve one stage'; desc = G.active().filter(m => G.evosNow(m).length).length + ' of yours can use it now'; }
  else if (o.kind === 'egg') { name = 'Mystery egg'; desc = 'Hatches in the box after your next battle'; }
  else if (o.kind === 'move') { const st = o.mtype === 'Status'; band = st ? '#d9c9a3' : TCH[o.mtype]; name = st ? 'Status move' : o.mtype + '-type move'; desc = G.active().filter(m => G.moveCandidates(m, o.mtype).length).length + ' of yours can learn one'; }
  else if (o.kind === 'item') { const it = G.itemInfo(o.item); name = it.name; desc = it.desc; }
  else { name = 'Training camp'; desc = 'One team member gains ' + G.TRAIN_LEVELS + ' levels'; }
  return { name, desc, band, label };
}
function offerIcon(o, x, y) {
  if (o.kind === 'mon') mon(o.mon.sp, 'icon', o.mon.shiny, x, y, 32);
  else if (o.kind === 'vitamin') icon('gem', '#f5c2d6', x, y);
  else if (o.kind === 'evo') icon('star', '#c9a0f5', x, y);
  else if (o.kind === 'egg') egg(x, y, 32);
  else if (o.kind === 'move') icon('disc', o.mtype === 'Status' ? '#d9c9a3' : TCH[o.mtype], x, y);
  else if (o.kind === 'item') icon('bag', '#d9c9a3', x, y);
  else icon('weights', '#b2bbc9', x, y);
}

// ---------- preferences, shared with the page's own ----------
function loadPrefs() {
  try {
    const p = JSON.parse(localStorage.getItem('gymclimb_prefs') || '{}');
    if (typeof p.gymName === 'string' && p.gymName.trim()) ui.gymName = p.gymName.slice(0, 18);
    if (Array.isArray(p.gens)) { const g = G.ALL_GENS.filter(x => p.gens.includes(x)); if (g.length) ui.gens = g; }
    ui.trainerPic = p.trainerPic | 0;
    if (G.GYM_TYPES.includes(p.gymType)) ui.gymType = p.gymType;
  } catch (e) { /* defaults */ }
}
function savePrefs() {
  let p = {}; try { p = JSON.parse(localStorage.getItem('gymclimb_prefs') || '{}') || {}; } catch (e) { p = {}; }
  Object.assign(p, { gymName: ui.gymName, gymType: ui.gymType, gens: ui.gens, trainerPic: ui.trainerPic });
  localStorage.setItem('gymclimb_prefs', JSON.stringify(p));
}
const saved = () => !!localStorage.getItem('gymclimb_run_v1');
function rolled(id) { const key = id + '|' + ui.gymType + '|' + ui.gens.join(''); if (!Array.isArray(ui.rolls[key])) ui.rolls[key] = G.rollTeam(id, ui.gens, ui.gymType); return ui.rolls[key]; }

// ---------- focus ----------
const page = { x: 0, top: 0, w: PW, h: SCREEN_H, scroll: 0, hots: [], focus: null, contentH: 0, active: true };
const side = { x: PW, top: 0, w: SW, h: SCREEN_H, scroll: 0, hots: [], focus: null, contentH: 0, active: false };
// Something the cursor can rest on. Returns whether it is under the cursor now.
function hot(id, x, y, w, h, act, o) { Z.hots.push(Object.assign({ id, x, y, w, h, act }, o || {})); return Z.focus === id && Z.active; }
const lit = id => Z.focus === id && Z.active;
function toast(msg) { if (!msg) return; ui.toast = String(msg); ui.toastUntil = Date.now() + 2600; ui.dirty = true; }
function open(sheet) { ui.sheet = sheet; side.focus = null; side.scroll = 0; ui.dirty = true; }
function close() { ui.sheet = (ui.sheet && ui.sheet.back) || null; side.focus = null; side.scroll = 0; ui.dirty = true; }
const shut = () => { ui.sheet = null; side.focus = null; side.scroll = 0; ui.dirty = true; };
const rootName = () => (!G.S ? 'title' : G.S.screen);
function move(z, dx, dy) {
  const f = z.hots.find(h => h.id === z.focus);
  if (!f) { if (z.hots.length) { z.focus = z.hots[0].id; z.snap = true; } else if (dy) z.scroll += dy * 60; return; }
  const cx = f.x + f.w / 2, cy = f.y + f.h / 2; let best = null, score = 1e9;
  for (const h of z.hots) {
    if (h === f) continue;
    const hx = h.x + h.w / 2, hy = h.y + h.h / 2, along = dx ? (hx - cx) * dx : (hy - cy) * dy;
    if (along < 1) continue;
    const gap = dx ? Math.max(0, Math.max(h.y, f.y) - Math.min(h.y + h.h, f.y + f.h)) : Math.max(0, Math.max(h.x, f.x) - Math.min(h.x + h.w, f.x + f.w));
    const off = dx ? Math.abs(hy - cy) : Math.abs(hx - cx), s = along + gap * 4 + off * 0.3;
    if (s < score) { score = s; best = h; }
  }
  if (best && dy && !best.fixed && !f.fixed) {
    const far = dy > 0 ? best.y - (z.scroll + z.viewH) : z.scroll - (best.y + best.h);
    if (far > 30) { z.scroll += dy * 80; z.snap = false; return; }
  }
  if (best) { z.focus = best.id; z.snap = true; if (best.fixed) z.scroll = 1e9; } else if (dy) { z.scroll += dy * 60; z.snap = false; }
}
// A screenful up or down, with the cursor on the first thing in the new view.
function turnPage(z, dir) {
  const s = Math.max(0, Math.min(Math.max(0, z.contentH - z.viewH), z.scroll + dir * (z.viewH - 60)));
  z.scroll = s; z.snap = false;
  const inView = z.hots.filter(h => !h.fixed && h.y >= s && h.y + h.h <= s + z.viewH);
  if (inView.length) z.focus = inView[0].id;
}
// Keeps the cursor on something, and that something on the screen. True when it had to change.
function settle(z, viewH) {
  let changed = false;
  if (z.hots.length && !z.hots.some(h => h.id === z.focus)) { z.focus = z.hots[0].id; changed = true; z.snap = true; }
  const max = Math.max(0, z.contentH - viewH); let s = z.scroll;
  const f = z.active ? z.hots.find(h => h.id === z.focus) : null;
  if (f && !f.fixed && z.snap !== false) {
    if (f === z.hots[0] && f.y < viewH - f.h - 12) s = Math.min(s, 0);
    if (f.y - 14 < s) s = f.y - 14;
    if (f.y + f.h + 14 > s + viewH) s = f.y + f.h + 14 - viewH;
  }
  s = Math.max(0, Math.min(max, s));
  if (s !== z.scroll) { z.scroll = s; changed = true; }
  return changed;
}

// ---------- shared pieces ----------
// The page's big gold button, fixed at the foot of the page.
function keyBar(id, label, act, off) {
  rect(0, SCREEN_H - BAR, PW, BAR, C.bg); rect(0, SCREEN_H - BAR, PW, 1, 0x262c4a);
  const x = 16, y = SCREEN_H - 43, w = PW - 32, h = 34, on = hot(id, x, 100000, w, h, act, { fixed: true });
  rect(x, y + 5, w, h, C.shade, 12); rect(x, y, w, h, C.ink, 12); rect(x + 2, y + 2, w - 4, h - 4, C.gold, 10, off ? 0.45 : 1);
  pxC(label, x + w / 2, y + 8, C.ink, 15, true);
  if (on) stroke(x - 3, y - 3, w + 6, h + 11, C.text, 15, 3);
}
// A button in the page's styles: plain, gold (outlined), danger, primary, cream, navy.
function button(id, label, x, y, w, h, style, act, o) {
  const off = o && o.off, on = hot(id, x, y, w, h, off ? () => toast(o.why || '') : act, o);
  const pxl = style === 'primary' || style === 'cream' || style === 'navy' || style === 'pxline';
  let fill = C.panel, edge = C.line, ink = C.text;
  if (style === 'gold') { fill = C.bg; edge = C.gold; ink = C.gold; }
  if (style === 'danger') { fill = C.bg; edge = C.bad; ink = C.bad; }
  if (style === 'primary') { fill = C.gold; edge = C.gold; ink = C.ink; }
  if (style === 'cream') { fill = C.cream; edge = C.navy; ink = C.navy; }
  if (style === 'navy') { fill = C.navy; edge = C.navy; ink = C.cream; }
  if (style === 'pxline') { fill = C.bg; edge = C.line; ink = C.text; }
  rect(x, y, w, h, edge, 10); rect(x + (style === 'cream' ? 2 : 1), y + (style === 'cream' ? 2 : 1), w - (style === 'cream' ? 4 : 2), h - (style === 'cream' ? 4 : 2), fill, 9);
  if (pxl) pxC(label, x + w / 2, y + h / 2 - (style === 'primary' ? 9 : 8), ink, style === 'primary' ? 16 : style === 'pxline' ? 11 : 13, style === 'primary');
  else textC(label, x + w / 2, y + h / 2 - 9, ink, 'sansm', 14);
  if (off) rect(x, y, w, h, style === 'cream' ? C.cream : C.bg, 10, 0.55);
  if (on) ring(x, y, w, h, 10);
  return h;
}
// One cell of the storage box.
function cell(m, x, y, w, id, o) {
  const on = hot(id, x, y, w, 62, null, o);
  if (on) { rect(x, y, w, 62, C.gold, 8, 0.55); stroke(x, y, w, 62, C.ink, 8, 2); }
  if (m.egg) { egg(x + w / 2 - 16, y + 8, 32); const lw = pxw('Egg', 8) + 6; rect(x + w / 2 - lw / 2, y + 44, lw, 12, C.cream, 3); pxC('Egg', x + w / 2, y + 45, C.navy, 8); return; }
  mon(m.sp, 'icon', m.shiny, x + w / 2 - 16, y + 8, 32);
  const name = fitpx(G.sp(m.sp).name, w - 8, 8), lw = tw(name, 'px', 8) + 6;
  rect(x + w / 2 - lw / 2, y + 44, lw, 12, C.cream, 3); text(name, x + w / 2 - lw / 2 + 3, y + 45, C.navy, 'px', 8);
  if (m.half) { const fw = pxw('½ HP', 8) + 4; rect(x + w - fw - 2, y + 2, fw, 11, C.rust, 3); px('½ HP', x + w - fw, y + 3, 0xffffff, 8); }
  else if (m.item) { rect(x + w - 13, y + 3, 10, 10, C.ink, 5); rect(x + w - 11, y + 5, 6, 6, C.gold, 3); }
  if (m.shiny) { rect(x + 7, y + 4, 3, 9, 0xffd23f); rect(x + 4, y + 7, 9, 3, 0xffd23f); }
}
function checker(x, y, w, h, a, b) { rect(x, y, w, h, b); for (let j = 0; j * 14 < h; j++) for (let i = (j % 2); i * 14 < w; i += 2) rect(x + i * 14, y + j * 14, Math.min(14, w - i * 14), Math.min(14, h - j * 14), a); }
function emptyCell(x, y, w, shutCell) { stroke(x + w / 2 - 15, y + 12, 30, 30, shutCell ? 0xb7c7ba : 0x7f9a86, 6, 2); }
// The storage box: the team, and the box under it unless the team is locked in.
function storage(y, teamOnly, cellOpts) {
  const S = G.S, x = 16, w = PW - 32, h = teamOnly ? 104 : 222;
  rect(x + 3, y + 3, w, h, C.black, 10); rect(x, y, w, h, C.ink, 10); rect(x + 3, y + 3, w - 6, h - 6, 0x27305d, 7);
  const tab = (label, ty, colour) => { const lw = pxw(label, 10) + 20; rect(x + 11, ty, lw, 20, colour, 6); rect(x + 11, ty + 10, lw, 10, colour); px(label, x + 21, ty + 5, C.navy, 10); };
  tab('Team · ' + S.team.length + ' of ' + S.teamCap, y + 9, 0xdcebdc); pxR(teamOnly ? 'Locked in' : 'Storage', x + w - 11, y + 13, C.dim, 9);
  checker(x + 3, y + 29, w - 6, 72, 0xcfe0d0, 0xdcebdc);
  const cw = Math.floor((w - 14) / 6);
  for (let i = 0; i < 6; i++) { const cx = x + 7 + i * cw; if (S.team[i]) cell(S.team[i], cx, y + 34, cw, 'mon:' + S.team[i].uid, cellOpts(S.team[i])); else emptyCell(cx, y + 34, cw, i >= S.teamCap); }
  if (teamOnly) return h + 3;
  tab('Box · ' + S.box.length + ' of ' + G.BOX_CAP, y + 109, 0xe6dcc6);
  checker(x + 3, y + 129, w - 6, 72, 0xddd2b8, 0xe6dcc6);
  const bw = Math.floor((w - 14) / G.BOX_CAP);
  for (let i = 0; i < G.BOX_CAP; i++) { const cx = x + 7 + i * bw; if (S.box[i]) cell(S.box[i], cx, y + 134, bw, 'mon:' + S.box[i].uid, cellOpts(S.box[i])); else emptyCell(cx, y + 134, bw, false); }
  text('X moves one between team and box. A to manage.', x + 13, y + 204, C.soft, 'sans', 11);
  return h + 3;
}
function header(eyebrow, title, y) {
  const S = G.S;
  text(fit(eyebrow.toUpperCase(), 280, 'sans', 12, 1), 16, y, C.dim, 'sans', 12, 1);
  px(title, 18, y + 22, C.black, 24, true); px(title, 16, y + 20, C.gold, 24, true);
  textR('Coins', PW - 16, y - 2, C.dim, 'sans', 12); pxR(num(S.gold), PW - 16, y + 14, C.gold, 18); textR('Team Lv ' + S.level, PW - 16, y + 38, C.dim, 'sans', 12);
  return 58;
}

// ---------- title ----------
function titlePage() {
  const ids = Object.keys(G.STARTERS), openKits = ids.filter(G.unlocked), shutKits = ids.filter(id => !G.unlocked(id));
  if (!openKits.includes(ui.starter)) ui.starter = openKits[0];
  let y = 16; const x = 16, w = PW - 32;
  // The owner licence.
  const lh = 228;
  rect(x + 4, y + 4, w, lh, C.black, 14); rect(x, y, w, lh, C.ink, 14); rect(x + 3, y + 3, w - 6, lh - 6, C.cream, 11);
  rect(x + 3, y + 3, w - 6, 27, C.gold, 11); rect(x + 3, y + 16, w - 6, 14, C.gold); rect(x + 3, y + 30, w - 6, 3, C.ink);
  px('Gym Climb · owner licence', x + 15, y + 10, C.ink, 12, true); pxR('No. ' + String(G.meta.runs || 0).padStart(4, '0'), x + w - 15, y + 10, C.ink, 12, true);
  const phOn = hot('photo', x + 15, y + 45, 84, 84, null, { sheet: { kind: 'trainers' } });
  rect(x + 15, y + 45, 84, 84, C.ink); rect(x + 18, y + 48, 78, 78, 0x3b477a); trainer(ui.trainerPic, x + 25, y + 62, 64);
  if (phOn) ring(x + 15, y + 45, 84, 84, 0);
  pxC('A to change', x + 57, y + 132, C.slate, 8);
  const fx = x + 111, fw = w - 126;
  const nameOn = hot('name', fx, y + 45, fw, 34, () => open({ kind: 'name', text: ui.gymName === 'My Gym' ? '' : ui.gymName, lower: false }));
  if (nameOn) ring(fx, y + 45, fw, 34, 6);
  rect(fx, y + 45, fw, 34, 0x9aa0bd, 6); rect(fx + 2, y + 47, fw - 4, 30, 0xffffff, 4); text(fit(ui.gymName, fw - 16, 'sansb', 16), fx + 8, y + 52, C.navy, 'sansb', 16);
  [['Best climb', (G.meta.bestWins || 0) + ' battles'], ['Runs', String(G.meta.runs || 0)], ['Kits', openKits.length + ' of ' + ids.length]].forEach((r, i) => { const ry = y + 86 + i * 19; px(r[0], fx, ry, C.slate, 11); pxR(r[1], fx + fw, ry, C.navy, 11); dotted(fx, ry + 15, fw, 0x9aa0bd); });
  const achOn = hot('ach', x + 15, y + 146, w - 30, 20, null, { sheet: { kind: 'achievements' } });
  dotted(x + 15, y + 146, w - 30, 0xb9b39c); px('Achievements', x + 15, y + 153, C.navy, 10); pxR(G.ACHIEVEMENTS.filter(a => (G.meta.ach || {})[a.id]).length + ' of ' + G.ACHIEVEMENTS.length + ' >', x + w - 15, y + 153, C.navy, 10);
  if (achOn) ring(x + 13, y + 148, w - 26, 18, 2);
  px('Trophies · one per kit unlocked', x + 15, y + 170, C.slate, 10);
  ids.forEach((id, i) => { const bx = x + 17 + i * Math.floor((w - 62) / (ids.length - 1)); if (G.unlocked(id)) icon('gem', TCH[BADGE[id]], bx - 2, y + 186, 32); else stroke(bx, y + 188, 28, 28, 0x9aa0bd, 14, 2); });
  y += lh + 14;
  if (saved()) {
    const on = hot('continue', x, y, w, 50, () => { if (!G.resume()) toast('The saved run could not be loaded.'); });
    rect(x + 3, y + 3, w, 50, C.black, 12); rect(x, y, w, 50, C.bad, 12); rect(x + 2, y + 2, w - 4, 46, C.cream, 10);
    px('Continue saved run', x + 14, y + 9, C.navy, 13); text('Starting a new run replaces it.', x + 14, y + 27, C.navy, 'sans', 12);
    if (on) ring(x, y, w, 50, 12);
    y += 64;
  }
  text('GYM TYPE', x, y, C.dim, 'sans', 12, 1); y += 22;
  const tOn = hot('gymtype', x, y, w, 52, null, { sheet: { kind: 'gymtypes' } }), tcol = ui.gymType ? TC[ui.gymType] : C.cream, tl = ui.gymType || 'Mixed', tlw = pxw(tl, 12) + 28;
  rect(x, y, w, 52, C.line, 12); rect(x + 2, y + 2, w - 4, 48, C.panel, 10);
  stroke(x + 12, y + 10, tlw, 32, tcol, 8, 2); px(tl, x + 26, y + 19, tcol, 12);
  pxR('Change', x + w - 14, y + 20, C.soft, 11); rect(x + w - 14 - pxw('Change', 11), y + 34, pxw('Change', 11), 1, C.soft);
  if (tOn) ring(x, y, w, 52, 12);
  y += 60;
  y += para(ui.gymType ? ui.gymType + ' gym: your team, recruits and eggs all fit the theme. About 1 recruit in 20 is a guest from outside.' : 'Mixed gym: recruits of any type.', x, y, w, C.dim, 'sans', 12) + 14;
  // The case of starting kits.
  const cw = (w - 30) / 2, descW = cw - 16, cardH = id => 24 + 8 + 36 + 22 + paraH(G.STARTERS[id].desc, descW, 'sans', 12) + 10;
  const rows = []; for (let i = 0; i < openKits.length; i += 2) rows.push(openKits.slice(i, i + 2));
  const caseH = 14 + 20 + rows.reduce((a, r) => a + Math.max(...r.map(cardH)) + 14, 0) + (shutKits.length ? 74 : 0) + 4;
  rect(x, y, w, caseH, C.black, 12); rect(x, y, w, 3, 0x05070f);
  px('Starting kit · pick one', x + 10, y + 14, C.dim, 11);
  let cy = y + 36;
  rows.forEach(r => {
    const h = Math.max(...r.map(cardH));
    r.forEach((id, k) => {
      const st = G.STARTERS[id], sel = ui.starter === id, cx = x + 10 + k * (cw + 10), up = sel ? 4 : 0, team = rolled(id);
      const on = hot('kit:' + id, cx, cy, cw, h, () => { ui.starter = id; });
      rect(cx, cy + (sel ? 3 : 3), cw, h, 0x05070f, 10);
      rect(cx, cy - up, cw, h, sel ? C.gold : C.ink, 10); const t = sel ? 3 : 2; rect(cx + t, cy - up + t, cw - 2 * t, h - 2 * t, C.cream, 8);
      rect(cx + t, cy - up + t, cw - 2 * t, 18, TC[BADGE[id]], 8); rect(cx + t, cy - up + t + 9, cw - 2 * t, 9, TC[BADGE[id]]);
      px(sel ? 'Selected' : 'Starting kit', cx + 9, cy - up + 6, C.ink, 9); pxR('Best ' + (G.meta.best[id + ':' + ui.mode] || 0), cx + cw - 9, cy - up + 6, C.ink, 9);
      team.forEach((sp, i) => mon(sp, 'icon', false, cx + 8 + i * 34, cy - up + 26, 32));
      px(st.name, cx + 9, cy - up + 66, C.navy, 12);
      para(st.desc, cx + 9, cy - up + 84, descW, C.slate, 'sans', 12);
      if (on) stroke(cx - 3, cy - up - 3, cw + 6, h + 6, C.text, 12, 3);
    });
    cy += h + 14;
  });
  if (shutKits.length) {
    const fw2 = (w - 20 - 6 * (shutKits.length - 1)) / shutKits.length;
    shutKits.forEach((id, i) => {
      const fx2 = x + 10 + i * (fw2 + 6);
      rect(fx2, cy, fw2, 64, C.ink, 8); rect(fx2 + 2, cy + 2, fw2 - 4, 60, 0x27305d, 6);
      if (seen(cy, 64)) { clipTo(OX + fx2 + 2, Math.max(Z.top, OY + cy + 2), fw2 - 4, Math.max(0, Math.min(60, Z.top + Z.viewH - (OY + cy + 2)))); for (let d = -64; d < fw2; d += 12) for (let j = 0; j < 60; j += 2) rect(fx2 + 2 + d + j, cy + 2 + j, 6, 2, 0x303a6c); clipTo(Z.x, Z.top, Z.w, Z.viewH); }
      icon('lock', '#9aa0bd', fx2 + fw2 / 2 - 8, cy + 8, 16);
      pxC(fitpx(G.STARTERS[id].name, fw2 - 6, 8), fx2 + fw2 / 2, cy + 30, C.soft, 8); pxC('Win ' + G.STARTERS[id].unlock, fx2 + fw2 / 2, cy + 42, C.soft, 8);
    });
    cy += 74;
  }
  y += caseH + 14;
  // Standard or Nuzlocke.
  const std = ui.mode === 'standard';
  rect(x, y, w, 46, C.ink, 23); rect(x + 2, y + 2, w - 4, 42, C.cream, 21); rect(x + 2, y + 2, w - 4, 3, 0xcfcab6, 2);
  [['standard', 'Standard'], ['nuzlocke', 'Nuzlocke']].forEach((m, i) => {
    const bx = x + 4 + i * ((w - 8) / 2), bw = (w - 8) / 2, sel = ui.mode === m[0], on = hot('mode:' + m[0], bx, y + 4, bw, 38, () => { ui.mode = m[0]; });
    if (sel) { rect(bx, y + 6, bw, 38, C.shade, 19); rect(bx, y + 4, bw, 38, C.ink, 19); rect(bx + 2, y + 6, bw - 4, 34, C.gold, 17); }
    pxC(m[1], bx + bw / 2, y + 16, sel ? C.ink : C.slate, 12, sel);
    if (on) ring(bx, y + 4, bw, 38, 19);
  });
  y += 54;
  textC(std ? 'Fainted members start the next battle at half HP.' : 'Fainted members are gone for good.', PW / 2, y, C.dim, 'sans', 12); y += 28;
  px('Roster', x, y + 15, C.dim, 11);
  G.ALL_GENS.forEach((g, i) => {
    const gw = (w - 70 - 16) / 3, gx = x + 70 + i * (gw + 8), has = ui.gens.includes(g);
    const on = hot('gen:' + g, gx, y, gw, 44, () => { if (has && ui.gens.length === 1) { toast('Keep at least one generation.'); return; } ui.gens = G.ALL_GENS.filter(v => (v === g ? !has : ui.gens.includes(v))); savePrefs(); });
    if (has) { rect(gx, y + 3, gw, 44, 0x8f8b78, 10); rect(gx, y, gw, 44, C.ink, 10); rect(gx + 2, y + 2, gw - 4, 40, C.cream, 8); } else stroke(gx, y, gw, 44, C.line, 10, 2);
    pxC('Gen ' + g, gx + gw / 2, y + 15, has ? C.navy : C.dim, 12, has);
    if (on) ring(gx, y, gw, 44, 10);
  });
  y += 60;
  const romText = Rom.loaded ? 'Art read from your own cartridge: ' + ((Rom.info && Rom.info.title) || 'Game Boy Advance') + '.' : 'Placeholder art. Put your own Emerald in Games/GBA on the card to use its sprites.';
  const rh = paraH(romText, w - 20, 'sans', 12) + 16;
  rect(x, y, w, rh, C.line, 10); rect(x + 1, y + 1, w - 2, rh - 2, C.panel2, 9); para(romText, x + 10, y + 8, w - 20, C.soft, 'sans', 12);
  y += rh + 10;
  button('help', 'How it works', x, y, 130, 32, 'plain', null, { sheet: { kind: 'help' } });
  return y + 46;
}
function titleBar() { keyBar('start', 'Start run', beginRun); }
function beginRun() {
  if (!G.unlocked(ui.starter)) ui.starter = 'tidewater';
  G.startRun(ui.starter, ui.mode, ui.gens, ui.gymType, rolled(ui.starter)); ui.rolls = {};
  sync(); open({ kind: 'sigpick', first: true });
}

// ---------- shop ----------
function offerCard(o, i, x, y, w, h, id) {
  const S = G.S, wd = offerWords(o);
  const on = hot(id, x, y, w, h, null, { sheet: { kind: 'offer', index: i }, y_: () => { if (!o.sold) toast(G.saveOffer(i) ? 'On the shelf. It stays through rerolls and into the next shop.' : 'Back in the shop.'); } });
  if (!seen(y, h)) return;
  rect(x + 3, y + 3, w, h, C.black, 8); rect(x, y, w, h, C.ink, 8); rect(x + 2, y + 2, w - 4, h - 4, C.cream, 6);
  rect(x + 2, y + 2, w - 4, 18, hexn(wd.band), 6); rect(x + 2, y + 11, w - 4, 9, hexn(wd.band));
  px(wd.label, x + 9, y + 6, C.ink, 9);
  offerIcon(o, x + 8, y + 26);
  const nl = wrap(wd.name.toUpperCase(), w - 56, 'px', 11).slice(0, 2);
  nl.forEach((l, k) => text(l, x + 47, y + (nl.length > 1 ? 28 : 35) + k * 14, C.navy, 'px', 11));
  para(wd.desc, x + 8, y + 64, w - 68, C.slate, 'sans', 11, 3);
  if (o.sold) { rect(x + 2, y + 2, w - 4, h - 4, C.cream, 6, 0.45); const sw2 = pxw('Bought', 11) + 14; rect(x + w - sw2 - 6, y + h - 28, sw2, 20, C.rust, 4); rect(x + w - sw2 - 4, y + h - 26, sw2 - 4, 16, C.cream, 2); px('Bought', x + w - sw2 + 1, y + h - 24, C.rust, 11); }
  else { const pl = num(o.price), pw2 = pxw(pl, 13) + 16, cant = S.gold < o.price; rect(x + w - pw2, y + h - 30, pw2, 22, C.ink, 4); rect(x + w - pw2 + 2, y + h - 28, pw2 - 2, 18, cant ? 0xcfcab6 : C.gold, 2); px(pl, x + w - pw2 + 9, y + h - 26, cant ? C.slate : C.ink, 13); }
  if (on) ring(x, y, w, h, 8);
}
function wallet(xr, y) {
  const S = G.S, amount = num(S.gold), w = Math.max(96, pxw(amount, 18, true) + 28), x = xr - w;
  rect(x + w - 50, y, 38, 11, C.ink); rect(x + w - 48, y + 2, 34, 9, 0x9fd6a0);
  rect(x + 3, y + 12, w, 48, C.black, 10); rect(x, y + 9, w, 48, C.ink, 10); rect(x + 2, y + 11, w - 4, 44, 0x8a5a33, 8); rect(x + 2, y + 50, w - 4, 5, 0x6f4526, 3);
  rect(x - 2, y + 7, w + 4, 17, C.ink, 8); rect(x, y + 9, w, 13, 0x6f4526, 6);
  rect(x + w / 2 - 5, y + 14, 10, 10, C.ink, 5); rect(x + w / 2 - 3, y + 16, 6, 6, C.gold, 3);
  pxR('Coins', x + w - 12, y + 27, C.cream, 9); pxR(amount, x + w - 12, y + 36, 0xffe2a0, 18, true);
  pxR('Team Lv ' + S.level, xr, y + 64, C.dim, 9);
}
function gymBar(y) {
  const S = G.S, x = 16, w = PW - 32, ri = G.rankIndex(S.hype), R = G.RANKS[ri], next = G.RANKS[ri + 1];
  const span = next ? Math.max(0, Math.min(1, (S.hype - R.at) / (next.at - R.at))) : 1;
  const on = hot('gym', x, y, w, 56, null, { sheet: { kind: 'gyminfo' } });
  rect(x, y, w, 56, C.line, 10); rect(x + 1, y + 1, w - 2, 54, C.deep, 9);
  const bw = G.START_BADGES * 20 + 6, tw2 = w - 24 - bw;
  px(R.name, x + 11, y + 9, C.text, 11); rect(x + 11, y + 26, tw2, 6, 0x2a3157, 3); if (span > 0) rect(x + 11, y + 26, Math.max(6, tw2 * span), 6, C.gold, 3);
  px('Hype ' + S.hype + (next ? ' / ' + next.at : ''), x + 11, y + 37, C.soft, 10);
  for (let i = 0; i < G.START_BADGES; i++) { const bx = x + w - 12 - (G.START_BADGES - i) * 20; if (i < S.badges) icon('gem', '#f2b84b', bx, y + 20, 16); else stroke(bx, y + 20, 16, 16, 0x9aa0bd, 8, 1); }
  if (on) ring(x, y, w, 56, 10);
  return 64;
}
function gazette(y) {
  const S = G.S, L = S.last, x = 16, w = PW - 32; if (!S.news) return 0;
  const news = S.news.replace('{gym}', ui.gymName), cut = news.indexOf(': '), head = (cut > 0 ? news.slice(0, cut) : news).toUpperCase(), sub = cut > 0 ? news.slice(cut + 2) : '';
  const hypeLine = L && L.hype && L.hype.length ? 'Hype ' + L.hype.map(h => '+' + h[1] + ' ' + h[0]).join(' · ') : L && L.lostBattle ? 'No hype today' : '';
  const hl = wrap(head, w - 26, 'pxb', 16), sh = sub ? paraH(sub, w - 26, 'sansm', 13) + 4 : 0, fh = hypeLine ? 22 : 0, h = 30 + 10 + hl.length * 19 + sh + fh + 10;
  rect(x, y + 4, w, h, C.black); rect(x, y, w, h, C.ink); rect(x + 3, y + 3, w - 6, h - 6, C.cream);
  rect(x + 3, y + 3, w - 6, 24, C.rust); rect(x + 3, y + 27, w - 6, 3, C.ink); px('Gym Gazette', x + 11, y + 7, C.cream, 16, true); pxR('No. ' + (S.battleNum - 1) + ' · 1 coin', x + w - 11, y + 12, C.cream, 9);
  let ty = y + 38; hl.forEach(l => { text(l, x + 13, ty, C.navy, 'pxb', 16); ty += 19; });
  if (sub) ty += para(sub.charAt(0).toUpperCase() + sub.slice(1), x + 13, ty + 2, w - 26, C.navy, 'sansm', 13) + 4;
  if (hypeLine) { dotted(x + 13, ty + 4, w - 26, C.navy); text(fitpx(hypeLine, w - 90, 9), x + 13, ty + 10, C.slate, 'px', 9); if (L && (L.rankUp || (L.boss && !L.lostBattle))) { stroke(x + w - 68, ty + 7, 54, 16, C.rust, 0, 2); px('Extra!', x + w - 63, ty + 10, C.rust, 10, true); } }
  return h + 14;
}
function noteCard(s, y, edge) { const x = 16, w = PW - 32, h = paraH(s, w - 24, 'sans', 12) + 20; rect(x, y, w, h, edge, 12); rect(x + 1, y + 1, w - 2, h - 2, C.panel, 11); para(s, x + 12, y + 10, w - 24, C.text, 'sans', 12); return h + 10; }
function shopPage() {
  const S = G.S, L = S.last; if (!S.shop) G.genShop();
  let y = 20; const x = 16, w = PW - 32;
  const eyebrow = L ? (L.lostBattle ? 'Battle ' + (S.battleNum - 1) + ' lost · a badge handed over' : 'Battle ' + (S.battleNum - 1) + ' won · +' + num(L.reward) + (L.bonus ? ' · no faints +' + L.bonus : '') + (L.tickets ? ' · tickets +' + L.tickets : '')) : G.STARTERS[S.starter].name + ' · ' + (S.gymType || 'mixed') + ' gym · ' + S.mode;
  text(fitpx(eyebrow, 290, 10), x, y + 8, L && L.lostBattle ? C.bad : C.good, 'px', 10);
  px('Shop catalogue', x + 2, y + 26, C.black, 19, true); px('Shop catalogue', x, y + 24, C.gold, 19, true);
  wallet(PW - 16, y - 12);
  y += 70;
  y += gymBar(y); y += gazette(y);
  if (L && L.lost && L.lost.length) y += noteCard('Lost for good: ' + L.lost.join(', ') + '.', y, C.bad);
  if (L && L.hatched && L.hatched.length) y += noteCard('Your egg hatched: ' + L.hatched.join(', ') + '. It is waiting in the box.', y, C.good);
  const cw = (w - 10) / 2, ch = 116, shown = S.shop.offers.map((o, i) => [o, i]).filter(p => !(p[0].saved && !p[0].sold));
  shown.forEach((p, k) => offerCard(p[0], p[1], x + (k % 2) * (cw + 10), y + (k >> 1) * (ch + 12), cw, ch, 'offer:' + p[1]));
  y += Math.ceil(shown.length / 2) * (ch + 12) + 2;
  // The saved shelf, and reroll beside it.
  const si = S.shop.offers.findIndex(o => o.saved && !o.sold), shelfH = si < 0 ? 84 : ch + 34;
  stroke(x, y, cw, shelfH, 0x8a8fa8, 10, 2); px('Saved for later', x + 8, y + 8, C.soft, 9);
  if (si < 0) para('Press Y on a card to keep it here. It stays through rerolls and into the next shop.', x + 8, y + 24, cw - 16, C.dim, 'sans', 12); else offerCard(S.shop.offers[si], si, x + 6, y + 24, cw - 12, ch, 'offer:' + si);
  button('reroll', 'Reroll · ' + G.rerollCost(), x + cw + 10 + cw - 130, y + 8, 130, 40, 'pxline', () => { G.reroll(); }, { off: S.gold < G.rerollCost(), why: 'Not enough coins.' });
  y += shelfH + 14;
  y += storage(y, false, m => ({ sheet: { kind: 'mon', uid: m.uid }, x_: () => { const inTeam = S.team.some(t => t.uid === m.uid); toast(inTeam ? G.moveToBox(m.uid) : G.moveToTeam(m.uid)); } })) + 12;
  y += para('Battle ' + S.battleNum + ' is next' + (G.isBossBattle(S.battleNum) ? ', and it is a League inspection' : '') + '. Challengers stay hidden until you lock your team.', x, y, w, C.dim, 'sans', 12) + 8;
  button('quit', 'Quit run', x, y, 84, 32, 'danger', null, { sheet: { kind: 'quit' } });
  return y + 48;
}
function shopBar() { const S = G.S; keyBar('lock', 'Lock team', () => toast(G.lockTeam()), !S.team.length); }

// ---------- challengers ----------
function challengerPage() {
  const S = G.S, list = S.challengers, boss = list[0].boss, x = 16, w = PW - 32;
  let y = 18;
  y += header(G.STARTERS[S.starter].name + ' · ' + S.mode, 'Battle ' + S.battleNum, y) + 8;
  y += storage(y, true, m => ({ sheet: { kind: 'mon', uid: m.uid, readonly: true } })) + 12;
  text(boss ? 'THE LEAGUE INSPECTOR IS AT THE DOOR' : 'THREE CHALLENGERS AT THE DOOR · LET ONE IN', x, y, C.dim, 'sans', 12, 1); y += 24;
  list.forEach((c, i) => {
    const tag = c.boss ? 'LEAGUE INSPECTION' : c.rival ? 'RIVAL · BACK FOR A REMATCH' : '', h = 88 + (tag ? 16 : 0) + (c.rival ? 16 : 0);
    const on = hot('ch:' + i, x, y, w, h, null, { sheet: { kind: 'lead', index: i } });
    rect(x, y, w, h, c.boss ? C.bad : C.panel, 12); rect(x + 1, y + 1, w - 2, h - 2, C.panel, 11);
    let ty = y + 12;
    if (tag) { text(tag, x + 13, ty, c.boss ? C.bad : C.gold, 'sans', 12, 1); ty += 16; }
    text(fit(c.name, w - 130, 'sansb', 16), x + 13, ty, C.text, 'sansb', 16); ty += 22;
    if (c.rival) { text('You beat them at battle ' + c.rivalMet + '. Same team, grown up.', x + 13, ty, C.dim, 'sans', 12); ty += 16; }
    if (c.types) chips(c.types, x + 13, ty); else text('Mixed types', x + 13, ty, C.dim, 'sans', 12);
    ty += 22;
    text(c.size + ' on team · Lv ' + c.level + (c.evs ? ' · stat-trained' : '') + (c.team.some(m => m.shiny) ? ' · ✦ brings a shiny' : ''), x + 13, ty, C.soft, 'sans', 12);
    pxR('+' + num(c.reward), x + w - 13, y + 12, C.gold, 18);
    const filled = i === 1 || boss, bx = x + w - 13 - 66, by = y + 38;
    rect(bx, by, 66, 40, C.gold, 10); if (!filled) rect(bx + 1, by + 1, 64, 38, C.panel, 9);
    textC('Let in', bx + 33, by + 11, filled ? C.ink : C.gold, 'sansm', 14);
    if (on) ring(x, y, w, h, 12);
    y += h + 12;
  });
  if (!boss) {
    const nb = G.nextBoss(), k = G.battlesUntilBoss(), twist = 'Twist: ' + G.TWISTS[nb.twist].desc, h = 54 + paraH(twist, w - 26, 'sans', 12);
    rect(x, y, w, h, C.bad, 12); rect(x + 1, y + 1, w - 2, h - 2, C.panel2, 11);
    text('LEAGUE INSPECTION IN ' + k + ' BATTLE' + (k === 1 ? '' : 'S'), x + 13, y + 10, C.bad, 'sans', 12, 1);
    const nw = text(nb.name, x + 13, y + 28, C.text, 'sansb', 14); if (nb.types) chips(nb.types, x + 21 + nw, y + 28);
    para(twist, x + 13, y + 48, w - 26, C.soft, 'sans', 12);
    y += h + 12;
  }
  text('You pick your lead after letting one in.', x, y, C.dim, 'sans', 12);
  return y + 30;
}

// ---------- battle ----------
const fromView = p => (p ? { id: p.id, name: p.name, level: p.level, cur: p.hp, max: p.maxhp, types: p.types, status: p.status, boosts: p.boosts, fainted: p.fainted } : null);
function applyEv(d, ev) {
  const sideOf = ev.side === 'p1' ? 'me' : 'foe';
  if (ev.type === 'switch') d[sideOf] = { id: ev.sp, name: ev.name, level: ev.level, cur: ev.cur, max: ev.max || 1, types: G.sp(ev.sp).types, status: '', boosts: {}, fainted: false };
  else if (!d[sideOf]) return;
  else if (ev.type === 'hp') { d[sideOf].cur = ev.cur; if (ev.max) d[sideOf].max = ev.max; }
  else if (ev.type === 'faint') { d[sideOf].cur = 0; d[sideOf].fainted = true; }
}
function stepPlay() {
  const pl = ui.play; if (!pl) return;
  for (;;) {
    if (pl.i >= pl.lines.length) { endPlay(); return; }
    const ln = pl.lines[pl.i++];
    if (ln.ev) applyEv(pl.d, ln.ev);
    if (ln.c === 'turn') continue;
    pl.msg = ln.t; pl.next = Date.now() + (ln.ev && ln.ev.type !== 'switch' ? 800 : 560); ui.dirty = true; return;
  }
}
function endPlay() { ui.play = null; ui.dirty = true; if (G.B && !G.B.done && G.playerView().forceSwitch) open({ kind: 'switch' }); }
function runTurn(choice) {
  const v0 = G.playerView(), before = { me: fromView(v0.me), foe: fromView(v0.foe), alive: v0.team.filter(p => !p.fainted).length, foeLeft: v0.foeLeft };
  const err = G.playerChoose(choice); if (err) { toast(err); return; }
  shut();
  const fresh = G.B.lines.slice(G.B.lines.length - (G.B.fresh || 0));
  if (!fresh.length) { endPlay(); return; }
  ui.play = { lines: fresh, i: 0, d: before, msg: '', next: 0 }; stepPlay();
}
const hpColour = f => (f > 0.5 ? 0x3fae7c : f > 0.2 ? 0xe0a52e : 0xd9573f);
const boostText = b => Object.keys(b || {}).filter(k => b[k]).map(k => ({ atk: 'Atk', def: 'Def', spa: 'SpA', spd: 'SpD', spe: 'Spe', accuracy: 'Acc', evasion: 'Eva' }[k]) + (b[k] > 0 ? '+' : '') + b[k]).join(' ');
function hpBox(p, x, y, w, mine, dots) {
  // The bar drains or fills towards the real value over about half a second
  // instead of jumping; a different creature in the slot starts at its own.
  const an = ui.hpAnim || (ui.hpAnim = {}), k = mine ? 'me' : 'foe', key = p.id + '|' + p.name + '|' + p.max;
  let st = an[k]; if (!st || st.key !== key) st = an[k] = { key, val: p.cur };
  if (st.val !== p.cur) { const d = p.max / 30; st.val = st.val < p.cur ? Math.min(p.cur, st.val + d) : Math.max(p.cur, st.val - d); ui.dirty = true; }
  const shown = st.val, f = Math.max(0, Math.min(1, shown / p.max)), h = 84;
  rect(x + 3, y + 3, w, h, C.black, 10, 0.55); rect(x, y, w, h, C.ink, 10); rect(x + 2, y + 2, w - 4, h - 4, C.cream, 8);
  let nx = x + 10; if (!mine) nx += px('Foe', nx, y + 9, C.rust, 12) + 6;
  text(fitpx(p.name, x + w - 54 - nx, 12), nx, y + 9, C.navy, 'px', 12); pxR('Lv' + p.level, x + w - 10, y + 10, C.slate, 11);
  rect(x + 10, y + 28, 26, 14, 0xe0942e, 4); px('HP', x + 15, y + 30, 0xffffff, 9);
  rect(x + 41, y + 29, w - 51, 12, C.navy, 6); if (f > 0) rect(x + 43, y + 31, Math.max(6, (w - 55) * f), 8, hpColour(f), 4);
  dots.forEach((d, i) => { const dx = x + 10 + i * 11; if (d === 'off') stroke(dx, y + 48, 8, 8, 0x9aa0bd, 3, 2); else rect(dx, y + 48, 8, 8, d === 'act' ? C.rust : C.navy, 3); });
  pxR(mine ? Math.round(shown) + '/' + p.max : Math.ceil(f * 100) + '%', x + w - 10, y + 47, C.slate, 11);
  let cx = x + 10 + chips(p.types, x + 10, y + 63, true);
  if (p.status) { const sw2 = tw(p.status.toUpperCase(), 'sansb', 10) + 10; rect(cx, y + 63, sw2, 15, C.bad, 4); text(p.status.toUpperCase(), cx + 5, y + 64, C.ink, 'sansb', 10); cx += sw2 + 4; }
  const bt = boostText(p.boosts); if (bt) text(fit(bt, x + w - 8 - cx, 'sansm', 10), cx, y + 64, C.slate, 'sansm', 10);
}
function battlePage() {
  const B = G.B, v = G.playerView(), ch = B.ch, pl = ui.play;
  const me = pl ? pl.d.me : fromView(v.me), foe = pl ? pl.d.foe : fromView(v.foe);
  const weather = { sandstorm: 'Sandstorm', raindance: 'Rain', sunnyday: 'Harsh sun', hail: 'Hail' }[v.weather] || '';
  const tag = 'Battle ' + (G.S.battleNum - (v.done && !G.S.over ? 1 : 0)) + ' · ' + ch.name + (ch.boss ? ' · inspection' : ch.rival ? ' · rival' : ''), tl = fitpx(tag, 300, 11), tagW = tw(tl, 'px', 11) + 18;
  stroke(8, 5, tagW, 22, C.text, 7, 2); text(tl, 17, 10, C.text, 'px', 11);
  pxR('Turn ' + v.turn + (weather ? ' · ' + weather : ''), PW - 10, 11, C.dim, 10);
  // The console: the scene, and under it the cream panels.
  const cx = 6, cw = PW - 12, sy = 31, sh = 184, MS = 256 / 3;
  rect(cx, sy, cw, SCREEN_H - sy - 4, C.black, 14);
  const sky = { sandstorm: [0x6b5a45, 0xf2b84b, 0x8a7350], raindance: [0x1c2547, 0x6aa6ea, 0x2b3a68], sunnyday: [0x5a4a6e, 0xf2b84b, 0x7a5d6a], hail: [0x33466e, 0x8ad4e8, 0x5a7396] }[v.weather] || [0x27305d, 0xf2b84b, 0x3b477a];
  const split = Math.round(sh * 0.56);
  rect(cx + 2, sy + 2, cw - 4, sh, sky[0], 12); rect(cx + 2, sy + split, cw - 4, sh - split + 2, sky[2]); rect(cx + 2, sy + split, cw - 4, 2, sky[1]);
  for (let i = 58; i < cw - 12; i += 66) rect(cx + 2 + i, sy + 2, 8, sh, sky[1], 0, 0.09);
  clipTo(cx + 2, sy + 2, cw - 4, sh);
  rect(cx + cw - 176, sy + 90, 160, 24, 0x2b3560, 12); rect(cx + cw - 176, sy + 86, 160, 24, 0x55639a, 12);
  rect(cx - 12, sy + sh - 18, 200, 32, 0x2b3560, 16); rect(cx - 12, sy + sh - 22, 200, 32, 0x55639a, 16);
  if (foe && !foe.fainted) mon(foe.id, 'front', ch.team.some(m => m.sp === foe.id && m.shiny), cx + cw - 96 - MS / 2, sy + 12, MS);
  if (me && !me.fainted) mon(me.id, 'back', G.S.team.some(m => m.sp === me.id && m.shiny), cx + 88 - MS / 2, sy + sh - MS + 6, MS);
  const foeDots = []; for (let i = 0; i < v.foeSize; i++) foeDots.push(i < v.foeLeft ? (i === 0 ? 'act' : '') : 'off');
  if (foe) hpBox(foe, cx + 8, sy + 8, 216, false, foeDots);
  if (me) hpBox(me, cx + cw - 224, sy + sh - 90, 216, true, v.team.map(p => (p.fainted ? 'off' : p.active ? 'act' : '')));
  clipTo(0, 0, PW, SCREEN_H);
  const px0 = cx + 6, pw2 = cw - 12, y = sy + sh + 8, ph = SCREEN_H - 10 - y;
  if (pl) {
    rect(px0, y, pw2, ph, C.cream, 10);
    wrap((pl.msg || '').toUpperCase(), pw2 - 28, 'px', 14).slice(0, 3).forEach((l, i) => text(l, px0 + 14, y + 12 + i * 20, C.navy, 'px', 14));
    pxR('A next · B skip', px0 + pw2 - 12, y + ph - 16, C.slate, 9);
    hot('play', px0, y, pw2, ph, stepPlay);
  } else if (v.done) {
    const L = G.S.last || {}, hy = L.hype && L.hype.length ? ' · hype +' + L.hype.reduce((a, h) => a + h[1], 0) : '';
    const head = v.won ? 'You defended ' + ui.gymName + '!' : G.S.over ? ch.name + ' takes your ' + (G.START_BADGES > 1 ? 'last ' : '') + 'badge. The gym closes.' : 'Your team is out. ' + ch.name + ' takes a badge.';
    const info = v.won ? '+' + num(L.reward || 0) + ' coins' + (L.bonus ? ' · no faints +' + L.bonus : '') + (L.tickets ? ' · tickets +' + L.tickets : '') + hy + (L.lost && L.lost.length ? ' · lost for good: ' + L.lost.join(', ') : '') : G.S.over ? '' : G.S.badges + ' badge' + (G.S.badges === 1 ? '' : 's') + ' left' + (L.lost && L.lost.length ? ' · lost for good: ' + L.lost.join(', ') : '');
    rect(px0, y, pw2, ph, C.cream, 10);
    let ty = y + 12; wrap(head.toUpperCase(), pw2 - 200, 'px', 12).slice(0, 3).forEach(l => { text(l, px0 + 14, ty, C.slate, 'px', 12); ty += 17; });
    if (info) para(info, px0 + 14, ty + 4, pw2 - 200, C.navy, 'sans', 12, 3);
    button('after', G.S.over ? 'See results' : 'To the shop', px0 + pw2 - 172, y + ph / 2 - 22, 160, 44, 'navy', () => { ui.play = null; ui.hpAnim = null; shut(); G.afterBattle(); });
  } else if (v.forceSwitch) {
    rect(px0, y, pw2, ph, C.cream, 10); px('Who goes in next?', px0 + 14, y + 10, C.slate, 13);
    button('send', 'Choose from team', px0 + 12, y + 34, pw2 - 24, 44, 'navy', null, { sheet: { kind: 'switch' } });
  } else {
    if (!v.moves.some(m => m.index === ui.moveSel && !m.disabled)) { const first = v.moves.find(m => !m.disabled); ui.moveSel = first ? first.index : 0; }
    const ML = pw2 - 136, rx = px0 + ML + 6;
    rect(px0, y, ML, ph, C.cream, 10); rect(rx, y, 130, ph, C.cream, 10);
    text(fitpx('What will ' + v.me.name + ' do?', ML - 120, 10), px0 + 10, y + 6, C.slate, 'px', 9); pxR(v.me.ability, px0 + ML - 10, y + 6, C.slate, 9);
    v.moves.forEach((m, i) => {
      const mw = (ML - 22) / 2, mx = px0 + 8 + (i % 2) * (mw + 6), my = y + 19 + (i >> 1) * 27, id = 'move:' + m.index;
      const on = hot(id, mx, my, mw, 25, () => { if (m.disabled) toast('It cannot use that now.'); else { ui.moveSel = m.index; runTurn('move ' + m.index); } }, { y_: () => open({ kind: 'moveinfo' }) });
      if (on && !m.disabled) ui.moveSel = m.index;
      if (m.index === ui.moveSel) { rect(mx, my, mw, 25, C.navy, 7); rect(mx + 2, my + 2, mw - 4, 21, 0xe3dfcd, 5); }
      rect(mx + 8, my + 6, 13, 13, C.navy, 3); rect(mx + 10, my + 8, 9, 9, TC[m.type] || 0xcccccc, 1);
      text(fitpx(m.name, mw - 36, 11), mx + 28, my + 7, C.navy, 'px', 11);
      if (m.disabled) rect(mx, my, mw, 25, C.cream, 7, 0.6);
      if (on) ring(mx, my, mw, 25, 7);
    });
    const sel = v.moves.find(m => m.index === ui.moveSel);
    if (sel) {
      const e = sel.eff, eff = e === null ? '' : e === 0 ? 'No effect' : e > 1 ? 'Super effective ×' + e : e < 1 ? 'Not very effective ×' + e : 'Normal damage';
      let ix = px0 + 10; [['PP ' + sel.pp + '/' + sel.maxpp, C.slate], [sel.type, C.slate], [sel.cat === 'Status' ? 'Status' : sel.cat + ' ' + (sel.power || '—'), C.slate], [eff, e === null ? C.slate : e > 1 ? 0x176b4d : e < 1 ? 0xa5371f : C.slate]].forEach(p => { if (p[0]) ix += px(p[0], ix, y + ph - 13, p[1], 8) + 10; });
    }
    const canSwitch = !v.trapped && v.team.some(p => !p.fainted && !p.active);
    button('team', v.trapped ? 'Trapped' : 'Team', rx + 6, y + 5, 118, 24, 'cream', null, { sheet: { kind: 'switch' }, off: !canSwitch, why: v.trapped ? 'It cannot switch out.' : 'No one else can fight.' });
    button('details', 'Details', rx + 6, y + 32, 118, 24, 'cream', null, { sheet: { kind: 'foeinfo' } });
    button('log', 'Log', rx + 6, y + 59, 118, 24, 'cream', null, { sheet: { kind: 'log' } });
  }
  return SCREEN_H;
}
function mixc(a, b, t) { const ch = s => Math.round(((a >> s) & 255) * (1 - t) + ((b >> s) & 255) * t) << s; return ch(16) | ch(8) | ch(0); }

// ---------- game over ----------
function overPage() {
  const S = G.S, o = S.over, x = 16, w = PW - 32; let y = 20;
  text(fit(('Gym closed · ' + (o.rank || '') + ' · ' + G.STARTERS[S.starter].name + ' · ' + S.mode).toUpperCase(), w, 'sans', 12, 1), x, y, C.bad, 'sans', 12, 1); y += 22;
  px(o.wins + ' battle' + (o.wins === 1 ? '' : 's') + ' won', x + 2, y + 2, C.black, 24, true); px(o.wins + ' battle' + (o.wins === 1 ? '' : 's') + ' won', x, y, C.gold, 24, true); y += 40;
  y += para(o.newBest ? 'New best for this team and mode. Previous best: ' + o.prevBest + '.' : 'Your best with this team and mode is ' + Math.max(o.prevBest, o.wins) + '.', x, y, w, C.soft, 'sans', 14) + 16;
  // The gym's card: its owner, team and standing.
  const ch = 150;
  rect(x + 4, y + 5, w, ch, C.black, 17); rect(x, y, w, ch, C.ink, 17); rect(x + 3, y + 3, w - 6, ch - 6, C.cream, 14);
  rect(x + 3, y + 3, w - 6, 26, C.gold, 14); rect(x + 3, y + 16, w - 6, 13, C.gold); rect(x + 3, y + 29, w - 6, 3, C.ink);
  px(fitpx(ui.gymName, w - 150, 12, true), x + 15, y + 10, C.ink, 12, true); pxR(o.rank || '', x + w - 15, y + 10, C.ink, 12, true);
  rect(x + 15, y + 44, 72, 72, C.ink); rect(x + 18, y + 47, 66, 66, 0x3b477a); trainer(ui.trainerPic, x + 19, y + 48, 64);
  S.team.concat(S.box).filter(m => !m.egg).slice(0, 6).forEach((m, i) => mon(m.sp, 'icon', m.shiny, x + 100 + i * 46, y + 48, 40));
  px(o.wins + ' won · hype ' + S.hype, x + 100, y + 98, C.navy, 11); if (S.sig) px('Signature: ' + G.moveInfo(S.sig).name, x + 15, y + 126, C.slate, 10);
  y += ch + 18;
  (o.unlocked || []).forEach(id => {
    const d = G.STARTERS[id].desc, h = 54 + paraH(d, w - 26, 'sans', 12);
    rect(x, y, w, h, C.good, 12); rect(x + 1, y + 1, w - 2, h - 2, C.panel, 11);
    text('UNLOCKED', x + 13, y + 10, C.good, 'sans', 12, 1); text('Starting kit: ' + G.STARTERS[id].name, x + 13, y + 28, C.text, 'sansb', 16); para(d, x + 13, y + 50, w - 26, C.soft, 'sans', 12);
    y += h + 12;
  });
  const end = (o.beatenBy ? o.beatenBy + ' at battle ' + S.battleNum + (o.boss ? ', a League inspector' + (o.twist ? ' (' + o.twist + ')' : '') : '') + ', who took your ' + (G.START_BADGES > 1 ? 'last ' : '') + 'badge.' : 'You closed the gym yourself.') + (S.stats.lost ? ' ' + S.stats.lost + ' team member' + (S.stats.lost === 1 ? ' was' : 's were') + ' lost along the way.' : '');
  const eh = 40 + paraH(end, w - 26, 'sans', 14);
  rect(x, y, w, eh, C.deep, 12); text('WHAT ENDED IT', x + 13, y + 12, C.dim, 'sans', 12, 1); para(end, x + 13, y + 32, w - 26, C.soft, 'sans', 14);
  return y + eh + 20;
}
function overBar() { keyBar('newrun', 'New run', () => { G.S = null; }); }

// ---------- sheets, in the side panel ----------
const SX = 12, SWD = SW - 24;
function sheetTitle(s) { let y = 16; wrap(s.toUpperCase(), SWD, 'pxb', 16).forEach(l => { text(l, SX, y, C.gold, 'pxb', 16); y += 21; }); return y + 8; }
const soft = (s, y, z) => para(s, SX, y, SWD, C.soft, 'sans', z || 13) + 10;
function sButton(id, label, y, style, act, o) { return button(id, label, SX, y, SWD, style === 'primary' ? 46 : 40, style, act, o) + 8; }
const closeBtn = (y, label) => y + sButton('close', label || 'Close', y, 'plain', close);
// A row of a list: `drawRow(x, y, w)` draws inside it.
function li(id, y, h, drawRow, act, o) {
  const off = o && o.off, on = hot(id, SX, y, SWD, h, off ? () => toast(o.why || '') : act, o);
  rect(SX, y, SWD, h, on ? C.gold : C.panel, 10); rect(SX + (on ? 2 : 0), y + (on ? 2 : 0), SWD - (on ? 4 : 0), h - (on ? 4 : 0), C.panel, on ? 8 : 10);
  if (seen(y, h)) drawRow(SX + 10, y, SWD - 20);
  if (off) rect(SX, y, SWD, h, C.bg, 10, 0.55);
  return h + 6;
}
function monLi(id, m, y, title, sub, act, o) { return li(id, y, 50, (x, ry, w) => { if (m.egg) egg(x, ry + 9, 32); else mon(m.sp, 'icon', m.shiny, x, ry + 9, 32); text(fit(title, w - 42, 'sansb', 14), x + 40, ry + 8, C.text, 'sansb', 14); text(fit(sub, w - 42, 'sans', 12), x + 40, ry + 27, C.dim, 'sans', 12); }, act, o); }
function moveBlock(id, y, hotId, act, o) {
  const m = G.moveInfo(id), dh = paraH(m.desc, SWD - 20, 'sans', 11, 3), h = 46 + dh;
  const body = (x, ry, w) => { const cw2 = chip(m.type, TC[m.type] || 0xcccccc, x, ry + 8, true); text(fit(m.name, w - cw2 - 8, 'sansb', 13), x + cw2 + 6, ry + 7, C.text, 'sansb', 13); text(movePower(id), x, ry + 26, C.dim, 'sans', 11); para(m.desc, x, ry + 41, w, C.dim, 'sans', 11, 3); };
  if (hotId) return li(hotId, y, h, body, act, o);
  body(SX, y - 6, SWD); rect(SX, y + h - 8, SWD, 1, 0x262c4a); return h;
}
function monDetail(m, level, y) {
  const s = G.sp(m.sp), st = G.statsOf(m.sp, level, m.ev);
  mon(m.sp, 'front', m.shiny, SX, y, 64);
  const nw = text(fit((m.shiny ? '✦ ' : '') + s.name, 130, 'sansb', 16), SX + 74, y + 2, C.text, 'sansb', 16); text('Lv ' + level, SX + 80 + nw, y + 6, C.dim, 'sans', 12);
  chips(s.types, SX + 74, y + 26); para(evoText(m.sp) + ' · ' + m.ability, SX + 74, y + 48, SWD - 74, C.dim, 'sans', 12, 2);
  y += 84;
  [['HP', 'hp'], ['Atk', 'atk'], ['Def', 'def'], ['SpA', 'spa'], ['SpD', 'spd'], ['Spe', 'spe']].forEach((k, i) => { const cx = SX + (i + 0.5) * (SWD / 6); textC(st[k[1]], cx, y, C.text, 'sansb', 13); textC(k[0], cx, y + 17, C.dim, 'sans', 11); });
  y += 44;
  (m.moves || []).forEach(id => { y += moveBlock(id, y); });
  return y + 4;
}
function infoCard(y, title, body, edge) {
  const th = title ? 18 : 0, h = th + paraH(body, SWD - 24, 'sans', 12) + 20;
  rect(SX, y, SWD, h, edge || C.panel, 12); rect(SX + 1, y + 1, SWD - 2, h - 2, C.panel, 11);
  if (title) text(fit(title, SWD - 24, 'sansb', 13), SX + 12, y + 9, C.text, 'sansb', 13);
  para(body, SX + 12, y + 10 + th, SWD - 24, title ? C.dim : C.text, 'sans', 12);
  return h + 8;
}
const NAME_MAX = 18;
function nameDone(sh) { ui.gymName = sh.text.trim() || 'My Gym'; savePrefs(); shut(); }
function nameDel(sh) { if (sh.text) sh.text = sh.text.slice(0, -1); else close(); }
const bought = e => { if (e) toast(e); else shut(); };
function drawSheet(sh, peek) {
  const S = G.S; let y;
  if (sh.kind === 'offer') {
    const o = S.shop.offers[sh.index]; if (!o) return 0; const can = S.gold >= o.price, buy = opt => bought(G.buy(sh.index, opt)), wd = offerWords(o);
    const pick = (mons, sub, yy) => { mons.forEach(m => { yy += monLi('pick:' + m.uid, m, yy, G.sp(m.sp).name, sub(m), () => { if (o.kind === 'move') { sh.uid = m.uid; side.focus = null; side.scroll = 0; } else buy({ uid: m.uid }); }, { off: !can, why: 'Not enough coins.' }); }); if (!mons.length) yy += soft('No one on your team can use this.', yy); return yy; };
    const label = s => { text((can ? s : 'Not enough coins').toUpperCase(), SX, y, C.dim, 'sans', 12, 1); y += 22; };
    if (o.sold) { y = sheetTitle(wd.name); y += soft('Bought.', y); return closeBtn(y); }
    if (o.kind === 'mon') {
      y = sheetTitle((o.mon.shiny ? 'Shiny · ' : '') + (o.legend ? 'Legendary · hire' : 'Hire') + ' for ' + num(o.price));
      y += sButton('buy', !can ? 'Not enough coins' : G.hasSpace() ? 'Hire' : 'Team and box are full', y, 'primary', () => buy(), { off: !(can && G.hasSpace()), why: can ? 'Team and box are full.' : 'Not enough coins.' });
      y = monDetail(Object.assign({ moves: G.fullMoves ? [] : [] }, o.mon), S.level, y + 6);
      if (o.mon.shiny) y += infoCard(y, 'Shiny.', 'The same creature in rare colours, and a crowd favourite: every win with a shiny on your team earns 1 extra hype.', 0xffe27a);
    } else if (o.kind === 'egg') {
      const room = S.box.length < G.BOX_CAP; y = sheetTitle('Mystery egg · ' + num(o.price)); egg(SX, y, 64);
      y += Math.max(70, para('A random unevolved recruit' + (S.gymType ? ', nearly always one that fits your gym\'s theme' : '') + '. It goes in the box and hatches after your next battle, with four moves suited to your team\'s level.', SX + 74, y, SWD - 74, C.soft, 'sans', 12) + 10);
      y += sButton('buy', !can ? 'Not enough coins' : room ? 'Buy egg' : 'The box is full', y, 'primary', () => buy(), { off: !(can && room), why: can ? 'The box is full.' : 'Not enough coins.' });
    } else if (o.kind === 'vitamin') {
      const V = G.VITAMINS[o.vit], st = (m, add) => { const ev = Object.assign({}, m.ev); ev[V.stat] = Math.min(252, G.evOf(m, V.stat) + add); return G.statsOf(m.sp, G.monLevel(m), ev)[V.stat]; };
      y = sheetTitle(V.name + ' · ' + num(o.price)); y += soft('Raises ' + V.label + ' for one team member for the rest of the run. Each team member can take three per stat.', y); label('Who takes it?');
      y = pick(G.active().filter(m => G.canVitamin(m, o.vit)), m => V.label + ' ' + st(m, 0) + ' → ' + st(m, G.VITAMIN_EV), y);
    } else if (o.kind === 'train') {
      y = sheetTitle('Training camp · ' + num(o.price)); y += soft('One team member gains ' + G.TRAIN_LEVELS + ' levels above the rest of the team for the rest of the run, up to level 100. It can learn moves and evolve sooner. The price rises each time.', y); label('Who trains?');
      y = pick(G.active().filter(m => G.monLevel(m) < G.MAX_LEVEL), m => 'Lv ' + G.monLevel(m) + ' → Lv ' + Math.min(G.MAX_LEVEL, G.monLevel(m) + G.TRAIN_LEVELS), y);
    } else if (o.kind === 'item') {
      const it = G.itemInfo(o.item); y = sheetTitle(it.name + ' · ' + num(o.price)); y += soft(it.desc, y); label('Who holds it?');
      y = pick(G.active(), m => (m.item ? 'Replaces ' + G.itemInfo(m.item).name + ' (sold for half)' : 'No item'), y);
    } else if (o.kind === 'evo') {
      y = sheetTitle('Evolution · ' + num(o.price)); label('Who evolves?'); let any = false;
      G.active().forEach(m => G.evosNow(m).forEach(e => { any = true; y += monLi('evo:' + m.uid + e.id, m, y, G.sp(m.sp).name + ' → ' + e.name, e.types.join('/') + ' · power ' + G.sp(m.sp).bst + ' → ' + e.bst, () => buy({ uid: m.uid, evo: e.id }), { off: !can, why: 'Not enough coins.' }); }));
      if (!any) y += soft('No one can evolve right now.', y);
      const later = []; G.active().forEach(m => G.evosLater(m).forEach(e => later.push([m, e])));
      if (later.length) { text('NOT READY YET', SX, y + 4, C.dim, 'sans', 12, 1); y += 26; later.forEach(p => { y += monLi('late:' + p[0].uid + p[1].id, p[0], y, G.sp(p[0].sp).name + ' → ' + p[1].name, 'Needs Lv ' + p[1].evoLevel + ' · now Lv ' + G.monLevel(p[0]), null, { off: true, why: 'Its level is too low to evolve.' }); }); }
    } else if (o.kind === 'move') {
      const name = o.mtype === 'Status' ? 'Status move' : o.mtype + '-type move';
      if (!sh.uid) { y = sheetTitle(name + ' · ' + num(o.price)); label('Who learns it?'); y = pick(G.active().filter(m => G.moveCandidates(m, o.mtype).length), m => G.moveCandidates(m, o.mtype).length + ' to choose from', y); }
      else {
        const m = G.findMon(sh.uid), back = () => { if (sh.move) sh.move = null; else sh.uid = null; side.focus = null; side.scroll = 0; };
        if (!sh.move) { y = sheetTitle(G.sp(m.sp).name + ' learns…'); G.moveCandidates(m, o.mtype).forEach(c => { y += moveBlock(c.id, y, 'cand:' + c.id, () => { if (m.moves.length < 4) buy({ uid: sh.uid, move: c.id }); else { sh.move = c.id; side.focus = null; side.scroll = 0; } }); }); }
        else { y = sheetTitle('Replace which move?'); y += moveBlock(sh.move, y) + 8; m.moves.forEach((id, i) => { y += moveBlock(id, y, 'rep:' + i, () => buy({ uid: sh.uid, move: sh.move, slot: i })); }); }
        return y + 4 + sButton('back', 'Back', y + 4, 'plain', back);
      }
    }
    if (!sh.uid) y += sButton('shelf', o.saved ? 'Take it off the saved shelf' : 'Put it on the saved shelf', y + 4, 'plain', () => { toast(G.saveOffer(sh.index) ? 'On the shelf. It stays through rerolls and into the next shop.' : 'Back in the shop.'); shut(); });
    return closeBtn(y);
  }
  if (sh.kind === 'mon') {
    const m = G.findMon(sh.uid); if (!m) return 0;
    if (m.egg) { y = sheetTitle('Egg'); egg(SX, y, 64); y += Math.max(70, para('It hatches after your next battle and joins at your team\'s level with a full set of four moves. Until then it stays in the box.', SX + 74, y, SWD - 74, C.soft, 'sans', 12) + 10); if (!sh.readonly) y += sButton('sell', 'Sell for ' + G.sellValue(m), y, 'danger', () => { toast(G.sell(m.uid)); shut(); }); return closeBtn(y); }
    const inTeam = S.team.some(t => t.uid === m.uid), full = inTeam ? S.box.length >= G.BOX_CAP : S.team.length >= S.teamCap, it = m.item ? G.itemInfo(m.item) : null;
    y = sheetTitle(inTeam ? 'On the team' : 'In the box'); y = monDetail(m, G.monLevel(m), y);
    y += infoCard(y, it ? it.name : '', it ? it.desc : 'No held item.');
    if (sh.readonly) return closeBtn(y);
    if (it) y += sButton('unequip', 'Sell ' + it.name + ' for ' + Math.floor(it.price / 2), y, 'plain', () => { G.removeItem(m.uid); });
    const bw = (SWD - 8) / 2;
    button('tobox', inTeam ? 'Move to box' : 'Move to team', SX, y, bw, 40, 'plain', () => { toast(inTeam ? G.moveToBox(m.uid) : G.moveToTeam(m.uid)); shut(); }, { off: full, why: inTeam ? 'The box is full.' : 'The team is full.' });
    button('sell', 'Sell for ' + G.sellValue(m), SX + bw + 8, y, bw, 40, 'danger', () => { toast(G.sell(m.uid)); shut(); }, { off: G.active().length <= 1, why: 'You need at least one team member.' });
    y += 48;
    const others = inTeam ? S.box : S.team;
    if (others.length) { text('SWAP WITH', SX, y + 4, C.dim, 'sans', 12, 1); y += 26; others.forEach(o => { y += monLi('swap:' + o.uid, o, y, o.egg ? 'Egg' : G.sp(o.sp).name, o.egg ? 'Hatches after your next battle' : G.sp(o.sp).types.join('/'), () => { toast(G.swapMons(m.uid, o.uid)); shut(); }); }); }
    return closeBtn(y);
  }
  if (sh.kind === 'lead') {
    const c = S.challengers[sh.index]; y = sheetTitle('Who leads?');
    y += soft(c.name + ' · ' + (c.types ? c.types.join(', ') : 'mixed types') + ' · ' + c.size + ' on team · Lv ' + c.level + (c.evs ? ' · stat-trained' : '') + (c.team.some(m => m.shiny) ? ' · ✦ brings a shiny' : ''), y);
    S.team.forEach(m => { y += monLi('lead:' + m.uid, m, y, G.sp(m.sp).name + (m.half ? ' · half HP' : ''), G.sp(m.sp).types.join('/') + ' · Lv ' + G.monLevel(m), () => { G.startBattle(sh.index, m.uid); shut(); }); });
    return closeBtn(y, 'Back');
  }
  if (sh.kind === 'switch') {
    const v = G.playerView(); y = sheetTitle(v.forceSwitch ? 'Send in' : 'Switch to');
    v.team.forEach(p => { const m = G.findMon(p.uid) || { sp: p.id }; y += monLi('sw:' + p.pos, { sp: p.id, shiny: m.shiny }, y, p.name + (p.status ? ' · ' + p.status.toUpperCase() : ''), p.fainted ? 'Fainted' : p.active ? 'In battle' : p.hp + ' / ' + p.maxhp + ' HP · ' + p.types.join('/'), () => runTurn('switch ' + p.pos), { off: p.fainted || p.active, why: p.fainted ? 'It has fainted.' : 'It is already in battle.' }); });
    return v.forceSwitch ? y : closeBtn(y);
  }
  if (sh.kind === 'foeinfo') {
    const v = G.playerView(), f = v.foe, me = v.me, B = G.B, mine = G.findMon(me.uid); y = sheetTitle('Details');
    y += infoCard(y, 'Foe ' + f.name + ' · Lv ' + f.level, f.types.join('/') + ' · Ability: ' + f.ability + (B.ch.twist ? ' · Twist: ' + G.TWISTS[B.ch.twist].desc : ''));
    y += infoCard(y, 'Your ' + me.name, 'Ability: ' + me.ability + (me.item ? ' · Held: ' + me.item : ''));
    if (mine) mine.moves.forEach(id => { y += moveBlock(id, y + 6) + 6; });
    return closeBtn(y + 6);
  }
  if (sh.kind === 'moveinfo') {
    const v = G.playerView(), m = v.moves.find(q => q.index === ui.moveSel); if (!m) return 0;
    const info = G.moveInfo(m.id), e = m.eff; y = sheetTitle(m.name);
    const cw2 = chip(m.type, TC[m.type] || 0xcccccc, SX, y); y += 24; void cw2;
    y += soft((m.cat === 'Status' ? 'Status move' : m.cat + ' · power ' + (m.power || 'varies')) + ' · ' + (info.acc ? 'accuracy ' + info.acc + '%' : 'never misses') + ' · PP ' + m.pp + '/' + m.maxpp, y, 12);
    y += soft(info.desc, y);
    const effLine = e === null ? '' : e === 0 ? 'No effect on the foe\'s ' + v.foe.name + '.' : e > 1 ? 'Super effective on the foe\'s ' + v.foe.name + ' (×' + e + ').' : e < 1 ? 'Not very effective on the foe\'s ' + v.foe.name + ' (×' + e + ').' : 'Normal damage on the foe\'s ' + v.foe.name + '.';
    if (effLine) y += soft(effLine, y, 12);
    return closeBtn(y);
  }
  if (sh.kind === 'sigpick') {
    const opts = G.signatureOptions(); y = sheetTitle(ui.gymName + '\'s signature move');
    y += soft('Every gym is known for one move. Yours hits 20% harder for anyone on your team who knows it, finishing a battle with it earns hype, and it goes on your trading card. ' + (S.gymType ? 'A ' + S.gymType + ' gym picks a ' + S.gymType + ' move. ' : '') + 'It cannot be changed this run.', y, 12);
    y += sButton('sigskip', sh.first ? 'Decide later' : 'Close', y, 'plain', () => { G.skipSignature(); shut(); });
    opts.forEach(o => {
      const who = o.known.length ? 'Known by ' + o.known.join(', ') : o.learn.length ? 'No one knows it yet · ' + o.learn.join(', ') + ' can learn it' : 'No one on your team can learn it yet';
      const m = G.moveInfo(o.id), wl = wrap(who, SWD - 20, 'sans', 11).slice(0, 2);
      y += li('sig:' + o.id, y, 48 + wl.length * 15, (x, ry, w) => { const cw2 = chip(m.type, TC[m.type] || 0xcccccc, x, ry + 8, true); text(fit(m.name, w - cw2 - 8, 'sansb', 13), x + cw2 + 6, ry + 7, C.text, 'sansb', 13); text(movePower(o.id), x, ry + 26, C.dim, 'sans', 11); wl.forEach((l, k) => text(l, x, ry + 41 + k * 15, o.known.length ? C.good : C.dim, 'sans', 11)); }, () => open({ kind: 'sig', move: o.id, back: sh }));
    });
    if (!opts.length) y += soft('There is no suitable move to choose.', y);
    return y;
  }
  if (sh.kind === 'sig') {
    y = sheetTitle('Signature move'); y += moveBlock(sh.move, y) + 8;
    y += soft('Make this the move ' + ui.gymName + ' is known for? It hits 20% harder for anyone on your team who knows it. It cannot be changed this run.', y);
    y += sButton('sigyes', 'Make it the signature', y, 'primary', () => { const e = G.setSignature(sh.move); toast(e || 'Signature move set.'); if (e) close(); else shut(); });
    return closeBtn(y, 'Back');
  }
  if (sh.kind === 'gyminfo') {
    const ri = G.rankIndex(S.hype); y = sheetTitle(ui.gymName);
    y += infoCard(y, G.START_BADGES > 1 ? 'Badges: ' + S.badges + ' of ' + G.START_BADGES + ' left.' : 'Your badge is on the wall.', G.START_BADGES > 1 ? 'A challenger who beats you takes one. The gym closes when the last is gone.' : 'A challenger who beats you takes it, and the gym closes.');
    y += infoCard(y, 'Hype: ' + S.hype + '.', 'Every win adds 1. More for no faints, an upset, finishing on ' + (S.gymType ? 'a ' + S.gymType + ' move or ' : '') + 'your signature move, beating a returning rival, a shiny on the team, every third win in a row, and 3 for passing a League inspection. Hype never goes down.');
    G.RANKS.forEach((r, i) => { y += infoCard(y, r.name + (i <= ri ? ' · reached' : ' · hype ' + r.at), r.perk, i <= ri ? C.gold : C.panel); });
    if (S.sig) y += infoCard(y, 'Signature move', G.moveInfo(S.sig).name + ' (20% stronger for your team).');
    else y += sButton('sigpick', 'Choose a signature move', y, 'gold', () => open({ kind: 'sigpick' }));
    return closeBtn(y);
  }
  if (sh.kind === 'name') {
    y = sheetTitle('Gym name?');
    // The name so far, a dash under each of its eighteen places.
    rect(SX + 3, y + 3, SWD, 54, C.black, 10); rect(SX, y, SWD, 54, C.ink, 10); rect(SX + 2, y + 2, SWD - 4, 50, C.cream, 8);
    px('Gym leader\'s sign', SX + 10, y + 8, C.slate, 9); pxR(sh.text.length + '/' + NAME_MAX, SX + SWD - 10, y + 8, C.slate, 9);
    const step = (SWD - 20) / NAME_MAX;
    for (let i = 0; i < NAME_MAX; i++) { const cx = SX + 10 + i * step; if (i < sh.text.length) textC(sh.text[i], cx + step / 2, y + 22, C.navy, 'sansb', 16); rect(cx + 2, y + 44, step - 4, 2, i === sh.text.length ? C.rust : i < sh.text.length ? C.navy : 0xb9b39c); }
    y += 64;
    const letters = (sh.lower ? 'abcdefghijklmnopqrstuvwxyz' : 'ABCDEFGHIJKLMNOPQRSTUVWXYZ') + "0123456789 -'.!&", cols = 14, cw = (SWD - 8) / cols, rh = 30, rows = Math.ceil(letters.length / cols);
    rect(SX, y, SWD, rows * rh + 8, C.ink, 10); rect(SX + 2, y + 2, SWD - 4, rows * rh + 4, 0x27305d, 8);
    for (let i = 0; i < letters.length; i++) {
      const ch = letters[i], kx = SX + 4 + (i % cols) * cw, ky = y + 4 + Math.floor(i / cols) * rh;
      const on = hot('k:' + i, kx, ky, cw, rh, () => { if (sh.text.length < NAME_MAX) sh.text += ch; else toast('That is as long as the sign goes.'); });
      if (on) { rect(kx + 1, ky + 1, cw - 2, rh - 2, C.ink, 6); rect(kx + 3, ky + 3, cw - 6, rh - 6, C.gold, 4); }
      if (ch === ' ') rect(kx + cw / 2 - 7, ky + 20, 14, 2, on ? C.ink : C.text); else textC(ch, kx + cw / 2, ky + 6, on ? C.ink : C.text, 'sansb', 14);
    }
    y += rows * rh + 16;
    const bw = (SWD - 16) / 3;
    button('case', sh.lower ? 'ABC' : 'abc', SX, y, bw, 34, 'plain', () => { sh.lower = !sh.lower; });
    button('del', 'Del', SX + bw + 8, y, bw, 34, 'plain', () => nameDel(sh));
    button('ok', 'OK', SX + 2 * (bw + 8), y, bw, 34, 'gold', () => nameDone(sh));
    y += 42;
    pxC('B delete · Select abc · Start OK', SW / 2, y, C.dim, 8);
    return y + 12;
  }
  if (sh.kind === 'help') {
    y = sheetTitle('How it works');
    y += soft('Buy team members, evolutions, moves and items in the shop, then lock your team. Only then do three challengers show up: let one in and fight. Everyone heals between battles. Every fourth battle is a League inspection with a twist, announced ahead.', y, 12);
    y += soft(G.START_BADGES > 1 ? 'You have ' + G.START_BADGES + ' badges: a challenger who beats you takes one, and the gym closes when the last is gone.' : 'Your gym has one badge: a challenger who beats you takes it, and the gym closes.', y, 12);
    y += soft('Wins build hype, which raises your gym\'s rank and opens ticket sales, legendaries and a bigger shop.', y, 12);
    y += soft('Buttons: A chooses, B goes back, Start presses the gold button, L and R turn the page. In the shop, X moves a team member between team and box and Y saves a card for later. In battle, X is Team and Y is Details.', y, 12);
    return closeBtn(y);
  }
  if (sh.kind === 'log') {
    y = sheetTitle('Battle log');
    G.B.lines.slice(-80).forEach(l => {
      const turn = l.c === 'turn', f = turn ? 'px' : 'sans', z = turn ? 10 : 12, c = turn ? C.gold : l.c === 'p2' ? C.bad : l.c === 'info' ? C.good : C.text;
      if (turn) y += 6;
      wrap(turn ? l.t.toUpperCase() : l.t, SWD, f, z).forEach(r => { if (seen(y, 16)) text(r, SX, y, c, f, z); y += 16; });
    });
    return closeBtn(y + 8);
  }
  if (sh.kind === 'quit') {
    y = sheetTitle('Quit this run?'); y += soft('The run ends now with ' + S.stats.wins + ' battle' + (S.stats.wins === 1 ? '' : 's') + ' won.', y);
    y += sButton('quityes', 'End the run', y, 'danger', () => { G.abandonRun(); shut(); });
    return closeBtn(y);
  }
  if (sh.kind === 'gymtypes') {
    y = sheetTitle('Gym type'); y += soft('A typed gym\'s team, recruits and eggs fit its theme. Mixed takes any type.', y);
    const all = [''].concat(G.GYM_TYPES), bw = (SWD - 25) / 6;
    all.forEach((t, i) => {
      const bx = SX + (i % 6) * (bw + 5), by = y + Math.floor(i / 6) * 45, col = t ? TC[t] : C.cream, sel = ui.gymType === t;
      const on = hot('type:' + t, bx, by, bw, 40, () => { ui.gymType = t; savePrefs(); shut(); });
      rect(bx, by, bw, 40, sel ? C.ink : col, 8); rect(bx + 2, by + 2, bw - 4, 36, sel ? col : C.panel, 6);
      pxC(t || 'Mixed', bx + bw / 2, by + 14, sel ? C.ink : col, 8, sel);
      if (on || sel) stroke(bx - 2, by - 2, bw + 4, 44, on ? C.text : C.gold, 10, 2);
    });
    return closeBtn(y + Math.ceil(all.length / 6) * 45 + 6);
  }
  if (sh.kind === 'trainers') {
    const n = Rom.loaded ? Rom.trainerCount() : 0; y = sheetTitle('Character art');
    if (!n) { trainer(0, SX, y, 64); y += Math.max(70, para('This is the placeholder. Put your own Emerald in Games/GBA on the card to choose from its trainer pictures.', SX + 74, y, SWD - 74, C.soft, 'sans', 12) + 10); return closeBtn(y); }
    const bw = (SWD - 32) / 5;
    for (let i = 0; i < n; i++) {
      const bx = SX + (i % 5) * (bw + 8), by = y + Math.floor(i / 5) * 80, sel = i === ui.trainerPic % n;
      const on = hot('tr:' + i, bx, by, bw, 72, () => { ui.trainerPic = i; savePrefs(); shut(); });
      if (!peek || i < 9) { rect(bx, by, bw, 72, sel ? C.gold : C.ink, 8); rect(bx + 3, by + 3, bw - 6, 66, sel ? 0x55639a : 0x3b477a, 5); if (seen(by, 72)) trainer(i, bx + bw / 2 - 32, by + 4, 64); if (on) stroke(bx - 3, by - 3, bw + 6, 78, C.text, 10, 3); }
    }
    return closeBtn(y + Math.ceil(n / 5) * 80 + 6);
  }
  if (sh.kind === 'achievements') {
    const got = G.meta.ach || {}; y = sheetTitle('Achievements · ' + G.ACHIEVEMENTS.filter(a => got[a.id]).length + ' of ' + G.ACHIEVEMENTS.length);
    y += soft('Earned across all your runs on this device.', y);
    y = closeBtn(y);
    [['Gym owner', false], ['Oddities', true]].forEach(part => {
      const rows = G.ACHIEVEMENTS.filter(a => !!a.odd === part[1]).sort((a, b) => !!got[b.id] - !!got[a.id]);
      text((part[0] + ' · ' + rows.filter(a => got[a.id]).length + ' of ' + rows.length).toUpperCase(), SX, y + 6, C.dim, 'sans', 12, 1); y += 28;
      rows.forEach(a => { const h = paraH(a.desc, SWD - 24, 'sans', 12) + 38; if (seen(y, h)) { rect(SX, y, SWD, h, got[a.id] ? C.gold : C.panel2, 12); rect(SX + 1, y + 1, SWD - 2, h - 2, got[a.id] ? C.panel : C.panel2, 11); text((got[a.id] ? '★ ' : '') + a.name, SX + 12, y + 9, got[a.id] ? C.text : C.dim, 'sansb', 13); para(a.desc, SX + 12, y + 28, SWD - 24, C.dim, 'sans', 12); } y += h + 8; });
    });
    return y;
  }
  return 0;
}

// ---------- the frame ----------
const views = {
  title: { page: titlePage, bar: titleBar, start: beginRun },
  shop: { page: shopPage, bar: shopBar, start: () => toast(G.lockTeam()) },
  challengers: { page: challengerPage },
  battle: { page: battlePage },
  over: { page: overPage, bar: overBar, start: () => { G.S = null; } }
};
function sync() { const name = rootName(); if (name !== ui.root) { ui.root = name; ui.sheet = null; page.scroll = 0; page.focus = null; side.scroll = 0; side.focus = null; if (name === 'battle') { ui.moveSel = 1; ui.play = null; } } return views[name]; }
function draw() {
  for (let pass = 0; pass < 6; pass++) {
    const view = sync(), barH = view.bar ? BAR : 0;
    slot.clip(); OX = 0; OY = 0; rect(0, 0, PW, SCREEN_H, C.bg);
    Z = page; page.hots = []; page.active = !ui.sheet; page.viewH = SCREEN_H - barH; page.top = 0;
    clipTo(0, 0, PW, page.viewH); OY = -page.scroll; page.contentH = view.page();
    if (view.bar) { clipTo(0, SCREEN_H - barH, PW, barH); OY = 0; view.bar(); }
    slot.clip(); OY = 0;
    let grew = false;
    side.hots = []; side.active = !!ui.sheet;
    if (ui.sheet) {
      rect(0, 0, PW, SCREEN_H, 0x05070f, 0, 0.72);
      const bh = Math.max(70, Math.min(SCREEN_H - 16, side.contentH || 220)), by = Math.round((SCREEN_H - bh) / 2), bx = (PW - SW) / 2;
      rect(bx + 2, by + 3, SW + 4, bh + 4, C.black, 14); rect(bx - 2, by - 2, SW + 4, bh + 4, C.line, 14); rect(bx, by, SW, bh, C.bg, 12);
      Z = side; side.viewH = bh; side.top = by; side.x = bx; side.w = SW;
      clipTo(bx, by, SW, bh); OX = bx; OY = by - side.scroll;
      const h = drawSheet(ui.sheet) + 10;
      OX = 0; OY = 0;
      if (h > bh) { const track = bh - 12, len = Math.max(16, track * bh / h); rect(bx + SW - 6, by + 6 + (track - len) * Math.min(1, side.scroll / (h - bh)), 3, len, C.line, 2); }
      slot.clip();
      if (h !== side.contentH) { side.contentH = h; grew = true; }
    }
    if (ui.toast) { const lines = wrap(ui.toast, PW - 56, 'sans', 13), h = lines.length * 18 + 16, ty = SCREEN_H - barH - h - 8; rect(16, ty, PW - 32, h, C.bad, 10); rect(17, ty + 1, PW - 34, h - 2, 0x2a1f25, 9); lines.forEach((l, i) => textC(l, PW / 2, ty + 8 + i * 18, C.text, 'sans', 13)); }
    const a = settle(page, page.viewH), b = ui.sheet ? settle(side, side.viewH) : false;
    if (!a && !b && !grew) break;
  }
}
function keys(p, rep) {
  const view = sync(), z = ui.sheet ? side : page, f = z.hots.find(h => h.id === z.focus);
  if (ui.root === 'battle' && ui.play) { if (p & (BTN.B | BTN.START)) { const pl = ui.play; while (pl.i < pl.lines.length) { const ln = pl.lines[pl.i++]; if (ln.ev) applyEv(pl.d, ln.ev); } endPlay(); } else if (p & BTN.A) stepPlay(); return; }
  if (rep & BTN.UP) move(z, 0, -1);
  if (rep & BTN.DOWN) move(z, 0, 1);
  if (p & BTN.LEFT) move(z, -1, 0);
  if (p & BTN.RIGHT) move(z, 1, 0);
  if (p & BTN.L) turnPage(z, -1);
  if (p & BTN.R) turnPage(z, 1);
  if (ui.sheet && ui.sheet.kind === 'name' && p & (BTN.B | BTN.START | BTN.SELECT)) { if (p & BTN.START) nameDone(ui.sheet); else if (p & BTN.B) nameDel(ui.sheet); else ui.sheet.lower = !ui.sheet.lower; return; }
  if (p & BTN.A && f) { if (f.act) f.act(); else if (f.sheet && !ui.sheet) open(Object.assign({}, f.sheet)); }
  else if (p & BTN.B) { if (ui.sheet) { const v = ui.root === 'battle' && G.B && !G.B.done ? G.playerView() : null; if (ui.sheet.kind === 'sigpick' && ui.sheet.first) { G.skipSignature(); shut(); } else if (!(v && v.forceSwitch && ui.sheet.kind === 'switch')) close(); } }
  else if (p & BTN.X && !ui.sheet) { if (f && f.x_) f.x_(); else if (ui.root === 'battle' && G.B && !G.B.done) open({ kind: 'switch' }); }
  else if (p & BTN.Y && !ui.sheet) { if (f && f.y_) f.y_(); else if (ui.root === 'battle' && G.B && !G.B.done) open({ kind: 'foeinfo' }); }
  else if (p & BTN.START && !ui.sheet && view.start) view.start();
}
globalThis.frame = (held, pressed) => {
  let rep = pressed;
  if (held & (BTN.UP | BTN.DOWN)) { ui.hold++; if (ui.hold > 18 && ui.hold % 5 === 0) rep |= held & (BTN.UP | BTN.DOWN); } else ui.hold = 0;
  const now = Date.now();
  if (ui.toast && now > ui.toastUntil) { ui.toast = ''; ui.dirty = true; }
  if (ui.play && now >= ui.play.next) stepPlay();
  if (pressed || rep) { keys(pressed, rep); ui.dirty = true; }
  if (ui.dirty) { ui.dirty = false; draw(); }
};

loadPrefs();
try { const buf = slot.rom(); if (buf) { const r = Rom.load(buf); if (!r.ok) console.log('rom: ' + r.error); } } catch (e) { console.log('rom: ' + e); }
})();
