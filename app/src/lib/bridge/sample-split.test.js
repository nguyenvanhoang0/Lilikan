// Cầu mẫu của ba lệnh chia Chương (phiếu P-A99): cùng hình dạng, chỗ cắt và mã lỗi như lõi.
import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

const OPTIONS = { empty: false, failLibraryWith: null };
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

const paragraph = (id, ...content) => ({
  type: "paragraph",
  attrs: { id },
  content,
});
const text = (value, marks) => ({
  type: "text",
  text: value,
  ...(marks && { marks }),
});
const CONTENT = {
  type: "doc",
  content: [
    paragraph("a", text("Mưa lớn.")),
    paragraph("b", text("Hạnh "), text("chờ 𝄞 ghe.", [{ type: "bold" }])),
    { type: "sceneBreak" },
    paragraph("c", text("Ghe về.")),
  ],
};

async function opened() {
  const commands = sampleCommands(storage(), OPTIONS);
  const story_id = "00000000-0000-0000-0000-000000000010";
  const { context_id } = await commands.libStoryGet({ story_id });
  const list = async () =>
    (
      await commands.libChapterList({
        story_id,
        context_id: null,
        scope: "story",
        volume_id: null,
      })
    ).chapters;
  // Chương mẫu đầu tiên chưa có bài.
  const chapter = (await list()).find((item) => item.doc_id !== null);
  const target = { context_id, doc_id: chapter.doc_id };
  const open = (doc_id) =>
    commands.edDocOpen({
      context_id,
      doc_id,
      pane_id: "main",
      is_main_pane: true,
      workspace_key: null,
    });
  const { revision_id } = await open(chapter.doc_id);
  const saved = await commands.edDocSave({
    op_id: crypto.randomUUID(),
    ...target,
    pane_id: "main",
    expected_rev: revision_id,
    save_kind: "manual",
    content: CONTENT,
  });
  const point = {
    ...target,
    expected_rev: saved.revision_id,
    paragraph_id: "b",
    offset: 9,
  };
  return { commands, chapter, list, open, point, target };
}

const code = (promise) =>
  promise.then(
    () => "ok",
    (error) => error.code,
  );

test("splits the text at a scalar offset and returns it with one undo", async () => {
  const { commands, chapter, list, open, point, target } = await opened();
  const order = await list();
  const preview = await commands.libChapterSplitPreview(point);
  assert.equal(preview.chapter_id, chapter.chapter_id);
  assert.deepEqual([preview.first_words, preview.second_words], [4, 3]);
  const request = { op_id: crypto.randomUUID(), ...point };
  const res = await commands.libChapterSplit(request);
  assert.deepEqual(await commands.libChapterSplit(request), res);
  assert.equal(
    await code(commands.libChapterSplit({ ...request, offset: 1 })),
    "conflict.state",
  );
  const [first, second] = [
    (await open(res.first_doc_id)).content,
    (await open(res.second_doc_id)).content,
  ];
  assert.deepEqual(first.content[1].content, [
    text("Hạnh "),
    text("chờ ", [{ type: "bold" }]),
  ]);
  assert.deepEqual(second.content[0].content, [
    text("𝄞 ghe.", [{ type: "bold" }]),
  ]);
  assert.notEqual(second.content[0].attrs.id, "b");
  assert.deepEqual(second.content.slice(1), CONTENT.content.slice(2));
  const later = await list();
  const at = order.findIndex((item) => item.chapter_id === chapter.chapter_id);
  assert.equal(later[at + 1].chapter_id, request.op_id);
  assert.equal(later[at + 1].chapter_no, later[at].chapter_no + 1);
  assert.equal(later.length, order.length + 1);
  assert.deepEqual((await commands.verList(target)).before_splits, [
    {
      revision_id: point.expected_rev,
      chapter_id: request.op_id,
      is_archived: false,
    },
  ]);

  const undo = { op_id: crypto.randomUUID(), split_op_id: request.op_id };
  const undone = await commands.libChapterSplitUndo(undo);
  assert.deepEqual(await commands.libChapterSplitUndo(undo), undone);
  assert.deepEqual((await open(chapter.doc_id)).content, CONTENT);
  // Bộ mẫu gieo sẵn số khác luật đánh số của nó, nên chỉ so Chương và thứ tự.
  const shape = (chapters) =>
    chapters.map(({ chapter_id, doc_id, title }) => [
      chapter_id,
      doc_id,
      title,
    ]);
  assert.deepEqual(shape(await list()), shape(order));
  assert.deepEqual((await commands.verList(target)).before_splits, []);
});

test("rejects the same points with the same codes as the core", async () => {
  const { commands, point } = await opened();
  const split = (change) =>
    code(
      commands.libChapterSplit({
        op_id: crypto.randomUUID(),
        ...point,
        ...change,
      }),
    );
  assert.equal(
    await split({ expected_rev: crypto.randomUUID() }),
    "conflict.stale",
  );
  assert.equal(await split({ offset: 99 }), "input.invalid");
  assert.equal(await split({ paragraph_id: "a", offset: 0 }), "input.invalid");
  assert.equal(await split({ paragraph_id: "c", offset: 7 }), "input.invalid");
  assert.equal(await split({ doc_id: crypto.randomUUID() }), "notfound.object");
});

test("refuses a draft, which is not the main text of a chapter", async () => {
  const { commands, point, open } = await opened();
  const draft = await commands.edDocCreate({
    op_id: crypto.randomUUID(),
    context_id: point.context_id,
    volume_id: null,
    title: "",
    doc_kind: "prose",
    language_tag: "vi",
  });
  const { revision_id } = await open(draft.doc_id);
  const request = { ...point, doc_id: draft.doc_id, expected_rev: revision_id };
  for (const run of [
    () => commands.libChapterSplitPreview(request),
    () => commands.libChapterSplit({ op_id: crypto.randomUUID(), ...request }),
  ]) {
    await assert.rejects(run, (error) => {
      assert.equal(error.code, "input.invalid");
      assert.deepEqual(
        error.fields.map(({ field }) => field),
        ["doc_id"],
      );
      return true;
    });
  }
});

test("refuses to undo after typing in either half", async () => {
  const { commands, point, open } = await opened();
  const op_id = crypto.randomUUID();
  const res = await commands.libChapterSplit({ op_id, ...point });
  const second = await open(res.second_doc_id);
  await commands.edDocSave({
    op_id: crypto.randomUUID(),
    context_id: point.context_id,
    doc_id: res.second_doc_id,
    pane_id: "main",
    expected_rev: second.revision_id,
    save_kind: "manual",
    content: CONTENT,
  });
  assert.equal(
    await code(
      commands.libChapterSplitUndo({
        op_id: crypto.randomUUID(),
        split_op_id: op_id,
      }),
    ),
    "conflict.state",
  );
});
