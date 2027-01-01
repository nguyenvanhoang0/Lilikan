// Bộ thử mốc cuối phiên (phiếu P-F44): phiên có sửa thì khép có đúng một mốc ở bản cuối, kể cả khi chữ đã tự lưu hết;
// phiên không sửa thì không gắn mốc cho bản của phiên trước. Chuỗi lượt lưu ở `session-saves.json` được bộ thử adapter
// (`src-tauri/src/tests/session_end.rs`) chạy lại trên lõi thật.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";
import { nodeClock } from "../../../tests/support/sample-ipc.js";

const scenarios = JSON.parse(
  await readFile(
    new URL(
      "../../../tests/fixtures/p-f44/session-saves.json",
      import.meta.url,
    ),
    "utf8",
  ),
);

let server;
let session;
let PARAMS;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true },
  });
  session = await server.ssrLoadModule("/src/lib/workspace/writing-session.ts");
  ({ PARAMS } = await server.ssrLoadModule("/src/lib/types/gen/params.ts"));
});

after(() => server.close());

const target = { context_id: "c", doc_id: "d" };
const LAST_NIGHT = "Bản tối qua";
const content = (text) => ({
  type: "doc",
  content: [{ type: "paragraph", content: [{ type: "text", text }] }],
});
const textOf = (doc) => doc.content[0].content[0].text;
const failure = (code, retry) => ({ code, retry, detail: null, fields: null });

// Lõi giả theo luật của `ed_doc_save`: chữ giống bản đang có thì không ra revision, `session_end` gắn mốc cho bản
// đang có nếu bản đó chưa có mốc, gửi lại cùng `op_id` trả kết quả cũ. Bản mở ra là của tối qua, chưa có mốc (app sập).
// `faults`: mỗi phần tử áp cho một lượt gọi. `before` là lỗi trước khi ghi, `after` là đã ghi mà mất phản hồi, `silent`
// là không bao giờ trả lời, `hold` là ghi xong nhưng chờ `release()`.
function core() {
  let current = { id: "r0", key: JSON.stringify(content(LAST_NIGHT)) };
  const ops = new Map();
  const book = {
    saves: [],
    marks: [],
    revisions: ["r0"],
    points: 0,
    faults: [],
    release: () => undefined,
  };
  function write(req) {
    const known = ops.get(req.op_id);
    if (known) return known;
    if (req.expected_rev !== current.id) throw failure("conflict.stale", false);
    const key = JSON.stringify(req.content);
    if (key !== current.key) {
      current = { id: `r${book.revisions.length}`, key };
      book.revisions.push(current.id);
    }
    if (req.save_kind === "session_end" && !book.marks.includes(current.id))
      book.marks.push(current.id);
    const res = { revision_id: current.id };
    ops.set(req.op_id, res);
    return res;
  }
  book.commands = {
    async edDocSave(req) {
      book.saves.push(structuredClone(req));
      const fault = book.faults.shift();
      if (fault?.silent) return new Promise(() => undefined);
      if (fault?.before) throw fault.before;
      const res = write(req);
      if (fault?.after) throw fault.after;
      if (fault?.hold)
        await new Promise((resolve) => {
          book.release = resolve;
        });
      return res;
    },
    async edResumeSet(req) {
      book.points += 1;
      return { point: req.point };
    },
    cfgDiagMark: () => Promise.resolve({ accepted: true }),
    cfgActivityMark: () => Promise.resolve({ accepted: true }),
  };
  return book;
}

function start(book) {
  const seen = { errors: [], asked: 0, editable: [] };
  const writing = session.startWriting({
    commands: book.commands,
    target,
    opened: {
      revision_id: "r0",
      version_id: "v0",
      can_edit: true,
      content: content(LAST_NIGHT),
      resume: null,
      resume_relocated: false,
      fallback: null,
      lost_version_id: null,
      language_tag: "vi",
    },
    readCaret: () => ({ paragraph_id: "p1", offset: 1 }),
    setEditable: (value) => seen.editable.push(value),
    onError: (error) => seen.errors.push(error.code),
    onCloseBlocked: () => {
      seen.asked += 1;
    },
  });
  return { writing, seen };
}

const kinds = (book) => book.saves.map(({ save_kind }) => save_kind);
const newRevisions = (book) => book.revisions.length - 1;

// Gõ rồi chờ nhịp tự lưu ghi xong.
async function typeAndRest(clock, writing, text) {
  writing.change(content(text));
  await clock.advance(PARAMS.luu.tu_luu_lang);
}

for (const scenario of scenarios) {
  test(`P-F44 the saves of a session: ${scenario.name}`, async (t) => {
    const clock = nodeClock(t);
    const book = core();
    const { writing, seen } = start(book);
    for (const text of scenario.typed) await typeAndRest(clock, writing, text);
    if (scenario.waiting !== null) writing.change(content(scenario.waiting));
    assert.equal(await session.endActiveSession(), true);
    assert.deepEqual(
      book.saves.map((req) => ({
        save_kind: req.save_kind,
        text: textOf(req.content),
      })),
      scenario.saves,
    );
    assert.equal(newRevisions(book), scenario.new_revisions);
    assert.deepEqual(
      book.marks,
      scenario.marks === 0 ? [] : [book.revisions.at(-1)],
    );
    assert.deepEqual(seen.errors, []);
  });
}

