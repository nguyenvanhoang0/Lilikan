// Bộ thử so khớp chữ của tìm trong Chương (phiếu P-B74; Bảng ca, phần không cần trình soạn; MHT-12).
import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

let server;
let find;
let firstCaseDiffers;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true },
  });
  const module = await server.ssrLoadModule("/src/lib/editor/find-match.ts");
  firstCaseDiffers = module.firstCaseDiffers;
  find = (text, query, matchCase = false) =>
    module
      .matchRun(
        module.splitGraphemes(text),
        module.splitGraphemes(query),
        matchCase,
      )
      .map(({ from, to }) => [from, to]);
});

after(() => server.close());

const nfd = (text) => text.normalize("NFD");

test("case 1: an NFC query covers the whole decomposed word", () => {
  assert.equal(nfd("tiếng").length, 7);
  assert.deepEqual(find(nfd("tiếng"), "tiếng"), [[0, 7]]);
  assert.deepEqual(find("tiếng", nfd("tiếng")), [[0, 5]]);
});

test("case 2: part of a combined letter never matches", () => {
  assert.deepEqual(find(nfd("ế"), "e"), []);
  assert.deepEqual(find(nfd("ế"), "ê"), []);
  assert.deepEqual(find(nfd("ế"), nfd("ê")), []);
  assert.deepEqual(find(nfd("ế"), "ế"), [[0, 3]]);
});

test("case 3: one member of a joined emoji never matches", () => {
  const family = "👨‍👩‍👧";
  assert.deepEqual(find(`a${family}b`, "👩"), []);
  assert.deepEqual(find(`a${family}b`, family), [[1, 9]]);
});

test("case 4: a different mark or đ is a different letter", () => {
  assert.deepEqual(find("đò do", "do"), [[3, 5]]);
  assert.deepEqual(find("má ma", "ma"), [[3, 5]]);
});

test("case 8: matches do not overlap", () => {
  assert.deepEqual(find("aaa", "aa"), [[0, 2]]);
});

test("case 17: a no-break space is not a plain space", () => {
  for (const space of ["\u00a0", "\u202f", "\u2007"]) {
    assert.deepEqual(find(`ông${space}Sáu`, "ông Sáu"), []);
    assert.deepEqual(find(`ông${space}Sáu`, `ông${space}sáu`), [[0, 7]]);
  }
});

test("lowercase that grows keeps offsets of the original text", () => {
  assert.equal("İ".toLowerCase().length, 2);
  assert.deepEqual(find("İế", "ế"), [[1, 2]]);
  assert.deepEqual(find("İế", "Ế"), [[1, 2]]);
});

test("goal: four matches, three with a different first letter case", () => {
  const text = "Ông Sáu, Ông Sáu, ông Sáu, Ông Sáu";
  const matches = find(text, "ông sáu");
  assert.equal(matches.length, 4);
  assert.equal(
    matches.filter(([from, to]) =>
      firstCaseDiffers(text.slice(from, to), "ông sáu"),
    ).length,
    3,
  );
  assert.equal(firstCaseDiffers(nfd("ông Sáu"), "ông sáu"), false);
});

test("match case keeps only the exact form", () => {
  assert.deepEqual(find("Ông Sáu ông Sáu ông sáu", "ông sáu", true), [
    [16, 23],
  ]);
  assert.deepEqual(find(nfd("ế Ế"), "Ế", true), [[4, 7]]);
});

test("an empty query matches nothing", () => {
  assert.deepEqual(find("abc", ""), []);
});
