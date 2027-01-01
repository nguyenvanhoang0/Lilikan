// Bộ thử so khớp chữ của tìm trong Chương (phiếu P-B74; Bảng ca, phần không cần trình soạn; MHT-12).
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

let server;
let find;
let firstCaseDiffers;
let placeTones;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true },
  });
  const module = await server.ssrLoadModule("/src/lib/editor/find-match.ts");
  firstCaseDiffers = module.firstCaseDiffers;
  ({ placeTones } = await server.ssrLoadModule(
    "/src/lib/text/tone-placement.ts",
  ));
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

// Nghiệm thu P-G16: cùng bảng cặp và ca chuẩn với bo_dau.py và lõi Rust.
test("tone placement matches the shared table and cases", async () => {
  const { bang: pairs, ca: cases } = JSON.parse(
    await readFile(
      new URL(
        "../../../../docs/phat-trien/sqlite/dat_dau_mau.json",
        import.meta.url,
      ),
      "utf8",
    ),
  );
  const segmenter = new Intl.Segmenter("vi", { granularity: "grapheme" });
  const place = (text) =>
    placeTones(
      Array.from(segmenter.segment(text), ({ segment }) =>
        segment.normalize("NFC"),
      ),
    ).letters.join("");
  assert.equal(pairs.length, 15);
  for (const { dau_truoc: first, dau_sau: second } of pairs) {
    for (const form of [first, second, nfd(first), nfd(second)])
      assert.equal(place(form), second);
    assert.equal(place(first.toUpperCase()), second.toUpperCase());
  }
  assert.ok(cases.length > 0);
  for (const { vao: input, quy: expected } of cases)
    assert.equal(place(input), expected, JSON.stringify(input));
});

// Nghiệm thu P-G16 ca 6, ca 4.
test("both tone placements match each other at the original offsets", () => {
  for (const query of ["Hòa", "Hoà", nfd("Hòa"), nfd("Hoà")]) {
    assert.deepEqual(find("Hòa và Hoà", query), [
      [0, 3],
      [7, 10],
    ]);
    assert.deepEqual(find("🧑‍🚀 Hoà", query, true), [[6, 9]]);
    assert.deepEqual(find("hoà", query, true), []);
  }
  assert.deepEqual(find(nfd("a Hoà b"), "hòa"), [[2, 6]]);
  assert.deepEqual(find("thuỷ thủy", "thủy"), [
    [0, 4],
    [5, 9],
  ]);
  assert.deepEqual(find("hòan hoàn", "hoàn"), [
    [0, 4],
    [5, 9],
  ]);
});

// Nghiệm thu P-G16 ca 6b (hồi quy) và ca kề: biên khớp không cắt đôi cặp vừa dời dấu.
test("a half-typed word still matches and a moved pair is never split", () => {
  assert.deepEqual(find("Hòa", "Hò"), [[0, 2]]);
  assert.deepEqual(find("Hòa", "Ho"), []);
  assert.deepEqual(find("Hòa", "à"), []);
  assert.deepEqual(find("Hòa", "a"), [[2, 3]]);
  assert.deepEqual(find("Hoà", "Ho"), [[0, 2]]);
});

// Nghiệm thu P-G16 ca 5.
test("the u of qu never takes part in tone placement", () => {
  assert.deepEqual(find("quý quỳ", "quý"), [[0, 3]]);
  assert.deepEqual(find("quý", "qúy"), []);
  assert.deepEqual(find("quý", "úy"), []);
  assert.deepEqual(find("quý", "uý"), [[1, 3]]);
  assert.deepEqual(find("giòa gioà", "gioà"), [
    [0, 4],
    [5, 9],
  ]);
  assert.deepEqual(find("giò a", "gioà"), []);
});

// Nghiệm thu P-G16 ca 6: hai cách đặt dấu không phải là khác hoa thường (luật của P-B74).
test("only letter case counts as a different first letter", () => {
  const pairs = [
    ["ủy ban", "uỷ ban"],
    ["òa khóc", "oà khóc"],
    ["óe", "oé"],
  ];
  const upper = (text) => text[0].toUpperCase() + text.slice(1);
  for (const [first, second] of pairs) {
    for (const form of [(text) => text, nfd]) {
      for (const [matched, query] of [
        [form(second), first],
        [form(first), second],
      ]) {
        assert.equal(firstCaseDiffers(matched, query), false);
        assert.equal(firstCaseDiffers(upper(matched), upper(query)), false);
        assert.equal(firstCaseDiffers(upper(matched), query), true);
        assert.equal(firstCaseDiffers(matched, upper(query)), true);
      }
    }
    // Chỉ chữ đầu quyết định, chữ hoa ở sau thì không.
    assert.equal(
      firstCaseDiffers(
        second.slice(0, -1) + second.at(-1).toUpperCase(),
        first,
      ),
      false,
    );
  }
});

// Phiếu P-F39, ca 13b đến 13d.
test("straight_and_curly_quotes_match_when_there_are_letters", () => {
  const text = "“Đi đi,” Hạnh nói ‘thôi’.";
  assert.deepEqual(find(text, '"Đi'), [[0, 3]]);
  assert.deepEqual(find(text, 'Đi đi,"'), [[1, 8]]);
  assert.deepEqual(find(text, "'thôi'"), [[18, 24]]);
  assert.deepEqual(find('"Đi" xa', "“Đi”"), [[0, 4]]);
  assert.deepEqual(find(text, '"đi', true), []);
});

test("a_query_of_quotes_only_matches_the_quote_as_typed", () => {
  const text = '“Một” "hai" \'ba’';
  assert.deepEqual(find(text, '"'), [
    [6, 7],
    [10, 11],
  ]);
  assert.deepEqual(find(text, "”"), [[4, 5]]);
  assert.deepEqual(find(text, "'"), [[12, 13]]);
});

test("the_case_warning_skips_a_leading_quote", () => {
  assert.equal(firstCaseDiffers("“Đi", '"Đi'), false);
  assert.equal(firstCaseDiffers("“Đi", '"đi'), true);
});
