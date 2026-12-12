// ElyDoc mail merge: preview one record, generate a range.
import { kit as k } from '../lib/kit/index.js';
import { chapter } from './chapter.js';
import { reveal, swap } from './util.js';

const X = 160;
const Y = 80;
const T = { record: 13.5, three: 13.75, preview: 14.5, range: 15.0, from: 15.25, to: 15.5, generate: 16.0, done: 16.25 };
const thin = { w: 0.45 };
const ui = { w: 0.75 };
const small = (s, x, y, o = {}) => k.text(s, { x, y, size: 38, w: 0.7, ...o });
const at = (list, on) => list.map((s) => ({ ...s, show: on ? [0, 1] : [0, 0] }));
const pop = (list, a, t, d = 0.25) => (t >= a ? reveal(list, k.ease.out(k.span(t, a, a + d))) : at(list, false));

const frame = k.window(X, Y, 1600, 920, { title: 'Letter.docx', titleSize: 36, bar: 56, w: 0.8 });

// Tabs: the template, then its preview.
const TAB = { y: 146, h: 50 };
const tab1 = [k.rect(200, TAB.y, 230, TAB.h, { ...ui, r: 8 }), ...small('Letter.docx', 222, TAB.y + 38)];
const tab2 = [k.rect(446, TAB.y, 380, TAB.h, { w: 1.1, r: 8 }), ...small('Letter.docx record 3', 466, TAB.y + 38)];
const rule = k.line(X, 210, X + 1600, 210, thin);

const page = k.rect(240, 250, 780, 710, { w: 0.8 });
const L = 300;
const dear = k.text('Dear ', { x: L, y: 360, size: 38, w: 0.8 });
const field = k.text('«Name»,', { x: L + k.measure('Dear ', { size: 38 }).w, y: 360, size: 38, w: 0.8 });
const name = k.text('Mia,', { x: L + k.measure('Dear ', { size: 38 }).w, y: 360, size: 38, w: 0.8 });
const filler = [[440, 940], [500, 900], [560, 820], [680, 960], [740, 860]].map(([y, x1]) => k.line(L, y, x1, y, thin));
const fill = swap(field, name, T.preview + 0.125);

// The Mail Merge panel.
const P = { x: 1080, y: 250 };
const box = (x, y, w = 110) => k.rect(x, y, w, 56, { ...ui, r: 8 });
const button = (s, x, y, w) => [k.rect(x, y, w, 56, { ...ui, r: 10 }), ...small(s, x + w / 2, y + 38, { align: 'center' })];
const heading = k.text('Mail Merge', { x: P.x, y: P.y + 40, size: 40, w: 0.9 });
const recordRow = [...small('Record', P.x, P.y + 140), box(P.x + 170, P.y + 100), ...button('Preview', P.x + 300, P.y + 100, 170)];
const three = small('3', P.x + 196, P.y + 140);
const SEG = { x: P.x + 170, y: P.y + 200, w: 450 };
const segs = [k.rect(SEG.x, SEG.y, SEG.w, 56, { ...ui, r: 10 }), ...small('All', SEG.x + 70, SEG.y + 38, { align: 'center' }),
  ...small('Current', SEG.x + 210, SEG.y + 38, { align: 'center' }), ...small('Range', SEG.x + 370, SEG.y + 38, { align: 'center' })];
const records = [...small('Records', P.x, P.y + 238), ...segs];
const picked = (u) => k.rect(SEG.x + 6 + 294 * u, SEG.y + 6, 144, 44, { w: 1.1, r: 8 });
const rangeRow = [...small('From', P.x + 170, P.y + 340), box(P.x + 280, P.y + 300), ...small('To', P.x + 415, P.y + 340), box(P.x + 470, P.y + 300)];
const two = small('2', P.x + 306, P.y + 340);
const four = small('4', P.x + 496, P.y + 340);
const generate = button('Generate…', P.x + 170, P.y + 400, 220);

// The toast under the panel.
const TOAST = { x: P.x, y: 820, w: 560, h: 80 };
const toast = [k.rect(TOAST.x, TOAST.y, TOAST.w, TOAST.h, { ...ui, r: 12 }), ...small('Wrote 3 files to Letters', TOAST.x + 28, TOAST.y + 50)];

const AIM = {
  record: [P.x + 225, P.y + 128], preview: [P.x + 385, P.y + 128], range: [SEG.x + 370, SEG.y + 28],
  from: [P.x + 335, P.y + 328], to: [P.x + 525, P.y + 328], generate: [P.x + 280, P.y + 428],
};

const doc = {
  t0: 12.75,
  t1: 13.375,
  strokes(t) {
    const [oldName, newName] = fill(t);
    const seg = k.ease.inOut(k.span(t, T.range, T.range + 0.25));
    return [
      ...frame, ...tab1, rule, page, ...dear, ...oldName, ...newName, ...filler,
      ...heading, ...recordRow, ...records, picked(seg), ...generate,
      ...pop(three, T.three, t, 0.125), ...pop(tab2, T.preview, t),
      ...pop(rangeRow, T.range + 0.125, t), ...pop(two, T.from + 0.125, t, 0.125), ...pop(four, T.to + 0.125, t, 0.125),
      ...pop(toast, T.done, t, 0.375),
    ];
  },
  // Record 3, Preview, Range 2 to 4, Generate.
  cursor(t, tip, to) {
    return k.keys(t, [
      [this.t1, tip], [T.record, AIM.record, 'out'], [14.0, AIM.record], [T.preview, AIM.preview, 'inOut'], [14.75, AIM.preview],
      [T.range, AIM.range, 'inOut'], [T.range + 0.125, AIM.range], [T.from, AIM.from, 'inOut'], [T.from + 0.125, AIM.from],
      [T.to, AIM.to, 'inOut'], [T.to + 0.125, AIM.to], [T.generate, AIM.generate, 'inOut'], [16.75, AIM.generate], [17.75, to, 'inOut'],
    ]);
  },
  clicks: [[T.record, ...AIM.record], [T.preview, ...AIM.preview], [T.range, ...AIM.range], [T.from, ...AIM.from], [T.to, ...AIM.to],
    [T.generate, ...AIM.generate]],
  cam: { x: 960, y: 540, w: 1760 },
};

export default chapter({ id: 'c03', start: 12, end: 18, app: 'doc', parts: [doc] });
