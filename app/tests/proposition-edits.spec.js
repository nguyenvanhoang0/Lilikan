// Nghiệm thu P-F34: sửa một mệnh đề sau khi tạo, trên cầu lệnh.
import { expect, test } from "@playwright/test";
import {
  addFaults,
  addQuestion,
  addScenes,
  button,
  calls,
  columns,
  combo,
  dialog,
  menu,
  openQuestion,
  outside,
  pick,
  readChapters,
  rows,
  save,
  toast,
  toggle,
  turns,
  undo,
  view,
} from "./support/proposition-edits.js";

const box = (page, name) =>
  view(page).getByRole("checkbox", { name: new RegExp(name) });
const at = ({ chapter_id }, scene_id = null) => ({ chapter_id, scene_id });
const addTurn = (page) => button(view(page), "Thêm lượt").click();

// Câu hỏi bắt đầu ở Chương 1, app mở ở Chương `writing`. Truyện mẫu có một Chương không số, nên `chapters` mang các số 1, 3,
// 4, 5.
async function ready(
  page,
  { query = "", list = [], finals, start = 0, writing = 2 } = {},
) {
  const run = await outside(page, query);
  const chapters = await readChapters(run);
  const made = await addQuestion(run, {
    start: at(chapters[start]),
    finals,
    list: list.map(({ chapter, ...rest }) => ({
      place: at(chapters[chapter]),
      ...rest,
    })),
  });
  return {
    ...made,
    chapters,
    run,
    open: (options) =>
      openQuestion(page, query, chapters[writing].doc_id, options),
  };
}

test("row 1: an answer is added at the end, and a repeated one only points to the first", async ({
  page,
}) => {
  const { open, tu, ids } = await ready(page, { list: [{ chapter: 1 }] });
  await open();
  await button(view(page), "Thêm đáp án…").click();
  await view(page).locator("[data-new-answer]").fill("mèo");
  await page.keyboard.press("Enter");
  await expect(view(page).locator("[data-answer-notice]")).toHaveText(
    "Đã có đáp án «Mèo».",
  );
  await expect(box(page, "Mèo")).toBeFocused();
  expect(await calls(page, "propAnswerAdd")).toHaveLength(0);
  await button(view(page), "Thêm đáp án…").click();
  await view(page).getByRole("button", { name: /Wiki/ }).click();
  await page
    .locator(".floating:popover-open [data-picker-option]")
    .filter({ hasText: "Dì Tư" })
    .click();
  await expect(box(page, "Dì Tư")).toBeVisible();
  const [added] = await calls(page, "propAnswerAdd");
  expect(added).toMatchObject({ profile_id: tu });
  expect(added.text).toBeUndefined();
  // Lượt đã ghi còn nguyên.
  await expect(turns(page)).toHaveCount(ids.length);
  await undo(page);
  await expect(box(page, "Dì Tư")).toHaveCount(0);
});

test("row 1b: both killers can be final, and all can be taken back", async ({
  page,
}) => {
  const { open, answers } = await ready(page, {});
  await open();
  await box(page, "Mèo").click();
  await expect(view(page).locator("[data-truth]")).toContainText("Dũng, Mèo");
  const ids = answers.map(({ answer_id }) => answer_id);
  expect((await calls(page, "propAnswerFinalSet"))[0].answer_ids).toEqual(ids);
  await box(page, "Dũng").click();
  await box(page, "Mèo").click();
  await expect(view(page).locator("[data-truth]")).toContainText(
    "Tác giả chưa chọn",
  );
  await undo(page);
  await expect(box(page, "Mèo")).toBeChecked();
  await expect(box(page, "Dũng")).not.toBeChecked();
});

