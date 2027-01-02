// Tìm cảnh theo chữ đã bỏ dấu, vị trí tô tính trên chữ gốc (phiếu P-F82).
import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

let server;
let findScenes;
let needleOf;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true },
    cacheDir: "node_modules/.cache/vite-scene-find-test",
    optimizeDeps: { noDiscovery: true, include: [] },
    ssr: { optimizeDeps: { noDiscovery: true, include: [] } },
  });
  ({ findScenes, needleOf } = await server.ssrLoadModule(
    "/src/lib/features/timeline/scene-find.ts",
  ));
});

after(() => server.close());

const scene = (scene_id, title, summary = null) => ({
  scene_id,
  title,
  summary,
  type_code: null,
  arc_ids: [],
});
const marked = (text, range) => range && text.slice(...range);

test("accents, case and the stroked d are ignored on both sides", () => {
  const scenes = [
    scene("a", "Hạnh mở bức thư"),
    scene("b", "Ra bến", "Đò đã đi rồi"),
    scene("c", "Chợ sớm"),
  ];
  const ids = (query) => [...findScenes(scenes, needleOf(query)).keys()];
  assert.deepEqual(ids("buc thu"), ["a"]);
  assert.deepEqual(ids("  BỨC THƯ "), ["a"]);
  assert.deepEqual(ids("do da"), ["b"]);
  assert.deepEqual(ids("đò"), ["b"]);
  assert.deepEqual(ids("khong"), []);
  assert.deepEqual(ids("   "), []);
});

test("the marked range covers whole letters, composed or not", () => {
  for (const form of ["NFC", "NFD"]) {
    const title = "Ngày Hạnh mở bức thư 📜 cũ".normalize(form);
    for (const [query, wanted] of [
      ["hanh", "Hạnh"],
      ["buc thu", "bức thư"],
      ["ngay", "Ngày"],
      ["cu", "cũ"],
      ["📜", "📜"],
    ]) {
      const hit = findScenes([scene("a", title)], needleOf(query)).get("a");
      assert.equal(marked(title, hit.title), wanted.normalize(form), query);
      assert.equal(hit.summary, null);
    }
  }
});
