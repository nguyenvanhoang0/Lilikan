// Bộ thử vòng tự lưu (phiếu P-B05): hàng đợi theo đích và gửi lại cùng op_id (MHT-06).
import assert from "node:assert/strict";
import { after, before, mock, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

let server;
let Autosave;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true },
  });
  ({ Autosave } = await server.ssrLoadModule("/src/lib/workspace/autosave.ts"));
});

after(() => server.close());

const target = { context_id: "c", doc_id: "d" };
const appError = (code, retry) => ({ code, retry, detail: null, fields: null });

function recordingSave(results) {
  const calls = [];
  const save = (req) => {
    calls.push(structuredClone(req));
    const next = results.shift();
    return next instanceof Error || "code" in next
      ? Promise.reject(next)
      : Promise.resolve(next);
  };
  return { calls, save };
}

test("resends the unanswered save with the same op_id before a newer one", async () => {
  const { calls, save } = recordingSave([
    new Error("ipc lost"),
    { revision_id: "r1" },
    { revision_id: "r2" },
  ]);
  const autosave = new Autosave({
    target,
    paneId: "main",
    revision: "r0",
    save,
  });
  autosave.change({ type: "doc", n: 1 });
  await assert.rejects(autosave.flush("auto"));
  autosave.change({ type: "doc", n: 2 });
  assert.equal(await autosave.flush("session_end"), "r2");
  autosave.dispose();

  assert.equal(calls.length, 3);
  assert.deepEqual(calls[1], calls[0]);
  assert.notEqual(calls[2].op_id, calls[0].op_id);
  assert.equal(calls[2].expected_rev, "r1");
  assert.equal(calls[2].save_kind, "session_end");
  assert.equal(autosave.hasUnsaved, false);
});

test("stops after a non-retryable error and keeps the unsaved content", async () => {
  const { calls, save } = recordingSave([appError("conflict.stale", false)]);
  const autosave = new Autosave({
    target,
    paneId: "main",
    revision: "r0",
    save,
  });
  autosave.change({ type: "doc" });
  await assert.rejects(autosave.flush("auto"));
  await assert.rejects(autosave.flush("manual"));
  autosave.dispose();
  assert.equal(calls.length, 1);
  assert.equal(autosave.hasUnsaved, true);
});

// Phiếu P-E26: «Thử lại» trên thanh trạng thái, sau khi vòng lưu đã dừng.
test("retry sends the failed save again with its op_id, then what was typed since", async () => {
  const { calls, save } = recordingSave([
    appError("vault.read_only", false),
    appError("vault.read_only", false),
    { revision_id: "r1" },
    { revision_id: "r2" },
  ]);
  const errors = [];
  const autosave = new Autosave({
    target,
    paneId: "main",
    revision: "r0",
    save,
    onError: (error) => errors.push(error.code),
  });
  autosave.change({ type: "doc", n: 1 });
  await assert.rejects(autosave.flush("auto"));
  // Vẫn lỗi: báo lại, chữ còn nguyên, bấm tiếp được.
  await assert.rejects(autosave.retry());
  assert.equal(errors.length, 2);
  assert.equal(autosave.hasUnsaved, true);
  autosave.change({ type: "doc", n: 2 });
  assert.equal(await autosave.retry(), "r2");
  autosave.dispose();
  assert.equal(calls.length, 4);
  assert.deepEqual(calls[1], calls[0]);
  assert.deepEqual(calls[2], calls[0]);
  assert.notEqual(calls[3].op_id, calls[0].op_id);
  assert.deepEqual(calls[3].content, { type: "doc", n: 2 });
  assert.equal(calls[3].expected_rev, "r1");
  assert.equal(autosave.hasUnsaved, false);
});

test("retry without new typing saves once, marks included once", async () => {
  const { calls, save } = recordingSave([
    appError("vault.read_only", false),
    { revision_id: "r1" },
  ]);
  const sent = [];
  const autosave = new Autosave({
    target,
    paneId: "main",
    revision: "r0",
    save,
    onMarks: (revision, marks) => sent.push([revision, marks.length]),
  });
  autosave.change({ type: "doc" }, [mark("insert", 1)]);
  await assert.rejects(autosave.flush("auto"));
  assert.equal(await autosave.retry(), "r1");
  autosave.dispose();
  assert.equal(calls.length, 2);
  assert.deepEqual(sent, [["r1", 1]]);
  assert.equal(autosave.hasUnsaved, false);
});

