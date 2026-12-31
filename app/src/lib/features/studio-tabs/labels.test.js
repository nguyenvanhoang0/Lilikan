// Bộ thử nhãn và chỗ của tab trên dải (phiếu P-B63; L3 mục 6).
import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

let server;
let m;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true },
    // Thư mục đệm riêng và không gom phụ thuộc: các bộ thử chạy song song tranh nhau đổi tên `deps_ssr` trên Windows.
    cacheDir: "node_modules/.cache/vite-studio-labels-test",
    optimizeDeps: { noDiscovery: true, include: [] },
    ssr: { optimizeDeps: { noDiscovery: true, include: [] } },
  });
  m = await server.ssrLoadModule("/src/lib/features/studio-tabs/labels.ts");
});

after(() => server.close());

test("short_label_stays_whole_and_long_label_keeps_tail", () => {
  assert.deepEqual(m.splitLabel("Cầu Bến Gió"), ["Cầu Bến Gió", ""]);
  assert.deepEqual(m.splitLabel("Bên kia mùa nước lớn"), [
    "Bên kia mùa nư",
    "ớc lớn",
  ]);
});

test("split_never_breaks_combining_marks", () => {
  const label = "Bên kia mùa nước lớn".normalize("NFD");
  const [head, tail] = m.splitLabel(label);
  assert.equal(head + tail, label);
  assert.equal(tail.normalize("NFC"), "ớc lớn");
});

test("snapshot_name_is_kept_apart_from_the_document", () => {
  assert.deepEqual(
    m.splitSnapshot("Chương 1 · Cầu · v1 · 29/12 22:16:40", {
      name: "v1 · 29/12 22:16:40",
    }),
    ["Chương 1 · Cầu", " · v1 · 29/12 22:16:40", ""],
  );
  // Tên tác giả gõ là phần riêng, để đầu khung cắt được mà số bản vẫn còn.
  assert.deepEqual(
    m.splitSnapshot("Chương 1 · v2 · Bản gửi · lần hai", {
      name: "v2 · Bản gửi · lần hai",
      note: "Bản gửi · lần hai",
    }),
    ["Chương 1", " · v2", " · Bản gửi · lần hai"],
  );
  assert.deepEqual(m.splitSnapshot("Chương 1 · v2", { name: "v2", note: "" }), [
    "Chương 1",
    " · v2",
    "",
  ]);
  // Khung bài thường, và lúc tên tài liệu chưa đọc xong.
  assert.deepEqual(m.splitSnapshot("Chương 1 · v1", undefined), [
    "Chương 1 · v1",
    "",
    "",
  ]);
  assert.deepEqual(m.splitSnapshot("v1 · 22:16", { name: "v1 · 22:16" }), [
    "v1 · 22:16",
    "",
    "",
  ]);
});

test("active_tab_is_always_visible", () => {
  assert.deepEqual(m.visibleTabs(3, 2, 5), [0, 1, 2]);
  assert.deepEqual(m.visibleTabs(12, 1, 4), [0, 1, 2, 3]);
  assert.deepEqual(m.visibleTabs(12, 9, 4), [0, 1, 2, 9]);
  assert.deepEqual(m.visibleTabs(12, 9, 0), [9]);
});
