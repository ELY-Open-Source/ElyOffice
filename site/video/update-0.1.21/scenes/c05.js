// ElyPDF on macOS: a trackpad pinch steps through the zoom.
import { kit as k } from '../lib/kit/index.js';
import { chapter } from './chapter.js';
import { reveal, settle } from './util.js';

const T = { steps: [25.25, 26.0, 26.75, 28.0] };
const ZOOMS = [1, 1.2, 1.5, 2.25, 1.5];
const LABELS = ['100%', '120%', '150%', '225%', '150%'];
const thin = { w: 0.45 };
const ui = { w: 0.75 };
const small = (s, x, y, o = {}) => k.text(s, { x, y, size: 42, w: 0.7, ...o });

const frame = k.window(160, 40, 1600, 840, { chrome: 'mac', title: 'Results.pdf', titleSize: 42, bar: 56, w: 0.8 });
const rule = k.line(160, 160, 1760, 160, thin);
const ZOOM = { x: 1600, y: 144 };
const zoomBox = k.rect(ZOOM.x - 75, ZOOM.y - 40, 150, 48, { ...ui, r: 8 });

// The page at 100%, scaled about the view's centre.
const C = [960, 515];
const PG = { w: 220, h: 285 };
const pageAt = (s) => {
  const x = C[0] - (PG.w / 2) * s;
  const y = C[1] - (PG.h / 2) * s;
  const u = (px, py) => [x + px * s, y + py * s];
  const line = (py, x1) => k.line(...u(24, py), ...u(x1, py), thin);
  return [
    k.rect(x, y, PG.w * s, PG.h * s, { w: 0.8 }),
    ...k.text('Results', { x: u(24, 52)[0], y: u(24, 52)[1], size: 42 * s, w: 0.6 + 0.2 * s }),
    ...[[90, 210], [120, 190], [150, 200], [180, 150], [230, 210], [260, 170]].map(([py, x1]) => line(py, x1)),
  ];
};

// The trackpad under the window, two fingers on it.
const PAD = { x: 760, y: 875, w: 400, h: 140 };
const pad = k.rect(PAD.x, PAD.y, PAD.w, PAD.h, { ...ui, r: 18 });
const SPREAD = [70, 95, 120, 150, 120];
const fingers = (d) => [k.circle(960 - d, 945 + d * 0.2, 18, { w: 1.0 }), k.circle(960 + d, 945 - d * 0.2, 18, { w: 1.0 })];

// Value i holds from its step until the next.
const stepAt = (t) => T.steps.filter((a) => t >= a).length;
const labels = LABELS.map((s) => small(s, ZOOM.x, ZOOM.y, { align: 'center' }));

function zoomAt(t) {
  let z = ZOOMS[0];
  T.steps.forEach((a, i) => { z += (ZOOMS[i + 1] - ZOOMS[i]) * settle(t - a, 18, 9); });
  return z;
}

// Fingers spread over the half beat before each step.
function spreadAt(t) {
  let d = SPREAD[0];
  T.steps.forEach((a, i) => { d += (SPREAD[i + 1] - SPREAD[i]) * k.ease.inOut(k.span(t, a - 0.375, a)); });
  return d;
}

const pdf = {
  t0: 24.75,
  t1: 25.0,
  strokes(t) {
    const i = stepAt(t);
    const text = labels.flatMap((l, j) => {
      if (j !== i) return l.map((s) => ({ ...s, show: [0, 0] }));
      return j === 0 ? l : reveal(l, k.ease.out(k.span(t, T.steps[j - 1], T.steps[j - 1] + 0.125)));
    });
    return [...frame, rule, zoomBox, ...text, ...pageAt(zoomAt(t)), pad, ...fingers(spreadAt(t))];
  },
  // The pen rests on the right finger, then leaves.
  cursor(t, tip, to) {
    const d = spreadAt(t);
    const finger = [960 + d, 945 - d * 0.2];
    return t < 28.75 ? finger : k.keys(t, [[28.75, finger], [29.75, to, 'inOut']]);
  },
  clicks: [],
  cam: { x: 960, y: 530, w: 2000 },
};

export default chapter({ id: 'c05', start: 24, end: 30, app: 'pdf', parts: [pdf] });
