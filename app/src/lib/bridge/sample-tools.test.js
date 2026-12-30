// Phép tính của cầu mẫu khớp lõi trên cùng bộ ca (phiếu P-E04; lõi đọc ở `configuration/tests/tools_cases.rs`).
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

const { cases } = JSON.parse(
  readFileSync(
    new URL(
      "../../../../docs/phat-trien/hop-dong/mau-cong-cu/cfg_tools_cases.json",
      import.meta.url,
    ),
    "utf8",
  ),
);

let server;
let sample;
// Tính năng của «Viết tự do» theo danh mục.
let free;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true },
    cacheDir: "node_modules/.cache/vite-sample-tools-test",
    optimizeDeps: { noDiscovery: true, include: [] },
    ssr: { optimizeDeps: { noDiscovery: true, include: [] } },
  });
  sample = await server.ssrLoadModule("/src/lib/bridge/sample-tools.ts");
  const { TOOL_CATALOG } = await server.ssrLoadModule(
    "/src/lib/types/gen/tool-catalog.ts",
  );
  free = TOOL_CATALOG.bases.find(({ key }) => key === "free").features;
});

after(() => server.close());

const PLACES = {
  library: { kind: "library" },
  story: { kind: "story", id: "story" },
  volume: { kind: "volume", id: "volume" },
};

function start(state = sample.emptyTools()) {
  let ops = 0;
  const tools = sample.sampleTools({
    state,
    persist: () => undefined,
    readOnly: false,
    fail: (code) => {
      throw new Error(code);
    },
    storyOf: ({ kind }) => (kind === "library" ? null : "story"),
    volumesOf: () => ["volume"],
  });
  const send = (place, action, stamp = null, op_id = `op-${(ops += 1)}`) => ({
    op_id,
    ...tools.change({ op_id, target: PLACES[place], stamp, action }),
  });
  const apply = (place, edit) =>
    send(place, { kind: "apply", edit }, tools.get(PLACES[place]).stamp);
  const undo = (place, op_id) => send(place, { kind: "undo", op_id });
  const on = (place) => {
    const { features } = tools.get(PLACES[place]).configuration;
    return Object.keys(features).filter((key) => features[key].value);
  };
  return { tools, send, apply, undo, on };
}

const toggle = (module, on) => ({ kind: "switch", module, on });
const kit = (base, ...packs) => ({ kind: "kit", base, packs });

test("shared_cases_match_the_sample_bridge", () => {
  assert.ok(cases.length >= 20);
  for (const { name, steps, expect } of cases) {
    const { tools, apply } = start();
    for (const { target, edit } of steps) apply(target, edit);
    const actual = Object.fromEntries(
      Object.entries(PLACES).map(([place, target]) => {
        const { configuration, own_modules } = tools.get(target);
        return [
          place,
          {
            features: Object.keys(configuration.features)
              .filter((key) => configuration.features[key].value)
              .toSorted(),
            own_modules: own_modules.toSorted(),
            missing_dependencies: configuration.missing_dependencies,
          },
        ];
      }),
    );
    assert.deepEqual(actual, expect, name);
  }
});

test("undo_brings_back_only_its_own_rows_and_can_be_sent_twice", () => {
  const { apply, undo, send, on, tools } = start();
  const mixed = on("story");
  const turn = apply("story", kit("free"));
  assert.deepEqual(on("story"), free);
  apply("story", toggle("m08_journey", true));
  const undone = undo("story", turn.op_id);
  assert.deepEqual(
    on("story"),
    [...mixed, "jour.goal"].toSorted(byCatalog(tools)),
  );
  // Lõi đã làm mà kết quả mất: gửi lại đúng yêu cầu thì được trả lời như lần đầu.
  const { stamp: _, ...first } = undone;
  const { stamp: __, ...again } = send(
    "story",
    { kind: "undo", op_id: turn.op_id },
    null,
    undone.op_id,
  );
  assert.deepEqual(again, first);
});

test("refuses_a_stale_stamp_a_later_change_and_an_unknown_turn", () => {
  const { apply, undo, send, tools } = start();
  const { stamp } = tools.get(PLACES.story);
  const off = apply("story", toggle("m02_wiki", false));
  assert.throws(
    () => send("story", { kind: "apply", edit: kit("plan") }, stamp),
    /conflict\.stale/,
  );
  apply("story", toggle("m02_wiki", true));
  assert.throws(() => undo("story", off.op_id), /conflict\.state/);
  assert.throws(() => undo("story", "op-missing"), /notfound\.object/);
});

test("a_new_story_takes_the_defaults_of_that_moment", () => {
  const state = sample.emptyTools();
  const { tools, apply, on } = start(state);
  apply("library", kit("free"));
  assert.notDeepEqual(on("story"), free);
  tools.receive("story");
  assert.deepEqual(on("story"), free);
  apply("library", kit("plan"));
  assert.deepEqual(on("story"), free);
});

function byCatalog(tools) {
  const keys = Object.keys(tools.get(PLACES.story).configuration.features);
  return (a, b) => keys.indexOf(a) - keys.indexOf(b);
}
