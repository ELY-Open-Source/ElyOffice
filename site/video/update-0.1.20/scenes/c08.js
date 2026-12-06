// Windows installer: its text follows the system language.
import { kit as k } from '../lib/kit/index.js';
import { chapter } from './chapter.js';
import { reveal } from './util.js';

const ui = { w: 0.75 };
const AT = [43.0, 44.75, 46.5, 48.25];
const LANGS = [
  { chip: 'ENG', says: 'New apps each go in their own folder inside this one;\ninstalled apps update where they are.' },
  { chip: '中', says: '新装的应用各放在此文件夹下自己的子文件夹里；\n已装的应用在原处升级。' },
  { chip: 'DEU', says: 'Neue Apps kommen jeweils in einen eigenen Unterordner;\ninstallierte Apps werden an ihrem Ort aktualisiert.' },
  { chip: 'JPN', says: '新しいアプリはこのフォルダー内のそれぞれのサブフォルダーに入り、\nインストール済みのアプリはその場で更新されます。' },
];

const W = { x: 260, y: 160, w: 1400, h: 640 };
const win = k.window(W.x, W.y, W.w, W.h, { title: 'Ely Office', titleSize: 28, bar: 56, w: 0.8 });
const folder = [k.rect(W.x + 60, W.y + 420, W.w - 360, 64, { ...ui, r: 8 }), ...k.text('C:\\Program Files\\Ely Office', { x: W.x + 84, y: W.y + 462, size: 30, w: 0.75 })];
const browse = k.rect(W.x + W.w - 270, W.y + 420, 210, 64, { ...ui, r: 8 });
const says = LANGS.map((l) => k.text(l.says, { x: W.x + 60, y: W.y + 180, size: 34, w: 0.8 }));

// The taskbar and its language chip.
const taskbar = k.line(60, 960, 1860, 960, { w: 0.5 });
const CHIP = { x: 1620, y: 980 };
const chips = LANGS.map((l) => k.text(l.chip, { x: CHIP.x + 60, y: CHIP.y + 42, size: 34, align: 'center', w: 0.9 }));
const chipBox = k.rect(CHIP.x, CHIP.y, 120, 60, { ...ui, r: 8 });

// Item i shows from its switch until the next.
function step(lists, t, starts) {
  const at = [...starts, Infinity];
  return lists.flatMap((list, i) => {
    const inU = k.ease.out(k.span(t, at[i], at[i] + 0.375));
    const outU = k.span(t, at[i + 1] - 0.125, at[i + 1]);
    return t < at[i] ? list.map((s) => ({ ...s, show: [0, 0] })) : k.leave(reveal(list, inU), outU);
  });
}

const setup = {
  t0: 42.75,
  t1: 43.0,
  strokes: (t) => [...win, ...folder, browse, ...step(says, t, AT), taskbar, chipBox, ...step(chips, t, [AT[0], ...AT.slice(1).map((a) => a - 0.25)])],
  // Click the language chip before each switch.
  cursor(t, tip, to) {
    const chip = [CHIP.x + 60, CHIP.y + 30];
    return k.keys(t, [[this.t1, tip], [44.5, chip, 'inOut'], [48.75, chip], [49.75, to, 'inOut']]);
  },
  clicks: AT.slice(1).map((a) => [a - 0.25, CHIP.x + 60, CHIP.y + 30]),
  cam: { x: 960, y: 560, w: 1860 },
};

export default chapter({ id: 'c08', start: 42, end: 50, app: 'suite', parts: [setup] });
