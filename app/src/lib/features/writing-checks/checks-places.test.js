// Thứ tự, số nơi và lượt bỏ qua của Kiểm tra (phiếu P-G95).
import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

let server;
let checkText;
let limitsFor;
let namedTexts;
let CheckBook;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true },
  });
  const load = (name) =>
    server.ssrLoadModule(`/src/lib/features/writing-checks/${name}.ts`);
  ({ checkText } = await load("checks"));
  ({ limitsFor } = await load("limits"));
  ({ namedTexts } = await load("wiki"));
  ({ CheckBook } = await load("check-book"));
});

after(() => server.close());

// Tiếng đệm khác nhau đôi một, không phải hư từ.
let serial = 0;
const letters = (number) =>
  [...String(number)].map((digit) => "bcdghklmnp"[digit]).join("");
const filler = (count) =>
  Array.from({ length: count }, () => `x${letters((serial += 1))}`).join(" ");

const check = (texts, more = {}) =>
  checkText({
    paragraphs: texts.map((text, index) => ({ id: `p${index + 1}`, text })),
    language: "vi",
    limits: limitsFor("vi"),
    ...more,
  });
const rows = (report) =>
  report.repeats.map(({ text, count }) => `${text} × ${count}`);
const dismissal = (key, scope = "here", paragraphIds) => ({
  key,
  scope,
  ...(paragraphIds && { paragraphIds }),
});
const marked = (texts, ranges) =>
  ranges.map(({ paragraphId, start, end }) =>
    texts[Number(paragraphId.slice(1)) - 1].slice(start, end),
  );

// «ba» thưa, bốn lần; «nhìn» ba lần trong sáu tiếng rồi một lần lẻ rất xa.
const LOOK = "Cô nhìn đồng hồ, nhìn cửa, nhìn trời.";

test("1 the closest repeats come first, and a stray use far away does not push them down", () => {
  const sparse = `Ba lô ${filler(12)} ba năm ${filler(12)} ba hoa ${filler(12)} ba gác`;
  assert.deepEqual(rows(check([`${sparse}. ${LOOK}`])), ["nhìn × 3", "ba × 4"]);
  assert.deepEqual(
    rows(check([`${sparse}. ${LOOK} ${filler(85)} nhìn nhau.`])),
    ["nhìn × 4", "ba × 4"],
  );
});

test("1 equally close words go by count, then by place; phrases keep their order", () => {
  const spaced = (word, count) =>
    Array.from({ length: count }, () => `${word} ${filler(3)}`).join(" ");
  assert.deepEqual(rows(check([`${spaced("tre", 3)}. ${spaced("mây", 3)}.`])), [
    "tre × 3",
    "mây × 3",
  ]);
  assert.deepEqual(rows(check([`${spaced("tre", 3)}. ${spaced("mây", 4)}.`])), [
    "mây × 4",
    "tre × 3",
  ]);
  const lullaby = "Ầu ơ, gió đưa cây cải về trời.";
  assert.equal(
    check([`${LOOK} ${lullaby} ${filler(20)}. ${lullaby}`]).repeats[0].phrase,
    true,
  );
});

test("1b only dismissals hiding something in this very text are counted", () => {
  const muted = (texts, dismissals, more) =>
    check(texts, { dismissals, ...more }).muted;
  const sudden = "Trời bỗng tối. Đò bỗng nghiêng, nước bỗng dâng.";
  const story = dismissal("repeat:bỗng", "story");
  assert.deepEqual(muted(["Trời quang."], [story]).repeats, 0);
  // Có chữ đó nhưng chưa đủ số lần báo thì cũng chưa che gì.
  assert.deepEqual(muted(["Trời bỗng tối."], [story]).repeats, 0);
  assert.deepEqual(muted([sudden], [story]).repeats, 1);
  assert.deepEqual(
    muted([sudden], [dismissal("repeat:bỗng", "here", ["p9"])]).repeats,
    0,
  );
  // Ba nơi, bỏ qua ở từng nơi.
  const three = [sudden, filler(120), sudden, filler(120), sudden];
  assert.deepEqual(
    muted(
      three,
      ["p1", "p3", "p5"].map((id) => dismissal("repeat:bỗng", "here", [id])),
    ).repeats,
    3,
  );
  const long = `${filler(45)}.`;
  const [{ key }] = check([long]).lengths;
  assert.deepEqual(muted([long], [dismissal(key)]).lengths, 1);
  assert.deepEqual(muted(["Gió lên."], [dismissal(key)]).lengths, 0);
  const sameStart = ["Cô đi. Cô về. Cô ngủ."];
  const start = dismissal(check(sameStart).lengths[0].key);
  assert.equal(muted(sameStart, [start]).lengths, 1);
  // Loại đã tắt thì không kể là đã bỏ qua.
  assert.equal(muted(sameStart, [start], { off: ["same_start"] }).lengths, 0);
});

