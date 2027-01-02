// Cầu mẫu của `tl_last_scenes` (phiếu P-C44): cùng tệp ca với lõi.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

const { cases } = JSON.parse(
  readFileSync(
    new URL("../../../tests/fixtures/p-c44/last-scenes.json", import.meta.url),
    "utf8",
  ),
);
let server;
let sampleTimelines;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true },
  });
  ({ sampleTimelines } = await server.ssrLoadModule(
    "/src/lib/bridge/sample-timelines.ts",
  ));
});

after(() => server.close());

const PLACES = ["p1", "p2", "p3"];

// Kho chỉ có một Truyện «s» ở ngữ cảnh «c»; mỗi Chương một bài ba đoạn.
function bridge({ chapters, planned }) {
  const scene = (title, parts) => ({
    scene_id: title,
    context_id: "c",
    volume_id: null,
    title,
    archived: false,
    parts,
  });
  const scenes = [
    ...chapters.flatMap((titles, index) =>
      titles.map((title, at) =>
        scene(title, [
          {
            doc_id: `d${index}`,
            start: { paragraph_id: PLACES[at], offset: 0 },
          },
        ]),
      ),
    ),
    ...planned.map((title) => scene(title)),
  ];
  return sampleTimelines({
    book: () => ({ scenes, arcs: [], members: [] }),
    read: async (run) => run(),
    enabled: false,
    narrative: (story) =>
      story === "s"
        ? {
            context_id: "c",
            volumes: [],
            chapters: chapters.map((_, index) => ({
              chapter_id: `h${index}`,
              number: index + 1,
              doc: {
                doc_id: `d${index}`,
                paragraphs: PLACES.map((id) => ({ id, text: "" })),
              },
            })),
          }
        : null,
    fail: (code) => {
      throw Object.assign(new Error(code), { code });
    },
  });
}

test("matches the cases shared with the core", async () => {
  assert.ok(cases.length > 0);
  for (const { name, limit, last, code, ...setup } of cases) {
    const read = bridge(setup).tlLastScenes({
      context_id: "c",
      story_id: "s",
      limit,
    });
    if (code) await assert.rejects(read, { code }, name);
    else
      assert.deepEqual(
        (await read).scenes.map(({ title, number }) => [title, number]),
        last,
        name,
      );
  }
});

test("refuses a context of another story", async () => {
  const setup = { chapters: [["Một"]], planned: [] };
  for (const [context_id, story_id] of [
    ["other", "s"],
    ["c", "other"],
  ])
    await assert.rejects(
      bridge(setup).tlLastScenes({ context_id, story_id, limit: 3 }),
      { code: "notfound.object" },
    );
});