test("stops after resending the same op_id gui_lai_toi_da times", async () => {
  // Bridge đổi lỗi IPC thành `internal.bug` (B05-Q8).
  const lost = () => appError("internal.bug", false);
  const { calls, save } = recordingSave([
    lost(),
    lost(),
    lost(),
    lost(),
    lost(),
  ]);
  const errors = [];
  const autosave = new Autosave({
    target,
    paneId: "main",
    revision: "r0",
    save,
    onError: (error) => errors.push(error),
  });
  autosave.change({ type: "doc" });
  for (let attempt = 0; attempt < 5; attempt += 1) {
    await assert.rejects(autosave.flush("auto"));
  }
  autosave.dispose();
  // Lượt đầu và 3 lần gửi lại (`[luu] gui_lai_toi_da`), cùng một op_id; sau đó không gửi nữa.
  assert.equal(calls.length, 4);
  assert.ok(calls.every((call) => call.op_id === calls[0].op_id));
  assert.equal(autosave.hasUnsaved, true);
  assert.equal(errors.length, 1);
});

// Nhả các Promise đang chờ sau mỗi lần đẩy đồng hồ giả.
async function settle() {
  for (let turn = 0; turn < 10; turn += 1) await Promise.resolve();
}

test("reports a raw IPC rejection as internal.bug once the loop stops", async () => {
  const { calls, save } = recordingSave(
    [1, 2, 3, 4].map(() => new Error("ipc lost")),
  );
  const errors = [];
  const autosave = new Autosave({
    target,
    paneId: "main",
    revision: "r0",
    save,
    onError: (error) => errors.push(error),
  });
  autosave.change({ type: "doc" });
  for (let attempt = 0; attempt < 4; attempt += 1) {
    await assert.rejects(autosave.flush("auto"));
  }
  autosave.dispose();
  assert.equal(calls.length, 4);
  assert.equal(errors.length, 1);
  assert.equal(errors[0].code, "internal.bug");
  assert.equal(errors[0].retry, false);
});

test("timers save after the idle gap, within the max gap, and resend on their own", async (t) => {
  mock.timers.enable({ apis: ["setTimeout", "Date"] });
  t.after(() => mock.timers.reset());

  const idle = recordingSave([{ revision_id: "r1" }]);
  const idleSave = new Autosave({
    target,
    paneId: "main",
    revision: "r0",
    save: idle.save,
  });
  idleSave.change({ type: "doc" });
  mock.timers.tick(1499);
  await settle();
  assert.equal(idle.calls.length, 0);
  mock.timers.tick(1);
  await settle();
  assert.equal(idle.calls.length, 1);
  idleSave.dispose();

  // Gõ liên tục mỗi giây: nhịp yên không tới, nhịp tối đa vẫn ghi.
  const typing = recordingSave([{ revision_id: "r1" }]);
  const typingSave = new Autosave({
    target,
    paneId: "main",
    revision: "r0",
    save: typing.save,
  });
  for (let second = 0; second < 10; second += 1) {
    typingSave.change({ type: "doc", second });
    mock.timers.tick(1000);
    await settle();
  }
  assert.equal(typing.calls.length, 1);
  typingSave.dispose();

  // Không gõ thêm: lượt lỗi tự gửi lại theo nhịp yên tới gui_lai_toi_da lần rồi dừng.
  const lost = () => appError("internal.bug", false);
  const resend = recordingSave([lost(), lost(), lost(), lost()]);
  const errors = [];
  const resendSave = new Autosave({
    target,
    paneId: "main",
    revision: "r0",
    save: resend.save,
    onError: (error) => errors.push(error),
  });
  resendSave.change({ type: "doc" });
  for (let gap = 0; gap < 8; gap += 1) {
    mock.timers.tick(1500);
    await settle();
  }
  resendSave.dispose();
  assert.equal(resend.calls.length, 4);
  assert.ok(resend.calls.every((call) => call.op_id === resend.calls[0].op_id));
  assert.equal(errors.length, 1);
});

test("session_end flush resends a save left unanswered past cho_ket_qua_toi_da", async (t) => {
  // Duyệt vòng 3, C7: IPC treo, mỗi lượt chờ tối đa `[luu] cho_ket_qua_toi_da`.
  mock.timers.enable({ apis: ["setTimeout", "Date"] });
  t.after(() => mock.timers.reset());

  const calls = [];
  const errors = [];
  const autosave = new Autosave({
    target,
    paneId: "main",
    revision: "r0",
    save: (req) => {
      calls.push(structuredClone(req));
      return new Promise(() => undefined);
    },
    onError: (error) => errors.push(error),
  });
  autosave.change({ type: "doc" });
  let outcome = "pending";
  autosave.flush("session_end").then(
    () => (outcome = "resolved"),
    (error) => (outcome = error),
  );
  for (let elapsed = 0; elapsed < 70000; elapsed += 1000) {
    mock.timers.tick(1000);
    await settle();
  }
  autosave.dispose();

  assert.equal(calls.length, 4);
  assert.ok(
    calls.every((call) => JSON.stringify(call) === JSON.stringify(calls[0])),
  );
  assert.notEqual(outcome, "pending");
  assert.notEqual(outcome, "resolved");
  assert.equal(outcome.code, "op.timeout");
  assert.equal(errors.length, 1);
  assert.equal(autosave.hasUnsaved, true);
});

