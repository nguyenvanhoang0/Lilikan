// Tab Mệnh đề trên cầu lệnh (phiếu P-E42).
import { expect, test } from "@playwright/test";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

const STORY = "00000000-0000-0000-0000-000000000010";
const CONTEXT = "00000000-0000-0000-0000-000000000011";

const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const strip = (page) => page.locator("[data-tab-strip]");
const view = (page) => page.locator("[data-propositions]");
const rows = (page) => view(page).locator("[data-proposition]");
const dialog = (page) => page.getByRole("dialog");
const toast = (page) => page.locator("[data-toast]");
const undo = (page) => button(toast(page), "Hoàn tác").click();
const writing = (page) =>
  page.locator('.ProseMirror[contenteditable="true"]').first();
const ipc = (page) => sampleIpc((run, arg) => page.evaluate(run, arg));
const calls = async (page, name) =>
  (await ipc(page).calls())
    .filter(({ command }) => command === name)
    .map(({ req }) => req);
const addFaults = (page, faults) =>
  page.evaluate(
    (list) => globalThis.lilikanSample.faults.push(...list),
    faults,
  );

async function openChapter(page, query = "") {
  await page.addInitScript(installSampleHook);
  await page.goto(`/${query}#/story/${STORY}`);
  await page
    .getByRole("link", { name: /Cầu Bến Gió/ })
    .first()
    .click();
  await expect(page.locator(".ProseMirror").first()).toBeVisible();
}

async function comeBack(page) {
  if (!page.url().endsWith(OUTSIDE)) return;
  await page.goto(leftAt.get(page));
  await expect(page.locator(".ProseMirror").first()).toBeVisible();
}

async function openTab(page) {
  await comeBack(page);
  await button(strip(page), "Tab mới").click();
  await page.getByRole("menuitem", { name: "Mệnh đề", exact: true }).click();
  await expect(
    view(page).getByRole("heading", { name: "Mệnh đề", exact: true }),
  ).toBeVisible();
}

async function fill(page, question, answers, finals = []) {
  await view(page)
    .getByRole("button", { name: "Thêm mệnh đề", exact: true })
    .click();
  await dialog(page).getByRole("textbox", { name: "Câu hỏi" }).fill(question);
  for (const answer of answers) {
    await dialog(page).locator("[data-answer-input]").fill(answer);
    await page.keyboard.press("Enter");
  }
  for (const answer of finals)
    await dialog(page)
      .getByRole("checkbox", { name: new RegExp(answer) })
      .click();
}

const submit = (page) => dialog(page).locator("footer .primary").click();

async function create(page, question, answers, finals) {
  await fill(page, question, answers, finals);
  await submit(page);
  await expect(
    view(page).getByRole("heading", { name: question, level: 1 }),
  ).toBeVisible();
}

// Một lượt nói với Độc giả; người nói là người đầu danh sách.
async function addTurn(page, answer) {
  await button(view(page), "Thêm lượt").click();
  await dialog(page)
    .getByRole("button", { name: /^Người nói/ })
    .click();
  await page
    .locator(".floating:popover-open [data-picker-option]")
    .first()
    .click();
  await page.keyboard.press("Escape");
  await dialog(page)
    .getByRole("button", { name: /^Người nghe|^Người nhận/ })
    .click();
  await page
    .locator(".floating:popover-open [data-picker-option]")
    .filter({ hasText: "Độc giả" })
    .click();
  await page.keyboard.press("Escape");
  await dialog(page).getByRole("radio", { name: "Tin", exact: true }).click();
  const box = dialog(page).getByRole("combobox", {
    name: "Đáp án",
    exact: true,
  });
  await box.click();
  await page.getByRole("option", { name: answer, exact: true }).click();
  await submit(page);
  await expect(dialog(page)).toHaveCount(0);
}

const tabs = (page) => strip(page).getByRole("tab");
const columns = (page) => view(page).locator("[data-column]");

test("a proposition is kept with its final answer, note and start chapter", async ({
  page,
}) => {
  // Nhiều Chương, để chỗ chọn sẵn không trùng với Chương cuối.
  await openChapter(page, "?chapters=14");
  await openTab(page);
  await expect(view(page)).toContainText("Chưa có mệnh đề nào");
  await fill(page, "Ai lấy lá thư?", ["Lan", "Ông Sáu"], ["Ông Sáu"]);
  await button(dialog(page), "Ghi chú").click();
  await page.keyboard.type("Dòng một\nDòng hai\nDòng ba");
  await expect(
    dialog(page).getByRole("combobox", {
      name: /^Cảnh bắt đầu|^Chương bắt đầu/,
    }),
  ).toHaveText(/Chương 1\s*$/);
  await submit(page);
  await expect(view(page).locator("[data-truth]")).toContainText("Ông Sáu");
  const [sent] = await calls(page, "propCreate");
  expect(sent.answers).toEqual([
    { text: "Lan", is_final: false },
    { text: "Ông Sáu", is_final: true },
  ]);
  expect(sent.note).toBe("Dòng một\nDòng hai\nDòng ba");
  await page.reload();
  await openTab(page);
  await button(rows(page), "Ai lấy lá thư?").click();
  await expect(view(page).locator(".note")).toHaveText(
    "Dòng một\nDòng hai\nDòng ba",
  );
  await expect(view(page).locator("[data-truth]")).toContainText("Ông Sáu");
});

test("a lost answer keeps the dialog, and trying again makes one proposition", async ({
  page,
}) => {
  await openChapter(page);
  await openTab(page);
  await addFaults(page, [
    { command: "propCreate", code: "op.timeout", after: true },
  ]);
  await fill(page, "Ai gõ cửa?", ["Người đưa thư"]);
  await submit(page);
  await expect(dialog(page).getByRole("alert")).toBeVisible();
  await expect(
    dialog(page).getByRole("textbox", { name: "Câu hỏi" }),
  ).toHaveValue("Ai gõ cửa?");
  await submit(page);
  await expect(dialog(page)).toHaveCount(0);
  const sent = await calls(page, "propCreate");
  expect(sent).toHaveLength(2);
  expect(sent[1].op_id).toBe(sent[0].op_id);
  await button(view(page), "Danh sách mệnh đề").click();
  await expect(rows(page)).toHaveCount(1);
});

test("each undo takes back only its own change", async ({ page }) => {
  await openChapter(page);
  await openTab(page);
  await create(page, "Ai giữ chìa khóa?", ["Lan", "Dũng"], ["Lan"]);
  await addTurn(page, "Dũng");
  await expect(columns(page)).toHaveCount(1);
  const turn = view(page).getByRole("switch").first();
  await turn.click();
  await expect(toast(page)).toContainText("Đã tắt lượt");
  await expect(turn).not.toBeChecked();
  // Xóa lượt đang tắt rồi Hoàn tác: về vẫn tắt.
  await view(page)
    .getByRole("button", { name: /^Xóa lượt/ })
    .first()
    .click();
  await expect(columns(page)).toHaveCount(0);
  await undo(page);
  await expect(toast(page)).toContainText("Đã hoàn tác");
  await expect(view(page).getByRole("switch").first()).not.toBeChecked();
  const [removed] = await calls(page, "propTurnRestore");
  expect(removed.turn.hidden).toBe(true);
});

