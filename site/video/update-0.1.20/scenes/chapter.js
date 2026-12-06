// A chapter: parts drawn in turn on one panel.
import { kit } from '../lib/kit/index.js';
import { FPS } from '../lib/time.js';
import { hide, nearest, pad } from './util.js';

const RIPPLE = 0.375;
const LINK = { into: 0.6, within: 0.18 };
const WHOLE = { x: 960, y: 540, w: 1920 };
const PUSH = 0.94;
const HOP = 0.12;

function piece(p, t) {
  const rings = p.clicks.map(([at, x, y]) => kit.ripple(x, y, (t - at) / RIPPLE, { r: 12, w: 0.7 }));
  const lead = p.lead ? [kit.stroke(p.lead, { w: 0.45 })] : [];
  const list = [...lead, ...p.strokes(t), ...rings].map((s, i) => ({
    ...s, app: s.app ?? p.app ?? null, link: i ? Math.min(s.link ?? 1, LINK.within) : LINK.into,
  }));
  if (p.lead) list[1] = nearest(list[1], p.lead[p.lead.length - 1]);
  return list.flatMap((s) => (s.g === undefined ? [s] : [pad(s, 0.45 * LINK.within), s]));
}

// The drawn end of the last visible stroke.
function tipOf(list) {
  const on = list.filter((s) => s.show[1] - s.show[0] > 1e-6 && kit.length(s) * (s.show[1] - s.show[0]) > 0.5);
  const s = on[on.length - 1];
  const target = kit.length(s) * s.show[1];
  let run = 0;
  for (let i = 1; i < s.pts.length; i++) {
    const d = Math.hypot(s.pts[i][0] - s.pts[i - 1][0], s.pts[i][1] - s.pts[i - 1][1]);
    if (run + d >= target) {
      const u = d > 0 ? (target - run) / d : 0;
      return [s.pts[i - 1][0] + (s.pts[i][0] - s.pts[i - 1][0]) * u, s.pts[i - 1][1] + (s.pts[i][1] - s.pts[i - 1][1]) * u];
    }
    run += d;
  }
  return s.pts[s.pts.length - 1];
}

function exit(next) {
  const [dx, dy] = next ? [next[0] - 960, next[1] - 540] : [-1, 0];
  const u = Math.min(1040 / Math.abs(dx || 1e-9), 600 / Math.abs(dy || 1e-9));
  return [960 + dx * u, 540 + dy * u];
}

export function chapter({ id, start, end, app = 'suite', parts, whole = true }) {
  const blank = parts.map((p) => piece(p, p.t1).map(hide));
  const first = blank.map((_, i) => blank.slice(0, i).reduce((n, b) => n + b.length, 0));

  // Geometry steps on even frames, where the gate measures it.
  const strokes = (time) => {
    const t = Math.floor(time * (FPS / 2) + 1e-6) / (FPS / 2);
    return parts.flatMap((p, i) => (i === 0 || t >= p.t0 ? piece(p, t) : blank[i]));
  };

  const goal = (t) => {
    if (t < parts[0].t0) return 0;
    const m = kit.marks(strokes(t));
    const i = parts.findIndex((p) => t >= p.t0 && t < p.t1);
    if (i < 0) return m.total;
    const base = first[i] ? m.list[first[i] - 1].end : 0;
    return base + kit.ease.inOut(kit.span(t, parts[i].t0, parts[i].t1)) * (m.total - base);
  };

  let pens = null;
  const penAt = (t) => {
    if (!pens) {
      pens = new Float64Array(Math.round((end - start) * FPS) + 1);
      let top = 0;
      for (let f = 0; f < pens.length; f++) pens[f] = top = Math.max(top, goal(start + f / FPS));
    }
    return pens[Math.min(pens.length - 1, Math.max(0, Math.round((t - start) * FPS)))];
  };

  let tips = null;
  const tipsFor = () => {
    tips ??= parts.map((p, i) => [tipOf(strokes(p.t1)), i + 1 < parts.length ? tipOf(strokes(parts[i + 1].t0 - 1 / FPS)) : null]);
    return tips;
  };

  // Camera: slow push-in on each part, a small hop between.
  const stops = parts.flatMap((p, i) => {
    const arrive = i ? p.t0 + 0.5 : start + 0.75;
    const leave = i + 1 < parts.length ? parts[i + 1].t0 : end - (whole ? 1.25 : 0);
    return [[arrive, [p.cam.x, p.cam.y, p.cam.w], 'inOut'], [leave, [p.cam.x, p.cam.y, p.cam.w * PUSH], 'sine']];
  }).concat(whole ? [[end - 0.75, [WHOLE.x, WHOLE.y, WHOLE.w], 'inOut']] : []);

  const camera = (t) => {
    const [x, y, w] = kit.keys(t, stops);
    const j = stops.findIndex(([at]) => at > t);
    const travel = j > 0 && j % 2 === 0 && j < stops.length - 1;
    const hop = travel ? HOP * Math.sin(Math.PI * kit.span(t, stops[j - 1][0], stops[j][0])) : 0;
    return { x, y, w: w * (1 + hop) };
  };

  return {
    id, start, end, app,
    strokes: (t) => strokes(t),
    pen: (t) => penAt(t),
    cursor(t, k) {
      const i = parts.findLastIndex((p) => t >= p.t1);
      if (i < 0) return null;
      const all = tipsFor();
      // While the next part draws, wait where it ends.
      if (i + 1 < parts.length && t >= parts[i + 1].t0) return { x: all[i + 1][0][0], y: all[i + 1][0][1] };
      const [tip, to] = all[i];
      const at = parts[i].cursor(t, tip, to ?? exit(k.next));
      return at ? { x: at[0], y: at[1] } : null;
    },
    camera,
  };
}
