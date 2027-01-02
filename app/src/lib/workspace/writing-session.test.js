// Bộ thử phiên viết (phiếu P-B10): cổng kết phiên theo 17 §5.2 (khóa vùng viết, chốt `session_end` và chờ kết
// quả; lỗi thì mở lại và giữ chữ), điểm Viết tiếp cho Doc và không gian, đường đóng cửa sổ, đối chiếu SD-02.
import assert from "node:assert/strict";
import { after, before, mock, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";
import { nodeClock } from "../../../tests/support/sample-ipc.js";

let server;
let session;
let diagnostics;
let runtime;
let gate;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true },
  });
  session = await server.ssrLoadModule("/src/lib/workspace/writing-session.ts");
  diagnostics = await server.ssrLoadModule("/src/lib/workspace/diagnostics.ts");
  runtime = await server.ssrLoadModule("/src/lib/bridge/runtime.ts");
  gate = await server.ssrLoadModule("/src/lib/workspace/pending-saves.ts");
});

after(() => server.close());

const target = { context_id: "c", doc_id: "d" };
const opened = {
  revision_id: "r0",
  version_id: "v0",
  can_edit: true,
  content: { type: "doc", content: [] },
  resume: null,
  resume_relocated: false,
  fallback: null,
  lost_version_id: null,
  language_tag: "vi",
};
const busy = { code: "db.busy", retry: true, detail: null, fields: null };
const tick = () => new Promise((resolve) => setTimeout(resolve, 0));

// Bộ lệnh ghi lại mọi lượt gọi theo thứ tự; `fail` đặt lỗi cho lượt kế của từng lệnh, `hold` giữ lượt lưu kế.
function recordingCommands() {
  const log = [];
  const saves = [];
  const points = [];
  const marks = [];
  const activity = [];
  const fail = { save: [], point: [], activity: [] };
  const held = [];
  // Điểm đã ghi bền theo cấp (lượt `edResumeSet` thành công); là điểm đọc được nếu tiến trình bị ngắt lúc này.
  const persisted = new Map();
  const heldPoints = [];
  let holdNextSave = false;
  // Chỉ số của lượt ghi điểm sẽ bị giữ (theo thứ tự gọi), `null` là không giữ.
  let holdPointAt = null;
  let revision = 0;
  return {
    log,
    saves,
    points,
    marks,
    activity,
    fail,
    held,
    persisted,
    heldPoints,
    holdSave() {
      holdNextSave = true;
    },
    // Giữ lượt ghi điểm thứ `skip + 1` kể từ bây giờ (bỏ qua `skip` lượt, ví dụ lượt đầu bị lỗi).
    holdPoint(skip = 0) {
      holdPointAt = points.length + skip;
    },
    commands: {
      async edDocSave(req) {
        log.push("save");
        saves.push(req);
        if (holdNextSave) {
          holdNextSave = false;
          await new Promise((resolve) => held.push(resolve));
        }
        const error = fail.save.shift();
        if (error) throw error;
        revision += 1;
        return { revision_id: `r${revision}` };
      },
      async edResumeSet(req) {
        log.push(`point:${req.scope.kind}`);
        points.push(req);
        if (points.length - 1 === holdPointAt) {
          holdPointAt = null;
          await new Promise((resolve) => heldPoints.push(resolve));
        }
        const error = fail.point.shift();
        if (error) throw error;
        persisted.set(req.scope.kind, req.point);
        return { point: req.point };
      },
      cfgDiagMark(req) {
        log.push("mark");
        marks.push(req.observation);
        return Promise.resolve({ accepted: true });
      },
      cfgActivityMark(req) {
        log.push("activity");
        activity.push(req);
        const error = fail.activity.shift();
        if (error) return Promise.reject(error);
        return Promise.resolve({ accepted: true });
      },
    },
  };
}

function open(commands, extra = {}) {
  const editable = [];
  const errors = [];
  const writing = session.startWriting({
    commands,
    target,
    opened,
    readCaret: () => ({ paragraph_id: "p1", offset: 4 }),
    setEditable: (value) => editable.push(value),
    onError: (error) => errors.push(error.code),
    ...extra,
  });
  return { writing, editable, errors };
}

const content = (text) => ({
  type: "doc",
  content: [{ type: "paragraph", content: [{ type: "text", text }] }],
});

test("end locks the editor, saves session_end, then records the doc and space points", async () => {
  const { log, saves, points, commands } = recordingCommands();
  const { writing, editable } = open(commands);
  writing.change(content("chữ"));
  const results = await Promise.all([writing.end(), writing.end()]);

  assert.deepEqual(results, [true, true]);
  // Khóa trước khi gửi lượt chốt; thành công thì không mở lại (C8).
  assert.deepEqual(editable, [false]);
  // Phiên chưa ghi ra bản nào: chữ đi trước bằng `auto`, rồi tới lượt ghi mốc (P-F44).
  assert.deepEqual(log, ["save", "save", "point:doc", "point:space"]);
  assert.deepEqual(
    saves.map((req) => [req.save_kind, req.expected_rev, req.pane_id]),
    [
      ["auto", "r0", session.MAIN_PANE_ID],
      ["session_end", "r1", session.MAIN_PANE_ID],
    ],
  );
  for (const req of points) {
    assert.equal(req.workspace_key, session.WORKSPACE_KEY);
    assert.deepEqual(req.point, {
      target,
      version_id: "v0",
      revision_id: "r1",
      caret: { paragraph_id: "p1", offset: 4 },
      scroll_ratio: null,
    });
  }
  // Phiên đã khép: cổng không còn phiên để chốt.
  assert.equal(await session.endActiveSession(), true);
  assert.equal(saves.length, 2);
});

test("a session without a durable edit records only the doc point", async () => {
  const { log, commands } = recordingCommands();
  const { writing } = open(commands);
  assert.equal(await writing.end(), true);
  assert.deepEqual(log, ["point:doc"]);
});

test("a retryable save error cancels the end, unlocks and keeps the text", async () => {
  const { saves, points, fail, commands } = recordingCommands();
  fail.save.push(busy);
  const { writing, editable, errors } = open(commands);
  writing.change(content("chưa lưu"));

  assert.equal(await writing.end(), false);
  assert.deepEqual(editable, [false, true]);
  assert.deepEqual(errors, ["db.busy"]);
  assert.equal(points.length, 0);
  assert.equal(writing.hasUnsaved, true);

  // Lần chốt kế gửi lại nguyên lượt, cùng `op_id` (MHT-06), rồi ghi mốc và khép phiên.
  assert.equal(await session.endActiveSession(), true);
  assert.deepEqual(
    saves.map((req) => req.save_kind),
    ["auto", "auto", "session_end"],
  );
  assert.equal(saves[1].op_id, saves[0].op_id);
  assert.deepEqual(saves[1].content, content("chưa lưu"));
});

test("end waits for a slow save before it resolves", async () => {
  const recorder = recordingCommands();
  recorder.holdSave();
  const { writing } = open(recorder.commands);
  writing.change(content("chậm"));
  let settled = false;
  const ending = writing.end().then((ok) => {
    settled = ok;
  });
  await tick();
  assert.equal(recorder.held.length, 1);
  assert.equal(settled, false);
  assert.equal(recorder.points.length, 0);
  recorder.held[0]();
  await ending;
  assert.equal(settled, true);
});

