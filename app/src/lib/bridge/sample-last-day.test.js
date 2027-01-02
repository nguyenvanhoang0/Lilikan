// Cầu mẫu chọn mốc trong ngày như lõi (phiếu P-E95). Lõi đọc cùng tệp mẫu ở `n4_versions/list/tests.rs`.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { after, before, test } from "node:test";
import { createTestServer } from "../../../tests/support/vite-server.js";

let server;
let lastDay;

before(async () => {
  server = await createTestServer();
  ({ lastDay } = await server.ssrLoadModule(
    "/src/lib/bridge/sample-last-day.ts",
  ));
});
after(() => server.close());

test("the sample bridge picks the same points as the core", async () => {
  const { now, list } = JSON.parse(
    await readFile(
      new URL(
        "../../../tests/fixtures/versions-last-day.json",
        import.meta.url,
      ),
      "utf8",
    ),
  );
  assert.deepEqual(lastDay(list, now), list.last_day);
});
