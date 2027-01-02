import assert from "node:assert/strict";
import { test } from "node:test";
import {
  archiveArc,
  archiveScene,
  readBoard,
  saveArc,
  updateScene,
} from "./book.ts";
import {
  amendMembers,
  arcMembers,
  arcsInScope,
  boardGroups,
  chapterRange,
  groupsOf,
  isPlaced,
  memberChange,
  mergeMembers,
  numberSpan,
  placeOfScene,
  placeScene,
  placeScenes,
  sortedArcs,
  stepPosition,
  stepsBack,
  stepsTo,
} from "./timeline.ts";

const chapter = (no, volume_id, chapter_no = no) => ({
  context_id: "story",
  chapter_id: `c${no}`,
  volume_id,
  title: `Tên ${no}`,
  chapter_no,
});
const scene = (scene_id, volume_id, type_code = "rest") => ({
  scene_id,
  timeline_id: "tl",
  volume_id,
  title: scene_id,
  summary: null,
  type_code,
});
const range = (from, to) =>
  Array.from({ length: to - from + 1 }, (_, index) => from + index);

function book(members = {}, extra = {}) {
  return {
    timelines: [
      { context_id: "story", timeline_id: "tl", kind: "story", name: "T" },
    ],
    volumes: [
      { context_id: "story", volume_id: "v1", title: "Quyển 1" },
      { context_id: "story", volume_id: "v2", title: "Quyển 2" },
    ],
    chapters: range(1, 14).map((no) => chapter(no, no <= 6 ? "v1" : "v2")),
    scenes: [scene("s2", "v2"), scene("s1", "v1"), scene("free", null)],
    arcs: Object.keys(members).map((arc_id) => ({
      arc_id,
      context_id: "story",
      title: arc_id,
      color: "red",
    })),
    members: Object.entries(members).flatMap(([arc_id, targets]) =>
      targets.map((target_id) => ({ arc_id, target_id })),
    ),
    ...extra,
  };
}
const board = (state) => readBoard(state, "tl");
const ids = (arcs) => arcs.map(({ arc_id }) => arc_id);
const memberIds = (state, arc, volume) => {
  const { chapters, scenes } = arcMembers(board(state), arc, volume);
  return [
    ...chapters.map(({ chapter_id }) => chapter_id),
    ...scenes.map(({ scene_id }) => scene_id),
  ];
};
const layout = (view) =>
  boardGroups(view).map(({ kind, volume_id, chapters, scenes }) =>
    [
      volume_id ?? kind,
      ...chapters.map(({ chapter_id }) => chapter_id),
      ...scenes.map(({ scene_id }) => scene_id),
    ].join(" "),
  );

test("interleaved volumes keep the narrative order and show planned scenes once", () => {
  const state = book(
    {},
    {
      volumes: [
        ...book().volumes,
        { context_id: "story", volume_id: "v3", title: "Quyển 3" },
      ],
      chapters: [
        chapter(1, "v1"),
        chapter(2, "v2"),
        chapter(3, null, null),
        chapter(4, "v1"),
        chapter(5, "v2"),
        chapter(6, "v2"),
      ],
      scenes: [...book().scenes, scene("s3", "v3")],
    },
  );
  assert.deepEqual(layout(board(state)), [
    "v1 c1",
    "v2 c2",
    "outside c3",
    "v1 c4 s1",
    "v2 c5 c6 s2",
    "v3 s3",
    "unallocated free",
  ]);
});