test("the resume caret is the one taken with the content sent to save", async () => {
  const recorder = recordingCommands();
  recorder.holdSave();
  let caret = { paragraph_id: "p1", offset: 2 };
  const { writing } = open(recorder.commands, { readCaret: () => caret });
  writing.change(content("Đoạn đầu"));
  const ending = writing.end();
  await tick();
  // Con trỏ đổi sau khi bản nội dung đã gửi đi (C4).
  caret = { paragraph_id: "p2", offset: 0 };
  recorder.held[0]();
  await ending;
  for (const req of recorder.points) {
    assert.deepEqual(req.point.caret, { paragraph_id: "p1", offset: 2 });
  }
});

test("a retryable resume write is resent with the same op_id before the end resolves", async () => {
  const { points, fail, commands } = recordingCommands();
  const { writing } = open(commands);
  writing.change(content("chữ"));
  fail.point.push(null, busy);
  assert.equal(await writing.end(), true);
  const spaces = points.filter((req) => req.scope.kind === "space");
  assert.equal(spaces.length, 2);
  assert.equal(spaces[1].op_id, spaces[0].op_id);
});

// Bất biến 7: từ yêu cầu đóng tới khi cửa sổ bị hủy hoặc thao tác đóng bị hủy, cửa sổ ở trạng thái đang đóng.
// Sau lần đóng thành công đầu tiên, mô-đun ở trạng thái cửa sổ đã hủy: các ca cần điều hướng đứng trước đây.
test("while the window is closing, navigation is refused even after the session has ended", async () => {
  const { log, commands } = recordingCommands();
  let releaseMark = () => undefined;
  commands.cfgDiagMark = () =>
    new Promise((resolve) => {
      releaseMark = () => resolve({ accepted: true });
    });
  const measure = new diagnostics.ResumeMeasure(commands, "automatic");
  measure.settle("right_doc_right_position", true);
  measure.useful();
  const { writing } = open(commands);
  writing.change(content("A"));
  let closed = null;
  void session.requestWindowClose().then((value) => {
    closed = value;
  });
  await tick();
  // Phiên A đã chốt; cửa sổ còn chờ mẫu SD-02 (R3-01): không được rời Doc, không mở phiên mới.
  // Phiên chưa ghi ra bản nào: chữ đi trước bằng `auto`, rồi tới lượt ghi mốc (P-F44).
  assert.deepEqual(log, ["save", "save", "point:doc", "point:space"]);
  try {
    assert.equal(closed, null);
    assert.equal(await session.endActiveSession(), false);
    assert.equal(session.isWindowClosing(), true);
  } finally {
    releaseMark();
  }
  await tick();
  assert.equal(closed, true);
  session.cancelWindowClose();
});

test("the discard question keeps the window closing and locked until the author keeps writing", async () => {
  const { fail, commands } = recordingCommands();
  fail.save.push(busy);
  let asked = 0;
  const { writing, editable } = open(commands, {
    onCloseBlocked: () => {
      asked += 1;
    },
  });
  writing.change(content("chưa lưu"));
  assert.equal(await session.requestWindowClose(), false);
  assert.equal(await session.requestWindowClose(), false);
  assert.equal(asked, 1);
  // Đang hỏi: cửa sổ vẫn đang đóng, vùng viết khóa, không rời Doc.
  assert.deepEqual(editable, [false, true, false]);
  assert.equal(await session.endActiveSession(), false);
  // Tác giả chọn Tiếp tục viết: thao tác đóng bị hủy.
  session.cancelWindowClose();
  assert.deepEqual(editable, [false, true, false, true]);
  assert.equal(await session.endActiveSession(), true);
});

// P-G11 ca 6c: bỏ phiên để thay kho hỏng. Khung gỡ sau đó gọi `end()`, và lượt đang hẹn thử lại, đều không được
// gửi chữ đã bỏ vào kho vừa phục hồi.
test("a dropped session never saves again, even when its frame ends it later", async () => {
  const { fail, saves, commands } = recordingCommands();
  fail.save.push(busy);
  const { writing } = open(commands);
  writing.change(content("chưa lưu"));
  assert.equal(await session.endActiveSession(), false);
  const sent = saves.length;
  session.dropActiveSession();
  assert.equal(session.hasActiveSession(), false);
  assert.equal(await writing.end(), true);
  assert.equal(saves.length, sent);
});

test("closing sends the pending SD-02 sample with first_useful_ms null before the window goes", async () => {
  const { log, marks, commands } = recordingCommands();
  const measure = new diagnostics.ResumeMeasure(commands, "automatic");
  measure.settle("right_doc_right_position", true);
  open(commands);
  assert.equal(await session.requestWindowClose(), true);
  assert.deepEqual(log, ["point:doc", "mark"]);
  assert.equal(marks[0].kind, "resume");
  assert.equal(marks[0].result, "right_doc_right_position");
  assert.equal(typeof marks[0].editable_ms, "number");
  assert.equal(marks[0].first_useful_ms, null);
});

test("closing after a failed save keeps the window; the next request asks to discard", async () => {
  const { saves, fail, commands } = recordingCommands();
  fail.save.push(busy);
  let asked = 0;
  const { writing, editable } = open(commands, {
    onCloseBlocked: () => {
      asked += 1;
    },
  });
  writing.change(content("chưa lưu"));
  assert.equal(await session.requestWindowClose(), false);
  assert.deepEqual(editable, [false, true]);
  assert.equal(asked, 0);
  // Lưu vẫn chưa xong: lần đóng kế hỏi bỏ phần chưa lưu, không gửi lượt lưu mới.
  assert.equal(await session.requestWindowClose(), false);
  assert.equal(asked, 1);
  assert.equal(saves.length, 1);
  writing.dispose();
});

// Chờ hết việc đang xếp (Promise, setImmediate không bị giả lập), dùng khi `setTimeout` bị giả lập.
async function settle() {
  for (let round = 0; round < 20; round += 1) {
    await new Promise((resolve) => setImmediate(resolve));
  }
}

test("a late duplicate success of an earlier save does not move the resume point back", async (t) => {
  mock.timers.enable({ apis: ["setTimeout", "Date"] });
  t.after(() => mock.timers.reset());
  const { points, commands } = recordingCommands();
  let releaseFirst = () => undefined;
  let call = 0;
  commands.edDocSave = (req) => {
    call += 1;
    if (call === 1) {
      return new Promise((resolve) => {
        releaseFirst = () => resolve({ revision_id: "rA" });
      });
    }
    return Promise.resolve({ revision_id: call === 2 ? "rA" : "rB" });
  };
  let caret = { paragraph_id: "p1", offset: 3 };
  const { writing } = open(commands, { readCaret: () => caret });
  writing.change(content("abc"));
  mock.timers.tick(1500);
  await settle();
  // Quá hạn chờ: gửi lại cùng `op_id`, lượt gửi lại thành công trước.
  mock.timers.tick(15000);
  await settle();
  caret = { paragraph_id: "p1", offset: 6 };
  writing.change(content("abcdef"));
  mock.timers.tick(1500);
  await settle();
  // Phản hồi đầu của lượt A về muộn, sau lượt B (R2-01).
  releaseFirst();
  await settle();
  const spaces = points.filter((req) => req.scope.kind === "space");
  assert.deepEqual(
    spaces.map((req) => [req.point.revision_id, req.point.caret.offset]),
    [
      ["rA", 3],
      ["rB", 6],
    ],
  );
  writing.dispose();
});

test("a save that keeps the revision is not a durable edit", async () => {
  const { log, commands } = recordingCommands();
  // Nội dung không đổi: lõi trả lại `expected_rev` (R2-02).
  commands.edDocSave = (req) => {
    log.push("save");
    return Promise.resolve({ revision_id: req.expected_rev });
  };
  const { writing } = open(commands);
  writing.change(content(""));
  assert.equal(await writing.end(), true);
  assert.deepEqual(log, ["save", "point:doc"]);
});

