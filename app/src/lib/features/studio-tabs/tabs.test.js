// Bộ thử mô hình tab và khung soạn thảo (phiếu P-B63; L3 mục 4–7).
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
    cacheDir: "node_modules/.cache/vite-studio-tabs-test",
    optimizeDeps: { noDiscovery: true, include: [] },
    ssr: { optimizeDeps: { noDiscovery: true, include: [] } },
  });
  m = await server.ssrLoadModule("/src/lib/features/studio-tabs/tabs.ts");
});

after(() => server.close());

const draft = (docId, title = docId) => ({
  docId,
  title,
  label: `Chương · ${title}`,
  role: "side",
});

// Hai điều luôn đúng, kiểm sau mọi thao tác của chuỗi.
function assertInvariants(space) {
  const frames = space.tabs.flatMap((tab) => tab.frames);
  assert.ok(frames.filter((frame) => frame.role === "main").length <= 1);
  assert.ok(space.tabs.some((tab) => tab.id === space.activeId));
  assert.ok(space.tabs.every((tab) => tab.frames.length <= m.MAX_FRAMES));
  if (space.editFrameId !== null) {
    const holder = frames.find((frame) => frame.id === space.editFrameId);
    assert.ok(holder && holder.role !== "doc");
  }
  return space;
}

const names = (tab) => tab.frames.map((frame) => frame.docId);
const frameOf = (space, docId) =>
  space.tabs
    .flatMap((tab) => tab.frames)
    .find((frame) => frame.docId === docId);

// Tab viết: `a` là bản chính giữ quyền sửa, `b` là khung Phụ.
function writing() {
  let space = m.createWorkspace();
  space = m.openFrame(space, space.activeId, draft("a", "Cầu Bến Gió"));
  space = m.setMain(space, frameOf(space, "a").id);
  return m.openFrame(space, space.activeId, draft("b"));
}

test("new_workspace_has_one_empty_two_column_tab", () => {
  const space = m.createWorkspace();
  assert.equal(space.tabs.length, 1);
  assert.equal(space.tabs[0].layout, "col2");
  assert.deepEqual(space.tabs[0].frames, []);
  assert.equal(space.frameGap, "gap");
  assert.equal(m.documentName(space.tabs[0]), null);
});

test("closing_last_tab_leaves_one_empty_tab", () => {
  const space = writing();
  const next = assertInvariants(m.closeTab(space, space.activeId));
  assert.equal(next.tabs.length, 1);
  assert.notEqual(next.tabs[0].id, space.tabs[0].id);
  assert.deepEqual(next.tabs[0].frames, []);
  assert.equal(next.tabs[0].layout, "col2");
  assert.equal(next.editFrameId, null);
});

test("closing_tab_activates_neighbour_only_when_active", () => {
  let space = m.openTab(m.openTab(m.createWorkspace()));
  const [first, second, third] = space.tabs.map((tab) => tab.id);
  assert.equal(m.closeTab(space, first).activeId, third);
  assert.equal(m.closeTab(space, third).activeId, second);
  space = m.activateTab(space, second);
  assert.equal(m.closeTab(space, second).activeId, third);
});

test("view_opens_once_and_switches_when_already_open", () => {
  const space = m.openView(m.createWorkspace(), "timeline");
  const back = m.activateTab(space, space.tabs[0].id);
  const again = m.openView(back, "timeline");
  assert.equal(again.tabs.length, 2);
  assert.equal(again.activeId, space.activeId);
  // Tab toàn màn không có khung và không đổi bố cục.
  assert.equal(m.openFrame(again, again.activeId, draft("x")), again);
  assert.equal(m.setLayout(again, again.activeId, "col3"), again);
});

test("tab_stepping_wraps_both_ways", () => {
  const space = m.openTab(m.openTab(m.createWorkspace()));
  const [first, second, third] = space.tabs.map((tab) => tab.id);
  assert.equal(m.stepTab(space, 1).activeId, first);
  assert.equal(m.stepTab(space, -1).activeId, second);
  assert.equal(m.stepTab(m.activateTab(space, first), -1).activeId, third);
});

