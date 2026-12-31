// Cầu mẫu của `lib_shelf_list` sắp «Sửa gần nhất» và tính lần sửa cuối như lõi (phiếu P-E73): cùng tệp ca với bộ thử
// `edited_sort_matches_the_cases_shared_with_the_sample` của lõi.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

const KEY = "lilikan.sample";
const OPTIONS = { empty: true, failLibraryWith: null };
const cases = JSON.parse(
  await readFile(
    new URL(
      "../../../../docs/phat-trien/hop-dong/mau-ke/shelf_edited_sort.json",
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
  });
  ({ sampleCommands } = await server.ssrLoadModule(
    "/src/lib/bridge/sample-commands.ts",
  ));
});

after(() => server.close());

test("the sample shelf sorts by last edit like the core", async () => {
  const items = new Map();
  const storage = {
    getItem: (key) => items.get(key) ?? null,
    setItem: (key, value) => items.set(key, value),
    removeItem: (key) => items.delete(key),
  };
  const open = () => sampleCommands(storage, OPTIONS);
  // Đặt tên và mốc cố định vào phần đã lưu ngay sau mỗi lượt tạo: không phụ thuộc đồng hồ máy, và lượt tạo sau
  // không mở lại mục còn trống.
  const edit = (change) => {
    const state = JSON.parse(items.get(KEY));
    change(state);
    items.set(KEY, JSON.stringify(state));
  };
  const write = (doc_id, at) =>
    edit(({ docs }) => {
      docs[doc_id].updated_utc_ms = at;
      delete docs[doc_id].blank_history;
    });
  const op_id = () => crypto.randomUUID();

  for (const { title, updated, chapters, drafts } of cases.stories) {
    const { story_id } = await open().libStoryCreate({ op_id: op_id() });
    const { context_id } = await open().libStoryGet({ story_id });
    for (const at of chapters) {
      const { doc_id } = await open().libChapterCreate({
        op_id: op_id(),
        story_id,
        context_id: null,
        volume_id: null,
      });
      if (at !== null) write(doc_id, at);
    }
    for (const at of drafts) {
      const { doc_id } = await open().edDocCreate({
        op_id: op_id(),
        context_id,
        title: "Bản thảo",
        doc_kind: "prose",
        language_tag: "vi",
      });
      write(doc_id, at);
    }
    edit(({ stories }) => {
      const { story } = stories.find(
        (item) => item.story.story_id === story_id,
      );
      Object.assign(story, { title, updated_utc_ms: updated });
    });
  }

  const { stories } = await open().libShelfList({
    offset: 0,
    limit: 100,
    title_filter: null,
    sort: "edited_utc_ms",
  });
  assert.deepEqual(
    stories.map(({ title, chapter_count, last_edited }) => ({
      title,
      utc_ms: last_edited.utc_ms,
      chapter_no: last_edited.chapter?.chapter_no ?? null,
      chapter_count,
    })),
    cases.sorted,
  );
});