// Nghiệm thu P-G74 ca 5b: Quyển chưa có Chương đứng theo danh sách Quyển, không dồn xuống sau mọi Chương.
test("a volume without chapters stands right before the next volume that has some", () => {
  const volumes = ["v1", "v2", "v3", "v4"].map((volume_id) => ({
    context_id: "story",
    volume_id,
    title: volume_id,
  }));
  const planned = volumes.map(({ volume_id }) =>
    scene(`s-${volume_id}`, volume_id),
  );
  const order = (chapters, members = {}) => {
    const view = board(book(members, { volumes, chapters, scenes: planned }));
    return { rows: layout(view), arcs: ids(sortedArcs(view)) };
  };
  // Lập dàn ý ba Quyển, viết Quyển 3 trước; Quyển 4 không có Quyển nào sau nó nên ở cuối.
  assert.deepEqual(
    order([chapter(1, "v3"), chapter(2, "v3")], {
      late: ["c1"],
      last: ["s-v4"],
      second: ["s-v2"],
      first: ["s-v1"],
    }),
    {
      rows: ["v1 s-v1", "v2 s-v2", "v3 c1 c2 s-v3", "v4 s-v4"],
      arcs: ["first", "second", "late", "last"],
    },
  );
  // Chương ngoài Quyển giữ chỗ; Quyển kế bị xen kẽ thì đứng trước nhóm đầu của nó.
  assert.deepEqual(
    order([
      chapter(1, null, null),
      chapter(2, "v3"),
      chapter(3, "v1"),
      chapter(4, "v3"),
    ]).rows,
    ["outside c1", "v2 s-v2", "v3 c2", "v1 c3 s-v1", "v3 c4 s-v3", "v4 s-v4"],
  );
  assert.deepEqual(order([chapter(1, null, null)]).rows, [
    "outside c1",
    "v1 s-v1",
    "v2 s-v2",
    "v3 s-v3",
    "v4 s-v4",
  ]);
});

const SIX = {
  empty: [],
  free: ["free"],
  scene: ["s2"],
  thirteen: ["c13"],
  three: ["c3", "c4"],
  twelve: ["c14", "c12"],
};

test("arcs follow their first member, scenes where they are shown, empty ones last", () => {
  const view = board(book(SIX));
  assert.deepEqual(ids(sortedArcs(view)), [
    "three",
    "twelve",
    "thirteen",
    "scene",
    "free",
    "empty",
  ]);
  assert.deepEqual(ids(arcsInScope(view, "v2")), [
    "twelve",
    "thirteen",
    "scene",
  ]);
});

test("arcs with the same first member follow Vietnamese letter order", () => {
  const view = board(
    book({ Đò: ["c1"], Dốc: ["c1"], Ếch: ["c1"], Em: ["c1"] }),
  );
  assert.deepEqual(ids(sortedArcs(view)), ["Dốc", "Đò", "Em", "Ếch"]);
});

test("an arc whose members are all archived is sorted with the empty ones", () => {
  const state = archiveScene(book({ a: ["s1"], b: ["free"] }), "s1");
  assert.deepEqual(ids(sortedArcs(board(state))), ["b", "a"]);
});

test("a volume scope shows only the part of a crossing arc in that volume", () => {
  const state = book({ cross: ["c5", "c6", "c7", "s2"] });
  assert.deepEqual(memberIds(state, "cross"), ["c5", "c6", "c7", "s2"]);
  assert.deepEqual(memberIds(state, "cross", "v1"), ["c5", "c6"]);
  assert.deepEqual(memberIds(state, "cross", "v2"), ["c7", "s2"]);
});

test("ranges compare narrative places, not chapter numbers", () => {
  const state = book(
    {},
    {
      chapters: [
        chapter(1, "v1", 9),
        chapter(2, "v1", null),
        chapter(3, "v1", 4),
      ],
    },
  );
  const between = (from, to) =>
    chapterRange(board(state), from, to)?.map(({ chapter_id }) => chapter_id) ??
    null;
  assert.deepEqual(between("c1", "c3"), ["c1", "c2", "c3"]);
  assert.equal(between("c3", "c2"), null);
  assert.deepEqual(between("", ""), []);
  assert.deepEqual(between("c2", ""), ["c2"]);
  assert.deepEqual(between("", "c3"), ["c3"]);
});

function save(state, arc_id, title, removed = [], from = "", to = "") {
  const view = board(state);
  return saveArc(state, "story", arc_id, {
    arc_id,
    title,
    color: "red",
    ...memberChange(
      arcMembers(view, arc_id),
      new Set(removed),
      chapterRange(view, from, to),
    ),
  });
}

