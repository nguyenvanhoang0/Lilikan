// Bộ thử danh mục lệnh và phép tìm của Bảng lệnh (phiếu P-B83).
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

const readMessages = (path) =>
  JSON.parse(readFileSync(new URL(path, import.meta.url), "utf8"));
const MESSAGES = {
  ...readMessages("../../i18n/vi.json"),
  ...readMessages("./vi.json"),
};
const CATALOG = readFileSync(
  new URL(
    "../../../../../docs/phat-trien/sqlite/danh_muc_ma.toml",
    import.meta.url,
  ),
  "utf8",
);

let server;
let commands;
let palette;
let studio;
let live;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true },
    // Thư mục đệm riêng và không gom phụ thuộc: các bộ thử chạy song song tranh nhau đổi tên `deps_ssr` trên Windows.
    cacheDir: "node_modules/.cache/vite-command-palette-test",
    optimizeDeps: { noDiscovery: true, include: [] },
    ssr: { optimizeDeps: { noDiscovery: true, include: [] } },
  });
  const load = (name) =>
    server.ssrLoadModule(`/src/lib/features/command-palette/${name}.ts`);
  commands = await load("commands");
  palette = await load("palette");
  studio = await load("studio-commands");
  live = await load("live");
});

after(() => server.close());

const chapter = (chapter_no, title = "Qua cầu") => ({
  kind: "chapter",
  id: `c${chapter_no}`,
  doc_id: `d${chapter_no}`,
  chapter_no,
  title,
  volume_title: "Quyển 1",
});

function find(raw, { mode = "commands", ...source } = {}) {
  const index = palette.buildIndex(
    {
      commands: commands.COMMANDS.map((command) => ({
        kind: "command",
        command,
        label: MESSAGES[command.labelKey],
        menu: MESSAGES[command.menuKey],
      })),
      chapters: [],
      docs: [],
      profiles: [],
      tags: [],
      resume: null,
      recentDocs: [],
      recentRows: [],
      ...source,
    },
    ({ chapter_no, title }) => `Chương ${chapter_no} · ${title}`,
  );
  return palette.searchPalette(index, palette.parseQuery(mode, raw));
}

const labels = (group) => group.rows.map(({ label }) => label);
const numbers = (group) => group.rows.map(({ chapter_no }) => chapter_no);

test("every command has a unique code, its texts and a known feature", () => {
  const { COMMANDS } = commands;
  assert.equal(new Set(COMMANDS.map(({ code }) => code)).size, COMMANDS.length);
  const features = CATALOG.split("[feature]")[1].split("\n[")[0];
  for (const { labelKey, menuKey, feature } of COMMANDS) {
    assert.ok(MESSAGES[labelKey], labelKey);
    assert.ok(MESSAGES[menuKey], menuKey);
    if (feature !== null) {
      const required = Array.isArray(feature) ? feature : [feature];
      for (const code of required) {
        assert.ok(features.includes(`"${code}"`), code);
      }
    }
  }
});

test("the writing commands of the ticket are the ones marked as writes", () => {
  const writing = commands.COMMANDS.filter(({ writes }) => writes);
  assert.deepEqual(
    writing.map(({ code }) => code),
    [
      "toolbar.link",
      "toolbar.undo",
      "toolbar.redo",
      "toolbar.bold",
      "toolbar.italic",
      "toolbar.cut",
      "more.find_replace",
      "format.strike",
      "format.clear",
      "paragraph.body",
      "paragraph.heading_1",
      "paragraph.heading_2",
      "paragraph.thought",
      "paragraph.quote",
      "paragraph.letter",
      "paragraph.poem",
      "insert.table",
      "insert.image",
      "insert.wiki_reference",
      "insert.scene_break",
      "insert.symbol.star",
      "insert.symbol.ellipsis",
      "insert.symbol.arrow",
      "insert.symbol.dash",
      "insert.symbol.guillemet_open",
      "insert.symbol.guillemet_close",
      "insert.symbol.double_open",
      "insert.symbol.double_close",
      "insert.symbol.single_open",
      "insert.symbol.single_close",
      "timeline.plan_scene",
      "timeline.attach_scene",
      "wiki.create_profile",
      "document.quick_idea",
      "document.rename",
      "side_frame.make_main",
    ],
  );
});

