// Câu lỗi mặc định `loi.<code>` (phiếu P-B03, quyết định B06-Q9): đối chiếu trực tiếp danh sách mã sinh
// `codes.ts` với `vi.json`, để mã mới thêm vào `loi.toml` mà thiếu câu thì bộ thử đỏ.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

const PREFIX = "loi.";
// Chi tiết kỹ thuật không được lộ trong câu cho tác giả (Nghiệm thu P-B03).
const TECHNICAL_TERMS =
  /PRAGMA|application_id|SQLite|op_id|expected_rev|feature_key|purged_stub|need_to_/i;

let server;
let codes;
let messages;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../", import.meta.url)),
    configFile: false,
    server: { middlewareMode: true, hmr: false, watch: null },
  });
  ({ ERROR_CODE: codes } = await server.ssrLoadModule(
    "/src/lib/types/gen/codes.ts",
  ));
  messages = JSON.parse(
    await readFile(new URL("../lib/i18n/vi.json", import.meta.url), "utf8"),
  );
});

after(async () => {
  await server?.close();
});

test("every generated error code has an author-facing message", () => {
  const missing = Object.values(codes).filter(
    (code) => !Object.hasOwn(messages, `${PREFIX}${code}`),
  );
  assert.deepEqual(missing, []);
});

test("no message key names a code outside the generated catalog", () => {
  const known = new Set(Object.values(codes));
  const extra = Object.keys(messages)
    .filter((key) => key.startsWith(PREFIX))
    .filter(
      (key) =>
        !known.has(key.slice(PREFIX.length).split(".").slice(0, 2).join(".")),
    );
  assert.deepEqual(extra, []);
});

test("error messages are non-empty and hide technical details", () => {
  for (const [code, text] of Object.entries(messages)) {
    if (!code.startsWith(PREFIX)) continue;
    assert.ok(text.trim().length > 0, code);
    assert.doesNotMatch(text, TECHNICAL_TERMS, code);
  }
});
