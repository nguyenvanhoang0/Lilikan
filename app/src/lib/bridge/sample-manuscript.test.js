// Cầu mẫu nhập bản thảo khớp lõi thật (phiếu P-F66): cùng tệp mẫu với `the_sample_bridge_answers_like_the_core` ở
// `src-tauri/src/tests/file_import.rs`, cả bản xem trước lẫn phần đã ghi vào kho.
import assert from "node:assert/strict";
import { randomUUID } from "node:crypto";
import { readFileSync } from "node:fs";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

const cases = JSON.parse(
  readFileSync(
    new URL("../../../tests/fixtures/p-f66/file-import.json", import.meta.url),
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
    cacheDir: "node_modules/.cache/vite-sample-manuscript-test",
    optimizeDeps: { noDiscovery: true, include: [] },
    ssr: { optimizeDeps: { noDiscovery: true, include: [] } },
  });
  ({ sampleCommands } = await server.ssrLoadModule(
    "/src/lib/bridge/sample-commands.ts",
  ));
});
after(async () => {
  delete globalThis.lilikanSample;
  await server.close();
});

async function finished(commands, job_id) {
  for (;;) {
    const status = await commands.vaultJobStatus({ job_id });
    if (!["queued", "running"].includes(status.phase)) return status;
  }
}

function emptyVault(files) {
  const paths = Object.fromEntries(
    files.map(({ name, text }) => [`D:\\Nguồn\\${name}`, text]),
  );
  globalThis.lilikanSample = {
    faults: [],
    held: [],
    calls: [],
    manuscripts: paths,
  };
  const store = new Map();
  return {
    paths: Object.keys(paths),
    commands: sampleCommands(
      {
        getItem: (key) => store.get(key) ?? null,
        setItem: (key, value) => void store.set(key, value),
      },
      { empty: true, failLibraryWith: null },
    ),
  };
}

for (const item of cases)
  test(`the sample bridge answers like the core: ${item.name}`, async () => {
    const { commands, paths } = emptyVault(item.files);
    const { files, ...shown } = await commands.vaultFileImportPreview({
      op_id: randomUUID(),
      paths,
      split: item.split,
      drop_blank_paragraphs: item.drop_blank_paragraphs,
      skip_volumes: false,
      destination: item.destination,
    });
    // Cầu mẫu không có những thứ bộ đọc bỏ lại, như nhãn số.
    assert.deepEqual(shown, { ...item.preview, losses: [] });

    const op_id = randomUUID();
    await commands.vaultFileImport({
      op_id,
      files,
      split: shown.split,
      drop_blank_paragraphs: shown.drop_blank_paragraphs,
      skip_volumes: false,
      edits: item.edits,
      order: item.order,
      volume_titles: item.volume_titles,
      destination: item.destination,
    });
    const status = await finished(commands, op_id);
    assert.equal(status.phase, "done", JSON.stringify(status.error));
    const { story_id } = status.receipt;
    const book = await commands.libStoryGet({ story_id });
    const list = await commands.libChapterList({
      story_id,
      context_id: null,
      scope: "story",
      volume_id: null,
    });
    const at = (id) =>
      book.volumes.findIndex(({ volume_id }) => volume_id === id);
    assert.deepEqual(
      {
        story: book.story.title,
        volumes: book.volumes.map(({ title }) => title),
        chapters: list.chapters.map((chapter) => ({
          title: chapter.title,
          chapter_no: chapter.chapter_no,
          kind_id: chapter.kind_id,
          volume: chapter.volume_id === null ? null : at(chapter.volume_id),
        })),
        item_count: status.item_count,
      },
      item.written,
    );
  });
