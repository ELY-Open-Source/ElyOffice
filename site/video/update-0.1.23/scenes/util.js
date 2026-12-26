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

// The part of segment p-q inside a box.
function inside(p, q, b) {
  let u0 = 0;
  let u1 = 1;
  const d = [q[0] - p[0], q[1] - p[1]];
  const sides = [[-d[0], p[0] - b.x0], [d[0], b.x1 - p[0]], [-d[1], p[1] - b.y0], [d[1], b.y1 - p[1]]];
  for (const [a, c] of sides) {
    if (Math.abs(a) < 1e-12) {
      if (c < 0) return null;
    } else if (a < 0) u0 = Math.max(u0, c / a);
    else u1 = Math.min(u1, c / a);
  }
  return u1 - u0 > 1e-9 ? [u0, u1] : null;
}

// Keeps each stroke's longest run inside the box.
export function clip(strokes, b) {
  return strokes.map((s) => {
    const runs = [];
    let at = 0;
    for (let i = 1; i < s.pts.length; i++) {
      const p = s.pts[i - 1];
      const q = s.pts[i];
      const d = Math.hypot(q[0] - p[0], q[1] - p[1]);
      const u = inside(p, q, b);
      if (u) {
        const [a, c] = [at + u[0] * d, at + u[1] * d];
        const last = runs[runs.length - 1];
        if (last && a - last[1] < 1e-6) last[1] = c;
        else runs.push([a, c]);
      }
      at += d;
    }
    const best = runs.reduce((m, r) => (r[1] - r[0] > m[1] - m[0] ? r : m), [0, 0]);
    const lo = Math.max(s.show[0], at > 0 ? best[0] / at : 0);
    const hi = Math.min(s.show[1], at > 0 ? best[1] / at : 0);
    return { ...s, show: hi - lo > 1e-6 ? [lo, hi] : [0, 0] };
  });
}

// Leans glyphs right about the baseline, like math italic.
export function lean(strokes, y, k = 0.2) {
  return strokes.map((s) => ({ ...s, pts: s.pts.map(([x, py]) => [x + (y - py) * k, py]) }));
}
