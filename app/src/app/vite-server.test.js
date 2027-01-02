// Tệp thử Node không dùng chung thư viện gói sẵn của Vite (phiếu P-C48, ca 7).
import assert from "node:assert/strict";
import { glob, readdir, readFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { createTestServer } from "../../tests/support/vite-server.js";

const root = fileURLToPath(new URL("../..", import.meta.url));

test("every Node test file starts Vite through the shared helper", async () => {
  const direct = [];
  let shared = 0;
  for await (const file of glob(
    ["src/**/*.test.js", "tests/support/test-*.js"],
    { cwd: root },
  )) {
    const source = await readFile(join(root, file), "utf8");
    if (/import \{[^}]*\bcreateServer\b[^}]*\} from "vite"/.test(source))
      direct.push(file);
    if (source.includes("/vite-server.js")) shared += 1;
  }
  assert.deepEqual(direct, []);
  assert.ok(shared > 50);
});

test("the shared helper never bundles dependencies and keeps a cache per file", async () => {
  const server = await createTestServer();
  try {
    const { cacheDir } = server.config;
    assert.match(cacheDir, /vite-test[\\/]src-app-vite-server\.test\.js$/);
    for (const { depsOptimizer } of Object.values(server.environments))
      assert.equal(depsOptimizer, undefined);
    await server.ssrLoadModule("/src/app/draft-move.svelte.ts");
    const files = await readdir(cacheDir).catch(() => []);
    assert.deepEqual(
      files.filter((name) => name.startsWith("deps")),
      [],
    );
  } finally {
    await server.close();
  }
});
