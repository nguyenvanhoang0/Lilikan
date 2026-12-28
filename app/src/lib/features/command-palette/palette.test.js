// Bộ thử danh mục lệnh và phép tìm của Bảng lệnh (phiếu P-B83).
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

const MESSAGES = JSON.parse(
  readFileSync(new URL("./vi.json", import.meta.url), "utf8"),
);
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
      "insert.symbol",
      "timeline.plan_scene",
      "timeline.attach_scene",
      "wiki.create_profile",
      "document.rename",
      "tab.rename",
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
  assert.deepEqual(labels(find(">chen")[0]), [
    "Bảng",
    "Ảnh từ tệp",
    "Tham chiếu Wiki",
    "Ký hiệu",
  ]);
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
    "Tập trung 1",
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