test("the final answer and closing go back to what they were", async ({
  page,
}) => {
  await openChapter(page);
  await openTab(page);
  await create(page, "Ai mở cổng?", ["Lan", "Dũng"], ["Lan"]);
  const truth = view(page).locator("[data-truth]");
  await truth.getByRole("radio", { name: "Dũng" }).click();
  await expect(truth.locator("b")).toHaveText("Dũng");
  await undo(page);
  await expect(truth.locator("b")).toHaveText("Lan");
  const closing = view(page).locator("[data-closing]");
  await closing.getByRole("button", { name: /bỏ ngỏ/i }).click();
  await expect(closing.locator("[data-closed]")).toBeVisible();
  await undo(page);
  await expect(closing.locator("[data-closed]")).toHaveCount(0);
  const [back] = await calls(page, "propClosingRestore");
  expect(back.previous).toBeNull();
  expect(back.seen.placed.kind).toBe("left_open");
});

test("the list reads no table, and the core decides who is right or wrong", async ({
  page,
}) => {
  await openChapter(page);
  await openTab(page);
  await create(page, "Ai cất chìa khóa?", ["Lan", "Dũng"], ["Lan"]);
  await addTurn(page, "Dũng");
  await create2(page, "Ai khóa cổng?");
  const before = (await calls(page, "propTableGet")).length;
  await button(view(page), "Danh sách mệnh đề").click();
  await expect(rows(page)).toHaveCount(2);
  await expect(rows(page).filter({ hasText: "chìa khóa" })).toContainText(
    "1 người tin sai",
  );
  const choose = async (name, option) => {
    await view(page).getByRole("combobox", { name, exact: true }).click();
    await page.getByRole("option", { name: option }).first().click();
  };
  await choose("Người", "Độc giả");
  await choose("Vai", /tin sai/i);
  await expect(rows(page)).toHaveCount(1);
  const standing = (await calls(page, "propList")).flatMap(
    (req) => req.standing ?? [],
  );
  expect(standing.at(-1)).toEqual({
    subject: { profile_id: null },
    standing: "wrong",
  });
  expect((await calls(page, "propTableGet")).length).toBe(before);
  // Lõi chỉ xét đúng sai của một người: bỏ chọn người thì bỏ luôn vai đó, không để danh sách trống khó hiểu.
  await choose("Người", "bất kỳ ai");
  await expect(rows(page)).toHaveCount(2);
  await view(page).getByRole("combobox", { name: "Vai", exact: true }).click();
  await expect(page.getByRole("option")).toHaveCount(2);
});

async function create2(page, question) {
  await button(view(page), "Danh sách mệnh đề").click();
  await create(page, question, ["Một", "Hai"]);
}

test("two switches pressed fast end as the last press says", async ({
  page,
}) => {
  await openChapter(page);
  await openTab(page);
  await create(page, "Ai thổi tắt đèn?", ["Lan", "Dũng"], ["Lan"]);
  await addTurn(page, "Dũng");
  await addTurn(page, "Lan");
  const switches = view(page).getByRole("switch");
  await expect(switches).toHaveCount(2);
  await switches.nth(0).click();
  await switches.nth(1).click();
  await expect(switches.nth(0)).not.toBeChecked();
  await expect(switches.nth(1)).not.toBeChecked();
  expect(
    (await calls(page, "propTurnHiddenSet")).map(({ hidden }) => hidden),
  ).toEqual([true, true]);
});

// Bản chính là Chương của Truyện mới, khung phụ đang sửa là «Cầu Bến Gió» của Truyện khác.
test("the tab reads and writes the story of the frame being edited, not the main one", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1440, height: 800 });
  await openChapter(page, "?chapters=14");
  await page.evaluate(() => (window.location.hash = "#/library"));
  await button(page, "+ Tạo Truyện").click();
  await button(page, "Chương mới").click();
  await expect(writing(page)).toBeFocused();
  await page.keyboard.press("Control+p");
  const row = page
    .locator("dialog[open] [role=option]")
    .filter({ hasText: "Cầu Bến Gió" })
    .first();
  await expect(row).toBeVisible();
  while ((await row.getAttribute("aria-selected")) !== "true")
    await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Control+Enter");
  await page
    .getByRole("button", { name: /Sửa ở đây|Nhận quyền sửa/ })
    .first()
    .click();
  await expect(
    page.locator("[data-frame]").filter({ hasText: "Đang sửa" }),
  ).toContainText("Cầu Bến Gió");
  await openTab(page);
  await fill(page, "Ai qua cầu?", ["Lan"]);
  // Mọi khung đang ẩn: chỗ chọn sẵn vẫn theo khung vừa viết, không phải Chương cuối.
  await expect(
    dialog(page).getByRole("combobox", { name: "Cảnh bắt đầu" }),
  ).toHaveText(/Chương 1\s*$/);
  await submit(page);
  await expect(
    view(page).getByRole("heading", { name: "Ai qua cầu?", level: 1 }),
  ).toBeVisible();
  const [sent] = await calls(page, "propCreate");
  expect(sent.context_id).toBe(CONTEXT);
  for (const { context_id } of await calls(page, "propList"))
    expect(context_id).toBe(CONTEXT);
});

test("a read-only vault can be read but not written", async ({ page }) => {
  await openChapter(page, "?vault=read-only");
  await openTab(page);
  await expect(
    view(page).getByRole("button", { name: "Thêm mệnh đề", exact: true }),
  ).toBeDisabled();
});

test("a failed first read offers to try again", async ({ page }) => {
  await openChapter(page);
  await addFaults(page, [{ command: "propList", code: "db.busy" }]);
  await button(strip(page), "Tab mới").click();
  await page.getByRole("menuitem", { name: "Mệnh đề", exact: true }).click();
  const failed = page.locator("[data-read-failed]");
  await expect(failed).toContainText("Chưa đọc được mệnh đề.");
  await button(failed, "Thử lại").click();
  await expect(view(page)).toContainText("Chưa có mệnh đề nào");
  await expect(failed).toHaveCount(0);
});

// ---------- phiên hai ----------

// Chạy một chuỗi lệnh mẫu trên cùng kho của trang, để dựng dữ liệu mà màn không tự tạo. Rời app trước, vì app đang chạy
// giữ bản kho của nó và sẽ ghi đè; `comeBack` mở lại app ở chỗ cũ sau lượt dựng cuối.
const OUTSIDE = "/src/lib/features/propositions/vi.json";
const leftAt = new WeakMap();
async function prepare(page, run, arg = {}) {
  if (!page.url().endsWith(OUTSIDE)) {
    leftAt.set(page, page.url());
    await page.goto(OUTSIDE);
  }
  const url = leftAt.get(page);
  const result = await page.evaluate(
    async ({ source, arg, search }) => {
      const { sampleCommands, sampleOptionsFor } =
        await import("/src/lib/bridge/sample-commands.ts");
      const app = sampleCommands(sessionStorage, sampleOptionsFor(search));
      const op_id = () => crypto.randomUUID();
      return await new Function(`return (${source})`)()(app, op_id, arg);
    },
    {
      source: run.toString(),
      arg: { story: STORY, context: CONTEXT, ...arg },
      search: new URL(url).search,
    },
  );
  return result;
}

// Các Chương có số, theo thứ tự kể.
const narrative = (page) =>
  prepare(page, async (app, op_id, { story }) => {
    const { chapters } = await app.tlNarrativeList({ story_id: story });
    return chapters.filter(({ number }) => number !== null);
  });

// Chương đang viết có một cảnh ở đoạn đầu có chữ. Trả Chương đó theo thứ tự kể.
const splitChapter = (page) =>
  prepare(page, async (app, op_id, { story, context }) => {
    const { chapters } = await app.libChapterList({
      story_id: story,
      scope: "story",
      context_id: context,
      volume_id: null,
    });
    const { doc_id, chapter_id } = chapters.find(
      ({ title }) => title === "Cầu Bến Gió",
    );
    const { revision_id, content } = await app.edDocOpen({
      pane_id: "main",
      is_main_pane: true,
      workspace_key: null,
      continue_writing: false,
      context_id: context,
      doc_id,
    });
    const textOf = (node) =>
      node.text ?? (node.content ?? []).map(textOf).join("");
    const node = content.content.find((item) => textOf(item) !== "");
    const at = (offset) => ({ paragraph_id: node.attrs.id, offset });
    await app.tlSceneCreateFromText({
      op_id: op_id(),
      context_id: context,
      doc_id,
      revision_id,
      start: at(0),
      end: at([...textOf(node)].length),
      timeline_name: "Chính",
      fields: { title: "Bến đò" },
    });
    const read = await app.tlNarrativeList({ story_id: story });
    return read.chapters.find((item) => item.chapter_id === chapter_id);
  });