test("blank_name_returns_to_document_name", () => {
  const space = writing();
  const id = space.activeId;
  const named = m.renameTab(space, id, "  Nháp tối  ");
  assert.equal(named.tabs[0].customName, "Nháp tối");
  for (const blank of ["", "   ", "\u00a0"]) {
    const reset = m.renameTab(named, id, blank);
    assert.equal(reset.tabs[0].customName, null);
    assert.equal(m.documentName(reset.tabs[0]), "Cầu Bến Gió");
  }
});

test("setting_main_demotes_old_main_and_moves_edit", () => {
  const space = writing();
  const next = assertInvariants(m.setMain(space, frameOf(space, "b").id));
  assert.equal(frameOf(next, "a").role, "side");
  assert.equal(frameOf(next, "b").role, "main");
  assert.equal(next.editFrameId, frameOf(next, "b").id);
  assert.deepEqual(names(next.tabs[0]), ["a", "b"]);
});

test("main_moves_between_tabs_and_old_tab_keeps_side_frame", () => {
  let space = writing();
  assert.equal(m.mainInOtherTab(space, frameOf(space, "b").id), null);
  space = m.openTab(space);
  space = m.openFrame(space, space.activeId, draft("c"));
  const target = frameOf(space, "c").id;
  const held = m.mainInOtherTab(space, target);
  assert.equal(held.frame.docId, "a");
  assert.equal(held.tab.id, space.tabs[0].id);
  const next = assertInvariants(m.setMain(space, target));
  assert.deepEqual(names(next.tabs[0]), ["a", "b"]);
  assert.equal(m.findMain(next).frame.docId, "c");
});

test("reference_frames_never_get_main_or_edit", () => {
  let space = writing();
  space = m.openFrame(space, space.activeId, { ...draft("wiki"), role: "doc" });
  const id = frameOf(space, "wiki").id;
  assert.equal(m.setMain(space, id), space);
  assert.equal(m.takeEdit(space, id), space);
});

test("taking_edit_keeps_roles_and_closing_holder_returns_edit_to_main", () => {
  const space = writing();
  const side = frameOf(space, "b").id;
  const edited = assertInvariants(m.takeEdit(space, side));
  assert.equal(edited.editFrameId, side);
  assert.equal(frameOf(edited, "a").role, "main");
  const closed = assertInvariants(m.closeFrame(edited, side));
  assert.equal(closed.editFrameId, frameOf(closed, "a").id);
});

test("closing_main_leaves_no_edit_holder", () => {
  const space = writing();
  const closed = m.closeFrame(space, frameOf(space, "a").id);
  assert.equal(assertInvariants(closed).editFrameId, null);
  assert.equal(m.findMain(closed), null);
  // Kể cả khi khung Phụ đang giữ quyền sửa.
  const edited = m.takeEdit(space, frameOf(space, "b").id);
  assert.equal(m.closeFrame(edited, frameOf(edited, "a").id).editFrameId, null);
});

test("closing_other_tab_with_edit_returns_edit_to_main", () => {
  let space = m.openTab(writing());
  space = m.openFrame(space, space.activeId, draft("c"));
  space = m.takeEdit(space, frameOf(space, "c").id);
  const closed = assertInvariants(m.closeTab(space, space.activeId));
  assert.equal(closed.editFrameId, frameOf(closed, "a").id);
});

test("swap_moves_frame_before_previous_and_keeps_rights", () => {
  let space = m.openFrame(writing(), "t1", draft("c"));
  const swapped = m.swapFrame(space, frameOf(space, "b").id, 3);
  assert.deepEqual(names(swapped.tabs[0]), ["b", "a", "c"]);
  assert.equal(swapped.editFrameId, space.editFrameId);
  assert.equal(frameOf(swapped, "a").role, "main");
  space = m.swapFrame(space, frameOf(space, "a").id, 3);
  assert.deepEqual(names(space.tabs[0]), ["c", "b", "a"]);
});

test("tab_holds_at_most_three_frames", () => {
  const space = m.openFrame(writing(), "t1", draft("c"));
  assert.equal(m.openFrame(space, "t1", draft("d")), space);
});

