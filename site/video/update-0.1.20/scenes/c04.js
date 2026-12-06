// ElyDoc: type in an empty header; crop a picture.
import { kit as k } from '../lib/kit/index.js';
import { chapter } from './chapter.js';
import { dashes, typed } from './util.js';

const X = 160;
const Y = 80;
const RATE = 0.0625;
const T = { open: 19.0, type: 19.375, leave: 20.25, pick: 20.75, crop: 21.25, grab: 21.75, drop: 22.375 };
const thin = { w: 0.45 };
const ui = { w: 0.75 };
const at = (list, on) => list.map((s) => ({ ...s, show: on ? [0, 1] : [0, 0] }));

const frame = k.window(X, Y, 1600, 920, { title: 'Report.docx', titleSize: 28, bar: 56, w: 0.8 });
const rule = k.line(X, 200, X + 1600, 200, thin);
const CROP = [260, 162];
const cropButton = k.text('Crop', { x: 230, y: 172, size: 28, w: 0.7 });

const P = { x: 460, y: 230, w: 1000, h: 740 };
const page = k.rect(P.x, P.y, P.w, P.h, { w: 0.8 });
const HEAD = { x: P.x + 40, y: P.y + 20, w: P.w - 80, h: 90 };
const title = k.text('Q4 Plan', { x: HEAD.x + 20, y: HEAD.y + 62, size: 34, w: 0.8 });
const body = [[400, 1380], [460, 1300], [520, 1180]].map(([y, x1]) => k.line(P.x + 60, y, x1, y, thin));
const DOUBLE = [P.x + 500, P.y + 64];

// The picture: a frame with hills and a sun.
const IMG = { x: P.x + 60, y: 580, w: 560, h: 330 };
const HILLS = [[0, 280], [0.3, 170], [0.55, 250], [0.8, 130], [1, 220]].map(([u, y]) => [IMG.x + u * IMG.w, IMG.y + y]);

// Hills up to x; the slope is cut where it crosses.
function hills(x) {
  const i = HILLS.findIndex((p) => p[0] > x);
  if (i < 0) return HILLS;
  const [a, b] = [HILLS[i - 1], HILLS[i]];
  return [...HILLS.slice(0, i), [x, a[1] + ((b[1] - a[1]) * (x - a[0])) / (b[0] - a[0])]];
}
const picture = (w) => [k.rect(IMG.x, IMG.y, w, IMG.h, { w: 0.9 }), k.stroke(hills(IMG.x + w), { w: 0.8 }), k.circle(IMG.x + 0.4 * IMG.w, IMG.y + 80, 34, { w: 0.8 })];
const handles = (w, h) => [[0, 0], [0.5, 0], [1, 0], [1, 0.5], [1, 1], [0.5, 1], [0, 1], [0, 0.5]]
  .map(([u, v]) => k.rect(IMG.x + u * w - 9, IMG.y + v * h - 9, 18, 18, { w: 1.2 }));
const CUT = 0.3;

const doc = {
  t0: 18.75,
  t1: 19.0,
  strokes(t) {
    const zone = t >= T.open && t < T.leave + 0.125;
    const cut = k.ease.inOut(k.span(t, T.grab, T.drop));
    const w = IMG.w * (1 - CUT * cut);
    const cropping = t >= T.crop && t < 23.25;
    return [
      ...frame, rule, ...cropButton, page,
      ...dashes(HEAD.x, HEAD.y, HEAD.w, HEAD.h, 34, 0, { w: 0.6 }).map((s) => ({ ...s, show: zone ? [0, 1] : [0, 0] })),
      ...typed(title, t, T.type, RATE).map((s) => ({ ...s, show: t >= T.type ? s.show : [0, 0] })),
      ...body,
      ...picture(IMG.w).slice(0, 2).map((s) => ({ ...s, alpha: 0.3, show: cropping ? [0, 1] : [0, 0] })),
      ...picture(w).map((s, i) => (i === 0 && cropping ? { ...s, show: [0, 0] } : s)),
      ...dashes(IMG.x, IMG.y, w, IMG.h, 30, 0, { w: 0.8 }).map((s) => ({ ...s, show: cropping ? [0, 1] : [0, 0] })),
      ...at(handles(w, IMG.h), t >= T.pick && t < 23.25),
    ];
  },
  // Double-click the header, type, leave, pick the picture, crop.
  cursor(t, tip, to) {
    const right = (u) => [IMG.x + IMG.w * (1 - CUT * u), IMG.y + IMG.h / 2];
    return k.keys(t, [
      [this.t1, tip], [T.open, DOUBLE, 'out'], [T.type, [HEAD.x + 200, HEAD.y + 120]], [T.leave, [P.x + 600, 470]],
      [T.pick, [IMG.x + 200, IMG.y + 200]], [T.crop, CROP], [T.grab, right(0)], [T.drop, right(1), 'inOut'], [23.0, right(1)],
      [23.75, to, 'inOut'],
    ]);
  },
  clicks: [[T.open, ...DOUBLE], [T.open + 0.125, ...DOUBLE], [T.leave, P.x + 600, 470], [T.leave + 0.125, P.x + 600, 470],
    [T.pick, IMG.x + 200, IMG.y + 200], [T.crop, ...CROP], [T.grab, IMG.x + IMG.w, IMG.y + IMG.h / 2]],
  cam: { x: 960, y: 540, w: 1820 },
};

export default chapter({ id: 'c04', start: 18, end: 24, app: 'doc', parts: [doc] });
