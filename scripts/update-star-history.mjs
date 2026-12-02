#!/usr/bin/env node
// Public aggregate star counts only; daily observations preserve decreases.
import { execFileSync } from "node:child_process";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";

const REPO = "ELY-Open-Source/ElyOffice";
const BRANCH = "readme-star-history";
const SEED = new URL("../.github/assets/star-history/history.json", import.meta.url);

function api(path, body) {
  const args = ["api", `repos/${REPO}${path ? `/${path}` : ""}`];
  if (body) args.push("--method", "POST", "--input", "-");
  return JSON.parse(
    execFileSync("gh", args, {
      input: body ? JSON.stringify(body) : undefined,
      encoding: "utf8",
      stdio: ["pipe", "pipe", "pipe"],
      timeout: 30_000,
    }),
  );
}

function optionalApi(path) {
  try {
    return api(path);
  } catch (error) {
    if (String(error.stderr).includes("(HTTP 404)")) return null;
    throw error;
  }
}

export function validateHistory(history) {
  if (
    history?.repository !== REPO ||
    !/^\d{4}-\d{2}-\d{2}$/.test(history.reconstructedThrough) ||
    !Array.isArray(history.points) ||
    !history.points.length
  ) {
    throw new Error("Invalid star history");
  }
  let previous = "";
  for (const [date, count] of history.points) {
    if (
      !/^\d{4}-\d{2}-\d{2}$/.test(date) ||
      !Number.isFinite(Date.parse(date)) ||
      new Date(date).toISOString().slice(0, 10) !== date ||
      date <= previous ||
      !Number.isSafeInteger(count) ||
      count < 0
    ) {
      throw new Error("Invalid star observation");
    }
    previous = date;
  }
  return history;
}

export function observe(history, date, count) {
  validateHistory(history);
  if (date < history.points.at(-1)[0]) throw new Error("Observation predates latest history");
  const next = {
    ...history,
    points: history.points.filter(([day]) => day !== date).concat([[date, count]]),
  };
  return validateHistory(next);
}

// Monotone cubic Hermite curve; bounded tangents never invent peaks.
export function curve(points) {
  if (points.length === 1) return `M${points[0].join(",")}`;
  const slopes = points.slice(1).map(([x, y], i) => (y - points[i][1]) / (x - points[i][0]));
  const tangents = points.map((_, i) => {
    if (!i) return slopes[0];
    if (i === points.length - 1) return slopes.at(-1);
    const a = slopes[i - 1];
    const b = slopes[i];
    return a * b <= 0
      ? 0
      : Math.sign(a) * Math.min(Math.abs((a + b) / 2), 3 * Math.min(Math.abs(a), Math.abs(b)));
  });
  const f = (n) => Number(n.toFixed(2));
  return points.slice(1).reduce((path, [x, y], i) => {
    const [px, py] = points[i];
    const dx = (x - px) / 3;
    return `${path} C${f(px + dx)},${f(py + tangents[i] * dx)} ${f(x - dx)},${f(y - tangents[i + 1] * dx)} ${f(x)},${f(y)}`;
  }, `M${points[0].map(f).join(",")}`);
}

