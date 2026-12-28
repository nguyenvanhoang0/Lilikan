import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

const workspaceSql = new URL(
  "../../../../docs/phat-trien/sqlite/du_lieu_mau/workspace.sql",
  import.meta.url,
);
const schemaDir = new URL(
  "../../../../docs/phat-trien/sqlite/json/",
  import.meta.url,
);

function validateSchema(value, file, definition) {
  // Dùng cùng bộ kiểm JSON Schema với kiểm tra SQLite, không thêm gói Node.
  const result = spawnSync(
    process.platform === "win32" ? "python" : "python3",
    [
      "-c",
      `import json, sys
from jsonschema import Draft202012Validator
with open(sys.argv[1], encoding="utf-8") as file:
    schema = json.load(file)
if len(sys.argv) == 3:
    schema = schema["$defs"][sys.argv[2]]
Draft202012Validator(schema).validate(json.load(sys.stdin.buffer))`,
      fileURLToPath(new URL(file, schemaDir)),
      ...(definition ? [definition] : []),
    ],
    { input: JSON.stringify(value), encoding: "utf8" },
  );
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr || file);
}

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
  assert.deepEqual(
    await SAMPLE_LIBRARY.listChapters({
      kind: "story",
      story_id: emptyStory.story_id,
    }),
    [],
  );

  const details = await SAMPLE_LIBRARY.getStory(story.story_id);
  assert.equal(details.cover.asset_id, story.cover_asset_id);
  assert.match(details.cover.src, /wind-wharf\.png$/);
  assert.equal(details.review_queue[0].item_kind, "scene_missing_time");
  assert.equal(details.shared_refs[0].object_kind, "doc");
  assert.equal(details.shared_refs[0].object_id, draft.doc_id);
  assert.deepEqual(details.shared_refs[0].doc, draft);

  const [volume] = details.volumes;
  const [outside] = await SAMPLE_LIBRARY.listChapters({
    kind: "outside_volume",
    story_id: story.story_id,
  });
  const [inside] = await SAMPLE_LIBRARY.listChapters({
    kind: "volume",
    story_id: story.story_id,
    volume_id: volume.volume_id,
  });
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
    page: 1,
    page_size: 24,
    total_stories: 0,
    total_drafts: 0,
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
  const textKeyColumns = {
    cal_levels: new Set(["level_id", "parent_level_id"]),
    cal_namings: new Set(["naming_id", "level_id"]),
  };
  const checkIds = (record, table) => {
    for (const [name, value] of Object.entries(record)) {
      if (
        name.endsWith("_id") &&
        value !== null &&
        !textKeyColumns[table]?.has(name)
      ) {
        assert.match(value, uuid);
      }
    }
  };
  checkIds(workspace);
  for (const [table, rows] of Object.entries(workspace)) {
    if (!Array.isArray(rows)) continue;
    for (const row of rows) checkIds(row, table);
  }

  const sql = await readFile(workspaceSql, "utf8");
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

// Nghiệm thu P-D01 · D01-1: dùng dữ liệu chi tiết và giữ số Chương theo Truyện.
test("returns story metadata and chapter numbers in every scope", async () => {
  const { SAMPLE_LIBRARY } = samples;
  const [story, emptyStory] = workspace.stories;
  const [volume] = workspace.volumes;

  const details = await SAMPLE_LIBRARY.getStory(story.story_id);
  assert.equal(details.genre, "Đời thường");
  assert.equal(details.word_count, 24);
  assert.equal(details.chapter_count, 2);
  assert.equal(
    (await SAMPLE_LIBRARY.getStory(emptyStory.story_id)).word_count,
    0,
  );
  assert.equal(
    (await SAMPLE_LIBRARY.getStory(workspace.stories[2].story_id)).word_count,
    null,
  );

  const all = await SAMPLE_LIBRARY.listChapters({
    kind: "story",
    story_id: story.story_id,
  });
  assert.deepEqual(
    all.map(({ position_no, chapter_no }) => [position_no, chapter_no]),
    [
      [1, null],
      [2, 1],
    ],
  );
  const inVolume = await SAMPLE_LIBRARY.listChapters({
    kind: "volume",
    story_id: story.story_id,
    volume_id: volume.volume_id,
  });
  assert.deepEqual(inVolume, [all[1]]);
  const outside = await SAMPLE_LIBRARY.listChapters({
    kind: "outside_volume",
    story_id: story.story_id,
  });
  assert.deepEqual(outside, [all[0]]);
});