test("row 1c: an answer's words are fixed, and a renamed profile is offered, never forced", async ({
  page,
}) => {
  const { run, open, proposition_id, tu } = await ready(page, {});
  await run(
    async (app, op_id, { context, proposition_id, tu }) => {
      await app.propAnswerAdd({
        op_id: op_id(),
        context_id: context,
        proposition_id,
        profile_id: tu,
      });
      await app.wikiProfileRename({
        op_id: op_id(),
        profile_id: tu,
        title: "Dì Sáu",
      });
    },
    { proposition_id, tu },
  );
  await open();
  const line = view(page).locator("[data-renamed]");
  await expect(line).toContainText("Hồ sơ nay là Dì Sáu");
  await expect(box(page, "Dì Tư")).toBeVisible();
  await button(line, "Đổi theo").click();
  await expect(box(page, "Dì Sáu")).toBeVisible();
  await expect(line).toHaveCount(0);
  await undo(page);
  await expect(box(page, "Dì Tư")).toBeVisible();
  await button(view(page), "Sửa chữ của đáp án Mèo").click();
  const field = view(page).locator("[data-new-answer]");
  await field.fill("Mèo mun");
  await addFaults(page, [{ command: "propAnswerRevise", code: "db.busy" }]);
  await page.keyboard.press("Enter");
  await expect(view(page).getByRole("alert")).toBeVisible();
  await expect(field).toHaveValue("Mèo mun");
  await page.keyboard.press("Enter");
  await expect(box(page, "Mèo mun")).toBeVisible();
});

test("row 1c: an answer picked from Wiki keeps its profile, at creation and after undo", async ({
  page,
}) => {
  const { open, tu } = await ready(page, {});
  await open({ detail: false });
  await button(view(page), "Thêm mệnh đề").click();
  await dialog(page)
    .getByRole("textbox", { name: "Câu hỏi" })
    .fill("Ai lấy thư?");
  await toggle(page, /Wiki/, "Dì Tư");
  await save(page);
  await expect(box(page, "Dì Tư")).toBeVisible();
  const [{ answers }] = await calls(page, "propCreate");
  expect(answers).toEqual([{ profile_id: tu, is_final: false }]);
  await button(view(page), "Bỏ đáp án Dì Tư").click();
  await expect(box(page, "Dì Tư")).toHaveCount(0);
  await undo(page);
  await expect(box(page, "Dì Tư")).toBeVisible();
  expect((await calls(page, "propAnswerAdd"))[0].profile_id).toBe(tu);
});

test("row 1d: a question is archived from its row and its page, each with one undo", async ({
  page,
}) => {
  const { open } = await ready(page, {});
  await open({ detail: false });
  await rows(page).locator("[data-row-menu] button").click();
  await page.getByRole("menuitem", { name: "Lưu trữ" }).click();
  await expect(rows(page)).toHaveCount(0);
  await undo(page);
  await expect(rows(page)).toHaveCount(1);
  await button(rows(page), "Ai giết ông Bảy?").first().click();
  await view(page).locator("[data-detail-menu] button").click();
  await page.getByRole("menuitem", { name: "Lưu trữ" }).click();
  await expect(view(page).locator("[data-proposition-detail]")).toHaveCount(0);
  await expect(rows(page)).toHaveCount(0);
  await undo(page);
  await expect(rows(page)).toHaveCount(1);
});

test("row 1e: the box starts at the chapter being written, the page at the reading place", async ({
  page,
}) => {
  const { open, ids } = await ready(page, {
    list: [{ chapter: 1 }, { chapter: 3 }],
  });
  await open();
  await expect(columns(page).first()).toHaveAttribute("aria-pressed", "true");
  await expect(columns(page).last()).toHaveAttribute("aria-pressed", "false");
  expect(ids).toHaveLength(2);
  await addTurn(page);
  await expect(combo(dialog(page), "Cảnh")).toContainText("Chương 4");
});

test("row 1e: written before the start, the box falls back to the last turn", async ({
  page,
}) => {
  const { open } = await ready(page, {
    start: 2,
    writing: 0,
    list: [{ chapter: 3 }],
  });
  await open();
  await addTurn(page);
  await expect(combo(dialog(page), "Cảnh")).toContainText("Chương 5");
});

