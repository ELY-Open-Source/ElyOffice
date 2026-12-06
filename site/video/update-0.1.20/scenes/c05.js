// ElyShow: a slide number in a chosen corner.
import { kit as k } from '../lib/kit/index.js';
import { chapter } from './chapter.js';
import { reveal } from './util.js';

const X = 160;
const Y = 80;
const T = { corner: 25.25, add: 26.0, thumbs: [26.5, 26.75, 27.0] };
const thin = { w: 0.45 };
const ui = { w: 0.75 };
const small = (s, x, y) => k.text(s, { x, y, size: 28, w: 0.7 });
const pop = (list, at, t) => (t >= at ? reveal(list, k.ease.out(k.span(t, at, at + 0.25))) : list.map((s) => ({ ...s, show: [0, 0] })));

const frame = k.window(X, Y, 1600, 920, { title: 'Pitch.pptx', titleSize: 28, bar: 56, w: 0.8 });
const THUMBS = [190, 340, 490].map((y) => ({ x: 200, y, w: 220, h: 124 }));
const thumbs = THUMBS.map((b) => k.rect(b.x, b.y, b.w, b.h, { ...ui, r: 4 }));
const thumbNums = THUMBS.map((b, i) => k.text(String(i + 1), { x: b.x + b.w - 14, y: b.y + b.h - 12, size: 28, align: 'right', w: 0.8 }));

const S = { x: 470, y: 190, w: 860, h: 484 };
const slide = k.rect(S.x, S.y, S.w, S.h, { w: 0.9 });
const heading = k.text('Why now', { x: S.x + 60, y: S.y + 110, size: 56, w: 1.2 });
const lines = [[230, 640], [300, 560]].map(([dy, x1]) => k.line(S.x + 60, S.y + dy, S.x + x1, S.y + dy, thin));
const slideNum = k.text('1', { x: S.x + S.w - 30, y: S.y + S.h - 26, size: 40, align: 'right', w: 1.0 });

// The master panel: four corners, then the button.
const PANEL = { x: 1370, y: 210 };
const position = small('Position', PANEL.x, PANEL.y + 30);
const box = { x: PANEL.x, y: PANEL.y + 60, w: 300, h: 170 };
const corners = [k.rect(box.x, box.y, box.w, box.h, { ...ui, r: 6 }),
  ...[[0, 0], [1, 0], [0, 1], [1, 1]].map(([u, v]) => k.rect(box.x + 14 + u * (box.w - 64), box.y + 14 + v * (box.h - 64), 36, 36, { ...ui, r: 4 }))];
const CORNER = [box.x + box.w - 32, box.y + box.h - 32];
const chosen = k.rect(CORNER[0] - 24, CORNER[1] - 24, 48, 48, { w: 1.4, r: 6 });
const ADD = { x: PANEL.x, y: box.y + box.h + 40, w: 300, h: 60 };
const addButton = [k.rect(ADD.x, ADD.y, ADD.w, ADD.h, { ...ui, r: 10 }), ...small('Add slide number', ADD.x + 26, ADD.y + 40)];
const ADD_AT = [ADD.x + 150, ADD.y + 30];

const show = {
  t0: 24.75,
  t1: 25.125,
  strokes(t) {
    return [
      ...frame, ...thumbs, slide, ...heading, ...lines, ...position, ...corners, ...addButton,
      ...pop([chosen], T.corner, t), ...pop(slideNum, T.add, t),
      ...thumbNums.flatMap((n, i) => pop(n, T.thumbs[i], t)),
    ];
  },
  // Bottom right, then Add slide number.
  cursor(t, tip, to) {
    return k.keys(t, [[this.t1, tip], [T.corner, CORNER, 'out'], [25.625, CORNER], [T.add, ADD_AT, 'inOut'], [28.75, ADD_AT], [29.75, to, 'inOut']]);
  },
  clicks: [[T.corner, ...CORNER], [T.add, ...ADD_AT]],
  cam: { x: 960, y: 540, w: 1820 },
};

export default chapter({ id: 'c05', start: 24, end: 30, app: 'show', parts: [show] });
