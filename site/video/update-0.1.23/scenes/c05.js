// ElyTable: the Symbol menu changes a column's currency.
import { kit as k } from '../lib/kit/index.js';
import { chapter } from './chapter.js';
import { ghost, reveal } from './util.js';

const X = 160;
const Y = 80;
const T = { open: 25.25, euro: 26.0, again: 26.75, won: 27.375 };
const thin = { w: 0.42 };
const ui = { w: 0.75 };
const small = (s, x, y, o = {}) => k.text(s, { x, y, size: 38, w: 0.75, ...o });
const at = (list, on) => list.map((s) => ({ ...s, show: on ? [0, 1] : [0, 0] }));
const pop = (list, a, t, d = 0.25) => (t >= a ? reveal(list, k.ease.out(k.span(t, a, a + d))) : at(list, false));

const frame = k.window(X, Y, 1600, 920, { title: 'Prices.xlsx', titleSize: 36, bar: 56, w: 0.8 });

const G = { x: 200, y: 180, row: 84, cols: [200, 280, 640, 1080] };
const rowY = (r) => G.y + G.row * r;
const grid = [
  k.stroke(Array.from({ length: 7 }, (_, i) => (i % 2 ? [[G.cols[3], rowY(i)], [G.x, rowY(i)]] : [[G.x, rowY(i)], [G.cols[3], rowY(i)]])).flat(), thin),
  k.stroke(G.cols.flatMap((x, i) => (i % 2 ? [[x, rowY(6)], [x, G.y]] : [[x, G.y], [x, rowY(6)]])), thin),
];
const cell = (r) => rowY(r) + 56;
const heads = ['A', 'B'].flatMap((c, i) => small(c, (G.cols[i + 1] + G.cols[i + 2]) / 2, cell(0), { align: 'center' }));
const nums = [1, 2, 3, 4, 5].flatMap((n) => small(String(n), (G.cols[0] + G.cols[1]) / 2, cell(n), { align: 'center' }));
const items = ['Item', 'Desk', 'Chair', 'Lamp', 'Shelf'].flatMap((s, i) => small(s, G.cols[1] + 20, cell(i + 1)));
const price = small('Price', G.cols[2] + 20, cell(1));
const chosen = k.rect(G.cols[2], rowY(2), G.cols[3] - G.cols[2], G.row * 4, { w: 1.3 });

// The same numbers under each code.
const PRICES = [1200, 340, 85, 410];
const comma = (n) => String(n).replace(/\B(?=(\d{3})+$)/g, ',');
const column = (sign, tail) => PRICES.flatMap((n, i) => small(`${sign}${comma(n)}${tail}`, G.cols[3] - 20, cell(i + 2), { align: 'right', w: 0.9 }));

// The Format panel's Number group.
const P = { x: 1130, w: 590 };
const BOX = { x: P.x + 200, w: 390, h: 62 };
const chevron = (y) => k.poly([[BOX.x + BOX.w - 44, y + 25], [BOX.x + BOX.w - 33, y + 36], [BOX.x + BOX.w - 22, y + 25]], ui);
const picker = (label, y) => [...small(label, P.x + 20, y + 44), k.rect(BOX.x, y, BOX.w, BOX.h, { ...ui, r: 10 }), chevron(y)];
const KIND = 270;
const SIGN = 362;
const panel = [
  k.line(P.x - 20, Y + 57, P.x - 20, Y + 920, thin), ...k.text('Number', { x: P.x + 20, y: 226, size: 44, w: 0.95 }),
  ...picker('Format', KIND), ...small('Currency', BOX.x + 20, KIND + 44), ...picker('Symbol', SIGN),
];
const named = (s) => small(s, BOX.x + 20, SIGN + 44);

// All seven currencies, under the Symbol box.
const LIST = ['$ USD', '¥ CNY', '€ EUR', '£ GBP', '¥ JPY', '₩ KRW', '₫ VND'];
const L = { x: BOX.x, y: SIGN + 70, row: 62 };
const list = [k.rect(L.x, L.y, BOX.w, L.row * LIST.length + 16, { w: 1.0, r: 10 }), ...LIST.flatMap((s, i) => small(s, L.x + 20, L.y + 52 + i * L.row))];
const SIGN_AT = [BOX.x + BOX.w - 33, SIGN + 32];
const rowAt = (i) => [L.x + 230, L.y + 40 + i * L.row];

const STATES = [['$', '.00', '$ USD'], ['€', '.00', '€ EUR'], ['₩', '', '₩ KRW']];
const values = STATES.map(([sign, tail, name]) => [...named(name), ...column(sign, tail)]);

const table = {
  t0: 24.75,
  t1: 25.125,
  strokes(t) {
    const gone = (a) => k.span(t, a, a + 0.125);
    return [
      ...frame, ...grid, ...heads, ...nums, ...items, ...price, chosen, ...panel,
      ...ghost(values[0], gone(T.euro)), ...ghost(pop(list, T.open, t), gone(T.euro)),
      ...ghost(pop(values[1], T.euro + 0.125, t, 0.3125), gone(T.won)), ...ghost(pop(list, T.again, t), gone(T.won)),
      ...pop(values[2], T.won + 0.125, t, 0.375),
    ];
  },
  // Symbol, euro; Symbol, won.
  cursor(t, tip, to) {
    return k.keys(t, [
      [this.t1, tip], [T.open, SIGN_AT, 'out'], [25.5, SIGN_AT], [T.euro, rowAt(2), 'inOut'], [26.25, rowAt(2)],
      [T.again, SIGN_AT, 'inOut'], [26.9375, SIGN_AT], [T.won, rowAt(5), 'inOut'], [28.5, rowAt(5)], [29.75, to, 'inOut'],
    ]);
  },
  clicks: [[T.open, ...SIGN_AT], [T.euro, ...rowAt(2)], [T.again, ...SIGN_AT], [T.won, ...rowAt(5)]],
  cam: { x: 960, y: 540, w: 1760 },
};

export default chapter({ id: 'c05', start: 24, end: 30, app: 'table', parts: [table] });
