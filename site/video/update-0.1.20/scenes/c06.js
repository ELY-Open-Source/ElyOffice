// ElyTable: status figures, a note, a pivot field.
import { kit as k } from '../lib/kit/index.js';
import { chapter } from './chapter.js';
import { reveal, settle } from './util.js';

const X = 160;
const Y = 80;
const T = { from: 31.0, to: 31.5, menu: 32.25, note: 32.75, up: 34.0 };
const thin = { w: 0.42 };
const ui = { w: 0.75 };
const small = (s, x, y, o = {}) => k.text(s, { x, y, size: 28, w: 0.7, ...o });
const at = (list, on) => list.map((s) => ({ ...s, show: on ? [0, 1] : [0, 0] }));
const pop = (list, a, t) => (t >= a ? reveal(list, k.ease.out(k.span(t, a, a + 0.25))) : at(list, false));

const frame = k.window(X, Y, 1600, 920, { title: 'Sales.xlsx', titleSize: 28, bar: 56, w: 0.8 });

// The grid: A, B, C over six rows.
const G = { x: 200, y: 170, row: 70, cols: [260, 560, 780, 1000] };
const rowY = (r) => G.y + G.row * r;
const grid = [
  k.stroke(Array.from({ length: 8 }, (_, i) => (i % 2 ? [[G.cols[3], rowY(i)], [G.x, rowY(i)]] : [[G.x, rowY(i)], [G.cols[3], rowY(i)]])).flat(), thin),
  k.stroke(G.cols.slice(0, 3).flatMap((x, i) => (i % 2 ? [[x, rowY(7)], [x, G.y]] : [[x, G.y], [x, rowY(7)]])), thin),
];
const heads = ['A', 'B', 'C'].flatMap((c, i) => small(c, (G.cols[i] + G.cols[i + 1]) / 2, G.y + 46, { align: 'center' }));
const VALUES = [['Region', 'Units'], ['North', '4'], ['South', '9'], ['East', '5'], ['West', '6']];
const cells = VALUES.flatMap(([a, b], r) => [...small(a, G.cols[0] + 18, rowY(r + 1) + 46), ...small(b, G.cols[2] - 18, rowY(r + 1) + 46, { align: 'right' })]);
const pick = (t) => {
  const u = k.ease.inOut(k.span(t, T.from, T.to));
  const s = k.rect(G.cols[1], rowY(2), G.cols[2] - G.cols[1], G.row * (1 + 3 * u), { w: 1.3 });
  return { ...s, show: t >= T.from ? [0, 1] : [0, 0] };
};

// The status bar under the sheet.
const bar = k.line(X, 930, X + 1600, 930, thin);
const figures = small('Average 6  Filled 4  Sum 24', 1000, 974);

// Show Note on A2: the box stays on the sheet.
const MENU = { x: 400, y: 330 };
const menu = [k.rect(MENU.x, MENU.y, 240, 72, { ...ui, r: 10 }), ...small('Show Note', MENU.x + 24, MENU.y + 46)];
const NOTE = { x: 300, y: 690, w: 380, h: 110 };
const note = [k.stroke([[G.cols[1] - 6, rowY(2) + 6], [NOTE.x + 40, NOTE.y]], { w: 0.6 }),
  k.rect(NOTE.x, NOTE.y, NOTE.w, NOTE.h, { ...ui, r: 6 }), ...small('Counted on Friday', NOTE.x + 22, NOTE.y + 64)];
const corner = k.poly([[G.cols[1] - 16, rowY(2)], [G.cols[1], rowY(2)], [G.cols[1], rowY(2) + 16]], { w: 1.2, closed: true });

// The pivot panel: Rows, Region over Product, Product moves up.
const P = { x: 1120, y: 200, w: 560 };
const panel = [k.rect(P.x, P.y, P.w, 560, { ...ui, r: 10 }), ...small('Pivot Table', P.x + 24, P.y + 50), ...small('Rows', P.x + 24, P.y + 130)];
const field = (s, slot) => [k.rect(P.x + 24, P.y + 160 + slot * 76, P.w - 48, 60, { ...ui, r: 8 }), ...small(s, P.x + 46, P.y + 200 + slot * 76)];
const UP = { x: P.x + 24, y: P.y + 340 };
const upButton = [k.rect(UP.x, UP.y, 190, 56, { ...ui, r: 10 }), ...small('Move Up', UP.x + 30, UP.y + 38)];
const UP_AT = [UP.x + 95, UP.y + 28];

const sheet = {
  t0: 30.75,
  t1: 31.0,
  strokes(t) {
    const swap = settle(t - T.up, 16, 8);
    const slide = (list, d) => k.move(list, { y: d * 76 * swap });
    return [
      ...frame, ...grid, ...heads, ...cells, pick(t), bar, ...pop(figures, T.to, t), corner,
      ...at(menu, t >= T.menu && t < T.note + 0.125), ...pop(note, T.note, t),
      ...panel, ...slide(field('Region', 0), 1), ...slide(field('Product', 1), -1), ...upButton,
    ];
  },
  // Select B2:B5, right-click A2, Show Note, Move Up.
  cursor(t, tip, to) {
    const a2 = [G.cols[0] + 140, rowY(2) + 35];
    return k.keys(t, [
      [this.t1, tip], [T.to, [(G.cols[1] + G.cols[2]) / 2, rowY(5) + 35], 'inOut'], [T.menu, a2, 'inOut'], [32.5, a2],
      [T.note, [MENU.x + 100, MENU.y + 36]], [33.5, [MENU.x + 100, MENU.y + 36]], [T.up, UP_AT, 'inOut'], [35.0, UP_AT], [35.75, to, 'inOut'],
    ]);
  },
  clicks: [[T.from, (G.cols[1] + G.cols[2]) / 2, rowY(2) + 35], [T.menu, G.cols[0] + 140, rowY(2) + 35], [T.note, MENU.x + 100, MENU.y + 36], [T.up, ...UP_AT]],
  cam: { x: 960, y: 540, w: 1820 },
};

export default chapter({ id: 'c06', start: 30, end: 36, app: 'table', parts: [sheet] });
