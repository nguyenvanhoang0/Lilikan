// Từ hai tiếng, cụm che tiếng, chữ gọi người và cách tách câu của Kiểm tra (phiếu P-F79, ca 11, 14 đến 15i, 17).
import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

let server;
let checkText;
let withoutKinds;
let limitsFor;
let sentenceSpans;
let namedTexts;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true },
  });
  const load = (name) =>
    server.ssrLoadModule(`/src/lib/features/writing-checks/${name}.ts`);
  ({ checkText, withoutKinds } = await load("checks"));
  ({ limitsFor } = await load("limits"));
  ({ sentenceSpans } = await load("sentences"));
  ({ namedTexts } = await load("wiki"));
});

after(() => server.close());

const check = (texts, { language = "vi", ...more } = {}) =>
  checkText({
    paragraphs: texts.map((text, index) => ({ id: `p${index + 1}`, text })),
    language,
    limits: limitsFor(language),
    ...more,
  });
const rows = (report) =>
  report.repeats.map(({ text, count }) => `${text} × ${count}`);
const dismissed = (text, scope, paragraphIds) => ({
  key: `repeat:${text}`,
  scope,
  ...(paragraphIds && { paragraphIds }),
});

// Bốn lần «cảm giác», mỗi lần giữa những tiếng khác nhau.
const FEELING = [
  "Một cảm giác lạnh buốt. Rồi cảm giác ấm dần.",
  "Hết cảm giác đau, thêm cảm giác buồn ngủ.",
];
const LULLABY = Array(3).fill("Ầu ơ, gió đưa cây cải về trời.");

test("a one-letter interjection ends its sentence", () => {
  for (const word of ["Ừ", "Ờ", "À", "Ồ", "Á", "Ô", "Ơ"]) {
    const text = `${word}. Tre xanh.`;
    assert.equal(sentenceSpans(text).length, 2, word);
    assert.equal(sentenceSpans(text.normalize("NFD")).length, 2, word);
  }
  assert.equal(sentenceSpans("Gặp ông Đ. Tre ở đó.").length, 1);
  assert.deepEqual(rows(check(["Ừ. Tre xanh. Tre già. Tre non."])), [
    "tre × 3",
  ]);
});

test("words that address a person are function words", () => {
  const words =
    "nàng chàng gã lão thị y mụ ả ngài ngươi thầy dì cụ mợ thím tao mày";
  for (const word of words.split(" "))
    assert.deepEqual(
      rows(
        check([`Hôm nay ${word} cười. Rồi ${word} khóc, xong ${word} ngủ.`]),
      ),
      [],
      word,
    );
});

test("syllables of a repeated phrase are not reported again", () => {
  assert.deepEqual(rows(check(LULLABY)), ["ầu ơ gió đưa cây cải về trời × 3"]);
  for (const scope of ["doc", "story"])
    assert.deepEqual(
      rows(
        check(LULLABY, {
          dismissals: [dismissed("ầu ơ gió đưa cây cải về trời", scope)],
        }),
      ),
      [],
    );
  assert.deepEqual(
    rows(
      check(LULLABY, {
        dismissals: [
          dismissed("ầu ơ gió đưa cây cải về trời", "here", ["p1", "p2", "p3"]),
        ],
      }),
    ),
    [],
  );
});

test("a syllable still repeated enough outside the phrase keeps its row", () => {
  const more = "Gió bấc. Hôm sau gió nồm, đêm gió chướng.";
  assert.deepEqual(rows(check([...LULLABY, more])), [
    "ầu ơ gió đưa cây cải về trời × 3",
    "gió × 3",
  ]);
  assert.deepEqual(rows(check([...LULLABY, "Gió bấc. Hôm sau gió nồm."])), [
    "ầu ơ gió đưa cây cải về trời × 3",
  ]);
});

test("with phrases turned off, the syllables come back", () => {
  const report = withoutKinds(check(LULLABY, { off: ["phrase_repeat"] }), [
    "phrase_repeat",
  ]);
  assert.ok(report.repeats.length > 0);
  assert.ok(report.repeats.every(({ phrase }) => !phrase));
});

test("two syllables that repeat together make one row", () => {
  const report = check(FEELING);
  assert.deepEqual(rows(report), ["cảm giác × 4"]);
  const [{ phrase, ranges }] = report.repeats;
  assert.equal(phrase, false);
  assert.deepEqual(
    ranges.map(({ paragraphId, start, end }) =>
      FEELING[Number(paragraphId.slice(1)) - 1].slice(start, end),
    ),
    Array(4).fill("cảm giác"),
  );
  // Còn đủ ba lần đứng riêng thì tiếng đó vẫn có dòng, và ở đây chúng sát nhau hơn.
  assert.deepEqual(
    rows(check([...FEELING, "Cảm lạnh. Bị cảm nắng, hay cảm gió."])),
    ["cảm × 3", "cảm giác × 4"],
  );
  assert.deepEqual(rows(check([...FEELING, "Cảm lạnh. Bị cảm nắng."])), [
    "cảm giác × 4",
  ]);
});

