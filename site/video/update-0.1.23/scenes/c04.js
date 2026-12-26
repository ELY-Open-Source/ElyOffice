// ElyMark on Windows: a middle click scrolls by distance.
import { kit as k } from '../lib/kit/index.js';
import { FPS } from '../lib/time.js';
import { chapter } from './chapter.js';
import { clip } from './util.js';

const X = 160;
const Y = 40;
const T = { on: 19.25, off: 23.0 };
const thin = { w: 0.42 };
const frame = k.window(X, Y, 1600, 800, { title: 'Guide.md', titleSize: 36, bar: 56, w: 0.8 });
const VIEW = { x0: X + 2, y0: Y + 58, x1: X + 1598, y1: Y + 798 };

// Pointer below the mark: near, far, then above it.
const MARK = [1080, 420];
const awayAt = (t) => k.keys(t, [[19.5, 0], [20.0, 90, 'inOut'], [20.75, 90], [21.125, 210, 'inOut'], [21.75, 210], [22.0, 0, 'inOut'], [22.25, -110, 'inOut'], [22.75, -110], [22.9375, 0, 'inOut']]);

// The app's rule: rest within 12, then faster.
const speed = (away) => {
  const past = Math.abs(away) - 12;
  return past < 0.5 ? 0 : Math.sign(away) * past * (2 + past / 40);
};
const OFFS = (() => {
  const out = [0];
  for (let f = 18 * FPS; f < 24 * FPS; f++) {
    const t = f / FPS;
    out.push(out.at(-1) + (t >= T.on && t < T.off ? speed(awayAt(t)) / FPS : 0));
  }
  return out;
})();
const offset = (t) => OFFS[Math.min(OFFS.length - 1, Math.max(0, Math.round((t - 18) * FPS)))];

// A long page of headed paragraphs.
const HEADS = ['Before you start', 'Packing', 'The road north', 'Where to sleep', 'Going home', 'What to keep', 'Next time'];
const STEP = 420;
const LONG = HEADS.length * STEP + 60;
function page(off) {
  return HEADS.flatMap((head, i) => {
    const y = 190 + i * STEP - off;
    const lines = [0, 1, 2, 3, 4].map((j) => k.line(320, y + 60 + j * 54, 1500 - 50 * k.hash('c04', i, j) - (j === 4 ? 420 : 0), y + 60 + j * 54, thin));
    return [...k.text(head, { x: 320, y, size: 54, w: 1.0 }), ...lines];
  });
}
// The thumb is the view's share of the page.
const SEEN = VIEW.y1 - VIEW.y0;
const TRACK = SEEN - 20;
const THUMB = (TRACK * SEEN) / LONG;
const thumb = (off) => k.rect(X + 1574, VIEW.y0 + 10 + (off / (LONG - SEEN)) * (TRACK - THUMB), 12, THUMB, { w: 0.8, r: 6 });

// The mark: a ring, a chevron each way.
const mark = [
  k.circle(...MARK, 30, { w: 1.0 }),
  k.poly([[MARK[0] - 9, MARK[1] - 6], [MARK[0], MARK[1] - 16], [MARK[0] + 9, MARK[1] - 6]], { w: 1.0 }),
  k.poly([[MARK[0] - 9, MARK[1] + 6], [MARK[0], MARK[1] + 16], [MARK[0] + 9, MARK[1] + 6]], { w: 1.0 }),
];

// The mouse below the window; its wheel dips when pressed.
const M = { x: 960, y: 862, w: 110, h: 160 };
const press = (t) => Math.max(...[T.on, T.off].map((a) => Math.sin(Math.PI * k.span(t, a - 0.0625, a + 0.1875))), 0);
const mouse = (t) => [
  k.rect(M.x - M.w / 2, M.y, M.w, M.h, { w: 0.9, r: 58 }),
  k.line(M.x, M.y, M.x, M.y + 18, { w: 0.6 }), k.line(M.x, M.y + 74, M.x, M.y + 90, { w: 0.6 }),
  k.rect(M.x - 11 - 3 * press(t), M.y + 24, 22 + 6 * press(t), 44, { w: 0.9 + 1.2 * press(t), r: 10 }),
];

const guide = {
  t0: 18.75,
  t1: 19.125,
  strokes(t) {
    const off = offset(t);
    const shown = t < T.on ? [0, 0] : [0, k.ease.out(k.span(t, T.on, T.on + 0.1875))];
    const ring = k.leave(mark.map((s) => ({ ...s, show: shown })), k.span(t, T.off, T.off + 0.125));
    return [...frame, ...clip(page(off), VIEW), thumb(off), ...mouse(t), ...ring];
  },
  // Middle click, move away, farther, above, click again.
  cursor(t, tip, to) {
    if (t < T.on) return k.keys(t, [[this.t1, tip], [T.on, MARK, 'out']]);
    if (t < 23.25) return [MARK[0], MARK[1] + awayAt(t)];
    return k.keys(t, [[23.25, MARK], [23.875, to, 'inOut']]);
  },
  clicks: [[T.on, ...MARK], [T.off, ...MARK]],
  cam: { x: 960, y: 532, w: 1900 },
};

export default chapter({ id: 'c04', start: 18, end: 24, app: 'mark', parts: [guide] });
