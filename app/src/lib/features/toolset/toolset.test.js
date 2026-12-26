// Bộ thử cách tính bộ công cụ và xem trước (phiếu P-B84).
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

const TOML = readFileSync(
  new URL(
    "../../../../../docs/phat-trien/sqlite/danh_muc_ma.toml",
    import.meta.url,
  ),
  "utf8",
  // Git trên Windows trả tệp với xuống dòng CRLF.
).replaceAll("\r\n", "\n");

let server;
let sample;
let toolset;
let preview;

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
  const load = (name) =>
    server.ssrLoadModule(`/src/lib/features/toolset/${name}.ts`);
  sample = await load("sample");
  toolset = await load("toolset");
  preview = await load("preview");
});

after(() => server.close());

const WIKI = "m02_wiki";
const REL = "m03_rel";
const TL = "m04_tl";
const PROP = "m06_prop";
const MOC = "m07_moc";

const config = (base, packs = [], own = {}) => ({ base, packs, own });
const settings = (story, volumes = {}) => ({
  story,
  volumes,
  newStory: config("mix"),
});
const edit = (current, scope, ...edits) =>
  edits.reduce(
    (state, item) => toolset.applyEdit(sample.CATALOG, state, scope, item),
    current,
  );
const modes = (current, scope = "story") =>
  Object.fromEntries(
    [...toolset.statesOf(sample.CATALOG, current, scope)]
      .filter(([, { mode }]) => mode !== "off")
      .map(([id, { mode }]) => [id, mode]),
  );
const state = (current, id, scope = "story") =>
  toolset.statesOf(sample.CATALOG, current, scope).get(id);
const look = (current, scope, item) =>
  preview.previewEdit(sample.CATALOG, current, scope, item);
const brief = ({ lines }) =>
  lines.map((line) =>
    [line.kind, line.module, line.volume].filter(Boolean).join(" "),
  );

const off = (module) => ({ kind: "switch", module, on: false });
const on = (module) => ({ kind: "switch", module, on: true });
const level = (module, value) => ({ kind: "level", module, level: value });
const base = (value) => ({ kind: "base", base: value });
const packs = (...value) => ({ kind: "packs", packs: value });
const reset = (module) => ({ kind: "reset", module });

// Phần của một bảng trong tệp danh mục, mỗi dòng một khóa.
function section(name) {
  const body = TOML.split(`\n[${name}]\n`)[1].split(/\n\[/)[0];
  return body
    .split("\n")
    .filter((line) => line.trim() !== "" && !line.startsWith("#"))
    .map((line) => {
      const [, key, value] = line.match(/^"?([\w.]+)"? = (.*)$/);
      return [key, value];
    });
}
const text = (value, name) =>
  value.match(new RegExp(`\\b${name} = "([^"]*)"`))[1];
const list = (value) => [...value.matchAll(/"([^"]+)"/g)].map(([, key]) => key);

test("sample_tables_match_the_catalog_file", () => {
  const { modules, bases, packs: allPacks, packGroups } = sample.CATALOG;
  assert.deepEqual(
    modules
      .flatMap(({ id, features }) =>
        features.map((item) => [item.key, id, item.level, item.name]),
      )
      .toSorted((a, b) => a[1].localeCompare(b[1])),
    section("feature")
      .map(([key, value]) => [
        key,
        text(value, "chu"),
        text(value, "muc"),
        text(value, "ten"),
      ])
      .filter(([, owner]) => owner.startsWith("m"))
      .toSorted((a, b) => a[1].localeCompare(b[1])),
  );
  assert.deepEqual(
    modules
      .filter(({ requires }) => requires.length > 0)
      .map(({ id, requires }) => [id, requires])
      .toSorted((a, b) => a[0].localeCompare(b[0])),
    section("mo_dun_can").map(([key, value]) => [key, list(value)]),
  );
  const features = (value) => list(value.match(/tinh_nang = \[([^\]]*)\]/)[1]);
  assert.deepEqual(
    bases.map((kit) => [kit.key, kit.name, kit.features]),
    section("kit_base").map(([key, value]) => [
      key,
      text(value, "ten"),
      features(value),
    ]),
  );
  assert.deepEqual(
    allPacks.map((kit) => [kit.key, kit.group, kit.name, kit.features]),
    section("kit_pack").map(([key, value]) => [
      key,
      text(value, "nhom"),
      text(value, "ten"),
      features(value),
    ]),
  );
  assert.deepEqual(
    packGroups.map(({ key, name }) => [key, `"${name}"`]),
    section("kit_pack_group"),
  );
});

test("root_modules_come_before_the_modules_that_need_them", () => {
  const seen = new Set();
  for (const { id, requires } of sample.CATALOG.modules) {
    assert.ok(
      requires.every((root) => seen.has(root)),
      id,
    );
    seen.add(id);
  }
});

