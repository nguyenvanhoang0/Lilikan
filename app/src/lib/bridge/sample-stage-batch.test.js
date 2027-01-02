// Cầu mẫu đặt nhãn nhiều Chương và báo «đã sửa» theo cùng luật với lõi (phiếu P-G61; ca của lõi ở
// `n2_library/tests/progress_batch.rs` và `m09_pub/tests/g61.rs`).
import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

let server;
let batch;
let structure;
let sampleCommands;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true },
    cacheDir: "node_modules/.cache/vite-sample-stage-batch-test",
    optimizeDeps: { noDiscovery: true, include: [] },
    ssr: { optimizeDeps: { noDiscovery: true, include: [] } },
  });
  batch = await server.ssrLoadModule("/src/lib/bridge/sample-stage-batch.ts");
  structure = await server.ssrLoadModule("/src/lib/bridge/sample-structure.ts");
  ({ sampleCommands } = await server.ssrLoadModule(
    "/src/lib/bridge/sample-commands.ts",
  ));
});

after(() => server.close());

const request = (chapter_ids, stage_code) => ({ chapter_ids, stage_code });
const label = (marks, id, chapter_id, stage_code, batchId) =>
  structure.confirmMark(
    marks,
    { op_id: id, context_id: "x", chapter_id, language_tag: "vi", stage_code },
    null,
    batchId,
  );

test("a batch names the chapters that cannot take the label", () => {
  const chapters = {
    a: { title: "A", archived: false, written: true },
    b: { title: "B", archived: false, written: false },
    c: { title: "C", archived: true, written: true },
  };
  const reasons = (stage) =>
    batch
      .blockedChapters(
        request(["a", "b", "c", "d"], stage),
        (id) => chapters[id],
      )
      .map((item) => [item.chapter_id, item.reason]);
  const gone = [
    ["c", "archived"],
    ["d", "missing"],
  ];
  assert.deepEqual(reasons("edited"), [["b", "empty"], ...gone]);
  assert.deepEqual(reasons("writing"), gone);
});

test("a batch rejects lists and labels outside the contract", () => {
  const ids = Array.from({ length: 301 }, (_, index) => String(index));
  assert.equal(batch.wrongBatchField(request(["a"], "ready")), "stage_code");
  for (const list of [[], ["a", "a"], ids])
    assert.equal(batch.wrongBatchField(request(list, "edited")), "chapter_ids");
  assert.equal(batch.wrongBatchField(request(ids.slice(1), "edited")), null);
});

test("undoing a batch returns the old labels unless a newer one stands", () => {
  const marks = [];
  label(marks, "old", "a", "edited");
  const before = structure.marksOf(marks, "a");
  label(marks, "one", "a", "edited", "op");
  label(marks, "two", "b", "edited", "op");
  const rows = marks.filter((mark) => mark.batch_id === "op");
  label(marks, "later", "b", "writing");
  assert.deepEqual(batch.newerStages(marks, rows), [
    { field: "b", reason_key: "newer_stage" },
  ]);
  structure.undoMark(marks, "later");
  assert.deepEqual(batch.newerStages(marks, rows), []);
  batch.undoBatch(marks, rows);
  assert.deepEqual(structure.marksOf(marks, "a"), before);
  assert.deepEqual(structure.marksOf(marks, "b"), []);
});

// P-C50, hàng 11: như lõi, nhãn đặt sau đã thu hồi thì không chặn; nhãn còn hiệu lực thì chặn, dù nhãn thay trực tiếp
// đã bị thay tiếp.
test("a revoked newer label does not block the batch", () => {
  const marks = [];
  label(marks, "one", "a", "edited", "op");
  const rows = marks.filter((mark) => mark.batch_id === "op");
  label(marks, "second", "a", "edited");
  label(marks, "third", "a", "edited");
  const blocked = [{ field: "a", reason_key: "newer_stage" }];
  assert.deepEqual(batch.newerStages(marks, rows), blocked);
  const third = marks.find((mark) => mark.progress_id === "third");
  third.revoked_utc_ms = third.confirmed_utc_ms + 100;
  assert.deepEqual(batch.newerStages(marks, rows), []);
  label(marks, "other", "a", "writing");
  assert.deepEqual(batch.newerStages(marks, rows), blocked);
});

