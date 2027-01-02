// Cầu mẫu trả đúng như lõi khi báo màn, và khi sổ kho vừa dựng lại (phiếu P-C47; lõi đọc cùng tệp ở
// `src-tauri/src/tests/registry.rs`).
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

const steps = JSON.parse(
  readFileSync(
    new URL("../../../tests/fixtures/p-c47/vault-steps.json", import.meta.url),
    "utf8",
  ),
);

let server;
let sampleCommands;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true },
    cacheDir: "node_modules/.cache/vite-sample-vaults-test",
    optimizeDeps: { noDiscovery: true, include: [] },
    ssr: { optimizeDeps: { noDiscovery: true, include: [] } },
  });
  ({ sampleCommands } = await server.ssrLoadModule(
    "/src/lib/bridge/sample-commands.ts",
  ));
});

after(() => server.close());

const camel = (name) =>
  name.replace(/_(\w)/g, (_, letter) => letter.toUpperCase());

// Chỉ so các trường tệp mẫu nêu; `@number` là một số bất kỳ.
function matches(actual, expected, where) {
  if (expected === "@number")
    return assert.equal(typeof actual, "number", where);
  if (expected === null || typeof expected !== "object")
    return assert.deepEqual(actual, expected, where);
  if (Array.isArray(expected))
    assert.equal(actual.length, expected.length, `${where} length`);
  for (const [key, value] of Object.entries(expected))
    matches(actual[key], value, `${where}.${key}`);
}

for (const [scene, registry] of [
  ["screens", undefined],
  ["rebuilt", "rebuilt"],
  ["partial", "partial"],
  ["unreadable", "unreadable"],
])
  test(`the sample bridge answers like the core: ${scene}`, async () => {
    const items = new Map();
    const commands = sampleCommands(
      {
        getItem: (key) => items.get(key) ?? null,
        setItem: (key, value) => items.set(key, value),
        removeItem: (key) => items.delete(key),
      },
      { empty: false, failLibraryWith: null, backup: { registry } },
    );
    const ids = new Map([["@folder", "D:\\Viết\\Kho Lilikan"]]);
    const real = (value) =>
      JSON.parse(JSON.stringify(value), (_, item) => {
        if (typeof item !== "string" || !item.startsWith("@")) return item;
        if (!ids.has(item)) ids.set(item, crypto.randomUUID());
        return ids.get(item);
      });
    for (const [index, step] of steps[scene].entries()) {
      const where = `${scene} ${index}: ${step.command}`;
      const answer = await commands[camel(step.command)](real(step.req)).then(
        (result) => ({ result }),
        ({ code }) => ({ error: code }),
      );
      assert.equal(answer.error, step.error, where);
      if (step.expect) matches(answer.result, step.expect, where);
    }
  });
