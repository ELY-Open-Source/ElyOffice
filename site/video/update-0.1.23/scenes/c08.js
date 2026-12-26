// ElyShow plays: letters in turn, a path, a shape growing.
import { kit as k } from '../lib/kit/index.js';
import { chapter } from './chapter.js';
import { scale } from './util.js';

const T = { letters: 44.0, path: 46.0, grow: 48.0 };
const EACH = 0.1875;
const RISE = 0.4375;
const thin = { w: 0.45 };
const at = (list, on) => list.map((s) => ({ ...s, show: on ? [0, 1] : [0, 0] }));

// The slide fills the screen.
const S = { x: 100, y: 56, w: 1720, h: 968 };
const slide = k.rect(S.x, S.y, S.w, S.h, { w: 1.2, r: 6 });
const ground = k.line(S.x + 120, 850, S.x + S.w - 120, 850, thin);

// Each letter ascends in, one after another.
const title = k.text('Lift off', { x: 960, y: 330, size: 190, w: 1.5, align: 'center' });
const order = [...new Set(title.map((s) => s.g))];
const letters = (t) => title.map((s) => {
  const a = T.letters + 0.0625 + order.indexOf(s.g) * EACH;
  const u = k.ease.out(k.span(t, a, a + RISE));
  const drop = (1 - u) * S.h * 0.1;
  return { ...s, pts: s.pts.map(([x, y]) => [x, y + drop]), alpha: 0.15 + 0.85 * u, show: t >= a ? [0, 1] : [0, 0] };
});

// A rocket goes along a straight motion path.
const ROCKET = [330, 750];
const REACH = [860, -230];
const [RX, RY] = ROCKET;
const rocket = [
  k.poly([[RX, RY - 90], [RX + 30, RY - 40], [RX + 30, RY + 50], [RX - 30, RY + 50], [RX - 30, RY - 40]], { closed: true, w: 1.2 }),
  k.poly([[RX - 30, RY + 10], [RX - 58, RY + 62], [RX - 30, RY + 50]], { w: 1.1 }), k.poly([[RX + 30, RY + 10], [RX + 58, RY + 62], [RX + 30, RY + 50]], { w: 1.1 }),
  k.circle(RX, RY - 20, 13, { w: 1.0 }),
];
const flown = (t) => {
  const u = k.ease.inOut(k.span(t, T.path + 0.0625, T.path + 1.3125));
  return rocket.map((s) => ({ ...s, pts: s.pts.map(([x, y]) => [x + REACH[0] * u, y + REACH[1] * u]) }));
};

// A star grows from its middle.
const STAR = [1500, 640];
const star = k.poly(Array.from({ length: 10 }, (_, i) => {
  const r = i % 2 ? 52 : 125;
  const a = -Math.PI / 2 + (i * Math.PI) / 5;
  return [STAR[0] + r * Math.cos(a), STAR[1] + r * Math.sin(a)];
}), { closed: true, w: 1.5 });
const grown = (t) => {
  if (t < T.grow + 0.0625) return at([star], false);
  const u = k.ease.out(k.span(t, T.grow + 0.0625, T.grow + 0.6875));
  return scale([star], 0.05 + 0.95 * u, ...STAR).map((s) => ({ ...s, alpha: 0.2 + 0.8 * u }));
};

// An unseen run keeps slow ink off the drawing.
const RUN = { x: S.x + S.w - 120, y: 850, len: 1400 };
const run = (len) => k.line(RUN.x - len, RUN.y, RUN.x, RUN.y, { w: 0.3, alpha: 0.002, link: 0 });
function level(list, settled) {
  const want = k.marks([...settled, run(RUN.len)]).total;
  let { len } = RUN;
  for (let i = 0; i < 3; i++) len = k.clamp(len + want - k.marks([...list, run(len)]).total, 20, 1480);
  return run(len);
}

const PRESS = [760, 930];
const show = {
  t0: 42.75,
  t1: 43.375,
  strokes(t) {
    const list = [slide, ground, ...flown(t), ...letters(t), ...grown(t)];
    // What has come in, as it will rest.
    const word = title.map((s) => ({ ...s, show: t >= T.letters + 0.0625 + order.indexOf(s.g) * EACH ? [0, 1] : [0, 0] }));
    const settled = [slide, ground, ...rocket, ...word, { ...star, show: t >= T.grow + 0.0625 ? [0, 1] : [0, 0] }];
    return [...list, level(list, settled)];
  },
  // One click for each effect.
  cursor(t, tip, to) {
    return k.keys(t, [[this.t1, tip], [T.letters, PRESS, 'out'], [48.75, PRESS], [49.75, to, 'inOut']]);
  },
  clicks: [T.letters, T.path, T.grow].map((a) => [a, ...PRESS]),
  cam: { x: 960, y: 540, w: 1840 },
};

export default chapter({ id: 'c08', start: 42, end: 50, app: 'show', parts: [show] });