test("a source menu finds all of its commands, named matches first", () => {
  assert.deepEqual(labels(find(">bo cuc")[0]), [
    "Bố cục kế tiếp",
    "Một khung",
    "Hai cột",
    "Ba cột",
    "Một lớn hai chồng",
    "Hai trên một dưới",
  ]);
  assert.deepEqual(labels(find(">chen")[0]).slice(0, 5), [
    "Bảng",
    "Ảnh từ tệp",
    "Tham chiếu Wiki",
    "Dấu phân cảnh",
    "Dấu sao ✦",
  ]);
  assert.equal(find(">ky hieu")[0].total, 10);
  assert.deepEqual(labels(find(">dau sao")[0]), ["Dấu sao ✦"]);
});

test("a number finds that chapter, then longer numbers, then titles", () => {
  const chapters = [212, 121, 120, 112, 12, 1].map((no) => chapter(no));
  chapters.push(chapter(5, "Mười hai (12) chiếc ghe"));
  const [group] = find("12", { mode: "quick", chapters });
  assert.deepEqual(numbers(group), [12, 120, 121, 5]);
  assert.deepEqual(
    numbers(find("chương 12", { mode: "quick", chapters })[0]),
    [12, 120, 121],
  );
  // «ông» nằm trong chữ «Chương» nhưng không phải tên của Chương nào.
  assert.deepEqual(find("ông", { mode: "quick", chapters }), []);
});

test("chapters follow their number, not their text", () => {
  const chapters = [10, 9, 100, 2].map((no) => chapter(no));
  const [group] = find("qua cau", { mode: "quick", chapters });
  assert.deepEqual(numbers(group), [2, 9, 10, 100]);
});

test("prefixes work from both entries and quick open skips commands", () => {
  assert.deepEqual(labels(find(">tập", { mode: "quick" })[0]), [
    "Tập trung",
    "Tập trung 2",
  ]);
  assert.deepEqual(find("tập", { mode: "quick" }), []);
  assert.equal(find("tập")[0].code, "command");
});

test("a group shows eight rows and keeps the full count", () => {
  const chapters = Array.from({ length: 500 }, (_, index) =>
    chapter(index + 1),
  );
  const [group] = find("qua", { mode: "quick", chapters });
  assert.equal(group.rows.length, 8);
  assert.equal(group.total, 500);
});

test("a disabled feature removes its commands only", () => {
  const { COMMANDS, availableCommands } = commands;
  const left = availableCommands(COMMANDS, ["tl.lin"]);
  const gone = COMMANDS.filter((command) => !left.includes(command));
  assert.deepEqual(
    gone.map(({ code }) => code),
    [
      "timeline.plan_scene",
      "timeline.attach_scene",
      "tab.timeline",
      "tab.wiki_timeline",
    ],
  );
});

// Nghiệm thu P-B94: tắt wiki.prof thì «Wiki × Timeline» không hiện, «Timeline» vẫn hiện; tắt tl.lin thì cả hai không hiện.
test("disabling either wiki.prof or tl.lin hides Wiki × Timeline only as required", () => {
  const { COMMANDS, availableCommands } = commands;
  const codes = (disabled) =>
    availableCommands(COMMANDS, disabled).map(({ code }) => code);

  const withoutWiki = codes(["wiki.prof"]);
  assert.equal(withoutWiki.includes("tab.wiki_timeline"), false);
  assert.equal(withoutWiki.includes("tab.timeline"), true);

  const withoutTimeline = codes(["tl.lin"]);
  assert.equal(withoutTimeline.includes("tab.wiki_timeline"), false);
  assert.equal(withoutTimeline.includes("tab.timeline"), false);

  const withoutBoth = codes(["wiki.prof", "tl.lin"]);
  assert.equal(withoutBoth.includes("tab.wiki_timeline"), false);
  assert.equal(withoutBoth.includes("tab.timeline"), false);
  assert.equal(withoutBoth.includes("help.feature_library"), true);
});

test("arrows wrap around both ends", () => {
  assert.equal(palette.stepRow(3, 2, 1), 0);
  assert.equal(palette.stepRow(3, 0, -1), 2);
  assert.equal(palette.stepRow(0, 0, 1), 0);
});

test("a chapter without a number sorts last and is found by its title only", () => {
  const chapters = [chapter(null, "Mở đầu"), chapter(3), chapter(1)];
  const [byTitle] = find("mo dau", { mode: "quick", chapters });
  assert.deepEqual(numbers(byTitle), [null]);
  assert.deepEqual(find("0", { mode: "quick", chapters }), []);
  const [all] = find("a", { mode: "quick", chapters });
  assert.deepEqual(numbers(all), [1, 3, null]);
});