test("closing waits for an SD-02 sample already sent and still in flight", async () => {
  const { commands } = recordingCommands();
  let releaseMark = () => undefined;
  commands.cfgDiagMark = () =>
    new Promise((resolve) => {
      releaseMark = () => resolve({ accepted: true });
    });
  const measure = new diagnostics.ResumeMeasure(commands, "automatic");
  measure.settle("right_doc_right_position", true);
  measure.useful();
  open(commands);
  let closed = null;
  const first = session.requestWindowClose();
  // Hai yêu cầu đóng chồng nhau chờ cùng một Promise (R2-03).
  assert.equal(session.requestWindowClose(), first);
  void first.then((value) => {
    closed = value;
  });
  await tick();
  assert.equal(closed, null);
  releaseMark();
  assert.equal(await first, true);
});

// Nghiệm thu P-B13, bất biến 3: hộp xác nhận đóng đang mở thì yêu cầu đóng mới chỉ đưa focus về hộp.
test("a close request while the discard question is open only brings it back, without a new wait", async (t) => {
  mock.timers.enable({ apis: ["setTimeout", "Date"] });
  t.after(() => mock.timers.reset());
  const { log, fail, commands } = recordingCommands();
  fail.save.push(busy);
  let asked = 0;
  const { writing } = open(commands, {
    onCloseBlocked: () => {
      asked += 1;
    },
  });
  writing.change(content("chưa lưu"));
  assert.equal(await session.requestWindowClose(), false);
  assert.equal(await session.requestWindowClose(), false);
  assert.equal(asked, 1);
  // Tự lưu gửi lại và thành công trong lúc hộp còn mở (R4-01): phiên hết phần chưa lưu.
  mock.timers.tick(15000);
  await settle();
  assert.equal(writing.hasUnsaved, false);
  const calls = log.length;
  // Hộp đang mở: không chốt, không ghi điểm, không chờ mẫu; chỉ gọi lại để nơi dùng đưa focus về hộp.
  assert.equal(await session.requestWindowClose(), false);
  assert.equal(asked, 2);
  assert.equal(log.length, calls);
  assert.equal(session.isWindowClosing(), true);
  session.cancelWindowClose();
  assert.equal(session.isWindowClosing(), false);
  writing.dispose();
});

// Nghiệm thu P-B13, bất biến 1–2: hủy thao tác đóng làm yêu cầu đang chờ mẫu SD-02 mất hiệu lực.
test("keeping writing invalidates a close request still waiting for SD-02", async () => {
  const { commands } = recordingCommands();
  let releaseMark = () => undefined;
  commands.cfgDiagMark = () =>
    new Promise((resolve) => {
      releaseMark = () => resolve({ accepted: true });
    });
  const measure = new diagnostics.ResumeMeasure(commands, "automatic");
  measure.settle("right_doc_right_position", true);
  measure.useful();
  open(commands);
  const pending = session.requestWindowClose();
  await tick();
  assert.equal(session.isWindowClosing(), true);
  session.cancelWindowClose();
  releaseMark();
  // Yêu cầu cũ mất hiệu lực: không được hủy cửa sổ.
  assert.equal(await pending, false);
  assert.equal(session.isWindowClosing(), false);

  // Yêu cầu mới sau khi hủy có thế hệ mới và đóng bình thường.
  open(commands);
  assert.equal(await session.requestWindowClose(), true);
  session.cancelWindowClose();
});

// Nghiệm thu P-B13, bất biến 2: đường bỏ phần chưa lưu cũng kiểm thế hệ ngay trước khi hủy cửa sổ.
test("discarding closes only while no cancel happened during the SD-02 wait", async () => {
  const { commands } = recordingCommands();
  let releaseMark = () => undefined;
  commands.cfgDiagMark = () =>
    new Promise((resolve) => {
      releaseMark = () => resolve({ accepted: true });
    });
  const measure = new diagnostics.ResumeMeasure(commands, "automatic");
  measure.settle("right_doc_right_position", true);
  measure.useful();
  open(commands);
  const discarded = session.discardAndClose();
  await tick();
  session.cancelWindowClose();
  releaseMark();
  assert.equal(await discarded, false);

  open(commands);
  assert.equal(await session.discardAndClose(), true);
});

test("the window close event goes through the gate: kept on error, confirm next, destroyed after success", async () => {
  // Bridge Tauri mô phỏng: ghi lệnh IPC, giữ callback của sự kiện đóng cửa sổ.
  const ipc = [];
  const callbacks = [];
  globalThis.window = globalThis;
  globalThis.__TAURI_INTERNALS__ = {
    metadata: {
      currentWindow: { label: "main" },
      currentWebview: { windowLabel: "main", label: "main" },
    },
    transformCallback: (callback) => callbacks.push(callback) - 1,
    invoke: (command, args) => {
      ipc.push(command === "plugin:event|emit" ? args.event : command);
      return Promise.resolve(0);
    },
  };
  await runtime.onWindowCloseRequested(session.requestWindowClose);
  let requestId = 0;
  const closeRequested = async () => {
    callbacks[0]({
      event: "lilikan://close-requested",
      id: 0,
      payload: ++requestId,
    });
    await tick();
  };
  const refusal = ["lilikan://close-acknowledged", "lilikan://close-cancelled"];

  const recorder = recordingCommands();
  recorder.fail.save.push(busy);
  let asked = 0;
  const { writing, editable } = open(recorder.commands, {
    onCloseBlocked: () => {
      asked += 1;
    },
  });
  writing.change(content("chưa lưu"));
  await closeRequested();
  assert.deepEqual(ipc, ["plugin:event|listen", ...refusal]);
  assert.deepEqual(editable, [false, true]);
  await closeRequested();
  assert.equal(asked, 1);
  assert.deepEqual(ipc, ["plugin:event|listen", ...refusal, ...refusal]);
  writing.dispose();

  // IPC chậm: cửa sổ chỉ bị hủy sau khi lượt chốt có kết quả.
  const slow = recordingCommands();
  slow.holdSave();
  const second = open(slow.commands);
  second.writing.change(content("chậm"));
  await closeRequested();
  assert.deepEqual(second.editable, [false]);
  const closing = [
    "plugin:event|listen",
    ...refusal,
    ...refusal,
    "lilikan://close-acknowledged",
  ];
  assert.deepEqual(ipc, closing);
  slow.held[0]();
  await tick();
  assert.deepEqual(ipc, [...closing, "lilikan://close-finished"]);
  delete globalThis.__TAURI_INTERNALS__;
  delete globalThis.window;
});

