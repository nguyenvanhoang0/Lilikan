// Nhãn tiến độ và cờ «đã sửa sau khi xác nhận» của cầu mẫu theo bản chính (phiếu P-K43), cùng ca với bộ thử của lõi ở
// `n2_library/tests/progress_batch.rs` và `m09_pub/tests/k43.rs`.
import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

let server;
let sampleCommands;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true },
    cacheDir: "node_modules/.cache/vite-sample-main-label-test",
    optimizeDeps: { noDiscovery: true, include: [] },
    ssr: { optimizeDeps: { noDiscovery: true, include: [] } },
  });
  ({ sampleCommands } = await server.ssrLoadModule(
    "/src/lib/bridge/sample-commands.ts",
  ));
});

after(() => server.close());

const op = () => crypto.randomUUID();

// Một Truyện có một Chương, kèm các việc ngắn trên Chương đó.
async function start() {
  const items = new Map();
  const commands = sampleCommands(
    {
      getItem: (key) => items.get(key) ?? null,
      setItem: (key, value) => items.set(key, value),
      removeItem: (key) => items.delete(key),
    },
    { empty: true, failLibraryWith: null },
  );
  const { story_id } = await commands.libStoryCreate({ op_id: op() });
  const { context_id } = await commands.libStoryGet({ story_id });
  const { chapter_id, doc_id } = await commands.libChapterCreate({
    op_id: op(),
    story_id,
    volume_id: null,
    title: null,
  });
  const target = { context_id, doc_id };
  const head = async () => ({
    op_id: op(),
    ...target,
    expected_rev: (await commands.verList(target)).working_revision_id,
  });
  const row = async () =>
    (await commands.libChapterStagesGet({ story_id, context_id })).chapters[0];
  return {
    commands,
    story_id,
    context_id,
    chapter_id,
    doc_id,
    row,
    write: async (text) =>
      (
        await commands.edDocSave({
          ...(await head()),
          pane_id: "main",
          save_kind: "auto",
          content: {
            type: "doc",
            content: [
              {
                type: "paragraph",
                attrs: { id: "p" },
                content: [{ type: "text", text }],
              },
            ],
          },
        })
      ).revision_id,
    split: async (source_revision_id = null) =>
      commands.verCreate({
        ...(await head()),
        source_revision_id,
        label: null,
      }),
    setMain: async (version_id) =>
      commands.verSetMain({ ...(await head()), version_id }),
    mainVersion: async () => (await commands.verList(target)).main_version_id,
    // Đặt «Đã biên tập» bằng lệnh nhiều Chương, trả bản mà nhãn gắn vào.
    label: async () => {
      await commands.libProgressConfirmMany({
        op_id: op(),
        context_id,
        chapter_ids: [chapter_id],
        stage_code: "edited",
      });
      return (await row()).stages.find((mark) => mark.stage_code === "edited")
        .revision_id;
    },
  };
}

test("case 1: both ways of labelling use the main version", async () => {
  const chapter = await start();
  const first = await chapter.write("Bản một");
  await chapter.setMain(await chapter.mainVersion());
  await chapter.split();
  await chapter.write("Viết lại ở v2");
  const { latest_revision_id } = await chapter.row();
  assert.equal(latest_revision_id, first);
  assert.equal(await chapter.label(), first);
});

test("cases 3, 5: an unwritten main version takes the save it came from", async () => {
  const chapter = await start();
  const first = await chapter.write("Bản một");
  await chapter.write("v1 viết tiếp");
  const v2 = await chapter.split(first);
  const v3 = await chapter.split(v2.revision_id);
  for (const { version_id } of [v2, v3]) {
    await chapter.setMain(version_id);
    assert.equal(await chapter.label(), first);
  }
  const written = await chapter.write("Viết ở v3");
  assert.equal((await chapter.row()).latest_revision_id, written);

  const blank = await start();
  await blank.setMain((await blank.split()).version_id);
  assert.equal((await blank.row()).latest_revision_id, null);
  await assert.rejects(blank.label(), { code: "conflict.state" });
});

test("case 8: the ready flag compares with the main version", async () => {
  const chapter = await start();
  const { commands, context_id, chapter_id, doc_id } = chapter;
  const revision_id = await chapter.write("Bản một");
  const v1 = await chapter.mainVersion();
  await chapter.setMain(v1);
  const { target_id } = await commands.pubTargetCreate({
    op_id: op(),
    story_id: chapter.story_id,
    name: "Blog",
  });
  const v2 = await chapter.split();
  await chapter.write("Viết ở v2");
  const publish = { context_id, chapter_id, target_id, language_tag: "vi" };
  await commands.pubRecordAdd({
    ...publish,
    op_id: op(),
    revisions: [{ doc_id, revision_id }],
    published_utc_ms: 0,
    tz_offset_min: 420,
  });
  await commands.pubReadinessConfirm({
    ...publish,
    op_id: op(),
    revision_id,
  });
  const flags = async () => {
    const page = await commands.pubStoryProgressGet({ context_id });
    const [pair] = page.chapter_targets;
    return [pair.edited_after_published, pair.edited_after_ready];
  };
  assert.deepEqual(await flags(), ["yes", "no"]);
  await chapter.setMain(v2.version_id);
  assert.deepEqual(await flags(), ["yes", "yes"]);
});
