// ElyDoc comments: right-click Resolve, then Delete All Comments.
import { kit as k } from '../lib/kit/index.js';
import { chapter } from './chapter.js';
import { reveal } from './util.js';

const X = 160;
const Y = 80;
const T = { menu: 7.75, resolve: 8.5, all: 9.375, dialog: 9.625, confirm: 10.5 };
const thin = { w: 0.45 };
const ui = { w: 0.75 };
const say = (s, x, y, o = {}) => k.text(s, { x, y, size: 28, w: 0.7, ...o });
const at = (list, on) => list.map((s) => ({ ...s, show: on ? s.show ?? [0, 1] : [0, 0] }));

const frame = k.window(X, Y, 1600, 920, { title: 'Proposal.docx', titleSize: 28, bar: 56, w: 0.8 });
const rule = k.line(X, 200, X + 1600, 200, thin);
const ALL = { x: 220, y: 172 };
const allButton = say('Delete All Comments…', ALL.x, ALL.y);
const ALL_AT = [ALL.x + 140, 162];

const page = k.rect(260, 240, 840, 720, { w: 0.8 });
const L = 320;
const line1 = k.text('The budget closes in May.', { x: L, y: 360, size: 36, w: 0.8 });
const line2 = k.text('Two hires start in June.', { x: L, y: 440, size: 36, w: 0.8 });
const filler = [[540, 1040], [600, 980], [660, 860], [780, 1020], [840, 920]].map(([y, x1]) => k.line(L, y, x1, y, thin));
const big = (str) => k.measure(str, { size: 36 }).w;
const washes = [k.rect(L + big('The ') - 8, 322, big('budget') + 16, 50, { w: 0.6, r: 8 }), k.rect(L - 8, 402, big('Two hires') + 16, 50, { w: 0.6, r: 8 })];

// Two comment cards in the sidebar.
const CARDS = [{ y: 300, says: 'Check the numbers', who: 'Lee' }, { y: 660, says: 'Which team?', who: 'Ana' }];
const card = (c) => [k.rect(1160, c.y, 520, 150, { ...ui, r: 12 }), ...say(c.says, 1186, c.y + 58), ...say(c.who, 1186, c.y + 112)];
const cards = CARDS.map(card);
const tick = k.stroke([[1622, CARDS[0].y + 50], [1636, CARDS[0].y + 66], [1662, CARDS[0].y + 34]], { w: 1.3 });

// The card's context menu.
const MENU = { x: 1320, y: 370, w: 230, row: 56 };
const ITEMS = ['Reply', 'Resolve', 'Edit', 'Delete'];
const menu = [k.rect(MENU.x, MENU.y, MENU.w, MENU.row * ITEMS.length + 16, { ...ui, r: 10 }),
  ...ITEMS.flatMap((s, i) => say(s, MENU.x + 24, MENU.y + 46 + i * MENU.row))];
const RESOLVE = [MENU.x + 90, MENU.y + 36 + MENU.row];

// The confirmation.
const D = { x: 560, y: 360, w: 800, h: 300 };
const dialog = [k.rect(D.x, D.y, D.w, D.h, { w: 0.9, r: 14 }), ...say('Delete all comments?', D.x + 40, D.y + 80, { size: 36, w: 0.9 }),
  k.rect(D.x + D.w - 250, D.y + D.h - 96, 210, 60, { ...ui, r: 10 }), ...say('Delete All', D.x + D.w - 226, D.y + D.h - 56)];
const CONFIRM = [D.x + D.w - 145, D.y + D.h - 66];

const doc = {
  t0: 6.75,
  t1: 7.5,
  strokes(t) {
    const menuOn = t >= T.menu && t < T.resolve + 0.125;
    const resolved = k.ease.out(k.span(t, T.resolve, T.resolve + 0.25));
    const first = cards[0].map((s) => ({ ...s, alpha: 1 - 0.55 * resolved }));
    const dialogU = k.ease.out(k.span(t, T.dialog, T.dialog + 0.375));
    const dialogOff = k.span(t, T.confirm, T.confirm + 0.125);
    const gone = k.ease.in(k.span(t, T.confirm + 0.125, T.confirm + 0.5));
    // A modal dims what lies under it.
    const dim = 1 - 0.8 * Math.min(k.span(t, T.dialog, T.dialog + 0.25), 1 - k.span(t, T.confirm, T.confirm + 0.25));
    const under = (list) => list.map((s) => ({ ...s, alpha: (s.alpha ?? 1) * dim }));
    return [
      ...under([...frame, rule, ...allButton, page, ...line1, ...line2, ...filler]),
      ...under(k.leave(washes, gone)), ...under(k.leave(first, gone)), ...under(k.leave(cards[1], gone)),
      under(k.leave([{ ...tick, show: t >= T.resolve ? [0, 1] : [0, 0] }], gone))[0],
      ...at(menu, menuOn),
      ...k.leave(t >= T.dialog ? reveal(dialog, dialogU) : at(dialog, false), dialogOff),
    ];
  },
  // Right-click Lee's card, Resolve, Delete All Comments, confirm.
  cursor(t, tip, to) {
    const near = [MENU.x - 10, MENU.y - 14];
    return k.keys(t, [
      [this.t1, tip], [T.menu, near, 'out'], [8.0, near], [T.resolve, RESOLVE], [9.0, RESOLVE], [T.all, ALL_AT],
      [9.875, ALL_AT], [T.confirm, CONFIRM, 'inOut'], [11.0, CONFIRM], [11.75, to, 'inOut'],
    ]);
  },
  clicks: [[T.menu, MENU.x - 10, MENU.y - 14], [T.resolve, ...RESOLVE], [T.all, ...ALL_AT], [T.confirm, ...CONFIRM]],
  cam: { x: 960, y: 540, w: 1820 },
};

export default chapter({ id: 'c02', start: 6, end: 12, app: 'doc', parts: [doc] });
