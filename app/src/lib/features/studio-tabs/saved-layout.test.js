// Bộ thử dạng lưu và bộ ghi bố cục Soạn thảo (phiếu P-E68).
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { after, before, mock, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

let server;
let tabs;
let saved;
let LayoutKeeper;
let studio;
let sampleCommands;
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
  studio = await load("/src/lib/workspace/open-layout.ts");
  ({ sampleCommands } = await load("/src/lib/bridge/sample-commands.ts"));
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
const write = (space, { reading = new Map(), resume = null } = {}) =>
  saved.writeLayout({ space, reading, resume });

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
    const resume = { context_id: "ctx", doc_id: "c3" };
    const back = read(write(space, { reading, resume }));
    assert.equal(back.kind, "layout");
    assert.deepEqual(back.space, space);
    assert.deepEqual(back.reading, reading);
    assert.deepEqual(back.resume, resume);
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

test("resume_point_unchanged_since_the_write_opens_no_tab", () => {
  const space = workspace();
  const at = (docId) => ({ context_id: "ctx", doc_id: docId });
  const reopen = (resume, point) =>
    studio.reopenStudio({ space, resume, places: [] }, point, "Bản thảo");
  // Tác giả tự đóng khung c20: điểm vẫn trỏ c20 từ trước lượt ghi.
  assert.equal(reopen(at("c20"), at("c20")).space, space);
  assert.equal(reopen(null, null).space, space);
  for (const resume of [null, at("c12"), { ...at("c20"), context_id: "x" }]) {
    const { space: next, address, editing } = reopen(resume, at("c20"));
    assert.equal(next.tabs.length, space.tabs.length + 1);
    assert.deepEqual(address, at("c12"));
    assert.deepEqual(editing, at("c20"));
  }
  // Không còn bản chính: địa chỉ theo khung đang sửa.
  const side = saved.dropFrames(
    workspace("c3"),
    new Set([frameOf(workspace("c3"), "c12").id]),
  );
  assert.deepEqual(
    studio.reopenStudio({ space: side, resume: null, places: [] }, null, "")
      .address,
    at("c3"),
  );
  assert.equal(
    studio.reopenStudio(
      { space: null, resume: null, places: [] },
      at("c3"),
      "",
    ),
    null,
  );
});

// Phiếu P-F39, ca 11d đến 11h: điểm Viết tiếp quyết định khung nào giữ quyền sửa.
const pointAt = (docId) => ({ context_id: "ctx", doc_id: docId });
const ref = (docId) => ({ docId, contextId: "ctx" });
// Mở bài khác vào khung Chính để xem, như vỏ app ghi lại; `writing` là bài đang viết lúc đó.
const look = (space, docId, writing) =>
  tabs.rememberReplaced(
    space,
    tabs.placeDoc(space, doc(docId)),
    writing && ref(writing),
  );
// Đóng app rồi mở lại với điểm Viết tiếp không đổi.
const relaunch = (space, docId) => {
  const resume = pointAt(docId);
  const stored = read(write(space, { resume })).space;
  return studio.reopenStudio({ space: stored, resume }, resume, "Chương");
};

test("reopening_gives_the_frame_back_to_the_chapter_it_replaced", () => {
  const first = look(workspace(), "c20", "c12");
  // Xem tiếp bài thứ hai ở cùng khung thì vẫn về bài đầu.
  for (const space of [first, look(first, "c21", "c12")]) {
    const back = relaunch(space, "c12");
    assert.equal(back.space.tabs.length, space.tabs.length);
    const { frame } = tabs.findMain(back.space);
    assert.equal(frame.id, tabs.findMain(space).frame.id);
    assert.equal(frame.docId, "c12");
    assert.equal(frame.standsFor, undefined);
    assert.equal(frameOf(back.space, "c20"), undefined);
    assert.deepEqual(back.editing, pointAt("c12"));
  }
});

test("a_replaced_chapter_is_forgotten_once_back_or_once_the_other_is_edited", () => {
  const space = look(workspace(), "c20", "c12");
  assert.equal(frameOf(look(space, "c12", "c12"), "c12").standsFor, undefined);
  const typed = tabs.settleReplaced(space, ref("c20"));
  assert.equal(frameOf(typed, "c20").standsFor, undefined);
  assert.equal(tabs.settleReplaced(space, ref("c3")), space);
  assert.deepEqual(relaunch(typed, "c20").editing, pointAt("c20"));
});

test("reopening_keeps_the_role_of_a_side_frame_with_the_written_chapter", () => {
  const side = relaunch(workspace(), "c3");
  assert.equal(tabs.findMain(side.space).frame.docId, "c12");
  assert.deepEqual(side.editing, pointAt("c3"));
});

test("reopening_does_not_bring_back_a_chapter_the_author_closed", () => {
  const space = look(workspace(), "c20", null);
  const back = relaunch(space, "c12");
  assert.equal(tabs.findMain(back.space).frame.docId, "c20");
  assert.equal(frameOf(back.space, "c12"), undefined);
});

test("moving_a_draft_also_moves_the_frame_that_stands_for_it", () => {
  const space = look(workspace(), "c20", "c12");
  const moved = tabs.rehomeDoc(space, { doc_id: "c12", context_id: "new" });
  const { standsFor } = frameOf(moved, "c20");
  assert.deepEqual(standsFor, { docId: "c12", contextId: "new" });
});

test("a_missing_chapter_gives_its_frame_back_to_the_written_one", async () => {
  const space = look(workspace(), "c20", "c12");
  const text = write(space, { resume: pointAt("c12") });
  const opened = await studio.openLayout(
    {
      edLayoutGet: () => Promise.resolve({ vault_id: "v1", layout: text }),
      libDocPlaceGet: ({ doc_id }) =>
        doc_id === "c20"
          ? Promise.reject({
              code: "notfound.archived",
              retry: false,
              fields: null,
              detail: null,
            })
          : Promise.resolve({ kind: "draft", title: doc_id, story_id: null }),
    },
    { follow() {} },
    known,
    true,
  );
  assert.equal(tabs.findMain(opened.space).frame.docId, "c12");
  assert.equal(opened.dropped, 1);
});

test("old_revisions_from_search_are_not_remembered", () => {
  const old = { ...doc("c9"), oldRevision: "r1", openedBy: "search" };
  const base = workspace();
  const home = tabs.findMain(base).tab;
  const beside = tabs.openFrame(base, home.id, old);
  const kept = read(write(beside)).space;
  assert.deepEqual(
    kept.tabs.flatMap(({ frames }) => frames.map(({ docId }) => docId)),
    base.tabs.flatMap(({ frames }) => frames.map(({ docId }) => docId)),
  );
  // Ở khung Chính thì nhớ bài, không nhớ mốc.
  const main = tabs.findMain(read(write(tabs.showInMain(base, old))).space);
  assert.equal(main.frame.docId, "c9");
  assert.equal(main.frame.oldRevision, undefined);
});

// ---------- lúc mở kho ----------

const home = (title) => ({ kind: "draft", title, story_id: null });
const appError = (code) => ({
  code,
  retry: code === "db.busy",
  detail: null,
  fields: null,
});

function vault(
  layout,
  { fail = {}, stored = () => ({ vault_id: "v1" }) } = {},
) {
  const writes = [];
  return {
    writes,
    edLayoutGet: async () => ({ layout, ...stored() }),
    edLayoutSet: async ({ vault_id }) => {
      writes.push(vault_id);
      return { saved: true };
    },
    libDocPlaceGet: async ({ doc_id }) => {
      if (fail[doc_id]) throw appError(fail[doc_id]);
      return home(`Mới ${doc_id}`);
    },
  };
}
async function opening(commands, restore = true) {
  const keeper = new LayoutKeeper(commands);
  const layout = await studio.openLayout(commands, keeper, known, restore);
  keeper.changed(() => "next");
  await keeper.flush();
  return { layout, writes: commands.writes };
}

test("opening_drops_only_missing_docs_and_reads_every_name", async () => {
  // Ca 2, 2b, 11: `notfound.*` mới bỏ khung, kể cả ở tab ẩn.
  const space = workspace();
  const reading = new Map([
    [frameOf(space, "c3").id, { block: "p11", offset: 30 }],
  ]);
  const { layout } = await opening(
    vault(write(space, { reading }), {
      fail: { c7: "notfound.object", c3: "db.busy" },
    }),
  );
  assert.equal(layout.dropped, 1);
  assert.deepEqual(layout.reading, reading);
  assert.equal(frameOf(layout.space, "c7"), undefined);
  assert.ok(frameOf(layout.space, "c3"));
  assert.deepEqual(
    layout.places.map(({ doc, home: { title } }) => [doc.doc_id, title]),
    [["c12", "Mới c12"]],
  );
});

test("opening_decides_what_may_be_written", async () => {
  const resume = { context_id: "ctx", doc_id: "c3" };
  const text = write(workspace(), { resume });
  // Ca 9: tắt thì không mở lại, vẫn ghi và vẫn nhớ mốc của điểm Viết tiếp.
  const off = await opening(vault(text), false);
  assert.deepEqual(off.layout, {
    space: null,
    resume,
    places: [],
    reading: new Map(),
    dropped: 0,
  });
  assert.deepEqual(off.writes, ["v1"]);
  // Ca 6, kho không có mã, và lượt đọc lỗi: mở như hôm nay, không ghi.
  const failing = () => {
    throw appError("io.permission");
  };
  for (const commands of [
    vault('{"v":2}'),
    vault(null, { stored: () => ({ vault_id: null }) }),
    vault(text, { stored: failing }),
  ]) {
    const { layout, writes } = await opening(commands);
    assert.equal(layout.space, null);
    assert.deepEqual(writes, []);
  }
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

// ---------- cầu mẫu và lõi ----------

// Cùng chuỗi lệnh chạy trên lõi thật ở `src-tauri/src/tests/layout.rs`.
test("sample_bridge_matches_the_core", async () => {
  const steps = JSON.parse(
    await readFile(
      new URL(
        "../../../../../docs/phat-trien/hop-dong/mau-bo-cuc/ipc.json",
        import.meta.url,
      ),
      "utf8",
    ),
  );
  const items = new Map();
  const commands = sampleCommands(
    {
      getItem: (key) => items.get(key) ?? null,
      setItem: (key, value) => items.set(key, value),
      removeItem: (key) => items.delete(key),
    },
    { empty: false, failLibraryWith: null },
  );
  const { vault_id } = await commands.edLayoutGet({});
  const { library_context_id } = await commands.libShelfList({
    status: null,
    tag: null,
    sort: "updated",
    offset: 0,
    limit: null,
  });
  const values = {
    $vault: () => vault_id,
    $context: () => library_context_id,
    $op: () => crypto.randomUUID(),
    $other: () => crypto.randomUUID(),
    $oversized: () => "x".repeat(1024 * 1024),
  };
  const filled = (fields) =>
    Object.fromEntries(
      Object.entries(fields).map(([name, value]) => [
        name,
        values[value]?.() ?? value,
      ]),
    );
  for (const { command, req, res, error } of steps) {
    const name = command.replace(/_(\w)/g, (_, letter) => letter.toUpperCase());
    const run = commands[name](filled(req));
    if (error) await assert.rejects(run, { code: error });
    else assert.deepEqual(await run, filled(res));
  }
});
