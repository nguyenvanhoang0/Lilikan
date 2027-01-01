// Bộ thử lượt ghi phiên bản (phiếu P-E25, Bất biến 1, 2, 3, 5) trên kho giả theo đúng luật của lõi ở `n4_versions`.
import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

let server;
let VersionWriter;
let codes;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true },
    cacheDir: "node_modules/.cache/vite-version-writer-test",
    optimizeDeps: { noDiscovery: true, include: [] },
    ssr: { optimizeDeps: { noDiscovery: true, include: [] } },
  });
  codes = await server.ssrLoadModule("/src/lib/types/gen/codes.ts");
  ({ VersionWriter } = await server.ssrLoadModule(
    "/src/lib/features/versions/version-writer.ts",
  ));
});

after(() => server.close());

const TARGET = { context_id: "c", doc_id: "d" };
const error = (code) => ({
  code,
  retry: codes.ERROR_RETRY[code],
  detail: null,
  fields: null,
});

// Một Doc với phiên bản, mốc, bản chính, bản đang viết và một khung viết.
class Desk {
  log = [];
  versions = [];
  revisions = [];
  working = null;
  main = "v1";
  auto = true;
  resume = [];
  editing = true;
  shown = "v1";
  // Lệnh ghi sau cùng: "refuse" là lõi từ chối, "lose" là đã ghi mà mất phản hồi, "drop" là chưa tới lõi.
  fail = null;
  unsaved = false;
  // Đọc danh sách để giữ mốc trước khi khôi phục lỗi hay quá hạn.
  markError = null;

  constructor() {
    this.#addVersion("v1", null);
    this.#write("v1-r1", "v1", "một");
    this.writer = new VersionWriter({
      target: TARGET,
      shownVersionId: () => this.shown,
      caret: () => ({ paragraph_id: "p", offset: 3 }),
      endSession: async () => {
        this.log.push("end");
        if (this.unsaved) return false;
        if (this.markError) throw this.markError;
        this.editing = false;
        return true;
      },
      reopen: async () => {
        this.log.push("reopen");
        // `ed_doc_open` không khóa không gian: bản đang viết.
        this.shown = this.#revision(this.working).version_id;
        this.editing = true;
      },
      commands: {
        verList: async () => this.list(),
        verCreate: (req) => this.#mutate("create", req),
        verCreateUndo: (req) => this.#mutate("undo_create", req),
        verSetMain: (req) => this.#mutate("set_main", req),
        verSetWorking: (req) => this.#mutate("set_working", req),
        verRestore: (req) => this.#mutate("restore", req),
        edResumeSet: async ({ scope, point }) => {
          this.log.push(`resume ${scope.kind}`);
          this.resume.push([scope.kind, point.version_id, point.revision_id]);
          return {};
        },
      },
    });
  }

