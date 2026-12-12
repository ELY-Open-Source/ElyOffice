// ElyDoc on macOS: long documents lay out past page 2.
import { kit as k } from '../lib/kit/index.js';
import { chapter } from './chapter.js';
import { fixed, reveal } from './util.js';

const X = 160;
const Y = 80;
const N = 48;
const T = { flow: [43.0, 47.5], last: 48.0 };
const thin = { w: 0.4 };
const ui = { w: 0.75 };
const STATUS = { x: 1720, y: 974, size: 38, w: 0.7, align: 'right' };
const SAYS = Array.from({ length: N - 1 }, (_, i) => `Page 1 of ${i + 2}`).concat(`Page ${N} of ${N}`);
const SLOTS = Math.max(...SAYS.map((s) => k.text(s, STATUS).length));

const frame = k.window(X, Y, 1600, 920, { chrome: 'mac', title: 'Handbook.docx', titleSize: 36, bar: 56, w: 0.8 });
const bar = k.line(X, 930, X + 1600, 930, thin);

// Twelve pages a row, four rows.
const P = { w: 100, h: 130, gx: 24, gy: 40, cols: 12 };
const x0 = 960 - (P.cols * P.w + (P.cols - 1) * P.gx) / 2;
const y0 = 190;
const spot = (i) => [x0 + (i % P.cols) * (P.w + P.gx), y0 + Math.floor(i / P.cols) * (P.h + P.gy)];
const pages = Array.from({ length: N }, (_, i) => {
  const [x, y] = spot(i);
  const h = k.hash('c08', i);
  return [k.rect(x, y, P.w, P.h, { w: 0.7, r: 2 }),
    ...[28, 48, 68, 88].map((dy, j) => k.line(x + 14, y + dy, x + P.w - 14 - (j === 3 ? 30 * h : 6 * j), y + dy, thin))];
});
const LAST = spot(N - 1);
const LAST_AT = [LAST[0] + P.w / 2, LAST[1] + P.h / 2];
const ring = k.rect(LAST[0] - 8, LAST[1] - 8, P.w + 16, P.h + 16, { w: 1.3, r: 6 });

// Two pages at once; the rest flow in.
const laid = (t) => 2 + (N - 2) * k.ease.inOut(k.span(t, ...T.flow));

const doc = {
  t0: 42.75,
  t1: 43.0,
  strokes(t) {
    const f = laid(t);
    const n = Math.min(N, Math.floor(f + 1e-9));
    const at = t >= T.last ? N : 1;
    const flow = pages.flatMap((p, i) => (i < 2 ? p : reveal(p, k.ease.out(k.clamp(f - i)))));
    return [...frame, bar, ...fixed(`Page ${at} of ${n}`, STATUS, SLOTS), ...flow, { ...ring, show: t >= T.last ? [0, 1] : [0, 0] }];
  },
  // Wait for the pages, then click the last one.
  cursor(t, tip, to) {
    return k.keys(t, [[this.t1, tip], [44.0, [1500, 960], 'out'], [47.25, [1500, 960]], [T.last, LAST_AT, 'inOut'], [48.75, LAST_AT], [49.75, to, 'inOut']]);
  },
  clicks: [[T.last, ...LAST_AT]],
  cam: { x: 960, y: 550, w: 1800 },
};

export default chapter({ id: 'c08', start: 42, end: 50, app: 'doc', parts: [doc] });
