// Chữ của ô khi một người giữ nhiều điều (phiếu P-G54).
import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

let server;
let labels;
let model;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true },
    // Thư mục đệm riêng và không gom phụ thuộc: các bộ thử chạy song song tranh nhau đổi tên `deps_ssr` trên Windows.
    cacheDir: "node_modules/.cache/vite-proposition-labels-test",
    optimizeDeps: { noDiscovery: true, include: [] },
    ssr: { optimizeDeps: { noDiscovery: true, include: [] } },
  });
  const load = (name) =>
    server.ssrLoadModule(`/src/lib/features/propositions/${name}.ts`);
  labels = await load("labels");
  model = await load("propositions");
});

after(() => server.close());

const answer = (answer_id, text, is_final) => ({ answer_id, text, is_final });
const QUESTION = {
  answers: [
    answer("tu", "Dì Tư", true),
    answer("nam", "Chú Năm", true),
    answer("ba", "Bác Ba", false),
    answer("dung", "Dũng", false),
  ],
};
const is = (answer_id, level = "believe") => ({
  answer_id,
  negated: false,
  level,
  basis: "heard",
});
const not = (answer_id, level) => ({ ...is(answer_id, level), negated: true });
const cell = (verdict, held, beliefs, known = 0, total = 2) => ({
  verdict,
  held,
  level: null,
  basis: null,
  shown: held,
  pretends: false,
  beliefs,
  score: { known, total },
});

test("every held answer is named, in the order of the question", () => {
  const read = (...args) => labels.heldText(QUESTION, cell(...args));
  const open = { doubt: null };
  for (const [expected, ...args] of [
    ["Dì Tư", "partial", is("tu"), [is("tu")], 1],
    ["Dì Tư, Chú Năm", "known", is("tu"), [is("nam"), is("tu")], 2],
    ["Dì Tư · tin nhầm Bác Ba", "partial", is("tu"), [is("ba"), is("tu")], 1],
    ["Bác Ba, Dũng", "wrong", is("ba"), [is("dung"), is("ba")]],
    [
      "Chú Năm, Dũng",
      open,
      is("nam"),
      [is("dung", "doubt"), is("nam", "doubt")],
    ],
    [
      "Dũng · đã loại Bác Ba",
      open,
      is("dung"),
      [not("ba"), is("dung", "doubt")],
    ],
    [
      "Dì Tư · nghi Dũng",
      "partial",
      is("tu"),
      [is("tu"), is("dung", "doubt")],
      1,
    ],
    ["Không phải Bác Ba", "partial", not("ba"), [not("ba")]],
    ["Không phải Bác Ba, Dũng", "partial", not("ba"), [not("dung"), not("ba")]],
    ["Dì Tư, Chú Năm", "known", "truth", [], 2],
    ["Dì Tư, Chú Năm · tin nhầm Bác Ba", "partial", "truth", [is("ba")], 2],
    ["Chưa rõ", "unknown", "unknown", []],
  ])
    assert.equal(read(...args), expected);
});

test("the count shows only between none and all", () => {
  const label = (verdict, known, total) =>
    labels.verdictLabel({ verdict, score: { known, total } });
  assert.equal(label("partial", 1, 2), "Biết một phần (1 trên 2)");
  assert.equal(
    label("right_for_wrong_reason", 1, 3),
    "Đúng, căn cứ sai (1 trên 3)",
  );
  assert.equal(label("partial", 0, 2), "Biết một phần");
  assert.equal(label("partial", 2, 2), "Biết một phần");
  assert.equal(label("known", 1, 1), "Biết");
  assert.equal(labels.verdictLabel({ verdict: "partial" }), "Biết một phần");
});

test("pretending a part of what is known is still shown", () => {
  const known = cell("known", is("nam"), [is("tu"), is("nam")], 2);
  assert.equal(labels.shownText(QUESTION, known), "");
  const pretending = { ...known, pretends: true };
  assert.equal(labels.shownText(QUESTION, pretending), "Ngoài mặt: Chú Năm");
});

test("history explains the belief that just came in, not the main one", () => {
  const board = {
    people: [{ id: "lan", name: "Lan", note: "" }],
    profiles: [],
  };
  const turn = (turn_id, kind) => ({
    key: turn_id,
    turn: { turn_id, kind, from: ["lan"], to: [], hidden: false },
    scene: null,
    state: "ready",
  });
  const saw = { ...is("tu", "know"), basis: "witness" };
  const first = { ...cell("partial", saw, [saw], 1), level: "know" };
  const second = { ...first, beliefs: [saw, is("ba")] };
  const columns = [
    { ...turn("t1", "witness"), step: { cells: [first] } },
    { ...turn("t2", "say"), step: { cells: [second] } },
    { ...turn("t3", "say"), step: { cells: [second] } },
  ];
  const entries = model.historyOf(columns, 0);
  assert.deepEqual(
    entries.map((entry) => labels.causeText(board, entry)),
    ["tận mắt chứng kiến", "nghe Lan nói"],
  );
});
