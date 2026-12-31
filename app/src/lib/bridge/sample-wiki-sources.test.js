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

function start(texts) {
  const saved = JSON.stringify({
    stories: [],
    chapters: [],
    docs: {},
    ops: {},
    diagnostics: [],
    doc_points: {},
    space_point: null,
    wiki: [profile()],
    wikiSources: texts && { [PROFILE]: { texts, ideas: [] } },
  });
  return sampleCommands(
    { getItem: () => saved, setItem: () => undefined },
    { empty: true, failLibraryWith: null },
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