test("accepts a late success of an earlier attempt while the same op_id is resent", async (t) => {
  // Duyệt vòng 4, C10: lượt đầu trả thành công ở 16.000 ms, sau khi đã gửi lại lúc 15.000 ms.
  mock.timers.enable({ apis: ["setTimeout", "Date"] });
  t.after(() => mock.timers.reset());

  const calls = [];
  const saved = [];
  const errors = [];
  const autosave = new Autosave({
    target,
    paneId: "main",
    revision: "r0",
    save: (req) => {
      calls.push(structuredClone(req));
      if (calls.length > 1) return new Promise(() => undefined);
      return new Promise((resolve) =>
        setTimeout(() => resolve({ revision_id: "r1" }), 16000),
      );
    },
    onSaved: (revision) => saved.push(revision),
    onError: (error) => errors.push(error),
  });
  autosave.change({ type: "doc" });
  let outcome = "pending";
  autosave.flush("session_end").then(
    (revision) => (outcome = revision),
    (error) => (outcome = error),
  );
  for (let elapsed = 0; elapsed < 70000; elapsed += 1000) {
    mock.timers.tick(1000);
    await settle();
  }
  autosave.dispose();

  assert.equal(calls.length, 2);
  assert.deepEqual(calls[1], calls[0]);
  assert.equal(outcome, "r1");
  assert.deepEqual(saved, ["r1"]);
  assert.equal(errors.length, 0);
  assert.equal(autosave.hasUnsaved, false);
});

test("accepts a late success after a retryable error of a later attempt", async (t) => {
  // Duyệt vòng 5, C10: lượt hai trả db.busy lúc 15.200 ms, lượt đầu thành công lúc 17.000 ms.
  mock.timers.enable({ apis: ["setTimeout", "Date"] });
  t.after(() => mock.timers.reset());

  const calls = [];
  const sentAt = [];
  const saved = [];
  const errors = [];
  const autosave = new Autosave({
    target,
    paneId: "main",
    revision: "r0",
    save: (req) => {
      calls.push(structuredClone(req));
      sentAt.push(Date.now());
      if (calls.length === 1) {
        return new Promise((resolve) =>
          setTimeout(() => resolve({ revision_id: "r1" }), 17000),
        );
      }
      if (calls.length === 2) {
        return new Promise((_, reject) =>
          setTimeout(() => reject(appError("db.busy", true)), 200),
        );
      }
      return new Promise(() => undefined);
    },
    onSaved: (revision) => saved.push(revision),
    onError: (error) => errors.push(error),
  });
  autosave.change({ type: "doc" });
  autosave.flush("session_end").catch(() => undefined);
  await settle();
  for (let elapsed = 0; elapsed < 70000; elapsed += 100) {
    mock.timers.tick(100);
    await settle();
  }
  autosave.dispose();

  assert.deepEqual(sentAt, [0, 15000, 16700]);
  assert.ok(
    calls.every((call) => JSON.stringify(call) === JSON.stringify(calls[0])),
  );
  assert.deepEqual(saved, ["r1"]);
  assert.equal(errors.length, 0);
  assert.equal(autosave.revision, "r1");
  assert.equal(autosave.hasUnsaved, false);
});

test("heap does not grow with the number of saves", async () => {
  // Duyệt vòng 5 (Nên sửa): nhánh chờ của mỗi yêu cầu được giải phóng khi yêu cầu kết thúc.
  const { setFlagsFromString } = await import("node:v8");
  const { runInNewContext } = await import("node:vm");
  setFlagsFromString("--expose-gc");
  const gc = runInNewContext("gc");
  const batch = async () => {
    let revision = 0;
    const autosave = new Autosave({
      target,
      paneId: "main",
      revision: "r0",
      save: () => Promise.resolve({ revision_id: `r${++revision}` }),
    });
    for (let save = 0; save < 4000; save += 1) {
      autosave.change({ type: "doc", save });
      await autosave.flush("auto");
    }
    autosave.dispose();
    gc();
    return process.memoryUsage().heapUsed;
  };
  await batch();
  const first = await batch();
  let last = first;
  for (let round = 0; round < 4; round += 1) last = await batch();
  assert.ok(
    last - first < 1024 * 1024,
    `heap grew ${Math.round((last - first) / 1024)} KiB`,
  );
});

