// Bộ tính của Kiểm tra trong lúc viết (phiếu P-B98).
import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

let server;
let checkText;
let limitsFor;
let checkLanguage;
let sentenceSpans;
let openCount;
let namedTexts;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true },
  });
  const load = (name) =>
    server.ssrLoadModule(`/src/lib/features/writing-checks/${name}.ts`);
  ({ checkText } = await load("checks"));
  ({ limitsFor, checkLanguage } = await load("limits"));
  ({ sentenceSpans } = await load("sentences"));
  ({ openCount } = await load("check-book"));
  ({ namedTexts } = await load("wiki"));
});

after(() => server.close());

// Tiếng đệm khác nhau đôi một, không phải hư từ.
let serial = 0;
const letters = (number) =>
  [...String(number)].map((digit) => "bcdghklmnp"[digit]).join("");
const filler = (count) =>
  Array.from({ length: count }, () => `x${letters((serial += 1))}`).join(" ");

const paragraphs = (...texts) =>
  texts.map((text, index) => ({ id: `p${index + 1}`, text }));
const check = (texts, more = {}) =>
  checkText({
    paragraphs: texts.every((text) => typeof text === "string")
      ? paragraphs(...texts)
      : texts,
    language: "vi",
    limits: limitsFor("vi"),
    ...more,
  });
const repeats = (report) =>
  report.repeats.map(({ text, count, distance }) => [text, count, distance]);
const lengths = (report) =>
  report.lengths.map(({ kind, count, paragraphNo }) => [
    kind,
    count,
    paragraphNo,
  ]);

test("three uses exactly 100 words apart are reported, 101 apart are not", () => {
  const spaced = (gap) => [`gió ${filler(gap)} gió ${filler(98 - 48)} gió`];
  assert.deepEqual(repeats(check(spaced(48))), [["gió", 3, 100]]);
  assert.deepEqual(repeats(check(spaced(49))), []);
  // Khoảng cách đếm xuyên đoạn.
  assert.deepEqual(
    repeats(check([`gió ${filler(48)}`, `gió ${filler(50)}`, "gió"])),
    [["gió", 3, 100]],
  );
});

test("English uses its own limits", () => {
  const text = (gap) => [`wind ${filler(39)} wind ${filler(gap)} wind`];
  const english = { language: "en", limits: limitsFor("en") };
  assert.deepEqual(repeats(check(text(39), english)), [["wind", 3, 80]]);
  assert.deepEqual(repeats(check(text(40), english)), []);
  assert.deepEqual(lengths(check([`${filler(30)}.`], english)), []);
  assert.deepEqual(lengths(check([`${filler(31)}.`], english)), [
    ["sentence", 31, 1],
  ]);
});

test("a sentence of 40 words and a paragraph of 200 are fine; one more is not", () => {
  const sentences = (...counts) =>
    counts.map((count) => `${filler(count)}.`).join(" ");
  assert.deepEqual(lengths(check([sentences(40)])), []);
  assert.deepEqual(lengths(check([sentences(41)])), [["sentence", 41, 1]]);
  assert.deepEqual(lengths(check([sentences(40, 40, 40, 40, 40)])), []);
  assert.deepEqual(lengths(check(["Mở.", sentences(40, 40, 40, 40, 40, 1)])), [
    ["paragraph", 201, 2],
  ]);
});

test("words that differ only in tone marks stay apart; NFD and NFC agree", () => {
  assert.deepEqual(repeats(check(["ma xanh má đỏ mà tím ma vàng má"])), []);
  const text = "Má đợi. Tối má đến, sáng má về.";
  const composed = check([text]);
  const decomposed = check([text.normalize("NFD")]);
  assert.deepEqual(repeats(composed), [["má", 3, 6]]);
  assert.deepEqual(repeats(decomposed), repeats(composed));
  assert.deepEqual(decomposed.totals, composed.totals);
  // Vị trí tính trên chuỗi gốc.
  const [{ ranges }] = decomposed.repeats;
  for (const { start, end } of ranges)
    assert.equal(
      text.normalize("NFD").slice(start, end).normalize("NFC").toLowerCase(),
      "má",
    );
});

test("identical words side by side count once", () => {
  assert.deepEqual(check(["Đò xa xa xa."]).repeats, []);
  const [far] = check(["Xa xa mờ, bến xa xa, đò xa-xa."]).repeats;
  assert.equal(far.count, 3);
  assert.deepEqual(far.ranges[0], { paragraphId: "p1", start: 0, end: 5 });
  // Có dấu câu ở giữa thì là hai lần.
  assert.equal(check(["Đò xa. Xa, xa."]).repeats[0].count, 3);
});

