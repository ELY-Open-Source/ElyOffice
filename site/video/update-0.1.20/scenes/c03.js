// ElyDoc: a tracked deletion leaves the line; numbering restarts.
import { kit as k } from '../lib/kit/index.js';
import { chapter } from './chapter.js';
import { reveal, settle, shift, swap } from './util.js';

const X = 160;
const Y = 80;
const SIZE = 36;
const T = { from: 13.5, to: 13.875, cut: 14.25, card: 14.5, menu: 15.25, restart: 16.0 };
const thin = { w: 0.45 };
const ui = { w: 0.75 };
const say = (s, x, y, o = {}) => k.text(s, { x, y, size: SIZE, w: 0.8, ...o });
const wide = (s) => k.measure(s, { size: SIZE }).w;
const small = (s, x, y) => k.text(s, { x, y, size: 28, w: 0.7 });
const at = (list, on) => list.map((s) => ({ ...s, show: on ? [0, 1] : [0, 0] }));

const frame = k.window(X, Y, 1600, 920, { title: 'Launch.docx', titleSize: 28, bar: 56, w: 0.8 });
const rule = k.line(X, 200, X + 1600, 200, thin);
const trackOn = [k.rect(220, 146, 46, 26, { ...ui, r: 13 }), k.circle(253, 159, 9, ui), ...small('Track Changes', 280, 170)];

const page = k.rect(260, 240, 900, 720, { w: 0.8 });
const L = 320;

// "The launch moves to May June."
const lead = 'The launch moves to ';
const may = say('May ', L + wide(lead), 340);
const june = say('June.', L + wide(lead + 'May '), 340);
const sweep = (t) => {
  const u = k.ease.inOut(k.span(t, T.from, T.to));
  const s = k.rect(L + wide(lead) - 6, 304, 12 + wide('May') * u, 50, { w: 0.6 });
  return { ...s, show: t >= T.from && t < T.cut ? [0, 1] : [0, 0] };
};

const CARD = { x: 1200, y: 280 };
const card = [k.rect(CARD.x, CARD.y, 480, 140, { ...ui, r: 12 }), ...small('Deleted by Ana', CARD.x + 24, CARD.y + 54),
  ...say('May', CARD.x + 24, CARD.y + 108, { size: 32 }), k.line(CARD.x + 20, CARD.y + 96, CARD.x + 30 + wide('May') * 0.9, CARD.y + 96, ui)];

// A numbered list: 3 and 4 restart at 1.
const ITEMS = ['Plan', 'Build', 'Ship', 'Review'];
const rowY = (i) => 470 + i * 70 + (i > 1 ? 40 : 0);
const items = ITEMS.flatMap((s, i) => say(s, L + 60, rowY(i)));
const num = (n, i) => say(`${n}.`, L, rowY(i));
const fixed = [num(1, 0), num(2, 1)].flat();
const renumber = [swap(num(3, 2), num(1, 2), T.restart), swap(num(4, 3), num(2, 3), T.restart + 0.0625)];

const MENU = { x: 520, y: 620, w: 420, row: 56 };
const LABELS = ['Restart at 1', 'Continue numbering', 'Set numbering value…', 'Change number style'];
const menu = [k.rect(MENU.x, MENU.y, MENU.w, MENU.row * LABELS.length + 16, { ...ui, r: 10 }),
  ...LABELS.flatMap((s, i) => small(s, MENU.x + 24, MENU.y + 46 + i * MENU.row))];
const RESTART = [MENU.x + 120, MENU.y + 36];
const THREE = [L + 18, rowY(2) - 12];

const doc = {
  t0: 12.75,
  t1: 13.375,
  strokes(t) {
    const out = k.ease.in(k.span(t, T.cut, T.cut + 0.125));
    const slide = -wide('May ') * settle(t - T.cut - 0.125, 16, 8);
    const cardU = k.ease.out(k.span(t, T.card, T.card + 0.375));
    return [
      ...frame, rule, ...trackOn, page, ...say(lead, L, 340), ...k.leave(may, out), ...shift(june, slide, 0), sweep(t),
      ...(t >= T.card ? reveal(card, cardU) : at(card, false)),
      ...fixed, ...items, ...renumber.flatMap((r) => r(t).flat()),
      ...at(menu, t >= T.menu && t < T.restart + 0.125),
    ];
  },
  // Select "May", delete it, right-click 3, Restart at 1.
  cursor(t, tip, to) {
    const a = [L + wide(lead) - 4, 330];
    const b = [L + wide(lead + 'May'), 330];
    return k.keys(t, [
      [this.t1, tip], [T.from, a, 'out'], [T.to, b, 'inOut'], [14.75, b], [T.menu, THREE, 'inOut'], [15.5, THREE],
      [T.restart, RESTART, 'inOut'], [16.75, RESTART], [17.75, to, 'inOut'],
    ]);
  },
  clicks: [[T.from, L + wide(lead) - 4, 330], [T.menu, ...THREE], [T.restart, ...RESTART]],
  cam: { x: 960, y: 540, w: 1820 },
};

export default chapter({ id: 'c03', start: 12, end: 18, app: 'doc', parts: [doc] });
