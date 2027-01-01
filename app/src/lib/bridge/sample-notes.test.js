// Ghi chú của cầu mẫu khớp lõi thật (phiếu P-G01). Tệp mẫu do lõi trả, `src-tauri/src/tests/doc_notes.rs` đối chiếu mỗi
// lượt chạy với cùng chuỗi lệnh này.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

const core = JSON.parse(
  readFileSync(
    new URL("../../../tests/fixtures/p-g01/doc-notes.json", import.meta.url),
    "utf8",
  ),
);

let server;
let sampleCommands;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true, ws: false, watch: null },
    cacheDir: "node_modules/.cache/vite-sample-notes-test",
    optimizeDeps: { noDiscovery: true, include: [] },
    ssr: { optimizeDeps: { noDiscovery: true, include: [] } },
  });
  ({ sampleCommands } = await server.ssrLoadModule(
    "/src/lib/bridge/sample-commands.ts",
  ));
});

after(() => server.close());

const op = () => crypto.randomUUID();
const LAMP = "Qua đầu cầu, mùi dầu đèn còn vương.";
const BAMBOO = "Hạnh nghe tiếng tre gõ vào nhau, khô khốc.";
const content = (...paragraphs) => ({
  type: "doc",
  content: paragraphs.map(([id, text]) => ({
    type: "paragraph",
    attrs: { id },
    content: [{ type: "text", text }],
  })),
});
const place = (id, text, word) => ({
  kind: "range",
  start: { paragraph_id: id, offset: text.indexOf(word) },
  end: { paragraph_id: id, offset: text.indexOf(word) + word.length },
});
const whole = (paragraph_id) => ({ kind: "paragraph", paragraph_id });

// Thay mỗi UUID bằng số thứ tự theo lần gặp đầu và bỏ giờ, như bộ thử của lõi.
function stable(value, seen) {
  if (typeof value === "string" && /^[\da-f]{8}-[\da-f-]{27}$/.test(value)) {
    if (!seen.includes(value)) seen.push(value);
    return `00000000-0000-0000-0000-${String(seen.indexOf(value) + 1).padStart(12, "0")}`;
  }
  if (Array.isArray(value)) return value.map((item) => stable(item, seen));
  if (typeof value !== "object" || value === null) return value;
  return Object.fromEntries(
    // Lõi trả khóa theo thứ tự chữ, nên số thứ tự cũng phải cấp theo thứ tự đó.
    Object.entries(value)
      .sort(([a], [b]) => (a < b ? -1 : 1))
      .map(([key, item]) => [
        key,
        key.endsWith("_utc_ms") ? 0 : stable(item, seen),
      ]),
  );
}

const codeOf = (result) =>
  result.then(
    () => assert.fail("expected a refusal"),
    ({ code }) => code,
  );

test("the same commands give what the core returns", async () => {
  const store = new Map();
  const commands = sampleCommands(
    {
      getItem: (key) => store.get(key) ?? null,
      setItem: (key, value) => void store.set(key, value),
    },
    { empty: true, failLibraryWith: null },
  );
  const { story_id } = await commands.libStoryCreate({ op_id: op() });
  const { context_id } = await commands.libStoryGet({ story_id });
  const { doc_id } = await commands.libChapterCreate({
    op_id: op(),
    story_id,
    context_id,
    volume_id: null,
  });
  const doc = { context_id, doc_id };
  const open = () =>
    commands.edDocOpen({
      ...doc,
      pane_id: "main",
      is_main_pane: true,
      workspace_key: null,
      continue_writing: false,
    });
  const save = async (...paragraphs) =>
    (
      await commands.edDocSave({
        ...doc,
        op_id: op(),
        pane_id: "main",
        save_kind: "manual",
        expected_rev: (await open()).revision_id,
        content: content(...paragraphs),
      })
    ).revision_id;
  const add = async (revision_id, where, body) =>
    (
      await commands.edNoteAdd({
        op_id: op(),
        ...doc,
        revision_id,
        place: where,
        body,
      })
    ).note;
  const list = async () => (await commands.edNoteList(doc)).notes;

  let revision = await save(["p1", LAMP], ["p2", BAMBOO]);
  const range = await add(revision, place("p2", BAMBOO, "tiếng tre"), "một");
  const paragraph = await add(revision, whole("p1"), "hai");
  const plain = await add(revision, { kind: "doc" }, "ba");
  const fresh = await list();
  await save(["p2", "Hạnh lặng thinh."]);
  const edited = await list();
  revision = await save(["p2", "Hạnh lặng thinh."], ["p3", "Khói bay."]);
  const relinked = await commands.edNoteRelink({
    op_id: op(),
    note_id: paragraph.note_id,
    revision_id: revision,
    place: place("p3", "Khói bay.", "Khói"),
  });
  const remove = () =>
    commands.edNoteRemove({ op_id: op(), note_id: plain.note_id });
  const removed = await remove();
  const removed_again = await remove();
  const { anchor, ...row } = removed.note;
  const restored = await commands.edNoteRestore({
    op_id: op(),
    ...doc,
    ...row,
    anchor_id: anchor,
  });
  const errors = {
    blank: await codeOf(add(revision, whole("p2"), "  ")),
    no_paragraph: await codeOf(add(revision, whole("p9"), "x")),
    missing: await codeOf(
      commands.edNoteUpdate({ op_id: op(), note_id: op(), done: true }),
    ),
  };
  assert.deepEqual(
    stable(
      {
        range,
        fresh,
        edited,
        relinked,
        removed,
        removed_again,
        restored,
        errors,
      },
      [],
    ),
    core,
  );
});
