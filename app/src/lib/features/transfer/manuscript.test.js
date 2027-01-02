// Luật của màn nhập bản thảo (phiếu P-F66): hàng, gộp, đổi chỗ, câu số Chương, và phần chỉnh giữ lại khi đọc lại tệp.
import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

let server;
let model;
let labels;
let layout;
let targets;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true, hmr: false, ws: false, watch: null },
    cacheDir: "node_modules/.cache/vite-manuscript-test",
    optimizeDeps: { noDiscovery: true, include: [] },
    ssr: { optimizeDeps: { noDiscovery: true, include: [] } },
  });
  const load = (name) =>
    server.ssrLoadModule(`/src/lib/features/transfer/${name}.ts`);
  model = await load("manuscript");
  labels = await load("manuscript-labels");
  layout = await load("manuscript-layout");
  targets = await load("manuscript-target");
});
after(() => server.close());

const chapter = (source_number, extra = {}) => ({
  file: 0,
  volume: null,
  title: `Tên ${source_number}`,
  kind: "main",
  source_number: source_number === null ? null : String(source_number),
  words: 10,
  excerpt: `Chữ của ${source_number}.`,
  selected: true,
  title_exists: false,
  unplaced: false,
  ...extra,
});

const preview = (chapters, extra = {}) => ({
  files: [{ path: "D:\\a.docx", sha256: "a" }],
  split: { by: "heading", level: 1 },
  options: [],
  volumes: [],
  volumes_dropped: false,
  chapters,
  numbers: [],
  losses: [],
  has_blank_paragraphs: false,
  suggest_drop_blank: false,
  drop_blank_paragraphs: false,
  quote_style: null,
  ...extra,
});

const span = (from, to, extra) =>
  Array.from({ length: to - from + 1 }, (_, at) => chapter(from + at, extra));

const rowsOf = (shown, edits = model.NO_EDITS, first = 1, keeps = true) =>
  model.manuscriptRows(shown, edits, keeps && shown.volumes.length > 0, first);

const notesOf = (shown, edits, first, keeps) =>
  labels.numberNotes(
    model.numberChanges(rowsOf(shown, edits, first, keeps), shown.chapters),
  );

test("case 2c: says which numbers change, and where the file repeats or skips", () => {
  const shown = preview(span(41, 60));
  assert.deepEqual(notesOf(shown), [
    "Trong tệp là Chương 41–60, vào Lilikan thành Chương 1–20.",
  ]);
  assert.deepEqual(notesOf(shown, undefined, 41), []);
  assert.equal(model.suggestedFirst(rowsOf(shown), 99_999), 41);

  const messy = preview([1, 2, 2, 3, 6].map((number) => chapter(number)));
  assert.deepEqual(notesOf(messy), [
    "Trong tệp là Chương 1–6, vào Lilikan thành Chương 1–5.",
    "Trong tệp có số trùng: 2.",
    "Trong tệp có chỗ nhảy số: sau Chương 3 là Chương 6.",
  ]);
});

test("case 2c2: dropping or merging a chapter recounts the numbers", () => {
  const shown = preview(span(1, 5));
  assert.deepEqual(notesOf(shown), []);
  const dropped = model.withRow(model.NO_EDITS, 1, { dropped: true });
  assert.deepEqual(notesOf(shown, dropped), [
    "Trong tệp là Chương 1–5, vào Lilikan thành Chương 1–4.",
    "Trong tệp có chỗ nhảy số: sau Chương 1 là Chương 3.",
  ]);
  const merged = model.withRow(model.NO_EDITS, 4, { merged: true });
  assert.deepEqual(notesOf(shown, merged), [
    "Trong tệp là Chương 1–5, vào Lilikan thành Chương 1–4.",
  ]);
});

test("case 2c3: every volume that restarts from one has its own sentence", () => {
  const shown = preview(
    [...span(1, 30, { volume: 0 }), ...span(1, 30, { volume: 1 })],
    { volumes: ["Mùa mưa", "Mùa nắng"] },
  );
  assert.deepEqual(notesOf(shown), [
    "Quyển 2: Chương 1–30 thành Chương 31–60.",
  ]);
});