test("no_kit_with_up_to_two_packs_turns_on_a_module_without_its_root", () => {
  const { modules, bases, packs: all } = sample.CATALOG;
  const choices = [[]];
  all.forEach((first, index) => {
    choices.push([first.key]);
    for (const second of all.slice(index + 1))
      choices.push([first.key, second.key]);
  });
  let count = 0;
  for (const { key } of bases)
    for (const chosen of choices) {
      const states = toolset.resolve(sample.CATALOG, config(key, chosen));
      for (const { id, requires } of modules) {
        const { mode, blockedBy } = states.get(id);
        const name = `${key} + ${chosen.join(", ")}: ${id}`;
        // Bộ có sẵn không được dựa vào bước tắt theo.
        assert.deepEqual(blockedBy, [], name);
        if (mode !== "off")
          for (const root of requires)
            assert.notEqual(states.get(root).mode, "off", name);
      }
      count += 1;
    }
  assert.equal(count, 368);
});

test("turning_on_a_module_brings_its_roots_at_basic_without_marking_them", () => {
  const next = edit(settings(config("free")), "story", on(MOC));
  assert.deepEqual(modes(next), {
    m01_idea: "basic",
    [WIKI]: "basic",
    [TL]: "basic",
    [MOC]: "basic",
  });
  assert.deepEqual(Object.keys(next.story.own), [MOC]);
  assert.deepEqual(brief(look(settings(config("free")), "story", on(REL))), [
    `on ${WIKI}`,
    `on ${REL}`,
  ]);
});

test("switching_on_enables_every_basic_feature_and_levels_add_or_drop_advanced_ones", () => {
  const start = settings(config("free"));
  const wiki = edit(start, "story", on(WIKI));
  assert.deepEqual(state(wiki, WIKI).features, ["wiki.prof", "wiki.cite"]);
  const advanced = edit(wiki, "story", level(WIKI, "adv"));
  assert.deepEqual(state(advanced, WIKI).features, [
    "wiki.prof",
    "wiki.cite",
    "wiki.canon",
  ]);
  assert.deepEqual(
    state(edit(advanced, "story", level(WIKI, "basic")), WIKI),
    state(wiki, WIKI),
  );
});

test("a_module_with_only_advanced_features_stays_on_when_set_to_basic", () => {
  const start = settings(config("free", ["mys"]));
  assert.deepEqual(state(start, REL).features, ["wiki.relx"]);
  const next = edit(start, "story", level(REL, "basic"));
  assert.deepEqual(state(next, REL).features, ["wiki.rel", "wiki.stat"]);
  assert.equal(state(next, REL).mode, "basic");
});

test("an_own_choice_survives_a_new_kit_and_blocks_what_needs_it", () => {
  const start = edit(settings(config("mix")), "story", off(WIKI));
  const plan = look(start, "story", base("plan"));
  assert.deepEqual(brief(plan), [
    "level m01_idea",
    `level ${TL}`,
    "on m05_cal",
    `blocked ${REL}`,
    `blocked ${MOC}`,
  ]);
  assert.equal(state(plan.next, WIKI).mode, "off");
  assert.deepEqual(state(plan.next, REL).blockedBy, [WIKI]);
  assert.deepEqual(state(plan.next, MOC).blockedBy, [WIKI]);

  const back = edit(plan.next, "story", reset(WIKI));
  for (const id of [WIKI, REL, MOC])
    assert.notEqual(state(back, id).mode, "off", id);
  assert.deepEqual(back.story.own, {});
});

test("turning_off_a_root_takes_three_modules_with_it_and_undoing_is_the_old_settings", () => {
  const start = settings(config("free", ["mys"]));
  const wiki = look(start, "story", off(WIKI));
  assert.deepEqual(brief(wiki), [
    `off ${WIKI}`,
    `off ${REL}`,
    `off ${PROP}`,
    `off ${MOC}`,
    "data",
  ]);
  assert.deepEqual(Object.keys(wiki.next.story.own), [WIKI]);
  assert.deepEqual(start, settings(config("free", ["mys"])));
});

test("turning_on_a_module_the_author_blocked_clears_the_block", () => {
  const start = edit(settings(config("mix")), "story", off(WIKI), on(REL));
  assert.equal(state(start, WIKI).mode, "basic");
  assert.equal(state(start, REL).mode, "basic");
  assert.deepEqual(Object.keys(start.story.own), [REL]);
});

test("a_kit_that_changes_no_module_says_so_but_keeps_the_pack", () => {
  const start = settings(config("mix"));
  const short = look(start, "story", packs("short"));
  assert.equal(short.unchanged, true);
  assert.deepEqual(short.lines, []);
  assert.deepEqual(short.next.story.packs, ["short"]);

  // «Khung phụ» thuộc phần nền, nên gói Đa tuyến chỉ còn «Tìm cảnh» để nêu.
  const pov = look(settings(config("plan")), "story", packs("pov"));
  assert.deepEqual(pov.lines, [
    { kind: "features", module: TL, added: ["search.scene"], removed: [] },
  ]);
  const his = look(start, "story", packs("his"));
  assert.deepEqual(
    his.lines.find(({ kind }) => kind === "features"),
    { kind: "features", module: WIKI, added: ["wiki.cite"], removed: [] },
  );
});