for (const [caseNumber, acknowledgementMs] of [
  [1, 40],
  [3, 2999],
]) {
  test(`B16-${caseNumber} acknowledges native close before saving`, async (t) => {
    const clock = nodeClock(t);
    const events = [];
    const callbacks = [];
    globalThis.window = globalThis;
    globalThis.__TAURI_INTERNALS__ = {
      metadata: { currentWindow: { label: "main" } },
      transformCallback: (callback) => callbacks.push(callback) - 1,
      invoke(command, args) {
        if (
          command === "plugin:event|emit" &&
          args.event === "lilikan://close-acknowledged"
        ) {
          events.push(["acknowledge", args.payload]);
          return new Promise((resolve) =>
            setTimeout(resolve, acknowledgementMs),
          );
        }
        if (
          command === "plugin:event|emit" &&
          args.event === "lilikan://close-finished"
        ) {
          events.push(["finished", args.payload]);
        }
        return Promise.resolve(0);
      },
    };
    const recorder = recordingCommands();
    const save = recorder.commands.edDocSave;
    recorder.commands.edDocSave = (request) => {
      events.push([request.save_kind]);
      return save(request);
    };
    recorder.holdSave();
    const { writing } = open(recorder.commands);
    t.after(() => {
      writing.dispose();
      delete globalThis.__TAURI_INTERNALS__;
      delete globalThis.window;
    });
    await runtime.onWindowCloseRequested(session.requestWindowClose);

    writing.change(content("Đợi xác nhận đóng"));
    const requestId = 31;
    callbacks[0]({ id: 0, payload: requestId });
    await clock.advance(0);
    const beforeAck = [...events];
    await clock.advance(acknowledgementMs);
    await clock.advance(3000 - acknowledgementMs);
    const atDeadline = [...events];
    await clock.advance(8000 - 3000);
    recorder.held[0]();
    await clock.advance(0);

    const sent = [["acknowledge", requestId], ["auto"]];
    assert.deepEqual(beforeAck, sent);
    assert.deepEqual(atDeadline, sent);
    assert.deepEqual(events, [
      ["acknowledge", requestId],
      ["auto"],
      ["session_end"],
      ["finished", { id: requestId, discard: false }],
    ]);
  });
}

test("B16-13 a page that responds after the deadline never destroys the native window", async (t) => {
  const clock = nodeClock(t);
  const callbacks = [];
  const destroyed = [];
  const completed = [];
  globalThis.window = globalThis;
  globalThis.__TAURI_INTERNALS__ = {
    metadata: { currentWindow: { label: "main" } },
    transformCallback: (callback) => callbacks.push(callback) - 1,
    invoke(command, args) {
      if (command === "plugin:window|destroy") destroyed.push(command);
      if (
        command === "plugin:event|emit" &&
        args.event === "lilikan://close-finished"
      ) {
        completed.push(args.payload);
      }
      return Promise.resolve(0);
    },
  };
  t.after(() => {
    delete globalThis.__TAURI_INTERNALS__;
    delete globalThis.window;
  });
  let settled = false;
  await runtime.onWindowCloseRequested(async () => {
    settled = true;
    return true;
  });

  // Adapter đã ẩn cửa sổ ở 3.000 ms và vẫn chờ bộ ghi khi trang xử lý tin đóng muộn.
  await clock.advance(3100);
  callbacks[0]({ id: 0, payload: 31 });
  await clock.advance(0);
  assert.equal(settled, true);
  assert.deepEqual(destroyed, []);
  assert.deepEqual(completed, [{ id: 31, discard: false }]);
});

test("startup without a space point reports missing_context once", async () => {
  const { marks, commands } = recordingCommands();
  commands.edResumeGet = () =>
    Promise.resolve({
      point: null,
      reason: null,
      recent: [],
      resume_relocated: false,
      fallback: null,
      lost_version_id: null,
      language_tag: "vi",
      point_source: null,
    });
  assert.equal(await session.findStartupResume(commands), null);
  assert.equal(marks.length, 1);
  assert.equal(marks[0].kind, "resume");
  assert.equal(marks[0].entry, "automatic");
  assert.equal(marks[0].result, "missing_context");
  assert.equal(marks[0].editable_ms, null);
});

test("a failed startup read is an error, not a missing point", async () => {
  const { marks, commands } = recordingCommands();
  commands.edResumeGet = () => Promise.reject(busy);
  await assert.rejects(session.findStartupResume(commands), busy);
  assert.deepEqual(
    marks.map((mark) => mark.result),
    ["open_failed"],
  );
});

test("resume results follow the fallback, anchor and caret placement", async () => {
  const { commands } = recordingCommands();
  const point = {
    target,
    version_id: "v0",
    revision_id: "r0",
    caret: { paragraph_id: "p1", offset: 2 },
    scroll_ratio: null,
  };
  commands.edResumeGet = () =>
    Promise.resolve({
      point,
      reason: null,
      recent: [],
      resume_relocated: false,
      fallback: null,
      lost_version_id: null,
      language_tag: "vi",
      point_source: "saved_point",
    });
  const resume = await session.findStartupResume(commands);
  assert.equal(resume.fallback, false);
  assert.deepEqual(resume.caret, { paragraph_id: "p1", offset: 2 });
  assert.equal(
    session.resumeResult(resume, "exact"),
    "right_doc_right_position",
  );
  assert.equal(
    session.resumeResult(resume, "clamped"),
    "right_doc_wrong_position",
  );
  assert.equal(
    session.resumeResult(resume, "missing"),
    "right_doc_default_position",
  );
  assert.equal(session.resumeResult(resume, null), "right_doc_no_anchor");
  assert.equal(
    session.resumeResult({ ...resume, relocated: true }, null),
    "right_doc_default_position",
  );
  assert.equal(
    session.resumeResult({ ...resume, fallback: true }, "exact"),
    "fallback_doc",
  );
});

// Nghiệm thu P-B12: Doc dự phòng từ khung chính (lõi trả `reason: null`) được tính là `fallback_doc`.
test("a point taken from the main pane is a fallback resume", async () => {
  const { marks, commands } = recordingCommands();
  commands.edResumeGet = () =>
    Promise.resolve({
      point: {
        target,
        version_id: "v0",
        revision_id: "r0",
        caret: null,
        scroll_ratio: null,
      },
      reason: null,
      recent: [],
      resume_relocated: false,
      fallback: null,
      lost_version_id: null,
      language_tag: "vi",
      point_source: "main_pane",
    });
  const resume = await session.findStartupResume(commands);
  assert.equal(resume.fallback, true);
  assert.equal(session.resumeResult(resume, null), "fallback_doc");
  resume.measure.settle(session.resumeResult(resume, null), true);
  resume.measure.useful();
  await tick();
  assert.deepEqual(
    marks.map((mark) => mark.result),
    ["fallback_doc"],
  );
});

// Nghiệm thu P-B14: dấu của lượt lưu thành công đi qua `cfg_activity_mark` kèm Doc và revision của lượt đó,
// theo thứ tự, tuổi không âm; lượt chưa có kết quả gửi lại nguyên văn, cùng `op_id` (MHT-06).
test("marks of a successful save are sent with its revision and resent unchanged", async () => {
  session.cancelWindowClose();
  const { log, activity, fail, commands } = recordingCommands();
  const { writing } = open(commands);
  fail.activity.push(busy);
  const now = performance.now();
  writing.change(content("Xin chào"), [
    { kind: "typing", at: now - 1_000, added: 1, removed: 0 },
    { kind: "typing", at: now, added: 1, removed: 0 },
  ]);
  assert.equal(await writing.end(), true);
  for (let turn = 0; turn < 5; turn += 1) await tick();

  assert.equal(log.filter((entry) => entry === "activity").length, 2);
  // Lượt gửi lại cùng `op_id` chỉ khác `age_ms` (Hợp đồng giao tiếp §2; duyệt #93 C2).
  const withoutAges = (req) => ({
    ...req,
    marks: req.marks.map(({ age_ms: _age, ...mark }) => mark),
  });
  assert.deepEqual(withoutAges(activity[1]), withoutAges(activity[0]));
  const [req] = activity;
  assert.equal(req.doc_id, target.doc_id);
  assert.equal(req.revision_id, "r1");
  assert.deepEqual(
    req.marks.map((mark) => [mark.kind, mark.added, mark.removed]),
    [
      ["typing", 1, 0],
      ["typing", 1, 0],
    ],
  );
  assert.ok(req.marks.every((mark) => mark.age_ms >= 0));
  assert.ok(req.marks[0].age_ms >= req.marks[1].age_ms + 1_000);
});

