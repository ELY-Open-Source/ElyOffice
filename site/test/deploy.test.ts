import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

test("a deploy runs the tests first and stops where they fail", () => {
  const { scripts } = JSON.parse(readFileSync(new URL("../package.json", import.meta.url), "utf8"));
  assert.deepEqual(scripts.deploy.split(" && "), ["pnpm test", "pnpm build", "wrangler deploy"]);
});
