// Bộ thử chuyển quyền sửa giữa các khung (phiếu P-B95, Bảng ca 1–5, 10, 18–20), với phiên viết thật và cầu ghi lại
// thứ tự lệnh.
import assert from "node:assert/strict";
import { after, afterEach, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

let server;
let tabs;
let session;
let handovers;
let codes;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true },
    cacheDir: "node_modules/.cache/vite-edit-handover-test",
    optimizeDeps: { noDiscovery: true, include: [] },
    ssr: { optimizeDeps: { noDiscovery: true, include: [] } },
  });
  tabs = await server.ssrLoadModule("/src/lib/features/studio-tabs/tabs.ts");
  session = await server.ssrLoadModule("/src/lib/workspace/writing-session.ts");
  codes = await server.ssrLoadModule("/src/lib/types/gen/codes.ts");
  handovers = await server.ssrLoadModule("/src/lib/workspace/edit-handover.ts");
});

after(() => server.close());

const desks = [];
afterEach(async () => {
  for (const desk of desks.splice(0)) {
    desk.failSave = null;
    desk.handover.dispose();
    session.cancelWindowClose();
    await session.endActiveSession();
  }
});

// `retry` phải đúng với danh mục, sai thì giao diện coi là `internal.bug` (MHT-03).
const error = (code) => ({
  code,
  retry: codes.ERROR_RETRY[code],
  detail: null,
  fields: null,
});
const turn = () => new Promise((resolve) => setTimeout(resolve, 0));
const doc = (docId) => ({
  docId,
  contextId: "c",
  title: docId,
  label: docId,
  role: "side",
});

// Hai khung cùng tab: A là bản chính đang sửa, B là khung Phụ.
class Desk {
  log = [];
  errors = [];
  sessions = new Map();
  panes = new Map();
  editable = new Set();
  moving = null;
  failSave = null;
  failOpen = new Map();
  // Doc chỉ đọc được: mốc cũ của Tìm kiếm.
  frozen = new Set();
  holdSave = null;
  holdOpen = null;

  constructor(...docs) {
    let space = tabs.createDocWorkspace(doc("A"));
    space = tabs.setLayout(space, space.activeId, "col3");
    for (const id of docs)
      space = tabs.openFrame(space, space.activeId, doc(id));
    this.space = space;
    this.handover = new handovers.EditHandover({
      space: () => this.space,
      setSpace: (next) => (this.space = next),
      pane: (frameId) => Promise.resolve(this.pane(frameId)),
      onmoving: (frameId) => (this.moving = frameId),
    });
    desks.push(this);
  }

  frame(docId) {
    return this.space.tabs
      .flatMap((tab) => tab.frames)
      .find((frame) => frame.docId === docId);
  }

  get editing() {
    const place = tabs.findFrame(this.space, this.space.editFrameId ?? "");
    return place?.frame.docId ?? null;
  }

  get main() {
    return tabs.findMain(this.space)?.frame.docId ?? null;
  }

  pane(frameId) {
    const frame = tabs.findFrame(this.space, frameId)?.frame;
    if (!frame) return null;
    const { docId } = frame;
    return {
      settle: async () => void this.log.push(`settle ${docId}`),
      open: async () => {
        this.log.push(`open ${docId}`);
        await this.holdOpen;
        const code = this.failOpen.get(docId);
        if (code) {
          this.failOpen.delete(docId);
          throw error(code);
        }
        return {
          revision_id: `${docId}-0`,
          version_id: "v",
          can_edit: !this.frozen.has(docId),
          content: { type: "doc" },
        };
      },
      start: (opened) => {
        this.log.push(`start ${docId}`);
        if (!opened.can_edit) return;
        this.editable.add(docId);
        this.sessions.set(
          docId,
          session.startWriting({
            commands: {
              edDocSave: async (req) => {
                this.log.push(`save ${req.doc_id} ${req.save_kind}`);
                await this.holdSave;
                if (this.failSave) throw error(this.failSave);
                return { revision_id: `${req.doc_id}-1` };
              },
              edResumeSet: async () => ({}),
              cfgActivityMark: async () => ({}),
            },
            target: { context_id: "c", doc_id: docId },
            opened,
            readCaret: () => null,
            setEditable: (on) =>
              on ? this.editable.add(docId) : this.editable.delete(docId),
            onError: (received) => this.errors.push([docId, received.code]),
          }),
        );
      },
      fail: (received) => this.errors.push([docId, received.code]),
    };
  }