// Bộ lệnh dấu có phản hồi điều khiển được: mỗi lượt gọi ghi mốc `performance.now` lúc gọi và chờ `release`.
function heldActivity(commands, clock) {
  const calls = [];
  commands.cfgActivityMark = (req) =>
    new Promise((resolve) => {
      calls.push({
        req,
        sentAt: clock(),
        release: () => resolve({ accepted: true }),
      });
    });
  return calls;
}

// Duyệt vòng 1 #93 C2 và Nên sửa (ca kết hợp): hai lượt lưu, phản hồi dấu của lượt 1 chậm, rồi chuyển Doc.
// `age_ms` tính tại từng lượt gọi IPC; lô của Doc sau chỉ đi khi lô trước đã có kết quả (MHT-06).
test("mark ages are taken at each IPC call, in order across saves and a doc switch", async (t) => {
  // Ca trước có thể để cửa sổ ở trạng thái đang đóng (cửa sổ thật đã bị hủy).
  session.cancelWindowClose();
  mock.timers.enable({ apis: ["setTimeout", "Date"] });
  t.after(() => mock.timers.reset());
  let now = 0;
  t.mock.method(performance, "now", () => now);
  const advance = async (ms) => {
    now += ms;
    mock.timers.tick(ms);
    await settle();
  };
  const { commands } = recordingCommands();
  const calls = heldActivity(commands, () => now);
  const first = open(commands).writing;
  first.change(content("Gió"), [
    { kind: "typing", at: 500, added: 1, removed: 0 },
  ]);
  await advance(1_500);
  assert.equal(calls.length, 1);
  assert.equal(calls[0].req.marks[0].age_ms, 1_000);
  // Thao tác lúc 10.000 ms, lượt lưu 2 xong lúc 11.500 ms; phản hồi lô 1 về lúc 15.000 ms.
  await advance(8_500);
  first.change(content("Gió lại"), [
    { kind: "typing", at: 10_000, added: 1, removed: 0 },
  ]);
  await advance(1_500);
  assert.equal(calls.length, 1);
  await advance(3_500);
  calls[0].release();
  await settle();
  assert.equal(calls.length, 2);
  assert.equal(calls[1].sentAt, 15_000);
  assert.equal(calls[1].req.marks[0].age_ms, 5_000);
  // Chuyển Doc khi lô 2 chưa có kết quả: lô của Doc mới đi sau lô 2.
  assert.equal(await session.endActiveSession(), true);
  const second = session.startWriting({
    commands,
    target: { context_id: "c", doc_id: "e" },
    opened,
    readCaret: () => null,
    setEditable: () => undefined,
  });
  second.change(content("Mưa"), [
    { kind: "typing", at: now, added: 1, removed: 0 },
  ]);
  await advance(1_500);
  assert.equal(calls.length, 2);
  calls[1].release();
  await settle();
  assert.equal(calls.length, 3);
  assert.equal(calls[2].req.doc_id, "e");
  assert.equal(calls[2].req.marks[0].age_ms, 1_500);
  calls[2].release();
  await settle();
  second.dispose();
});

// Duyệt vòng 1 #93 B14-Q5 (17 §5.2 bất biến 5): cổng đóng gửi dấu đang chờ một lượt và chờ tối đa
// `[luu] cho_ket_qua_toi_da`; hết hạn thì bỏ và vẫn đóng.
test("closing sends pending marks once and waits for them at most cho_ket_qua_toi_da", async (t) => {
  // Ca trước có thể để cửa sổ ở trạng thái đang đóng (cửa sổ thật đã bị hủy).
  session.cancelWindowClose();
  mock.timers.enable({ apis: ["setTimeout", "Date"] });
  t.after(() => mock.timers.reset());
  const { commands } = recordingCommands();
  const calls = heldActivity(commands, () => 0);
  const { writing } = open(commands);
  writing.change(content("Gió"), [
    { kind: "typing", at: performance.now(), added: 1, removed: 0 },
  ]);
  let closed = null;
  void session.requestWindowClose().then((value) => {
    closed = value;
  });
  await settle();
  assert.equal(calls.length, 1);
  assert.equal(closed, null);
  mock.timers.tick(14_999);
  await settle();
  assert.equal(closed, null);
  mock.timers.tick(1);
  await settle();
  assert.equal(closed, true);
  assert.equal(calls.length, 1);
  // Dọn chuỗi dấu cho các ca sau.
  calls[0].release();
  await settle();
  session.cancelWindowClose();
});

// Duyệt vòng 2 #93, Nên sửa (Hợp đồng giao tiếp §2): lượt gửi lại cùng `op_id` khi đồng hồ đã tiến giữ nguyên
// mã, Doc, revision, thứ tự và số đếm; chỉ `age_ms` của từng dấu tăng đúng bằng thời gian đã trôi.
test("a resend after the clock moved changes only the ages, by the elapsed time", async (t) => {
  session.cancelWindowClose();
  let now = 2_000;
  t.mock.method(performance, "now", () => now);
  const { commands } = recordingCommands();
  const calls = [];
  commands.cfgActivityMark = (req) => {
    calls.push(req);
    // Lượt đầu trả lỗi có thể thử sau 700 ms; lượt gửi lại thành công.
    if (calls.length === 1) {
      return new Promise((_resolve, reject) => {
        setTimeout(() => {
          now += 700;
          reject(busy);
        }, 0);
      });
    }
    return Promise.resolve({ accepted: true });
  };
  const { writing } = open(commands);
  writing.change(content("Gió lại"), [
    { kind: "typing", at: 500, added: 1, removed: 0 },
    { kind: "delete", at: 1_500, added: 0, removed: 1 },
  ]);
  assert.equal(await writing.end(), true);
  for (let turn = 0; turn < 10; turn += 1) await tick();

  assert.equal(calls.length, 2);
  const [first, resend] = calls;
  assert.equal(resend.op_id, first.op_id);
  assert.equal(resend.doc_id, first.doc_id);
  assert.equal(resend.revision_id, first.revision_id);
  assert.deepEqual(
    resend.marks.map(({ kind, added, removed }) => [kind, added, removed]),
    first.marks.map(({ kind, added, removed }) => [kind, added, removed]),
  );
  assert.deepEqual(
    first.marks.map((mark) => mark.age_ms),
    [1_500, 500],
  );
  assert.deepEqual(
    resend.marks.map((mark) => mark.age_ms),
    [2_200, 1_200],
  );
});

// Phiếu P-B18: vị trí của điểm Viết tiếp là vị trí chụp lúc editor giao nội dung cho phiên (`change()`), đi cùng
// bản đó qua gửi, gửi lại và kết phiên (17 §5.2 bất biến 3, 6a). `readCaret` giả đi trước nội dung là lúc editor
// đã đổi mà chưa báo (từ đang soạn qua IME, hay bất kỳ độ trễ nào giữa vị trí và nội dung).

// Bản Doc nhiều đoạn có `id`, như nội dung editor gửi lưu.
const paragraphs = (...blocks) => ({
  type: "doc",
  content: blocks.map(([id, text]) => ({
    type: "paragraph",
    attrs: { id },
    content: text === "" ? [] : [{ type: "text", text }],
  })),
});

// Ghi lại nội dung của từng revision lõi trả, để đối chiếu điểm với bản đã lưu.
function withSavedContent(recorder) {
  const saved = new Map();
  const save = recorder.commands.edDocSave;
  recorder.commands.edDocSave = async (req) => {
    const res = await save(req);
    saved.set(res.revision_id, req.content);
    return res;
  };
  return saved;
}