test("case 2c5: a joined chapter makes the later numbers smaller", () => {
  const shown = preview(["1-2", 3, 4].map((number) => chapter(number)));
  assert.deepEqual(notesOf(shown), [
    "Trong tệp là Chương 1–4, vào Lilikan thành Chương 1–3.",
    "Chương 1-2 trong tệp là một Chương, nên các Chương sau nhỏ đi một số.",
  ]);
  assert.deepEqual(model.sourceSpan("12a"), null);
  assert.deepEqual(model.sourceSpan("6-5"), null);
});

test("unnumbered rows, drafts and side stories stay out of the comparison", () => {
  const shown = preview([
    chapter(null, { kind: "draft", title: null }),
    chapter(null, { kind: "unnumbered", title: "Mở đầu" }),
    chapter(1),
    chapter(1, { kind: "side" }),
  ]);
  const rows = rowsOf(shown);
  assert.deepEqual(
    rows.map(({ number }) => number),
    [null, null, 1, 2],
  );
  assert.deepEqual(rows.map(labels.rowPlace), [
    "vào Bản thảo",
    "không số",
    "Chương 1",
    "Chương 2",
  ]);
  assert.equal(labels.rowTitle(rows[0]), "Phần đầu");
  assert.deepEqual(notesOf(shown), []);
});

test("case 3: merging follows the order and never loses text", () => {
  const shown = preview([
    chapter(null, { kind: "draft", title: null }),
    ...span(1, 3),
  ]);
  const can = (edits) => rowsOf(shown, edits).map(({ canMerge }) => canMerge);
  // «Phần đầu» vào Bản thảo nên Chương 1 không gộp vào đó.
  assert.deepEqual(can(), [false, false, true, true]);
  const dropped = model.withRow(model.NO_EDITS, 2, { dropped: true });
  assert.deepEqual(can(dropped), [false, false, false, false]);

  const merged = model.withRow(model.NO_EDITS, 3, { merged: true });
  const rows = rowsOf(shown, merged);
  assert.deepEqual(rows.at(-1).parts, [2, 3]);
  assert.deepEqual(model.importEdits(rows, shown, merged), {
    edits: [
      {
        chapter: 3,
        title: null,
        kind: null,
        selected: null,
        merge_into_previous: true,
      },
    ],
    order: [],
    volume_titles: [],
  });
  // Bỏ hàng đã gộp là bỏ cả hai Chương; lấy lại thì vẫn gộp.
  const gone = model.withRow(merged, 2, { dropped: true });
  assert.deepEqual(
    model
      .importEdits(rowsOf(shown, gone), shown, gone)
      .edits.map((edit) => [
        edit.chapter,
        edit.selected,
        edit.merge_into_previous,
      ]),
    [
      [2, false, false],
      [3, false, false],
    ],
  );
  const back = model.unmerged(merged, rows.at(-1));
  assert.equal(rowsOf(shown, back).length, 4);
});

test("case 3b: a row moves with what was merged into it, inside its volume only", () => {
  const shown = preview(
    [
      chapter(1, { volume: 0 }),
      chapter(2, { volume: 0 }),
      chapter(3, { volume: 0 }),
      chapter(1, { volume: 1 }),
    ],
    { volumes: ["A", "B"] },
  );
  const merged = model.withRow(model.NO_EDITS, 2, { merged: true });
  const moved = model.moved(merged, rowsOf(shown, merged), 1, -1);
  assert.deepEqual(moved.order, [1, 2, 0, 3]);
  assert.deepEqual(
    rowsOf(shown, moved).map(({ index, number }) => [index, number]),
    [
      [1, 1],
      [0, 2],
      [3, 3],
    ],
  );
  const last = rowsOf(shown, moved).at(-1);
  assert.equal(last.canRaise, false);
  assert.equal(model.moved(moved, rowsOf(shown, moved), 3, -1), moved);
  assert.deepEqual(
    model.importEdits(rowsOf(shown, moved), shown, moved).order,
    [1, 2, 0, 3],
  );

  // Đích không chứa Quyển thì đổi được khắp lượt; đổi đích lại thì mỗi Chương về Quyển của nó.
  const loose = rowsOf(shown, model.NO_EDITS, 1, false);
  const across = model.moved(model.NO_EDITS, loose, 3, -1);
  assert.deepEqual(across.order, [0, 1, 3, 2]);
  assert.deepEqual(
    rowsOf(shown, across).map(({ index }) => index),
    [0, 1, 2, 3],
  );
});

