import { afterEach, test } from "node:test";
import assert from "node:assert/strict";
import worker from "../worker/index.ts";

const real = globalThis.fetch;
afterEach(() => {
  globalThis.fetch = real;
});

const DL = "https://github.com/ELY-Open-Source/ElyOffice/releases/download/v0.1.9";
const asset = (name: string, download_count: number) => ({ name, download_count, browser_download_url: `${DL}/${name}` });
const github = {
  tag_name: "v0.1.9",
  assets: [
    asset("ElyDoc-0.1.9-arm64.dmg", 3),
    asset("ely-doc.json", 50),
    asset("ElyOffice-0.1.9-arm64.pkg", 20),
    asset("ElyOffice-0.1.9-x86_64.pkg", 4),
    asset("ElyOffice-0.1.9-windows-x86_64-setup.exe", 30),
    asset("ElyOffice-0.1.9-linux-x86_64.AppImage", 6),
    asset("ElyOffice-0.1.9-linux-aarch64.AppImage", 8),
    asset("ElyOffice-0.1.9-64b8dcdc879a-source.tar.gz", 2),
    asset("ElyOffice-0.1.9-64b8dcdc879a-upstream-source.tar.gz", 1),
    asset("ElyOffice-0.1.8-0123abcd-source.tar.gz", 5),
  ],
};
const sources = {
  own: `${DL}/ElyOffice-0.1.9-64b8dcdc879a-source.tar.gz`,
  upstream: `${DL}/ElyOffice-0.1.9-64b8dcdc879a-upstream-source.tar.gz`,
};
const installers = {
  macArm: `${DL}/ElyOffice-0.1.9-arm64.pkg`,
  macIntel: `${DL}/ElyOffice-0.1.9-x86_64.pkg`,
  windows: `${DL}/ElyOffice-0.1.9-windows-x86_64-setup.exe`,
  linux: `${DL}/ElyOffice-0.1.9-linux-x86_64.AppImage`,
  linuxArm: `${DL}/ElyOffice-0.1.9-linux-aarch64.AppImage`,
};
const gitea = [
  { tag_name: "v0.1.8", assets: [{ name: "ElyDoc-0.1.8-arm64.dmg", download_count: 40 }, { name: "ely-doc.json", download_count: 900 }] },
  { tag_name: "v0.1.7", assets: [{ name: "ElyDoc-0.1.7-arm64.dmg", download_count: 7 }] },
];

/** Answers GitHub with `newest` and Gitea with `old`. */
function hosts(old: () => Response, newest = github) {
  globalThis.fetch = (async (input: RequestInfo | URL) => {
    const url = String(input);
    if (url.startsWith("https://git.zacharyzhang.com/")) return old();
    if (url.endsWith("/releases/latest")) return Response.json(newest);
    return Response.json([newest]);
  }) as typeof fetch;
}

async function answer() {
  const warn = console.warn;
  console.warn = () => {};
  try {
    const res = await worker.fetch(new Request("https://office.elygpui.com/release.json"), {});
    assert.equal(res.status, 200);
    return await res.json();
  } finally {
    console.warn = warn;
  }
}

test("downloads add Gitea's history to GitHub's, without manifests", async () => {
  hosts(() => Response.json(gitea));
  assert.deepEqual(await answer(), { version: "0.1.9", installers, sources, downloads: 3 + 20 + 4 + 30 + 6 + 8 + 2 + 1 + 5 + 40 + 7 });
});

test("a release still building names only the installers it has", async () => {
  const building = { ...github, assets: github.assets.filter((a) => !/\.(pkg|AppImage)$/.test(a.name) && !a.name.includes("upstream")) };
  hosts(() => Response.json([]), building);
  const own = { own: sources.own };
  assert.deepEqual(await answer(), { version: "0.1.9", installers: { windows: installers.windows }, sources: own, downloads: 3 + 30 + 2 + 5 });
});