// Dấu thao tác (phiếu P-B14). Mỗi dấu là một giao dịch đã chốt; `at` theo `performance.now`.
const mark = (kind, at) => ({ kind, at, added: 1, removed: 0 });

// Nghiệm thu P-B14: lượt lưu lỗi rồi thành công ở lượt sau → dấu được gửi đúng một lần, kèm `revision_id` của
// lượt thành công.
test("marks go out once, with the revision of the save that finally succeeds", async () => {
  const { calls, save } = recordingSave([
    new Error("ipc lost"),
    { revision_id: "r1" },
    { revision_id: "r2" },
  ]);
  const sent = [];
  const autosave = new Autosave({
    target,
    paneId: "main",
    revision: "r0",
    save,
    onMarks: (revision, marks) => sent.push({ revision, marks }),
  });
  autosave.change({ type: "doc", n: 1 }, [
    mark("typing", 1),
    mark("typing", 2),
  ]);
  await assert.rejects(autosave.flush("auto"));
  assert.deepEqual(sent, []);
  autosave.change({ type: "doc", n: 2 }, [mark("delete", 3)]);
  assert.equal(await autosave.flush("auto"), "r2");
  autosave.dispose();

  assert.equal(calls.length, 3);
  assert.deepEqual(sent, [
    { revision: "r1", marks: [mark("typing", 1), mark("typing", 2)] },
    { revision: "r2", marks: [mark("delete", 3)] },
  ]);
});

// Lượt lỗi không gửi lại được: dấu quay về phần chưa lưu; tác giả bỏ phần chưa lưu thì không gửi dấu nào.
test("marks of content the author discards are never sent", async () => {
  const { calls, save } = recordingSave([appError("conflict.stale", false)]);
  const sent = [];
  const autosave = new Autosave({
    target,
    paneId: "main",
    revision: "r0",
    save,
    onMarks: (revision, marks) => sent.push({ revision, marks }),
  });
  autosave.change({ type: "doc" }, [mark("typing", 1)]);
  await assert.rejects(autosave.flush("auto"));
  autosave.change({ type: "doc", n: 2 }, [mark("typing", 2)]);
  autosave.dispose();
  assert.equal(calls.length, 1);
  assert.deepEqual(sent, []);
});

// Phiếu P-E70, hàng 4 (hồi quy): định dạng rồi lưu lỗi không tự gửi lại được, gõ tiếp, tác giả bấm «Thử lại».
test("a manual retry after a refused save sends every mark exactly once", async () => {
  const { calls, save } = recordingSave([
    appError("vault.read_only", false),
    { revision_id: "r1" },
    { revision_id: "r2" },
  ]);
  // Định dạng không thêm, không bớt chữ.
  const bold = { kind: "typing", at: 1, added: 0, removed: 0 };
  const sent = [];
  const autosave = new Autosave({
    target,
    paneId: "main",
    revision: "r0",
    save,
    onMarks: (revision, marks) => sent.push({ revision, marks }),
  });
  autosave.change({ type: "doc", n: 1 }, [bold]);
  await assert.rejects(autosave.flush("auto"));
  assert.deepEqual(sent, []);
  autosave.change({ type: "doc", n: 2 }, [mark("typing", 2)]);
  assert.equal(await autosave.retry(), "r2");
  await autosave.flush("auto");
  autosave.dispose();
  assert.equal(calls.length, 3);
  assert.equal(calls[1].op_id, calls[0].op_id);
  assert.deepEqual(sent, [
    { revision: "r1", marks: [bold] },
    { revision: "r2", marks: [mark("typing", 2)] },
  ]);
});

// Hợp đồng §2: lưu không đổi revision không gửi dấu.
test("a save that keeps the revision sends no marks", async () => {
  const { save } = recordingSave([{ revision_id: "r0" }]);
  const sent = [];
  const autosave = new Autosave({
    target,
    paneId: "main",
    revision: "r0",
    save,
    onMarks: (revision, marks) => sent.push({ revision, marks }),
  });
  autosave.change({ type: "doc" }, [mark("typing", 1), mark("delete", 2)]);
  assert.equal(await autosave.flush("auto"), "r0");
  autosave.dispose();
  assert.deepEqual(sent, []);
});