test("row 2: someone is added to the board, and only an idle person leaves", async ({
  page,
}) => {
  const { open, tu } = await ready(page, { list: [{ chapter: 1 }] });
  await open();
  const person = (name) =>
    view(page).locator("tbody [data-person]").filter({ hasText: name });
  await view(page)
    .getByRole("button", { name: /Ai biết điều này/ })
    .click();
  await page
    .locator(".floating:popover-open [data-picker-option]")
    .filter({ hasText: "Dì Tư" })
    .click();
  await expect(person("Dì Tư")).toHaveCount(1);
  expect((await calls(page, "propParticipantAdd"))[0].participant).toEqual({
    profile_id: tu,
    role: "knower",
  });
  await expect(person("Lan Mẫu").locator("[data-remove-person]")).toHaveCount(
    0,
  );
  await person("Dì Tư").locator("[data-remove-person]").click();
  await expect(person("Dì Tư")).toHaveCount(0);
  await undo(page);
  await expect(person("Dì Tư")).toHaveCount(1);
});

test("row 3: the question is edited in place, a repeated one keeps the text", async ({
  page,
}) => {
  const { run, open, chapters } = await ready(page, {});
  await run(
    (app, op_id, { context, chapter_id }) =>
      app.propCreate({
        op_id: op_id(),
        context_id: context,
        question: "Ai lấy thư?",
        note: "",
        start: { before_story: false, chapter_id, scene_id: null },
        answers: [{ text: "Bảo", is_final: false }],
        participants: [],
        first_turn: null,
      }),
    { chapter_id: chapters[0].chapter_id },
  );
  await open();
  const edit = button(view(page), "Sửa câu hỏi");
  await edit.click();
  const field = view(page).locator("[data-question] input");
  await field.fill("ai lấy thư");
  await expect(view(page).locator("[data-question]")).toContainText(
    "Câu hỏi này đã có ở mệnh đề khác.",
  );
  await expect(
    button(view(page).locator("[data-question]"), "Lưu câu hỏi"),
  ).toBeDisabled();
  await expect(field).toHaveValue("ai lấy thư");
  await field.fill("Ai hại ông Bảy?");
  await page.keyboard.press("Enter");
  const title = view(page).getByRole("heading", { level: 1 });
  await expect(title).toHaveText("Ai hại ông Bảy?");
  await expect(edit).toBeFocused();
  await undo(page);
  await expect(title).toHaveText("Ai giết ông Bảy?");
});

test("row 4, 7: all eight kinds are there with what they cause, and the words said are kept", async ({
  page,
}) => {
  const { open, lan } = await ready(page, {});
  await open();
  await addTurn(page);
  const hint = dialog(page).locator("[data-kind-hint]");
  await dialog(page).getByRole("radio", { name: "Giả vờ" }).click();
  await expect(hint).toHaveText(
    "Giả vờ: người xem không đổi ý. Muốn họ tin thì chọn Nói.",
  );
  await dialog(page).getByRole("radio", { name: "Chứng kiến" }).click();
  await expect(hint).toContainText("Thấy mà hiểu sai thì chọn Lộ dấu hiệu");
  await combo(dialog(page), "Loại khác").click();
  await expect(page.getByRole("option")).toHaveCount(5);
  await page.getByRole("option", { name: /^Lộ dấu hiệu/ }).click();
  await expect(hint).toContainText("Lộ dấu hiệu:");
  await toggle(page, /^Người nói/, "Lan Mẫu");
  await pick(page, dialog(page), "Đáp án", "Mèo");
  await dialog(page)
    .getByRole("textbox", { name: "Câu hoặc chi tiết" })
    .fill("Con dao còn ướt");
  await save(page);
  await expect(dialog(page)).toHaveCount(0);
  const [{ turn }] = await calls(page, "propTurnCreate");
  expect(turn).toMatchObject({
    kind: "reveal",
    from: [{ profile_id: lan }],
    to: [{ subject: { profile_id: null }, reaction: "believe" }],
    quote: "Con dao còn ướt",
  });
  await expect(turns(page).first().locator("q")).toHaveText("Con dao còn ướt");
});