test("a syllable always beside the same function word joins it", () => {
  const space = [
    "Mở không gian rộng. Rồi không gian hẹp dần.",
    "Hết không gian trống, thêm không gian kín.",
  ];
  assert.deepEqual(rows(check(space)), ["không gian × 4"]);
  // «mưa» còn đi với tiếng khác nên không ghép với «và».
  assert.deepEqual(
    rows(check(["Nắng và mưa rào. Gió và mưa phùn. Hôm ấy mưa tạnh."])),
    ["mưa × 3"],
  );
});

test("dismissing both syllables covers the pair", () => {
  const both = (scope, ids) => [
    dismissed("cảm", scope, ids?.[0]),
    dismissed("giác", scope, ids?.[1]),
  ];
  assert.deepEqual(rows(check(FEELING, { dismissals: both("story") })), []);
  assert.deepEqual(
    rows(
      check(FEELING, {
        dismissals: both("here", [
          ["p1", "p2"],
          ["p1", "p2"],
        ]),
      }),
    ),
    [],
  );
  // Chỉ một tiếng bị bỏ ở đoạn 2 thì đoạn đó vẫn báo.
  assert.deepEqual(
    rows(check(FEELING, { dismissals: both("here", [["p1", "p2"], ["p1"]]) })),
    ["cảm giác × 4"],
  );
  assert.deepEqual(
    rows(check(FEELING, { dismissals: [dismissed("cảm", "story")] })),
    ["cảm giác × 4"],
  );
});

test("a dismissed pair hides its two syllables, only where it was dismissed", () => {
  for (const scope of ["doc", "story"])
    assert.deepEqual(
      rows(check(FEELING, { dismissals: [dismissed("cảm giác", scope)] })),
      [],
    );
  assert.deepEqual(
    rows(
      check(FEELING, {
        dismissals: [dismissed("cảm giác", "here", ["p1", "p2"])],
      }),
    ),
    [],
  );
  const later = "Có cảm giác lạ, mất cảm giác quen, thành cảm giác mới.";
  assert.deepEqual(
    rows(
      check([...FEELING, later], {
        dismissals: [dismissed("cảm giác", "here", ["p1", "p2"])],
      }),
    ),
    ["cảm giác × 7"],
  );
});

test("names and stammered words are never joined", () => {
  const laugh = ["Hạnh cười. Lát sau Hạnh cười to, rồi Hạnh cười ngất."];
  const names = namedTexts({
    entries: [{ id: "e1", name: "Hạnh", aliases: [], kind: "Nhân vật" }],
    candidates: [],
  });
  assert.deepEqual(rows(check(laugh, { names })), ["cười × 3"]);
  assert.deepEqual(rows(check(laugh)), ["cười × 3"]);
  assert.deepEqual(
    rows(check(["Núi xa xa mờ. Sông xa xa chảy. Thuyền xa xa trôi."])),
    ["xa × 3"],
  );
});

test("turning words off drops pairs and keeps phrases", () => {
  const texts = [...LULLABY, ...FEELING];
  assert.deepEqual(rows(withoutKinds(check(texts), ["word_repeat"])), [
    "ầu ơ gió đưa cây cải về trời × 3",
  ]);
});

test("languages written with one word per meaning are not joined", () => {
  const report = check(
    ["Cold river stones. Dark river stones, then river stones shone."],
    { language: "en" },
  );
  assert.ok(report.repeats.every(({ text }) => !text.includes(" ")));
});

test("a line break before a capital ends the sentence", () => {
  const verse = "Bờ Cỏ Sóng Núi Trăng Mây Lá Hoa"
    .split(" ")
    .map((word, line) => `${word} dài ${"abcdeghk"[line]} b c d e`);
  assert.equal(sentenceSpans(verse.join("\n")).length, 8);
  assert.equal(sentenceSpans(verse.join("\n").normalize("NFD")).length, 8);
  assert.equal(sentenceSpans("Bờ xanh\n— Ừ, xanh").length, 2);
  assert.equal(sentenceSpans("Bờ xanh\ncỏ mượt").length, 1);
  assert.deepEqual(check([verse.join("\n")]).lengths, []);
});