test("1b dismissals that hide a word through a pair are counted too", () => {
  const feeling = ["Một cảm giác lạnh. Rồi cảm giác ấm, hết cảm giác đau."];
  const muted = (texts, ...keys) => {
    const report = check(texts, {
      dismissals: keys.map((key) => dismissal(`repeat:${key}`, "doc")),
    });
    assert.deepEqual(rows(report), []);
    return report.muted.repeats;
  };
  assert.equal(muted(feeling, "cảm", "giác"), 2);
  assert.equal(muted(feeling, "cảm giác", "bỗng"), 1);
  // «cảm» đủ ba lần chỉ vì hai lần nằm trong «cảm giác» đã bỏ qua.
  const mixed = ["Một cảm giác lạnh. Rồi cảm giác ấm, hết cảm lạnh."];
  assert.deepEqual(rows(check(mixed)), ["cảm × 3"]);
  assert.equal(muted(mixed, "cảm giác"), 1);
});

const SUDDEN = "Trời bỗng tối. Đò bỗng nghiêng, nước bỗng dâng.";
const THREE = () => [SUDDEN, filler(120), SUDDEN, filler(120), SUDDEN];

test("2 a word repeated in three places is one row that says how many places are left", () => {
  const texts = THREE();
  const [found, ...rest] = check(texts).repeats;
  assert.deepEqual(rest, []);
  assert.deepEqual([found.paragraphNos, found.others], [[1], 2]);
  const fixed = check(["Trời tối.", ...texts.slice(1)]).repeats[0];
  assert.deepEqual([fixed.paragraphNos, fixed.others], [[3], 1]);
  // Nơi dày nhất được báo, dù không đứng đầu; các nơi không đè lên nhau.
  const dense = check([...texts.slice(0, 4), `${SUDDEN} Đèn bỗng tắt.`]);
  assert.deepEqual(
    [dense.repeats[0].paragraphNos, dense.repeats[0].others],
    [[5], 2],
  );
  // Hai lần lẻ ở xa chưa thành một nơi.
  const few = check([SUDDEN, filler(120), "Trời bỗng tối, đò bỗng nghiêng."]);
  assert.equal(few.repeats[0].others, 0);
});

test("2c dismissing one place moves the row to the next and knows what is left", () => {
  const texts = THREE();
  const [first] = check(texts).repeats;
  assert.equal(first.leftIfDismissed, 2);
  const dismissals = [dismissal(first.key, "here", ["p1"])];
  const [second] = check(texts, { dismissals }).repeats;
  assert.deepEqual(
    [second.paragraphNos, second.others, second.leftIfDismissed],
    [[3], 1, 1],
  );
  // Hai nơi trong cùng một đoạn thì bỏ qua một nơi là bỏ cả hai.
  const [same] = check([`${SUDDEN} ${filler(120)}. ${SUDDEN}`]).repeats;
  assert.deepEqual([same.others, same.leftIfDismissed], [1, 0]);
});

test("3 both ways of placing a tone mark are one name and one word", () => {
  const texts = ["Hoà cười. Rồi Hoà đi, gặp Hòa ở bến."];
  const names = namedTexts({
    entries: [{ id: "hoa", name: "Hòa", aliases: [], kind: "Nhân vật" }],
    candidates: [],
  });
  const report = check(texts, { names });
  assert.deepEqual(marked(texts, report.names[0].ranges), [
    "Hoà",
    "Hoà",
    "Hòa",
  ]);
  assert.deepEqual(rows(report), []);

  const words = ["Tiếng thuỷ vang, thủy lặng, thuỷ tan."];
  for (const text of [words[0], words[0].normalize("NFD")]) {
    const [found] = check([text]).repeats;
    // Dòng viết như ở lần đầu, chỗ tô theo đúng chữ trong bài.
    assert.deepEqual([found.text, found.count], ["thuỷ", 3]);
    assert.deepEqual(
      marked([text], found.ranges).map((word) => word.normalize("NFC")),
      ["thuỷ", "thủy", "thuỷ"],
    );
  }
  assert.equal(
    check(["Thủy lặng. Dòng thuỷ tan, tiếng thủy vang."]).repeats[0].text,
    "thủy",
  );
});

test("3 what was dismissed under the old key is still dismissed", () => {
  const texts = ["Tiếng hòa vang, hòa lặng, hòa tan."];
  for (const key of ["repeat:hòa", "repeat:hoà"])
    assert.deepEqual(
      rows(check(texts, { dismissals: [dismissal(key, "story")] })),
      [],
      key,
    );
  const long = [`Hòa khỏe ${filler(45)}.`];
  const [{ key }] = check(long).lengths;
  const old = key.replace("hoà khoẻ", "hòa khỏe");
  assert.notEqual(old, key);
  assert.deepEqual(check(long, { dismissals: [dismissal(old)] }).lengths, []);
});

