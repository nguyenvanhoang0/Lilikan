import assert from "node:assert/strict";
import { glob, readFile } from "node:fs/promises";
import path from "node:path";
import { after, before, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";
import { build } from "vite";
import { copyAppWithProbe } from "./app-copy.js";

const APP = fileURLToPath(new URL("../..", import.meta.url));

async function collectSampleIds(root) {
  const ids = [];
  for await (const file of glob(
    [
      "src/lib/features/*/register.sample.ts",
      "src/lib/shell/demo/register.sample.ts",
    ],
    { cwd: root },
  )) {
    const source = await readFile(path.join(root, file), "utf8");
    for (const [, id] of source.matchAll(/\bid: "([^"]+)"/g)) ids.push(id);
  }
  return ids;
}

async function releaseFiles(root, plugin) {
  const result = await build({
    root,
    logLevel: "silent",
    plugins: plugin ? [plugin] : [],
    build: { write: false },
  });
  return [result].flat().flatMap(({ output }) => output);
}

let copy;
before(async () => {
  copy = await copyAppWithProbe();
});
after(() => copy?.remove());

test("P-B19 7: production chunks contain no sample IPC hook", async () => {
  // Hồi quy, xanh trên mã cũ: Vite phải loại móc dev khỏi bản phát hành.
  const files = await releaseFiles(APP);
  const chunks = files.filter((file) => file.type === "chunk");
  assert.ok(chunks.length > 0);
  for (const chunk of chunks) {
    assert.ok(!/\blilikanSample\b/.test(chunk.code), chunk.fileName);
  }
});

test("P-B62: a release never reads a sample register", async () => {
  // Tệp mẫu không vào đồ thị mô-đun thì mọi thành phần chỉ nó import cũng không vào. Không tìm chuỗi id trong
  // bản dựng: id thường trùng tên thư mục và khóa chữ, là những thứ được phép còn.
  const modules = [];
  const files = await releaseFiles(copy.root, {
    name: "list-modules",
    buildEnd() {
      for (const id of this.getModuleIds())
        modules.push(id.replaceAll("\\", "/"));
    },
  });
  const includes = (name) => modules.some((id) => id.includes(name));
  // Đối chứng: thành phần của màn thật có mặt.
  assert.ok(includes("/features/probe/Probe.svelte"));
  for (const name of [
    "register.sample",
    "/features/probe/ProbeToast.svelte",
    "/shell/demo/DemoLibrary.svelte",
    "/shell/demo/DemoTool.svelte",
  ])
    assert.ok(!includes(name), name);
  for (const file of files) {
    const content = String(file.type === "chunk" ? file.code : file.source);
    assert.ok(!content.includes("register.sample"), file.fileName);
  }
});

test("P-B62: a release opens registered views and nothing else under #/p", async () => {
  const outDir = path.join(copy.root, "route-build");
  await build({
    root: copy.root,
    logLevel: "silent",
    build: { ssr: "src/app/router.ts", outDir },
  });
  let entry;
  for await (const file of glob("router.*js", { cwd: outDir })) entry = file;
  const { parseRoute } = await import(
    pathToFileURL(path.join(outDir, entry)).href
  );
  const sampleIds = await collectSampleIds(copy.root);
  for (const id of ["probe", "demo-library", "demo-tool"])
    assert.ok(sampleIds.includes(id), id);
  assert.equal(parseRoute("#/p/probe-first").page, "feature");
  // Tab của Thư viện không còn trang riêng: địa chỉ cũ mở Thư viện ở đúng tab (phiếu P-F97).
  for (const id of ["probe-real", "probe-other"]) {
    const route = parseRoute(`#/p/${id}?note=x`);
    assert.equal(route.page, "library", id);
    assert.equal(route.params?.get("tab"), id);
    assert.equal(route.params?.get("note"), "x", id);
  }
  for (const hash of ["#/p", ...sampleIds.map((id) => `#/p/${id}`)])
    assert.equal(parseRoute(hash).page, "not_found", hash);
});
