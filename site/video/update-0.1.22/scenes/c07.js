// ElyMark source: a long line scrolls sideways to its end.
import { kit as k } from '../lib/kit/index.js';
import { chapter } from './chapter.js';
import { clip, shift } from './util.js';

const X = 160;
const Y = 40;
const T = { left: [37.625, 38.375], right: [39.875, 40.625] };
const thin = { w: 0.42 };
const ui = { w: 0.75 };
const CODE = { size: 40, font: 'mono' };

const frame = k.window(X, Y, 1600, 820, { title: 'Sales.md', titleSize: 36, bar: 56, w: 0.8 });
const bar = k.line(X, 790, X + 1600, 790, thin);
const VIEW = { x0: X + 2, y0: Y + 58, x1: X + 1598, y1: 788 };

// The status bar's mode switch, Source picked.
const SEG = { x: 1150, y: 798, w: 570, h: 52 };
const seg = [
  k.rect(SEG.x, SEG.y, SEG.w, SEG.h, { ...ui, r: 10 }),
  ...['Editing', 'Source', 'Preview'].flatMap((m, i) => k.text(m, { x: SEG.x + 95 + 190 * i, y: SEG.y + 38, size: 36, w: 0.7, align: 'center' })),
  k.rect(SEG.x + 196, SEG.y + 5, 178, SEG.h - 10, { w: 1.1, r: 8 }),
];

// A wide table row runs past the window's edge.
const L = 240;
const ROWS = [
  [200, '# Sales'],
  [320, '| Region | Units | Price | Margin | Owner | Notes                                     |'],
  [400, '| ------ | ----- | ----- | ------ | ----- | ----------------------------------------- |'],
  [480, '| North  | 42    | 9.50  | 31%    | Ana   | Grew fastest in Q4, led by two new shops  |'],
  [560, '| South  | 35    | 9.20  | 28%    | Lee   | A third shop opens in March, by the river |'],
  [680, 'Totals are on the next page.'],
];
const source = ROWS.flatMap(([y, s]) => k.text(s, { x: L, y, ...CODE, w: 0.75 }));
const WIDE = Math.max(...ROWS.map(([, s]) => k.measure(s, CODE).w));
const RUN = L + WIDE + 60 - VIEW.x1;

// Two fingers swipe left, then back.
const PAD = { x: 760, y: 892, w: 400, h: 140 };
const pad = k.rect(PAD.x, PAD.y, PAD.w, PAD.h, { ...ui, r: 18 });
const slide = (t) => k.ease.inOut(k.span(t, ...T.left)) - k.ease.inOut(k.span(t, ...T.right));
const fingers = (t) => {
  const cx = 960 + 110 - 220 * slide(t);
  return [k.circle(cx - 36, 962, 18, { w: 1.0 }), k.circle(cx + 36, 962, 18, { w: 1.0 })];
};

const mark = {
  t0: 36.75,
  t1: 37.25,
  strokes(t) {
    return [...frame, bar, ...seg, ...clip(shift(source, -RUN * slide(t), 0), VIEW), pad, ...fingers(t)];
  },
  // The pen rests on the right finger, then leaves.
  cursor(t, tip, to) {
    const finger = [960 + 110 - 220 * slide(t) + 36, 962];
    return t < 40.875 ? finger : k.keys(t, [[40.875, finger], [41.75, to, 'inOut']]);
  },
  clicks: [],
  cam: { x: 960, y: 540, w: 1900 },
};

export default chapter({ id: 'c07', start: 36, end: 42, app: 'mark', parts: [mark] });