test("4 a dismissed sentence or paragraph is told again once it grows by another limit", () => {
  const head = filler(45);
  const sentence = (more) => [`${head}${more ? ` ${filler(more)}` : ""}.`];
  const [found] = check(sentence(0)).lengths;
  const quiet = (texts, key) =>
    check(texts, { dismissals: [dismissal(key)] }).lengths.every(
      (item) => item.key !== found.key,
    );
  const key = `${found.key}|n=45`;
  assert.equal(quiet(sentence(0), key), true);
  assert.equal(quiet(sentence(3), key), true);
  assert.equal(quiet(sentence(40), key), true);
  assert.equal(quiet(sentence(41), key), false);
  // Lượt lưu từ trước không có số thì im mãi.
  assert.equal(quiet(sentence(140), found.key), true);

  const short = () => `${filler(10)}.`;
  const paragraph = (count) => [Array.from({ length: count }, short).join(" ")];
  const told = (texts, ...keys) =>
    check(texts, {
      dismissals: keys.map((item) => dismissal(item)),
    }).lengths.filter(({ kind }) => kind === "paragraph").length;
  assert.equal(told(paragraph(21), "paragraph:p1|n=210"), 0);
  assert.equal(told(paragraph(41), "paragraph:p1|n=210"), 0);
  assert.equal(told(paragraph(42), "paragraph:p1|n=210"), 1);
  // 4b: bỏ qua lần hai ở 810 tiếng.
  const both = ["paragraph:p1|n=210", "paragraph:p1|n=810"];
  assert.equal(told(paragraph(81), ...both), 0);
  assert.equal(told(paragraph(101), ...both), 0);
  assert.equal(told(paragraph(102), ...both), 1);
});

const dismissedRow = (key) => ({
  key,
  scope: "here",
  title: key,
  detail: "",
});

// Kho giữ trong bộ nhớ; lượt gỡ có trong `refused` thì hỏng một lần.
function memoryStore(refused = new Set()) {
  let ids = 0;
  const removed = [];
  return {
    removed,
    newOpId: () => `op-${(ids += 1)}`,
    add: async (row, opId) => ({ ...row, id: opId }),
    remove: async (id, opId) => {
      if (refused.delete(id)) throw { code: "db.busy" };
      removed.push([id, opId]);
    },
  };
}

test("4b reporting again takes back every dismissal of that paragraph", async () => {
  const saved = [
    { ...dismissedRow("paragraph:p1|n=210"), id: "a" },
    { ...dismissedRow("repeat:tre"), id: "b" },
    { ...dismissedRow("paragraph:p2|n=300"), id: "c" },
    { ...dismissedRow("paragraph:p1|n=810"), id: "d" },
  ];
  const ids = (list) => list.map(({ id }) => id);
  const store = memoryStore();
  const book = new CheckBook();
  book.open("doc", store, saved);
  // Mỗi đoạn một dòng, lần sau cùng; bộ tính vẫn nhận đủ.
  assert.deepEqual(ids(book.listed), ["b", "c", "d"]);
  assert.equal(book.dismissed.length, 4);
  assert.deepEqual(await book.restore("d"), { ok: true });
  assert.deepEqual(ids(book.dismissed), ["b", "c"]);
  assert.deepEqual(store.removed.map(([id]) => id).sort(), ["a", "d"]);

  // Một lượt gỡ hỏng: một câu lỗi, Thử lại gửi cả hai bằng `op_id` cũ.
  const failing = memoryStore(new Set(["a"]));
  const second = new CheckBook();
  second.watch();
  second.open("doc", failing, saved);
  assert.equal((await second.restore("d")).ok, false);
  assert.deepEqual(ids(second.listed), ["b", "c", "d"]);
  assert.deepEqual(
    second.failures.map(({ rowKey }) => rowKey),
    ["d"],
  );
  assert.deepEqual(await second.retry(second.failures[0].id), { ok: true });
  assert.deepEqual(ids(second.dismissed), ["b", "c"]);
  const ops = (row) =>
    new Set(failing.removed.filter(([id]) => id === row).map(([, op]) => op));
  assert.equal(ops("d").size, 1);
});

test("4 a failed dismissal points at its row, and trying again replaces it", async () => {
  const book = new CheckBook();
  book.watch();
  const store = memoryStore();
  store.add = async () => {
    throw { code: "db.busy" };
  };
  book.open("doc", store, []);
  await book.dismiss(dismissedRow("paragraph:p1|n=210"));
  assert.deepEqual(
    book.failures.map(({ rowKey }) => rowKey),
    ["paragraph:p1"],
  );
  // Gõ thêm vài chữ rồi bấm lại: số đã khác mà vẫn là dòng đó.
  await book.dismiss(dismissedRow("paragraph:p1|n=214"));
  assert.equal(book.failures.length, 1);
});

test("P-C50 row 25: runs of one start in a paragraph count the other runs", () => {
  const run = "Anh đi. Anh về. Anh ngủ.";
  const three = [`${run} Trời tối. ${run} Gió lên. ${run}`];
  const others = (texts, dismissals = []) =>
    check(texts, { dismissals }).lengths.map((finding) => finding.others);
  assert.deepEqual(others(three), [2, 2, 2]);
  assert.deepEqual(others([`${run} Trời tối. ${run}`]), [1, 1]);
  assert.deepEqual(others([run, run]), [0, 0]);
  // Cụm đã bỏ qua không còn là nơi phải sửa.
  const [, second] = check(three).lengths;
  assert.deepEqual(others(three, [dismissal(second.key)]), [1, 1]);
});