export function renderChart(history, { dark = false, mobile = false } = {}) {
  validateHistory(history);
  const width = mobile ? 360 : 800;
  const height = mobile ? 228 : 250;
  const left = mobile ? 36 : 48;
  const right = width - (mobile ? 26 : 42);
  const top = 42;
  const bottom = height - 36;
  const ink = dark ? "#f5f5f7" : "#1d1d1f";
  const line = dark ? "#689df0" : "#3d7fe5";
  const muted = dark ? "#9198a1" : "#656d76";
  const grid = dark ? "#30363d" : "#d8dee4";
  const fillOpacity = dark ? "0.14" : "0.08";
  const data = history.points;
  const start = Date.parse(data[0][0]);
  const end = Date.parse(data.at(-1)[0]);
  const max = Math.max(1, ...data.map(([, count]) => count));
  const magnitude = 10 ** Math.floor(Math.log10(max));
  const step = magnitude * ([1, 2, 5, 10].find((n) => n * magnitude >= max / 3) ?? 10);
  const ceiling = Math.ceil(max / step) * step;
  const x = (date) => left + ((Date.parse(date) - start) / Math.max(86_400_000, end - start)) * (right - left);
  const y = (count) => bottom - (count / ceiling) * (bottom - top);
  const points = data.map(([date, count]) => [x(date), y(count)]);
  const [firstX] = points[0];
  const [lastX, lastY] = points.at(-1);
  const last = data.at(-1);
  const tick = (n) =>
    n >= 1_000_000 ? `${Number((n / 1_000_000).toFixed(1))}m` : n >= 1000 ? `${Number((n / 1000).toFixed(1))}k` : n;
  const lines = [];
  for (let count = 0; count <= ceiling; count += step) {
    lines.push(
      `<path d="M${left} ${y(count).toFixed(2)}H${right}" stroke="${grid}" stroke-width="0.7"/>` +
        `<text x="${left - 10}" y="${(y(count) + 4).toFixed(2)}" text-anchor="end">${tick(count)}</text>`,
    );
  }
  const indices = [...new Set([0, Math.round((data.length - 1) / 3), Math.round(((data.length - 1) * 2) / 3), data.length - 1])];
  for (const index of indices) {
    const date = data[index][0];
    lines.push(`<text x="${x(date).toFixed(2)}" y="${height - 12}" text-anchor="middle">${date.slice(5).replace("-", ".")}</text>`);
  }
  const strokePath = curve(points);
  const areaPath = points.length > 1
    ? `<path d="${strokePath} L${lastX.toFixed(2)},${bottom} L${firstX.toFixed(2)},${bottom} Z" fill="${line}" fill-opacity="${fillOpacity}"/>\n    `
    : "";
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}" viewBox="0 0 ${width} ${height}" role="img" aria-labelledby="title desc">
  <title id="title">Ely Office · ${last[1].toLocaleString("en-US")} GitHub stars</title>
  <desc id="desc">${data[0][0]} to ${last[0]}. Zero-based linear axes. History through ${history.reconstructedThrough} reconstructed from public stargazers; later values are daily totals.</desc>
  <g fill="${muted}" font-family="-apple-system,BlinkMacSystemFont,Segoe UI,Helvetica,Arial,sans-serif" font-size="12">
    ${lines.join("\n    ")}
    ${areaPath}<path d="${strokePath}" fill="none" stroke="${line}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>
    <path d="M0 -7 L2.06 -2.83 L6.66 -2.16 L3.33 1.08 L4.11 5.66 L0 3.5 L-4.11 5.66 L-3.33 1.08 L-6.66 -2.16 L-2.06 -2.83 Z" transform="translate(${lastX.toFixed(2)} ${lastY.toFixed(2)})" fill="${line}"/>
    <text x="${(lastX - 14).toFixed(2)}" y="${(lastY - 12).toFixed(2)}" text-anchor="end" fill="${ink}" font-size="14" font-weight="600">${last[1].toLocaleString("en-US")}</text>
  </g>
</svg>\n`;
}

export async function generate(history, output) {
  validateHistory(history);
  const files = { "history.json": `${JSON.stringify(history, null, 2)}\n` };
  for (const dark of [false, true]) {
    for (const mobile of [false, true]) {
      files[`stars-${dark ? "dark" : "light"}${mobile ? "-mobile" : ""}.svg`] = renderChart(history, { dark, mobile });
    }
  }
  await mkdir(output, { recursive: true });
  await Promise.all(Object.entries(files).map(([name, content]) => writeFile(resolve(output, name), content)));
  return files;
}

async function main() {
  const args = process.argv.slice(2);
  const publish = args.includes("--publish");
  const refresh = args.includes("--refresh");
  if (publish && !refresh) throw new Error("--publish requires --refresh");
  const output = resolve(args.includes("--output") ? args[args.indexOf("--output") + 1] : ".github/assets/star-history");
  const dataPath = args.includes("--data") ? resolve(args[args.indexOf("--data") + 1]) : SEED;
  let head = null;
  let history;
  if (publish) {
    head = optionalApi(`git/ref/heads/${BRANCH}`)?.object.sha;
    if (head) {
      const file = api(`contents/history.json?ref=${head}`);
      history = JSON.parse(Buffer.from(file.content, "base64").toString("utf8"));
    }
  }
  history ??= JSON.parse(await readFile(dataPath, "utf8"));
  if (refresh) {
    const repo = api("");
    history = observe(history, new Date().toISOString().slice(0, 10), repo.stargazers_count);
  }
  const files = await generate(history, output);
  if (publish) {
    // Dedicated branch holds generated assets only, never main.
    const tree = api("git/trees", {
      tree: Object.entries(files).map(([path, content]) => ({ path, mode: "100644", type: "blob", content })),
    });
    if (head && api(`git/commits/${head}`).tree.sha === tree.sha) {
      console.log("Star history unchanged");
      return;
    }
    const commit = api("git/commits", {
      message: "chore: refresh README star history",
      tree: tree.sha,
      parents: head ? [head] : [],
      author: { name: "github-actions[bot]", email: "41898282+github-actions[bot]@users.noreply.github.com" },
    });
    // Non-force update rejects concurrent writers instead of overwriting.
    if (head) {
      execFileSync("gh", ["api", "--method", "PATCH", `repos/${REPO}/git/refs/heads/${BRANCH}`, "--input", "-"], {
        input: JSON.stringify({ sha: commit.sha, force: false }),
        stdio: ["pipe", "pipe", "pipe"],
        timeout: 30_000,
      });
    } else {
      api("git/refs", { ref: `refs/heads/${BRANCH}`, sha: commit.sha });
    }
    console.log(`Published ${BRANCH} at ${commit.sha}`);
  }
  console.log(`Generated ${history.points.at(-1)[1]} stars through ${history.points.at(-1)[0]}`);
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main().catch((error) => {
    console.error(error.message);
    process.exitCode = 1;
  });
}