test("case 3c: Shift picks a range, Ctrl adds one, and only the picked rows stay", () => {
  const shown = preview(span(1, 6));
  const rows = rowsOf(shown);
  let selection = model.picked(model.NO_SELECTION, rows, 1, "range");
  assert.deepEqual(selection, { rows: [1], anchor: 1 });
  selection = model.picked(selection, rows, 3, "range");
  assert.deepEqual(selection.rows, [1, 2, 3]);
  // Khoảng Shift luôn tính từ đầu cố định, kéo ngược lại thì thu về.
  selection = model.picked(selection, rows, 0, "range");
  assert.deepEqual(selection.rows, [0, 1]);
  selection = model.picked(selection, rows, 5, "toggle");
  selection = model.picked(selection, rows, 0, "toggle");
  assert.deepEqual(selection.rows, [1, 5]);

  const gone = model.withRow(model.NO_EDITS, 1, { dropped: true });
  const only = model.onlyRows(gone, rowsOf(shown, gone), new Set([1, 5]));
  assert.deepEqual(
    rowsOf(shown, only).map(({ dropped }) => dropped),
    [true, false, true, true, true, false],
  );
});

test("case 4b: only chapters still being imported count as known", () => {
  const shown = preview([
    chapter(1, { title_exists: true }),
    chapter(2, { title_exists: true }),
    chapter(3),
  ]);
  const known = (edits) =>
    model.knownRows(rowsOf(shown, edits)).map(({ index }) => index);
  assert.deepEqual(known(), [0, 1]);
  const dropped = model.withRow(model.NO_EDITS, 0, { dropped: true });
  assert.deepEqual(known(dropped), [1]);
});

test("case 4, 4d: the end of a story is offered only when nothing has volumes", () => {
  const form = targets.emptyTarget("story");
  const place = (volumes, fileVolumes, chosen = null) =>
    targets.placeOf({ ...form, place: chosen }, { volumes }, fileVolumes);
  assert.equal(place([], 0), "story_end");
  assert.equal(place([{}], 0), "new_volume");
  assert.equal(place([], 2), "new_volume");
  assert.equal(place([], 1), "new_volume");
  assert.equal(place([], 0, "new_volume"), "new_volume");
  assert.equal(place([], 2, "story_end"), "story_end");
});

test("case 3e: says which unnumbered chapters went to the end, until they are placed", () => {
  const aside = (title) =>
    chapter(null, { title, kind: "unnumbered", unplaced: true });
  const shown = preview([
    chapter(1),
    chapter(2),
    aside("Khúc giữa"),
    aside("Thư"),
    chapter(null, { title: "Vĩ thanh", kind: "unnumbered" }),
    chapter(3, { kind: "side" }),
  ]);
  const note = (edits) =>
    labels.unplacedNote(model.unplacedRows(rowsOf(shown, edits)));
  assert.equal(
    note(),
    "2 Chương không số đặt ở cuối vì tên tệp không ghi vị trí: Khúc giữa, Thư.",
  );
  const one = "1 Chương không số đặt ở cuối vì tên tệp không ghi vị trí: Thư.";
  const raised = model.moved(model.NO_EDITS, rowsOf(shown), 2, -1);
  assert.equal(note(raised), one);
  // Hai Chương chưa có chỗ đổi chỗ cho nhau thì vẫn đứng cuối.
  const swapped = model.moved(model.NO_EDITS, rowsOf(shown), 3, -1);
  assert.match(note(swapped), /^2 Chương .*: Thư, Khúc giữa\.$/);
  const edit = (change) => note(model.withRow(model.NO_EDITS, 2, change));
  assert.equal(edit({ dropped: true }), one);
  assert.equal(edit({ kind: "main" }), one);
  assert.equal(edit({ merged: true }), one);
  assert.match(edit({ title: "Giữa dòng" }), /: Giữa dòng, Thư\.$/);
  const many = preview([
    chapter(1),
    ...Array.from({ length: 7 }, (_, at) => aside(`K${at}`)),
  ]);
  assert.match(
    labels.unplacedNote(model.unplacedRows(rowsOf(many))),
    /: K0, K1, K2, K3, K4 và 2 Chương nữa\.$/,
  );
});

