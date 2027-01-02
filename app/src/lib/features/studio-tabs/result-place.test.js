// Chỗ mở kết quả Tìm kiếm (phiếu P-F39, bảng «Chọn chỗ»), ở cỡ vùng khung của cửa sổ 1.100, 1.440 và 1.920 px.
import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

let server;
let m;
let placeResult;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true },
    // Thư mục đệm riêng, như `tabs.test.js`.
    cacheDir: "node_modules/.cache/vite-result-place-test",
    optimizeDeps: { noDiscovery: true, include: [] },
    ssr: { optimizeDeps: { noDiscovery: true, include: [] } },
  });
  m = await server.ssrLoadModule("/src/lib/features/studio-tabs/tabs.ts");
  ({ placeResult } = await server.ssrLoadModule(
    "/src/lib/features/studio-tabs/result-place.ts",
  ));
});

after(() => server.close());

const NARROW = { width: 860, height: 600 };
const WIDE = { width: 1200, height: 480 };
const WIDEST = { width: 1680, height: 900 };

const doc = (docId, more = {}) => ({
  docId,
  contextId: "ctx",
  title: docId,
  label: docId,
  role: "side",
  ...more,
});
const home = () => m.createDocWorkspace(doc("c80"));
const beside = (space, docId, layout = "col2", more = {}) => {
  const { tab } = m.findMain(space);
  return m.openFrame(
    m.setLayout(space, tab.id, layout),
    tab.id,
    doc(docId, more),
  );
};
const docs = (space) =>
  space.tabs.map(({ frames }) =>
    frames.map(({ docId, role }) => (role === "main" ? `*${docId}` : docId)),
  );
const editing = (space) =>
  m.findFrame(space, space.editFrameId)?.frame.docId ?? null;

// Bộ chuyển quyền tính lại trên không gian đã đổi, nên lượt thứ hai không được đổi gì về khung hay quyền.
function open(space, docId, size, { writing = "c80", ...more } = {}) {
  const result = doc(docId, more);
  const at = writing && doc(writing);
  const next = placeResult(space, at, result, size);
  const again = placeResult(next, at, result, size);
  assert.deepEqual(docs(again), docs(next));
  assert.equal(again.editFrameId, next.editFrameId);
  assert.equal(again.activeId, next.activeId);
  assert.ok(m.findHeld(next, result));
  return next;
}

test("row_1_without_a_frame_to_write_in_takes_the_main_frame", () => {
  for (const size of [NARROW, WIDE, WIDEST]) {
    const next = open(m.createWorkspace(), "c12", size, { writing: null });
    assert.deepEqual(docs(next), [["*c12"]]);
    assert.equal(editing(next), "c12");
  }
  const old = open(m.createWorkspace(), "c12", WIDE, {
    writing: null,
    oldRevision: "r1",
  });
  assert.deepEqual(docs(old), [["*c12"]]);
  assert.equal(old.editFrameId, null);
});

test("row_1b_an_old_revision_gets_its_own_frame_even_for_the_chapter_being_written", () => {
  const next = open(home(), "c80", WIDE, { oldRevision: "r1" });
  assert.deepEqual(docs(next), [["*c80", "c80"]]);
  assert.equal(editing(next), "c80");
  assert.equal(m.isWritable(next.tabs[0].frames[1]), false);
  // Khung mốc của P-E25 đang mở đúng mốc đó vẫn không được dùng lại: nó không tô được chỗ khớp.
  const snapshot = { revisionId: "r1", compareWith: null, name: "Bản 1" };
  const two = open(beside(home(), "c80", "col2", { snapshot }), "c80", WIDEST, {
    oldRevision: "r1",
  });
  assert.equal(two.tabs[0].frames.length, 3);
});

test("rows_2_and_3_go_to_the_frame_that_has_the_chapter", () => {
  for (const size of [NARROW, WIDE, WIDEST]) {
    assert.deepEqual(docs(open(home(), "c80", size)), [["*c80"]]);
    const other = m.openFrameInNewTab(home(), doc("c12"));
    const next = open(m.activateTab(other, other.tabs[0].id), "c12", size);
    assert.deepEqual(docs(next), [["*c80"], ["c12"]]);
    assert.equal(next.activeId, next.tabs[1].id);
    assert.equal(editing(next), "c80");
  }
});

