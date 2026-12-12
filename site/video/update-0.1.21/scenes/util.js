// Shared helpers: reveals, springs, moves, small glyphs.
import { kit as k } from '../lib/kit/index.js';

export const hide = (s) => ({ ...s, show: [0, 0] });

// Draws strokes on in order, u of their total length.
export function reveal(strokes, u) {
  const lens = strokes.map((s) => k.length(s));
  let left = k.clamp(u) * lens.reduce((a, b) => a + b, 0);
  return strokes.map((s, i) => {
    const take = Math.min(left, lens[i]);
    left -= take;
    return { ...s, show: take > 1e-3 ? [0, take / lens[i]] : [0, 0] };
  });
}

// Step response: 0 to 1, overshoots, settles.
export function settle(tau, freq = 22, damp = 9) {
  if (tau <= 0) return 0;
  return 1 - Math.exp(-damp * tau) * (Math.cos(freq * tau) + (damp / freq) * Math.sin(freq * tau));
}

// Restarts a closed loop at its vertex nearest p.
export function nearest(stroke, p) {
  const ring = stroke.pts.slice(0, -1);
  let best = 0;
  ring.forEach((q, i) => {
    if (Math.hypot(q[0] - p[0], q[1] - p[1]) < Math.hypot(ring[best][0] - p[0], ring[best][1] - p[1])) best = i;
  });
  return { ...stroke, pts: [...ring.slice(best), ...ring.slice(0, best), ring[best]] };
}

// Faint landing before a glyph keeps its inbound tail light.
export function pad(stroke, alpha) {
  const p = stroke.pts;
  const at = p.find((q) => Math.hypot(q[0] - p[0][0], q[1] - p[0][1]) >= 6) ?? p[p.length - 1];
  const d = Math.hypot(at[0] - p[0][0], at[1] - p[0][1]) || 1;
  const from = [p[0][0] - ((at[0] - p[0][0]) / d) * 4, p[0][1] - ((at[1] - p[0][1]) / d) * 4];
  const on = stroke.show[1] - stroke.show[0] > 1e-6;
  return { pts: [from, p[0]], w: 0.35, alpha, show: on ? [0, 1] : [0, 0], app: stroke.app, link: stroke.link };
}

export function shift(strokes, dx, dy) {
  return strokes.map((s) => ({ ...s, pts: s.pts.map(([x, y]) => [x + dx, y + dy]) }));
}

export function scale(strokes, s, ox, oy) {
  return strokes.map((st) => ({ ...st, pts: st.pts.map(([x, y]) => [ox + (x - ox) * s, oy + (y - oy) * s]) }));
}

export function page(x, y, o) {
  return k.poly([[x + 12, y], [x, y], [x, y + 26], [x + 20, y + 26], [x + 20, y + 8], [x + 12, y], [x + 12, y + 8], [x + 20, y + 8]], o);
}

// Old strokes draw back, new ones draw on at `at`.
export function swap(old, next, at, u0 = 0.0625, u1 = 0.1875) {
  return (t) => [k.leave(old, k.span(t, at - u0, at)), reveal(next, k.ease.out(k.span(t, at, at + u1)))];
}

// On the path but unseen, so later strokes draw wet.
export function ghost(strokes, u) {
  const a = 1 - k.clamp(u) * 0.998;
  const w = u >= 1 ? 0.02 : 1;
  return strokes.map((s) => ({ ...s, alpha: (s.alpha ?? 1) * a, w: (s.w ?? 1) * w, link: u > 0 ? 0 : s.link }));
}

// Text padded to a fixed stroke count, for changing strings.
export function fixed(str, o, count) {
  const list = k.text(str, o);
  if (list.length > count) throw new Error(`"${str}" needs ${list.length} strokes, has ${count}`);
  const blank = { ...k.line(o.x, o.y, o.x + 1, o.y), show: [0, 0], g: -1 };
  return [...list, ...Array.from({ length: count - list.length }, () => blank)];
}

// A dot that reads solid: a tight spiral.
export function dot(x, y, r, o = {}, turns = 7) {
  const pts = [];
  const n = 40 * turns;
  for (let i = 0; i <= n; i++) {
    const a = -Math.PI / 2 - (i / n) * 2 * turns * Math.PI;
    const d = r * (1 - (0.9 * i) / n);
    pts.push([x + d * Math.cos(a), y + d * Math.sin(a)]);
  }
  return k.stroke(pts, o);
}