  #addVersion(version_id, label) {
    const version_no = this.versions.length + 1;
    this.versions.push({ version_id, version_no, label });
  }

  #revision(id) {
    return this.revisions.find((item) => item.revision_id === id);
  }

  #write(revision_id, version_id, text) {
    this.revisions.push({ revision_id, version_id, text });
    this.versions.find((v) => v.version_id === version_id).tip_revision_id =
      revision_id;
    this.working = revision_id;
  }

  tip(versionId) {
    return this.versions.find((v) => v.version_id === versionId)
      .tip_revision_id;
  }

  text(versionId) {
    return this.#revision(this.tip(versionId)).text;
  }

  // Gõ vào khung: chữ vào bản đang hiện, bản chính tự động đi theo.
  type(text) {
    assert.ok(this.editing, "khung phải gõ được");
    assert.equal(this.#revision(this.working).version_id, this.shown);
    this.#write(
      `r${String(this.revisions.length)}`,
      this.shown,
      this.text(this.shown) + text,
    );
    if (this.auto) this.main = this.shown;
  }

  // Mở Chương từ mục lục: hiện bản chính, bản đang viết không đổi.
  openMain() {
    this.shown = this.main;
  }

  list() {
    return structuredClone({
      main_version_id: this.main,
      main_auto: this.auto,
      working_revision_id: this.working,
      versions: this.versions,
      revisions: this.revisions,
      checkpoints: [],
    });
  }

  sent = [];
  // Việc chen vào giữa lúc đọc danh sách và lúc lệnh ghi tới lõi.
  between = null;

  async #mutate(kind, req) {
    this.log.push(kind);
    this.sent.push([kind, req]);
    // Đặt bản chính không chạm chỗ viết nên chạy khi phiên còn mở.
    assert.equal(this.editing, kind === "set_main", "phiên viết lúc ghi");
    const between = this.between;
    this.between = null;
    between?.();
    const fail = this.fail?.[0] === kind ? this.fail[1] : null;
    if (fail) this.fail = null;
    if (fail === "refuse") throw error("db.integrity");
    if (fail === "drop") throw error("op.timeout");
    const res = this.#apply(kind, req);
    if (fail === "lose") throw error("op.timeout");
    return res;
  }

  #apply(kind, req) {
    const { op_id } = req;
    const replayed =
      kind === "create"
        ? this.versions.some((v) => v.version_id === op_id)
        : kind === "restore" && this.#revision(op_id) !== undefined;
    if (replayed) return {};
    if (kind === "undo_create") {
      const { revision_id } = this.#revision(this.tip(req.version_id));
      if (revision_id !== `${req.version_id}-r`) throw error("conflict.state");
      this.versions = this.versions.filter(
        (v) => v.version_id !== req.version_id,
      );
      if (this.working === revision_id) this.working = req.return_revision_id;
      return {};
    }
    if (kind === "set_main") {
      const main = req.version_id ?? this.main;
      const auto = req.version_id === null;
      if (main === this.main && auto === this.auto) return {};
      if (req.expected_rev !== this.working) throw error("conflict.stale");
      this.auto = auto;
      this.main = main;
      return {};
    }
    if (req.expected_rev !== this.working) throw error("conflict.stale");
    if (kind === "create") {
      const { text } = this.#revision(req.source_revision_id ?? this.working);
      this.#addVersion(op_id, req.label);
      this.#write(`${op_id}-r`, op_id, text);
    } else if (kind === "restore") {
      const { version_id } = this.#revision(this.working);
      this.#write(
        op_id,
        version_id,
        this.#revision(req.source_revision_id).text,
      );
    } else this.working = this.tip(req.version_id);
    return {};
  }
}

const create = { kind: "create", label: null };

// Bản chính đặt tay là v1, đang viết v2 «một hai».
async function writingV2() {
  const desk = new Desk();
  const { list } = await desk.writer.run(create);
  const v2 = list.versions[1].version_id;
  desk.type(" hai");
  desk.main = "v1";
  desk.auto = false;
  desk.log = [];
  desk.sent = [];
  desk.resume = [];
  return { desk, v2 };
}

test("ca 1, 12: tạo v2 rồi gõ thì chữ vào v2, điểm Viết tiếp đã sang v2", async () => {
  const desk = new Desk();
  const result = await desk.writer.run(create);
  assert.equal(result.status, "done");
  assert.deepEqual(result.undo, {
    kind: "undo_create",
    versionId: result.list.versions[1].version_id,
    returnRevisionId: "v1-r1",
  });
  assert.deepEqual(desk.log, [
    "end",
    "create",
    "resume doc",
    "resume space",
    "reopen",
  ]);
  const v2 = result.list.versions[1].version_id;
  assert.deepEqual(desk.resume, [
    ["doc", v2, `${v2}-r`],
    ["space", v2, `${v2}-r`],
  ]);
  desk.type(" thêm");
  assert.equal(desk.text(v2), "một thêm");
  assert.equal(desk.text("v1"), "một");
});

test("ca 2: khôi phục khi đang viết v2 thì mốc và chữ gõ sau ở v2; Hoàn tác trả bản trước", async () => {
  const { desk, v2 } = await writingV2();
  const result = await desk.writer.run({
    kind: "restore",
    revisionId: "v1-r1",
  });
  assert.equal(desk.shown, v2);
  assert.equal(desk.text(v2), "một");
  await desk.writer.run(result.undo);
  desk.type("!");
  assert.equal(desk.text(v2), "một hai!");
  assert.equal(desk.text("v1"), "một");
});

test("ca 3: mở từ mục lục thấy v1, Tạo lấy v1 làm nguồn", async () => {
  const { desk } = await writingV2();
  desk.openMain();
  const result = await desk.writer.run(create);
  assert.equal(result.status, "done");
  const v3 = result.list.versions[2].version_id;
  assert.equal(desk.text(v3), "một");
  assert.deepEqual([desk.main, desk.auto], ["v1", false]);
});

