import assert from "node:assert/strict";
import { mkdtemp, readFile, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
import { curve, generate, observe, renderChart, validateHistory } from "../../scripts/update-star-history.mjs";

const sample = {
  repository: "ELY-Open-Source/ElyOffice",
  reconstructedThrough: "2026-11-30",
  points: [
    ["2026-10-19", 10],
    ["2026-11-01", 400],
    ["2026-11-30", 1800],
  ],
};

test("observe replaces same day and appends later days", () => {
  const replaced = observe(sample, "2026-11-30", 1795);
  assert.equal(replaced.points.length, 3);
  assert.deepEqual(replaced.points.at(-1), ["2026-11-30", 1795]);

  const appended = observe(replaced, "2026-12-02", 1843);
  assert.equal(appended.points.length, 4);
  assert.deepEqual(appended.points.at(-1), ["2026-12-02", 1843]);
});

test("validateHistory rejects unsorted dates and bad counts", () => {
  assert.throws(() => observe(sample, "2026-11-29", 1800), /predates/);
  assert.throws(() => validateHistory({ ...sample, points: [["2026-11-30", -1]] }), /Invalid/);
  assert.throws(() => validateHistory({ ...sample, repository: "other/repo" }), /Invalid/);
});

test("curve stays monotone through flat and declining segments", () => {
  const d = curve([
    [0, 100],
    [10, 50],
    [20, 50],
    [30, 80],
  ]);
  assert.match(d, /^M0,100 C/);
  // Flat segment control points stay on y=50.
  assert.match(d, /C13\.33,50 16\.67,50 20,50/);
});

test("generate writes history and four theme/viewport SVGs", async () => {
  const dir = await mkdtemp(join(tmpdir(), "ely-stars-"));
  try {
    const files = await generate(sample, dir);
    assert.deepEqual(Object.keys(files).sort(), [
      "history.json",
      "stars-dark-mobile.svg",
      "stars-dark.svg",
      "stars-light-mobile.svg",
      "stars-light.svg",
    ]);
    const svg = await readFile(join(dir, "stars-dark.svg"), "utf8");
    assert.match(svg, /Ely Office · 1,800 GitHub stars/);
    assert.match(renderChart(sample, { dark: false, mobile: true }), /width="360"/);
  } finally {
    await rm(dir, { recursive: true, force: true });
  }
});
