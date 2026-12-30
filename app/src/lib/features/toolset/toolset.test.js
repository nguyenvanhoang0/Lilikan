// Bộ thử dòng xem trước và tên của bộ công cụ (phiếu P-B84, P-E04). Kết quả bật tắt lấy từ cầu mẫu, đã so với lõi ở
// `bridge/sample-tools.test.js`; ở đây chỉ thử cách màn đọc kết quả đó.
import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

let server;
let catalog;
let toolset;
let preview;
let labels;
let bridge;
let generated;
let i18n;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true },
    // Thư mục đệm riêng và không gom phụ thuộc: các bộ thử chạy song song tranh nhau đổi tên `deps_ssr` trên Windows.
    cacheDir: "node_modules/.cache/vite-toolset-test",
    optimizeDeps: { noDiscovery: true, include: [] },
    ssr: { optimizeDeps: { noDiscovery: true, include: [] } },
  });
  const load = (path) => server.ssrLoadModule(`/src/lib/${path}.ts`);
  catalog = (await load("features/toolset/catalog")).CATALOG;
  toolset = await load("features/toolset/toolset");
  preview = await load("features/toolset/preview");
  labels = await load("features/toolset/labels");
  bridge = await load("bridge/sample-tools");
  generated = (await load("types/gen/tool-catalog")).TOOL_CATALOG;
  i18n = await load("i18n/translate");
});

after(() => server.close());

const WIKI = "m02_wiki";
const REL = "m03_rel";
const TL = "m04_tl";
const PROP = "m06_prop";
const MOC = "m07_moc";
const VOLUME = "volume-2";

// Một Truyện có một Quyển trên phép tính của cầu mẫu.
function book(...edits) {
  let ops = 0;
  const tools = bridge.sampleTools({
    state: bridge.emptyTools(),
    persist: () => undefined,
    readOnly: false,
    fail: (code) => {
      throw new Error(code);
    },
    storyOf: ({ kind }) => (kind === "library" ? null : "story-1"),
    volumesOf: () => [VOLUME],
  });
  const read = (scope) => tools.get(toolset.targetOf(scope, "story-1"));
  const send = (scope, kind, edit) => {
    const { kit, stamp } = read(scope);
    return tools.change({
      op_id: `op-${(ops += 1)}`,
      target: toolset.targetOf(scope, "story-1"),
      stamp,
      action: {
        kind,
        edit: toolset.coreEdit(edit, toolset.kitAt(scope, kit)),
      },
    });
  };
  const own = {
    read,
    look: (scope, edit) =>
      preview.previewLines(scope, edit, send(scope, "preview", edit)),
    state: (id, scope = "story") => toolset.readStates(read(scope)).get(id),
    apply(scope, ...list) {
      for (const edit of list) send(scope, "apply", edit);
      return own;
    },
  };
  return own.apply("story", ...edits);
}

const brief = ({ lines }) =>
  lines.map((line) =>
    [line.kind, line.module, line.volume].filter(Boolean).join(" "),
  );
const texts = ({ lines }) =>
  lines.map((line) =>
    labels.lineText(line, {
      storyTitle: "Mùa gió chướng",
      volumes: [{ id: VOLUME, title: "Quyển 2" }],
    }),
  );

const off = (module) => ({ kind: "switch", module, on: false });
const on = (module) => ({ kind: "switch", module, on: true });
const level = (module, value) => ({ kind: "level", module, level: value });
const base = (value) => ({ kind: "base", base: value });
const packs = (...value) => ({ kind: "packs", packs: value });
const reset = (module) => ({ kind: "reset", module });

test("every_code_of_the_generated_catalog_has_its_name", () => {
  const { modules, bases, packs: allPacks, packGroups } = generated;
  const named = [
    ...modules
      .flatMap(({ features }) => features)
      .map((item) => ["feature", item]),
    ...bases.map((item) => ["base", item]),
    ...allPacks.map((item) => ["pack", item]),
    ...packGroups.map((item) => ["pack_group", item]),
  ];
  for (const [kind, { key, name }] of named)
    assert.equal(i18n.t(`toolset.${kind}.${key}`), name);
  for (const { id } of modules)
    for (const key of [`toolset.module.${id}`, `toolset.description.${id}`])
      assert.notEqual(i18n.t(key), key);
});

test("rows_keep_the_design_order_with_roots_before_what_needs_them", () => {
  assert.deepEqual(
    catalog.modules.map(({ id }) => id).toSorted(),
    generated.modules.map(({ id }) => id).toSorted(),
  );
  const seen = new Set();
  for (const { id, requires } of catalog.modules) {
    assert.ok(
      requires.every((root) => seen.has(root)),
      id,
    );
    seen.add(id);
  }
});

test("turning_on_a_module_brings_its_roots_at_basic_and_marks_them", () => {
  const free = book(base("free"));
  assert.deepEqual(brief(free.look("story", on(REL))), [
    `on ${WIKI}`,
    `on ${REL}`,
  ]);
  free.apply("story", on(MOC));
  for (const id of [WIKI, TL, MOC]) assert.equal(free.state(id).mode, "basic");
  assert.deepEqual(free.read("story").own_modules, [WIKI, TL, MOC]);
});