// Nghiệm thu P-D01 · D01-2: danh mục quy định cỡ mặc định, trang kế tiếp có dữ liệu.
test("paginates shelf stories at the configured default and a selected size", async () => {
  const { SAMPLE_LIBRARY } = samples;
  const catalog = await readFile(
    new URL(
      "../../../../docs/phat-trien/sqlite/danh_muc_ma.toml",
      import.meta.url,
    ),
    "utf8",
  );
  const defaultSize = Number(
    /^"lib\.page_size".*\bmac_dinh\s*=\s*(\d+)/mu.exec(catalog)?.[1],
  );
  assert.ok(Number.isSafeInteger(defaultSize) && defaultSize > 0);
  const first = await SAMPLE_LIBRARY.listShelf();
  const second = await SAMPLE_LIBRARY.listShelf({
    page: 2,
    page_size: defaultSize,
  });
  assert.equal(first.stories.length, defaultSize);
  assert.ok(second.stories.length > 0);
  assert.equal(first.total_stories, workspace.stories.length);
  assert.equal(second.total_stories, first.total_stories);
  const firstIds = new Set(first.stories.map(({ story_id }) => story_id));
  assert.ok(second.stories.every(({ story_id }) => !firstIds.has(story_id)));

  const smaller = await SAMPLE_LIBRARY.listShelf({ page: 2, page_size: 10 });
  assert.deepEqual(
    smaller.stories.map(({ story_id }) => story_id),
    workspace.stories.slice(10, 20).map(({ story_id }) => story_id),
  );

  const query = { page_size: 1, query: "BẾN GIÓ", sort: "title_desc" };
  const filteredFirst = await SAMPLE_LIBRARY.listShelf(query);
  const filteredSecond = await SAMPLE_LIBRARY.listShelf({ ...query, page: 2 });
  assert.equal(filteredFirst.total_stories, 2);
  assert.equal(filteredFirst.total_drafts, 1);
  assert.equal(
    filteredFirst.stories[0].story_id,
    workspace.stories[1].story_id,
  );
  assert.equal(filteredSecond.stories[0].title, "Bến Gió lúc triều lên");
  assert.deepEqual(filteredSecond.drafts, []);
});

// Nghiệm thu P-D01 · D01-3: Doc có revision nguồn và điểm Viết tiếp khi đã ghi.
test("opens the SQLite sample revision with a resume point", async () => {
  const { SAMPLE_STUDIO, READ_ONLY_SAMPLE_STUDIO } = samples;
  const [chapterDoc, draft] = workspace.docs;
  const doc = await SAMPLE_STUDIO.openDoc(chapterDoc.doc_id);
  assert.equal(doc.rev, "00000000-0000-0000-0000-000000000016");
  assert.equal(doc.read_only, false);
  const { doc_id, context_id, version_id, revision_id, scroll_ratio } =
    doc.resume_point;
  assert.deepEqual(
    { doc_id, context_id, version_id, revision_id, scroll_ratio },
    {
      doc_id: doc.doc_id,
      context_id: doc.context_id,
      version_id: "00000000-0000-0000-0000-000000000015",
      revision_id: doc.rev,
      scroll_ratio: 0.25,
    },
  );
  const readOnly = await READ_ONLY_SAMPLE_STUDIO.openDoc(chapterDoc.doc_id);
  assert.deepEqual(readOnly, { ...doc, read_only: true });
  assert.equal((await SAMPLE_STUDIO.openDoc(draft.doc_id)).resume_point, null);

  const sql = await readFile(workspaceSql, "utf8");
  const blobs = [
    doc.context_id,
    doc.doc_id,
    doc.resume_point.version_id,
    doc.rev,
  ].map((id) => `X'${id.replaceAll("-", "").toUpperCase()}'`);
  const [contextId, docId, versionId, revisionId] = blobs;
  assert.match(
    sql,
    new RegExp(
      `INSERT INTO doc_heads VALUES \\(${contextId}, ${docId}, ${versionId}, [01], ${revisionId},`,
      "u",
    ),
  );
});

// Nghiệm thu P-D01 · D01-3: vị trí Viết tiếp thuộc nội dung revision đang mở.
test("returns a schema-valid resume caret in the opened revision", async () => {
  const doc = await samples.SAMPLE_STUDIO.openDoc(workspace.docs[0].doc_id);
  const { caret } = doc.resume_point;
  validateSchema(caret, "chung.schema.json", "vi_tri_van_ban");

  const paragraphs = doc.content.content.filter(
    ({ type, attrs }) =>
      type === "paragraph" && attrs?.id === caret.paragraph_id,
  );
  assert.equal(paragraphs.length, 1);
  const [paragraph] = paragraphs;
  const text = paragraph.content.map((node) => node.text).join("");
  assert.equal(caret.offset, 6);
  assert.ok(caret.offset <= text.length);
  assert.match(text, /^Hạnh nghe/u);
});

// Nghiệm thu P-D01 · D01-3: kiểm cây nội dung từ kết quả adapter.
test("returns schema-valid content for each sample document", async () => {
  for (const { doc_id } of workspace.docs) {
    const doc = await samples.SAMPLE_STUDIO.openDoc(doc_id);
    validateSchema(doc.content, "noi_dung.schema.json");
  }
});