// Mệnh đề bắt đầu ở Chương 1, mỗi chỗ trong `places` một lượt: Lan nói với Độc giả đáp án đầu.
async function seed(page, places, { final = true, question = "Ai?" } = {}) {
  return await prepare(
    page,
    async (app, op_id, { story, context, places, final, question }) => {
      const at = { context_id: context };
      const { profile_id } = await app.wikiProfileCreate({
        op_id: op_id(),
        scope_id: story,
        title: "Lan Mẫu",
        type_codes: ["character"],
      });
      const { proposition_id } = await app.propCreate({
        ...at,
        op_id: op_id(),
        question,
        note: "",
        start: { before_story: false, scene_id: null, ...places[0] },
        answers: [
          { text: "Dũng", is_final: final },
          { text: "Mèo", is_final: false },
        ],
        participants: [{ profile_id, role: "witness" }],
        first_turn: null,
      });
      const { proposition } = await app.propGet({ ...at, proposition_id });
      const turns = [];
      for (const place of places.slice(1)) {
        const { turn_id } = await app.propTurnCreate({
          ...at,
          op_id: op_id(),
          proposition_id,
          turn: {
            kind: "say",
            place: { before_story: false, scene_id: null, ...place },
            from: [{ profile_id }],
            to: [{ subject: { profile_id: null }, reaction: "believe" }],
            answer: {
              answer_id: proposition.answers[1].answer_id,
              negated: false,
            },
            implication: null,
            quote: "",
          },
        });
        turns.push(turn_id);
      }
      return { proposition_id, profile_id, turns };
    },
    { places, final, question },
  );
}

const open = (page, question = "Ai?") =>
  button(rows(page), question).first().click();
const combo = (scope, name) =>
  scope.getByRole("combobox", { name, exact: true });
async function pick(page, scope, name, option) {
  await combo(scope, name).click();
  await page.getByRole("option", { name: option }).first().click();
}

test("the list counts up to the chapter being written, or the chosen one", async ({
  page,
}) => {
  await openChapter(page, "?chapters=14");
  const chapters = await narrative(page);
  const [first, , third] = chapters.map(({ chapter_id }) => ({ chapter_id }));
  await seed(page, [first, third]);
  await openTab(page);
  const sent = async () => (await calls(page, "propList")).at(-1).at;
  // Đang viết Chương 1: điều nói ở Chương 3 chưa xảy ra.
  await expect(combo(view(page), "Tính tới")).toHaveText(/Chương 1\s*$/);
  expect(await sent()).toEqual({ ...first, scene_id: null });
  await expect(rows(page)).not.toContainText("tin sai");
  await pick(page, view(page), "Tính tới", "cuối truyện");
  await expect(rows(page)).toContainText("1 người tin sai");
  expect(await sent()).toBeUndefined();
});

test("the filter, order and grouping are remembered per story", async ({
  page,
}) => {
  await openChapter(page);
  const [{ chapter_id }] = await narrative(page);
  await seed(page, [{ chapter_id }]);
  await openTab(page);
  await pick(page, view(page), "Trạng thái", "đang mở");
  await view(page).getByRole("radio", { name: "Lượt gần nhất" }).click();
  await page.reload();
  await openTab(page);
  await expect(combo(view(page), "Trạng thái")).toHaveText(/đang mở/);
  await expect(
    view(page).getByRole("radio", { name: "Lượt gần nhất" }),
  ).toBeChecked();
});

test("a note that fails to save keeps its text, and undo brings the old one back", async ({
  page,
}) => {
  await openChapter(page);
  const [{ chapter_id }] = await narrative(page);
  await seed(page, [{ chapter_id }]);
  await openTab(page);
  await open(page);
  const note = view(page).locator("[data-note]");
  await button(note, "Thêm ghi chú").click();
  await page.keyboard.type("Nhớ hỏi Mẹ");
  await addFaults(page, [{ command: "propNoteSet", code: "db.busy" }]);
  await button(note, "Lưu ghi chú").click();
  await expect(note.getByRole("alert")).toBeVisible();
  await expect(note.getByRole("textbox")).toHaveValue("Nhớ hỏi Mẹ");
  await button(note, "Thử lại").click();
  await expect(note.locator(".note")).toHaveText("Nhớ hỏi Mẹ");
  await undo(page);
  await expect(note.locator(".note")).toHaveCount(0);
  await expect(button(note, "Thêm ghi chú")).toBeVisible();
});

test("leaving with an unsaved note asks first", async ({ page }) => {
  await openChapter(page);
  const [{ chapter_id }] = await narrative(page);
  await seed(page, [{ chapter_id }]);
  await openTab(page);
  await open(page);
  await button(view(page), "Thêm ghi chú").click();
  await page.keyboard.type("Chưa lưu");
  await page.evaluate(() => (window.location.hash = "#/library"));
  await button(dialog(page), "Ở lại").click();
  await expect(view(page).getByRole("textbox")).toHaveValue("Chưa lưu");
});

test("a turn on a split chapter can be given a scene, and undo takes it back", async ({
  page,
}) => {
  await openChapter(page, "?chapters=3");
  const split = await splitChapter(page);
  const { chapter_id } = split;
  await seed(page, [{ chapter_id }, { chapter_id }]);
  await openTab(page);
  await open(page);
  const head = view(page).locator("[data-answer-board] thead");
  await expect(head).toContainText("chưa gắn cảnh");
  await head.locator("[data-pick-scene]").click();
  await button(dialog(page), "Lưu chỗ").click();
  await expect(head.locator("[data-pick-scene]")).toHaveCount(0);
  const [moved] = await calls(page, "propTurnUpdate");
  expect(moved.turn.place.scene_id).toBe(split.scenes[0].scene_id);
  expect(moved.turn.sort).toBeUndefined();
  await undo(page);
  await expect(head.locator("[data-pick-scene]")).toHaveCount(1);
  const back = (await calls(page, "propTurnUpdate")).at(-1);
  expect(back.turn.place.scene_id).toBeNull();
  expect(back.turn.sort).toBe(1);
});

test("a turn whose chapter was archived waits in its own band", async ({
  page,
}) => {
  await openChapter(page, "?chapters=4");
  const chapters = await narrative(page);
  const [first, second, third] = chapters.map(({ chapter_id }) => ({
    chapter_id,
  }));
  await seed(page, [first, third]);
  await prepare(
    page,
    (app, op_id, { id }) =>
      app.vaultArchive({ op_id: op_id(), object_id: id, undo_of_op_id: null }),
    { id: third.chapter_id },
  );
  await openTab(page);
  await open(page);
  const band = view(page).locator("[data-lost]");
  await expect(band).toContainText("1 lượt mất cảnh");
  await expect(band).toContainText("Chương của lượt này đang ở Lưu trữ.");
  await expect(columns(page)).toHaveCount(0);
  await button(band, "Ẩn").click();
  await expect(band).toContainText("1 lượt mất cảnh đang ẩn");
  await undo(page);
  await expect(band).toContainText("chưa tính vào bảng");
  await button(band, "Gắn lại…").click();
  // Cầu mẫu đánh số lại sau khi lưu trữ, nên Chương kế chỗ bắt đầu nay là Chương 3.
  await pick(page, dialog(page), "Cảnh", /^Chương 3/);
  await button(dialog(page), "Lưu chỗ").click();
  await expect(band).toHaveCount(0);
  await expect(columns(page)).toHaveCount(1);
  expect((await calls(page, "propTurnUpdate"))[0].turn.place.chapter_id).toBe(
    second.chapter_id,
  );
  await undo(page);
  await expect(band).toContainText("1 lượt mất cảnh");
});

