// ElyDoc: each mouse-wheel notch glides the pages, not jumps.
import { kit as k } from '../lib/kit/index.js';
import { chapter } from './chapter.js';
import { clip } from './util.js';

const T = { notches: [25.25, 26.0, 26.75, 27.375, 28.0] };
const STEPS = [1, 1, 1, 1, -1];
const NOTCH = 150;
const GLIDE = 0.2;
const thin = { w: 0.42 };

const X = 160;
const Y = 40;
const frame = k.window(X, Y, 1600, 800, { title: 'Handbook.docx', titleSize: 36, bar: 56, w: 0.8 });
const VIEW = { x0: X + 2, y0: Y + 58, x1: X + 1598, y1: Y + 798 };

// Three pages in a column, scrolled by the offset.
const PG = { x: 580, w: 760, h: 980, gap: 40, top: 140 };
const HEADS = ['Welcome', 'Hours', 'Leave'];
function pages(off) {
  return HEADS.flatMap((head, i) => {
    const y = PG.top + i * (PG.h + PG.gap) - off;
    const lines = Array.from({ length: 13 }, (_, j) => {
      const ly = y + 200 + j * 56 + (j > 5 ? 40 : 0);
      const end = PG.x + PG.w - 70 - (j === 5 || j === 12 ? 260 * k.hash('c05', i, j) + 120 : 40 * k.hash('c05', i, j));
      return k.line(PG.x + 70, ly, end, ly, thin);
    });
    // Two halves, so a clipped page stays one run each.
    const half = (side) => k.poly([[PG.x + PG.w / 2, y], [side, y], [side, y + PG.h], [PG.x + PG.w / 2, y + PG.h]], { w: 0.8 });
    return [half(PG.x), half(PG.x + PG.w), ...k.text(head, { x: PG.x + 70, y: y + 130, size: 48, w: 0.95 }), ...lines];
  });
}

// Each notch glides 200 ms, easing out.
const glide = (tau) => (tau <= 0 ? 0 : tau >= GLIDE ? 1 : 1 - (1 - tau / GLIDE) ** 3);
const offset = (t) => T.notches.reduce((s, a, i) => s + STEPS[i] * NOTCH * glide(t - a), 0);

// The scrollbar thumb tracks the offset.
const TRACK = { x: X + 1580, y0: VIEW.y0 + 10, y1: VIEW.y1 - 10, len: 170 };
const thumb = (off) => {
  const y = TRACK.y0 + (off / (3 * (PG.h + PG.gap))) * (TRACK.y1 - TRACK.y0);
  return k.rect(TRACK.x - 6, y, 12, TRACK.len, { w: 0.8, r: 6 });
};

// The mouse below the window; its wheel turns per notch.
const MOUSE = { x: 960, y: 862, w: 110, h: 160 };
const WHEEL = { x: 960, y: 884, h: 46 };
const mouse = [
  k.rect(MOUSE.x - MOUSE.w / 2, MOUSE.y, MOUSE.w, MOUSE.h, { w: 0.9, r: 58 }),
  k.line(MOUSE.x, MOUSE.y, MOUSE.x, WHEEL.y - 6, { w: 0.6 }),
  k.line(MOUSE.x, WHEEL.y + WHEEL.h + 6, MOUSE.x, MOUSE.y + 74, { w: 0.6 }),
  k.rect(WHEEL.x - 11, WHEEL.y, 22, WHEEL.h, { w: 0.9, r: 10 }),
];
const ridges = (off) => [0, 1, 2].map((j) => {
  const y = WHEEL.y + 8 + ((((j * 10 + (off / NOTCH) * 10) % 30) + 30) % 30);
  return k.line(WHEEL.x - 6, y, WHEEL.x + 6, y, { w: 0.7 });
});
const FINGER = [WHEEL.x, WHEEL.y + 18];

const doc = {
  t0: 24.75,
  t1: 25.125,
  strokes(t) {
    const off = offset(t);
    return [...frame, ...clip(pages(off), VIEW), thumb(off), ...mouse, ...ridges(off)];
  },
  // The pen is the finger, flicking each notch.
  cursor(t, tip, to) {
    const flick = T.notches.reduce((s, a, i) => s + STEPS[i] * 14 * Math.sin(Math.PI * k.span(t, a - 0.125, a + 0.125)), 0);
    const at = [FINGER[0], FINGER[1] + flick];
    return t < 28.75 ? at : k.keys(t, [[28.75, at], [29.75, to, 'inOut']]);
  },
  clicks: [],
  cam: { x: 960, y: 532, w: 1900 },
};

export default chapter({ id: 'c05', start: 24, end: 30, app: 'doc', parts: [doc] });
