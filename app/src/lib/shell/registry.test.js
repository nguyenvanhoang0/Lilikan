// Sổ đăng ký màn, chữ theo thư mục và tuyến `#/p` (phiếu P-B62).
import assert from "node:assert/strict";
import { glob, readFile } from "node:fs/promises";
import path from "node:path";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";
import {
  messageProblems,
  viewProblems,
} from "../../../tests/support/feature-checks.js";

const root = fileURLToPath(new URL("../../../", import.meta.url));

const openServer = () =>
  createServer({
    root,
    logLevel: "error",
    server: { middlewareMode: true, hmr: false, ws: false, watch: null },
    // Chỗ nhớ đệm riêng và không gói sẵn thư viện, để không làm máy chủ dev đang chạy phải gói lại.
    cacheDir: "node_modules/.cache/vite-registry-test",
    optimizeDeps: { noDiscovery: true, include: [] },
    ssr: { optimizeDeps: { noDiscovery: true, include: [] } },
  });

async function sourceFiles(patterns) {
  const files = [];
  for await (const file of glob(patterns, { cwd: root }))
    files.push(file.replaceAll(path.sep, "/"));
  return files.sort();
}

let server;
before(async () => {
  server = await openServer();
  const { loadSampleViews } = await server.ssrLoadModule(
    "/src/lib/shell/registry.ts",
  );
  await loadSampleViews();
});
after(async () => {
  await server?.close();
});

test("view ids are unique across every register file", async () => {
  const files = await sourceFiles([
    "src/lib/features/*/register.ts",
    "src/lib/features/*/register.sample.ts",
    "src/lib/shell/demo/register.sample.ts",
  ]);
  assert.ok(files.includes("src/lib/shell/demo/register.sample.ts"));
  const sources = [];
  for (const file of files) {
    const { default: views } = await server.ssrLoadModule(`/${file}`);
    sources.push({ path: file, views });
  }
  assert.deepEqual(viewProblems(sources), []);
});

test("message keys are unique and carry their folder prefix", async () => {
  const files = await sourceFiles([
    "src/lib/i18n/vi.json",
    "src/lib/features/*/vi.json",
    "src/lib/shell/demo/vi.json",
  ]);
  assert.ok(files.includes("src/lib/shell/demo/vi.json"));
  const sources = await Promise.all(
    files.map(async (file) => ({
      path: file,
      messages: JSON.parse(await readFile(path.join(root, file), "utf8")),
      folder: file.startsWith("src/lib/i18n/")
        ? undefined
        : path.posix.basename(path.posix.dirname(file)),
    })),
  );
  assert.deepEqual(messageProblems(sources), []);
});

test("every registered title has text", async () => {
  const { t } = await server.ssrLoadModule("/src/lib/i18n/translate.ts");
  const { featureViews } = await server.ssrLoadModule(
    "/src/lib/shell/registry.ts",
  );
  for (const { titleKey } of featureViews())
    assert.notEqual(t(titleKey), titleKey);
});

test("a clash names both files", () => {
  assert.deepEqual(
    viewProblems([
      { path: "features/a/register.ts", views: [{ id: "x" }] },
      { path: "features/b/register.sample.ts", views: [{ id: "x" }] },
    ]),
    ['duplicate id "x": features/a/register.ts, features/b/register.sample.ts'],
  );
  assert.deepEqual(
    messageProblems([
      { path: "i18n/vi.json", messages: { "wiki_browse.title": "" } },
      {
        path: "features/wiki-browse/vi.json",
        folder: "wiki-browse",
        messages: { "wiki_browse.title": "", "wiki.title": "" },
      },
    ]),
    [
      'duplicate key "wiki_browse.title": i18n/vi.json, features/wiki-browse/vi.json',
      'key "wiki.title" lacks prefix "wiki_browse.": features/wiki-browse/vi.json',
    ],
  );
});

test("views are listed by order, then id, and filtered by place", async () => {
  const { sortViews } = await server.ssrLoadModule(
    "/src/lib/shell/registry.ts",
  );
  const view = (id, order) => ({ id, order });
  assert.deepEqual(
    sortViews([view("b", 2), view("c", 1), view("a", 2)]).map(({ id }) => id),
    ["c", "a", "b"],
  );
  const { featureViews } = await server.ssrLoadModule(
    "/src/lib/shell/registry.ts",
  );
  assert.ok(featureViews("library").some(({ id }) => id === "demo-library"));
  assert.ok(featureViews("tool").every(({ place }) => place === "tool"));
});

test("viewState reads ?state= and falls back to normal", async () => {
  const { viewState, VIEW_STATES } = await server.ssrLoadModule(
    "/src/lib/shell/view-state.ts",
  );
  assert.deepEqual(VIEW_STATES, [
    "normal",
    "first",
    "loading",
    "read_only",
    "busy",
    "locked",
    "off",
    "many",
    "no_match",
  ]);
  for (const state of VIEW_STATES)
    assert.equal(viewState(new URLSearchParams({ state })), state);
  assert.equal(viewState(new URLSearchParams("state=xyz")), "normal");
  assert.equal(viewState(new URLSearchParams()), "normal");
});

test("routes keep the view id and its parameters", async () => {
  const { parseRoute, routeHref } =
    await server.ssrLoadModule("/src/app/router.ts");
  const route = parseRoute("#/p/demo-library?state=busy&q=b%E1%BA%BFn");
  assert.equal(route.page, "feature");
  assert.equal(route.id, "demo-library");
  assert.equal(route.params.get("q"), "bến");
  assert.deepEqual(parseRoute(routeHref(route)), route);
  assert.equal(parseRoute("#/p").page, "feature_list");
  for (const hash of [
    "#/p/%",
    "#/p/khong-co",
    "#/p/demo-library/x",
    "#/p/",
    "#/px",
  ])
    assert.equal(parseRoute(hash).page, "not_found", hash);
});

test("the Tauri window has neither the list nor the samples", async () => {
  globalThis.isTauri = true;
  const tauriServer = await openServer();
  try {
    const { parseRoute } =
      await tauriServer.ssrLoadModule("/src/app/router.ts");
    for (const hash of ["#/p", "#/p/demo-library", "#/p/demo-tool"])
      assert.equal(parseRoute(hash).page, "not_found", hash);
  } finally {
    delete globalThis.isTauri;
    await tauriServer.close();
  }
});
