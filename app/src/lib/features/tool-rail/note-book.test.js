// Sổ ghi chú (phiếu P-G01): gửi lại đúng lượt, không mất chữ đang gõ, không thành hai ghi chú.
import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

let server;
let NoteBook;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true, ws: false, watch: null },
    cacheDir: "node_modules/.cache/vite-note-book-test",
    optimizeDeps: { noDiscovery: true, include: [] },
    ssr: { optimizeDeps: { noDiscovery: true, include: [] } },
  });
  ({ NoteBook } = await server.ssrLoadModule(
    "/src/lib/features/tool-rail/note-book.ts",
  ));
});

after(() => server.close());

const TARGET = { revisionId: "r1", place: { kind: "doc" } };
const prepare = () => Promise.resolve(TARGET);
const row = (id, text, more) => ({
  id,
  text,
  done: false,
  anchor: null,
  createdUtcMs: 0,
  updatedUtcMs: 0,
  ...more,
});

// Kho giả: `faults` là lỗi của các lượt kế tiếp; «mất phản hồi» vẫn ghi rồi mới lỗi.
function vault(notes = []) {
  const calls = [];
  const faults = [];
  const rows = new Map(notes.map((note) => [note.id, note]));
  let ids = 0;
  const answer = async (call, run) => {
    calls.push(call);
    const fault = faults.shift();
    if (fault === "refused") throw fault;
    const result = run();
    if (fault) throw fault;
    return result;
  };
  const change = (id, next) => {
    rows.set(id, { ...rows.get(id), ...next });
    return rows.get(id);
  };
  const store = {
    newOpId: () => `op-${(ids += 1)}`,
    add: (opId, text, target) =>
      answer(["add", opId, text, target.revisionId], () =>
        change(opId, rows.get(opId) ?? row(opId, text)),
      ),
    update: (opId, id, next) =>
      answer(["update", opId, id, next], () => change(id, next)),
    remove: (opId, id) =>
      answer(["remove", opId, id], () => void rows.delete(id)),
    restore: (opId, note) =>
      answer(["restore", opId, note.id], () => change(note.id, note)),
    relink: (opId, id, target) =>
      answer(["relink", opId, id, target.revisionId], () => change(id, {})),
    canResend: (error) => error !== "refused",
  };
  return { book: new NoteBook(store, [...rows.values()]), calls, faults, rows };
}

// Ca 10: lượt đầu đã ghi mà mất phản hồi, rồi tác giả sửa chữ trước khi bấm lại.
test("adding again after a lost answer resends the first add, then the new text", async () => {
  const { book, calls, faults, rows } = vault();
  book.draft = "xem lại";
  faults.push("lost");
  assert.equal(await book.add(prepare), false);
  assert.equal(book.draft, "xem lại");
  assert.equal(book.dirty, true);
  book.draft = "xem lại mùi đèn";
  assert.equal(await book.add(prepare), true);
  assert.deepEqual(calls, [
    ["add", "op-1", "xem lại", "r1"],
    ["add", "op-1", "xem lại", "r1"],
    ["update", "op-2", "op-1", { text: "xem lại mùi đèn" }],
  ]);
  assert.deepEqual(
    [...rows.values()].map(({ text }) => text),
    ["xem lại mùi đèn"],
  );
  assert.deepEqual([book.draft, book.dirty, book.failure], ["", false, null]);
});

test("adding at another place after lost answers leaves one note, at the new place", async () => {
  const { book, calls, faults, rows } = vault();
  const at = (paragraph_id) => () =>
    Promise.resolve({
      revisionId: paragraph_id,
      place: { kind: "paragraph", paragraph_id },
    });
  book.draft = "cho đoạn một";
  faults.push("timeout");
  assert.equal(await book.add(at("p1")), false);
  book.draft = "cho đoạn ba";
  // Lượt bỏ ghi chú cũ cũng mất phản hồi: chữ còn ở ô, bấm nữa thì làm lại từ đầu.
  faults.push(undefined, "timeout");
  assert.equal(await book.add(at("p3")), false);
  assert.equal(book.draft, "cho đoạn ba");
  assert.equal(await book.add(at("p3")), true);
  assert.deepEqual(
    calls.map(([name, , subject, revision]) => [name, subject, revision]),
    [
      ["add", "cho đoạn một", "p1"],
      ["add", "cho đoạn một", "p1"],
      ["remove", "op-1", undefined],
      ["add", "cho đoạn một", "p1"],
      ["remove", "op-1", undefined],
      ["add", "cho đoạn ba", "p3"],
    ],
  );
  const texts = [...rows.values()].map(({ text }) => text);
  assert.deepEqual(texts, ["cho đoạn ba"]);
  assert.deepEqual(
    book.notes.map(({ text }) => text),
    texts,
  );
});

