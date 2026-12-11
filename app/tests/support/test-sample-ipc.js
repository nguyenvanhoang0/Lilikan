import assert from "node:assert/strict";
import { after, afterEach, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";
import {
  installSampleHook,
  nodeClock,
  sampleIpc,
  waitFor,
} from "./sample-ipc.js";

const root = fileURLToPath(new URL("../..", import.meta.url));
let server;
let Autosave;
let sampleCommands;
let saveIdleMs;
let replyDeadlineMs;
let busyError;

before(async () => {
  server = await createServer({
    root,
    logLevel: "silent",
    server: { middlewareMode: true, ws: false, watch: null },
  });
  const [autosave, sample, params, codes] = await Promise.all([
    server.ssrLoadModule("/src/lib/workspace/autosave.ts"),
    server.ssrLoadModule("/src/lib/bridge/sample-commands.ts"),
    server.ssrLoadModule("/src/lib/types/gen/params.ts"),
    server.ssrLoadModule("/src/lib/types/gen/codes.ts"),
  ]);
  Autosave = autosave.Autosave;
  sampleCommands = sample.sampleCommands;
  saveIdleMs = params.PARAMS.luu.tu_luu_lang;
  replyDeadlineMs = params.PARAMS.luu.cho_ket_qua_toi_da;
  busyError = {
    code: codes.ERROR_CODE["db.busy"],
    retry: codes.ERROR_RETRY["db.busy"],
    detail: null,
    fields: null,
  };
});

after(() => server.close());
afterEach(() => {
  delete globalThis.lilikanSample;
});

function commandsWithEmptyStorage() {
  const values = new Map();
  return sampleCommands(
    {
      getItem: (key) => values.get(key) ?? null,
      setItem: (key, value) => values.set(key, value),
    },
    { empty: true, failLibraryWith: null },
  );
}

async function writingSession(t, { delayTurns = 0, timerEvents } = {}) {
  const commands = commandsWithEmptyStorage();
  const { story_id } = await commands.libStoryCreate({ op_id: "story" });
  const { context_id } = await commands.libStoryGet({ story_id });
  const { doc_id } = await commands.libChapterCreate({
    story_id,
    op_id: "chapter",
    volume_id: null,
    context_id,
  });
  const target = { context_id, doc_id };
  const { revision_id } = await commands.edDocOpen({
    ...target,
    workspace_key: null,
  });

  installSampleHook();
  const ipc = sampleIpc();
  const clock = nodeClock(t, { timerEvents });
  const saved = [];
  const saveAttempts = { started: 0, succeeded: 0 };

  async function saveWithDelay(req) {
    for (let turn = 0; turn < delayTurns; turn += 1) {
      await new Promise(setImmediate);
    }
    return commands.edDocSave(req);
  }

  const autosave = new Autosave({
    target,
    paneId: "main",
    revision: revision_id,
    save: (req) => {
      saveAttempts.started += 1;
      const response = saveWithDelay(req);
      response.then(
        () => {
          saveAttempts.succeeded += 1;
        },
        () => undefined,
      );
      return response;
    },
    onSaved: (revision) => saved.push(revision),
  });
  t.after(() => autosave.dispose());
  const content = { type: "doc", content: [{ type: "paragraph" }] };
  autosave.change(content);
  return { ipc, clock, content, saved, commands, target, saveAttempts };
}

test("waitFor reports an unmet condition after the last turn", async () => {
  const turns = 3;
  let checks = 0;
  const neverReady = () => {
    checks += 1;
    return false;
  };

  await assert.rejects(
    waitFor(neverReady, { turns }),
    /Condition not met after 3 turns:.*return false/s,
  );
  assert.equal(checks, turns + 1);
});

test("waitFor includes the diagnostic state when the condition stays false", async () => {
  const neverReady = () => false;
  const describe = () => 'IPC state: {"started":1,"held":[1]}';

  await assert.rejects(waitFor(neverReady, { turns: 1, describe }), {
    message: `Condition not met after 1 turns: () => false\n${describe()}`,
  });
});

test("P-B19 1–2: sends once at the idle boundary", async (t) => {
  // Hồi quy, xanh trên mã cũ: hai phía của biên nhịp lưu đã đúng.
  const { ipc, clock, content } = await writingSession(t);

  await clock.advance(saveIdleMs - 1);
  assert.deepEqual(ipc.calls(), []);

  await clock.advance(1);
  const calls = ipc.calls();
  assert.equal(calls.length, 1);
  assert.equal(calls[0].command, "edDocSave");
  assert.deepEqual(calls[0].req.content, content);
});

test("P-B19 4: fails only the second call of the named command", async () => {
  installSampleHook();
  const ipc = sampleIpc();
  const commands = commandsWithEmptyStorage();
  ipc.fail("libStoryCreate", 2, busyError.code);

  const results = [];
  for (const op_id of ["first", "second", "third"]) {
    results.push(
      await commands.libStoryCreate({ op_id }).catch((error) => error),
    );
  }
  assert.deepEqual(results, [
    { story_id: "first" },
    busyError,
    { story_id: "third" },
  ]);
});

async function checkResend(t, delayTurns) {
  const timerEvents = [];
  const { ipc, clock, saved, commands, target, saveAttempts } =
    await writingSession(t, { delayTurns, timerEvents });
  const saveCalls = () =>
    ipc.calls().filter(({ command }) => command === "edDocSave");
  const completionFlags = () => saveCalls().map(({ done }) => done);
  const waitOptions = {
    describe: () =>
      JSON.stringify({
        now: Date.now(),
        saveAttempts,
        calls: ipc.calls().map(({ command, callNumber, done }) => ({
          command,
          callNumber,
          done,
        })),
        held: ipc.held(),
        savedCount: saved.length,
        timerEvents: timerEvents.map(({ source, ...event }) => ({
          ...event,
          source: source?.stack?.split("\n")[3]?.trim(),
        })),
      }),
  };
  ipc.hold("edDocSave", 1);
  ipc.hold("edDocSave", 2);
  await clock.advance(saveIdleMs);
  await waitFor(() => ipc.held().length > 0, waitOptions);
  assert.deepEqual(ipc.held(), [{ command: "edDocSave", callNumber: 1 }]);

  // Hồi quy, xanh trên mã cũ khi không thêm lượt trễ.
  await clock.advance(replyDeadlineMs);
  await waitFor(() => saveCalls().length >= 2, waitOptions);
  assert.deepEqual(completionFlags(), [false, false]);

  await ipc.release("edDocSave", 1);
  await waitFor(() => {
    const [firstDone, resendDone] = completionFlags();
    return firstDone === true && resendDone === false && saved.length > 0;
  }, waitOptions);
  assert.deepEqual(completionFlags(), [true, false]);
  const { revision_id } = await commands.edDocOpen({
    ...target,
    workspace_key: null,
  });
  assert.deepEqual(saved, [revision_id]);

  await clock.advance(replyDeadlineMs);
  await ipc.release("edDocSave", 2);
  await waitFor(() => saveAttempts.succeeded >= 2, waitOptions);
  // `done` đến trước phản hồi. Nhường lượt để Autosave xử lý cả phản hồi muộn.
  await new Promise(setImmediate);
  const calls = saveCalls();
  assert.deepEqual(
    calls.map(({ done }) => done),
    [true, true],
  );
  // Lượt thừa có thể còn ở đoạn chờ trước khi vào nhật ký IPC.
  assert.equal(saveAttempts.started, 2);
  const [first, resend] = calls;
  assert.ok(first.req.op_id);
  assert.deepEqual(resend.req, first.req);
  assert.deepEqual(saved, [revision_id]);
}

const saveDelayTurns = [0, 5];
for (const delayTurns of saveDelayTurns) {
  test(`P-B19 3 and 5: resends at the reply deadline and accepts the first success (delayTurns=${delayTurns})`, (t) =>
    checkResend(t, delayTurns));
}

test("P-B32 3 and 5 repeated", async (t) => {
  for (const delayTurns of saveDelayTurns) {
    for (let iteration = 1; iteration <= 30; iteration += 1) {
      await t.test(
        `delayTurns=${delayTurns}, iteration=${iteration}`,
        (session) => checkResend(session, delayTurns),
      );
    }
  }
});

test("P-B19 6: records send order and counts per command despite reversed replies", async () => {
  installSampleHook();
  const ipc = sampleIpc();
  const commands = commandsWithEmptyStorage();
  ipc.hold("libStoryCreate", 1);
  ipc.hold("libStoryCreate", 2);
  ipc.hold("vaultOpen", 1);

  const first = commands.libStoryCreate({ op_id: "a" });
  const middle = commands.vaultOpen({ op_id: "b", vault_folder: null });
  const last = commands.libStoryCreate({ op_id: "a" });
  const journal = () =>
    ipc
      .calls()
      .map(({ command, req, callNumber }) => [command, req.op_id, callNumber]);
  const expected = [
    ["libStoryCreate", "a", 1],
    ["vaultOpen", "b", 1],
    ["libStoryCreate", "a", 2],
  ];
  assert.deepEqual(journal(), expected);
  await assert.rejects(ipc.release("libStoryCreate", 3), /No held call/);
  assert.equal(ipc.held().length, 3);

  await ipc.release("libStoryCreate", 2);
  const result = await last;
  assert.deepEqual(
    ipc.calls().map(({ done }) => done),
    [false, false, true],
  );
  await ipc.release("vaultOpen", 1);
  await middle;
  await ipc.release("libStoryCreate", 1);
  assert.deepEqual(await first, result);
  assert.deepEqual(
    ipc.calls().map(({ done }) => done),
    [true, true, true],
  );
  assert.deepEqual(journal(), expected);
});