test("a place before the start says where the question begins", async ({
  page,
}) => {
  await openChapter(page, "?chapters=4");
  const chapters = await narrative(page);
  await seed(page, [
    { chapter_id: chapters[2].chapter_id },
    { chapter_id: chapters[2].chapter_id },
  ]);
  await openTab(page);
  await open(page);
  await button(view(page), "Thêm lượt").click();
  // Mở ra với focus ở «Loại», không ở nút đóng (HD-204).
  await expect(
    dialog(page).getByRole("radiogroup", { name: "Loại" }).locator(":focus"),
  ).toHaveCount(1);
  await expect(dialog(page).locator("[data-before-start]")).toHaveCount(0);
  await pick(page, dialog(page), "Cảnh", /^Chương 2/);
  await expect(dialog(page).locator("[data-before-start]")).toHaveText(
    "Câu hỏi này bắt đầu ở Chương 3.",
  );
  await expect(dialog(page).locator("footer .primary")).toBeDisabled();
});

test("the last answer can go, and one can be added again", async ({ page }) => {
  await openChapter(page);
  await openTab(page);
  await create(page, "Ai gọi cửa?", ["Lan"], ["Lan"]);
  await button(view(page), "Bỏ đáp án Lan").click();
  await expect(view(page).locator("[data-no-answer]")).toHaveText(
    "Chưa có đáp án",
  );
  await expect(view(page).locator("[data-answer-board]")).toBeVisible();
  await undo(page);
  await expect(view(page).locator("[data-truth] b")).toHaveText("Lan");
  await button(view(page), "Bỏ đáp án Lan").click();
  await button(view(page), "Thêm đáp án…").click();
  await page.keyboard.type("Ông Sáu");
  await page.keyboard.press("Enter");
  await expect(view(page).locator("[data-answer]")).toHaveText(/Ông Sáu/);
});

test("an answer a turn still says is not removed, and the reason is named", async ({
  page,
}) => {
  await openChapter(page);
  const [{ chapter_id }] = await narrative(page);
  await seed(page, [{ chapter_id }, { chapter_id }]);
  await openTab(page);
  await open(page);
  await button(view(page), "Bỏ đáp án Mèo").click();
  await expect(toast(page)).toContainText("còn lượt nhắc tới");
  await expect(view(page).locator("[data-answer]")).toHaveCount(2);
});

test("a duplicate only the core sees opens the one that exists", async ({
  page,
}) => {
  await openChapter(page);
  const [{ chapter_id }] = await narrative(page);
  const { proposition_id } = await seed(page, [{ chapter_id }]);
  await openTab(page);
  await addFaults(page, [
    { command: "propCreate", code: "conflict.state", detail: proposition_id },
  ]);
  await fill(page, "Ai vậy nhỉ?", ["Lan"]);
  await submit(page);
  await button(dialog(page), "Mở cái đã có").click();
  await expect(
    view(page).getByRole("heading", { name: "Ai?", level: 1 }),
  ).toBeVisible();
});

test("a closed question whose answer changed says it needs reopening", async ({
  page,
}) => {
  await openChapter(page);
  const [{ chapter_id }] = await narrative(page);
  const { proposition_id } = await seed(page, [{ chapter_id }]);
  await prepare(
    page,
    async (app, op_id, { context, id, chapter_id }) => {
      const target = { context_id: context, proposition_id: id };
      await app.propClose({
        op_id: op_id(),
        ...target,
        at: { chapter_id, scene_id: null },
        kind: "left_open",
        options: { count_reader: true, count_lucky: true },
      });
      await app.propAnswerFinalSet({
        op_id: op_id(),
        ...target,
        answer_ids: [],
      });
    },
    { id: proposition_id, chapter_id },
  );
  await openTab(page);
  await expect(rows(page)).toContainText("Cần mở lại");
  await pick(page, view(page), "Trạng thái", "cần mở lại");
  await expect(rows(page)).toHaveCount(1);
  await open(page);
  await button(view(page), "Cần mở lại, tới Điểm kết thúc").click();
  const closing = view(page).locator("[data-closing]");
  await expect(closing).toBeFocused();
  await expect(closing).toBeInViewport();
  // Mở lại rồi Hoàn tác: focus về khung Điểm kết thúc (HD-204).
  await button(closing, "Mở lại").click();
  await undo(page);
  await expect(closing.locator("[data-closed]")).toBeVisible();
  await expect(closing).toBeFocused();
});

test("moving a turn while the timeline is off warns that it loses its scene", async ({
  page,
}) => {
  await openChapter(page, "?chapters=3");
  const { chapter_id, scenes } = await splitChapter(page);
  const place = { chapter_id, scene_id: scenes[0].scene_id };
  await seed(page, [{ chapter_id }, place]);
  await page.goto(
    `/?chapters=3&timeline=hidden${new URL(leftAt.get(page)).hash}`,
  );
  await expect(page.locator(".ProseMirror").first()).toBeVisible();
  await openTab(page);
  await open(page);
  await button(view(page), "Thêm lượt").click();
  await expect(dialog(page).locator("[data-whole-note]")).toBeVisible();
  await button(dialog(page), "Hủy").click();
  await view(page).locator("[data-move-turn]").click();
  const warning = dialog(page).locator("[data-loses-scene]");
  await expect(warning).toHaveCount(0);
  await pick(page, dialog(page), "Chương", /^Chương 3/);
  await expect(warning).toContainText("bật Timeline rồi dời");
  await button(dialog(page), "Lưu chỗ").click();
  await undo(page);
  await expect(toast(page)).toContainText("chưa gắn lại cảnh");
  const back = (await calls(page, "propTurnUpdate")).at(-1);
  expect(back.turn.place).toEqual({
    before_story: false,
    chapter_id,
    scene_id: null,
  });
});

// Một nhân vật Dùng chung mà Truyện đang dùng, đã nối ở `uses` chỗ trong bài.
async function shareProfile(page, uses = 0) {
  const shared = await prepare(page, async (app, op_id, { story }) => {
    const shelf = await app.libShelfList({
      offset: 0,
      limit: 1,
      title_filter: null,
      sort: null,
    });
    const { profile_id } = await app.wikiProfileCreate({
      op_id: op_id(),
      scope_id: shelf.library_id,
      title: "Ông Sáu chung",
      type_codes: ["character"],
    });
    await app.wikiProfileShare({ op_id: op_id(), profile_id, story_id: story });
    return profile_id;
  });
  await page.evaluate(
    ([key, id, text_places]) => {
      const state = JSON.parse(sessionStorage.getItem(key));
      state.wikiUses = { counts: { [id]: { text_places } } };
      sessionStorage.setItem(key, JSON.stringify(state));
    },
    ["lilikan.sample", shared, uses],
  );
  return shared;
}

