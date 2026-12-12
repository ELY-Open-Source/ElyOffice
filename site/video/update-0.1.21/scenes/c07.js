// ElyMail on Windows: a clicked link opens the browser.
import { kit as k } from '../lib/kit/index.js';
import { chapter } from './chapter.js';
import { reveal } from './util.js';

const X = 160;
const Y = 80;
const T = { click: 38.0, open: 38.25, page: 40.25 };
const URL = 'office.elygpui.com/changelog';
const thin = { w: 0.45 };
const ui = { w: 0.75 };
const small = (s, x, y, o = {}) => k.text(s, { x, y, size: 38, w: 0.7, ...o });
const at = (list, on) => list.map((s) => ({ ...s, show: on ? [0, 1] : [0, 0] }));
const pop = (list, a, t, d = 0.375) => (t >= a ? reveal(list, k.ease.out(k.span(t, a, a + d))) : at(list, false));

const frame = k.window(X, Y, 1600, 920, { title: 'ElyMail', titleSize: 36, bar: 56, w: 0.8 });

// Folders, the list, the reader.
const folders = [['Inbox', 210], ['Drafts', 280], ['Archive', 350]].flatMap(([s, y]) => small(s, X + 40, y));
const current = k.rect(X + 20, 172, 230, 56, { w: 1.1, r: 8 });
const split = [k.line(X + 280, Y + 56, X + 280, Y + 920, thin), k.line(X + 760, Y + 56, X + 760, Y + 920, thin)];
const MAILS = [['Lee', 'Release notes'], ['Ana', 'Q4 Plan'], ['Mia', 'Friday']];
const list = MAILS.flatMap(([who, what], i) => [...small(who, X + 310, 212 + i * 130), ...small(what, X + 310, 256 + i * 130)]);
const picked = k.rect(X + 290, 168, 460, 110, { w: 1.1, r: 8 });

const R = { x: X + 800 };
const subject = k.text('Release notes', { x: R.x, y: 230, size: 44, w: 1.0 });
const from = small('Lee', R.x, 290);
const body = small('The new notes are up:', R.x, 400);
const link = small(URL, R.x, 460);
const underline = k.line(R.x, 472, R.x + k.measure(URL, { size: 38 }).w, 472, { w: 1.0 });
const filler = [[560, 1580], [620, 1500], [680, 1360]].map(([y, x1]) => k.line(R.x, y, X + x1 - 160, y, thin));
const LINK_AT = [R.x + 180, 452];

// The browser, in front, with the address.
const B = { x: 420, y: 200, w: 1180, h: 760 };
const browser = [k.rect(B.x, B.y, B.w, B.h, { w: 1.0, r: 10 }), k.line(B.x, B.y + 110, B.x + B.w, B.y + 110, ui),
  k.rect(B.x + 40, B.y + 30, B.w - 80, 54, { ...ui, r: 27 }), ...small(URL, B.x + 76, B.y + 67)];
const page = [k.line(B.x + 80, B.y + 220, B.x + 520, B.y + 220, { w: 2.2 }),
  ...[[300, 1000], [360, 900], [420, 960], [520, 820], [580, 940]].map(([dy, x1]) => k.line(B.x + 80, B.y + dy, B.x + x1, B.y + dy, thin))];

const mail = {
  t0: 36.75,
  t1: 37.25,
  strokes(t) {
    // The browser in front dims the mail under it.
    const dim = 1 - 0.92 * k.span(t, T.open, T.open + 0.25);
    const under = (l) => l.map((s) => ({ ...s, alpha: dim }));
    return [
      ...under([...frame, ...folders, current, ...split, ...list, picked, ...subject, ...from, ...body, ...link, underline, ...filler]),
      ...pop(browser, T.open, t, 0.5), ...pop(page, T.page, t, 0.5),
    ];
  },
  // Click the link; the browser opens over the mail.
  cursor(t, tip, to) {
    return k.keys(t, [[this.t1, tip], [T.click, LINK_AT, 'out'], [38.5, LINK_AT], [39.5, [B.x + 600, B.y + 500], 'inOut'], [40.75, [B.x + 600, B.y + 500]], [41.75, to, 'inOut']]);
  },
  clicks: [[T.click, ...LINK_AT]],
  cam: { x: 960, y: 540, w: 1760 },
};

export default chapter({ id: 'c07', start: 36, end: 42, app: 'mail', parts: [mail] });
