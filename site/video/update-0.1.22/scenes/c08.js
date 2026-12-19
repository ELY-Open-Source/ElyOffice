// ElyMark: a wide inline formula wraps after = and +.
import { kit as k } from '../lib/kit/index.js';
import { chapter } from './chapter.js';
import { FPS } from '../lib/time.js';
import { lean, settle } from './util.js';

const X = 200;
const Y = 80;
const H = 900;
const T = { drags: [[43.375, 44.0], [45.375, 46.0], [47.375, 48.0]] };
const WIDTHS = [1520, 960, 760, 520];
const SIZE = 52;
const LEAD = 84;
const PAD = 70;
const thin = { w: 0.42 };

// Words, then the formula's pieces: each breaks after its sign.
const PROSE = { size: SIZE, w: 0.85 };
const MATH = ['f(x) =', 'ax³ +', 'bx² +', 'cx +', 'd'];
const WORDS = [['The', 0], ['curve', 0], ...MATH.map((s) => [s, 1]), ['has', 0], ['one', 0], ['turn.', 0]];
const SPACE = k.measure('a b', PROSE).w - k.measure('ab', PROSE).w;
const tokens = WORDS.map(([s, math]) => {
  const strokes = k.text(s, { x: 0, y: 0, ...PROSE });
  // Letters lean like math italic; signs stay upright.
  const shaped = math ? strokes.map((st) => (/[a-z]/.test(st.ch) ? lean([st], 0, 0.21)[0] : st)) : strokes;
  return { strokes: shaped, w: k.measure(s, PROSE).w };
});

// Greedy lines at a given window width.
function layout(width) {
  const room = width - 2 * PAD;
  let x = 0;
  let row = 0;
  return tokens.map((tk) => {
    if (x > 0 && x + tk.w > room) {
      x = 0;
      row++;
    }
    const at = [X + PAD + x, Y + 260 + row * LEAD];
    x += tk.w + SPACE;
    return at;
  });
}

// Window width over time: three drags of the right edge.
const widthAt = (t) => T.drags.reduce((w, [a, b], i) => w + (WIDTHS[i + 1] - WIDTHS[i]) * k.ease.inOut(k.span(t, a, b)), WIDTHS[0]);

// Every reflow, found once, then eased with a spring.
const CHANGES = (() => {
  const out = [];
  let last = JSON.stringify(layout(WIDTHS[0]));
  for (let f = 42 * FPS; f <= 50 * FPS; f++) {
    const now = layout(widthAt(f / FPS));
    if (JSON.stringify(now) !== last) out.push([f / FPS, JSON.parse(last), now]);
    last = JSON.stringify(now);
  }
  return out;
})();
const BASE = layout(WIDTHS[0]);
const placeAt = (t) => BASE.map(([x, y], i) => CHANGES.reduce(([px, py], [a, from, to]) => {
  const u = settle(t - a, 18, 9);
  return [px + (to[i][0] - from[i][0]) * u, py + (to[i][1] - from[i][1]) * u];
}, [x, y]));

const heading = k.text('Curves', { x: X + PAD, y: Y + 160, size: 64, w: 1.05 });
const filler = (w) => [0, 1, 2].map((j) => k.line(X + PAD, Y + 640 + j * 60, X + Math.max(PAD + 120, w - PAD - (j === 2 ? 200 : 40 * j)), Y + 640 + j * 60, thin));

const mark = {
  t0: 42.75,
  t1: 43.25,
  strokes(t) {
    const w = widthAt(t);
    const places = placeAt(t);
    const words = tokens.flatMap((tk, i) => tk.strokes.map((s) => ({ ...s, pts: s.pts.map(([x, y]) => [x + places[i][0], y + places[i][1]]) })));
    return [...k.window(X, Y, w, H, { title: 'Curves.md', titleSize: 36, bar: 56, w: 0.8 }), ...heading, ...words, ...filler(w)];
  },
  // Grab the right edge; drag it in three times.
  cursor(t, tip, to) {
    const edge = [X + widthAt(t), Y + H / 2];
    const grab = [X + WIDTHS[0], Y + H / 2];
    if (t < T.drags[0][0]) return k.keys(t, [[this.t1, tip], [T.drags[0][0], grab, 'out']]);
    return t < 48.75 ? edge : k.keys(t, [[48.75, edge], [49.75, to, 'inOut']]);
  },
  clicks: [],
  cam: { x: 960, y: 540, w: 1800 },
};

const base = chapter({ id: 'c08', start: 42, end: 50, app: 'mark', parts: [mark] });

// The camera drifts after the narrowing window.
export default {
  ...base,
  camera(t, kk) {
    const c = base.camera(t, kk);
    return { ...c, x: c.x + 0.6 * (widthAt(t) - WIDTHS[0]) / 2 };
  },
};
