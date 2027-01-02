// Cầu mẫu trả đúng như lõi khi ý đi theo bản thảo vào Truyện rồi thành Chương (phiếu P-G75), và khi viết từ ý (phiếu
// P-F38), và khi tách phần của cảnh ở Chương sau (phiếu P-K46); lõi đọc cùng tệp ở `src-tauri/src/tests/idea/`.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

const readSteps = (path) =>
  JSON.parse(
    readFileSync(
      new URL(`../../../tests/fixtures/${path}`, import.meta.url),
      "utf8",
    ),
  ).steps;

let server;
let sampleCommands;
let undoErrorText;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true },
    cacheDir: "node_modules/.cache/vite-sample-idea-moves-test",
    optimizeDeps: { noDiscovery: true, include: [] },
    ssr: { optimizeDeps: { noDiscovery: true, include: [] } },
  });
  ({ sampleCommands } = await server.ssrLoadModule(
    "/src/lib/bridge/sample-commands.ts",
  ));
  ({ undoErrorText } = await server.ssrLoadModule(
    "/src/lib/features/library/draft-moves.ts",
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

async function runSteps(steps) {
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
    // Hai ý sửa cùng mili giây thì thứ tự danh sách theo ID ngẫu nhiên.
    await new Promise((resolve) => setTimeout(resolve, 3));
    const answer = await commands[camel(step.command)](real(step.req)).then(
      (result) => ({ result }),
      ({ code }) => ({ error: code }),
    );
    assert.equal(answer.error, step.error, where);
    for (const [name, field] of Object.entries(step.save ?? {}))
      ids.set(name, answer.result[field]);
    if (step.expect) matches(answer.result, real(step.expect), where);
  }
}

test("ideas follow a draft into the story and its chapter like the core", () =>
  runSteps(readSteps("p-g75/idea-steps.json")));

test("writing from an idea answers like the core", () =>
  runSteps(readSteps("p-f38/draft-steps.json")));

test("the rest of a scene in the next chapter splits off and comes back like the core", () =>
  runSteps(readSteps("p-k46/part-steps.json")));

test("a blocked undo names the story idea to detach", async () => {
  const names = { a: "lá thư", b: "", c: "mái chèo" };
  const read = ({ idea_id }) =>
    Promise.resolve({
      idea: { title: names[idea_id], body: "Dòng đầu\nDòng hai" },
    });
  const blocked = (...ids) => ({
    code: "conflict.state",
    retry: false,
    detail: null,
    fields: ids.map((field) => ({ field, reason_key: "story_idea" })),
  });
  assert.equal(
    await undoErrorText(blocked("a"), read),
    "Bản thảo đang gắn ý «lá thư» của Truyện. Gỡ ý đó rồi hoàn tác.",
  );
  assert.equal(
    await undoErrorText(blocked("a", "b", "c"), read),
    "Bản thảo đang gắn ý «lá thư» và 2 ý khác của Truyện. Gỡ các ý đó rồi hoàn tác.",
  );
  assert.match(await undoErrorText(blocked("b"), read), /«Dòng đầu»/);
  const other = {
    ...blocked("a"),
    fields: [{ field: "a", reason_key: "moved" }],
  };
  assert.equal(await undoErrorText(other, read), undefined);
  assert.equal(await undoErrorText(new Error("x"), read), undefined);
});
