// ElyDoc: a substitute is chosen, the page resets.
import { kit as k } from '../lib/kit/index.js';
import { chapter } from './chapter.js';
import { ghost, reveal } from './util.js';

const X = 160;
const Y = 80;
const T = { ask: 37.5, open: 38.0, pick: 38.75, close: 40.25 };
const thin = { w: 0.42 };
const ui = { w: 0.75 };
const small = (s, x, y, o = {}) => k.text(s, { x, y, size: 36, w: 0.72, ...o });
const at = (list, on) => list.map((s) => ({ ...s, show: on ? [0, 1] : [0, 0] }));
const pop = (list, a, t, d = 0.25) => (t >= a ? reveal(list, k.ease.out(k.span(t, a, a + d))) : at(list, false));

const frame = k.window(X, Y, 1600, 920, { title: 'Letter.docx', titleSize: 36, bar: 56, w: 0.8 });

// The banner names the missing font and what draws it.
const ASK = { x: 1370, y: 158, w: 366, h: 62 };
const banner = [
  k.line(X, 244, X + 1600, 244, thin), ...small('Lines and pages may move.', 200, 222),
  k.rect(ASK.x, ASK.y, ASK.w, ASK.h, { ...ui, r: 10 }), ...small('Choose substitutes…', ASK.x + ASK.w / 2, ASK.y + 43, { align: 'center' }),
];
const missing = (used) => small(`Fonts not on this computer: Optima (shown in ${used}).`, 200, 176);

// The letter, broken into lines by each face's widths.
const WORDS = 'Thank you for the pictures from the lake. We put the best one by the door, where the morning light finds it first.'.split(' ');
const ROOM = { x: 420, y: 330, w: 1080, lead: 66 };
function letter(font) {
  const o = { size: 46, font, w: 0.9 };
  const space = k.measure('a b', o).w - k.measure('ab', o).w;
  let x = 0;
  let row = 0;
  return WORDS.flatMap((word) => {
    const { w } = k.measure(word, o);
    if (x > 0 && x + w > ROOM.w) [x, row] = [0, row + 1];
    const list = k.text(word, { ...o, x: ROOM.x + x, y: ROOM.y + row * ROOM.lead });
    x += w + space;
    return list;
  });
}
const before = [...missing('Arial'), ...letter('sans')];
const after = [...missing('Georgia'), ...letter('serif')];

// The dialog: its hint, the font's row, Close.
const D = { x: 420, y: 530, w: 1080, h: 440 };
const BOX = { x: D.x + 600, y: D.y + 230, w: 430, h: 64 };
const card = [
  k.rect(D.x, D.y, D.w, D.h, { w: 1.0, r: 14 }), ...k.text('Substitute fonts', { x: D.x + 50, y: D.y + 72, size: 46, w: 1.0 }),
  ...small('Changes apply right away and are saved for future', D.x + 50, D.y + 128), ...small('documents. If the original font is installed later, it is', D.x + 50, D.y + 172),
  ...small('used instead.', D.x + 50, D.y + 216), ...small('Optima', D.x + 50, BOX.y + 44, { size: 40 }), k.rect(BOX.x, BOX.y, BOX.w, BOX.h, { ...ui, r: 10 }),
  k.poly([[BOX.x + BOX.w - 44, BOX.y + 26], [BOX.x + BOX.w - 33, BOX.y + 37], [BOX.x + BOX.w - 22, BOX.y + 26]], ui),
];
const auto = small('Automatic', BOX.x + 20, BOX.y + 45);
const georgia = small('Georgia', BOX.x + 20, BOX.y + 45, { w: 0.9 });
const CLOSE = { x: D.x + D.w - 210, y: D.y + 350, w: 160, h: 60 };
const close = [k.rect(CLOSE.x, CLOSE.y, CLOSE.w, CLOSE.h, { ...ui, r: 10 }), ...small('Close', CLOSE.x + CLOSE.w / 2, CLOSE.y + 42, { align: 'center' })];
const L = { x: BOX.x, y: BOX.y + 70, row: 52 };
const list = [k.rect(L.x, L.y, BOX.w, L.row * 3 + 14, { w: 1.0, r: 10 }), ...['Automatic', 'Arial', 'Georgia'].flatMap((s, i) => small(s, L.x + 20, L.y + 43 + i * L.row))];
const ASK_AT = [ASK.x + 190, ASK.y + 36];
const OPEN_AT = [BOX.x + BOX.w - 33, BOX.y + 34];
const PICK_AT = [L.x + 210, L.y + 34 + 2 * L.row];
const CLOSE_AT = [CLOSE.x + 90, CLOSE.y + 34];

const doc = {
  t0: 36.75,
  t1: 37.3125,
  strokes(t) {
    const swapped = k.span(t, T.pick, T.pick + 0.125);
    const covered = Math.min(k.span(t, T.open, T.open + 0.125), 1 - swapped);
    const gone = k.ease.in(k.span(t, T.close + 0.0625, T.close + 0.3125));
    const dialog = [
      ...pop(card, T.ask, t, 0.3125), ...ghost(pop(auto, T.ask + 0.125, t, 0.1875), swapped), ...ghost(pop(close, T.ask + 0.125, t, 0.1875), covered),
      ...ghost(pop(list, T.open, t), swapped), ...pop(georgia, T.pick + 0.125, t),
    ];
    return [...frame, ...banner, ...ghost(before, swapped), ...(gone > 0 ? ghost(dialog, gone) : dialog), ...pop(after, T.pick + 0.1875, t, 0.875)];
  },
  // Choose substitutes, open the list, Georgia, Close.
  cursor(t, tip, to) {
    return k.keys(t, [
      [this.t1, tip], [T.ask, ASK_AT, 'out'], [37.5625, ASK_AT], [T.open, OPEN_AT, 'inOut'], [38.25, OPEN_AT],
      [T.pick, PICK_AT, 'inOut'], [39.75, PICK_AT], [T.close, CLOSE_AT, 'inOut'], [40.875, CLOSE_AT], [41.75, to, 'inOut'],
    ]);
  },
  clicks: [[T.ask, ...ASK_AT], [T.open, ...OPEN_AT], [T.pick, ...PICK_AT], [T.close, ...CLOSE_AT]],
  cam: { x: 960, y: 540, w: 1760 },
};

export default chapter({ id: 'c07', start: 36, end: 42, app: 'doc', parts: [doc] });
