// ElyDoc: LaTeX goes in, the page draws it.
import { kit as k } from '../lib/kit/index.js';
import { chapter } from './chapter.js';
import { ghost, lean, reveal } from './util.js';

const X = 160;
const Y = 80;
const T = { latex: 7.75, paste: 8.75, insert: 9.5 };
const thin = { w: 0.45 };
const ui = { w: 0.75 };
const small = (s, x, y, o = {}) => k.text(s, { x, y, size: 38, w: 0.75, ...o });
const at = (list, on) => list.map((s) => ({ ...s, show: on ? [0, 1] : [0, 0] }));
const pop = (list, a, t, d = 0.25) => (t >= a ? reveal(list, k.ease.out(k.span(t, a, a + d))) : at(list, false));

const frame = k.window(X, Y, 1600, 920, { title: 'Notes.docx', titleSize: 36, bar: 56, w: 0.8 });
const page = [...k.text('Two answers', { x: 420, y: 230, size: 56, w: 1.0 }), k.line(420, 270, 1500, 270, thin), k.line(420, 312, 1290, 312, thin)];

// The formula as the page shows it.
const F = { x: 640, y: 420, size: 58 };
const math = (s, x, y) => lean(k.text(s, { x, y, size: F.size, w: 1.0 }), y);
const plain = (s, x, y) => k.text(s, { x, y, size: F.size, w: 1.0 });
const formula = [
  ...math('x', F.x, F.y + 20), ...plain('=', F.x + 60, F.y + 20),
  ...plain('−', F.x + 140, F.y - 22), ...math('b', F.x + 185, F.y - 22), ...plain('±', F.x + 250, F.y - 22),
  k.poly([[F.x + 316, F.y - 36], [F.x + 326, F.y - 42], [F.x + 340, F.y - 14], [F.x + 358, F.y - 78], [F.x + 414, F.y - 78]], { w: 0.9 }),
  ...math('d', F.x + 364, F.y - 22),
  k.line(F.x + 130, F.y, F.x + 424, F.y, { w: 1.0 }),
  ...plain('2', F.x + 236, F.y + 60), ...math('a', F.x + 272, F.y + 60),
];

// The dialog: a syntax switch, a field, two buttons.
const D = { x: 440, y: 500, w: 1040, h: 460 };
const SEG = { x: D.x + 50, y: D.y + 150, w: 440, h: 60 };
const box = [k.rect(D.x, D.y, D.w, D.h, { w: 1.0, r: 14 }), ...k.text('Insert Formula', { x: D.x + 50, y: D.y + 75, size: 46, w: 1.0 })];
const syntax = [
  ...small('Syntax', SEG.x, SEG.y - 18), k.rect(SEG.x, SEG.y, SEG.w, SEG.h, { ...ui, r: 10 }),
  ...small('StarMath', SEG.x + 110, SEG.y + 43, { align: 'center' }), ...small('LaTeX', SEG.x + 330, SEG.y + 43, { align: 'center' }),
];
const picked = (u) => k.rect(SEG.x + 6 + 220 * u, SEG.y + 6, 208, SEG.h - 12, { w: 1.1, r: 8 });
const FIELD = { x: D.x + 50, y: D.y + 280, w: D.w - 100, h: 66 };
const field = [...small('Formula', FIELD.x, FIELD.y - 18), k.rect(FIELD.x, FIELD.y, FIELD.w, FIELD.h, { ...ui, r: 10 })];
const latex = k.text('x = \\frac{-b \\pm \\sqrt{d}}{2a}', { x: FIELD.x + 22, y: FIELD.y + 46, size: 38, w: 0.85, font: 'mono' });
const BTN = { y: D.y + 376, h: 60 };
const button = (s, x, w, o) => [k.rect(x, BTN.y, w, BTN.h, { ...o, r: 10 }), ...small(s, x + w / 2, BTN.y + 43, { align: 'center' })];
const buttons = [...button('Cancel', D.x + D.w - 390, 160, ui), ...button('Insert', D.x + D.w - 210, 160, { w: 1.2 })];
const LATEX_AT = [SEG.x + 330, SEG.y + 32];
const FIELD_AT = [FIELD.x + 760, FIELD.y + 34];
const INSERT_AT = [D.x + D.w - 130, BTN.y + 30];

const doc = {
  t0: 6.75,
  t1: 7.375,
  strokes(t) {
    const gone = k.ease.in(k.span(t, T.insert + 0.0625, T.insert + 0.3125));
    const dialog = [...box, ...syntax, picked(k.ease.inOut(k.span(t, T.latex, T.latex + 0.25))), ...field, ...buttons, ...pop(latex, T.paste, t, 0.375)];
    return [...frame, ...page, ...ghost(dialog, gone), ...pop(formula, T.insert + 0.375, t, 0.75)];
  },
  // LaTeX, paste into the field, Insert.
  cursor(t, tip, to) {
    return k.keys(t, [
      [this.t1, tip], [T.latex, LATEX_AT, 'out'], [8.0, LATEX_AT], [8.5, FIELD_AT, 'inOut'], [9.125, FIELD_AT],
      [T.insert, INSERT_AT, 'inOut'], [10.75, INSERT_AT], [11.75, to, 'inOut'],
    ]);
  },
  clicks: [[T.latex, ...LATEX_AT], [8.5, ...FIELD_AT], [T.insert, ...INSERT_AT]],
  cam: { x: 960, y: 540, w: 1760 },
};

export default chapter({ id: 'c02', start: 6, end: 12, app: 'doc', parts: [doc] });
