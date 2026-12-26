// ElyPDF on Windows: two-sided pairs the pages, then prints.
import { kit as k } from '../lib/kit/index.js';
import { chapter } from './chapter.js';
import { ghost, reveal, swap } from './util.js';

const X = 160;
const Y = 80;
const T = { open: 13.875, pick: 14.5, print: 16.0 };
const thin = { w: 0.42 };
const ui = { w: 0.75 };
const small = (s, x, y, o = {}) => k.text(s, { x, y, size: 36, w: 0.72, ...o });
const at = (list, on) => list.map((s) => ({ ...s, show: on ? [0, 1] : [0, 0] }));
const pop = (list, a, t, d = 0.25) => (t >= a ? reveal(list, k.ease.out(k.span(t, a, a + d))) : at(list, false));

const frame = k.window(X, Y, 1600, 920, { title: 'Report.pdf', titleSize: 36, bar: 56, w: 0.8 });
const P = { x: 1210, y: 137, w: 550 };
const side = k.line(P.x, P.y, P.x, Y + 920, thin);

// The settings, scrolled past the printer and the copies.
const ROWS = [['Page range', 'All pages', 190], ['Odd or even', 'Odd and even', 322], ['Two-sided printing', '', 454]];
const chevron = (x, y) => k.poly([[x, y], [x + 11, y + 11], [x + 22, y]], ui);
const boxAt = (y) => [P.x + 30, y + 16, P.w - 60, 58];
const rows = ROWS.flatMap(([label, value, y]) => {
  const [x, by, w, h] = boxAt(y);
  return [...small(label, x, y), k.rect(x, by, w, h, { ...ui, r: 10 }), ...(value ? small(value, x + 20, by + 42) : []), chevron(x + w - 44, by + 24)];
});
const SIDES = boxAt(454);
const one = small('One side', SIDES[0] + 20, SIDES[1] + 42);
const long = small('Both sides, long edge', SIDES[0] + 20, SIDES[1] + 42);
const count = (n) => small(`Pages: 6 · Sheets: ${n}`, SIDES[0], 594);
const button = (s, y, o) => [k.rect(SIDES[0], y, SIDES[2], 62, { ...o, r: 10 }), ...small(s, SIDES[0] + SIDES[2] / 2, y + 43, { align: 'center' })];
const buttons = [...button('Print', 760, { w: 1.2 }), ...button('System dialog…', 838, ui), ...small('Cancel', SIDES[0] + SIDES[2] / 2, 954, { align: 'center' })];

// The four choices, over what lies below.
const L = { x: SIDES[0], y: SIDES[1] + 66, w: SIDES[2], row: 56 };
const CHOICES = ["Printer's setting", 'One side', 'Both sides, long edge', 'Both sides, short edge'];
const list = [k.rect(L.x, L.y, L.w, L.row * 4 + 16, { w: 1.0, r: 10 }), ...CHOICES.flatMap((s, i) => small(s, L.x + 20, L.y + 48 + i * L.row))];
const OPEN_AT = [SIDES[0] + SIDES[2] - 34, SIDES[1] + 30];
const PICK_AT = [L.x + 260, L.y + 36 + 2 * L.row];
const PRINT_AT = [SIDES[0] + SIDES[2] / 2 + 70, 794];

// Six pages; two on a sheet stand close.
const PG = { w: 200, h: 283, x: 215, y: 190, gap: 46, near: 14, down: 390 };
const placeAt = (i, u) => {
  const c = i % 4;
  const apart = c * (PG.w + PG.gap);
  const paired = Math.floor(c / 2) * (2 * PG.w + PG.near + PG.gap) + (c % 2) * (PG.w + PG.near);
  return [PG.x + k.lerp(apart, paired, u), PG.y + Math.floor(i / 4) * PG.down];
};
const pages = (u) => Array.from({ length: 6 }, (_, i) => {
  const [x, y] = placeAt(i, u);
  const lines = [0, 1, 2, 3].map((j) => k.line(x + 28, y + 70 + j * 44, x + PG.w - 28 - 50 * k.hash('c03', i, j), y + 70 + j * 44, thin));
  return [k.rect(x, y, PG.w, PG.h, { w: 0.85 }), ...lines, ...small(String(i + 1), x + PG.w / 2, y + PG.h + 42, { align: 'center' })];
}).flat();

// Printing closes the preview: the document, and the toast.
const doc = [
  k.rect(660, 180, 600, 820, { w: 0.85 }), ...k.text('Report', { x: 730, y: 300, size: 60, w: 1.0 }),
  ...[370, 420, 470, 550, 600, 650, 730, 780].map((y, i) => k.line(730, y, 1190 - 60 * (i % 3), y, thin)),
];
const TOAST = { x: 1320, y: 880, w: 410, h: 90 };
const toast = [k.rect(TOAST.x, TOAST.y, TOAST.w, TOAST.h, { w: 1.1, r: 12 }), ...k.text('Sent to printer', { x: TOAST.x + 50, y: TOAST.y + 58, size: 42, w: 0.9 })];

const pdf = {
  t0: 12.75,
  t1: 13.375,
  strokes(t) {
    const u = k.ease.inOut(k.span(t, T.pick + 0.0625, T.pick + 0.4375));
    const shut = k.span(t, T.pick, T.pick + 0.125);
    const under = Math.min(k.span(t, T.open, T.open + 0.125), 1 - shut);
    const [oldSide, newSide] = swap(one, long, T.pick + 0.125)(t);
    const [oldCount, newCount] = swap(count(6), count(3), T.pick + 0.25)(t);
    const away = k.ease.in(k.span(t, T.print + 0.125, T.print + 0.375));
    const lower = ghost([...oldCount, ...buttons], under);
    const preview = [side, ...rows, ...pages(u), ...lower, ...ghost(pop(list, T.open, t), shut), ...oldSide, ...newSide, ...newCount];
    return [...frame, ...(away > 0 ? ghost(preview, away) : preview), ...pop(doc, T.print + 0.375, t, 0.5), ...pop(toast, T.print + 0.875, t, 0.375)];
  },
  // Open the choices, pick long edge, print.
  cursor(t, tip, to) {
    return k.keys(t, [
      [this.t1, tip], [T.open, OPEN_AT, 'out'], [14.0, OPEN_AT], [T.pick, PICK_AT, 'inOut'], [15.25, PICK_AT],
      [T.print, PRINT_AT, 'inOut'], [17.0, PRINT_AT], [17.75, to, 'inOut'],
    ]);
  },
  clicks: [[T.open, ...OPEN_AT], [T.pick, ...PICK_AT], [T.print, ...PRINT_AT]],
  cam: { x: 960, y: 540, w: 1760 },
};

export default chapter({ id: 'c03', start: 12, end: 18, app: 'pdf', parts: [pdf] });
