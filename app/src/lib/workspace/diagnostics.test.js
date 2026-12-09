import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

let server;
let isStartupLibrary;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true },
  });
  ({ isStartupLibrary } = await server.ssrLoadModule(
    "/src/lib/workspace/diagnostics.ts",
  ));
});

after(() => server.close());

// Nghiệm thu P-C10: hồi quy, xanh trên mã cũ khi Kệ là màn đầu.
test("startup Library qualifies when the shelf becomes usable", () => {
  assert.equal(isStartupLibrary([]), false);
  assert.equal(isStartupLibrary(["library"]), true);
});

// Nghiệm thu P-C10: vào Viết tiếp rồi mới sang Thư viện.
test("a screen before Library disqualifies the startup mark", () => {
  assert.equal(isStartupLibrary(["other", "library"]), false);
});

// Nghiệm thu P-C10: hồi quy, xanh trên mã cũ khi chọn kho rồi vào Kệ.
test("selecting a vault does not disqualify the first Library screen", () => {
  assert.equal(isStartupLibrary(["vault_picker"]), false);
  assert.equal(isStartupLibrary(["vault_picker", "library"]), true);
});

// Nghiệm thu P-C10: lần tải Kệ đầu báo lỗi, Thử lại thành công.
test("a startup error disqualifies Library even when retry succeeds", () => {
  assert.equal(isStartupLibrary(["error", "library"]), false);
});
