// ElyPDF presents full screen: next page, then the laser.
import { kit as k } from '../lib/kit/index.js';
import { chapter } from './chapter.js';
import { dot, ghost, reveal, swap } from './util.js';

const X = 160;
const Y = 80;
const T = { view: 19.25, present: 19.75, full: 19.875, next: 21.125, laser: [22.0, 22.375, 22.75, 23.125], off: 23.375 };
const thin = { w: 0.45 };
const ui = { w: 0.75 };
const small = (s, x, y, o = {}) => k.text(s, { x, y, size: 40, w: 0.7, ...o });
const at = (list, on) => list.map((s) => ({ ...s, show: on ? [0, 1] : [0, 0] }));
const pop = (list, a, t, d = 0.25) => (t >= a ? reveal(list, k.ease.out(k.span(t, a, a + d))) : at(list, false));

const frame = k.window(X, Y, 1600, 920, { title: 'Results.pdf', titleSize: 36, bar: 56, w: 0.8 });
const MENUS = [['File', 200], ['Edit', 300], ['View', 400]];
const menuBar = [...MENUS.flatMap(([s, x]) => small(s, x, 184)), k.line(X, 206, X + 1600, 206, thin)];
const VIEW_AT = [445, 170];

// The View menu's last items.
const M = { x: 380, y: 206, w: 560 };
const ITEMS = [['Rotate Left', 262], ['Rotate Right', 322], ['Present from Beginning', 412], ['Present from Current Page', 472]];
const menu = [k.rect(M.x, M.y, M.w, 296, { ...ui, r: 10 }), ...ITEMS.flatMap(([s, y]) => small(s, M.x + 30, y)), k.line(M.x + 16, 350, M.x + M.w - 16, 350, thin)];
const PRESENT_AT = [M.x + 220, 398];

// The page: in the window, then filling the screen's height.
const S = { x: 100, y: 56, w: 1720, h: 968 };
const RATIO = 11 / 8.5;
const small0 = { x: 1000, y: 300, w: 700, h: 700 / RATIO };
const full = { x: 960 - (S.h * RATIO) / 2, y: S.y, w: S.h * RATIO, h: S.h };
const PG = (u) => ({ x: k.lerp(small0.x, full.x, u), y: k.lerp(small0.y, full.y, u), w: k.lerp(small0.w, full.w, u), h: k.lerp(small0.h, full.h, u) });
const on = (p, fx, fy) => [p.x + fx * p.w, p.y + fy * p.h];

// Page 1 text; page 2 a bar chart.
function first(p) {
  const s = p.w / 1000;
  return [
    ...k.text('Results', { x: on(p, 0.1, 0.22)[0], y: on(p, 0.1, 0.22)[1], size: 90 * s, w: 1.1 }),
    ...[0.38, 0.48, 0.58, 0.72].map((fy, i) => k.line(...on(p, 0.1, fy), ...on(p, 0.9 - 0.12 * (i % 2) - 0.2 * (i === 3), fy), thin)),
  ];
}
const BARS = [0.35, 0.5, 0.78, 0.42];
const TALL = 2;
function second(p) {
  const s = p.w / 1000;
  const base = on(p, 0, 0.84)[1];
  const bars = BARS.map((h, i) => {
    const [x0] = on(p, 0.16 + i * 0.19, 0);
    const top = base - h * p.h * 0.6;
    return k.poly([[x0, base], [x0, top], [x0 + 0.12 * p.w, top], [x0 + 0.12 * p.w, base]], { w: 0.9 });
  });
  return [...k.text('By region', { x: on(p, 0.1, 0.17)[0], y: on(p, 0.1, 0.17)[1], size: 70 * s, w: 1.0 }), k.line(...on(p, 0.1, 0.84), ...on(p, 0.9, 0.84), ui), ...bars];
}
const TOP = (() => {
  const p = PG(1);
  return [on(p, 0.16 + TALL * 0.19 + 0.06, 0)[0], on(p, 0, 0.84)[1] - BARS[TALL] * p.h * 0.6];
})();

// Black either side: tight rows of plain ink, reading solid.
const ROW = 5;
function black(x0, x1) {
  const pts = [];
  for (let y = S.y + 3, i = 0; y <= S.y + S.h - 3; y += ROW, i++) pts.push(...(i % 2 ? [[x1, y], [x0, y]] : [[x0, y], [x1, y]]));
  return k.stroke(pts, { w: 3, app: 'suite' });
}
const screen = [k.rect(S.x, S.y, S.w, S.h, { w: 1.2, r: 6 }), black(S.x + 4, full.x - 2), black(full.x + full.w + 2, S.x + S.w - 4)];

// The laser follows the pointer over the page.
const laserAt = (t) => k.keys(t, [[T.laser[0], [TOP[0] - 360, TOP[1] + 260]], [23.0, [TOP[0], TOP[1] + 30], 'inOut'],
  [23.125, [TOP[0] + 40, TOP[1] + 50], 'sine'], [23.25, [TOP[0] - 10, TOP[1] + 60], 'sine'], [T.off, [TOP[0], TOP[1] + 30], 'sine']]);
const laser = (t) => T.laser.flatMap((a, i) => {
  const [x, y] = laserAt(t);
  const d = dot(x, y, 15, { app: 'pdf', w: 1.6 }, 4);
  const last = i === T.laser.length - 1;
  const gone = last ? k.leave([d], k.span(t, T.off, T.off + 0.0625)) : ghost([d], k.span(t, T.laser[i + 1], T.laser[i + 1] + 0.0625));
  return t >= a ? gone : at([d], false);
});

const pdf = {
  t0: 18.75,
  t1: 19.125,
  strokes(t) {
    const u = k.ease.inOut(k.span(t, T.full, T.full + 0.5));
    const away = k.ease.in(k.span(t, T.present + 0.0625, T.full + 0.25));
    const p = PG(u);
    const [, two] = swap([], second(p), T.next + 0.0625)(t);
    const one = ghost(first(p), k.span(t, T.next, T.next + 0.125));
    // Unseen gone strokes keep later ink wet.
    return [
      ...ghost([...frame, ...menuBar], away), ...ghost(pop(menu, T.view, t), k.span(t, T.present, T.present + 0.125)),
      ...pop(screen, T.full + 0.25, t, 0.375), k.rect(p.x, p.y, p.w, p.h, { w: 0.8 }), ...one, ...two, ...laser(t),
    ];
  },
  // View, Present from Beginning, click on, then the laser.
  cursor(t, tip, to) {
    const page = [TOP[0] - 360, TOP[1] + 260];
    if (t >= T.laser[0] && t < T.off) return laserAt(t);
    return k.keys(t, [
      [this.t1, tip], [T.view, VIEW_AT, 'out'], [19.375, VIEW_AT], [T.present, PRESENT_AT, 'inOut'], [20.0, PRESENT_AT],
      [20.75, page, 'inOut'], [T.next, page], [T.laser[0], page], [T.off, laserAt(T.off)], [T.off + 0.0625, laserAt(T.off)], [23.875, to, 'inOut'],
    ]);
  },
  clicks: [[T.view, ...VIEW_AT], [T.present, ...PRESENT_AT], [T.next, TOP[0] - 360, TOP[1] + 260]],
  cam: { x: 960, y: 540, w: 1840 },
};

export default chapter({ id: 'c04', start: 18, end: 24, app: 'pdf', parts: [pdf] });
