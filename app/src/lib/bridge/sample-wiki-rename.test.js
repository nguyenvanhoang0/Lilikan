// Cầu mẫu đổi tên có thay chữ trả như lõi (phiếu P-F21): cùng chuỗi lệnh với
// `src-tauri/src/tests/wiki/text_links/rename.rs`. Cùng tệp thử kiểu hoa thường mà lõi dùng.
import assert from "node:assert/strict";
import { randomUUID } from "node:crypto";
import { readFileSync } from "node:fs";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

const read = (path) =>
  JSON.parse(readFileSync(new URL(path, import.meta.url), "utf8"));
const sample = read("../../../tests/fixtures/p-f21/rename-steps.json");
const CASES =
  "../../../../crates/lilikan-core/src/modules/m02_wiki/rename/casing_cases.json";

let server;
let sampleCommands;
let recased;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true },
    cacheDir: "node_modules/.cache/vite-sample-wiki-rename-test",
    optimizeDeps: { noDiscovery: true, include: [] },
    ssr: { optimizeDeps: { noDiscovery: true, include: [] } },
  });
  ({ sampleCommands } = await server.ssrLoadModule(
    "/src/lib/bridge/sample-commands.ts",
  ));
  ({ recased } = await server.ssrLoadModule("/src/lib/bridge/recased.ts"));
});

after(() => server.close());

const camel = (command) =>
  command.replace(/_(\w)/g, (_, letter) => letter.toUpperCase());

function matches(expected, actual, known) {
  if (typeof expected === "string" && expected.startsWith("$")) {
    known[expected] ??= actual;
    assert.deepEqual(actual, known[expected], expected);
  } else if (expected !== null && typeof expected === "object") {
    assert.deepEqual(Object.keys(actual).sort(), Object.keys(expected).sort());
    for (const key of Object.keys(expected))
      matches(expected[key], actual[key], known);
  } else assert.equal(actual, expected);
}

function filled(req, known) {
  if (typeof req === "string" && req.startsWith("$"))
    return (known[req] ??= randomUUID());
  if (Array.isArray(req)) return req.map((item) => filled(item, known));
  if (req !== null && typeof req === "object")
    return Object.fromEntries(
      Object.entries(req).map(([key, value]) => [key, filled(value, known)]),
    );
  return req;
}

test("the sample bridge answers the rename steps like the core", async () => {
  const [story, context, doc, chapter, rev] = Array.from({ length: 5 }, () =>
    randomUUID(),
  );
  const known = { $profile: randomUUID(), $context: context, $doc: doc };
  for (const { anchor } of sample.places) known[`$${anchor}`] = randomUUID();
  const stored = {
    stories: [
      {
        story: { story_id: story, title: "Mùa gió chướng" },
        context_id: context,
        volumes: [],
      },
    ],
    chapters: [
      {
        chapter_id: chapter,
        story_id: story,
        volume_id: null,
        title: "",
        kind_id: "main",
        position_no: 1,
        chapter_no: 1,
        sort_key: "a",
        doc_id: doc,
      },
    ],
    docs: {
      [doc]: {
        context_id: context,
        version_id: randomUUID(),
        revision_id: rev,
        content: {
          type: "doc",
          content: sample.body.map((text, index) => ({
            type: "paragraph",
            attrs: { id: `p-${index + 1}` },
            content: [{ type: "text", text }],
          })),
        },
      },
    },
    ops: {},
    diagnostics: [],
    doc_points: {},
    space_point: null,
    wiki: [
      {
        id: known.$profile,
        scope_id: story,
        title: sample.title,
        summary: null,
        type_codes: [],
        types: [],
        aliases: [],
        other_names: [],
        tags: [],
        sections: [],
        suggestions: [],
        archived: false,
        shared: false,
        redirected_from: null,
        updated_utc_ms: 0,
      },
    ],
    wikiTextPlaces: sample.places.map(({ anchor, paragraph, start, end }) => ({
      profile_id: known.$profile,
      anchor_id: known[`$${anchor}`],
      context_id: context,
      doc_id: doc,
      paragraph_id: `p-${paragraph}`,
      start,
      end,
    })),
  };
  const items = new Map([["lilikan.sample", JSON.stringify(stored)]]);
  const commands = sampleCommands(
    {
      getItem: (key) => items.get(key) ?? null,
      setItem: (key, value) => items.set(key, value),
      removeItem: (key) => items.delete(key),
    },
    { empty: false, chapters: 0, failLibraryWith: null },
  );
  const body = () =>
    JSON.parse(items.get("lilikan.sample")).docs[doc].content.content.map(
      ({ content }) => content[0].text,
    );
  for (const step of sample.steps) {
    const sent = commands[camel(step.command)](filled(step.req, known));
    if (step.code)
      await assert.rejects(sent, ({ code }) => {
        assert.equal(code, step.code);
        return true;
      });
    else matches(step.res, await sent, known);
    if (step.body) assert.deepEqual(body(), step.body);
  }
});

test("the preview writes each name the way the core does", () => {
  const upper = (text) => text !== text.toLowerCase();
  for (const [old, found, name, expected] of read(CASES)) {
    const letters = Array.from(found).filter((c) => /\p{L}/u.test(c));
    const casing =
      letters.length > 1 &&
      !/\p{Ll}/u.test(found) &&
      (/\p{Ll}/u.test(old) || Array.from(old).length < 2)
        ? "all_upper"
        : upper(letters[0])
          ? "upper"
          : "lower";
    assert.equal(recased(name, casing), expected.trim(), `${old} / ${found}`);
  }
});