test("P-F44 case 1: closing the window marks what was already saved", async (t) => {
  const clock = nodeClock(t);
  const book = core();
  const { writing } = start(book);
  await typeAndRest(clock, writing, "Viết");
  assert.equal(await session.requestWindowClose(), true);
  assert.deepEqual(book.marks, ["r1"]);
  session.cancelWindowClose();
});

test("P-F44: a save on its way when the session ends still gets its mark", async () => {
  const book = core();
  book.faults.push({ hold: true });
  const { writing } = start(book);
  writing.change(content("Đang bay"));
  const saved = writing.flush();
  await new Promise(setImmediate);
  const ended = writing.end();
  await new Promise(setImmediate);
  assert.deepEqual(kinds(book), ["manual"]);
  book.release();
  assert.equal(await ended, true);
  await saved;
  assert.deepEqual(kinds(book), ["manual", "session_end"]);
  assert.deepEqual(book.marks, ["r1"]);
});

test("P-F44 case 4: text that cannot be saved keeps the session, and is marked once it is saved", async () => {
  const book = core();
  book.faults.push({ before: failure("db.busy", true) });
  const { writing, seen } = start(book);
  writing.change(content("Chưa lưu"));
  assert.equal(await writing.end(), false);
  assert.deepEqual(seen.errors, ["db.busy"]);
  assert.equal(writing.hasUnsaved, true);
  assert.deepEqual(book.marks, []);
  assert.equal(await writing.end(), true);
  assert.equal(book.saves[1].op_id, book.saves[0].op_id);
  assert.equal(newRevisions(book), 1);
  assert.deepEqual(book.marks, ["r1"]);
});

test("P-F44 case 4: a closing save resent after a lost reply is not marked a second time", async () => {
  const book = core();
  const { writing } = start(book);
  writing.change(content("Một"));
  await writing.flush();
  book.faults.push({ after: failure("db.busy", true) });
  writing.change(content("Một hai"));
  assert.equal(await writing.end(), false);
  // Tác giả ở lại, bấm Thử lại, rồi rời mà không gõ thêm.
  await writing.retry();
  assert.equal(await writing.end(), true);
  assert.deepEqual(kinds(book), ["manual", "session_end", "session_end"]);
  assert.equal(book.saves[2].op_id, book.saves[1].op_id);
  assert.deepEqual(book.marks, ["r2"]);
});

for (const error of [
  failure("db.busy", true),
  failure("internal.bug", false),
  failure("conflict.edit_rights", false),
]) {
  test(`P-F44 case 4b: ${error.code} on the mark alone never holds the author back`, async () => {
    const book = core();
    const { writing, seen } = start(book);
    writing.change(content("Đã lưu"));
    await writing.flush();
    book.faults.push({ before: error });
    assert.equal(await session.requestWindowClose(), true);
    assert.deepEqual(kinds(book), ["manual", "session_end"]);
    assert.deepEqual(seen, { errors: [], asked: 0, editable: [false] });
    assert.ok(book.points > 0);
    session.cancelWindowClose();
  });
}

test("P-F44 case 4b: a silent core gets one mark request, then the document is left", async (t) => {
  const clock = nodeClock(t);
  const book = core();
  const { writing, seen } = start(book);
  await typeAndRest(clock, writing, "Đã lưu");
  book.faults.push({ silent: true });
  const points = book.points;
  let ended = null;
  const ending = session.endActiveSession().then((ok) => {
    ended = ok;
  });
  // Xả chuỗi Promise để lượt ghi mốc đi trước khi tính hạn chờ.
  await clock.advance(0);
  await clock.advance(PARAMS.luu.cho_ket_qua_toi_da - 1);
  assert.equal(ended, null);
  // Điểm Viết tiếp không chờ lượt ghi mốc.
  assert.equal(book.points, points + 2);
  assert.equal(writing.hasUnsaved, false);
  await clock.advance(1);
  await ending;
  assert.equal(ended, true);
  assert.deepEqual(kinds(book), ["auto", "session_end"]);
  assert.deepEqual(seen.errors, []);
  assert.equal(seen.asked, 0);
});

test("P-F44 case 5: a mark written without a reply stays one", async () => {
  const book = core();
  const { writing } = start(book);
  writing.change(content("Đã lưu"));
  await writing.flush();
  book.faults.push({ after: failure("internal.bug", false) });
  assert.equal(await writing.end(), true);
  assert.deepEqual(kinds(book), ["manual", "session_end"]);
  assert.deepEqual(book.marks, ["r1"]);
});

test("P-F44 case 5: text the author gives up leaves no mark", async () => {
  const book = core();
  book.faults.push({ before: failure("vault.read_only", false) });
  const { writing } = start(book);
  writing.change(content("Bỏ"));
  assert.equal(await writing.end(), false);
  session.dropActiveSession();
  assert.equal(await writing.end(), true);
  assert.deepEqual(kinds(book), ["auto"]);
  assert.deepEqual(book.marks, []);
});
