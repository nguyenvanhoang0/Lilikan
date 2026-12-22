import assert from "node:assert/strict";
import { glob, readFile } from "node:fs/promises";
import path from "node:path";
import { after, before, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";
import { build } from "vite";
import { copyAppWithProbe } from "./app-copy.js";

const APP = fileURLToPath(new URL("../..", import.meta.url));

async function releaseFiles(root) {
  const result = await build({
    root,
    logLevel: "silent",
    build: { write: false },
  });
  return [result].flat().flatMap(({ output }) => output);
}

let files;
before(async () => {
  files = await releaseFiles(APP);
});

test("P-B19 7: production chunks contain no sample IPC hook", () => {
  // Hồi quy, xanh trên mã cũ: Vite phải loại móc dev khỏi bản phát hành.
  const chunks = files.filter((file) => file.type === "chunk");
  assert.ok(chunks.length > 0);
  for (const chunk of chunks) {
    assert.ok(!/\blilikanSample\b/.test(chunk.code), chunk.fileName);
  }
});

test("P-B62: production files contain no sample view", async () => {
  const ids = [];
  for (const pattern of [
    "src/lib/features/*/register.sample.ts",
    "src/lib/shell/demo/register.sample.ts",
  ])
    for await (const file of glob(pattern, { cwd: APP }))
      for (const [, id] of (
        await readFile(path.join(APP, file), "utf8")
      ).matchAll(/\bid: "([^"]+)"/g))
        ids.push(id);
  assert.ok(ids.includes("demo-library") && ids.includes("demo-tool"));
  // Thành phần của màn mẫu cũng phải bị loại, không chỉ id của nó.
  const bundled = files.flatMap((file) =>
    Object.entries(file.modules ?? {})
      .filter(([, { renderedLength }]) => renderedLength > 0)
      .map(([module]) => module.replaceAll("\\", "/")),
  );
  assert.ok(
    bundled.some((module) => module.endsWith("/shell/LibraryGroups.svelte")),
  );
  assert.deepEqual(
    bundled.filter((module) =>
      /shell\/demo\/.*\.svelte|register\.sample/.test(module),
    ),
    [],
  );
  for (const file of files) {
    const content = String(file.type === "chunk" ? file.code : file.source);
    for (const text of [...ids, "register.sample"]) {
      assert.ok(!file.fileName.includes(text), file.fileName);
      assert.ok(!content.includes(text), `${text} in ${file.fileName}`);
    }
  }
});

test("P-B62: a release opens registered views and nothing else under #/p", async (t) => {
  const copy = await copyAppWithProbe();
  after(copy.remove);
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
  assert.equal(parseRoute("#/p/probe-real").page, "feature");
  for (const hash of ["#/p", "#/p/demo-library", "#/p/probe-page"])
    assert.equal(parseRoute(hash).page, "not_found", hash);
  t.diagnostic("release router built with one real view");
});