test("function words, digits, wiki names and aliases are not repeats", () => {
  const text =
    "Ông Sáu và Hạnh, Ông Sáu và Hạnh, Ông Sáu và Hạnh và 12 và 12 và 12.";
  const names = [
    { id: "sau", texts: ["Ông Sáu", "lão Sáu"], confirmed: true },
    { id: "hanh", texts: ["Hạnh"], confirmed: true },
  ];
  const report = check([text, "lão Sáu, lão Sáu, lão Sáu"], { names });
  assert.deepEqual(report.repeats, []);
  assert.deepEqual(
    report.names.map(({ id, ranges }) => [id, ranges.length]),
    [
      ["sau", 6],
      ["hanh", 3],
    ],
  );
  // Tên chưa xác nhận vẫn là từ thường.
  const pending = [{ id: "c", texts: ["Hạnh"], confirmed: false }];
  assert.deepEqual(repeats(check(["Hạnh. Hạnh! Hạnh?"], { names: pending })), [
    ["hạnh", 3, 2],
  ]);
  // Tên khớp trọn từ, lấy tên dài nhất.
  const overlap = [
    { id: "short", texts: ["Cầu"], confirmed: true },
    { id: "long", texts: ["Cầu Bến Gió"], confirmed: true },
  ];
  assert.deepEqual(
    check(["Cầu Bến Gió bắc qua sông. Cầu cũ."], { names: overlap }).names.map(
      ({ id }) => id,
    ),
    ["long", "short"],
  );
});

test("a pending name and a confirmed one inside it are both found", () => {
  const entry = { id: "sau", texts: ["Sáu", "Ông Sáu"], confirmed: true };
  const found = (text, pending) => {
    const names = [entry, { id: "c", texts: [pending], confirmed: false }];
    const report = check([text], { names });
    return {
      names: Object.fromEntries(
        report.names.map(({ id, ranges }) => [id, ranges.length]),
      ),
      words: report.repeats.map((finding) => finding.text),
    };
  };
  const longer = found(
    "Sáu lái đò tới. Sáu lái đò đi. Sáu lái đò về.",
    "Sáu lái đò",
  );
  assert.deepEqual(longer.names, { sau: 3, c: 3 });
  assert.ok(!longer.words.includes("sáu"));
  // Chữ nằm trọn trong tên đã xác nhận không còn là tên chờ xác nhận.
  assert.deepEqual(found("Ông Sáu tới.", "Sáu").names, { sau: 1 });
  assert.deepEqual(found("Sáu tới.", "Sáu").names, { sau: 1 });
  // Tên chờ xác nhận ghép từ hai tên đã xác nhận đứng liền thì vẫn báo.
  assert.deepEqual(found("Ông Sáu Sáu tới.", "Sáu Sáu").names, {
    sau: 2,
    c: 1,
  });
});

test("the longest phrase met twice in one window is reported once", () => {
  const report = check([
    `Cô đứng như người đang chờ ${filler(20)}.`,
    `Ông ngồi như người đang chờ ${filler(3)}.`,
  ]);
  assert.deepEqual(
    report.repeats.map(({ text, phrase, count, paragraphNos }) => [
      text,
      phrase,
      count,
      paragraphNos,
    ]),
    [["như người đang chờ", true, 2, [1, 2]]],
  );
  // Quá khoảng, khác câu, hoặc toàn hư từ thì không phải cụm từ.
  const far = `như người đang chờ ${filler(97)} như người đang chờ`;
  assert.deepEqual(check([far]).repeats, []);
  assert.deepEqual(check(["Mây. Trời xanh. Mây. Trời xanh."]).repeats, []);
  assert.deepEqual(check(["rồi cũng sẽ đi, rồi cũng sẽ về"]).repeats, []);
  assert.deepEqual(check(["ha ha ha ha ha ha"]).repeats, []);
});

test("a longer phrase hides a shorter one only where it is itself repeated", () => {
  const phrases = (texts) =>
    check(texts).repeats.map(({ text, count, paragraphNos }) => [
      text,
      count,
      paragraphNos,
    ]);
  const pair = `tay vịn lan can gỗ ${filler(5)}. ${filler(5)} tay vịn lan can gỗ`;
  const mixed = `tay vịn lan can gỗ ${filler(5)}. ${filler(2)} tay vịn lan can sắt`;
  const long = ["tay vịn lan can gỗ", 2];
  const short = ["tay vịn lan can", 2];
  assert.deepEqual(phrases([mixed]), [[...short, [1]]]);
  // Lần đứng riêng của cụm dài nằm sau, rồi nằm trước cặp lặp.
  assert.deepEqual(phrases([pair, filler(200), mixed]), [
    [...long, [1]],
    [...short, [3]],
  ]);
  assert.deepEqual(phrases([mixed, filler(200), pair]), [
    [...short, [1]],
    [...long, [3]],
  ]);
  // Cặp thứ hai của cụm dài ở chỗ khác vẫn không báo thêm cụm ngắn.
  assert.deepEqual(phrases([pair, filler(200), pair]), [[...long, [1]]]);
});

test("sentences end where the contract says", () => {
  const split = (text) =>
    sentenceSpans(text).map(({ start, end }) => text.slice(start, end).trim());
  const cases = [
    ["TS. Hạnh đến.", 1],
    ["ThS. Hạnh gặp Dr. Lee, Mr. Hai và Mrs. Tư.", 1],
    ["Còn 3.5 km nữa. Đi thôi!", 2],
    ["“Đi đâu?” Cô hỏi.", 2],
    ["vải, mực, v.v. Cô đi tiếp.", 1],
    ["Hết. TTS. Rồi", 3],
    ["Khoan… đã?! (Chờ.) Đi", 4],
  ];
  for (const [text, count] of cases)
    assert.equal(split(text).length, count, text);
  assert.deepEqual(split("“Đi đâu?” Cô hỏi."), ["“Đi đâu?”", "Cô hỏi."]);
  assert.equal(check(["… Đi. …"]).totals.sentences, 1);
});