test("renaming keeps members, including an archived scene the list does not show", () => {
  const before = book({ gap: ["c12", "c14"], scenes: ["s1", "s2", "free"] });
  assert.deepEqual(memberIds(save(before, "gap", "Mới"), "gap"), [
    "c12",
    "c14",
  ]);
  const renamed = save(archiveScene(before, "s2"), "scenes", "Mới");
  assert.equal(renamed.members.length, before.members.length);
  assert.equal(board(renamed).arcs[1].title, "Mới");
  assert.equal(board(renamed).arcs[1].color, "red");
});

test("removing one member leaves the others; a range that covers it keeps it", () => {
  const state = book({ a: ["c12", "c14", "s2"] });
  assert.deepEqual(memberIds(save(state, "a", "a", ["c12"]), "a"), [
    "c14",
    "s2",
  ]);
  assert.deepEqual(memberIds(save(state, "a", "a", ["s2"]), "a"), [
    "c12",
    "c14",
  ]);
  const both = save(state, "a", "a", ["c12", "s2"], "c12", "c13");
  assert.deepEqual(memberIds(both, "a"), ["c12", "c13", "c14"]);
  assert.equal(both.members.length, 3);
});

test("a chapter inserted inside the span does not join the arc", () => {
  const state = save(book({ a: [] }), "a", "a", [], "c12", "c14");
  const inserted = {
    ...state,
    chapters: state.chapters.toSpliced(12, 0, chapter(99, "v2", null)),
  };
  assert.deepEqual(memberIds(inserted, "a"), ["c12", "c13", "c14"]);
});

test("archiving an arc keeps chapters, scenes and its members", () => {
  const before = book({ a: ["c1", "s1"] });
  const after = archiveArc(before, "a");
  assert.deepEqual(board(after).arcs, []);
  assert.deepEqual(layout(board(after)), layout(board(before)));
  assert.deepEqual(after.members, before.members);
});

test("a scene update writes all three fields", () => {
  const fields = { title: "Mới", summary: "Tóm", type_code: "rest" };
  const [updated] = board(updateScene(book(), "s2", fields)).volumes[1]
    .planned_scenes;
  assert.deepEqual(updated, { scene_id: "s2", arc_ids: [], ...fields });
});

test("a number span needs neighbours that all have numbers", () => {
  const view = board(book());
  const span = (...numbers) =>
    numberSpan(
      view,
      numbers.map((no) => view.chapters[no - 1]),
    );
  assert.deepEqual(span(12, 13, 14), { first: 12, last: 14 });
  assert.deepEqual(span(3), { first: 3, last: 3 });
  assert.equal(span(12, 14), null);
  assert.equal(span(), null);
  const unnumbered = board(book({}, { chapters: [chapter(1, "v1", null)] }));
  assert.equal(numberSpan(unnumbered, unnumbered.chapters), null);
});

// Bảng tối thiểu để xếp lại cảnh (phiếu P-F27): Quyển v1 có a, b; v2 trống; Chưa phân bổ có c, d, e.
const outline = () => ({
  volumes: [
    { volume_id: "v1", planned_scenes: ["a", "b"].map((id) => scene(id)) },
    { volume_id: "v2", planned_scenes: [] },
  ],
  chapters: [],
  unallocated: ["c", "d", "e"].map((id) => scene(id)),
});
const orderIn = (board) => [
  ...board.volumes.map(({ planned_scenes }) =>
    planned_scenes.map(({ scene_id }) => scene_id).join(""),
  ),
  board.unallocated.map(({ scene_id }) => scene_id).join(""),
];

test("a step moves past one neighbour and stops at both ends", () => {
  const board = outline();
  const step = (id, by, shown) => {
    const to = stepPosition(board, id, by, shown);
    return to && orderIn(placeScene(board, id, to))[2];
  };
  assert.equal(step("c", -1), null);
  assert.equal(step("c", 1), "dce");
  assert.equal(step("d", 1), "ced");
  assert.equal(step("e", 1), null);
  assert.equal(step("e", -1), "ced");
  // Đang lọc mà d khuất: qua hẳn dòng thấy được kế tiếp.
  const shown = ({ scene_id }) => scene_id !== "d";
  assert.equal(step("c", 1, shown), "dec");
  assert.equal(step("e", -1, shown), "ecd");
  assert.equal(stepPosition(board, "missing", 1), null);
});

