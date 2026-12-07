// Bộ thử phiên viết (phiếu P-B10): chốt `session_end`, ghi điểm Viết tiếp cho Doc và không gian, đối chiếu SD-02.
import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

let server;
let session;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true },
  });
  session = await server.ssrLoadModule("/src/lib/workspace/writing-session.ts");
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
};

function recordingCommands() {
  const saves = [];
  const points = [];
  const marks = [];
  let revision = 0;
  return {
    saves,
    points,
    marks,
    commands: {
      edDocSave(req) {
        saves.push(req);
        revision += 1;
        return Promise.resolve({ revision_id: `r${revision}` });
      },
      edResumeSet(req) {
        points.push(req);
        return Promise.resolve({ point: req.point });
      },
      cfgDiagMark(req) {
        marks.push(req.observation);
        return Promise.resolve({ accepted: true });
      },
    },
  };
}

test("end saves as session_end and records the doc and space points at the saved revision", async () => {
  const { saves, points, commands } = recordingCommands();
  const caret = { paragraph_id: "p1", offset: 4 };
  const writing = session.startWriting({
    commands,
    target,
    opened,
    readCaret: () => caret,
  });
  writing.change({ type: "doc", content: [{ type: "paragraph" }] });
  await Promise.all([writing.end(), writing.end()]);

  assert.deepEqual(
    saves.map((req) => [req.save_kind, req.expected_rev, req.pane_id]),
    [["session_end", "r0", session.MAIN_PANE_ID]],
  );
  // Một lượt sau lần lưu thành công, một lượt khi khép phiên; mỗi lượt ghi Doc rồi không gian.
  assert.deepEqual(
    points.map((req) => [req.workspace_key, req.scope.kind]),
    [
      [session.WORKSPACE_KEY, "doc"],
      [session.WORKSPACE_KEY, "space"],
      [session.WORKSPACE_KEY, "doc"],
      [session.WORKSPACE_KEY, "space"],
    ],
  );
  for (const req of points) {
    assert.deepEqual(req.point, {
      target,
      version_id: "v0",
      revision_id: "r1",
      caret,
      scroll_ratio: null,
    });
  }
  // Phiên đã khép: không còn phiên đang mở để chốt khi đóng cửa sổ.
  await session.endActiveSession();
  assert.equal(saves.length, 1);
});

test("a failed save still records the point at the last durable revision", async () => {
  const { points, commands } = recordingCommands();
  commands.edDocSave = () =>
    Promise.reject({
      code: "conflict.stale",
      retry: false,
      detail: null,
      fields: null,
    });
  const errors = [];
  const writing = session.startWriting({
    commands,
    target,
    opened,
    readCaret: () => null,
    onError: (error) => errors.push(error.code),
  });
  writing.change({ type: "doc", content: [] });
  await writing.end();
  assert.deepEqual(errors, ["conflict.stale"]);
  assert.deepEqual(
    points.map((req) => req.point.revision_id),
    ["r0", "r0"],
  );
});

test("startup without a space point reports missing_context once", async () => {
  const { marks, commands } = recordingCommands();
  commands.edResumeGet = () =>
    Promise.resolve({
      point: null,
      reason: null,
      recent: [],
      resume_relocated: false,
    });
  assert.equal(await session.findStartupResume(commands), null);
  assert.equal(marks.length, 1);
  assert.equal(marks[0].kind, "resume");
  assert.equal(marks[0].entry, "automatic");
  assert.equal(marks[0].result, "missing_context");
  assert.equal(marks[0].editable_ms, null);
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
    });
  const resume = await session.findStartupResume(commands);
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
