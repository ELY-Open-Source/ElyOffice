// ElyTable on Windows: CSV files open from Recent and directly.
import { kit as k } from '../lib/kit/index.js';
import { chapter } from './chapter.js';
import { page, reveal, scale } from './util.js';

const X = 330;
const Y = 80;
const T = { recent: 32.0, open: 32.25, direct: 34.0, second: 34.375 };
const thin = { w: 0.42 };
const ui = { w: 0.75 };
const small = (s, x, y, o = {}) => k.text(s, { x, y, size: 38, w: 0.7, ...o });
const at = (list, on) => list.map((s) => ({ ...s, show: on ? [0, 1] : [0, 0] }));
const pop = (list, a, t, d = 0.375) => (t >= a ? reveal(list, k.ease.out(k.span(t, a, a + d))) : at(list, false));

// A file glyph scaled s about its centre.
const fileIcon = (cx, cy, s, o) => scale([page(cx - 10, cy - 13, o)], s, cx, cy)[0];

const frame = k.window(X, Y, 1440, 920, { title: 'ElyTable', titleSize: 36, bar: 56, w: 0.8 });

// The start page: Home, New, Open…, then Recent.
const nav = [['Home', 220], ['New', 290], ['Open…', 360]].flatMap(([s, y]) => small(s, X + 50, y));
const navRule = k.line(X + 230, Y + 56, X + 230, Y + 920, thin);
const R = { x: X + 290, y: 220 };
const recentHead = k.text('Recent', { x: R.x, y: R.y, size: 40, w: 0.9 });
const FILES = ['Sales.csv', 'Budget.xlsx', 'Stock.csv'];
const rows = FILES.flatMap((f, i) => [fileIcon(R.x + 14, R.y + 76 + i * 90, 1.4, ui), ...small(f, R.x + 50, R.y + 86 + i * 90)]);
const SALES = [R.x + 110, R.y + 76];

// A sheet: tabs, a grid and values.
const TAB_Y = 146;
const tab = (s, x, w, bold) => [k.rect(x, TAB_Y, w, 50, { w: bold ? 1.1 : 0.75, r: 8 }), ...small(s, x + 22, TAB_Y + 38)];
const G = { x: X + 40, y: 230, row: 70, cols: [X + 40, X + 120, X + 480, X + 760, X + 1040] };
const rowY = (r) => G.y + G.row * r;
const grid = [
  k.stroke(Array.from({ length: 10 }, (_, i) => (i % 2 ? [[G.cols[4], rowY(i)], [G.x, rowY(i)]] : [[G.x, rowY(i)], [G.cols[4], rowY(i)]])).flat(), thin),
  k.stroke(G.cols.flatMap((x, i) => (i % 2 ? [[x, rowY(9)], [x, G.y]] : [[x, G.y], [x, rowY(9)]])), thin),
];
const heads = ['A', 'B', 'C'].flatMap((c, i) => small(c, (G.cols[i + 1] + G.cols[i + 2]) / 2, G.y + 48, { align: 'center' }));
const nums = [1, 2, 3, 4, 5].flatMap((n, r) => small(String(n), (G.cols[0] + G.cols[1]) / 2, rowY(r + 1) + 48, { align: 'center' }));
const table = (vals) => vals.flatMap(([a, b], r) => [...small(a, G.cols[1] + 20, rowY(r + 1) + 48), ...small(b, G.cols[3] - 20, rowY(r + 1) + 48, { align: 'right' })]);
const sales = table([['Region', 'Units'], ['North', '42'], ['South', '35'], ['East', '28'], ['West', '31']]);
const stock = table([['Item', 'Count'], ['Pens', '40'], ['Paper', '12'], ['Ink', '7'], ['Tape', '19']]);

// Stock.csv on the desktop, opened directly.
const ICON = { x: 215, y: 480 };
const desk = [fileIcon(ICON.x, ICON.y, 2.6, { w: 1.0 }), ...small('Stock.csv', ICON.x, ICON.y + 80, { align: 'center' })];
const DESK = [ICON.x, ICON.y];

const sheet = {
  t0: 30.75,
  t1: 31.25,
  strokes(t) {
    const away = k.ease.in(k.span(t, T.recent + 0.0625, T.open));
    const swapOut = k.ease.in(k.span(t, T.second - 0.125, T.second));
    return [
      ...frame, ...desk,
      ...k.leave([...nav, navRule, ...recentHead, ...rows], away),
      ...pop(tab('Sales.csv', X + 40, 200, t < T.second), T.open, t, 0.25), ...pop([...grid, ...heads, ...nums], T.open + 0.0625, t),
      ...k.leave(pop(sales, T.open + 0.25, t), swapOut),
      ...pop(tab('Stock.csv', X + 260, 200, true), T.second, t, 0.25), ...pop(stock, T.second + 0.125, t),
    ];
  },
  // Click Sales.csv in Recent, then double-click the desktop file.
  cursor(t, tip, to) {
    return k.keys(t, [
      [this.t1, tip], [T.recent, SALES, 'out'], [32.5, SALES], [33.75, DESK, 'inOut'], [34.75, DESK], [35.75, to, 'inOut'],
    ]);
  },
  clicks: [[T.recent, ...SALES], [T.direct, ...DESK], [T.direct + 0.125, ...DESK]],
  cam: { x: 960, y: 540, w: 1760 },
};

export default chapter({ id: 'c06', start: 30, end: 36, app: 'table', parts: [sheet] });