test("a shared profile is copied into the story, then chosen", async ({
  page,
}) => {
  await openChapter(page);
  const shared = await shareProfile(page);
  await openTab(page);
  await fill(page, "Ai lái đò?", ["Lan"]);
  const people = dialog(page).locator("[data-shared-profiles]").first();
  await people.locator("summary").click();
  await expect(people).toContainText("Chưa dùng được với hồ sơ Dùng chung");
  await button(people, "Sao chép để chỉnh riêng").first().click();
  const present = dialog(page).getByRole("button", { name: /^Người có mặt/ });
  await expect(present).toContainText("Ông Sáu chung");
  await expect(present).toBeFocused();
  await expect(
    dialog(page).getByRole("textbox", { name: "Câu hỏi" }),
  ).toHaveValue("Ai lái đò?");
  await submit(page);
  const [sent] = await calls(page, "propCreate");
  expect(sent.participants).toHaveLength(1);
  expect(sent.participants[0].profile_id).not.toBe(shared);
});

test("places already linked to a shared profile move with the copy, after asking", async ({
  page,
}) => {
  await openChapter(page);
  const shared = await shareProfile(page, 42);
  await openTab(page);
  await fill(page, "Ai lái đò?", ["Lan"]);
  const people = dialog(page).locator("[data-shared-profiles]").first();
  await people.locator("summary").click();
  const copy = button(people, "Sao chép để chỉnh riêng");
  await copy.click();
  const ask = people.locator("[data-take-over]");
  await expect(ask).toContainText(
    "42 chỗ trong Truyện này đang nối với Ông Sáu chung sẽ nối sang bản riêng. Truyện khác không đổi.",
  );
  await button(ask, "Hủy").click();
  await expect(copy).toBeFocused();
  expect(await calls(page, "wikiProfileCopy")).toHaveLength(0);
  await copy.click();
  await button(ask, "Sao chép").click();
  await expect(
    dialog(page).getByRole("button", { name: /^Người có mặt/ }),
  ).toContainText("Ông Sáu chung");
  // Truyện thôi dùng bản chung nên nó rời danh sách.
  await expect(dialog(page).locator("[data-shared-profiles]")).toHaveCount(0);
  const [sent] = await calls(page, "wikiProfileCopy");
  expect(sent).toMatchObject({
    profile_id: shared,
    story_id: STORY,
    take_over: true,
  });
  // Chưa dùng bản riêng vào đâu thì Hoàn tác đưa mọi chỗ về bản chung.
  await button(dialog(page), "Hủy").click();
  await undo(page);
  await expect(toast(page)).toContainText("Đã hoàn tác");
  expect(await calls(page, "wikiProfileTakeOverUndo")).toEqual([
    { op_id: expect.any(String), copy_op_id: sent.op_id },
  ]);
  await button(view(page), "Thêm mệnh đề").click();
  await expect(
    dialog(page).locator("[data-shared-profiles]").first(),
  ).toContainText("Ông Sáu chung");
});

test("an archived question comes back from the archive page", async ({
  page,
}) => {
  await openChapter(page);
  await openTab(page);
  await create(page, "Ai để quên ô?", ["Lan"]);
  await undo(page);
  await expect(rows(page)).toHaveCount(0);
  await page.evaluate(() => (window.location.hash = "#/p/archive"));
  const row = page.locator("[data-row]").filter({ hasText: "Ai để quên ô?" });
  await expect(row).toContainText("Mệnh đề");
  await row.getByRole("button", { name: /Khôi phục/ }).click();
  await expect(row).toHaveCount(0);
  const [restored] = await calls(page, "propRestore");
  expect(restored.context_id).toBe(CONTEXT);
});

test("a lost turn in the review queue opens its question", async ({ page }) => {
  await openChapter(page, "?chapters=4");
  const chapters = await narrative(page);
  await seed(page, [
    { chapter_id: chapters[0].chapter_id },
    { chapter_id: chapters[2].chapter_id },
  ]);
  await prepare(
    page,
    (app, op_id, { id }) =>
      app.vaultArchive({ op_id: op_id(), object_id: id, undo_of_op_id: null }),
    { id: chapters[2].chapter_id },
  );
  await page.goto(`/?chapters=4#/story/${STORY}?tab=review-queue`);
  await page.evaluate(
    (story) => (window.location.hash = `#/p/review-queue?story=${story}`),
    STORY,
  );
  await page.getByRole("button", { name: /Mở mệnh đề/ }).click();
  await expect(
    view(page).getByRole("heading", { name: "Ai?", level: 1 }),
  ).toBeVisible();
  await expect(view(page).locator("[data-lost]")).toBeVisible();
});

test("archiving a chapter with turns asks, and can hide them", async ({
  page,
}) => {
  await openChapter(page, "?chapters=4");
  // Chương ngoài Quyển có hàng ngay ở trang Truyện.
  const first = await prepare(page, async (app, op_id, { story }) => {
    const { chapters } = await app.tlNarrativeList({ story_id: story });
    const { chapter_id } = chapters.find((item) => item.volume_id === null);
    return { chapter_id };
  });
  await seed(page, [first, first]);
  await page.goto(`/?chapters=4#/story/${STORY}`);
  await page
    .locator("[data-chapter]")
    .first()
    .locator("[data-more] button")
    .click();
  await page.getByRole("menuitem", { name: "Lưu trữ", exact: true }).click();
  const turns = dialog(page).locator("[data-archive-turns]");
  await expect(turns).toContainText("1 lượt của các mệnh đề");
  const hide = turns.getByRole("checkbox");
  await expect(hide).not.toBeChecked();
  await hide.click();
  await dialog(page).locator("footer .primary").click();
  await expect(toast(page)).toContainText("Đã");
  await expect(toast(page)).not.toContainText("Cần xử lý");
  const [sent] = await calls(page, "vaultArchive");
  expect(sent.hide_turns).toBe(true);
});

test("archiving a volume with turns asks, and hides them all in one write", async ({
  page,
}) => {
  await openChapter(page, "?chapters=4");
  const volume = await prepare(page, async (app, op_id, { story }) => {
    const { chapters } = await app.tlNarrativeList({ story_id: story });
    const inside = chapters.filter((item) => item.volume_id !== null);
    const { volume_id } = inside[0];
    return {
      volume_id,
      chapter_ids: inside
        .filter((item) => item.volume_id === volume_id)
        .map(({ chapter_id }) => chapter_id),
    };
  });
  const first = { chapter_id: volume.chapter_ids[0] };
  await seed(page, [first, first, { chapter_id: volume.chapter_ids.at(-1) }]);
  await page.goto(`/?chapters=4#/story/${STORY}`);
  await page
    .getByRole("link", { name: /^Mở trang Quyển/ })
    .first()
    .click();
  await page.getByRole("button", { name: /^Lệnh của Quyển/ }).click();
  await page
    .getByRole("menuitem", { name: "Lưu trữ cả Quyển…", exact: true })
    .click();
  const turns = dialog(page).locator("[data-archive-turns]");
  await expect(turns).toContainText("2 lượt của các mệnh đề");
  await turns.getByRole("checkbox").click();
  await dialog(page).locator("footer .primary").click();
  await expect(toast(page)).toContainText("Đã");
  await expect(toast(page)).not.toContainText("Cần xử lý");
  const sent = await calls(page, "libVolumeDelete");
  expect(sent).toHaveLength(1);
  expect(sent[0]).toMatchObject({
    volume_id: volume.volume_id,
    mode: "archive",
    hide_turns: true,
  });
  const [asked] = await calls(page, "propChapterTurnsCount");
  expect(asked).toEqual({
    context_id: CONTEXT,
    volume_id: volume.volume_id,
  });
});

test("a new question starts at the scene holding the caret", async ({
  page,
}) => {
  await openChapter(page, "?chapters=3");
  await splitChapter(page);
  await comeBack(page);
  await writing(page).getByText(/\S/).first().click();
  await openTab(page);
  await button(view(page), "Thêm mệnh đề").click();
  await expect(combo(dialog(page), "Cảnh bắt đầu")).toHaveText(/Bến đò/);
});

