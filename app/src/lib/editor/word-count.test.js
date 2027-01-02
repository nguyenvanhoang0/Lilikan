// Bộ thử bộ đếm tiếng, quy tắc đếm bản 1 (phiếu P-B14; 17 §6.6, bất biến 3–4).
// Ca mẫu ở `word-count-cases.json`: mỗi ca là một giao dịch, văn bản trước và sau, số tiếng thêm/bỏ.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

let server;
let wordDelta;
let countWords;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true },
  });
  ({ wordDelta, countWords } = await server.ssrLoadModule(
    "/src/lib/editor/word-count.ts",
  ));
});

after(() => server.close());

const table = JSON.parse(
  readFileSync(new URL("./word-count-cases.json", import.meta.url), "utf8"),
);

// Nghiệm thu P-B14: bảng ca đếm tiếng (tối thiểu).
for (const sample of table.cases) {
  test(`word count: ${sample.name}`, () => {
    assert.deepEqual(wordDelta(sample.before, sample.after), {
      added: sample.added,
      removed: sample.removed,
    });
  });
}

// Luật đếm tiếng ứng với từng bản quy tắc nhật ký. Bản 2 chỉ đổi ngưỡng ngừng tay (P-G98), luật đếm vẫn là bản 1.
// Danh mục lên bản mới mà chưa có dòng ở đây thì ca đỏ, để người đổi trả lời luật đếm có đổi không.
const COUNTING_RULE = { 1: 1, 2: 1 };

test("the case table follows the catalog rule version", () => {
  const catalog = readFileSync(
    new URL(
      "../../../../docs/phat-trien/sqlite/danh_muc_ma.toml",
      import.meta.url,
    ),
    "utf8",
  );
  const section = catalog.slice(catalog.indexOf("[n6.journal]"));
  const version = Number(/^rule_version = (\d+)$/m.exec(section)[1]);
  assert.equal(table.rule_version, COUNTING_RULE[version]);
});

test("NFC and NFD of the same text count the same words", () => {
  const text = "Tiếng Việt có dấu, người đọc";
  assert.equal(countWords(text.normalize("NFD")), countWords(text));
  assert.equal(countWords(text), 6);
});

test("typing a word key by key adds it once", () => {
  let text = "";
  let added = 0;
  for (const key of "Xin chào") {
    const next = text + key;
    added += wordDelta(text, next).added;
    text = next;
  }
  assert.equal(added, 2);
});

test("removing the space between two words removes one word", () => {
  assert.deepEqual(wordDelta("anh em", "anhem"), { added: 0, removed: 1 });
});