test("ca 4: mở từ mục lục thấy v1, Khôi phục ghi vào v1", async () => {
  const { desk, v2 } = await writingV2();
  const source = desk.working;
  desk.openMain();
  await desk.writer.run({ kind: "restore", revisionId: source });
  assert.equal(desk.shown, "v1");
  assert.equal(desk.text("v1"), "một hai");
  assert.equal(desk.tip(v2), source);
});

test("màn hiện bản không phải bản chính lẫn bản đang viết: khôi phục vào bản trên màn", async () => {
  const { desk } = await writingV2();
  desk.openMain();
  // Bản chính đổi ở nơi khác sau khi màn đã mở v1.
  const third = await desk.writer.run(create);
  desk.main = third.list.versions[2].version_id;
  desk.shown = "v1";
  desk.sent = [];
  const result = await desk.writer.run({
    kind: "restore",
    revisionId: "v1-r1",
  });
  assert.equal(result.status, "done");
  assert.deepEqual(
    desk.sent.map(([kind]) => kind),
    ["set_working", "restore"],
  );
  assert.equal(desk.shown, "v1");
});

test("P-F46 ca 12: đặt v1 làm bản chính, phiên viết v2 còn nguyên, chữ gõ sau vào v2", async () => {
  const { desk, v2 } = await writingV2();
  desk.main = v2;
  const result = await desk.writer.run({ kind: "set_main", versionId: "v1" });
  assert.equal(result.status, "done");
  // Không khép phiên, không mở lại: con trỏ, chữ chưa lưu và lượt hoàn tác của trang còn.
  assert.deepEqual(desk.log, ["set_main"]);
  desk.type("!");
  assert.equal(desk.text(v2), "một hai!");
  assert.equal(desk.text("v1"), "một");
  assert.deepEqual([desk.main, desk.auto], ["v1", false]);
});

test("P-F46 ca 12: mất phản hồi khi đặt bản chính lúc đang viết bản khác vẫn coi là xong", async () => {
  const { desk, v2 } = await writingV2();
  desk.main = v2;
  desk.fail = ["set_main", "lose"];
  const result = await desk.writer.run({ kind: "set_main", versionId: "v1" });
  assert.equal(result.status, "done");
  assert.equal(desk.sent.length, 1);
});

test("P-F46 ca 12: tự lưu chen vào lúc đặt bản chính thì đọc lại rồi đặt tiếp", async () => {
  const { desk, v2 } = await writingV2();
  desk.main = v2;
  desk.between = () => desk.type("!");
  const result = await desk.writer.run({ kind: "set_main", versionId: "v1" });
  assert.equal(result.status, "done");
  assert.equal(desk.main, "v1");
  assert.equal(desk.text(v2), "một hai!");
});

test("P-F46 ca 12b: đặt v1 làm bản chính, không gõ, rồi khôi phục, tạo và hoàn tác đều chạy ở v2", async () => {
  const { desk, v2 } = await writingV2();
  desk.main = v2;
  await desk.writer.run({ kind: "set_main", versionId: "v1" });
  const restored = await desk.writer.run({
    kind: "restore",
    revisionId: `${v2}-r`,
  });
  assert.equal(restored.status, "done");
  const back = desk.working;
  const made = await desk.writer.run(create);
  assert.equal(made.status, "done");
  assert.equal((await desk.writer.run(made.undo)).status, "done");
  assert.deepEqual([desk.shown, desk.working], [v2, back]);
  assert.equal(desk.versions.length, 2);
});

test("P-F46 ca 13: «Viết bản này» dời chỗ viết sang v1, bản chính giữ nguyên", async () => {
  const { desk, v2 } = await writingV2();
  desk.main = v2;
  const result = await desk.writer.run({
    kind: "set_working",
    versionId: "v1",
  });
  assert.equal(result.status, "done");
  assert.deepEqual([desk.shown, desk.main], ["v1", v2]);
  assert.deepEqual(desk.resume, [
    ["doc", "v1", "v1-r1"],
    ["space", "v1", "v1-r1"],
  ]);
  desk.type("!");
  assert.equal(desk.text("v1"), "một!");
  assert.equal(desk.text(v2), "một hai");
});

