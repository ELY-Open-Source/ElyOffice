// ElyMark preview: task boxes tick in place; Source shows [x].
import { kit as k } from '../lib/kit/index.js';
import { chapter } from './chapter.js';
import { ghost, reveal, swap } from './util.js';

const X = 160;
const Y = 80;
const T = { one: 7.75, two: 8.75, source: 10.5 };
const thin = { w: 0.45 };
const ui = { w: 0.75 };
const SIZE = 40;
const say = (s, x, y, o = {}) => k.text(s, { x, y, size: SIZE, w: 0.8, ...o });
const code = (s, x, y, o = {}) => k.text(s, { x, y, size: 38, w: 0.8, font: 'mono', ...o });
const at = (list, on) => list.map((s) => ({ ...s, show: on ? [0, 1] : [0, 0] }));
const pop = (list, a, t, d = 0.25) => (t >= a ? reveal(list, k.ease.out(k.span(t, a, a + d))) : at(list, false));

const frame = k.window(X, Y, 1600, 920, { title: 'Plan.md', titleSize: 36, bar: 56, w: 0.8 });
const bar = k.line(X, 920, X + 1600, 920, thin);

// The status bar's mode switch: Editing, Source, Preview.
const SEG = { x: 1150, y: 934, w: 570, h: 54 };
const MODES = ['Editing', 'Source', 'Preview'];
const segBox = k.rect(SEG.x, SEG.y, SEG.w, SEG.h, { ...ui, r: 10 });
const segLabels = MODES.flatMap((m, i) => k.text(m, { x: SEG.x + 95 + 190 * i, y: SEG.y + 40, size: 36, w: 0.7, align: 'center' }));
const picked = (u) => k.rect(SEG.x + 6 + 190 * (2 - u), SEG.y + 5, 178, SEG.h - 10, { w: 1.1, r: 8 });
const SOURCE_AT = [SEG.x + 285, SEG.y + 27];

// The page in preview: a heading, a line, three tasks.
const L = 300;
const ROWS = [440, 530, 620];
const TASKS = ['Write the notes', 'Record the film', 'Send the link'];
const BOX = 40;
const boxAt = (i) => [L, ROWS[i] - 33];
const heading = k.text('Launch', { x: L, y: 250, size: 60, w: 1.0 });
const intro = say('Three things before Friday:', L, 340);
const boxes = ROWS.map((_, i) => k.check(...boxAt(i), BOX, false, ui)[0]);
const items = TASKS.map((s, i) => say(s, L + 70, ROWS[i]));
const filler = [[720, 1240], [780, 1120]].map(([y, x1]) => k.line(L, y, x1, y, thin));
const AIM = ROWS.map((_, i) => [boxAt(i)[0] + BOX / 2, boxAt(i)[1] + BOX / 2]);

// The same file as source text.
const MARK = ['x', 'x', ' '];
const source = [
  ...code('# Launch', L, 250), ...code('Three things before Friday:', L, 340),
  ...TASKS.flatMap((s, i) => code(`- [ ] ${s}`, L, ROWS[i])),
];
const XS = MARK.flatMap((m, i) => (m === 'x' ? code('x', L + k.measure('- [', { size: 38, font: 'mono' }).w, ROWS[i], { w: 1.1 }) : []));

// Ticked boxes redrawn in the accent ink.
const ticked = (i, t, a) => pop(k.check(...boxAt(i), BOX, true, { w: 1.1 }), a, t);
const grey = (list, t, a) => list.map((s) => ({ ...s, alpha: 1 - 0.55 * k.span(t, a, a + 0.25) }));

const preview = (t) => [
  ...heading, ...intro,
  ...ghost([boxes[0]], k.span(t, T.one, T.one + 0.125)), ...grey(items[0], t, T.one + 0.125),
  ...ghost([boxes[1]], k.span(t, T.two, T.two + 0.125)), ...grey(items[1], t, T.two + 0.125),
  boxes[2], ...items[2],
];
// The preview stays on the path unseen; x's draw wet.
const flip = (t) => [ghost(preview(t), k.span(t, T.source, T.source + 0.125)), swap([], source, T.source + 0.125, 0.125, 0.375)(t)[1]];

const mark = {
  t0: 6.75,
  t1: 7.375,
  strokes(t) {
    const [old, next] = flip(t);
    const out = k.ease.in(k.span(t, T.source, T.source + 0.125));
    const ticks = [...ticked(0, t, T.one), ...ticked(1, t, T.two)];
    return [
      ...frame, bar, segBox, ...segLabels, picked(k.ease.inOut(k.span(t, T.source, T.source + 0.25))), ...filler,
      ...old, ...next, ...ghost(ticks, out), ...pop(XS, T.source + 0.5, t, 0.25),
    ];
  },
  // Tick two boxes, then look at the source.
  cursor(t, tip, to) {
    return k.keys(t, [
      [this.t1, tip], [T.one, AIM[0], 'out'], [8.25, AIM[0]], [T.two, AIM[1], 'inOut'], [9.5, AIM[1]], [T.source, SOURCE_AT, 'inOut'],
      [10.875, SOURCE_AT], [11.75, to, 'inOut'],
    ]);
  },
  clicks: [[T.one, ...AIM[0]], [T.two, ...AIM[1]], [T.source, ...SOURCE_AT]],
  cam: { x: 960, y: 540, w: 1760 },
};

export default chapter({ id: 'c02', start: 6, end: 12, app: 'mark', parts: [mark] });