test("a refused add starts over with a new operation", async () => {
  const { book, calls, faults } = vault();
  book.draft = "một";
  faults.push("refused");
  await book.add(prepare);
  assert.equal(book.failure.error, "refused");
  await book.add(prepare);
  assert.deepEqual(
    calls.map(([, opId]) => opId),
    ["op-1", "op-2"],
  );
});

test("a second press while the first add is still going does nothing", async () => {
  const { book, calls } = vault();
  book.draft = "một";
  const first = book.add(prepare);
  assert.equal(await book.add(prepare), false);
  assert.equal(await first, true);
  assert.equal(calls.length, 1);
});

test("text typed while the add is on its way stays in the field", async () => {
  const { book } = vault();
  book.draft = "một";
  const adding = book.add(prepare);
  book.draft = "một và hai";
  await adding;
  assert.equal(book.draft, "một và hai");
});

// MHT-06: lượt chưa rõ kết quả đi trước, không đè giá trị mới hơn.
test("a write waits for the resend of the one that lost its answer", async () => {
  const { book, calls, faults, rows } = vault([row("n1", "một")]);
  faults.push("lost");
  assert.equal(await book.setDone("n1", true), false);
  assert.equal(await book.setDone("n1", false), true);
  assert.deepEqual(calls, [
    ["update", "op-1", "n1", { done: true }],
    ["update", "op-1", "n1", { done: true }],
    ["update", "op-2", "n1", { done: false }],
  ]);
  assert.equal(rows.get("n1").done, false);
  assert.equal(book.failure, null);
});

test("a failed edit keeps the field open and does not jump to another note", async () => {
  const { book, faults } = vault([row("n1", "một"), row("n2", "hai")]);
  await book.startEdit(book.notes[0]);
  book.editText = "một rưỡi";
  faults.push("refused");
  assert.equal(await book.startEdit(book.notes[1]), false);
  assert.deepEqual([book.editing, book.editText], ["n1", "một rưỡi"]);
  assert.equal(await book.startEdit(book.notes[1]), true);
  assert.deepEqual([book.editing, book.editText], ["n2", "hai"]);
  assert.equal(book.notes[0].text, "một rưỡi");
  assert.equal(book.dirty, false);
});

// Ca 5: Hoàn tác trả đúng hàng cũ.
test("undoing a removal returns the same row", async () => {
  const { book, rows } = vault([row("n1", "một", { done: true })]);
  const [note] = book.notes;
  await book.remove("n1");
  assert.deepEqual([book.notes, rows.size], [[], 0]);
  await book.restore(note);
  assert.deepEqual(book.notes, [note]);
});

// Ca 13: bỏ chữ thì không còn gì để hỏi.
test("discarding forgets the draft, the edit and the failed write", async () => {
  const { book, faults } = vault([row("n1", "một")]);
  book.draft = "nháp";
  await book.startEdit(book.notes[0]);
  book.editText = "khác";
  faults.push("lost");
  await book.setDone("n1", true);
  book.discard();
  assert.deepEqual(
    [book.dirty, book.draft, book.editing, book.failure],
    [false, "", undefined, null],
  );
});

test("a list read while a note is being added is read again", async () => {
  const { book } = vault();
  let reads = 0;
  let release;
  const held = new Promise((go) => (release = go));
  const loading = book.load(async () => {
    reads += 1;
    if (reads === 1) await held;
    return reads === 1 ? [] : [row("op-1", "một")];
  });
  book.draft = "một";
  await book.add(prepare);
  release();
  await loading;
  assert.equal(reads, 2);
  assert.equal(book.notes.length, 1);
});