  async begin() {
    assert.equal(await this.handover.resume(), true);
    this.log.length = 0;
  }

  type(docId) {
    this.sessions
      .get(docId)
      .change({ type: "doc", content: [{ type: "paragraph" }] });
  }

  take(docId) {
    const { id } = this.frame(docId);
    return this.handover.request((space) => tabs.takeEdit(space, id));
  }

  makeMain(docId) {
    const { id } = this.frame(docId);
    return this.handover.request((space) => tabs.setMain(space, id));
  }
}

function gate() {
  let open;
  const held = new Promise((resolve) => (open = resolve));
  return { held, open };
}

test("case 1: one session_end for the old doc before the new doc opens", async () => {
  const desk = new Desk("B");
  await desk.begin();
  desk.type("A");
  assert.equal(await desk.take("B"), true);
  assert.deepEqual(desk.log, [
    "settle A",
    "save A auto",
    "save A session_end",
    "open B",
    "start B",
  ]);
  assert.deepEqual([desk.editing, desk.main], ["B", "A"]);
  assert.deepEqual([...desk.editable], ["B"]);
  assert.equal(desk.moving, null);
});

test("case 2: a failed save keeps the old doc and never opens the new one", async () => {
  const desk = new Desk("B");
  await desk.begin();
  const before = desk.space;
  desk.type("A");
  desk.failSave = "io.disk_full";
  assert.equal(await desk.makeMain("B"), false);
  assert.equal(desk.space, before);
  assert.deepEqual([...desk.editable], ["A"]);
  assert.deepEqual(desk.errors.at(-1), ["A", "io.disk_full"]);
  assert.ok(!desk.log.includes("open B"));
  desk.failSave = null;
  assert.equal(await desk.take("B"), true);
});

test("case 3: a target that cannot open reports there and the old doc writes again", async () => {
  const desk = new Desk("B");
  await desk.begin();
  const before = desk.space;
  desk.failOpen.set("B", "notfound.object");
  assert.equal(await desk.makeMain("B"), false);
  assert.deepEqual(desk.errors, [["B", "notfound.object"]]);
  assert.deepEqual([desk.editing, desk.main], ["A", "A"]);
  assert.deepEqual(desk.space.tabs, before.tabs);
  desk.log.length = 0;
  desk.type("A");
  assert.equal(await session.endActiveSession(), true);
  assert.deepEqual(desk.log, ["save A auto", "save A session_end"]);
});

test("case 3: when the old doc cannot reopen either, both frames say so", async () => {
  const desk = new Desk("B");
  await desk.begin();
  desk.failOpen.set("B", "notfound.object").set("A", "db.busy");
  assert.equal(await desk.take("B"), false);
  assert.deepEqual(desk.errors, [
    ["B", "notfound.object"],
    ["A", "db.busy"],
  ]);
  assert.equal(session.hasActiveSession(), false);
  // Không có phiên thì không khung nào được coi là đang sửa.
  assert.equal(desk.editing, null);
  // Xin lại quyền ở A là mở lại được.
  assert.equal(await desk.take("A"), true);
  assert.deepEqual([...desk.editable], ["A"]);
});

test("case 4: asking twice while the save is pending moves once", async () => {
  const desk = new Desk("B");
  await desk.begin();
  desk.type("A");
  const { held, open } = gate();
  desk.holdSave = held;
  const asked = [desk.take("B"), desk.take("B")];
  await turn();
  assert.equal(desk.moving, desk.frame("B").id);
  open();
  assert.deepEqual(await Promise.all(asked), [true, true]);
  assert.deepEqual(desk.log, [
    "settle A",
    "save A auto",
    "save A session_end",
    "open B",
    "start B",
  ]);
});

