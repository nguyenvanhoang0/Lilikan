// Bộ thử dạng lưu và bộ ghi bố cục Soạn thảo (phiếu P-E68).
import assert from "node:assert/strict";
import { after, before, mock, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

let server;
let tabs;
let saved;
let LayoutKeeper;
let delay;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true },
    cacheDir: "node_modules/.cache/vite-saved-layout-test",
    optimizeDeps: { noDiscovery: true, include: [] },
    ssr: { optimizeDeps: { noDiscovery: true, include: [] } },
  });
  const load = (path) => server.ssrLoadModule(path);
  tabs = await load("/src/lib/features/studio-tabs/tabs.ts");
  saved = await load("/src/lib/features/studio-tabs/saved-layout.ts");
  ({ LayoutKeeper } = await load("/src/lib/workspace/layout-keeper.ts"));
  delay = (await load("/src/lib/types/gen/params.ts")).PARAMS.luu
    .bo_cuc_gop_ghi;
});

after(() => server.close());

const known = { tab: (id) => id === "timeline", frame: (id) => id === "wiki" };
const doc = (docId) => ({
  docId,
  contextId: "ctx",
  title: `Tên ${docId}`,
  label: `Chương · ${docId}`,
  role: "side",
});
const frameOf = (space, docId) => tabs.findDoc(space, docId)?.frame;
const read = (text) => saved.readLayout(text, known);
const write = (space, reading = new Map()) =>
  saved.writeLayout({ space, reading });

// Ca ở Mục tiêu: ba tab, tab giữa hai khung, bản chính c12 cạnh c3; `editing` giữ quyền sửa.
function workspace(editing = "c12") {
  let space = tabs.createDocWorkspace(doc("c12"));
  space = tabs.setLayout(space, space.activeId, "col2");
  space = tabs.openFrame(space, space.activeId, doc("c3"));
  const writing = space.activeId;
  space = tabs.openFrameInNewTab(space, doc("c7"));
  space = tabs.openView(space, "timeline", "s1");
  space = tabs.activateTab(space, writing);
  space = tabs.setRatios(space, writing, "col2", {
    columns: [2, 1],
    rows: [1],
  });
  return tabs.takeEdit(space, frameOf(space, editing).id);
}

function edited(space, change) {
  const file = JSON.parse(write(space));
  change(file);
  return read(JSON.stringify(file));
}

test("round_trip_keeps_tabs_roles_edit_right_and_reading_places", () => {
  // Ca 1 và 1b: khung Phụ đang sửa không thành bản chính.
  for (const editing of ["c12", "c3"]) {
    const space = workspace(editing);
    const reading = new Map([
      [frameOf(space, "c3").id, { block: "p11", offset: 24 }],
    ]);
    const back = read(write(space, reading));
    assert.equal(back.kind, "layout");
    assert.deepEqual(back.space, space);
    assert.deepEqual(back.reading, reading);
    assert.equal(tabs.findMain(back.space).frame.docId, "c12");
    assert.equal(back.space.editFrameId, frameOf(space, editing).id);
  }
});

test("snapshot_and_screen_frames_stay_read_only", () => {
  let space = workspace();
  const snapshot = { revisionId: "r1", compareWith: "r2", name: "Bản 2" };
  const screen = { id: "wiki", params: { id: "w1" } };
  space = tabs.openFrameInNewTab(space, {
    ...doc("c12"),
    role: "doc",
    snapshot,
  });
  space = tabs.openFrameInNewTab(space, {
    docId: "",
    title: "An",
    label: "An",
    role: "doc",
    screen,
  });
  assert.deepEqual(read(write(space)).space, space);
  const back = edited(space, (file) => {
    for (const { frames } of file.tabs)
      for (const frame of frames) frame.role = "main";
  }).space;
  assert.equal(tabs.findDoc(back, "c12", snapshot).frame.role, "doc");
  assert.equal(tabs.findDoc(back, "", undefined, screen).frame.role, "doc");
  assert.equal(
    back.tabs.flatMap((tab) => tab.frames).filter((f) => f.role === "main")
      .length,
    1,
  );
});

test("newer_layouts_are_recognised_and_broken_ones_ignored", () => {
  assert.equal(read('{"v":2,"tabs":"?"}').kind, "newer");
  for (const text of [null, "", "{", "[]", "null", '{"v":0}', '{"v":1}'])
    assert.equal(read(text).kind, "none", String(text));
});