test("moving a scene and sending it back restores every group", () => {
  const board = outline();
  for (const id of ["a", "b", "c", "d", "e"]) {
    const back = placeOfScene(board, id);
    const to = { volume_id: "v2", before_scene_id: null };
    const moved = placeScene(board, id, to);
    assert.equal(orderIn(moved)[1], id);
    assert.deepEqual(orderIn(placeScene(moved, id, back)), orderIn(board));
  }
  assert.deepEqual(orderIn(board), ["ab", "", "cde"]);
});

test("a move whose anchor, volume or scene is gone gives nothing", () => {
  const board = outline();
  const to = (volume_id, before_scene_id) => ({ volume_id, before_scene_id });
  assert.equal(placeScene(board, "a", to("v2", "c")), null);
  assert.equal(placeScene(board, "a", to("v9", null)), null);
  assert.equal(placeScene(board, "z", to(null, null)), null);
  assert.equal(placeScene(board, "a", to("v1", "a")), null);
});

test("the arc filter keeps story order and the chapter of a member scene", () => {
  const item = (id, scenes = []) => ({
    chapter_id: id,
    scenes: scenes.map((scene_id) => ({ scene_id })),
  });
  const groups = [
    {
      key: "one",
      chapters: [item("c1"), item("c2", ["s1", "s2"]), item("c3")],
      scenes: [scene("p1")],
    },
    { key: "two", chapters: [item("c4")], scenes: [] },
  ];
  const shown = groupsOf(groups, new Set(["c1", "s2"]));
  assert.equal(shown.length, 1);
  assert.deepEqual(shown[0].chapters, [item("c1"), item("c2", ["s2"])]);
  assert.deepEqual(shown[0].scenes, []);
});

test("amended members start from what the lost turn wrote", () => {
  const chapters = (...ids) => ids.map((chapter) => ({ chapter }));
  // Lúc mở hộp Arc có a, b. Lượt cũ thêm c, d và gỡ a; tác giả muốn thêm d, e và gỡ b.
  const from = { add: chapters("c", "d"), remove: chapters("a") };
  const to = { add: chapters("d", "e"), remove: chapters("b") };
  const next = amendMembers(from, to);
  assert.deepEqual(next, {
    add: chapters("e", "a"),
    remove: chapters("c", "b"),
  });
  assert.deepEqual(
    mergeMembers(
      { added: from.add, removed: from.remove },
      { added: next.add, removed: next.remove },
    ),
    { added: chapters("d", "e"), removed: chapters("b") },
  );
});

// Nghiệm thu P-F82, Phần 2: mười cảnh cùng đi vẫn đứng liền nhau và về đúng chỗ.
test("a batch keeps its order wherever it goes, and the steps back restore every place", () => {
  const board = readBoard(
    {
      ...book(),
      scenes: [
        ...["a", "b", "c", "d"].map((id) => scene(id, "v1")),
        ...["e", "f"].map((id) => scene(id, null)),
      ],
    },
    "tl",
  );
  const ids = ["b", "c", "e"];
  const order = (now) => [
    now.volumes[0].planned_scenes.map(({ scene_id }) => scene_id).join(""),
    now.unallocated.map(({ scene_id }) => scene_id).join(""),
  ];
  const back = stepsBack(board, ids);
  for (const [volume, spot, wanted] of [
    ["v1", "start", ["bcead", "f"]],
    ["v1", "end", ["adbce", "f"]],
    ["v1", { after: "a" }, ["abced", "f"]],
    [null, { after: "f" }, ["ad", "fbce"]],
    [null, "start", ["ad", "bcef"]],
  ]) {
    const steps = stepsTo(board, ids, volume, spot);
    const moved = placeScenes(board, steps);
    assert.deepEqual(order(moved), wanted);
    assert.equal(isPlaced(board, steps), false);
    assert.equal(isPlaced(moved, steps), true);
    assert.deepEqual(order(placeScenes(moved, back)), order(board));
  }
  assert.equal(stepsBack(board, ["a", "gone"]), null);
});