test("changing_layout_keeps_every_frame_and_order", () => {
  let space = m.openFrame(writing(), "t1", draft("c"));
  const seen = [];
  for (let step = 0; step < 5; step += 1) {
    space = assertInvariants(m.nextLayout(space, "t1"));
    seen.push(space.tabs[0].layout);
    assert.deepEqual(names(space.tabs[0]), ["a", "b", "c"]);
  }
  assert.deepEqual(seen, ["col3", "main2", "top2", "one", "col2"]);
});

test("last_cell_shows_chosen_child_then_edit_holder_then_first", () => {
  let space = m.openFrame(writing(), "t1", draft("c"));
  const shown = (state, cells) =>
    m.shownChild(state, state.tabs[0], cells)?.docId;
  assert.equal(shown(space, 2), "b");
  // Hẹp còn một ô: khung giữ quyền sửa phải còn thấy, dù vừa mở thêm khung khác.
  assert.equal(shown(space, 1), "a");
  assert.equal(shown(m.takeEdit(space, frameOf(space, "c").id), 1), "c");
  space = m.selectChild(space, frameOf(space, "b").id, 1);
  assert.equal(shown(space, 1), "b");
  assert.equal(shown(m.takeEdit(space, frameOf(space, "a").id), 1), "a");
  assert.equal(shown(space, 2), "b");
  // `b` không ở ô cuối của ba ô, nên ô đó vẫn hiện `c`.
  assert.equal(shown(space, 3), "c");
  const forgotten = m.selectChild(space, "missing", 1);
  assert.equal(forgotten, space);
  const closed = m.closeFrame(space, frameOf(space, "b").id);
  assert.equal(shown(closed, 1), "a");
  assert.equal(m.frameCell(2, 2), 1);
  assert.equal(m.frameCell(0, 2), 0);
});

test("ratios_belong_to_one_layout_of_one_tab", () => {
  let space = m.openTab(m.createWorkspace());
  const ratios = { columns: [1, 1], rows: [1] };
  space = m.setRatios(space, "t1", "col2", ratios);
  assert.deepEqual(space.tabs[0].ratios, { col2: ratios });
  assert.deepEqual(space.tabs[1].ratios, {});
  assert.deepEqual(m.setRatios(space, "t1", "col2", null).tabs[0].ratios, {});
});

test("edit_and_main_keep_child_that_hides_nothing", () => {
  const space = m.openFrame(writing(), "t1", draft("c"));
  const chosen = m.selectChild(space, frameOf(space, "c").id, 2);
  const shown = (state, cells) =>
    m.shownChild(state, state.tabs[0], cells)?.docId;
  const toFirst = m.swapFrame(space, frameOf(space, "b").id, 2);
  const first = m.selectChild(toFirst, frameOf(space, "c").id, 2);
  for (const change of [m.takeEdit, m.setMain]) {
    const next = assertInvariants(change(first, frameOf(space, "b").id));
    assert.equal(shown(next, 2), "c");
    // Hẹp còn một ô: khung giữ quyền sửa thắng lựa chọn cũ.
    assert.equal(shown(next, 1), "b");
    // Khung nhận quyền ở cùng ô cuối thì phải hiện ra.
    assert.equal(shown(change(chosen, frameOf(space, "b").id), 2), "b");
  }
});

test("swap_uses_visible_frames_only", () => {
  const space = m.openFrame(writing(), "t1", draft("c"));
  const chosen = m.selectChild(space, frameOf(space, "c").id, 2);
  // Khung thấy là a và c; b ẩn đứng yên dù đổi từ ô cuối hay ô đầu.
  for (const docId of ["c", "a"]) {
    const next = m.swapFrame(chosen, frameOf(space, docId).id, 2);
    assert.deepEqual(names(next.tabs[0]), ["c", "b", "a"]);
    assert.equal(m.shownChild(next, next.tabs[0], 2)?.docId, "a");
  }
  // Một ô thì không có khung thấy nào khác để đổi.
  assert.equal(m.swapFrame(space, frameOf(space, "a").id, 1), space);
});

// Doc mở từ ngoài Soạn thảo (P-B95, Bảng ca 7–9, 14).
const real = (docId, contextId = "c") => ({ ...draft(docId), contextId });
const mainOf = (space) => m.findMain(space)?.frame;