test("opening a long question shows the column being read, and the side is as tall as the board", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await openChapter(page, "?chapters=14");
  const chapters = await narrative(page);
  await seed(
    page,
    [chapters[0], ...chapters].map(({ chapter_id }) => ({ chapter_id })),
  );
  await openTab(page);
  await pick(page, view(page), "Tính tới", "cuối truyện");
  await open(page);
  const board = view(page).locator("[data-answer-board]");
  const box = async (locator) => await locator.boundingBox();
  const last = columns(page).last();
  const sees = async () => {
    const [frame, column, now] = await Promise.all([
      box(board),
      box(last),
      box(board.locator("thead .now")),
    ]);
    return (
      column.x >= frame.x &&
      column.x + column.width <= now.x + 1 &&
      now.x + now.width <= frame.x + frame.width + 1
    );
  };
  await expect.poll(sees).toBe(true);
  // Cột «Tại …» đứng yên khi cuộn về đầu.
  await board.evaluate((node) => (node.scrollLeft = 0));
  const [frame, now] = [
    await box(board),
    await box(board.locator(".now").first()),
  ];
  expect(now.x + now.width).toBeLessThanOrEqual(frame.x + frame.width + 1);
  const side = await box(view(page).locator(".side"));
  expect(side.height).toBeGreaterThanOrEqual(420);
  expect(Math.abs(side.height - Math.max(frame.height, 420))).toBeLessThan(2);
  // Bấm một ô bất kỳ của hàng cũng mở lịch sử, ở đầu cột bên (HD-198).
  await board.locator("[data-person]").last().locator("td").last().click();
  const history = view(page).locator("[data-history]");
  await expect(history).toBeInViewport();
  expect((await box(history)).y).toBeLessThan(
    (await box(view(page).locator("[data-turns]"))).y,
  );
});

test("with the tool off, questions are read but not written", async ({
  page,
}) => {
  await openChapter(page);
  const [{ chapter_id }] = await narrative(page);
  const { proposition_id } = await seed(page, [{ chapter_id }, { chapter_id }]);
  await page.goto(
    `/?propositions=off#/p/propositions?story=${STORY}&proposition=${proposition_id}`,
  );
  await expect(view(page).locator("[data-off-notice]")).toBeVisible();
  await expect(columns(page)).toHaveCount(1);
  await expect(button(view(page), "Thêm lượt")).toBeDisabled();
  await button(view(page), "Danh sách mệnh đề").click();
  await expect(rows(page)).toHaveCount(1);
  await expect(button(view(page), "Thêm mệnh đề")).toBeDisabled();
});

test("leaving while a write runs reports it once", async ({ page }) => {
  await openChapter(page);
  await openTab(page);
  await create(page, "Ai đợi?", ["Lan", "Dũng"], ["Lan"]);
  const sample = await ipc(page);
  const before = (await calls(page, "propAnswerFinalSet")).length;
  await sample.hold("propAnswerFinalSet", before + 1);
  await view(page)
    .locator("[data-truth]")
    .getByRole("radio", { name: "Dũng" })
    .click();
  await page.evaluate(() => (window.location.hash = "#/library"));
  await expect(view(page)).toHaveCount(0);
  await expect(toast(page)).toHaveCount(0);
  await sample.release("propAnswerFinalSet", before + 1);
  await expect(toast(page)).toContainText("Đáp án cuối nay là Dũng");
});

test("a closing place that was archived can be chosen again", async ({
  page,
}) => {
  await openChapter(page, "?chapters=4");
  const chapters = await narrative(page);
  const [first, , third] = chapters;
  const { proposition_id } = await seed(page, [
    { chapter_id: first.chapter_id },
    { chapter_id: first.chapter_id },
  ]);
  await prepare(
    page,
    async (app, op_id, { context, id, chapter_id }) => {
      await app.propClose({
        op_id: op_id(),
        context_id: context,
        proposition_id: id,
        at: { chapter_id, scene_id: null },
        kind: "left_open",
        options: { count_reader: true, count_lucky: true },
      });
      await app.vaultArchive({
        op_id: op_id(),
        object_id: chapter_id,
        undo_of_op_id: null,
      });
    },
    { id: proposition_id, chapter_id: third.chapter_id },
  );
  await openTab(page);
  await open(page);
  const closing = view(page).locator("[data-closing]");
  await expect(closing).toContainText("chỗ đóng không còn trong truyện");
  await button(closing, "Chọn chỗ đóng khác").click();
  await button(closing, "Đóng · Bỏ ngỏ").click();
  await expect(closing.locator("[data-closed]")).toBeVisible();
  await expect(closing).not.toContainText("Cần mở lại");
  await expect(view(page).locator('[data-status="reopen"]')).toHaveCount(0);
});

test("columns follow the new order after chapters move elsewhere", async ({
  page,
}) => {
  await openChapter(page, "?chapters=5");
  const chapters = await narrative(page);
  const places = [0, 1, 2].map((at) => ({
    chapter_id: chapters[at].chapter_id,
  }));
  const { turns } = await seed(page, [places[0], ...places.slice(1)]);
  await openTab(page);
  await open(page);
  const order = () =>
    columns(page).evaluateAll((heads) =>
      heads.map((head) => head.dataset.column),
    );
  await expect.poll(order).toEqual(turns);
  await prepare(
    page,
    (app, op_id, { story, context, chapter, before, volume }) =>
      app.libChapterMove({
        op_id: op_id(),
        story_id: story,
        context_id: context,
        chapter_id: chapter,
        volume_id: volume,
        before_chapter_id: before,
      }),
    {
      chapter: places[2].chapter_id,
      before: places[1].chapter_id,
      volume: chapters[1].volume_id,
    },
  );
  await openTab(page);
  await open(page);
  await expect.poll(order).toEqual(turns.toReversed());
});

test("a thousand questions open with one list read and no table", async ({
  page,
}) => {
  await openChapter(page);
  const [{ chapter_id }] = await narrative(page);
  await prepare(
    page,
    async (app, op_id, { context, chapter_id }) => {
      for (let no = 1; no <= 1000; no += 1)
        await app.propCreate({
          op_id: op_id(),
          context_id: context,
          question: `Câu số ${no}`,
          note: "",
          start: { before_story: false, scene_id: null, chapter_id },
          answers: [{ text: "Có", is_final: true }],
          participants: [],
          first_turn: null,
        });
    },
    { chapter_id },
  );
  await openTab(page);
  await expect(rows(page)).toHaveCount(1000);
  expect(await calls(page, "propList")).toHaveLength(1);
  expect(await calls(page, "propTableGet")).toHaveLength(0);
  expect(await calls(page, "propClosingGet")).toHaveLength(0);
});

// ---------- góp ý vòng 1 ----------

// Độc giả tin «Mèo» trong khi đáp án cuối là «Dũng»; lọc đúng mệnh đề đó.
async function filterWrongReader(page) {
  await openChapter(page);
  const [{ chapter_id }] = await narrative(page);
  await seed(page, [{ chapter_id }, { chapter_id }]);
  await openTab(page);
  await pick(page, view(page), "Người", "Độc giả");
  await pick(page, view(page), "Vai", /tin sai/);
  await expect(rows(page)).toHaveCount(1);
}

async function expectWrongReader(page) {
  await expect(combo(view(page), "Người")).toHaveText(/Độc giả/);
  await expect(combo(view(page), "Vai")).toHaveText(/tin sai/);
  await expect(rows(page)).toHaveCount(1);
  expect((await calls(page, "propList")).at(-1).standing ?? null).toEqual({
    subject: { profile_id: null },
    standing: "wrong",
  });
}

