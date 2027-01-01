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

test("view_has_one_tab_per_story_and_writing_is_found_again", () => {
  const start = m.placeDoc(m.createWorkspace(), draft("x"));
  const first = m.openView(start, "journey", "story-a");
  const second = m.openView(first, "journey", "story-b");
  assert.deepEqual(
    second.tabs.map(({ viewId, storyId }) => [viewId, storyId]),
    [
      [null, null],
      ["journey", "story-a"],
      ["journey", "story-b"],
    ],
  );
  const again = m.openView(second, "journey", "story-a");
  assert.equal(again.tabs.length, 3);
  assert.equal(again.activeId, first.activeId);
  const back = m.showWriting(again);
  assert.equal(back.tabs.length, 3);
  assert.equal(back.activeId, start.activeId);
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

test("returning to the main doc shows the tab of the frame being edited", () => {
  let space = m.createDocWorkspace(real("a"));
  const mainTab = space.activeId;
  space = m.openTab(space);
  space = m.openFrame(space, space.activeId, real("b"));
  const sideTab = space.activeId;
  const side = space.tabs[1].frames[0].id;
  const editing = m.activateTab(m.takeEdit(space, side), mainTab);

  const back = m.returnToDoc(editing, real("a"));
  assert.equal(back.activeId, sideTab);
  assert.equal(back.editFrameId, side);
  assert.equal(mainOf(back).docId, "a");
  // Bản chính đang sửa, hoặc không khung nào sửa: tab của bản chính, và bản chính nhận quyền.
  assert.equal(m.returnToDoc(space, real("a")).activeId, mainTab);
  const idle = m.returnToDoc({ ...space, editFrameId: null }, real("a"));
  assert.equal(idle.activeId, mainTab);
  assert.equal(idle.editFrameId, mainOf(idle).id);
});

test("returning to a doc that is not the main doc places that doc", () => {
  let space = m.createDocWorkspace(real("a"));
  space = m.openTab(space);
  space = m.openFrame(space, space.activeId, real("b"));
  space = m.takeEdit(space, space.tabs[1].frames[0].id);
  for (const docId of ["b", "d"])
    assert.deepEqual(
      m.returnToDoc(space, real(docId)),
      m.placeDoc(space, real(docId)),
    );
  assert.equal(mainOf(m.returnToDoc(space, real("a", "c2"))).contextId, "c2");
});

test("returning reveals the edited frame when another child tab covers it", () => {
  let space = m.createDocWorkspace(real("a"));
  space = m.openFrame(space, space.activeId, real("b"));
  space = m.takeEdit(space, space.tabs[0].frames[1].id);
  space = m.selectChild(space, mainOf(space).id, 1);
  assert.equal(m.shownChild(space, space.tabs[0], 1).docId, "a");
  const back = m.returnToDoc(space, real("a"));
  assert.equal(m.shownChild(back, back.tabs[0], 1).docId, "b");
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

// ---------- mở khung phụ (phiếu P-B99) ----------

const WIDE = { width: 1287, height: 771 };
const LOW = { width: 1127, height: 471 };
const NARROW = { width: 871, height: 639 };
const inLayout = (space, layout) => m.setLayout(space, "t1", layout);
const alone = () => {
  const space = writing();
  return inLayout(m.closeFrame(space, frameOf(space, "b").id), "one");
};
const full = () => m.openFrame(writing(), "t1", draft("c"));

test("frame_plan_picks_first_layout_that_fits", () => {
  const opens = (layout) => ({ kind: "open", tabId: "t1", layout });
  for (const [name, space, size, expected] of [
    ["first side frame", alone(), WIDE, opens("col2")],
    ["low area still fits two columns", alone(), LOW, opens("col2")],
    ["col2 to main2", writing(), WIDE, opens("main2")],
    ["one with two frames", inLayout(writing(), "one"), WIDE, opens("main2")],
    ["keeps three columns", inLayout(writing(), "col3"), WIDE, opens("col3")],
    ["keeps two on top", inLayout(writing(), "top2"), WIDE, opens("top2")],
    [
      "col3 too narrow",
      inLayout(writing(), "col3"),
      { width: 1231, height: 496 },
      opens("main2"),
    ],
    ["low but wide", writing(), { width: 1232, height: 495 }, opens("col3")],
    ["exact minimum", writing(), { width: 896, height: 496 }, opens("main2")],
    ["empty tab", m.createWorkspace(), NARROW, opens("col2")],
  ]) {
    assert.deepEqual(m.planFrame(space, "x", size), expected, name);
  }
  // Bố cục đang chọn đã có ô trống thì không đổi: tác giả đang xếp Ba cột.
  assert.deepEqual(
    m.planFrame(inLayout(alone(), "col3"), "x", WIDE),
    opens("col3"),
  );
});

test("frame_plan_asks_with_reason_when_nothing_fits", () => {
  const asks = (reason) => ({ kind: "ask", tabId: "t1", reason });
  for (const [name, space, size, expected] of [
    ["first side frame", alone(), NARROW, asks("narrow")],
    ["one px short", alone(), { width: 895, height: 900 }, asks("narrow")],
    ["second side frame narrow", writing(), NARROW, asks("narrow")],
    ["second side frame low", writing(), LOW, asks("one_side")],
    [
      "one px short both ways",
      writing(),
      { width: 1231, height: 495 },
      asks("one_side"),
    ],
    ["three frames", full(), WIDE, asks("full")],
    ["three frames narrow", full(), NARROW, asks("full")],
  ]) {
    assert.deepEqual(m.planFrame(space, "x", size), expected, name);
  }
  const line = m.setFrameGap(writing(), "line");
  assert.equal(
    m.planFrame(line, "x", { width: 881, height: 481 }).kind,
    "open",
  );
  assert.equal(m.planFrame(line, "x", { width: 881, height: 480 }).kind, "ask");
});

test("open_document_is_revealed_even_when_hidden", () => {
  // `b` là tab con bị che ở tab khác tab đang mở.
  const space = m.openTab(inLayout(writing(), "one"));
  const frameId = frameOf(space, "b").id;
  assert.deepEqual(m.planFrame(space, "b", NARROW), {
    kind: "reveal",
    frameId,
  });
  const next = assertInvariants(m.revealFrame(space, frameId, NARROW));
  assert.equal(next.activeId, "t1");
  assert.equal(m.shownChild(next, next.tabs[0], 1).docId, "b");
  assert.equal(next.editFrameId, space.editFrameId);
  // Khung đang thấy thì chỉ chuyển tab, không ghi lựa chọn tab con.
  const main = frameOf(space, "a").id;
  assert.equal(m.revealFrame(space, main, NARROW).tabs[0].child, null);
});

test("full_page_tab_sends_frame_to_tab_with_main", () => {
  const view = m.openView(writing(), "timeline");
  assert.deepEqual(m.planFrame(view, "x", WIDE), {
    kind: "open",
    tabId: "t1",
    layout: "main2",
  });
  assert.deepEqual(m.planFrame(view, "x", LOW), {
    kind: "ask",
    tabId: "t1",
    reason: "one_side",
  });
  // Không còn bản chính: mở ở tab mới, không hỏi.
  const noMain = m.closeFrame(view, frameOf(view, "a").id);
  assert.deepEqual(m.planFrame(noMain, "x", NARROW), { kind: "new_tab" });
});

test("new_tab_holds_one_read_only_frame", () => {
  const space = writing();
  const next = assertInvariants(m.openFrameInNewTab(space, draft("x")));
  assert.equal(next.tabs.length, 2);
  const tab = m.activeTab(next);
  assert.deepEqual(names(tab), ["x"]);
  assert.equal(tab.layout, "one");
  assert.equal(next.editFrameId, space.editFrameId);
  assert.deepEqual(next.tabs[0], space.tabs[0]);
});

test("replace_takes_latest_side_frame_by_id_not_position", () => {
  // Đổi chỗ để khung mở sau cùng (`c`) đứng đầu.
  const base = full();
  const space = m.swapFrame(base, frameOf(base, "a").id, 3);
  assert.deepEqual(names(space.tabs[0]), ["c", "b", "a"]);
  const target = m.replaceableFrame(space, "t1");
  assert.equal(target.docId, "c");
  const next = assertInvariants(m.replaceFrame(space, target.id, draft("x")));
  assert.deepEqual(names(next.tabs[0]), ["x", "b", "a"]);
  assert.equal(next.editFrameId, space.editFrameId);
  // Thay lần nữa: khung vừa mở là khung gần nhất.
  assert.equal(m.replaceableFrame(next, "t1").docId, "x");
  // Khung gần nhất đang giữ quyền sửa thì lấy khung phụ còn lại.
  const editing = m.takeEdit(space, target.id);
  assert.equal(m.replaceableFrame(editing, "t1").docId, "b");
});

test("replace_compares_ids_as_numbers", () => {
  let space = writing();
  const early = frameOf(space, "b").id;
  while (space.seq < 10) space = m.closeTab(m.openTab(space), `t${space.seq}`);
  space = m.openFrame(m.activateTab(space, "t1"), "t1", draft("c"));
  assert.ok(frameOf(space, "c").id < early, "chuỗi f10 đứng trước f3");
  assert.equal(m.replaceableFrame(space, "t1").docId, "c");
});

test("replace_never_takes_main_or_edited_frame", () => {
  assert.equal(m.replaceableFrame(alone(), "t1"), null);
  const space = writing();
  const editing = m.takeEdit(space, frameOf(space, "b").id);
  assert.equal(m.replaceableFrame(editing, "t1"), null);
});

test("untitled_numbers_take_the_smallest_free_one_and_stay", () => {
  const numbers = (space) => space.tabs.map((tab) => tab.number);
  // Tab mang tên tài liệu không giữ số; tab đầu tiên tác giả mở là «Tab mới».
  let space = m.createDocWorkspace(draft("a"));
  for (let count = 0; count < 3; count += 1) space = m.openTab(space);
  assert.deepEqual(numbers(space), [null, 1, 2, 3]);
  space = m.closeTab(space, space.tabs[2].id);
  assert.deepEqual(numbers(space), [null, 1, 3]);
  space = m.openView(space, "timeline");
  assert.deepEqual(numbers(space), [null, 1, 3, null]);
  // Tab tài liệu mất khung cuối thành tab trống: nhận số còn trống, không trùng tab nào.
  space = m.closeFrame(space, m.findMain(space).frame.id);
  assert.deepEqual(numbers(space), [2, 1, 3, null]);
  // Có tài liệu rồi lại trống thì vẫn số cũ.
  space = m.openFrame(space, space.tabs[1].id, draft("b"));
  space = m.openTab(space);
  space = m.closeFrame(space, m.findDoc(space, "b").frame.id);
  assert.deepEqual(numbers(space), [2, 1, 3, null, 4]);
});

// Khung mốc (phiếu P-E25, Bảng ca 10).
const mark = (docId, revisionId, compareWith = null) => ({
  ...draft(docId),
  contextId: "c1",
  snapshot: { revisionId, compareWith, name: "v1" },
});
const MARK_AREA = { width: 2000, height: 900 };

test("a mark opens beside the frame of the same document, one frame per mark", () => {
  let space = m.createDocWorkspace({ ...draft("d1"), contextId: "c1" });
  const main = m.findMain(space).frame.id;
  const plan = (snapshot) => m.planFrame(space, "d1", MARK_AREA, snapshot).kind;
  assert.equal(m.planFrame(space, "d1", MARK_AREA).kind, "reveal");
  const first = mark("d1", "r1");
  assert.equal(plan(first.snapshot), "open");
  space = assertInvariants(m.openFrameInNewTab(space, first));
  assert.equal(plan(first.snapshot), "reveal");
  assert.equal(plan(mark("d1", "r2").snapshot), "open");
  assert.equal(plan(mark("d1", "r1", "r2").snapshot), "open");
  assert.equal(m.findDoc(space, "d1").frame.id, main);
});

test("a mark never takes the edit right or the place of its document", () => {
  let space = m.createDocWorkspace({ ...draft("d2"), contextId: "c1" });
  space = m.openFrameInNewTab(space, mark("d1", "r1"));
  const id = m.findDoc(space, "d1", { revisionId: "r1", compareWith: null })
    .frame.id;
  assert.equal(m.takeEdit(space, id), space);
  assert.equal(m.setMain(space, id), space);
  // Mở chính Doc đó thì thay bài ở khung Chính, không nhảy tới khung mốc.
  space = m.placeDoc(space, { ...draft("d1"), contextId: "c1" });
  assertInvariants(space);
  assert.equal(m.findMain(space).frame.docId, "d1");
  assert.equal(m.findMain(space).frame.snapshot, undefined);
});

test("moving a document moves its frame and all its marks", () => {
  let space = m.createDocWorkspace({ ...draft("d1"), contextId: "c1" });
  space = m.openFrameInNewTab(space, mark("d1", "r1"));
  space = m.openFrameInNewTab(space, mark("d9", "r9"));
  const contexts = (now) =>
    now.tabs.flatMap((tab) => tab.frames.map((frame) => frame.contextId));
  const moved = m.rehomeDoc(space, { doc_id: "d1", context_id: "c2" });
  assert.deepEqual(contexts(moved), ["c2", "c2", "c1"]);
  assert.equal(m.rehomeDoc(moved, { doc_id: "d1", context_id: "c2" }), moved);
});

const profile = (id, title = id) => ({
  docId: "",
  screen: { id: "wiki-profile", params: { id } },
  title,
  label: title,
  role: "doc",
});

test("a screen frame is found by its screen and parameters, never by a document", () => {
  let space = m.createDocWorkspace({ ...draft("d1"), contextId: "c1" });
  const plan = (screen) =>
    m.planFrame(space, "", MARK_AREA, undefined, screen).kind;
  assert.equal(plan(profile("p1").screen), "open");
  space = assertInvariants(m.openFrameInNewTab(space, profile("p1")));
  assert.equal(plan(profile("p1").screen), "reveal");
  assert.equal(plan(profile("p2").screen), "open");
  assert.equal(
    plan({ id: "timeline", params: profile("p1").screen.params }),
    "open",
  );
  assert.equal(m.findDoc(space, ""), null);
});

test("a screen frame moves on in place and never takes the edit right", () => {
  let space = m.createDocWorkspace({ ...draft("d1"), contextId: "c1" });
  const main = m.findMain(space).frame.id;
  space = m.openFrame(
    m.setLayout(space, space.activeId, "col2"),
    space.activeId,
    profile("p1"),
  );
  const { id } = m.findDoc(space, "", undefined, profile("p1").screen).frame;
  assert.equal(m.setMain(space, id), space);
  assert.equal(m.takeEdit(space, id), space);
  const next = profile("p2", "Hạnh");
  space = assertInvariants(
    m.setFrameScreen(space, id, next.screen, next.title),
  );
  assert.deepEqual(m.findFrame(space, id).frame, { ...next, id });
  assert.equal(m.setFrameScreen(space, main, next.screen, "x"), space);
  // Đóng bản chính thì mở lại Doc vào ô trống, không thay khung màn.
  space = m.placeDoc(m.closeFrame(space, main), {
    ...draft("d2"),
    contextId: "c1",
  });
  assert.equal(m.findMain(space).frame.docId, "d2");
  assert.equal(m.findFrame(space, id).frame.title, "Hạnh");
});

// ---------- bản cũ và So sánh (phiếu P-F69) ----------

const markFrame = (compareWith = null) => ({
  ...draft("a"),
  snapshot: { revisionId: "r1", compareWith, name: "v1" },
});
const wide = (width) => ({ width, height: 900 });

test("an old version never takes the edit right or the main role", () => {
  const start = m.createDocWorkspace(draft("a"));
  const space = m.openFrame(
    m.setLayout(start, start.activeId, "col2"),
    start.activeId,
    markFrame(),
  );
  const { id, role } = space.tabs[0].frames[1];
  assert.equal(role, "side");
  assert.equal(m.setMain(space, id), space);
  assert.equal(m.takeEdit(space, id), space);
});

test("a comparison goes beside only when both versions stay readable", () => {
  const space = m.createDocWorkspace(draft("a"));
  const { snapshot } = markFrame("r2");
  const plan = (width) => m.planMark(space, "a", wide(width), snapshot);
  // Không đủ cả cho Hai cột thì cũng sang tab mới, không hỏi.
  assert.deepEqual(plan(800), { kind: "new_tab" });
  // Hai cột mở được, nhưng mỗi bản chỉ còn dưới 320 px chữ.
  assert.equal(m.planFrame(space, "a", wide(1500), snapshot).kind, "open");
  assert.deepEqual(plan(1500), { kind: "new_tab" });
  assert.equal(plan(2300).kind, "open");
  const opened = m.openFrameInNewTab(space, markFrame("r2"));
  // Đang mở sẵn thì tới đúng khung đó.
  assert.equal(m.planMark(opened, "a", wide(800), snapshot).kind, "reveal");
});

test("closing a mark that has its own tab goes back to the tab of its document", () => {
  const start = m.openTab(m.createDocWorkspace(draft("a")));
  const home = start.tabs[0].id;
  const opened = m.openFrameInNewTab(start, markFrame());
  const [tab] = opened.tabs.slice(-1);
  const { id } = tab.frames[0];
  const closed = m.closeMark(opened, id);
  assert.equal(closed.tabs.length, 2);
  assert.equal(closed.activeId, home);
  // Tab đã đặt tên thì giữ, chỉ đóng khung.
  const named = m.closeMark(m.renameTab(opened, tab.id, "Đọc lại"), id);
  assert.equal(named.tabs.length, 3);
  assert.equal(named.activeId, tab.id);
});

// P-F46, ca 6 và 7.
test("an old version opens in a new tab without asking when there is no room beside", () => {
  const space = m.createDocWorkspace(draft("a"));
  const { snapshot } = markFrame();
  const plan = (width) => m.planMark(space, "a", wide(width), snapshot).kind;
  assert.equal(m.planFrame(space, "a", wide(800), snapshot).kind, "ask");
  assert.equal(plan(800), "new_tab");
  assert.equal(plan(1500), "open");
});
