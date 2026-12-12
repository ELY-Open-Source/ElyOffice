// ElyPDF highlights: six colours by the highlighter; right-click recolours.
import { kit as k } from '../lib/kit/index.js';
import { chapter } from './chapter.js';
import { dot, ghost, reveal } from './util.js';

const X = 160;
const Y = 80;
const T = { open: 19.25, pick: 19.875, from: 20.25, to: 21.125, menu: 22.0, change: 22.5, recolour: 23.0 };
const thin = { w: 0.45 };
const ui = { w: 0.75 };
const small = (s, x, y, o = {}) => k.text(s, { x, y, size: 38, w: 0.7, ...o });
const at = (list, on) => list.map((s) => ({ ...s, show: on ? [0, 1] : [0, 0] }));
const pop = (list, a, t, d = 0.25) => (t >= a ? reveal(list, k.ease.out(k.span(t, a, a + d))) : at(list, false));
// Closed items stay unseen, so later inks draw wet.
const shown = (list, a, b, t) => ghost(pop(list, a, t), k.span(t, b, b + 0.125));

// Yellow, green, cyan, pink, orange, violet as app inks.
const SIX = ['tree', 'table', 'mark', 'pdf', 'show', 'mail'];

const frame = k.window(X, Y, 1600, 920, { title: 'Results.pdf', titleSize: 36, bar: 56, w: 0.8 });
const rule = k.line(X, 200, X + 1600, 200, thin);
const pageBox = [k.rect(220, 147, 56, 42, { ...ui, r: 6 }), ...small('1', 248, 181, { align: 'center' }), ...small('of 12', 292, 181)];

// The highlighter and its swatch on the toolbar.
const PEN = { x: 1440, y: 168 };
const marker = k.poly([[PEN.x - 14, PEN.y + 16], [PEN.x - 4, PEN.y - 18], [PEN.x + 8, PEN.y - 18], [PEN.x + 14, PEN.y + 16]], { ...ui, closed: true });
const SWATCH = [1500, 168];
const ring = k.circle(SWATCH[0], SWATCH[1], 17, ui);
const zoom = small('100%', 1560, 181);

// The page: two lines get highlights.
const page = k.rect(300, 230, 820, 740, { w: 0.8 });
const L = 360;
const title = k.text('Results', { x: L, y: 320, size: 48, w: 1.0 });
const LINE1 = 'Sales rose in every region.';
const LINE2 = 'The north grew fastest.';
const line1 = k.text(LINE1, { x: L, y: 420, size: 36, w: 0.8 });
const line2 = k.text(LINE2, { x: L, y: 620, size: 36, w: 0.8 });
const filler = [[500, 1040], [550, 980], [700, 1020], [760, 900], [860, 1000]].map(([y, x1]) => k.line(L, y, x1, y, thin));
const W1 = k.measure(LINE1, { size: 36 }).w;
const W2 = k.measure(LINE2, { size: 36 }).w;
const band = (y, w, app) => k.rect(L - 10, y - 38, Math.max(4, w + 20), 52, { w: 1.1, r: 6, app });

// The palette under the swatch: six dots.
const PAL = { x: 1270, y: 220, w: 460, h: 100 };
const spot = (i) => [PAL.x + 50 + i * 72, PAL.y + 50];
const palette = (x, y) => {
  const dx = x - PAL.x;
  const dy = y - PAL.y;
  return [k.rect(x, y, PAL.w, PAL.h, { ...ui, r: 12 }),
    ...SIX.map((app, i) => dot(spot(i)[0] + dx, spot(i)[1] + dy, 20, { app, w: 1.4 }))];
};
const chosen = (i, dy = 0) => k.circle(spot(i)[0], spot(i)[1] + dy, 28, { w: 1.1 });

// The highlight's menu, then the annotation panel.
const MENU = { x: 760, y: 440 };
const menu = [k.rect(MENU.x, MENU.y, 320, 140, { ...ui, r: 10 }), ...small('Change Color…', MENU.x + 24, MENU.y + 54), ...small('Delete Highlight', MENU.x + 24, MENU.y + 116)];
const SIDE = { y: 420 };
const side = [...small('Annotations', 1270, SIDE.y), k.rect(1270, SIDE.y + 30, 460, 60, { ...ui, r: 8 }), ...small('Highlight', 1294, SIDE.y + 73)];
const sideDy = SIDE.y + 110 - PAL.y;

const AIM = {
  swatch: SWATCH, green: spot(1), from: [L - 6, 610], to: [L + W2 + 6, 610], band: [L + 200, 410],
  change: [MENU.x + 130, MENU.y + 42], pink: [spot(3)[0], spot(3)[1] + sideDy],
};

const pdf = {
  t0: 18.75,
  t1: 19.125,
  strokes(t) {
    const drag = k.ease.inOut(k.span(t, T.from, T.to));
    return [
      ...frame, rule, ...pageBox, marker, ring, ...zoom, page, ...title, ...line1, ...line2, ...filler,
      ...shown(palette(PAL.x, PAL.y), T.open, T.pick + 0.125, t), ...shown([chosen(0)], T.open, T.pick, t), ...shown([chosen(1)], T.pick, T.pick + 0.125, t),
      ...shown(menu, T.menu, T.change + 0.0625, t),
      ...pop(side, T.change, t), ...shown(palette(PAL.x, PAL.y + sideDy), T.change + 0.125, 23.5, t), ...shown([chosen(3, sideDy)], T.recolour, 23.5, t),
      // Old inks kept unseen; new ones draw wet after them.
      ...ghost([dot(SWATCH[0], SWATCH[1], 11, { app: 'tree', w: 1.4 })], k.span(t, T.pick, T.pick + 0.125)),
      ...ghost([band(420, W1, 'tree')], k.span(t, T.recolour, T.recolour + 0.125)),
      ...pop([dot(SWATCH[0], SWATCH[1], 11, { app: 'table', w: 1.4 })], T.pick + 0.125, t),
      { ...band(620, W2 * drag, 'table'), show: t >= T.from ? [0, 1] : [0, 0] },
      ...pop([band(420, W1, 'pdf')], T.recolour + 0.0625, t),
    ];
  },
  // Swatch, green, drag a line, right-click the yellow, recolour pink.
  cursor(t, tip, to) {
    return k.keys(t, [
      [this.t1, tip], [T.open, AIM.swatch, 'out'], [19.5, AIM.swatch], [T.pick, AIM.green, 'inOut'], [20.0, AIM.green],
      [T.from, AIM.from, 'inOut'], [T.to, AIM.to, 'inOut'], [21.375, AIM.to], [T.menu, AIM.band, 'inOut'], [22.125, AIM.band],
      [T.change, AIM.change, 'inOut'], [22.625, AIM.change], [T.recolour, AIM.pink, 'inOut'], [23.25, AIM.pink], [23.75, to, 'inOut'],
    ]);
  },
  clicks: [[T.open, ...AIM.swatch], [T.pick, ...AIM.green], [T.from, ...AIM.from], [T.menu, ...AIM.band], [T.change, ...AIM.change], [T.recolour, ...AIM.pink]],
  cam: { x: 960, y: 540, w: 1760 },
};

export default chapter({ id: 'c04', start: 18, end: 24, app: 'pdf', parts: [pdf] });
