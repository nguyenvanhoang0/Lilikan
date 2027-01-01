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

async function openTab(page) {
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