test("case 4: the last frame asked wins, before and during the open", async () => {
  const desk = new Desk("B", "C");
  await desk.begin();
  desk.type("A");
  const save = gate();
  desk.holdSave = save.held;
  void desk.take("B");
  await turn();
  const last = desk.take("C");
  save.open();
  assert.equal(await last, true);
  assert.ok(!desk.log.includes("open B"));
  assert.deepEqual([...desk.editable], ["C"]);

  desk.log.length = 0;
  const opening = gate();
  desk.holdOpen = opening.held;
  void desk.take("B");
  await turn();
  const back = desk.take("A");
  opening.open();
  assert.equal(await back, true);
  assert.deepEqual(desk.log, ["settle C", "open B", "open A", "start A"]);
  assert.deepEqual([...desk.editable], ["A"]);
});

test("case 10: a tab whose doc cannot be saved stays", async () => {
  const desk = new Desk("B");
  await desk.begin();
  const before = desk.space;
  desk.type("A");
  desk.failSave = "io.disk_full";
  const closeTab = (space) => tabs.closeTab(space, before.activeId);
  assert.equal(await desk.handover.close(closeTab), false);
  assert.equal(desk.space, before);
  assert.deepEqual([...desk.editable], ["A"]);
});

test("closing a read-only frame neither saves nor cancels a pending move", async () => {
  const desk = new Desk("B", "C");
  await desk.begin();
  desk.type("A");
  const { held, open } = gate();
  desk.holdSave = held;
  const move = desk.take("B");
  await turn();
  const closed = desk.frame("C").id;
  await desk.handover.close((space) => tabs.closeFrame(space, closed));
  assert.equal(desk.frame("C"), undefined);
  open();
  assert.equal(await move, true);
  assert.equal(desk.editing, "B");
});

test("closing the frame that is about to receive rights returns them", async () => {
  const desk = new Desk("B");
  await desk.begin();
  desk.type("A");
  const { held, open } = gate();
  desk.holdSave = held;
  const move = desk.take("B");
  await turn();
  const closed = desk.frame("B").id;
  await desk.handover.close((space) => tabs.closeFrame(space, closed));
  open();
  assert.equal(await move, true);
  assert.deepEqual([...desk.editable], ["A"]);
  assert.ok(!desk.log.includes("open B"));
});

test("case 18: closing the editing side frame saves once and the main doc writes", async () => {
  const desk = new Desk("B");
  await desk.begin();
  await desk.take("B");
  desk.log.length = 0;
  desk.type("B");
  const closed = desk.frame("B").id;
  const close = (space) => tabs.closeFrame(space, closed);
  assert.equal(await desk.handover.close(close), true);
  assert.deepEqual(desk.log, [
    "settle B",
    "save B auto",
    "save B session_end",
    "open A",
    "start A",
  ]);
  assert.equal(desk.frame("B"), undefined);
  assert.equal(desk.editing, "A");
});

test("case 18: a main doc that cannot open reports there; the closed frame stays closed", async () => {
  const desk = new Desk("B");
  await desk.begin();
  await desk.take("B");
  desk.failOpen.set("A", "notfound.object");
  const closed = desk.frame("B").id;
  await desk.handover.close((space) => tabs.closeFrame(space, closed));
  assert.equal(desk.frame("B"), undefined);
  assert.deepEqual(desk.errors, [["A", "notfound.object"]]);
  assert.equal(desk.editing, null);
  assert.equal(await desk.take("A"), true);
  assert.equal(desk.editing, "A");
});

test("closing the main frame leaves no frame editing", async () => {
  const desk = new Desk("B");
  await desk.begin();
  const closed = desk.frame("A").id;
  await desk.handover.close((space) => tabs.closeFrame(space, closed));
  assert.deepEqual([desk.editing, desk.main], [null, null]);
  assert.equal(session.hasActiveSession(), false);
});