// Bất biến 1 của phiếu: mọi điểm đã ghi trỏ vào đoạn có trong revision của nó, `offset` (UTF-16) không vượt đoạn.
function assertPointsWithinSaved(points, saved) {
  for (const { point } of points) {
    const doc =
      point.revision_id === "r0"
        ? opened.content
        : saved.get(point.revision_id);
    assert.ok(doc, `no saved content for ${point.revision_id}`);
    const block = doc.content.find(
      (node) => node.attrs?.id === point.caret.paragraph_id,
    );
    assert.ok(
      block,
      `${point.caret.paragraph_id} is not in ${point.revision_id}`,
    );
    const length = (block.content ?? []).reduce(
      (sum, node) => sum + node.text.length,
      0,
    );
    assert.ok(
      point.caret.offset <= length,
      `offset ${point.caret.offset} is past ${point.caret.paragraph_id} (${length}) in ${point.revision_id}`,
    );
  }
}

const caretsOf = (points) =>
  points.map((req) => [req.scope.kind, req.point.revision_id, req.point.caret]);
const at = (paragraphId, offset) => ({ paragraph_id: paragraphId, offset });

test("P-B18 the caret saved is the one taken with the content, even when the editor moved ahead without IME", async () => {
  const recorder = recordingCommands();
  const saved = withSavedContent(recorder);
  let caret = at("p1", 3);
  const { writing } = open(recorder.commands, { readCaret: () => caret });
  writing.change(paragraphs(["p1", "abc"]));
  // Vị trí đã đi trước nội dung mà phiên chưa nhận bản mới (gõ thường, không soạn).
  caret = at("p1", 7);
  assert.equal(await writing.end(), true);
  assert.deepEqual(caretsOf(recorder.points), [
    ["doc", "r1", at("p1", 3)],
    ["space", "r1", at("p1", 3)],
  ]);
  assertPointsWithinSaved(recorder.points, saved);
});

// Mỗi hàng của Bảng ca đi qua ba cột theo thứ tự. Mọi hàng bắt đầu từ r5 (ở đây r1) lưu bền với vị trí X; với
// hai hàng đầu, nhịp lưu của r5 rơi vào lúc đang soạn. Sau sửa của hàng: cột 1 ngắt trước nhịp lưu kế; cột 2 ngắt
// khi lượt lưu r6 (ở đây r2) chưa có phản hồi; cột 3 ngắt khi lượt ghi điểm Doc của r6 bị `db.busy` và lượt gửi
// lại đang bị giữ. Ở mỗi mốc, `persisted` là đúng điểm đọc được khi mở lại (17 §5.2 bất biến 6; MHT-06).
const rows = [
  {
    name: "typing at the end of a paragraph",
    first: {
      content: paragraphs(["p1", "abc"]),
      caret: at("p1", 3),
      ahead: at("p1", 8),
    },
    second: {
      content: paragraphs(["p1", "abc người"]),
      caret: at("p1", 9),
      ahead: at("p1", 13),
    },
  },
  {
    name: "editing in the middle of a paragraph above",
    first: {
      content: paragraphs(["p1", "Mở đầu"], ["p2", "abc"]),
      caret: at("p1", 2),
      ahead: at("p1", 5),
    },
    second: {
      content: paragraphs(["p1", "Mở bài đầu"], ["p2", "abc"]),
      caret: at("p1", 6),
      ahead: at("p1", 9),
    },
  },
  {
    name: "Enter then typing in the new paragraph",
    first: {
      content: paragraphs(["p1", "abc"]),
      caret: at("p1", 3),
      ahead: at("p1", 3),
    },
    // Enter rồi gõ "Gió" trong đoạn mới, cả hai đã báo cho phiên trước mốc cột 1; chữ đang soạn tiếp đi trước.
    second: {
      content: paragraphs(["p1", "abc"], ["p2", "Gió"]),
      caret: at("p2", 3),
      ahead: at("p2", 7),
    },
  },
];

const persistedOf = (recorder) => ({
  doc: recorder.persisted.get("doc")?.caret ?? null,
  space: recorder.persisted.get("space")?.caret ?? null,
});

for (const row of rows) {
  test(`P-B18 ${row.name}: every interruption point leaves the caret of the saved content`, async (t) => {
    mock.timers.enable({ apis: ["setTimeout", "Date"] });
    t.after(() => mock.timers.reset());
    const recorder = recordingCommands();
    const saved = withSavedContent(recorder);
    let caret = row.first.caret;
    const { writing } = open(recorder.commands, { readCaret: () => caret });
    const x = row.first.caret;

    writing.change(row.first.content);
    caret = row.first.ahead;
    mock.timers.tick(1500);
    await settle();
    assert.deepEqual(persistedOf(recorder), { doc: x, space: x });

    caret = row.second.caret;
    writing.change(row.second.content);
    caret = row.second.ahead;
    // Cột 1: sửa đã báo cho phiên nhưng chưa tới nhịp lưu kế; điểm không trỏ phần chưa lưu.
    assert.deepEqual(persistedOf(recorder), { doc: x, space: x });

    recorder.holdSave();
    mock.timers.tick(1500);
    await settle();
    // Cột 2: r6 đã gửi, chưa có phản hồi.
    assert.equal(recorder.held.length, 1);
    assert.deepEqual(persistedOf(recorder), { doc: x, space: x });

    recorder.fail.point.push(busy);
    recorder.holdPoint(1);
    recorder.held[0]();
    await settle();
    // Cột 3: lượt ghi điểm Doc của r6 bị `db.busy`; lượt gửi lại cùng `op_id`, cùng vị trí, đang bị giữ.
    assert.equal(recorder.heldPoints.length, 1);
    const sent = recorder.points.slice(2);
    assert.deepEqual(caretsOf(sent), [
      ["doc", "r2", row.second.caret],
      ["doc", "r2", row.second.caret],
    ]);
    assert.equal(sent[1].op_id, sent[0].op_id);
    assert.deepEqual(persistedOf(recorder), { doc: x, space: x });

    // Lượt gửi lại thành công: điểm thành vị trí chụp cùng r6.
    recorder.heldPoints[0]();
    await settle();
    assert.deepEqual(persistedOf(recorder), {
      doc: row.second.caret,
      space: row.second.caret,
    });
    assertPointsWithinSaved(
      [...recorder.persisted.values()].map((point) => ({ point })),
      saved,
    );
    assertPointsWithinSaved(recorder.points, saved);
    writing.dispose();
  });
}

test("P-B18 a click after the end gate started does not move the caret of the closing save", async () => {
  const recorder = recordingCommands();
  let caret = at("p1", 12);
  const { writing } = open(recorder.commands, { readCaret: () => caret });
  writing.change(paragraphs(["p1", "Mua dau mua."]));
  recorder.holdSave();
  const ending = writing.end();
  await tick();
  assert.equal(recorder.held.length, 1);
  // Duyệt vòng 1 #106, C2: bấm vào vùng viết đã khóa trong lúc chờ lượt chốt.
  caret = at("p1", 3);
  writing.moveCaret(caret);
  recorder.held[0]();
  assert.equal(await ending, true);
  assert.deepEqual(persistedOf(recorder), {
    doc: at("p1", 12),
    space: at("p1", 12),
  });
});

test("P-B18 after a failed end reopens the editor, a moved caret is taken again", async () => {
  const recorder = recordingCommands();
  let caret = at("p1", 12);
  const { writing, editable } = open(recorder.commands, {
    readCaret: () => caret,
  });
  writing.change(paragraphs(["p1", "Mua dau mua."]));
  recorder.fail.save.push(busy);
  assert.equal(await writing.end(), false);
  assert.deepEqual(editable, [false, true]);
  // Cổng đã mở lại: dời con trỏ trước lần chốt kế được nhận (B10-1).
  caret = at("p1", 3);
  writing.moveCaret(caret);
  assert.equal(await writing.end(), true);
  assert.deepEqual(persistedOf(recorder), {
    doc: at("p1", 3),
    space: at("p1", 3),
  });
});