test("each target compares with its own latest publication", () => {
  const record = (target_id, revision_id, record_kind = "publish") => ({
    chapter_id: "a",
    target_id,
    revision_id,
    record_kind,
  });
  const page = {
    targets: ["site", "mail", "gone", "bare"].map((target_id) => ({
      target_id,
    })),
    records: [
      record("site", "r1"),
      record("site", "r2"),
      record("mail", "r1"),
      record("gone", "r1"),
      record("gone", null, "unpublish"),
      record("bare", null),
    ],
    readiness: [],
    untargeted: [{ chapter_id: "a", stage: "ready", revision_id: "r1" }],
  };
  const compare = (_, revision) => (revision === "r2" ? "no" : "yes");
  assert.deepEqual(
    batch
      .chapterTargets(page, ["a", "b"], compare, (_, revision) => ({
        ready_version_no: Number(revision.slice(1)),
      }))
      .map((row) => [
        row.target_id,
        row.edited_after_published,
        row.edited_after_ready,
        row.ready_version_no,
      ]),
    [
      ["site", "no", "no", undefined],
      ["mail", "yes", "no", undefined],
      ["bare", "unknown", "no", undefined],
      [null, "no", "yes", 1],
    ],
  );
});

test("the three commands label, refuse and undo like the core", async () => {
  const items = new Map();
  const commands = sampleCommands(
    {
      getItem: (key) => items.get(key) ?? null,
      setItem: (key, value) => items.set(key, value),
      removeItem: (key) => items.delete(key),
    },
    { empty: false, failLibraryWith: null },
  );
  const op = () => crypto.randomUUID();
  const { story_id } = await commands.libStoryCreate({ op_id: op() });
  const { context_id } = await commands.libStoryGet({ story_id });
  const { chapter_id, doc_id } = await commands.libChapterCreate({
    op_id: op(),
    story_id,
    context_id,
    volume_id: null,
  });
  const stages = async () =>
    (await commands.libChapterStagesGet({ story_id, context_id })).chapters[0]
      .stages;
  const req = { op_id: op(), context_id, chapter_ids: [chapter_id] };
  const edited = { ...req, stage_code: "edited" };
  const { blocked } = await commands.libProgressConfirmManyPreview(edited);
  assert.deepEqual(
    blocked.map((item) => item.reason),
    ["empty"],
  );
  await assert.rejects(commands.libProgressConfirmMany(edited), {
    code: "conflict.state",
    fields: [{ field: chapter_id, reason_key: "empty" }],
  });
  const planned = { ...req, stage_code: "planned" };
  for (let turn = 0; turn < 2; turn += 1)
    assert.deepEqual(await commands.libProgressConfirmMany(planned), {
      batch_id: req.op_id,
    });
  assert.equal((await stages())[0].stage_code, "planned");
  await assert.rejects(
    commands.libProgressConfirmMany({ ...req, stage_code: "writing" }),
    { code: "conflict.state" },
  );
  for (let turn = 0; turn < 2; turn += 1)
    await commands.libProgressConfirmManyUndo({ target_op_id: req.op_id });
  assert.deepEqual(await stages(), []);
  await assert.rejects(
    commands.libProgressConfirmManyUndo({ target_op_id: op() }),
    { code: "notfound.object" },
  );
  const page = await commands.pubStoryProgressGet({ context_id });
  assert.deepEqual(page.chapter_targets, []);

  // P-C50, hàng 11: bản đã xác nhận sẵn sàng trả giờ lưu, số và tên phiên bản.
  const target = { context_id, doc_id };
  const { revision_id } = await commands.edDocOpen({
    ...target,
    pane_id: "main",
    is_main_pane: true,
    workspace_key: "main",
  });
  const { target_id } = await commands.pubTargetCreate({
    op_id: op(),
    story_id,
    name: "Trang truyện",
  });
  const ready = async () => {
    await commands.pubReadinessConfirm({
      op_id: op(),
      context_id,
      chapter_id,
      target_id,
      doc_id,
      revision_id,
      language_tag: "vi",
    });
    const { chapter_targets } = await commands.pubStoryProgressGet({
      context_id,
    });
    assert.equal(chapter_targets.length, 1);
    return chapter_targets[0];
  };
  const first = await ready();
  assert.equal(first.ready_version_no, 1);
  assert.equal(typeof first.ready_saved_utc_ms, "number");
  assert.equal("ready_version_label" in first, false);
  const { versions } = await commands.verList(target);
  await commands.verRename({
    op_id: op(),
    ...target,
    version_id: versions[0].version_id,
    expected_label: null,
    label: "Bản gửi chị Lam",
  });
  assert.equal((await ready()).ready_version_label, "Bản gửi chị Lam");
});
