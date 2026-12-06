// ElyMark: math blocks and inline math render as formulas.
import { kit as k } from '../lib/kit/index.js';
import { chapter } from './chapter.js';
import { swap, typed } from './util.js';

const RATE = 0.03125;
const T = { block: 37.25, render: 38.5, inline: 39.0, inlineRender: 40.25 };
const thin = { w: 0.45 };
const mono = { size: 34, font: 'mono', w: 0.8 };

const frame = k.window(160, 80, 1600, 920, { title: 'Notes.md', titleSize: 28, bar: 56, w: 0.8 });
const L = 300;
const heading = k.text('Euler', { x: L, y: 250, size: 64, w: 1.3 });
const filler = [[860, 1400], [920, 1200]].map(([y, x1]) => k.line(L, y, x1, y, thin));

// Pieces left to right; raised ones smaller and higher.
function formula(parts, x, y, size) {
  let cx = x;
  return parts.flatMap(([s, up]) => {
    const o = { x: cx, y: up ? y - size * 0.42 : y, size: up ? size * 0.62 : size, w: up ? 0.9 : 1.1 };
    cx += k.measure(s, o).w + (up ? size * 0.08 : 0);
    return k.text(s, o);
  });
}

const BLOCK = 'e^{i\\pi} + 1 = 0';
const fence = ['$$', BLOCK, '$$'].map((s, i) => k.text(s, { ...mono, x: L, y: 380 + i * 60 }));
const euler = formula([['e', false], ['iπ', true], [' + 1 = 0', false]], 760, 470, 96);
const INLINE = 'and $a^2 + b^2 = c^2$ too';
const source = k.text(INLINE, { ...mono, x: L, y: 700 });
const sides = formula([['and a', false], ['2', true], [' + b', false], ['2', true], [' = c', false], ['2', true], [' too', false]], L, 700, 40);

const renderBlock = swap(fence.flat(), euler, T.render, 0.125, 0.375);
const renderInline = swap(source, sides, T.inlineRender, 0.125, 0.25);
const typedFence = (t) => fence.flatMap((line, i) => typed(line, t, T.block + i * 0.375, RATE));

const mark = {
  t0: 36.75,
  t1: 37.125,
  strokes(t) {
    const [oldBlock, newBlock] = renderBlock(t);
    const [oldInline, newInline] = renderInline(t);
    const block = t < T.render ? typedFence(t) : oldBlock;
    const line = t < T.inlineRender ? typed(source, t, T.inline, RATE) : oldInline;
    return [...frame, ...heading, ...block, ...newBlock, ...line, ...newInline, ...filler];
  },
  cursor(t, tip, to) {
    if (t < 41.0) return null;
    return k.keys(t, [[41.0, tip], [41.75, to, 'inOut']]);
  },
  clicks: [],
  cam: { x: 960, y: 540, w: 1820 },
};

export default chapter({ id: 'c07', start: 36, end: 42, app: 'mark', parts: [mark] });