test("an installer served from elsewhere is an error", async () => {
  const moved = { ...github, assets: [{ ...github.assets.find((a) => a.name.endsWith("setup.exe"))!, browser_download_url: "https://example.com/setup.exe" }] };
  hosts(() => Response.json([]), moved);
  const res = await worker.fetch(new Request("https://office.elygpui.com/release.json"), {});
  assert.equal(res.status, 502);
  assert.match(await res.text(), /setup\.exe downloads from https:\/\/example\.com/);
});

test("a source archive served from elsewhere, or two of one kind, is an error", async () => {
  const moved = { ...github, assets: [{ ...github.assets.find((a) => a.name === "ElyOffice-0.1.9-64b8dcdc879a-source.tar.gz")!, browser_download_url: "https://example.com/source.tar.gz" }] };
  const twice = { ...github, assets: [...github.assets, asset("ElyOffice-0.1.9-ffff0000-source.tar.gz", 0)] };
  for (const [release, said] of [[moved, /source\.tar\.gz downloads from https:\/\/example\.com/], [twice, /v0\.1\.9 has 2 own source archives/]] as const) {
    hosts(() => Response.json([]), release);
    const res = await worker.fetch(new Request("https://office.elygpui.com/release.json"), {});
    assert.equal(res.status, 502);
    assert.match(await res.text(), said);
  }
});

test("an unreachable, failing or odd Gitea leaves GitHub's count", async () => {
  const cases: (() => Response)[] = [
    () => {
      throw new TypeError("fetch failed");
    },
    () => new Response("down", { status: 502 }),
    () => new Response("<html>", { status: 200 }),
    () => Response.json({ message: "not found" }),
    () => Response.json([{ tag_name: "v0.1.8", assets: [{ name: "ElyDoc.dmg" }] }]),
  ];
  for (const old of cases) {
    hosts(old);
    assert.deepEqual(await answer(), { version: "0.1.9", installers, sources, downloads: 3 + 20 + 4 + 30 + 6 + 8 + 2 + 1 + 5 });
  }
});

test("release files are relayed from GitHub, and nothing else is", async () => {
  const asked: string[] = [];
  globalThis.fetch = (async (input: RequestInfo | URL) => {
    asked.push(String(input));
    return new Response("signed", { headers: { "content-type": "application/json", "content-length": "6", "set-cookie": "x=1" } });
  }) as typeof fetch;
  const home = "https://office.elygpui.com/releases";
  const at = "https://github.com/ELY-Open-Source/ElyOffice/releases";
  for (const file of ["latest/download/ely-doc-linux-x86_64.json", "latest/download/ely-doc-linux-x86_64.json.sig", "download/v0.1.15/ElyDoc-0.1.15-arm64.dmg"]) {
    const res = await worker.fetch(new Request(`${home}/${file}`), {});
    assert.equal(res.status, 200);
    assert.equal(await res.text(), "signed");
    assert.equal(asked.pop(), `${at}/${file}`);
    assert.equal(res.headers.get("content-length"), "6");
    assert.equal(res.headers.get("set-cookie"), null, "only the file's own headers pass");
    assert.equal(res.headers.get("cache-control"), file.startsWith("latest") ? "public, max-age=300" : "public, max-age=86400");
  }
  // Other paths under /releases reach no one.
  for (const path of ["/releases/", "/releases/tag/v0.1.15", "/releases/download/v0.1.15/x%2Fy", "/releases/download/main/x.dmg", "/releases/latest/download/a/b"]) {
    const res = await worker.fetch(new Request(`https://office.elygpui.com${path}`), {});
    assert.equal(res.status, 404, path);
  }
  const post = await worker.fetch(new Request(`${home}/latest/download/ely-doc.json`, { method: "POST" }), {});
  assert.equal(post.status, 405);
  assert.deepEqual(asked, [], "a refused request asks GitHub nothing");
});

test("a file GitHub lacks is missing here too", async () => {
  globalThis.fetch = (async () => new Response("Not Found", { status: 404 })) as typeof fetch;
  const res = await worker.fetch(new Request("https://office.elygpui.com/releases/latest/download/ely-none.json"), {});
  assert.equal(res.status, 404);
});