test("a heading counts words only", () => {
  const { totals, lengths: rows } = check([
    { id: "h", text: filler(45), heading: true },
    { id: "p1", text: "Gió lên. Nước lớn." },
    { id: "p2", text: "" },
  ]);
  assert.deepEqual(rows, []);
  assert.equal(totals.words, 49);
  assert.equal(totals.sentences, 2);
  assert.equal(totals.paragraphs, 1);
  assert.equal(totals.averageSentence, 2);
  assert.equal(totals.longestParagraph, 4);
});

test("three sentences in a row with the same first word make one line", () => {
  const report = check([
    "Cô nhìn. “Cô bước.” – Cô quay lại. Trời tối.",
    "Cô về. Cô ngủ.",
  ]);
  assert.deepEqual(
    report.lengths.map(({ kind, count, paragraphNo, excerpt }) => [
      kind,
      count,
      paragraphNo,
      excerpt,
    ]),
    [["same_start", 3, 1, "Cô"]],
  );
});

const three = (word) => `${word} ${filler(2)} ${word} ${filler(2)} ${word}`;

test("dismissing here keeps the whole cluster away until it grows", () => {
  const texts = [`tre ${filler(4)}`, `tre ${filler(4)}`, `tre ${filler(4)}`];
  const [found] = check(texts).repeats;
  assert.deepEqual(found.paragraphNos, [1, 2, 3]);
  const dismissals = [
    {
      key: found.key,
      scope: "here",
      paragraphIds: found.ranges.map(({ paragraphId }) => paragraphId),
    },
  ];
  assert.deepEqual(check(texts, { dismissals }).repeats, []);
  // Bớt một lần, hoặc thêm trong đoạn đã nhớ, thì vẫn bỏ.
  const inside = [`tre tím tre ${filler(4)}`, ...texts.slice(1)];
  assert.deepEqual(check(inside, { dismissals }).repeats, []);
  // Thêm ở đoạn khác thì báo lại.
  const grown = check([...texts, `tre ${filler(4)}`], { dismissals });
  assert.deepEqual(
    grown.repeats.map(({ count }) => count),
    [4],
  );
});

test("dismissing here leaves another cluster; the whole document does not", () => {
  const texts = [`${three("tre")} ${filler(2)} tre`, filler(120), three("tre")];
  const [first] = check(texts).repeats;
  assert.equal(first.count, 4);
  const here = {
    key: first.key,
    scope: "here",
    paragraphIds: first.ranges.map(({ paragraphId }) => paragraphId),
  };
  const [second] = check(texts, { dismissals: [here] }).repeats;
  assert.deepEqual([second.count, second.paragraphNos], [3, [3]]);
  for (const scope of ["doc", "story"])
    assert.deepEqual(
      check(texts, { dismissals: [{ key: first.key, scope }] }).repeats,
      [],
    );
});

test("a dismissed long sentence stays away when its end is edited", () => {
  const head = filler(38);
  const [found] = check([`${head} một hai ba.`]).lengths;
  const dismissals = [{ key: found.key, scope: "here" }];
  assert.deepEqual(
    check([`${head} một hai ba bốn.`], { dismissals }).lengths,
    [],
  );
});

test("languages without limits only get totals", () => {
  assert.equal(checkLanguage("vi-VN"), "vi");
  assert.equal(checkLanguage("en"), "en");
  assert.equal(checkLanguage("fr"), null);
  const report = check(["le vent, le vent, le vent"], {
    language: null,
    limits: null,
  });
  assert.equal(report.totals.words, 6);
  assert.deepEqual([report.repeats, report.lengths], [[], []]);
});

test("the rail number skips hidden sections and wiki names", () => {
  const report = check([three("tre"), `${filler(41)}.`]);
  assert.equal(openCount(report, []), 2);
  assert.equal(openCount(report, ["repeat"]), 1);
  assert.equal(openCount(report, ["wiki"]), 2);
  assert.equal(openCount(null, []), 0);
});

test("20,000 words are checked within 100 ms", async (context) => {
  const { checkSample, sampleParagraphs } = await server.ssrLoadModule(
    "/src/lib/features/writing-checks/sample.ts",
  );
  const input = {
    paragraphs: sampleParagraphs("many"),
    language: "vi",
    limits: limitsFor("vi"),
    names: namedTexts(checkSample("many").wiki),
  };
  const times = Array.from({ length: 9 }, () => {
    const start = performance.now();
    const { totals } = checkText(input);
    assert.ok(totals.words >= 20_000);
    return performance.now() - start;
  }).sort((a, b) => a - b);
  context.diagnostic(
    `median ${times[4].toFixed(1)} ms, max ${times[8].toFixed(1)} ms`,
  );
  assert.ok(times[4] <= 100);
});