// ---------- app thật (P-B96) ----------

const view = (id, more = {}) => ({
  id,
  place: "page",
  titleKey: "command_palette.view_title",
  order: 1,
  ...more,
});
const EVERYTHING = {
  canRename: true,
  canCopy: true,
  canExport: true,
  canQuickIdea: true,
  canMakeMain: true,
  canSwap: true,
  canFocusMode: true,
  inFocusMode: true,
  hasStory: true,
};

test("the app lists exactly the commands that have something to run", () => {
  const views = [view("journey"), view("review", { needsParams: true })];
  const listed = studio.studioCommands(views, EVERYTHING);
  const codes = listed.map(({ code }) => code);
  assert.deepEqual(
    codes.toSorted(),
    [...studio.WIRED_CODES, "views.journey"].toSorted(),
  );
  for (const absent of ["toolbar.cut", "toolbar.link", "insert.table"])
    assert.ok(!codes.includes(absent), absent);
  // Mỗi mã gọi đúng một việc.
  for (const code of codes) {
    const calls = [];
    const actions = new Proxy(
      {},
      { get: (_, name) => (value) => calls.push([name, value]) },
    );
    studio.runStudioCommand(code, views, actions);
    assert.equal(calls.length, 1, code);
  }
});

test("a command follows the button that is only there in some situations", () => {
  for (const [need, code] of [
    ["canRename", "document.rename"],
    ["canCopy", "document.copy_plain"],
    ["canExport", "document.export_markdown"],
    ["canMakeMain", "side_frame.make_main"],
    ["canSwap", "side_frame.swap"],
    ["canFocusMode", "writing_mode.focus_1"],
    ["inFocusMode", "writing_mode.normal"],
    ["hasStory", "story.toolset"],
  ]) {
    const listed = studio.studioCommands([], { ...EVERYTHING, [need]: false });
    assert.ok(!listed.some((command) => command.code === code), code);
  }
});

test("a dimmed command says which of the two reasons applies", () => {
  const block = (
    code,
    readOnlyVault,
    paneEditable,
    focusEditable = paneEditable,
  ) =>
    commands.writeBlock(
      commands.COMMANDS.find((command) => command.code === code),
      { readOnlyVault, paneEditable, focusEditable },
    );
  assert.equal(block("toolbar.bold", false, true), null);
  assert.equal(block("toolbar.bold", false, false), "view_only");
  assert.equal(block("toolbar.bold", true, false), "read_only");
  // Focus ở khung chỉ xem mà tab có khung đang sửa: định dạng theo khung đang sửa, Tìm và thay theo focus.
  assert.equal(block("toolbar.bold", false, true, false), null);
  assert.equal(block("more.find_replace", false, true, false), "view_only");
  assert.equal(block("document.rename", false, false), null);
  assert.equal(block("document.rename", true, false), "read_only");
  assert.equal(block("tab.rename", true, false), null);
  assert.equal(block("layout.two_columns", true, false), null);
});

// Kho giả: một Truyện, một Quyển; mỗi trang bản thảo tối đa hai mục.
function library(more = {}) {
  const drafts = {
    null: ["n1", "n2", "n3"],
    v1: ["q1"],
  };
  return {
    libDocPlaceGet: ({ context_id, doc_id }) =>
      doc_id === "gone"
        ? Promise.reject({
            code: "notfound.object",
            retry: false,
            fields: null,
            detail: "",
          })
        : Promise.resolve({
            kind: "chapter",
            story_id: context_id === "ctx" ? "s1" : "s2",
            story_title: context_id === "ctx" ? "Bến" : "Truyện khác",
            volume_id: null,
            volume_title: null,
            chapter_id: `c-${doc_id}`,
            title: `Tên ${doc_id}`,
          }),
    libStoryGet: () =>
      Promise.resolve({ volumes: [{ volume_id: "v1", title: "Quyển 1" }] }),
    libChapterList: () =>
      Promise.resolve({
        chapters: [
          {
            chapter_id: "c1",
            volume_id: "v1",
            title: "Bến cũ",
            chapter_no: 1,
            doc_id: "d1",
          },
          {
            chapter_id: "c2",
            volume_id: null,
            title: "",
            chapter_no: null,
            doc_id: "d2",
          },
          {
            chapter_id: "c3",
            volume_id: null,
            title: "Chưa có bài",
            chapter_no: 2,
            doc_id: null,
          },
        ],
      }),
    libDraftList: ({ volume_id, offset }) => {
      const all = drafts[volume_id];
      return Promise.resolve({
        total: all.length,
        drafts: all.slice(offset, offset + 2).map((id) => ({
          doc_id: id,
          title: "",
          first_line: `Đầu ${id}`,
          updated_utc_ms: 0,
        })),
      });
    },
    edResumeGet: () =>
      Promise.resolve({
        point: { target: { context_id: "other", doc_id: "x" } },
        recent: ["d1", "gone", "q1"].map((doc_id, index) => ({
          target: { context_id: "ctx", doc_id },
          last_opened_utc_ms: 100 - index,
          open_count: 1,
        })),
      }),
    ...more,
  };
}
const MAIN = { context_id: "ctx", doc_id: "d1" };
const failing = () =>
  Promise.reject({ code: "db.busy", retry: true, fields: null, detail: "" });

