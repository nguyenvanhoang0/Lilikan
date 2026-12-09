import assert from "node:assert/strict";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { build } from "vite";

test("P-B19 7: production chunks contain no sample IPC hook", async () => {
  // Hồi quy, xanh trên mã cũ: Vite phải loại móc dev khỏi bản phát hành.
  const root = fileURLToPath(new URL("../..", import.meta.url));
  const result = await build({
    root,
    logLevel: "silent",
    build: { write: false },
  });
  const chunks = [result]
    .flat()
    .flatMap(({ output }) => output.filter((file) => file.type === "chunk"));
  assert.ok(chunks.length > 0);
  for (const chunk of chunks) {
    assert.ok(!/\blilikanSample\b/.test(chunk.code), chunk.fileName);
  }
});
