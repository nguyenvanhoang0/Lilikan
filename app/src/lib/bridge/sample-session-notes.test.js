// Cầu mẫu của ghi chú phiên trả đúng như lõi (phiếu P-F49; lõi đọc cùng tệp ở
// `src-tauri/src/tests/journey/note_steps.rs`).
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

const { steps } = JSON.parse(
  readFileSync(
    new URL("../../../tests/fixtures/p-f49/note-steps.json", import.meta.url),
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
    cacheDir: "node_modules/.cache/vite-sample-session-notes-test",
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

test("session notes answer like the core", async () => {
  const items = new Map();
  const commands = sampleCommands(
    {
      getItem: (key) => items.get(key) ?? null,
      setItem: (key, value) => items.set(key, value),
      removeItem: (key) => items.delete(key),
    },
    { empty: false, failLibraryWith: null },
  );
  const { sessions } = await commands.jourSessionList({
    from_day: "1970-01-01",
    through_day: "9999-12-31",
    filter: "all",
  });
  const [session] = sessions;
  const ids = new Map([
    ["@session", session.session_id],
    ["@doc", session.doc_id],
    ["@day", session.local_day],
  ]);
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
    if (step.expect)
      assert.deepEqual(answer.result, withIds(step.expect), where);
  }
});
