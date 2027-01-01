// Cầu mẫu của `ed_resume_get` khi chỗ đang viết đã vào Lưu trữ (phiếu P-F20): so với cùng tệp mẫu mà bộ thử IPC của
// lõi thật đã khớp (`src-tauri/src/tests/resume_archive.rs`).
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

const SAMPLES = JSON.parse(
  readFileSync(
    new URL(
      "../../../../docs/phat-trien/hop-dong/mau-viet-tiep/resume-archive.json",
      import.meta.url,
    ),
    "utf8",
  ),
);
const SPACE = { workspace_key: "main", scope: { kind: "space" } };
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

async function setup() {
  const items = new Map();
  const commands = sampleCommands(
    {
      getItem: (key) => items.get(key) ?? null,
      setItem: (key, value) => items.set(key, value),
      removeItem: (key) => items.delete(key),
    },
    { empty: true, failLibraryWith: null },
  );
  const op_id = () => crypto.randomUUID();
  const { story_id } = await commands.libStoryCreate({ op_id: op_id() });
  const { context_id } = await commands.libStoryGet({ story_id });
  // Mở ở khung chính rồi đặt điểm của không gian vào đó.
  async function resumeAt(doc_id) {
    const target = { context_id, doc_id };
    const opened = await commands.edDocOpen({
      ...target,
      pane_id: "pane",
      is_main_pane: true,
      workspace_key: "main",
      continue_writing: false,
    });
    await commands.edResumeSet({
      op_id: op_id(),
      ...SPACE,
      point: {
        target,
        version_id: opened.version_id,
        revision_id: opened.revision_id,
        caret: null,
        scroll_ratio: null,
      },
    });
    return target;
  }
  const chapter = (volume_id) =>
    commands.libChapterCreate({
      op_id: op_id(),
      story_id,
      context_id: null,
      volume_id,
    });
  return { commands, op_id, story_id, context_id, resumeAt, chapter };
}

const matches = (found, name, id) =>
  assert.deepEqual(
    JSON.parse(JSON.stringify(found).replaceAll(id, "<item>")),
    SAMPLES[name],
  );

test("an archived chapter answers like the core, and comes back with its point", async () => {
  const { commands, op_id, resumeAt, chapter } = await setup();
  const { chapter_id, doc_id } = await chapter(null);
  const target = await resumeAt(doc_id);
  await commands.vaultArchive({
    op_id: op_id(),
    object_id: chapter_id,
    undo_of_op_id: null,
  });
  matches(await commands.edResumeGet(SPACE), "chapter", chapter_id);
  await commands.vaultRestore({
    op_id: op_id(),
    object_id: chapter_id,
    outside_volume: false,
  });
  const back = await commands.edResumeGet(SPACE);
  assert.deepEqual(back.point.target, target);
  assert.equal(back.lost_archive_item, null);
});

test("an archived document cannot be reopened nor take the point, like the core", async () => {
  const { commands, op_id, context_id, resumeAt, chapter } = await setup();
  const { chapter_id, doc_id } = await chapter(null);
  const target = await resumeAt(doc_id);
  const open = (workspace_key) =>
    commands.edDocOpen({
      ...target,
      pane_id: "pane",
      is_main_pane: true,
      workspace_key,
      continue_writing: false,
    });
  const { version_id, revision_id } = await open("main");
  const setPoint = (scope) =>
    commands.edResumeSet({
      op_id: op_id(),
      workspace_key: "main",
      scope,
      point: {
        target,
        version_id,
        revision_id,
        caret: null,
        scroll_ratio: null,
      },
    });
  const scopes = [{ kind: "space" }, { kind: "doc", target }];
  await commands.vaultArchive({
    op_id: op_id(),
    object_id: chapter_id,
    undo_of_op_id: null,
  });
  const refused = SAMPLES.chapter.reason;
  await assert.rejects(open("main"), refused);
  for (const scope of scopes) await assert.rejects(setPoint(scope), refused);
  // Không gửi không gian thì vẫn đọc được, như lõi.
  assert.equal((await open(null)).revision_id, revision_id);

  await commands.vaultRestore({
    op_id: op_id(),
    object_id: chapter_id,
    outside_volume: false,
  });
  assert.equal((await open("main")).revision_id, revision_id);
  for (const scope of scopes)
    assert.deepEqual((await setPoint(scope)).point.target, target);

  const draft = await commands.edDocCreate({
    op_id: op_id(),
    context_id,
    volume_id: null,
    title: "Cửa sông",
    doc_kind: "prose",
    language_tag: "vi",
  });
  await commands.vaultArchive({
    op_id: op_id(),
    object_id: draft.doc_id,
    undo_of_op_id: null,
  });
  await assert.rejects(resumeAt(draft.doc_id), refused);
});

test("an archived volume and an archived draft answer like the core", async () => {
  const { commands, op_id, story_id, context_id, resumeAt, chapter } =
    await setup();
  const { volume_id } = await commands.libVolumeCreate({
    op_id: op_id(),
    story_id,
  });
  await resumeAt((await chapter(volume_id)).doc_id);
  await commands.libVolumeDelete({
    op_id: op_id(),
    story_id,
    volume_id,
    context_id: null,
    mode: "archive",
  });
  matches(await commands.edResumeGet(SPACE), "volume", volume_id);

  const { doc_id } = await commands.edDocCreate({
    op_id: op_id(),
    context_id,
    volume_id: null,
    title: "Cửa sông",
    doc_kind: "prose",
    language_tag: "vi",
  });
  await resumeAt(doc_id);
  await commands.vaultArchive({
    op_id: op_id(),
    object_id: doc_id,
    undo_of_op_id: null,
  });
  matches(await commands.edResumeGet(SPACE), "doc", doc_id);
});