test("a_volume_keeps_its_own_choices_and_loses_only_what_lacks_a_root", () => {
  const volume = "volume-2";
  const start = edit(
    settings(config("free", ["life"])),
    volume,
    on(REL),
    level(TL, "adv"),
  );
  assert.equal(state(start, REL).mode, "off");
  assert.equal(state(start, REL, volume).mode, "basic");
  assert.equal(state(start, TL, volume).mode, "adv");

  const wiki = look(start, "story", off(WIKI));
  assert.deepEqual(brief(wiki), [
    `off ${WIKI}`,
    `off ${REL} ${volume}`,
    `volume ${TL} ${volume}`,
    "data",
  ]);
  assert.deepEqual(state(wiki.next, REL, volume).blockedBy, [WIKI]);
  assert.deepEqual(wiki.next.volumes, start.volumes);

  // Truyện đã tắt Wiki mà Quyển bật lại Quan hệ thì Quyển phải bật riêng Wiki.
  const again = edit(wiki.next, volume, on(REL));
  assert.equal(state(again, WIKI, volume).mode, "basic");
  assert.equal(state(again, REL, volume).mode, "basic");
  assert.equal(state(again, WIKI).mode, "off");
  assert.deepEqual(
    modes(edit(again, volume, reset(REL)), volume)[REL],
    undefined,
  );
});

test("a_volume_inherits_a_root_the_story_only_has_through_a_dependent", () => {
  const volume = "volume-2";
  for (const [module, root] of [
    [REL, WIKI],
    ["m05_cal", TL],
    [MOC, WIKI],
    [MOC, TL],
  ]) {
    const start = edit(settings(config("free")), "story", on(module));
    const cut = look(start, volume, off(module));
    assert.deepEqual(brief(cut), [`off ${module}`, "story", "data"], module);
    assert.equal(state(cut.next, root, volume).mode, "basic");
    // Quyển tự đổi mức của mô-đun gốc rồi về theo Truyện thì lại như Truyện.
    const raised = edit(cut.next, volume, level(root, "adv"), reset(root));
    assert.deepEqual(
      state(raised, root, volume),
      state(start, root),
      `${module} ${root}`,
    );
  }
});

test("a_volume_without_own_choices_is_the_story_reasons_included", () => {
  const { bases, packs: all } = sample.CATALOG;
  for (const own of [
    {},
    { [WIKI]: [] },
    { [TL]: [] },
    { [MOC]: ["wiki.time"] },
  ])
    for (const { key } of bases)
      for (const pack of all) {
        const current = settings(config(key, [pack.key], own));
        assert.deepEqual(
          toolset.statesOf(sample.CATALOG, current, "volume-2"),
          toolset.statesOf(sample.CATALOG, current, "story"),
          `${key} + ${pack.key}`,
        );
      }
});

test("a_volume_that_turns_a_root_on_changes_only_that_root", () => {
  const volume = "volume-2";
  const start = edit(settings(config("mix")), "story", off(WIKI));
  assert.deepEqual(state(start, REL, volume).blockedBy, [WIKI]);
  const wiki = look(start, volume, on(WIKI));
  assert.deepEqual(brief(wiki), [`on ${WIKI}`, "story"]);
  assert.deepEqual(state(wiki.next, REL, volume), {
    mode: "off",
    features: [],
    blockedBy: [],
  });
});

test("a_root_that_nothing_needs_any_more_says_so", () => {
  const start = edit(settings(config("free")), "story", on(REL));
  const reasons = (item) =>
    look(start, "story", item)
      .lines.filter(({ kind }) => kind === "off")
      .map(({ module, unneeded }) => [module, unneeded]);
  assert.deepEqual(reasons(off(REL)), [
    [WIKI, true],
    [REL, false],
  ]);
  // Tắt mô-đun gốc: mục theo nó đã có lý do «cần Wiki».
  assert.deepEqual(reasons(off(WIKI)), [
    [WIKI, false],
    [REL, false],
  ]);
});

test("defaults_for_new_stories_never_touch_the_story", () => {
  const start = settings(config("free"), { "volume-2": { [TL]: ["tl.lin"] } });
  const wiki = look(start, "new-story", off(WIKI));
  assert.deepEqual(brief(wiki), [`off ${WIKI}`, `off ${REL}`]);
  const next = edit(wiki.next, "new-story", base("plan"), packs("mys"));
  assert.deepEqual(next.story, start.story);
  assert.deepEqual(next.volumes, start.volumes);
  assert.equal(next.newStory.base, "plan");
});

test("counts_the_wiki_profiles_the_story_uses", () => {
  assert.equal(sample.SAMPLE_WIKI_PROFILES, 5);
});