test("a remembered right-or-wrong filter still finds its rows after a reload", async ({
  page,
}) => {
  await filterWrongReader(page);
  await page.reload();
  await openTab(page);
  await expectWrongReader(page);
});

test("a remembered right-or-wrong filter still finds its rows after leaving the studio", async ({
  page,
}) => {
  await filterWrongReader(page);
  const studio = new URL(page.url()).hash;
  await page.evaluate(() => (window.location.hash = "#/library"));
  await expect(view(page)).toHaveCount(0);
  await page.evaluate((hash) => (window.location.hash = hash), studio);
  // Soạn thảo mở lại cùng các tab cũ, tab viết đứng trước.
  await expect(tabs(page)).toHaveCount(2);
  await tabs(page).last().click();
  await expectWrongReader(page);
});

test("a remembered right-or-wrong filter survives a failed first read", async ({
  page,
}) => {
  await filterWrongReader(page);
  await page.reload();
  await expect(strip(page)).toBeVisible();
  // Lượt đọc thứ hai là câu hỏi đúng sai của bộ lọc đã nhớ.
  await ipc(page).fail("propList", 2, "db.busy");
  await button(strip(page), "Tab mới").click();
  await page.getByRole("menuitem", { name: "Mệnh đề", exact: true }).click();
  await button(page.locator("[data-read-failed]"), "Thử lại").click();
  await expectWrongReader(page);
});

const LINES = ["Bến đò vắng.", "Bên sông có người.", "Trời mưa."];

// Chương mới ba đoạn, viết ngay trong app để tab Mệnh đề còn mở suốt ca.
async function writeChapter(page) {
  await page.addInitScript(installSampleHook);
  await page.goto(`/#/story/${STORY}`);
  await button(page, "Chương mới").click();
  await expect(writing(page)).toBeFocused();
  for (const [index, line] of LINES.entries()) {
    if (index > 0) await page.keyboard.press("Enter");
    await page.keyboard.insertText(line);
  }
}

const paragraph = (page, line) => writing(page).getByText(line);

async function makeScene(page, line) {
  await paragraph(page, line).click({ clickCount: 3 });
  await button(
    page.locator("[data-selection-bar]"),
    "Tạo cảnh từ vùng chọn…",
  ).click();
  await button(dialog(page), "Tạo cảnh").click();
  await expect(dialog(page)).toHaveCount(0);
}

test("the preset scene follows the caret each time the tab is shown again", async ({
  page,
}) => {
  await writeChapter(page);
  for (const line of LINES) await makeScene(page, line);
  await paragraph(page, LINES[0]).click();
  await openTab(page);
  const preset = async (name) => {
    await button(view(page), "Thêm mệnh đề").click();
    await expect(combo(dialog(page), "Cảnh bắt đầu")).toHaveText(name);
    await button(dialog(page), "Hủy").click();
  };
  await preset(/Bến đò/);
  for (const [line, name] of [
    [LINES[1], /Bên sông/],
    [LINES[0], /Bến đò/],
  ]) {
    await tabs(page).first().click();
    await paragraph(page, line).click();
    await tabs(page).last().click();
    await preset(name);
  }
});

test("a scene made while the tab stays open is there on return", async ({
  page,
}) => {
  await writeChapter(page);
  await makeScene(page, LINES[0]);
  await openTab(page);
  await create(page, "Ai chèo đò?", ["Lan"]);
  await button(view(page), "Danh sách mệnh đề").click();
  await tabs(page).first().click();
  await makeScene(page, LINES[1]);
  const before = (await calls(page, "tlNarrativeList")).length;
  await tabs(page).last().click();
  await button(view(page), "Thêm mệnh đề").click();
  await expect(combo(dialog(page), "Cảnh bắt đầu")).toHaveText(/Bên sông/);
  await combo(dialog(page), "Cảnh bắt đầu").click();
  await expect(page.getByRole("option", { name: /Bên sông/ })).toHaveCount(1);
  expect(
    (await calls(page, "tlNarrativeList")).length - before,
  ).toBeGreaterThan(0);
});

test("writing another chapter moves the preset place and the reading place", async ({
  page,
}) => {
  await writeChapter(page);
  await makeScene(page, LINES[0]);
  await openTab(page);
  await create(page, "Ai chèo đò?", ["Lan"]);
  await button(view(page), "Danh sách mệnh đề").click();
  const reading = combo(view(page), "Tính tới");
  const chapterNo = async (place) =>
    (await place.textContent()).match(/Chương (\d+)/)?.[1];
  const before = await chapterNo(reading);
  await tabs(page).first().click();
  await page.keyboard.press("Control+p");
  await page.keyboard.type("Cầu Bến Gió");
  await expect(
    page.locator("dialog[open] [role=option]").first(),
  ).toContainText("Cầu Bến Gió");
  await page.keyboard.press("Enter");
  await expect(writing(page)).not.toContainText(LINES[0]);
  await tabs(page).last().click();
  await expect.poll(() => chapterNo(reading)).not.toBe(before);
  await button(view(page), "Thêm mệnh đề").click();
  const place = combo(dialog(page), "Cảnh bắt đầu");
  await expect(place).not.toHaveText(/Bến đò/);
  expect(await chapterNo(place)).toBe(await chapterNo(reading));
});

test("a dialog opened before the scene is known follows it, but keeps a place the author picked", async ({
  page,
}) => {
  await writeChapter(page);
  for (const line of LINES) await makeScene(page, line);
  await paragraph(page, LINES[0]).click();
  await openTab(page);
  await expect
    .poll(async () => (await calls(page, "tlChapterScenesGet")).length)
    .toBeGreaterThan(0);
  const back = async () => {
    await tabs(page).first().click();
    await paragraph(page, LINES[1]).click();
    const next = (await calls(page, "tlChapterScenesGet")).length + 1;
    await ipc(page).hold("tlChapterScenesGet", next);
    await tabs(page).last().click();
    await expect.poll(() => ipc(page).held()).toHaveLength(1);
    await button(view(page), "Thêm mệnh đề").click();
    return () => ipc(page).release("tlChapterScenesGet", next);
  };
  const place = combo(dialog(page), "Cảnh bắt đầu");
  let release = await back();
  await expect(place).toHaveText(/Bến đò/);
  await release();
  await expect(place).toHaveText(/Bên sông/);
  await button(dialog(page), "Hủy").click();
  release = await back();
  await pick(page, dialog(page), "Cảnh bắt đầu", /Trời mưa/);
  await release();
  await expect.poll(() => ipc(page).held()).toHaveLength(0);
  await expect(place).toHaveText(/Trời mưa/);
});

test("a suggestion that cannot be read says so and can be tried again", async ({
  page,
}) => {
  await openChapter(page);
  await openTab(page);
  await create(page, "Ai mở cổng?", ["Lan", "Dũng"], ["Lan"]);
  const closing = view(page).locator("[data-closing]");
  await expect(closing.locator("[data-suggestion]")).toContainText(/\S/);
  await addFaults(page, [{ command: "propClosingSuggest", code: "db.busy" }]);
  await closing.getByRole("radio", { name: "Không tính" }).click();
  await expect(closing.getByRole("alert")).toContainText(
    "Chưa đọc được gợi ý.",
  );
  await expect(closing).not.toContainText("Bản mẫu");
  await button(closing, "Thử lại").click();
  await expect(closing.getByRole("alert")).toHaveCount(0);
  await expect(closing.locator("[data-suggestion]")).toContainText(/\S/);
  await expect(closing.locator("[data-closing-place] button")).toBeFocused();
});