test("P-F46 ca 4: tạo từ mốc đang đọc, bản chính không bị ghim, Hoàn tác về đúng v2", async () => {
  const { desk, v2 } = await writingV2();
  desk.auto = true;
  desk.main = v2;
  const working = desk.working;
  const result = await desk.writer.run({
    ...create,
    sourceRevisionId: "v1-r1",
  });
  assert.equal(result.status, "done");
  assert.equal(desk.text(desk.shown), "một");
  assert.deepEqual([desk.main, desk.auto], [v2, true]);
  await desk.writer.run(result.undo);
  assert.deepEqual([desk.shown, desk.working], [v2, working]);
});

test("ca 6: bản chính tự động, đặt v1 rồi Hoàn tác thì tự động trở lại", async () => {
  const desk = new Desk();
  const result = await desk.writer.run({ kind: "set_main", versionId: "v1" });
  assert.equal(desk.auto, false);
  await desk.writer.run(result.undo);
  assert.equal(desk.auto, true);
});

test("ca 7: chưa lưu được phần đang viết thì không ghi gì, phiên còn mở", async () => {
  const desk = new Desk();
  desk.unsaved = true;
  assert.deepEqual(await desk.writer.run(create), { status: "unsaved" });
  assert.deepEqual(desk.log, ["end"]);
  assert.ok(desk.editing);
});

test("ca 8: lõi từ chối thì báo lỗi, khung gõ tiếp được ở bản cũ", async () => {
  const desk = new Desk();
  desk.fail = ["create", "refuse"];
  const result = await desk.writer.run(create);
  assert.equal(result.status, "failed");
  assert.equal(result.error.code, "db.integrity");
  assert.equal(desk.versions.length, 1);
  desk.type("!");
  assert.equal(desk.text("v1"), "một!");
});

test("ca 9, 11: mất phản hồi mà lõi đã ghi thì coi là xong, không gửi lần hai", async () => {
  for (const action of [create, { kind: "restore", revisionId: "v1-r1" }]) {
    const desk = new Desk();
    desk.fail = [action.kind, "lose"];
    const result = await desk.writer.run(action);
    assert.equal(result.status, "done");
    assert.equal(desk.sent.length, 1);
    assert.equal(desk.working, result.list.working_revision_id);
  }
});

// Cả lượt ghi lẫn lượt đọc lại danh sách đều mất: khung mở lại ở v2, tác giả gõ rồi mới bấm Thử lại.
test("ca 9, 11: Thử lại sau khi đã gõ gửi đúng yêu cầu đầu, một phiên bản, chữ còn", async () => {
  for (const action of [create, { kind: "restore", revisionId: "v1-r1" }]) {
    const desk = new Desk();
    desk.fail = [action.kind, "lose"];
    const list = desk.list.bind(desk);
    let reads = 0;
    desk.list = () => {
      reads += 1;
      if (reads === 2) throw error("op.timeout");
      return list();
    };
    const first = await desk.writer.run(action);
    assert.equal(first.status, "failed");
    desk.type(" gõ");
    const typed = desk.working;
    const versions = desk.versions.length;
    const second = await first.retry();
    assert.equal(second.status, "done");
    assert.deepEqual(desk.sent[1], desk.sent[0]);
    assert.equal(desk.versions.length, versions);
    assert.equal(desk.working, typed);
    assert.equal(desk.text(desk.shown), "một gõ");
  }
});

test("ca 9: yêu cầu chưa tới lõi, Thử lại tạo đúng một phiên bản", async () => {
  const desk = new Desk();
  desk.fail = ["create", "drop"];
  const first = await desk.writer.run(create);
  assert.equal(first.status, "failed");
  assert.equal((await first.retry()).status, "done");
  assert.equal(desk.versions.length, 2);
});

test("bấm hai lần khi đang ghi chỉ ghi một lượt", async () => {
  const desk = new Desk();
  const [a, b] = await Promise.all([
    desk.writer.run(create),
    desk.writer.run(create),
  ]);
  assert.equal(a, b);
  assert.equal(desk.versions.length, 2);
});

test("a mark that cannot be kept before a restore fails without writing or reopening", async () => {
  const desk = new Desk();
  desk.markError = error("op.timeout");
  const result = await desk.writer.run({
    kind: "restore",
    revisionId: "v1-r1",
  });
  assert.equal(result.status, "failed");
  assert.equal(result.error.code, "op.timeout");
  // Làm lại từ đầu, không gửi lại yêu cầu nào.
  assert.equal(result.retry, null);
  // Khung đã tự mở lại trước khi ném.
  assert.deepEqual(desk.log, ["end"]);
});