test("P-B18 moving only the selection writes nothing, and the end records the moved caret", async (t) => {
  mock.timers.enable({ apis: ["setTimeout", "Date"] });
  t.after(() => mock.timers.reset());
  const recorder = recordingCommands();
  const saved = withSavedContent(recorder);
  let caret = at("p1", 3);
  const { writing } = open(recorder.commands, { readCaret: () => caret });
  writing.change(paragraphs(["p1", "abc"]));
  mock.timers.tick(1500);
  await settle();
  // Chỉ đổi vùng chọn, không đang soạn: Studio báo phiên vị trí mới.
  caret = at("p1", 1);
  writing.moveCaret(caret);
  mock.timers.tick(15000);
  await settle();
  // Ngắt ở đây: không có lượt lưu nên không có điểm mới, điểm còn là X của r1.
  assert.equal(recorder.points.length, 2);
  mock.timers.reset();
  assert.equal(await writing.end(), true);
  // Điểm lưu "vị trí viết", tức chỗ con trỏ (09; quyết định về B10-1, PR #106); vẫn trong đoạn đã lưu.
  assert.deepEqual(caretsOf(recorder.points.slice(2)), [
    ["doc", "r1", at("p1", 1)],
    ["space", "r1", at("p1", 1)],
  ]);
  assertPointsWithinSaved(recorder.points, saved);
});

test("P-B18 a caret moved while a word is being composed is not recorded at the end", async () => {
  const recorder = recordingCommands();
  const saved = withSavedContent(recorder);
  let caret = at("p1", 3);
  const { writing } = open(recorder.commands, { readCaret: () => caret });
  writing.change(paragraphs(["p1", "abc"]));
  caret = at("p1", 1);
  writing.moveCaret(caret);
  // Đang soạn: con trỏ của editor đi tiếp mà Studio không báo phiên.
  caret = at("p1", 6);
  assert.equal(await writing.end(), true);
  assert.deepEqual(caretsOf(recorder.points), [
    ["doc", "r1", at("p1", 1)],
    ["space", "r1", at("p1", 1)],
  ]);
  assertPointsWithinSaved(recorder.points, saved);
});

test("P-B18 a session without edits ends with the caret it opened at", async () => {
  const recorder = recordingCommands();
  let caret = at("p9", 0);
  const { writing } = open(recorder.commands, { readCaret: () => caret });
  caret = at("p9", 5);
  assert.equal(await writing.end(), true);
  assert.deepEqual(caretsOf(recorder.points), [["doc", "r0", at("p9", 0)]]);
});

test("P-B51 flush saves unsaved edits without ending the session and exposes revisionId", async () => {
  const recorder = recordingCommands();
  const { writing, editable } = open(recorder.commands);
  assert.equal(writing.revisionId, "r0");
  writing.change(paragraphs(["p1", "bản mới"]));
  recorder.holdSave();
  const flushing = writing.flush();
  await settle();
  assert.equal(recorder.saves.length, 1);
  assert.equal(recorder.saves[0].save_kind, "manual");
  recorder.held.shift()();
  const rev = await flushing;
  assert.equal(rev, "r1");
  assert.equal(writing.revisionId, "r1");
  assert.equal(writing.hasUnsaved, false);
  assert.deepEqual(editable, []);
  // Phiên vẫn mở: thay đổi kế tiếp vẫn được lưu khi kết phiên.
  writing.change(paragraphs(["p1", "sửa tiếp"]));
  assert.equal(await writing.end(), true);
  assert.equal(recorder.saves.length, 2);
});

// P-A61: chạy đúng lời gọi IPC của khung viết với hai nguồn mở.
test("Studio requests continue writing only for startup resume, or to go back to the written version", async () => {
  const { readFile } = await import("node:fs/promises");
  const { runInNewContext } = await import("node:vm");
  const source = await readFile(
    new URL("../../app/DocPane.svelte", import.meta.url),
    "utf8",
  );
  const call = source.match(/commands\.edDocOpen\(\{[^}]+\}\)/u);
  assert.ok(call);
  const point = { caret: null };
  for (const [startup, startupPlaced, claim, expected, toPoint = false] of [
    [point, false, true, true],
    [null, false, true, false],
    // Điểm khởi động chỉ dùng một lần, và chỉ cho khung nhận quyền sửa (P-B95).
    [point, true, true, false],
    [point, false, false, false],
    // «Mở v2» ở khung đang đọc bản chính (P-F46, ca 12c).
    [null, false, true, true, true],
  ]) {
    const request = runInNewContext(call[0], {
      toPoint,
      startup,
      startupPlaced,
      claim,
      frameId: "f1",
      target: {},
      commands: { edDocOpen: (req) => req },
      MAIN_PANE_ID: "main",
      workspace_key: session.WORKSPACE_KEY,
    });
    assert.equal(request.continue_writing, expected);
    assert.equal(request.is_main_pane, claim);
    assert.equal(request.pane_id, claim ? "main" : "f1");
  }
});

// Nghiệm thu P-E60: cổng lưu chung của mọi màn. `answers` là kết quả của từng lượt gọi, lượt sau cùng lặp lại.
function screen(t, ...answers) {
  const seen = [];
  const unregister = gate.registerPendingSave((closing) => {
    seen.push(closing);
    return Promise.resolve(answers.length > 1 ? answers.shift() : answers[0]);
  });
  t.after(unregister);
  return { seen, unregister };
}
function questions(t) {
  const asked = { screens: 0, resumed: 0 };
  t.after(session.onScreensAsked(() => (asked.screens += 1)));
  t.after(session.onCloseCancelled(() => (asked.resumed += 1)));
  t.after(() => session.cancelWindowClose());
  return asked;
}

test("P-E60 case 5 and 8: every registered screen is asked once, a removed one never", async (t) => {
  questions(t);
  const saved = screen(t, "done");
  const failing = screen(t, "blocked", "done");
  const gone = screen(t, "blocked");
  gone.unregister();
  assert.equal(await session.requestWindowClose(), false);
  assert.equal(session.isWindowClosing(), false);
  assert.deepEqual([saved.seen, failing.seen, gone.seen], [[true], [true], []]);
  // Gỡ một màn không gỡ hàm của màn khác.
  failing.unregister();
  assert.equal(await session.requestWindowClose(), true);
  assert.deepEqual(saved.seen, [true, true]);
});

test("P-E60 one blocked wins over ask, ask over done, a throwing screen is asked about", async (t) => {
  const first = screen(t, "ask");
  const second = screen(t, "blocked");
  assert.equal(await gate.sendPendingSaves(true), "blocked");
  second.unregister();
  screen(t, "done");
  assert.equal(await gate.sendPendingSaves(true), "ask");
  first.unregister();
  t.after(gate.registerPendingSave(() => Promise.reject(new Error("lost"))));
  assert.equal(await gate.sendPendingSaves(), "blocked");
  assert.equal(await gate.sendPendingSaves(true), "ask");
});

test("P-F25 only the screens that asked are discarded, and only when told to", async (t) => {
  const dropped = [];
  const place = (name, outcome) =>
    t.after(
      gate.registerPendingSave(() => Promise.resolve(outcome), {
        discard: () => dropped.push(name),
      }),
    );
  place("saved", "done");
  place("form", "ask");
  place("other form", "ask");
  assert.equal(await gate.sendPendingSaves(), "ask");
  const discard = gate.askedDiscards();
  assert.deepEqual(dropped, []);
  discard();
  assert.deepEqual(dropped, ["form", "other form"]);
});

