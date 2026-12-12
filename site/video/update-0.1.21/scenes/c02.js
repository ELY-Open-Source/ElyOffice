// ElyDoc review: colour by change type; deletions leave the text.
import { kit as k } from '../lib/kit/index.js';
import { chapter } from './chapter.js';
import { ghost, reveal, settle, shift } from './util.js';

const X = 160;
const Y = 80;
const SIZE = 38;
const T = { kind: 7.75, hide: 9.5 };
const thin = { w: 0.45 };
const ui = { w: 0.75 };
const say = (s, x, y, o = {}) => k.text(s, { x, y, size: SIZE, w: 0.8, ...o });
const small = (s, x, y, o = {}) => k.text(s, { x, y, size: 38, w: 0.7, ...o });
const wide = (s, size = SIZE) => k.measure(s, { size }).w;

const frame = k.window(X, Y, 1600, 920, { title: 'Launch.docx', titleSize: 36, bar: 56, w: 0.8 });
const rule = k.line(X, 200, X + 1600, 200, thin);
const page = k.rect(240, 240, 860, 720, { w: 0.8 });
const L = 300;

// Two lines, each with a deletion then an insertion.
const LINES = [
  { y: 360, lead: 'The launch moves to ', gone: 'May ', added: 'June.', rest: '', who: 'ana' },
  { y: 450, lead: '', gone: 'Two ', added: 'Three', rest: ' hires start.', who: 'lee' },
];
const parts = LINES.map((l) => {
  const x0 = L + wide(l.lead);
  const x1 = x0 + wide(l.gone);
  return {
    ...l, x0, x1,
    leadS: l.lead ? say(l.lead, L, l.y) : [],
    goneS: say(l.gone, x0, l.y),
    addedS: say(l.added + l.rest, x1, l.y),
    strike: (o) => k.line(x0 - 4, l.y - 12, x0 + wide(l.gone.trim()) + 4, l.y - 12, { w: 1.2, ...o }),
    under: (o) => k.line(x1 - 2, l.y + 10, x1 + wide(l.added) + 2, l.y + 10, { w: 1.2, ...o }),
  };
});
const filler = [[560, 1020], [620, 960], [680, 840], [800, 1000], [860, 900]].map(([y, x1]) => k.line(L, y, x1, y, thin));

// The review panel: the switch, then Color by.
const P = { x: 1150, y: 250 };
const SW = { x: P.x, y: P.y };
const knob = (u) => k.circle(SW.x + 41 - 26 * u, SW.y + 13, 9, ui);
const switchBox = k.rect(SW.x, SW.y, 54, 26, { ...ui, r: 13 });
const inline = small('Show deletions in text', SW.x + 70, SW.y + 26);
const colourBy = small('Color by', P.x, P.y + 110);
const SEG = { x: P.x, y: P.y + 140, w: 540, h: 60 };
const segBox = k.rect(SEG.x, SEG.y, SEG.w, SEG.h, { ...ui, r: 10 });
const segLabels = [...small('Reviewer', SEG.x + 135, SEG.y + 43, { align: 'center' }), ...small('Change type', SEG.x + 405, SEG.y + 43, { align: 'center' })];
const picked = (u) => k.rect(SEG.x + 8 + 270 * u, SEG.y + 8, 254, SEG.h - 16, { w: 1.1, r: 8 });
const KIND_AT = [SEG.x + 405, SEG.y + 30];
const SW_AT = [SW.x + 27, SW.y + 13];

// Change cards keep both changes listed.
const CARDS = [{ y: 520, says: 'Deleted by Ana', word: 'May' }, { y: 690, says: 'Inserted by Lee', word: 'Three' }];
const cards = CARDS.flatMap((c) => [k.rect(P.x, c.y, 540, 130, { ...ui, r: 12 }), ...small(c.says, P.x + 24, c.y + 52), ...say(c.word, P.x + 24, c.y + 106)]);

// Reviewer colours, then change-type colours.
const REVIEWER = { ana: 'doc', lee: 'show' };
const byReviewer = parts.flatMap((p) => [p.strike({ app: REVIEWER[p.who] }), p.under({ app: REVIEWER[p.who] })]);
const byKind = parts.flatMap((p) => [p.strike({ app: 'pdf' }), p.under({ app: 'table' })]);

const doc = {
  t0: 6.75,
  t1: 7.5,
  strokes(t) {
    const u = k.ease.inOut(k.span(t, T.kind, T.kind + 0.25));
    const off = k.ease.inOut(k.span(t, T.hide, T.hide + 0.25));
    const out = k.ease.in(k.span(t, T.hide + 0.125, T.hide + 0.375));
    const close = settle(t - T.hide - 0.375, 16, 8);
    const text = parts.flatMap((p) => [...p.leadS, ...k.leave(p.goneS, out), ...shift(p.addedS, -wide(p.gone) * close, 0)]);
    // Kind marks: strikes go with their words, underlines move.
    const moved = parts.flatMap((p, i) => [byKind[2 * i], ...shift([byKind[2 * i + 1]], -wide(p.gone) * close, 0)]);
    const drawn = t >= T.kind ? reveal(moved, k.ease.out(k.span(t, T.kind + 0.0625, T.kind + 0.375))) : moved.map((s) => ({ ...s, show: [0, 0] }));
    const kind = drawn.map((s, i) => (i % 2 ? s : k.leave([s], out)[0]));
    return [
      ...frame, rule, page, ...filler, ...text,
      switchBox, knob(off), ...inline, ...colourBy, segBox, ...segLabels, picked(u), ...cards,
      ...ghost(byReviewer, k.span(t, T.kind, T.kind + 0.125)),
      ...kind,
    ];
  },
  // Change type, then the switch off.
  cursor(t, tip, to) {
    return k.keys(t, [
      [this.t1, tip], [T.kind, KIND_AT, 'out'], [8.5, KIND_AT], [T.hide, SW_AT, 'inOut'], [10.75, SW_AT], [11.75, to, 'inOut'],
    ]);
  },
  clicks: [[T.kind, ...KIND_AT], [T.hide, ...SW_AT]],
  cam: { x: 960, y: 540, w: 1760 },
};

export default chapter({ id: 'c02', start: 6, end: 12, app: 'doc', parts: [doc] });