test("quick open reads the chapters and every page of drafts in and out of volumes", async () => {
  const read = await live.loadQuickSource(library(), MAIN);
  assert.equal(read.error, null);
  assert.deepEqual(
    read.chapters.map(({ id, chapter_no, title, volume_title }) => [
      id,
      chapter_no,
      title,
      volume_title,
    ]),
    [
      ["c1", 1, "Bến cũ", "Quyển 1"],
      ["c2", null, "Chương chưa đặt tên", "Ngoài Quyển"],
    ],
  );
  assert.deepEqual(
    read.docs.map(({ id, title }) => [id, title]),
    ["n1", "n2", "n3", "q1"].map((id) => [id, `Đầu ${id}`]),
  );
  // Điểm ở Truyện khác chỉ có tên; Doc đã mất bị bỏ mà không thành lỗi.
  assert.equal(read.resume.target.title, "Tên x");
  assert.equal(read.resume.target.chapter_no, null);
  assert.deepEqual(
    read.recent.map(({ row }) => row.id),
    ["c1", "q1"],
  );
});

test("one failing list keeps the others and reports its error", async () => {
  const noChapters = await live.loadQuickSource(
    library({ libChapterList: failing }),
    MAIN,
  );
  assert.equal(noChapters.error.code, "db.busy");
  assert.equal(noChapters.docs.length, 4);
  assert.ok(noChapters.resume);
  const noResume = await live.loadQuickSource(
    library({ edResumeGet: failing }),
    MAIN,
  );
  assert.equal(noResume.error.code, "db.busy");
  assert.equal(noResume.chapters.length, 2);
  assert.equal(noResume.resume, null);
});

test("recent documents and commands mix by last use, eight at most", () => {
  const rows = Array.from({ length: 7 }, (_, index) => ({
    row: { kind: "doc", id: `d${index}` },
    at: 10 * (index + 1),
  }));
  live.rememberCommand("layout.one", 45);
  live.rememberCommand("tab.close", 100);
  const labeled = ["layout.one", "tab.close", "tab.rename"].map((code) => ({
    kind: "command",
    command: { code },
  }));
  const latest = live.latestFirst([...rows, ...live.recentCommands(labeled)]);
  assert.deepEqual(
    latest.map((row) => row.command?.code ?? row.id),
    ["tab.close", "d6", "d5", "d4", "layout.one", "d3", "d2", "d1"],
  );
});

test("profiles match every name, the exact one first", () => {
  const profile = (title, ...names) => ({
    kind: "profile",
    id: title,
    title,
    other_names: names.map((text) => ({ text, merged: false })),
  });
  const profiles = [
    profile("Con gái Ông Sáu"),
    profile("Ông Sáu", "Sáu Đò"),
    profile("Ông Sáu Lái"),
    profile("Hạnh"),
  ];
  const titles = (typed) =>
    find(typed, { profiles }).flatMap(({ rows }) =>
      rows.map(({ title }) => title),
    );
  assert.deepEqual(titles("@ong sau"), [
    "Ông Sáu",
    "Ông Sáu Lái",
    "Con gái Ông Sáu",
  ]);
  assert.deepEqual(titles("@SÁU đò"), ["Ông Sáu"]);
  assert.equal(titles("@").length, 4);
  // Chữ gõ không được khớp vắt qua hai tên.
  assert.deepEqual(titles("@ong sau sau do"), []);
});
