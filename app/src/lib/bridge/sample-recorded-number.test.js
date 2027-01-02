// Cầu mẫu trả số Chương lúc ghi lần đăng đúng như lõi (phiếu P-G88; lõi đọc cùng tệp ở
// `m09_pub/tests/g88.rs`).
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

const { keys, cases } = JSON.parse(
  readFileSync(
    new URL(
      "../../../tests/fixtures/p-g88/recorded-numbers.json",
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
    cacheDir: "node_modules/.cache/vite-sample-recorded-number-test",
    optimizeDeps: { noDiscovery: true, include: [] },
    ssr: { optimizeDeps: { noDiscovery: true, include: [] } },
  });
  ({ sampleCommands } = await server.ssrLoadModule(
    "/src/lib/bridge/sample-commands.ts",
  ));
});

after(() => server.close());

const op = () => ({ op_id: crypto.randomUUID() });

for (const item of cases)
  test(`recorded number answers like the core: ${item.name}`, async () => {
    const items = new Map();
    const storage = {
      getItem: (key) => items.get(key) ?? null,
      setItem: (key, value) => items.set(key, value),
      removeItem: (key) => items.delete(key),
    };
    const open = () =>
      sampleCommands(storage, { empty: false, failLibraryWith: null });
    let app = open();
    const { story_id } = await app.libStoryCreate(op());
    const { context_id } = await app.libStoryGet({ story_id });
    const place = { story_id, context_id: null, volume_id: null };
    // Chương trống chưa có tên được dùng lại cho lượt tạo sau, nên phải đặt tên.
    const create = async () => {
      const { chapter_id } = await app.libChapterCreate({ ...op(), ...place });
      await app.libChapterUpdate({ ...op(), story_id, chapter_id, title: "A" });
      return chapter_id;
    };
    const chapters = [];
    for (const _ of item.kinds) chapters.push(await create());

    // Chưa có lệnh đổi loại Chương, nên đổi trong kho mẫu rồi mở lại, như bộ thử của lõi đổi trong bảng.
    const state = JSON.parse(items.get("lilikan.sample"));
    for (const chapter of state.chapters) {
      const index = chapters.indexOf(chapter.chapter_id);
      if (index >= 0) chapter.kind_id = item.kinds[index];
    }
    items.set("lilikan.sample", JSON.stringify(state));
    app = open();
    const toFront = async (chapter_id, before_chapter_id) =>
      app.libChapterMove({ ...op(), ...place, chapter_id, before_chapter_id });
    // Dời về đúng chỗ cũ để cầu mẫu đánh số lại theo loại mới.
    await toFront(chapters[0], chapters[1]);

    const chapter_id = chapters[item.publish];
    if (item.archived)
      await app.vaultArchive({
        ...op(),
        object_id: chapter_id,
        undo_of_op_id: null,
      });
    const { target_id } = await app.pubTargetCreate({
      ...op(),
      story_id,
      name: "Blog",
    });
    const { publication_id } = await app.pubRecordAdd({
      ...op(),
      context_id,
      chapter_id,
      language_tag: "vi",
      target_id,
      revisions: [],
      published_utc_ms: Date.UTC(2026, 11, 1),
      tz_offset_min: 0,
      published_link: null,
    });
    const check = async () => {
      const { records } = await app.pubStoryProgressGet({ context_id });
      const row = records.find((r) => r.publication_id === publication_id);
      assert.equal(typeof row.recorded_utc_ms, "number");
      assert.deepEqual(
        Object.fromEntries(
          Object.entries(row).filter(([key]) => keys.includes(key)),
        ),
        item.record,
      );
    };
    await check();
    // Chương mới lên đầu làm mọi số của dãy chính tăng một; lần đăng giữ số cũ.
    await toFront(await create(), chapters[0]);
    await check();
  });
