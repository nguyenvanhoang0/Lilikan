import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

let server;
let samples;
let workspace;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../../", import.meta.url)),
    configFile: false,
    server: { middlewareMode: true, hmr: false, watch: null },
  });
  samples = await server.ssrLoadModule("/src/lib/samples/index.ts");
  ({ SAMPLE_WORKSPACE: workspace } = await server.ssrLoadModule(
    "/src/lib/samples/workspace.ts",
  ));
});

after(async () => {
  await server?.close();
});

// Nghiệm thu P-D01: dữ liệu §5 dùng được qua ca đọc Thư viện và Studio.
test("exposes draft, chapter, asset, shared reference and missing data fixtures", async () => {
  const { SAMPLE_LIBRARY, SAMPLE_STUDIO } = samples;
  const shelf = await SAMPLE_LIBRARY.listShelf();
  const [story, emptyStory] = shelf.stories;
  const [draft] = shelf.drafts;

  assert.equal(shelf.library_id, workspace.library_id);
  assert.ok(emptyStory.title.length > story.title.length);
  assert.notEqual(emptyStory.title, emptyStory.title.normalize("NFC"));
  assert.equal(emptyStory.cover, null);
  assert.deepEqual(await SAMPLE_LIBRARY.listChapters(emptyStory.story_id), []);

  const details = await SAMPLE_LIBRARY.getStory(story.story_id);
  assert.equal(details.cover.asset_id, story.cover_asset_id);
  assert.match(details.cover.src, /wind-wharf\.png$/);
  assert.equal(details.review_queue[0].item_kind, "scene_missing_time");
  assert.equal(details.shared_refs[0].object_kind, "doc");
  assert.equal(details.shared_refs[0].object_id, draft.doc_id);
  assert.deepEqual(details.shared_refs[0].doc, draft);

  const [volume] = details.volumes;
  const [outside] = await SAMPLE_LIBRARY.listChapters(story.story_id, null);
  const [inside] = await SAMPLE_LIBRARY.listChapters(
    story.story_id,
    volume.volume_id,
  );
  assert.equal(outside.volume_id, null);
  assert.equal(outside.doc_id, null);
  assert.equal(inside.volume_id, volume.volume_id);
  assert.equal(details.chapter_count, 2);

  const chapterDoc = await SAMPLE_STUDIO.openDoc(inside.doc_id);
  const text = chapterDoc.content.content.map(
    (paragraph) => paragraph.content[0].text,
  );
  assert.equal(chapterDoc.content.type, "doc");
  assert.equal(chapterDoc.read_only, false);
  assert.match(text[0], /Bến Gió/);
  assert.match(text[1], /Wind Wharf/);
  const independent = await SAMPLE_STUDIO.openDoc(draft.doc_id);
  assert.equal(independent.context_id, workspace.library_context_id);
});

// Nghiệm thu P-D01: các nguồn mẫu cho trạng thái rỗng, chỉ đọc, lỗi lưu và khóa.
test("provides empty and read-only variants and errors with the AppError shape", async () => {
  const {
    EMPTY_SAMPLE_LIBRARY,
    READ_ONLY_SAMPLE_STUDIO,
    SAMPLE_SAVE_ERROR,
    SAMPLE_EDIT_RIGHTS_ERROR,
  } = samples;
  const [doc] = workspace.docs;

  assert.deepEqual(await EMPTY_SAMPLE_LIBRARY.listShelf(), {
    library_id: workspace.library_id,
    stories: [],
    drafts: [],
  });
  assert.equal(
    (await READ_ONLY_SAMPLE_STUDIO.openDoc(doc.doc_id)).read_only,
    true,
  );
  await assert.rejects(READ_ONLY_SAMPLE_STUDIO.openDoc(workspace.library_id), {
    code: "notfound.object",
  });
  assert.deepEqual(SAMPLE_SAVE_ERROR, {
    code: "db.disk_full",
    retry: true,
    detail: null,
    fields: null,
  });
  assert.deepEqual(SAMPLE_EDIT_RIGHTS_ERROR, {
    code: "conflict.edit_rights",
    retry: false,
    detail: null,
    fields: null,
  });
});

// Nghiệm thu P-D01: UUID chính tắc và giữ ID, tên của đối tượng chung với mẫu SQLite.
test("uses lowercase UUIDs and reuses names and IDs from the SQLite fixtures", async () => {
  const uuid =
    /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/u;
  const checkIds = (record) => {
    for (const [name, value] of Object.entries(record)) {
      if (name.endsWith("_id") && value !== null) assert.match(value, uuid);
    }
  };
  checkIds(workspace);
  for (const rows of Object.values(workspace).filter(Array.isArray)) {
    for (const row of rows) checkIds(row);
  }

  const sql = await readFile(
    new URL(
      "../../../../docs/phat-trien/sqlite/du_lieu_mau/workspace.sql",
      import.meta.url,
    ),
    "utf8",
  );
  for (const [table, id, title] of [
    ["scopes", workspace.library_id, "library"],
    ["contexts", workspace.library_context_id, "library"],
    ["stories", workspace.stories[0].story_id, workspace.stories[0].title],
    ["contexts", workspace.stories[0].context_id, "Nhánh chính"],
    ["volumes", workspace.volumes[0].volume_id, workspace.volumes[0].title],
    ["chapters", workspace.chapters[1].chapter_id, workspace.chapters[1].title],
    ["docs", workspace.docs[0].doc_id, workspace.docs[0].title],
    [
      "asset_items",
      workspace.asset_items[0].asset_id,
      workspace.asset_items[0].display_name,
    ],
    [
      "review_queue",
      workspace.review_queue[0].item_id,
      workspace.review_queue[0].item_kind,
    ],
    ["tl_scenes", workspace.review_queue[0].target_id, "Đêm trước khi đi"],
  ]) {
    const blob = `X'${id.replaceAll("-", "").toUpperCase()}'`;
    const inserts = sql.matchAll(
      new RegExp(`INSERT INTO ${table}\\b[^;]+;`, "gu"),
    );
    assert.ok(
      Array.from(inserts).some(
        ([insert]) => insert.includes(blob) && insert.includes(`'${title}'`),
      ),
      table,
    );
  }
});