test("row 5: the reader is chosen each time, hiding is for one box only", async ({
  page,
}) => {
  const { open } = await ready(page, {});
  await open();
  await addTurn(page);
  const hide = dialog(page).getByRole("checkbox", { name: "Giấu với độc giả" });
  await expect(hide).not.toBeChecked();
  await dialog(page).getByRole("radio", { name: "Chứng kiến" }).click();
  await toggle(page, /^Người chứng kiến/, "Lan Mẫu");
  await hide.click();
  await save(page);
  await expect(dialog(page)).toHaveCount(0);
  expect((await calls(page, "propTurnCreate"))[0].turn.to).toHaveLength(1);
  await addTurn(page);
  await expect(hide).not.toBeChecked();
});

test("row 5b: a reader who saw the truth does not believe a lie by default", async ({
  page,
}) => {
  const seen = {
    chapter: 1,
    kind: "witness",
    from: [],
    answer: null,
    to: [{ subject: { profile_id: null }, reaction: null }],
  };
  const { open } = await ready(page, { list: [seen] });
  await open();
  await addTurn(page);
  const reaction = (name) =>
    dialog(page)
      .locator("[data-reactions]")
      .getByRole("radio", { name, exact: true });
  await expect(reaction("Tin")).toBeChecked();
  await pick(page, dialog(page), "Đáp án", "Mèo");
  await expect(reaction("Không tin")).toBeChecked();
  await pick(page, dialog(page), "Đáp án", "Dũng");
  await expect(reaction("Tin")).toBeChecked();
  await pick(page, dialog(page), "Đáp án", "Mèo");
  await toggle(page, /^Người nói/, "Lan Mẫu");
  await save(page);
  await expect(dialog(page)).toHaveCount(0);
  await expect(
    view(page).locator('[data-person="reader"] [data-now]'),
  ).toContainText("Biết");
});

test("row 6: the scene of a turn opens in the writing frame, marked, with a way back", async ({
  page,
}) => {
  const query = "";
  const run = await outside(page, query);
  const chapters = await readChapters(run);
  const written = chapters[1];
  const [scene] = await addScenes(run, written.doc_id, ["Bến đò"]);
  await addQuestion(run, {
    start: at(written),
    list: [{ place: at(written, scene.scene_id) }],
  });
  await openQuestion(page, query, written.doc_id);
  await turns(page).first().locator("[data-open-scene]").click();
  await expect(page.locator("[data-scene-passage]").first()).toBeVisible();
  await expect(view(page)).toBeHidden();
  await page.locator("[data-tab-back]").click();
  await expect(view(page).locator("[data-answer-board]")).toBeVisible();
  await expect(page.locator("[data-tab-back]")).toHaveCount(0);
  await view(page).locator("thead [data-open-scene]").click();
  await expect(page.locator("[data-scene-passage]").first()).toBeVisible();
  // Về bằng dải tab cũng là đã về: sang lại tab viết thì không còn nút.
  const tab = (index) =>
    page.locator("[data-tab-strip]").getByRole("tab").nth(index);
  await tab(1).click();
  await expect(view(page).locator("[data-answer-board]")).toBeVisible();
  await tab(0).click();
  await expect(view(page)).toBeHidden();
  await expect(page.locator("[data-tab-back]")).toHaveCount(0);
});

test("row 8: two things in one place swap, and undo swaps them back", async ({
  page,
}) => {
  const { open, ids } = await ready(page, {
    list: [{ chapter: 1 }, { chapter: 1, answer: 0 }, { chapter: 3 }],
  });
  await open();
  const order = () =>
    turns(page).evaluateAll((items) => items.map((i) => i.dataset.turn));
  // Lỗi của việc bấm thẳng phải thấy được, và thứ tự giữ nguyên.
  await addFaults(page, [{ command: "propTurnOrderSet", code: "db.busy" }]);
  await menu(page, 0, "Xuống");
  await expect(toast(page)).toBeVisible();
  expect(await order()).toEqual(ids);
  await menu(page, 0, "Xuống");
  await expect.poll(order).toEqual([ids[1], ids[0], ids[2]]);
  await undo(page);
  await expect.poll(order).toEqual(ids);
  await turns(page).nth(2).locator("[data-turn-menu] button").click();
  await expect(page.getByRole("menuitem", { name: "Lên" })).toBeDisabled();
});