test("the first doc opens in one tab, one frame, main and editable", () => {
  const space = m.createDocWorkspace(real("a"));
  assert.equal(space.tabs.length, 1);
  assert.equal(space.tabs[0].layout, "one");
  assert.equal(space.tabs[0].frames.length, 1);
  assert.deepEqual(
    [mainOf(space).docId, mainOf(space).contextId, space.editFrameId],
    ["a", "c", mainOf(space).id],
  );
});

test("placing an open side doc goes to its frame and makes it main", () => {
  let space = m.createDocWorkspace(real("a"));
  space = m.openTab(space);
  space = m.openFrame(space, space.activeId, real("b"));
  const sideTab = space.activeId;
  space = m.activateTab(space, space.tabs[0].id);
  space = m.placeDoc(space, real("b"));
  assert.equal(space.activeId, sideTab);
  assert.equal(mainOf(space).docId, "b");
  assert.equal(space.editFrameId, mainOf(space).id);
  assert.equal(space.tabs[0].frames[0].role, "side");
});

test("placing the main doc again leaves edit rights where they are", () => {
  let space = m.createDocWorkspace(real("a"));
  space = m.openFrame(space, space.activeId, real("b"));
  const side = space.tabs[0].frames[1].id;
  space = m.takeEdit(space, side);
  space = m.placeDoc(space, real("a"));
  assert.equal(space.editFrameId, side);
  // Một khung chỉ có một ô: khung được mở phải là khung đang thấy.
  assert.equal(m.shownChild(space, space.tabs[0], 1).docId, "a");
});

test("placing a new doc replaces the main doc and keeps everything else", () => {
  let space = m.createDocWorkspace(real("a"));
  space = m.setLayout(space, space.activeId, "col3");
  space = m.openFrame(space, space.activeId, real("b"));
  const before = space.tabs[0];
  space = m.takeEdit(space, before.frames[1].id);
  space = m.openTab(space);
  space = m.placeDoc(space, real("d"));
  assert.equal(space.activeId, before.id);
  assert.equal(space.tabs.length, 2);
  assert.equal(space.tabs[0].layout, "col3");
  assert.equal(space.tabs[0].frames[0].id, before.frames[0].id);
  assert.equal(space.tabs[0].frames[0].docId, "d");
  assert.equal(space.tabs[0].frames[1], before.frames[1]);
  assert.equal(space.editFrameId, before.frames[0].id);
});

test("without a main doc, a new doc takes an empty cell, then a new tab", () => {
  let space = m.createDocWorkspace(real("a"));
  space = m.setLayout(space, space.activeId, "col2");
  space = m.openFrame(space, space.activeId, real("b"));
  space = m.closeFrame(space, mainOf(space).id);
  space = m.placeDoc(space, real("d"));
  assert.equal(space.tabs.length, 1);
  assert.deepEqual(
    space.tabs[0].frames.map(({ docId, role }) => [docId, role]),
    [
      ["b", "side"],
      ["d", "main"],
    ],
  );
  space = m.setMain(space, space.tabs[0].frames[0].id);
  space = m.closeFrame(space, mainOf(space).id);
  space = m.setLayout(space, space.activeId, "one");
  space = m.placeDoc(space, real("e"));
  assert.equal(space.tabs.length, 2);
  assert.equal(space.activeId, space.tabs[1].id);
  assert.equal(mainOf(space).docId, "e");
});

test("the same doc in another context is another doc", () => {
  let space = m.createDocWorkspace(real("a", "c1"));
  space = m.placeDoc(space, real("a", "c2"));
  assert.equal(mainOf(space).contextId, "c2");
});

test("naming a frame changes only its names", () => {
  const space = m.createDocWorkspace(real("a"));
  const { id } = mainOf(space);
  const named = m.nameFrame(space, id, { title: "T", label: "Chương 1 · T" });
  assert.equal(m.documentName(named.tabs[0]), "T");
  assert.equal(named.editFrameId, id);
  assert.equal(
    m.nameFrame(named, id, { title: "T", label: "Chương 1 · T" }),
    named,
  );
});
