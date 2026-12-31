// Cầu mẫu trả đúng như lõi cho chuỗi lệnh ghi của Timeline (phiếu P-F27; lõi đọc cùng tệp ở `src-tauri/src/tests/timeline.rs`).
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

const { steps, view } = JSON.parse(
  readFileSync(
    new URL(
      "../../../../docs/phat-trien/hop-dong/mau-timeline/tl_write_cases.json",
      import.meta.url,
    ),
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
    cacheDir: "node_modules/.cache/vite-sample-timelines-test",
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

test("timeline writes answer like the core", async () => {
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
  const { context_id } = await commands.libStoryGet({ story_id });
  const ids = new Map([["@context", context_id]]);
  const real = (value) =>
    JSON.parse(JSON.stringify(value), (_, item) => {
      if (typeof item !== "string" || !item.startsWith("@")) return item;
      if (!ids.has(item)) ids.set(item, crypto.randomUUID());
      return ids.get(item);
    });
  for (const [index, step] of steps.entries()) {
    const req = { context_id, ...real(step.req) };
    const answer = await commands[camel(step.command)](req).then(
      (result) => ({ result }),
      ({ code }) => ({ error: code }),
    );
    const { result, error } = step;
    assert.deepEqual(
      answer,
      real(error ? { error } : { result }),
      `step ${index}: ${step.command}`,
    );
  }
  const { scene_types, ...seen } = await commands.tlViewGet({
    context_id,
    timeline_id: ids.get("@line"),
  });
  assert.ok(scene_types.length > 0);
  assert.deepEqual(seen, real(view));
});