test("a_kit_choice_keeps_the_other_half", () => {
  assert.deepEqual(
    toolset.coreEdit(base("plan"), { base: "mix", packs: ["mys"] }),
    { kind: "kit", base: "plan", packs: ["mys"] },
  );
  assert.deepEqual(
    toolset.coreEdit(packs("his"), { base: "plan", packs: ["mys"] }),
    { kind: "kit", base: "plan", packs: ["his"] },
  );
  // Truyện chưa áp bộ nào thì chưa có cách viết; mặc định cho Truyện mới thì theo danh mục.
  assert.equal(toolset.kitAt("story", null).base, null);
  assert.equal(toolset.kitAt("new-story", null).base, generated.newStoryBase);
});

test("an_own_choice_survives_a_new_style_and_blocks_what_needs_it", () => {
  const story = book(base("mix"), off(WIKI));
  assert.deepEqual(story.state(REL).missing, [WIKI]);
  const plan = story.look("story", base("plan"));
  assert.deepEqual(
    brief(plan).filter((line) => line.startsWith("blocked")),
    [`blocked ${REL}`, `blocked ${MOC}`],
  );
  assert.ok(brief(plan).includes(`level ${TL}`));
  assert.ok(brief(plan).includes("on m05_cal"));
  story.apply("story", base("plan"), reset(WIKI));
  for (const id of [WIKI, REL, MOC])
    assert.notEqual(story.state(id).mode, "off", id);
});

test("turning_off_a_root_names_why_the_others_go_and_keeps_the_data", () => {
  const mystery = book(base("free"), packs("mys"));
  const wiki = mystery.look("story", off(WIKI));
  assert.deepEqual(brief(wiki), [
    `off ${WIKI}`,
    `off ${REL}`,
    `off ${PROP}`,
    `off ${MOC}`,
    "data",
  ]);
  assert.deepEqual(texts(wiki).slice(0, 2), [
    "Wiki.",
    "Quan hệ và thế giới, vì cần Wiki.",
  ]);
  // Không nêu số hồ sơ: màn không gọi thêm lệnh để đếm (P-E04).
  assert.equal(
    texts(wiki).at(-1),
    "Dữ liệu đã ghi vẫn ở trong Kho, bật lại là thấy.",
  );
});

test("a_pack_that_changes_no_module_says_so_and_one_that_adds_a_feature_names_it", () => {
  const story = book(base("mix"));
  assert.deepEqual(story.look("story", packs("short")), {
    unchanged: true,
    lines: [],
  });
  assert.deepEqual(
    story
      .look("story", packs("his"))
      .lines.find(({ kind }) => kind === "features"),
    { kind: "features", module: WIKI, added: ["wiki.cite"], removed: [] },
  );
});

test("a_volume_apart_from_the_story_is_named_and_one_that_follows_is_not", () => {
  const story = book(base("free"), packs("life"));
  story.apply(VOLUME, on(REL), level(TL, "adv"));
  assert.equal(story.state(REL).mode, "off");
  assert.equal(story.state(REL, VOLUME).mode, "basic");
  assert.deepEqual(brief(story.look("story", off("m08_journey"))), [
    "off m08_journey",
    `volume ${REL} ${VOLUME}`,
    `volume ${TL} ${VOLUME}`,
    "data",
  ]);
  assert.deepEqual(brief(story.look(VOLUME, off(TL))), [
    `off ${TL}`,
    "story",
    "data",
  ]);
});

test("a_volume_that_keeps_relations_says_wiki_is_missing", () => {
  const story = book();
  story.apply(VOLUME, off(REL), on(REL));
  const free = story.look("story", base("free"));
  assert.ok(
    texts(free).includes(
      "Quyển 2 vẫn dùng Quan hệ và thế giới Cơ bản, còn thiếu Wiki.",
    ),
    texts(free).join("\n"),
  );
  // Mở xem Quyển sau đó: kết quả đọc của lõi không nêu, màn suy từ danh mục.
  story.apply("story", base("free"));
  assert.deepEqual(story.read(VOLUME).configuration.missing_dependencies, {});
  assert.deepEqual(story.state(REL, VOLUME), {
    mode: "basic",
    features: ["wiki.rel", "wiki.stat"],
    missing: [WIKI],
  });
});

test("a_volume_follows_the_core_on_wiki_and_relations", () => {
  const story = book(base("free"), on(REL));
  story.apply(VOLUME, off(REL));
  assert.equal(story.state(WIKI, VOLUME).mode, "basic");
  story.apply(VOLUME, reset(REL));
  story.apply("story", off(WIKI));
  story.apply(VOLUME, on(WIKI));
  assert.equal(story.state(WIKI, VOLUME).mode, "basic");
  assert.equal(story.state(REL, VOLUME).mode, "off");
});

test("defaults_for_new_stories_have_no_data_to_keep_and_leave_the_story", () => {
  const story = book();
  const before = story.read("story");
  const wiki = story.look("new-story", off(WIKI));
  assert.deepEqual(brief(wiki), [`off ${WIKI}`, `off ${REL}`]);
  story.apply("new-story", off(WIKI), base("plan"), packs("mys"));
  assert.deepEqual(story.read("story"), before);
});