test("row 8: without Timeline a thing stops at the edge of its own scene", async ({
  page,
}) => {
  const run = await outside(page);
  const chapters = await readChapters(run);
  const written = chapters[1];
  const scenes = await addScenes(run, written.doc_id, ["Bến đò", "Cầu gãy"]);
  await addQuestion(run, {
    start: at(written),
    list: scenes.map(({ scene_id }) => ({ place: at(written, scene_id) })),
  });
  await openQuestion(page, "?timeline=hidden", written.doc_id);
  await turns(page).first().locator("[data-turn-menu] button").click();
  const down = page.getByRole("menuitem", { name: "Xuống" });
  await expect(down).toBeDisabled();
  await expect(page.getByRole("menu")).toContainText(
    "Việc kế bên thuộc cảnh khác. Bật Timeline để dời.",
  );
});

test("row 10: a turn is corrected in the same box, and undo brings its old order", async ({
  page,
}) => {
  const { open, ids } = await ready(page, {
    list: [
      { chapter: 1, quote: "Thề là Mèo" },
      { chapter: 1, answer: 0 },
    ],
  });
  await open();
  await menu(page, 0, "Sửa lượt…");
  await expect(
    dialog(page).getByRole("textbox", { name: "Câu hoặc chi tiết" }),
  ).toHaveValue("Thề là Mèo");
  await expect(combo(dialog(page), "Đáp án")).toContainText("Mèo");
  await expect(button(dialog(page), "Lưu lượt")).toBeDisabled();
  await pick(page, dialog(page), "Cảnh", /^Chương 5/);
  await button(dialog(page), "Lưu lượt").click();
  await expect(dialog(page)).toHaveCount(0);
  const order = () =>
    turns(page).evaluateAll((items) => items.map((i) => i.dataset.turn));
  await expect.poll(order).toEqual([ids[1], ids[0]]);
  await undo(page);
  await expect.poll(order).toEqual(ids);
  await expect(turns(page).first().locator("q")).toHaveText("Thề là Mèo");
});

test("row 10: an unfinished edit belongs to its own turn", async ({ page }) => {
  const { open } = await ready(page, {
    list: [
      { chapter: 1, quote: "câu A" },
      { chapter: 1, quote: "câu B" },
    ],
  });
  await open();
  const quote = dialog(page).getByRole("textbox", {
    name: "Câu hoặc chi tiết",
  });
  await menu(page, 0, "Sửa lượt…");
  await quote.fill("câu A sửa dở");
  await page.keyboard.press("Escape");
  await menu(page, 1, "Sửa lượt…");
  await expect(quote).toHaveValue("câu B");
  await expect(dialog(page).locator("[data-draft-notice]")).toHaveCount(0);
  await page.keyboard.press("Escape");
  await menu(page, 0, "Sửa lượt…");
  await expect(quote).toHaveValue("câu A sửa dở");
  await button(dialog(page), "Bắt đầu lại").click();
  await expect(quote).toHaveValue("câu A");
});

test("row 11: turns left on a whole chapter are counted, and the first opens at its scene", async ({
  page,
}) => {
  const query = "";
  const run = await outside(page, query);
  const chapters = await readChapters(run);
  const written = chapters[1];
  const place = at(written);
  await addQuestion(run, { start: place, list: [{ place }, { place }] });
  const [scene] = await addScenes(run, written.doc_id, ["Bến đò"]);
  await openQuestion(page, query, written.doc_id);
  const line = view(page).locator("[data-whole-turns]");
  await expect(line).toContainText("2 việc còn gắn cả Chương");
  await button(line, "Chọn cảnh").click();
  await expect(combo(dialog(page), "Cảnh")).toContainText("Bến đò");
  await expect(combo(dialog(page), "Cảnh")).toBeFocused();
  await button(dialog(page), "Lưu lượt").click();
  await expect(line).toContainText("1 việc còn gắn cả Chương");
  expect((await calls(page, "propTurnUpdate"))[0].turn.place.scene_id).toBe(
    scene.scene_id,
  );
});