test("case 19: asking for the old frame again while its save is pending keeps it", async () => {
  const desk = new Desk("B");
  await desk.begin();
  desk.type("A");
  const { held, open } = gate();
  desk.holdSave = held;
  void desk.take("B");
  await turn();
  const back = desk.take("A");
  open();
  assert.equal(await back, true);
  assert.ok(!desk.log.includes("open B"));
  assert.deepEqual([...desk.editable], ["A"]);
});

test("case 20: keeping writing after a close during a move gives A its rights back", async () => {
  const desk = new Desk("B");
  await desk.begin();
  desk.type("A");
  desk.failSave = "io.disk_full";
  assert.equal(await session.requestWindowClose(), false);
  desk.failSave = null;
  const { held, open } = gate();
  desk.holdSave = held;
  const move = desk.take("B");
  await turn();
  assert.equal(await session.requestWindowClose(), false);
  open();
  assert.equal(await move, false);
  assert.ok(!desk.log.includes("open B"));
  session.cancelWindowClose();
  assert.equal(await desk.handover.resume(), true);
  assert.deepEqual([desk.editing, [...desk.editable]], ["A", ["A"]]);
});

test("case 8: a new doc replaces the main doc after the save, and only then opens", async () => {
  const desk = new Desk("B");
  await desk.begin();
  desk.type("A");
  const place = (space) => tabs.placeDoc(space, doc("D"));
  assert.equal(await desk.handover.request(place), true);
  assert.deepEqual(desk.log, [
    "settle A",
    "save A auto",
    "save A session_end",
    "open D",
    "start D",
  ]);
  assert.deepEqual([desk.main, desk.editing], ["D", "D"]);
  assert.ok(desk.frame("B"));
});

test("a new main doc that cannot open returns rights to the side frame that had them", async () => {
  const desk = new Desk("B");
  await desk.begin();
  await desk.take("B");
  desk.failOpen.set("D", "notfound.object");
  const place = (space) => tabs.placeDoc(space, doc("D"));
  assert.equal(await desk.handover.request(place), false);
  assert.deepEqual(desk.errors, [["D", "notfound.object"]]);
  assert.deepEqual([desk.main, desk.editing], ["D", "B"]);
  assert.ok(desk.editable.has("B"));
});

test("leaving the Studio during a move changes nothing more", async () => {
  const desk = new Desk("B");
  await desk.begin();
  desk.type("A");
  const before = desk.space;
  const { held, open } = gate();
  desk.holdSave = held;
  const move = desk.take("B");
  await turn();
  desk.handover.dispose();
  open();
  assert.equal(await move, false);
  assert.equal(desk.space, before);
  assert.ok(!desk.log.includes("open B"));
});

test("making the frame that already edits the main doc only changes roles", async () => {
  const desk = new Desk("B");
  await desk.begin();
  await desk.take("B");
  desk.log.length = 0;
  assert.equal(await desk.makeMain("B"), true);
  assert.deepEqual(desk.log, []);
  assert.deepEqual([desk.main, desk.editing], ["B", "B"]);
});

test("case 21: a doc that only opens for reading never holds the edit right", async () => {
  const desk = new Desk("B");
  desk.frozen.add("A");
  assert.equal(await desk.handover.resume(), true);
  assert.deepEqual([desk.main, desk.editing], ["A", null]);
  assert.equal(await desk.take("B"), true);
  assert.deepEqual([desk.main, desk.editing], ["A", "B"]);
  // Xin quyền ở mốc cũ: khung B lại viết tiếp.
  await desk.take("A");
  assert.equal(desk.editing, "B");
  assert.deepEqual([...desk.editable], ["B"]);
  assert.equal(session.hasActiveSession(), true);
});

test("case 20: a move cut off before any frame has the right resumes at the main doc", async () => {
  const desk = new Desk("B");
  await desk.begin();
  await session.endActiveSession();
  desk.space = { ...desk.space, editFrameId: null };
  assert.equal(await desk.handover.resume(), true);
  assert.deepEqual([desk.main, desk.editing], ["A", "A"]);
  assert.ok(desk.editable.has("A"));
});
