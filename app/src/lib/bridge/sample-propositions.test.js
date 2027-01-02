// Cầu mẫu của Mệnh đề trả đúng hình dạng và mã lỗi như lõi trên cùng chuỗi lệnh (phiếu P-E42; lõi đọc cùng tệp ở
// `src-tauri/src/tests/module_hooks/proposition.rs`).
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

const stepsOf = (file) =>
  JSON.parse(
    readFileSync(
      new URL(`../../../tests/fixtures/${file}`, import.meta.url),
      "utf8",
    ),
  ).steps;

let server;
let sampleCommands;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true },
    cacheDir: "node_modules/.cache/vite-sample-propositions-test",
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

// Chỉ so các trường tệp mẫu nêu; `@absent` là trường không được có.
function matches(actual, expected, where) {
  if (expected === "@absent")
    return assert.equal(actual, undefined, `${where} must be absent`);
  if (expected === null || typeof expected !== "object")
    return assert.deepEqual(actual, expected, where);
  if (Array.isArray(expected))
    assert.equal(actual.length, expected.length, `${where} length`);
  for (const [key, value] of Object.entries(expected))
    matches(actual[key], value, `${where}.${key}`);
}

function open() {
  const items = new Map();
  return sampleCommands(
    {
      getItem: (key) => items.get(key) ?? null,
      setItem: (key, value) => items.set(key, value),
      removeItem: (key) => items.delete(key),
    },
    { empty: false, failLibraryWith: null },
  );
}

for (const file of [
  "p-e42/proposition-steps.json",
  "p-f34/proposition-edit-steps.json",
])
  test(`the sample bridge answers ${file} like the core`, async () => {
    const steps = stepsOf(file);
    const commands = open();
    const { story_id } = await commands.libStoryCreate({
      op_id: crypto.randomUUID(),
    });
    const { context_id } = await commands.libStoryGet({ story_id });
    const shelf = await commands.libShelfList({
      offset: 0,
      limit: null,
      sort: "title_asc",
      title_filter: null,
    });
    const ids = new Map([
      ["@story", story_id],
      ["@context", context_id],
      ["@library", shelf.library_id],
      ["@library_context", shelf.library_context_id],
      ["@pane", "main"],
      ["@absent", "@absent"],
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
