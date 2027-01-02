// Cầu mẫu chia chỉ tiêu mục tiêu viết đúng như lõi (phiếu P-F51; lõi đọc cùng tệp ở
// `src-tauri/src/tests/journey/goal_steps.rs`).
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

const { steps } = JSON.parse(
  readFileSync(
    new URL("../../../tests/fixtures/p-f51/goal-steps.json", import.meta.url),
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
    cacheDir: "node_modules/.cache/vite-sample-goals-test",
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

test("goal periods answer like the core", async () => {
  const items = new Map();
  const commands = sampleCommands(
    {
      getItem: (key) => items.get(key) ?? null,
      setItem: (key, value) => items.set(key, value),
      removeItem: (key) => items.delete(key),
    },
    { empty: false, failLibraryWith: null },
  );
  const { story_id } = await commands.libStoryCreate({
    op_id: crypto.randomUUID(),
  });
  const ids = new Map([["@story", story_id]]);
  const withIds = (value) =>
    JSON.parse(JSON.stringify(value), (_, item) => {
      if (typeof item !== "string" || !item.startsWith("@")) return item;
      if (!ids.has(item)) ids.set(item, crypto.randomUUID());
      return ids.get(item);
    });
  for (const [index, step] of steps.entries()) {
    const where = `step ${index}: ${step.command}`;
    const answer = await commands[camel(step.command)](withIds(step.req)).then(
      (result) => ({ result }),
      ({ code }) => ({ error: code }),
    );
    assert.equal(answer.error, step.error, where);
    if (step.expect) assert.deepEqual(answer.result, step.expect, where);
  }
});

// Ca 2c của P-F51: ngưỡng ngừng tay đổi thì câu đổi theo, không viết cứng «một phút».
test("the pause threshold is spelled from the parameter", async () => {
  const { activeTimeText } = await server.ssrLoadModule(
    "/src/lib/features/journey/labels.ts",
  );
  assert.match(activeTimeText(60), /quá một phút thì/);
  assert.match(activeTimeText(120), /quá 2 phút thì/);
  assert.match(activeTimeText(90), /quá 90 giây thì/);
});
