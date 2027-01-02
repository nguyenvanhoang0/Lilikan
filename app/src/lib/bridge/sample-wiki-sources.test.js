// Lệnh đọc nguồn của cầu mẫu khớp lõi thật (phiếu P-K20). Tệp mẫu do lõi trả, `src-tauri/src/tests/wiki/text_links/
// citations.rs` đối chiếu mỗi lượt chạy.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";
import {
  id,
  profile,
  PROFILE,
  source,
} from "../../../tests/support/wiki-source-rows.js";

const core = JSON.parse(
  readFileSync(
    new URL(
      "../../../tests/fixtures/p-k20/citation-list.json",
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
    server: { middlewareMode: true, ws: false, watch: null },
    cacheDir: "node_modules/.cache/vite-sample-wiki-sources-test",
    optimizeDeps: { noDiscovery: true, include: [] },
    ssr: { optimizeDeps: { noDiscovery: true, include: [] } },
  });
  ({ sampleCommands } = await server.ssrLoadModule(
    "/src/lib/bridge/sample-commands.ts",
  ));
});

after(() => server.close());

function start(texts, ideas = [], options = {}, extra = {}) {
  const saved = JSON.stringify({
    stories: [],
    chapters: [],
    docs: {},
    ops: {},
    diagnostics: [],
    doc_points: {},
    space_point: null,
    wiki: [profile(extra)],
    wikiSources: texts && { [PROFILE]: { texts, ideas } },
  });
  return sampleCommands(
    { getItem: () => saved, setItem: () => undefined },
    { empty: true, failLibraryWith: null, ...options },
  );
}

// Tên trường và kiểu của từng giá trị, không so chữ hay mã.
function shape(value) {
  if (value === null) return "null";
  if (Array.isArray(value)) return value.map(shape);
  if (typeof value !== "object") return typeof value;
  return Object.fromEntries(
    Object.entries(value).map(([key, item]) => [key, shape(item)]),
  );
}

test("a profile without sources reads like the core", async () => {
  const read = await start().wikiCitationList({ profile_id: PROFILE });
  assert.deepEqual(read, core.empty);
});

test("a source, in place or lost, has the shape the core returns", async () => {
  for (const [extra, expected] of [
    [{}, core.cited],
    [{ place: null }, core.lost],
  ]) {
    const commands = start([source(1, extra)]);
    const read = await commands.wikiCitationList({ profile_id: PROFILE });
    assert.deepEqual(shape(read), shape(expected));
  }
});

test("a missing profile is refused with the core's code", async () => {
  await assert.rejects(start().wikiCitationList({ profile_id: id(99) }), {
    code: core.missing,
  });
});

// Gỡ và lấy lại lượt đưa ý (phiếu P-K50): cùng kết quả và mã lỗi với lõi.
const idea = (i) => ({
  adoption_id: id(300 + i),
  idea_id: id(400 + i),
  adopted_utc_ms: i,
  excerpt: null,
});
const act = (op, i) => ({
  op_id: id(500 + op),
  context_id: id(11),
  adoption_id: id(300 + i),
});
const ideasOf = async (commands) =>
  (await commands.wikiCitationList({ profile_id: PROFILE })).ideas;

test("a removed adoption leaves the list and comes back in place", async () => {
  const commands = start([source(1)], [idea(1), idea(2)]);
  for (const op of [1, 1, 2]) {
    assert.deepEqual(await commands.wikiIdeaAdoptionRemove(act(op, 1)), {});
    assert.deepEqual(await ideasOf(commands), [idea(2)]);
  }
  for (const op of [3, 3, 4]) {
    assert.deepEqual(await commands.wikiIdeaAdoptionRestore(act(op, 1)), {});
    assert.deepEqual(await ideasOf(commands), [idea(1), idea(2)]);
  }
});

test("removing an adoption is refused with the core's codes", async () => {
  for (const [code, adoption, options, extra] of [
    ["notfound.object", 9, {}, {}],
    ["module.off", 1, { wikiOff: true }, {}],
    ["vault.read_only", 1, { readOnly: true }, {}],
    ["notfound.archived", 1, {}, { archived: true }],
  ]) {
    const commands = start([], [idea(1)], options, extra);
    await assert.rejects(commands.wikiIdeaAdoptionRemove(act(1, adoption)), {
      code,
    });
    assert.deepEqual(await ideasOf(commands), [idea(1)]);
  }
});
