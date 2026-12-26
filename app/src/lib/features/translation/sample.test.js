// Bộ thử luật nguồn và bề rộng khung của màn Đối chiếu bản dịch (phiếu P-B86).
import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

let server;
let layout;
let model;
let sample;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true },
    // Thư mục đệm riêng và không gom phụ thuộc: các bộ thử chạy song song tranh nhau đổi tên `deps_ssr` trên Windows.
    cacheDir: "node_modules/.cache/vite-translation-test",
    optimizeDeps: { noDiscovery: true, include: [] },
    ssr: { optimizeDeps: { noDiscovery: true, include: [] } },
  });
  const load = (name) =>
    server.ssrLoadModule(`/src/lib/features/translation/${name}.ts`);
  layout = await load("layout");
  model = await load("model");
  sample = await load("sample");
});

after(() => server.close());

const read = (state, versionId) =>
  sample
    .readComparison(state)
    .translations.find(({ version_id }) => version_id === versionId);

function translation(state, language, number) {
  return sample
    .readComparison(state)
    .translations.find(
      ({ languageTag, version_no }) =>
        languageTag === language && version_no === number,
    );
}

test("frame widths follow the tab layout of P-B63", () => {
  assert.deepEqual(layout.frameWidths(1287), { main: 743, side: 496 });
  assert.deepEqual(layout.frameWidths(947), { main: 560, side: 339 });
  assert.deepEqual(layout.frameWidths(928), { main: 560, side: 320 });
  assert.equal(layout.frameWidths(927), null);
});

test("languages match like the core: first subtag, any case", () => {
  assert.equal(model.sameLanguage("vi", "vi-VN"), true);
  assert.equal(model.sameLanguage("VI-vn", "vi"), true);
  assert.equal(model.sameLanguage("vi", "en"), false);
  assert.equal(model.sameLanguage("fi", "fil"), false);
});

test("status compares with the tip of the version that holds the source", () => {
  const state = sample.sampleState(true);
  assert.equal(translation(state, "en", 1).source.status, "current");
  assert.equal(translation(state, "en", 2).source.status, "needs_review");
  assert.equal(translation(state, "fr", 1).source.status, "source_missing");
  // Sửa v2 không chạm bản dịch từ v1.
  const edited = sample.editOriginal(state, 1);
  assert.equal(translation(edited, "en", 1).source.status, "current");
});

test("a review binds the current point and typing outdates it", () => {
  const state = sample.sampleState(true);
  const id = translation(state, "en", 2).version_id;
  const { original } = state;
  const marked = sample.markReviewed(state, id).state;
  assert.equal(read(marked, id).source.status, "current");
  assert.equal(read(marked, id).source.version.version_no, 2);
  assert.equal(model.canMarkReviewed(original, read(marked, id)), false);
  const typed = sample.editOriginal(sample.editOriginal(marked, 5), 6);
  assert.equal(read(typed, id).source.status, "needs_review");
  assert.equal(
    typed.original.versions.at(-1).revisions.length,
    original.versions.at(-1).revisions.length + 1,
  );
});

test("undo puts the previous source back, a missing one cannot return", () => {
  const state = sample.sampleState(true);
  const before = translation(state, "en", 2);
  const { state: marked, undo } = sample.markReviewed(state, before.version_id);
  const undone = undo(sample.editOriginal(marked, 5));
  assert.deepEqual(read(undone, before.version_id).source, before.source);
  const missing = translation(state, "fr", 1).version_id;
  assert.equal(sample.markReviewed(state, missing).undo, null);
});

test("linking moves the draft into the translations", () => {
  const state = sample.sampleState(false);
  const [draft] = state.drafts;
  const point = model.sourcePoints(state.original).at(-1);
  const linked = sample.linkDraft(
    state,
    draft.docId,
    point.revision.revisionId,
  );
  assert.equal(linked.state.drafts.includes(draft), false);
  assert.equal(
    read(linked.state, linked.versionId).source.status,
    "needs_review",
  );
});
