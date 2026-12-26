// ElyShow: a drag shows its copy; Union makes one shape.
import { kit as k } from '../lib/kit/index.js';
import { chapter } from './chapter.js';
import { ghost, nearest, reveal } from './util.js';

const X = 160;
const Y = 80;
const T = { grab: 31.25, drop: 32.0, both: 32.75, menu: 33.25, sub: 33.625, union: 34.0 };
const thin = { w: 0.42 };
const ui = { w: 0.75 };
const small = (s, x, y, o = {}) => k.text(s, { x, y, size: 38, w: 0.75, ...o });
const at = (list, on) => list.map((s) => ({ ...s, show: on ? [0, 1] : [0, 0] }));
const pop = (list, a, t, d = 0.25) => (t >= a ? reveal(list, k.ease.out(k.span(t, a, a + d))) : at(list, false));

const frame = k.window(X, Y, 1600, 920, { title: 'Launch.pptx', titleSize: 36, bar: 56, w: 0.8 });
const slide = k.rect(210, 180, 1500, 780, { w: 0.6 });

// A box, and a disc for its edge.
const B = { x: 330, y: 230, w: 420, h: 300 };
const R = 150;
const FROM = [1180, 640];
const TO = [B.x + B.w, B.y + B.h / 2];
const block = k.rect(B.x, B.y, B.w, B.h, { w: 1.2 });
const disc = ([x, y], o = {}) => k.circle(x, y, R, { w: 1.2, ...o });

// One frame's eight handles, round all that is picked.
const square = (x, y) => k.rect(x - 7, y - 7, 14, 14, { w: 0.8 });
const handles = (x, y, w, h) => [[0, 0], [0.5, 0], [1, 0], [1, 0.5], [1, 1], [0.5, 1], [0, 1], [0, 0.5]].map(([u, v]) => square(x + u * w, y + v * h));

// The menu opens at a click on the disc.
const M = { x: 853, y: 483, w: 370, row: 60 };
const ROWS = ['Group', 'Merge Shapes', 'Bring to Front', 'Send to Back', 'New Comment'];
const SUBS = [1, 2, 3, 4];
const rowY = (i) => M.y + 48 + i * M.row;
const arrow = (i) => k.poly([[M.x + M.w - 34, rowY(i) - 22], [M.x + M.w - 24, rowY(i) - 12], [M.x + M.w - 34, rowY(i) - 2]], ui);
// Cut, copy and paste: one row of icons.
const I = { y: M.y + 38, cut: M.x + 70, copy: M.x + 185, paste: M.x + 300 };
const icons = [
  k.circle(I.cut - 9, I.y + 11, 5, ui), k.line(I.cut - 5, I.y + 7, I.cut + 10, I.y - 14, ui),
  k.circle(I.cut + 9, I.y + 11, 5, ui), k.line(I.cut + 5, I.y + 7, I.cut - 10, I.y - 14, ui),
  k.rect(I.copy - 5, I.y - 6, 18, 21, { ...ui, r: 3 }), k.poly([[I.copy - 5, I.y + 8], [I.copy - 13, I.y + 8], [I.copy - 13, I.y - 14], [I.copy + 5, I.y - 14], [I.copy + 5, I.y - 6]], ui),
  k.rect(I.paste - 12, I.y - 11, 24, 27, { ...ui, r: 3 }), k.rect(I.paste - 6, I.y - 16, 12, 8, { ...ui, r: 2 }),
];
const menu = [k.rect(M.x, M.y, M.w, M.row * (ROWS.length + 1) + 16, { w: 0.9, r: 10 }), ...icons, ...ROWS.flatMap((s, i) => small(s, M.x + 24, rowY(i + 1))), ...SUBS.map(arrow)];
const S = { x: M.x + M.w + 8, y: M.y + 2 * M.row, w: 250 };
const sub = [k.rect(S.x, S.y, S.w, M.row * 3 + 16, { w: 0.9, r: 10 }), ...['Union', 'Intersect', 'Subtract'].flatMap((s, i) => small(s, S.x + 24, S.y + 48 + i * M.row))];
const MERGE_AT = [M.x + 300, rowY(2) - 12];
const UNION_AT = [S.x + 170, S.y + 34];

// One outline: the box, then the disc's outer half.
const picked = handles(B.x, B.y, B.w + R, B.h);
const half = k.arc(TO[0], TO[1], R, Math.PI / 2, -Math.PI / 2).pts;
const united = nearest(k.stroke([...half, [B.x, B.y], [B.x, B.y + B.h], half[0]], { w: 1.6 }), [B.x, B.y]);

const show = {
  t0: 30.75,
  t1: 31.125,
  strokes(t) {
    const u = k.ease.inOut(k.span(t, T.grab + 0.0625, T.drop - 0.0625));
    const spot = [k.lerp(FROM[0], TO[0], u), k.lerp(FROM[1], TO[1], u)];
    const landed = k.span(t, T.drop, T.drop + 0.0625);
    const merged = k.span(t, T.union + 0.0625, T.union + 0.1875);
    const copy = t >= T.grab ? disc(spot, { alpha: 0.45 }) : at([disc(FROM)], false)[0];
    const closed = k.span(t, T.union, T.union + 0.125);
    // The open menu hides the corner handle under it.
    const under = Math.min(k.span(t, T.menu, T.menu + 0.125), 1 - closed);
    const marks = pop(picked, T.both, t);
    return [
      ...frame, slide, ...ghost([block], merged), ...ghost([disc(FROM)], landed),
      ...ghost([copy], landed), ...ghost(pop([disc(TO)], T.drop, t, 0.125), merged),
      ...marks.slice(0, 4), ...ghost([marks[4]], under), ...marks.slice(5),
      ...ghost(pop(menu, T.menu, t), closed), ...ghost(pop(sub, T.sub, t, 0.1875), closed),
      ...pop([united], T.union + 0.125, t, 0.5),
      k.line(300, 900, 760, 900, thin),
    ];
  },
  // Drag the disc over, take both, Merge Shapes, Union.
  cursor(t, tip, to) {
    const u = k.ease.inOut(k.span(t, T.grab + 0.0625, T.drop - 0.0625));
    if (t >= T.grab && t < T.drop) return [k.lerp(FROM[0], TO[0], u) + 40, k.lerp(FROM[1], TO[1], u) + 30];
    const held = [FROM[0] + 40, FROM[1] + 30];
    const left = [TO[0] + 40, TO[1] + 30];
    if (t < T.grab) return k.keys(t, [[this.t1, tip], [T.grab, held, 'out']]);
    const box = [B.x + 180, B.y + 170];
    const open = [M.x, M.y];
    return k.keys(t, [
      [T.drop, left], [32.25, left], [T.both, box, 'inOut'], [32.875, box], [T.menu, open, 'inOut'], [T.sub, MERGE_AT, 'inOut'],
      [T.union, UNION_AT, 'inOut'], [34.75, UNION_AT], [35.75, to, 'inOut'],
    ]);
  },
  clicks: [[T.both, B.x + 180, B.y + 170], [T.menu, M.x, M.y], [T.union, ...UNION_AT]],
  cam: { x: 960, y: 540, w: 1760 },
};

export default chapter({ id: 'c06', start: 30, end: 36, app: 'show', parts: [show] });