test("P-E60 case 13: with no screen registered the gate has nothing to wait for", async (t) => {
  assert.equal(gate.hasPendingSaves(), false);
  assert.equal(await gate.sendPendingSaves(true), "done");
  const { unregister } = screen(t, "done");
  assert.equal(gate.hasPendingSaves(), true);
  unregister();
  assert.equal(gate.hasPendingSaves(), false);
});

test("P-E60 screens are asked before the writing session is touched", async (t) => {
  questions(t);
  const recorder = recordingCommands();
  const { writing, editable } = open(recorder.commands);
  writing.change(content("chưa lưu"));
  screen(t, "blocked", "done");
  assert.equal(await session.requestWindowClose(), false);
  assert.deepEqual(recorder.saves, []);
  assert.equal(session.hasActiveSession(), true);
  assert.equal(editable.at(-1), true);
  assert.equal(await session.requestWindowClose(), true);
  assert.deepEqual(
    recorder.saves.map((req) => req.save_kind),
    ["auto", "session_end"],
  );
});

test("P-E60 case 10: dropping the writing keeps it when another screen refuses", async (t) => {
  const asked = questions(t);
  const recorder = recordingCommands();
  recorder.fail.save.push(busy);
  const { writing, editable } = open(recorder.commands);
  writing.change(content("chưa lưu"));
  screen(t, "done", "done", "blocked", "done");
  assert.equal(await session.requestWindowClose(), false);
  assert.equal(await session.requestWindowClose(), false);
  assert.equal(editable.at(-1), false);
  assert.equal(await session.discardAndClose(), false);
  assert.equal(session.isWindowClosing(), false);
  assert.equal(writing.hasUnsaved, true);
  assert.equal(session.hasActiveSession(), true);
  assert.equal(editable.at(-1), true);
  assert.equal(asked.resumed, 1);
  // Chọn bỏ lần nữa khi màn khác đã xong thì đóng, không gửi bản văn.
  const sent = recorder.saves.length;
  assert.equal(await session.discardAndClose(), true);
  assert.equal(session.hasActiveSession(), false);
  assert.equal(recorder.saves.length, sent);
});

test("P-E60 case 12: a close request while the shared question is open only brings it back", async (t) => {
  const asked = questions(t);
  const { seen } = screen(t, "ask");
  assert.equal(await session.requestWindowClose(), false);
  assert.equal(session.isWindowClosing(), true);
  assert.equal(await session.requestWindowClose(), false);
  assert.equal(asked.screens, 2);
  assert.equal(seen.length, 1);
  session.cancelWindowClose();
  assert.equal(session.isWindowClosing(), false);
  assert.equal(asked.resumed, 1);
  assert.equal(await session.discardScreensAndClose(), false);
});

test("P-E60 dropping the other screens still ends the writing session, without asking them again", async (t) => {
  questions(t);
  const recorder = recordingCommands();
  recorder.fail.save.push(busy);
  const { writing, editable } = open(recorder.commands);
  writing.change(content("chưa lưu"));
  const { seen } = screen(t, "ask");
  assert.equal(await session.requestWindowClose(), false);
  assert.deepEqual(recorder.saves, []);
  // Phiên viết lưu lỗi: ở lại theo luật của Soạn thảo.
  assert.equal(await session.discardScreensAndClose(), false);
  assert.equal(session.isWindowClosing(), false);
  assert.equal(editable.at(-1), true);
  // Lượt sau hỏi lại cả hai; bỏ ở hộp Soạn thảo thì không hỏi lại các màn đã bỏ.
  assert.equal(await session.requestWindowClose(), false);
  assert.equal(await session.discardScreensAndClose(), false);
  assert.equal(session.isWindowClosing(), true);
  assert.equal(await session.discardAndClose(), true);
  assert.equal(seen.length, 2);
});

test("P-E60 dropping the writing first, then the other screens, closes in one go", async (t) => {
  const asked = questions(t);
  const recorder = recordingCommands();
  recorder.fail.save.push(busy);
  const { writing } = open(recorder.commands);
  writing.change(content("chưa lưu"));
  screen(t, "done", "done", "ask");
  assert.equal(await session.requestWindowClose(), false);
  assert.equal(await session.requestWindowClose(), false);
  assert.equal(await session.discardAndClose(), false);
  assert.equal(asked.screens, 1);
  assert.equal(session.hasActiveSession(), true);
  const sent = recorder.saves.length;
  assert.equal(await session.discardScreensAndClose(), true);
  assert.equal(session.hasActiveSession(), false);
  assert.equal(recorder.saves.length, sent);
});

test("P-E60 a close cancelled while a screen is saving never reaches the session", async (t) => {
  questions(t);
  const recorder = recordingCommands();
  const { writing } = open(recorder.commands);
  writing.change(content("chưa lưu"));
  let release = () => undefined;
  t.after(
    gate.registerPendingSave(
      () => new Promise((resolve) => (release = () => resolve("done"))),
    ),
  );
  const pending = session.requestWindowClose();
  await tick();
  session.cancelWindowClose();
  release();
  assert.equal(await pending, false);
  assert.deepEqual(recorder.saves, []);
  assert.equal(session.hasActiveSession(), true);
  writing.dispose();
});

// Việc nền đang chạy lúc đóng (phiếu P-C50, hàng 10). `answer` là câu trả lời «còn chạy không» của lõi.
function backgroundWork(t, answer) {
  session.cancelWindowClose();
  const seen = { asked: 0, stopped: 0 };
  const unregister = session.onWorkAsked({
    running: () => answer,
    ask: () => (seen.asked += 1),
    stop: () => {
      seen.stopped += 1;
      return Promise.resolve();
    },
  });
  t.after(() => {
    unregister();
    session.cancelWindowClose();
  });
  return seen;
}

test("P-C50 row 10: running work is asked about, work that ended is not", async (t) => {
  const ended = backgroundWork(t, Promise.resolve(false));
  assert.equal(await session.requestWindowClose(), true);
  assert.deepEqual(ended, { asked: 0, stopped: 0 });
  const running = backgroundWork(t, Promise.resolve(true));
  assert.equal(await session.requestWindowClose(), false);
  assert.deepEqual(running, { asked: 1, stopped: 0 });
  assert.equal(await session.stopWorkAndClose(), true);
  assert.deepEqual(running, { asked: 1, stopped: 1 });
});

test("P-C50 row 10: a core that never answers keeps the window at most cho_ket_qua_toi_da", async (t) => {
  const seen = backgroundWork(t, new Promise(() => undefined));
  mock.timers.enable({ apis: ["setTimeout", "Date"] });
  t.after(() => mock.timers.reset());
  let closed = null;
  void session.requestWindowClose().then((value) => {
    closed = value;
  });
  await settle();
  mock.timers.tick(14_999);
  await settle();
  assert.equal(closed, null);
  mock.timers.tick(1);
  await settle();
  assert.equal(closed, true);
  assert.deepEqual(seen, { asked: 0, stopped: 0 });
});

test("P-C50 row 10: a close cancelled while waiting for the answer neither asks nor closes", async (t) => {
  for (const running of [true, false]) {
    let answer;
    const seen = backgroundWork(
      t,
      new Promise((resolve) => {
        answer = resolve;
      }),
    );
    const closing = session.requestWindowClose();
    session.cancelWindowClose();
    answer(running);
    assert.equal(await closing, false);
    assert.deepEqual(seen, { asked: 0, stopped: 0 });
  }
});