test("case 2d: a renamed volume is sent with the import", () => {
  const shown = preview(
    [chapter(1, { volume: 0 }), chapter(1, { volume: 1 })],
    { volumes: ["Một", "Hai"] },
  );
  const edits = model.withVolume(model.NO_EDITS, 1, "Mùa gặt");
  assert.deepEqual(
    model.importEdits(rowsOf(shown, edits), shown, edits).volume_titles,
    [null, "Mùa gặt"],
  );
});

test("case 2, 9: edits follow the chapters that are still there", () => {
  const before = preview(span(1, 4));
  let edits = model.withRow(model.NO_EDITS, 1, { title: "Bến mới" });
  edits = model.withRow(edits, 2, { dropped: true });
  edits = model.withRow(edits, 3, { merged: true });
  // Tệp có thêm một Chương ở đầu: mọi vị trí lùi một.
  const added = preview([chapter(0), ...span(1, 4)]);
  const carried = model.carriedEdits(before, edits, added);
  assert.deepEqual(carried.rows, {
    2: { title: "Bến mới" },
    3: { dropped: true },
    4: { merged: true },
  });
  // Chương 2 không còn, và một Chương mới chen vào giữa 3 và 4: thôi gộp.
  const other = preview([
    chapter(1),
    chapter(3),
    chapter("3a", { title: "Chen giữa" }),
    chapter(4),
  ]);
  assert.deepEqual(model.carriedEdits(before, edits, other).rows, {
    1: { dropped: true },
    3: { merged: false },
  });
  // Đổi ô dòng trống chỉ đổi chữ đầu: giữ nguyên mọi thứ, kể cả thứ tự.
  const moved = model.moved(edits, rowsOf(before, edits), 1, -1);
  const blank = preview(
    before.chapters.map((item) => ({ ...item, excerpt: "Khác." })),
  );
  assert.equal(model.carriedEdits(before, moved, blank), moved);
});

test("chapters with the same name are told apart by their text, then by order", () => {
  const same = (excerpt) => chapter(null, { title: "Mưa", excerpt });
  const before = preview([same("A."), same("B."), same("C.")]);
  const edits = model.withRow(model.NO_EDITS, 2, { title: "Tạnh" });
  const reordered = preview([same("C."), same("A."), same("B."), chapter(9)]);
  assert.deepEqual(model.carriedEdits(before, edits, reordered).rows, {
    0: { title: "Tạnh" },
  });
  const rewritten = preview([same("X."), same("Y."), same("Z."), chapter(9)]);
  assert.deepEqual(model.carriedEdits(before, edits, rewritten).rows, {
    2: { title: "Tạnh" },
  });
});