test("row_4_reuses_the_frame_search_opened_until_it_takes_the_right_to_edit", () => {
  let space = home();
  for (const docId of ["c1", "c2", "c3", "c4", "c5"])
    space = open(space, docId, WIDEST);
  assert.deepEqual(docs(space), [["*c80", "c5"]]);
  // Cửa sổ vừa thu hẹp cũng vậy.
  assert.deepEqual(docs(open(space, "c6", NARROW)), [["*c80", "c6"]]);
  const taken = m.takeEdit(space, m.findDoc(space, "c5").frame.id);
  const next = open(taken, "c6", WIDEST, { writing: "c5" });
  assert.deepEqual(docs(next), [["*c80", "c5", "c6"]]);
  assert.equal(editing(next), "c5");
});

test("rows_5_6_and_6b_use_free_room", () => {
  const two = open(home(), "c12", WIDE);
  assert.deepEqual(docs(two), [["*c80", "c12"]]);
  assert.equal(two.tabs[0].layout, "col2");
  const three = open(beside(home(), "c3", "col3"), "c12", WIDEST);
  assert.deepEqual(docs(three), [["*c80", "c3", "c12"]]);
  assert.equal(three.tabs[0].layout, "col3");
  const grown = open(beside(home(), "c3"), "c12", WIDEST);
  assert.deepEqual(docs(grown), [["*c80", "c3", "c12"]]);
  assert.notEqual(grown.tabs[0].layout, "col2");
});

test("closing_the_result_gives_the_layout_back", () => {
  const close = (space, docId) =>
    m.closeFrame(space, m.findDoc(space, docId).frame.id);
  const layout = (space) => space.tabs[0].layout;
  const one = open(home(), "c12", WIDE);
  assert.equal(layout(one), "col2");
  assert.equal(layout(close(one, "c12")), "one");
  // Kết quả sau thay đúng khung đó thì đóng vẫn về một khung.
  assert.equal(layout(close(open(one, "c15", WIDE), "c15")), "one");
  // Tác giả đã đổi bố cục thì giữ; bố cục vốn có ô trống thì không đổi.
  const turned = m.setLayout(one, one.tabs[0].id, "row2");
  assert.equal(layout(close(turned, "c12")), "row2");
  const roomy = m.setLayout(home(), home().tabs[0].id, "col2");
  assert.equal(layout(close(open(roomy, "c12", WIDE), "c12")), "col2");
  // Từ hai khung lên ba thì về đúng hai.
  const three = open(beside(home(), "c7"), "c12", WIDEST);
  assert.equal(layout(close(three, "c12")), "col2");
});

test("row_7_replaces_the_newest_read_only_side_frame", () => {
  const next = open(beside(home(), "c3"), "c12", WIDE);
  assert.deepEqual(docs(next), [["*c80", "c12"]]);
  const full = beside(beside(home(), "c3"), "c4", "col3");
  assert.deepEqual(docs(open(full, "c12", WIDEST)), [["*c80", "c3", "c12"]]);
});

test("row_8_takes_the_main_frame_read_only", () => {
  const next = open(home(), "c12", NARROW);
  assert.deepEqual(docs(next), [["*c12"]]);
  assert.equal(next.editFrameId, null);
  // Lượt tìm sau vẫn coi c80 là Chương đang viết.
  assert.deepEqual(docs(open(next, "c13", NARROW)), [["*c13"]]);
  assert.deepEqual(docs(open(next, "c13", WIDE)), [["*c80", "c13"]]);
  // Khung phụ đang sửa: quyền sửa ở nguyên.
  const side = beside(home(), "c3");
  const edited = m.takeEdit(side, m.findDoc(side, "c3").frame.id);
  for (const size of [NARROW, WIDE]) {
    const placed = open(edited, "c12", size, { writing: "c3" });
    assert.deepEqual(docs(placed), [["*c12", "c3"]]);
    assert.equal(editing(placed), "c3");
  }
});

test("the_result_opens_in_the_tab_of_the_chapter_being_written", () => {
  const next = open(m.openTab(home()), "c12", WIDE);
  assert.deepEqual(docs(next), [["*c80", "c12"], []]);
  assert.equal(next.activeId, next.tabs[0].id);
});
