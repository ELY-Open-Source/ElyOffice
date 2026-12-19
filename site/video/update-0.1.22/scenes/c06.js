// ElyTree diff: double-click takes a word, triple-click the line.
import { kit as k } from '../lib/kit/index.js';
import { chapter } from './chapter.js';
import { ghost, reveal } from './util.js';

const X = 160;
const Y = 80;
const T = { word: 32.0, line: 34.0 };
const thin = { w: 0.42 };
const ui = { w: 0.75 };
const small = (s, x, y, o = {}) => k.text(s, { x, y, size: 38, w: 0.7, ...o });
const CODE = { size: 36, font: 'mono' };
const code = (s, x, y, o = {}) => k.text(s, { x, y, ...CODE, w: 0.75, ...o });
const at = (list, on) => list.map((s) => ({ ...s, show: on ? [0, 1] : [0, 0] }));
const pop = (list, a, t, d = 0.125) => (t >= a ? reveal(list, k.ease.out(k.span(t, a, a + d))) : at(list, false));

const frame = k.window(X, Y, 1600, 920, { title: 'ElyTree', titleSize: 36, bar: 56, w: 0.8 });

// The diff header: path, counts, layout.
const HEAD = 196;
const header = [
  ...small('README.md', 210, HEAD), ...small('+1', 450, HEAD), ...small('−1', 520, HEAD),
  k.rect(1190, HEAD - 42, 520, 58, { ...ui, r: 10 }), ...small('Unified', 1290, HEAD, { align: 'center' }),
  ...small('Side by Side', 1550, HEAD, { align: 'center' }), k.rect(1196, HEAD - 37, 188, 48, { w: 1.1, r: 8 }),
  k.line(X, 232, X + 1600, 232, thin),
];

// One hunk: numbers, sign, code.
const CX = 400;
const LINES = [
  ['3', '3', ' ', 'Ely Office keeps your files in your folder.'],
  ['4', '', '−', 'Eight apps share one engine.'],
  ['', '4', '+', 'Eight apps share one engine and one look.'],
  ['5', '5', ' ', 'Every app works offline.'],
  ['6', '6', ' ', 'Updates never install on their own.'],
];
const rowY = (i) => 380 + i * 82;
const hunk = code('@@ -3,4 +3,4 @@', 210, 300, { alpha: 0.6 });
const body = LINES.flatMap(([a, b, sign, text], i) => [
  ...code(a, 250, rowY(i), { align: 'right', alpha: 0.6 }), ...code(b, 320, rowY(i), { align: 'right', alpha: 0.6 }),
  ...code(sign, 352, rowY(i)), ...code(text, CX, rowY(i)),
  ...(sign === ' ' ? [] : [k.rect(X + 30, rowY(i) - 52, 1540, 72, { w: 0.4, alpha: 0.55, r: 4 })]),
]);

// Selection behind the characters only.
const cw = k.measure('m', CODE).w;
const span = (row, from, to) => k.rect(CX + from * cw - 4, rowY(row) - 40, (to - from) * cw + 8, 54, { w: 1.3, r: 5 });
const find = (row, word) => LINES[row][3].indexOf(word);
const WORD = { row: 3, word: 'offline' };
const LINE = { row: 0, word: 'files' };
const word = span(WORD.row, find(WORD.row, WORD.word), find(WORD.row, WORD.word) + WORD.word.length);
const second = span(LINE.row, find(LINE.row, LINE.word), find(LINE.row, LINE.word) + LINE.word.length);
const whole = span(LINE.row, 0, LINES[LINE.row][3].length);
const WORD_AT = [CX + (find(WORD.row, WORD.word) + 3) * cw, rowY(WORD.row) - 12];
const LINE_AT = [CX + (find(LINE.row, LINE.word) + 2) * cw, rowY(LINE.row) - 12];

const tree = {
  t0: 30.75,
  t1: 31.375,
  strokes(t) {
    // Each selection stays on the path unseen once replaced.
    return [
      ...frame, ...header, ...hunk, ...body,
      ...ghost(pop([word], T.word + 0.125, t), k.span(t, T.line, T.line + 0.0625)),
      ...ghost(pop([second], T.line + 0.125, t), k.span(t, T.line + 0.25, T.line + 0.3125)),
      ...pop([whole], T.line + 0.25, t, 0.25),
    ];
  },
  // Double-click a word, then triple-click a line.
  cursor(t, tip, to) {
    return k.keys(t, [
      [this.t1, tip], [T.word, WORD_AT, 'out'], [32.75, WORD_AT], [T.line, LINE_AT, 'inOut'], [34.75, LINE_AT], [35.75, to, 'inOut'],
    ]);
  },
  clicks: [[T.word, ...WORD_AT], [T.word + 0.125, ...WORD_AT], [T.line, ...LINE_AT], [T.line + 0.125, ...LINE_AT], [T.line + 0.25, ...LINE_AT]],
  cam: { x: 960, y: 540, w: 1760 },
};

export default chapter({ id: 'c06', start: 30, end: 36, app: 'tree', parts: [tree] });
