// Danh mục «Thư viện chức năng» và mục Trợ giúp (phiếu P-F70, ca 6, 11).
import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

let server;
let library;
let registry;
let settings;
let version;
let t;
let toolsets;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true, hmr: false, ws: false, watch: null },
    cacheDir: "node_modules/.cache/vite-feature-library-test",
    optimizeDeps: { noDiscovery: true, include: [] },
    ssr: { optimizeDeps: { noDiscovery: true, include: [] } },
  });
  const load = (path) => server.ssrLoadModule(`/src/lib/${path}.ts`);
  library = await load("features/settings-general/feature-library");
  settings = await load("features/settings-general/settings");
  version = await load("features/settings-general/version");
  toolsets = await load("features/toolset/catalog");
  registry = await load("shell/registry");
  ({ t } = await load("i18n/translate"));
});
after(() => server.close());

const ids = (query) =>
  library
    .findFeatures(query, t)
    .flatMap(({ entries }) => entries.map(({ id }) => id));

// Màn chỉ mở được từ một màn khác, hoặc là phần của một chức năng đã có trong danh mục.
const PARTS = new Set([
  "feature-library",
  // Cột trên ray: phần của Soạn thảo, Timeline, Ý tưởng, Phiên bản, Kiểm tra, Ghi chú.
  "idea-panel",
  "notes",
  "scene-panel",
  "versions",
  "writing-checks",
  "timeline",
  // Hộp Thêm thuật ngữ dựng trên trang hồ sơ Wiki (P-F76).
  "translation-term-add",
  "wiki-edit",
  "wiki-new",
  "wiki-profile",
]);

test("every real screen is in the catalogue, and the catalogue opens real screens only", () => {
  const real = registry.realFeatureViews().map(({ id }) => id);
  const opened = library.FEATURE_ENTRIES.flatMap(({ opening }) =>
    "id" in opening ? [opening.id] : [],
  );
  assert.deepEqual(
    real.filter((id) => !PARTS.has(id) && !opened.includes(id)),
    [],
  );
  assert.deepEqual(
    opened.filter((id) => !real.includes(id)),
    [],
  );
  const tabs = registry.storyTabViews().map(({ id }) => id);
  for (const { id, opening } of library.FEATURE_ENTRIES)
    if (opening.kind === "tab") assert.ok(tabs.includes(opening.id), id);
});

test("switches agree with the register, names and groups come from the tool catalogue", () => {
  for (const entry of library.FEATURE_ENTRIES) {
    for (const key of [
      entry.nameKey,
      library.groupKey(entry.group),
      `settings_general.features.${entry.id}`,
      `settings_general.features.${entry.id}.place`,
      ...(entry.words ? [`settings_general.features.${entry.id}.words`] : []),
    ])
      assert.notEqual(t(key), key, key);
    const view =
      "id" in entry.opening && registry.findFeatureView(entry.opening.id);
    if (!entry.feature) continue;
    const module = toolsets.CATALOG.modules.find(
      ({ id }) => id === entry.group,
    );
    assert.ok(module.features.some(({ key }) => key === entry.feature));
    if (view.feature) {
      assert.equal(entry.feature, view.feature);
      assert.equal(entry.scope, view.featureScope);
    }
  }
});

test("search ignores accents and finds a feature by what it does", () => {
  const found = ids("lịch");
  assert.ok(found.length > 0);
  assert.deepEqual(ids("lich"), found);
  assert.ok(found.includes("versions"));
  assert.deepEqual(ids("  NHÂN   vật "), ["wiki"]);
  assert.deepEqual(ids("phim tat"), ["keys"]);
  assert.equal(ids("").length, library.FEATURE_ENTRIES.length);
  assert.deepEqual(ids("đèn kéo quân"), []);
  // Từ tác giả hay gõ (Quyết định TL 31/12, MD-284).
  for (const [typed, id] of [
    ["tìm và thay", "find_replace"],
    ["thay thế", "find_replace"],
    ["mở nhanh", "quick_open"],
    ["nền tối", "look"],
    ["chủ đề", "look"],
    ["chia đôi", "two_panes"],
    ["hai khung", "two_panes"],
    ["tập trung", "focus"],
    ["toàn màn hình", "focus"],
  ])
    assert.ok(ids(typed).includes(id), typed);
  // Chưa làm thì không có trong danh mục.
  assert.deepEqual(ids("gia phả"), []);
});

test("the six help topics have two or three sentences, a button and a place in settings search", () => {
  assert.equal(settings.HELP_TOPICS.length, 6);
  for (const { id } of settings.HELP_TOPICS) {
    const text = t(`settings_general.help.${id}.description`);
    const sentences = text.split(/[.?!](?:\s|$)/u).filter(Boolean).length;
    assert.ok(sentences >= 2 && sentences <= 3, `${id}: ${sentences}`);
    assert.notEqual(
      t(`settings_general.help.${id}.open`),
      `settings_general.help.${id}.open`,
    );
    const name = t(`settings_general.help.${id}`);
    assert.ok(
      settings.findSettings(name, t).some((entry) => entry.id === id),
      name,
    );
  }
});

test("the version line carries seven characters of the commit, or says the build is local", () => {
  const commit = "a1b2c3d4e5f60718293a4b5c6d7e8f9012345678";
  assert.equal(
    version.versionText({ version: "0.1.0", commit }),
    "Lilikan 0.1.0 · a1b2c3d",
  );
  assert.equal(
    version.versionText({ version: "0.1.0", commit: null }),
    "Lilikan 0.1.0 · bản thử trên máy",
  );
});