test("case 2c2: inserting into a volume numbers from that place on", () => {
  const book = (id, volume_id, kind_id = "main") => ({
    chapter_id: id,
    volume_id,
    kind_id,
  });
  const story = {
    volumes: [
      { volume_id: "one", title: "" },
      { volume_id: "two", title: "" },
      { volume_id: "three", title: "" },
    ],
    chapters: [
      book("a", "one"),
      book("b", "one", "side"),
      book("c", "one"),
      book("d", "three"),
      book("e", "three"),
    ],
    mainKinds: new Set(["main"]),
    firstNumber: 41,
  };
  const at = (place) => targets.placementOf(story, place);
  assert.deepEqual(at("story_end"), { first: 45, later: null });
  assert.deepEqual(at("new_volume"), { first: 45, later: null });
  assert.deepEqual(at("one"), { first: 43, later: [43, 44] });
  // Quyển trống đứng sau Quyển trước nó, như P-G74.
  assert.deepEqual(at("two"), { first: 43, later: [43, 44] });
  assert.equal(
    labels.laterNote(at("one"), 20),
    "Chương 43–44 đang có trong Truyện thành Chương 63–64.",
  );
  assert.equal(labels.laterNote(at("one"), 0), null);
});

test("case 5: the numbers Lilikan writes itself are not a loss", () => {
  const loss = (kind, count) => ({ kind, count });
  assert.deepEqual(labels.lossTexts([loss("number_label", 60)]), []);
  assert.deepEqual(
    labels.lossTexts([loss("image", 12), loss("comment", 3), loss("new", 1)]),
    ["12 ảnh", "3 bình luận", "1 mục khác"],
  );
});

test("case 6: every refused file says what to do next", () => {
  const error = (code, detail = null) => ({
    code,
    retry: false,
    detail,
    fields: null,
  });
  const unreadable = (reason) =>
    labels.manuscriptError(
      error("io.unreadable", JSON.stringify({ reason, message: "x" })),
    );
  assert.match(labels.manuscriptError(error("io.legacy_encoding")), /Unicode/);
  assert.match(unreadable("legacy_doc"), /\.docx/);
  assert.match(unreadable("encrypted"), /mật khẩu/);
  assert.match(unreadable("limit"), /Tách thành vài tệp/);
  assert.match(unreadable("wrong_format"), /lưu thành tệp mới/);
  assert.equal(unreadable("xml_depth"), unreadable("wrong_format"));
  assert.equal(unreadable("target_lost"), null);
  assert.equal(labels.manuscriptError(error("io.unreadable", "chữ")), null);
});

test("case 6c: the sentence names the broken file when several were chosen", () => {
  const paths = ["D:\\Sách\\Bến 1.docx", "D:\\Sách\\Bến 2.docx"];
  const named = (field, list = paths) =>
    labels.namingFile(
      "Tệp hỏng.",
      {
        code: "io.unreadable",
        retry: false,
        detail: null,
        fields: field === null ? null : [{ field, reason_key: "invalid" }],
      },
      list,
    );
  assert.equal(named("files:0"), "«Bến 1.docx»: Tệp hỏng.");
  assert.equal(named("files:1"), "«Bến 2.docx»: Tệp hỏng.");
  for (const other of [null, "files", "files:2", "edits"])
    assert.equal(named(other), "Tệp hỏng.", String(other));
  // Một tệp, hay chưa biết đã chọn gì, thì câu không đổi.
  assert.equal(named("files:0", paths.slice(0, 1)), "Tệp hỏng.");
  assert.equal(named("files:0", []), "Tệp hỏng.");
});

test("case 10: only the rows in view are drawn, and the focused one stays", () => {
  const shown = preview(span(1, 3000));
  const rows = rowsOf(shown);
  const lines = layout.linesOf(rows, 5);
  const last = lines.at(-1);
  assert.equal(
    last.top + last.height,
    3000 * layout.ROW_HEIGHT + layout.EXCERPT_HEIGHT,
  );
  const drawn = layout.visibleLines(lines, 60_000, 480, "row-0");
  assert.ok(drawn.length < 16, `${drawn.length} rows`);
  assert.equal(drawn[0].key, "row-0");
});

test("the first number is a whole number the core accepts", () => {
  assert.equal(labels.parseFirst(" 41 "), 41);
  assert.equal(labels.parseFirst("1.000"), 1000);
  assert.equal(labels.parseFirst("0"), 0);
  for (const wrong of ["", "-1", "1.5", "100.000", "bốn"])
    assert.equal(labels.parseFirst(wrong), null, wrong);
});