test("only_the_broken_part_is_dropped", () => {
  const unknownKind = edited(workspace("c3"), (file) => {
    file.tabs[0].frames[0].kind = "future";
    file.tabs[0].ratios.col2.columns = [1];
    file.tabs[2].view = "gone";
  }).space;
  assert.equal(unknownKind.tabs.length, 2);
  assert.deepEqual(
    unknownKind.tabs[0].frames.map((frame) => frame.docId),
    ["c3"],
  );
  // Bản chính mất, khung Phụ đang sửa vẫn giữ quyền.
  assert.equal(unknownKind.editFrameId, frameOf(unknownKind, "c3").id);
  assert.deepEqual(unknownKind.tabs[0].ratios, {});

  // Hai khung cùng Doc, `seq` cũ: giữ một khung, và ID cấp sau không trùng.
  const repeated = edited(workspace(), (file) => {
    file.tabs[1].frames[0].doc = "c12";
    file.seq = 1;
  }).space;
  assert.equal(repeated.tabs.length, 2);
  const next = tabs.openTab(repeated);
  assert.equal(new Set(next.tabs.map((tab) => tab.id)).size, next.tabs.length);
});

test("dropping_missing_docs_keeps_every_other_frame", () => {
  const space = workspace("c3");
  const ids = (...docs) => new Set(docs.map((id) => frameOf(space, id).id));
  // Ca 2: tab ẩn mất Doc thì mất tab, các tab khác đủ.
  const hidden = saved.dropFrames(space, ids("c7"));
  assert.deepEqual(
    hidden.tabs.map((tab) => tab.id),
    [space.tabs[0].id, space.tabs[2].id],
  );
  const main = saved.dropFrames(space, ids("c12"));
  assert.equal(main.editFrameId, frameOf(space, "c3").id);
  const editing = saved.dropFrames(space, ids("c3"));
  assert.equal(editing.editFrameId, frameOf(space, "c12").id);
  assert.equal(saved.dropFrames(space, ids("c3", "c7", "c12")), null);
});

test("resume_doc_outside_the_layout_opens_in_its_own_tab", () => {
  const space = workspace();
  assert.equal(saved.includeResumeDoc(space, doc("c3")), space);
  const next = saved.includeResumeDoc(space, doc("c20"));
  assert.equal(next.tabs.length, space.tabs.length + 1);
  assert.equal(tabs.activeTab(next).frames[0].docId, "c20");
  assert.equal(next.editFrameId, frameOf(next, "c20").id);
  assert.equal(tabs.findMain(next).frame.docId, "c12");
});

// ---------- bộ ghi ----------

function recorder() {
  const sent = [];
  const replies = [];
  return {
    sent,
    replies,
    edLayoutSet: ({ vault_id, layout }) => {
      sent.push([vault_id, layout]);
      return (replies.shift() ?? (() => Promise.resolve({ saved: true })))();
    },
  };
}

test("keeper_groups_changes_and_skips_equal_layouts", async () => {
  mock.timers.enable({ apis: ["setTimeout"] });
  try {
    const commands = recorder();
    const keeper = new LayoutKeeper(commands);
    keeper.follow("v1", "a");
    for (const layout of ["b", "c", "d"]) keeper.changed(() => layout);
    mock.timers.tick(delay - 1);
    assert.deepEqual(commands.sent, []);
    mock.timers.tick(1);
    await keeper.flush();
    assert.deepEqual(commands.sent, [["v1", "d"]]);
    keeper.changed(() => "d");
    await keeper.flush();
    assert.equal(commands.sent.length, 1);
  } finally {
    mock.timers.reset();
  }
});

test("keeper_never_writes_one_vault_into_another", async () => {
  const commands = recorder();
  const keeper = new LayoutKeeper(commands);
  keeper.follow("v1", null);
  let release;
  commands.replies.push(
    () => new Promise((resolve) => (release = () => resolve({ saved: true }))),
  );
  keeper.changed(() => "one");
  const first = keeper.flush();
  keeper.changed(() => "late");
  keeper.follow("v2", null);
  release();
  await first;
  await keeper.flush();
  assert.deepEqual(commands.sent, [["v1", "one"]]);
  // Kho không có mã, hoặc bố cục của bản app mới hơn: không ghi (ca 6).
  keeper.follow(null, null);
  keeper.changed(() => "x");
  await keeper.flush();
  assert.equal(commands.sent.length, 1);
});

test("keeper_retries_a_failed_write_on_flush", async () => {
  const commands = recorder();
  const keeper = new LayoutKeeper(commands);
  keeper.follow("v1", null);
  commands.replies.push(() => Promise.reject(new Error("disk")));
  keeper.changed(() => "a");
  await keeper.flush();
  await keeper.flush();
  await keeper.flush();
  assert.deepEqual(commands.sent, [
    ["v1", "a"],
    ["v1", "a"],
  ]);
});