// Lan đã biết từ Chương 3, Độc giả biết khi Chương 5 kể lại.
async function tellKnown(page, { from, told }) {
  await addTurn(page);
  await dialog(page).getByRole("radio", { name: "Chứng kiến" }).click();
  await toggle(page, /^Người chứng kiến/, "Lan Mẫu");
  await pick(page, dialog(page), "Cảnh", told);
  await dialog(page)
    .getByRole("checkbox", { name: "Người này đã biết từ trước" })
    .click();
  await pick(page, dialog(page), "Biết từ", from);
}

test("row 12: who knew before is written at its own place, both with one undo", async ({
  page,
}) => {
  const { open, lan } = await ready(page, { list: [{ chapter: 2 }] });
  await open();
  await tellKnown(page, { from: /^Chương 3/, told: /^Chương 5/ });
  await save(page);
  await expect(turns(page)).toHaveCount(3);
  const [known, told] = (await calls(page, "propTurnCreate")).slice(-2);
  expect(known.turn.to).toEqual([
    { subject: { profile_id: lan }, reaction: null },
  ]);
  expect(told.turn.to).toEqual([
    { subject: { profile_id: null }, reaction: null },
  ]);
  const pairs = view(page).locator("[data-pair]");
  await expect(pairs.first()).toHaveText("kể ở Chương 5");
  await expect(pairs.last()).toHaveText("Lan Mẫu đã biết từ Chương 3");
  await undo(page);
  await expect(turns(page)).toHaveCount(1);
});

test("row 12: when the second turn fails the first goes too, the box stays filled", async ({
  page,
}) => {
  const { open } = await ready(page, {});
  await open();
  await tellKnown(page, { from: /^Chương 3/, told: /^Chương 5/ });
  await page.evaluate(() => {
    globalThis.lilikanSample.faults.push({
      command: "propTurnCreate",
      code: "db.busy",
      callNumber: 2,
    });
  });
  await save(page);
  await expect(dialog(page).getByRole("alert")).toBeVisible();
  await expect(turns(page)).toHaveCount(0);
  await expect(combo(dialog(page), "Biết từ")).toContainText("Chương 3");
  await save(page);
  await expect(turns(page)).toHaveCount(2);
});

test("row 13: an earlier place moves the start, one undo takes back both in order", async ({
  page,
}) => {
  const { open, chapters } = await ready(page, { start: 2, writing: 3 });
  await open();
  await addTurn(page);
  await dialog(page).getByRole("radio", { name: "Chứng kiến" }).click();
  await pick(page, dialog(page), "Cảnh", /^Chương 3/);
  await expect(dialog(page).locator("[data-before-start]")).toHaveText(
    "Câu hỏi này đang bắt đầu ở Chương 4. Lưu thì nó bắt đầu từ Chương 3.",
  );
  await save(page);
  const head = view(page).locator("header .heading");
  await expect(head).toContainText("Bắt đầu ở Chương 3");
  await expect(turns(page)).toHaveCount(1);
  await undo(page);
  await expect(head).toContainText("Bắt đầu ở Chương 4");
  await expect(turns(page)).toHaveCount(0);
  const starts = await calls(page, "propStartSet");
  expect(starts.map(({ place }) => place.chapter_id)).toEqual([
    chapters[1].chapter_id,
    chapters[2].chapter_id,
  ]);
});

test("row 13b: when the turn fails the start goes back, and the box keeps its text", async ({
  page,
}) => {
  const { open } = await ready(page, { start: 2, writing: 3 });
  await open();
  await addTurn(page);
  await dialog(page).getByRole("radio", { name: "Chứng kiến" }).click();
  await pick(page, dialog(page), "Cảnh", /^Chương 3/);
  await dialog(page)
    .getByRole("textbox", { name: "Câu hoặc chi tiết" })
    .fill("Con dao");
  await addFaults(page, [{ command: "propTurnCreate", code: "db.busy" }]);
  await save(page);
  await expect(dialog(page).getByRole("alert")).toBeVisible();
  await expect(view(page).locator("header .heading")).toContainText(
    "Bắt đầu ở Chương 4",
  );
  await expect(
    dialog(page).getByRole("textbox", { name: "Câu hoặc chi tiết" }),
  ).toHaveValue("Con dao");
});

