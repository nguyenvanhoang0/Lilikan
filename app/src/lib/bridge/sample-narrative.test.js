// Cầu mẫu của `tl_narrative_list` (phiếu P-E65): cùng số, thứ tự và nhóm như lõi.
import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

const STORY = "00000000-0000-0000-0000-000000000010";
const OPTIONS = { empty: false, failLibraryWith: null };
const CONTEXT = "00000000-0000-0000-0000-000000000011";
let server;
let sampleCommands;

function storage() {
  const items = new Map();
  return {
    getItem: (key) => items.get(key) ?? null,
    setItem: (key, value) => items.set(key, value),
    removeItem: (key) => items.delete(key),
  };
}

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

// Thay bài của Chương bằng các đoạn đã cho, trả ID bản vừa lưu.
async function save(commands, doc_id, ids) {
  const target = { context_id: CONTEXT, doc_id, pane_id: "pane" };
  const opened = await commands.edDocOpen({
    ...target,
    is_main_pane: true,
    workspace_key: null,
    continue_writing: false,
  });
  const saved = await commands.edDocSave({
    ...target,
    op_id: crypto.randomUUID(),
    expected_rev: opened.revision_id,
    save_kind: "manual",
    content: {
      type: "doc",
      content: ids.map((id) => ({
        type: "paragraph",
        attrs: { id },
        content: [{ type: "text", text: `Đoạn ${id}.` }],
      })),
    },
  });
  return saved.revision_id;
}

test("lists written scenes under their chapter and plans by volume", async () => {
  const commands = sampleCommands(storage(), OPTIONS);
  const { chapters } = await commands.libChapterList({
    story_id: STORY,
    context_id: null,
    scope: "story",
    volume_id: null,
  });
  const bare = await commands.tlNarrativeList({ story_id: STORY });
  assert.deepEqual(
    bare.chapters.map(({ chapter_id, number }) => [chapter_id, number]),
    chapters.map(({ chapter_id, chapter_no }) => [chapter_id, chapter_no]),
  );
  assert.ok(bare.enabled && bare.planned.length > 0);
  assert.ok(bare.chapters.every(({ scenes }) => scenes.length === 0));
  assert.ok(bare.planned.some(({ arc_ids }) => arc_ids.length > 0));

  const chapter = chapters.find(({ doc_id }) => doc_id);
  const revision_id = await save(commands, chapter.doc_id, ["a", "b", "c"]);
  // Tạo ngược thứ tự đoạn.
  for (const [title, paragraph_id] of [
    ["Sau", "c"],
    ["Trước", "a"],
  ])
    await commands.tlSceneCreateFromText({
      op_id: crypto.randomUUID(),
      context_id: CONTEXT,
      doc_id: chapter.doc_id,
      revision_id,
      start: { paragraph_id, offset: 0 },
      end: { paragraph_id, offset: 1 },
      timeline_name: "Mạch",
      fields: { title },
    });
  const list = async () => {
    const found = await commands.tlNarrativeList({ story_id: STORY });
    assert.deepEqual(found.planned, bare.planned);
    return found.chapters
      .find(({ chapter_id }) => chapter_id === chapter.chapter_id)
      .scenes.map((s) => [s.number, s.title, s.needs_reattach]);
  };
  const no = chapter.chapter_no;
  assert.deepEqual(await list(), [
    [`${no}.1`, "Trước", false],
    [`${no}.2`, "Sau", false],
  ]);
  // Đoạn của cảnh đầu bị xóa: cảnh xuống cuối Chương.
  await save(commands, chapter.doc_id, ["b", "c"]);
  assert.deepEqual(await list(), [
    [`${no}.1`, "Sau", false],
    [`${no}.2`, "Trước", true],
  ]);
});

// Nghiệm thu P-F26, cùng ca với `written_scenes_are_never_planned` ở lõi: bảng Timeline chỉ trả cảnh chưa có bản văn,
// và cột của Chương xếp cảnh theo đoạn như mạch kể.
test("keeps written scenes out of the plans and in paragraph order", async () => {
  const commands = sampleCommands(storage(), OPTIONS);
  const { timelines } = await commands.tlTimelineAllList({});
  const { timeline_id } = timelines.find(
    ({ context_id }) => context_id === CONTEXT,
  );
  const planned = async () => {
    const view = await commands.tlViewGet({ context_id: CONTEXT, timeline_id });
    return [
      ...view.volumes.flatMap(({ planned_scenes }) => planned_scenes),
      ...view.unallocated,
    ].map(({ scene_id }) => scene_id);
  };
  const before = await planned();
  const { chapters } = await commands.libChapterList({
    story_id: STORY,
    context_id: null,
    scope: "story",
    volume_id: null,
  });
  const { chapter_id, doc_id } = chapters.find((chapter) => chapter.doc_id);
  const revision_id = await save(commands, doc_id, ["a", "b", "c"]);
  for (const [title, paragraph_id] of [
    ["Sau", "c"],
    ["Mất", "a"],
    ["Trước", "b"],
  ])
    await commands.tlSceneCreateFromText({
      op_id: crypto.randomUUID(),
      context_id: CONTEXT,
      doc_id,
      revision_id,
      start: { paragraph_id, offset: 0 },
      end: { paragraph_id, offset: 1 },
      timeline_name: "Mạch",
      fields: { title },
    });
  await save(commands, doc_id, ["b", "c"]);

  assert.deepEqual(await planned(), before);
  const column = await commands.tlChapterScenesGet({
    context_id: CONTEXT,
    chapter_id,
  });
  const narrative = await commands.tlNarrativeList({ story_id: STORY });
  const titles = column.scenes.map(({ title }) => title);
  assert.deepEqual(titles, ["Trước", "Sau", "Mất"]);
  assert.deepEqual(
    narrative.chapters
      .find((chapter) => chapter.chapter_id === chapter_id)
      .scenes.map(({ title }) => title),
    titles,
  );
});

test("still lists everything when the timeline is off", async () => {
  const on = await sampleCommands(storage(), OPTIONS).tlNarrativeList({
    story_id: STORY,
  });
  const off = await sampleCommands(storage(), {
    ...OPTIONS,
    timelineOff: true,
  }).tlNarrativeList({ story_id: STORY });
  assert.deepEqual(off, { ...on, enabled: false });
});

test("refuses a missing story", async () => {
  await assert.rejects(
    sampleCommands(storage(), OPTIONS).tlNarrativeList({ story_id: "missing" }),
    ({ code }) => code === "notfound.object",
  );
});
