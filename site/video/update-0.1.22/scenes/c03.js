// ElyTable: a local file link asks, then opens.
import { kit as k } from '../lib/kit/index.js';
import { chapter } from './chapter.js';
import { reveal } from './util.js';

const X = 160;
const Y = 80;
const T = { link: 14.5, ask: 14.625, open: 16.0, app: 16.25 };
const thin = { w: 0.42 };
const ui = { w: 0.75 };
const small = (s, x, y, o = {}) => k.text(s, { x, y, size: 38, w: 0.7, ...o });
const at = (list, on) => list.map((s) => ({ ...s, show: on ? [0, 1] : [0, 0] }));
const pop = (list, a, t, d = 0.375) => (t >= a ? reveal(list, k.ease.out(k.span(t, a, a + d))) : at(list, false));

const frame = k.window(X, Y, 1600, 920, { title: 'Budget.xlsx', titleSize: 36, bar: 56, w: 0.8 });

// The sheet; links stay plain text, as the engine draws.
const G = { x: 220, y: 190, row: 76, cols: [220, 300, 640, 900, 1300] };
const rowY = (r) => G.y + G.row * r;
const grid = [
  k.stroke(Array.from({ length: 6 }, (_, i) => (i % 2 ? [[G.cols[4], rowY(i)], [G.x, rowY(i)]] : [[G.x, rowY(i)], [G.cols[4], rowY(i)]])).flat(), thin),
  k.stroke(G.cols.flatMap((x, i) => (i % 2 ? [[x, rowY(5)], [x, G.y]] : [[x, G.y], [x, rowY(5)]])), thin),
];
const cell = (r) => rowY(r) + 52;
const heads = ['A', 'B', 'C'].flatMap((c, i) => small(c, (G.cols[i + 1] + G.cols[i + 2]) / 2, cell(0), { align: 'center' }));
const nums = [1, 2, 3, 4].flatMap((n, r) => small(String(n), (G.cols[0] + G.cols[1]) / 2, cell(r + 1), { align: 'center' }));
const ROWS = [['Item', 'Cost', 'File'], ['Rent', '1200', 'Lease.pdf'], ['Power', '90', 'Bill.pdf'], ['Total', '1290', '']];
const values = ROWS.flatMap(([a, b, c], r) => [
  ...small(a, G.cols[1] + 20, cell(r + 1)), ...small(b, G.cols[3] - 20, cell(r + 1), { align: 'right' }), ...small(c, G.cols[3] + 20, cell(r + 1)),
]);
const LINK_AT = [G.cols[3] + 90, cell(2) - 12];

// CJK faces set curly quotes full width; place by ink.
function snug(str, o) {
  let x = o.x;
  return str.split(/([“”])/).filter(Boolean).flatMap((part) => {
    if (!'“”'.includes(part)) {
      const list = k.text(part, { ...o, x });
      x += k.measure(part, o).w;
      return list;
    }
    const ink = k.text(part, { ...o, x: 0 });
    const xs = ink.flatMap((st) => st.pts.map((q) => q[0]));
    const [a, b] = [Math.min(...xs), Math.max(...xs)];
    const gap = o.size * 0.06;
    const list = ink.map((st) => ({ ...st, pts: st.pts.map(([px, py]) => [px - a + x + gap, py]) }));
    x += b - a + 2 * gap;
    return list;
  });
}

// The question, as the dialog asks it.
const D = { x: 480, y: 600, w: 960, h: 370 };
const BTN = { y: D.y + D.h - 100, h: 64 };
const button = (s, x, w, o = ui) => [k.rect(x, BTN.y, w, BTN.h, { ...o, r: 10 }), ...small(s, x + w / 2, BTN.y + 45, { align: 'center' })];
const dialog = [
  k.rect(D.x, D.y, D.w, D.h, { w: 1.0, r: 14 }),
  ...snug('Open “Lease.pdf”?', { x: D.x + 50, y: D.y + 85, size: 46, w: 1.0 }),
  ...small('This file opens in the app your system uses for it.', D.x + 50, D.y + 160, { size: 36 }),
  ...small('Open only files you trust.', D.x + 50, D.y + 212, { size: 36 }),
  ...button('Cancel', D.x + D.w - 400, 170), ...button('Open', D.x + D.w - 210, 160, { w: 1.3 }),
];
const OPEN_AT = [D.x + D.w - 130, BTN.y + 32];

// A neutral window stands for the system's default app.
const A = { x: 700, y: 160, w: 980, h: 800 };
const other = [
  ...k.window(A.x, A.y, A.w, A.h, { title: 'Lease.pdf', titleSize: 36, bar: 56, w: 0.9 }),
  k.rect(A.x + 250, A.y + 100, 480, 640, { w: 0.8 }),
  ...k.text('Lease', { x: A.x + 300, y: A.y + 190, size: 44, w: 0.9 }),
  ...[260, 310, 360, 440, 490, 540, 620].map((dy, i) => k.line(A.x + 300, A.y + dy, A.x + 680 - (i % 3) * 50, A.y + dy, thin)),
];

const sheet = {
  t0: 12.75,
  t1: 13.375,
  strokes(t) {
    const dim = 1 - 0.7 * k.span(t, T.ask, T.ask + 0.25);
    const under = (l) => l.map((s) => ({ ...s, alpha: dim }));
    const away = k.ease.in(k.span(t, T.open + 0.0625, T.app));
    return [
      ...under([...frame, ...grid, ...heads, ...nums, ...values]),
      ...k.leave(pop(dialog, T.ask, t), away), ...pop(other, T.app, t, 0.5),
    ];
  },
  // Click the link; answer Open.
  cursor(t, tip, to) {
    return k.keys(t, [
      [this.t1, tip], [T.link, LINK_AT, 'out'], [15.0, LINK_AT], [T.open, OPEN_AT, 'inOut'], [16.5, OPEN_AT], [17.75, to, 'inOut'],
    ]);
  },
  clicks: [[T.link, ...LINK_AT], [T.open, ...OPEN_AT]],
  cam: { x: 960, y: 540, w: 1760 },
};

export default chapter({ id: 'c03', start: 12, end: 18, app: 'table', parts: [sheet] });