test("row 13c: without Timeline a start held by a scene is not moved", async ({
  page,
}) => {
  const run = await outside(page);
  const chapters = await readChapters(run);
  const written = chapters[2];
  const [scene] = await addScenes(run, written.doc_id, ["Bến đò"]);
  await addQuestion(run, { start: at(written, scene.scene_id) });
  await openQuestion(page, "?timeline=hidden", written.doc_id);
  await expect(view(page).locator("header .heading")).toContainText(
    /Bắt đầu ở Chương/,
  );
  await addTurn(page);
  await dialog(page).getByRole("radio", { name: "Chứng kiến" }).click();
  await combo(dialog(page), "Chương").click();
  await page.getByRole("option").first().click();
  await expect(dialog(page).locator("[data-before-start]")).toHaveText(
    "Bật Timeline để ghi trước chỗ bắt đầu.",
  );
  await expect(dialog(page).locator("footer .primary")).toBeDisabled();
});

test("row 13d: knowing before the start moves it, three writes and one undo", async ({
  page,
}) => {
  const { open } = await ready(page, { start: 2, writing: 3 });
  await open();
  await tellKnown(page, { from: /^Chương 1/, told: /^Chương 5/ });
  await expect(dialog(page).locator("[data-before-start]")).toContainText(
    "Lưu thì nó bắt đầu từ Chương 1.",
  );
  await save(page);
  await expect(turns(page)).toHaveCount(2);
  const head = view(page).locator("header .heading");
  await expect(head).toContainText("Bắt đầu ở Chương 1");
  await undo(page);
  await expect(turns(page)).toHaveCount(0);
  await expect(head).toContainText("Bắt đầu ở Chương 4");
  await expect(toast(page)).toContainText("Đã hoàn tác");
});

test("row 14: a scene whose clock goes back says the board follows the chapters", async ({
  page,
}) => {
  const run = await outside(page);
  const chapters = await readChapters(run);
  const written = chapters[1];
  const [one, two] = await addScenes(run, written.doc_id, [
    "Bến đò",
    "Cầu gãy",
  ]);
  await addQuestion(run, {
    start: at(written),
    list: [one, two].map(({ scene_id }) => ({ place: at(written, scene_id) })),
  });
  const query = `?scene-times=${one.scene_id}:900,${two.scene_id}:300`;
  await openQuestion(page, query, written.doc_id);
  const marks = view(page).locator("thead .scene [data-flashback]");
  await expect(marks).toHaveCount(1);
  await expect(marks).toHaveText("Mệnh đề luôn đọc theo thứ tự Chương");
  await expect(view(page).locator("thead .now [data-flashback]")).toHaveCount(
    1,
  );
});

test("the goal is reached with the keyboard alone", async ({ page }) => {
  const { open } = await ready(page, { list: [{ chapter: 1 }] });
  await open();
  await button(view(page), "Thêm đáp án…").focus();
  await page.keyboard.press("Enter");
  await page.keyboard.type("Dì Tư");
  await page.keyboard.press("Enter");
  await expect(box(page, "Dì Tư")).toBeVisible();
  await button(view(page), "Thêm lượt").focus();
  await page.keyboard.press("Enter");
  await combo(dialog(page), "Loại khác").focus();
  await page.keyboard.press("Enter");
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  await expect(dialog(page).locator("[data-kind-hint]")).toContainText(
    "Lộ dấu hiệu",
  );
  await dialog(page)
    .getByRole("button", { name: /^Người nói/ })
    .focus();
  await page.keyboard.press("Enter");
  await page.keyboard.type("Lan");
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  await page.keyboard.press("Escape");
  await combo(dialog(page), "Đáp án").focus();
  await page.keyboard.press("Enter");
  await page.keyboard.press("Home");
  await page.keyboard.press("Enter");
  await button(dialog(page), "Thêm lượt").focus();
  await page.keyboard.press("Enter");
  await expect(dialog(page)).toHaveCount(0);
  await expect(turns(page)).toHaveCount(2);
});
