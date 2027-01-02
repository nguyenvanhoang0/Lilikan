// Cầu mẫu trả đúng như lõi khi dùng chung, thôi dùng và sao chép hồ sơ (phiếu P-F77, ca 8q); lõi đọc cùng tệp ở
// `src-tauri/src/tests/wiki/sharing.rs`.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

const { steps } = JSON.parse(
  readFileSync(
    new URL(
      "../../../tests/fixtures/p-f77/wiki-sharing-steps.json",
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
    cacheDir: "node_modules/.cache/vite-sample-wiki-sharing-test",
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

// Chỉ so các trường tệp mẫu nêu.
function matches(actual, expected, where) {
  if (expected === null || typeof expected !== "object")
    return assert.deepEqual(actual, expected, where);
  if (Array.isArray(expected))
    assert.equal(actual.length, expected.length, `${where} length`);
  for (const [key, value] of Object.entries(expected))
    matches(actual[key], value, `${where}.${key}`);
}

test("sharing and copying a profile answers like the core", async () => {
  const items = new Map();
  const commands = sampleCommands(
    {
      getItem: (key) => items.get(key) ?? null,
      setItem: (key, value) => items.set(key, value),
      removeItem: (key) => items.delete(key),
    },
    { empty: false, failLibraryWith: null },
  );
  // Truyện phải có tên, không thì lượt tạo sau mở lại đúng Truyện trống đó.
  const story = async (title) => {
    const op_id = crypto.randomUUID();
    const { story_id } = await commands.libStoryCreate({ op_id });
    await commands.libStoryUpdate({
      op_id: crypto.randomUUID(),
      story_id,
      title,
    });
    return story_id;
  };
  const { library_id } = await commands.libShelfList({
    offset: 0,
    limit: null,
    sort: "title_asc",
    title_filter: null,
  });
  const ids = new Map([
    ["@library", library_id],
    ["@story", await story("Gió")],
    ["@other", await story("Bến")],
  ]);
  const real = (value) =>
    JSON.parse(JSON.stringify(value), (_, item) => {
      if (typeof item !== "string" || !item.startsWith("@")) return item;
      if (!ids.has(item)) ids.set(item, crypto.randomUUID());
      return ids.get(item);
    });
  for (const [index, step] of steps.entries()) {
    const where = `step ${index}: ${step.command}`;
    const answer = await commands[camel(step.command)](real(step.req)).then(
      (result) => ({ result }),
      ({ code }) => ({ error: code }),
    );
    assert.equal(answer.error, step.error, where);
    for (const [name, field] of Object.entries(step.save ?? {}))
      ids.set(name, answer.result[field]);
    if (step.expect) matches(answer.result, real(step.expect), where);
  }
});