test("writing one question does not read the closing of every other one again", async ({
  page,
}) => {
  await openChapter(page);
  const [{ chapter_id }] = await narrative(page);
  const ids = [];
  for (const question of ["Ai một?", "Ai hai?", "Ai ba?"])
    ids.push((await seed(page, [{ chapter_id }], { question })).proposition_id);
  await prepare(
    page,
    async (app, op_id, { context, ids, chapter_id }) => {
      for (const proposition_id of ids)
        await app.propClose({
          op_id: op_id(),
          context_id: context,
          proposition_id,
          at: { chapter_id, scene_id: null },
          kind: "left_open",
          options: { count_reader: true, count_lucky: true },
        });
    },
    { ids, chapter_id },
  );
  await openTab(page);
  const asked = async () =>
    (await calls(page, "propClosingGet")).map(
      ({ proposition_id }) => proposition_id,
    );
  await expect.poll(async () => (await asked()).length).toBe(3);
  await open(page, "Ai một?");
  await expect(view(page).locator("[data-closed]")).toBeVisible();
  const before = (await asked()).length;
  // Đổi đáp án cuối: chỉ mệnh đề này có thể phải mở lại.
  await view(page)
    .locator("[data-truth]")
    .getByRole("radio", { name: "Mèo" })
    .click();
  await expect(view(page).locator("[data-reopen-notice]")).toBeVisible();
  await button(view(page), "Giữ đóng").click();
  await expect(view(page).locator("[data-reopen-notice]")).toHaveCount(0);
  await button(view(page), "Danh sách mệnh đề").click();
  await expect(rows(page)).toHaveCount(3);
  await expect(rows(page).filter({ hasText: "Cần mở lại" })).toHaveCount(0);
  const again = (await asked()).slice(before);
  expect(new Set(again)).toEqual(new Set([ids[0]]));
  // Hoàn tác «Giữ đóng» từ danh sách: dấu về lại đúng hàng đó.
  await undo(page);
  await expect(rows(page).filter({ hasText: "Cần mở lại" })).toHaveText(
    /Ai một\?/,
  );
});

// Mở hộp thêm lượt Chứng kiến cho Độc giả, bỏ chọn các đáp án ở `unseen`; trả khung chọn đáp án (phiếu P-G54).
async function addWitness(page, unseen) {
  await button(view(page), "Thêm lượt").click();
  await dialog(page).getByRole("radio", { name: "Chứng kiến" }).click();
  await dialog(page)
    .getByRole("button", { name: /^Người chứng kiến/ })
    .click();
  await page
    .locator(".floating:popover-open [data-picker-option]")
    .filter({ hasText: "Độc giả" })
    .click();
  await page.keyboard.press("Escape");
  const boxes = dialog(page).locator("[data-seen-answers]");
  for (const answer of unseen)
    await boxes.getByRole("checkbox", { name: answer }).press("Space");
  return boxes;
}

const choose = async (page, name, option) => {
  await view(page).getByRole("combobox", { name, exact: true }).click();
  await page.getByRole("option", { name: option }).first().click();
};

test("with two final answers, seeing one is knowing a part until the other comes out", async ({
  page,
}) => {
  await openChapter(page);
  await openTab(page);
  await create(
    page,
    "Ai giết ông Bảy?",
    ["Dì Tư", "Chú Năm", "Bác Ba"],
    ["Dì Tư", "Chú Năm"],
  );
  const boxes = await addWitness(page, []);
  // Chọn sẵn mọi đáp án cuối; đáp án khác không có ở đây.
  await expect(boxes.getByRole("checkbox")).toHaveCount(2);
  for (const answer of ["Dì Tư", "Chú Năm"])
    await expect(boxes.getByRole("checkbox", { name: answer })).toBeChecked();
  const save = dialog(page).locator("footer .primary");
  for (const answer of ["Dì Tư", "Chú Năm"])
    await boxes.getByRole("checkbox", { name: answer }).press("Space");
  await expect(dialog(page).locator("[data-missing]")).toContainText(
    "đáp án đã thấy",
  );
  await expect(save).toBeDisabled();
  await boxes.getByRole("checkbox", { name: "Dì Tư" }).press("Space");
  await submit(page);
  await expect(dialog(page)).toHaveCount(0);

  const now = view(page).locator('[data-person="reader"] [data-now]');
  await expect(now).toContainText("Biết một phần (1 trên 2)");
  await expect(now).toContainText("Dì Tư");
  await expect(view(page).locator("[data-seen]")).toHaveText("Chỉ thấy: Dì Tư");
  await button(view(page), "Danh sách mệnh đề").click();
  await expect(
    rows(page).getByRole("img", { name: "Biết một phần (1 trên 2)" }),
  ).toBeVisible();
  await choose(page, "Người", "Độc giả");
  await choose(page, "Vai", /^biết đúng/);
  await expect(rows(page)).toHaveCount(0);
  await choose(page, "Vai", /^biết một phần/);
  await expect(rows(page)).toHaveCount(1);

  await button(rows(page), "Ai giết ông Bảy?").click();
  await addWitness(page, ["Dì Tư"]);
  await submit(page);
  await expect(dialog(page)).toHaveCount(0);
  await expect(now.locator(".tag")).toHaveText(/Biết$/);
  await expect(now).toContainText("Dì Tư, Chú Năm");
  const sent = await calls(page, "propTurnCreate");
  expect(sent.map(({ turn }) => turn.seen_answer_ids?.length)).toEqual([1, 1]);
});

test("moving and removing a turn keep the answers it saw", async ({ page }) => {
  await openChapter(page);
  await openTab(page);
  await create(page, "Ai đốt ghe?", ["Dì Tư", "Chú Năm"], ["Dì Tư", "Chú Năm"]);
  await addWitness(page, ["Chú Năm"]);
  await submit(page);
  await expect(dialog(page)).toHaveCount(0);
  await addWitness(page, []);
  await submit(page);
  await expect(dialog(page)).toHaveCount(0);
  const seen = view(page).locator("[data-seen]");
  // Thấy đủ thì không ghi riêng, để lượt theo đáp án cuối khi đổi về sau.
  await expect(seen).toHaveText(["Chỉ thấy: Dì Tư"]);
  await view(page)
    .getByRole("button", { name: /^Xóa lượt/ })
    .first()
    .click();
  await expect(seen).toHaveCount(0);
  await undo(page);
  await expect(seen).toHaveText(["Chỉ thấy: Dì Tư"]);
  const [first, second] = await calls(page, "propTurnCreate");
  expect(first.turn.seen_answer_ids).toHaveLength(1);
  expect(second.turn).not.toHaveProperty("seen_answer_ids");
});

test("one final answer asks nothing new of a witness", async ({ page }) => {
  await openChapter(page);
  await openTab(page);
  await create(page, "Ai mở cửa?", ["Dì Tư", "Chú Năm"], ["Dì Tư"]);
  await addWitness(page, []);
  await expect(dialog(page).locator("[data-seen-answers]")).toHaveCount(0);
  await submit(page);
  await expect(
    view(page).locator('[data-person="reader"] [data-now] .tag'),
  ).toHaveText(/Biết$/);
});

for (const width of [1100, 1440])
  test(`the seen-answers box fits at ${width} px with targets of 24 px or more`, async ({
    page,
  }) => {
    await page.setViewportSize({ width, height: 800 });
    await openChapter(page);
    await openTab(page);
    const names = ["Dì Tư", "Chú Năm", "Người đưa thư ".repeat(8).trim()];
    await create(page, "Những ai biết?", names, names);
    const boxes = await addWitness(page, []);
    const frame = await dialog(page).boundingBox();
    for (const label of await boxes.locator("label").all()) {
      const box = await label.boundingBox();
      expect(box.height).toBeGreaterThanOrEqual(24);
      expect(box.x + box.width).toBeLessThanOrEqual(frame.x + frame.width);
    }
  });
