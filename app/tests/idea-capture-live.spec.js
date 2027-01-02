// nhóm: idea-capture, tool-rail
// Ghi ý nhanh và cột Ý tưởng trong Soạn thảo thật (phiếu P-E29, Nghiệm thu), trên bộ lệnh mẫu.
import { expect, test } from "@playwright/test";

const LINE = "Ông Sáu còn giữ một lá thư nữa";
const button = (root, name) => root.getByRole("button", { name, exact: true });
const writing = (page) =>
  page.locator(
    '[data-frame]:not([inert]) .ProseMirror[contenteditable="true"]',
  );
const box = (page) => page.locator("[data-quick-idea]");
const field = (root) =>
  root.getByRole("textbox", { name: "Ghi ý nhanh", exact: true });
const link = (root, name = "Gắn vào Chương 1") =>
  root.getByRole("checkbox", { name, exact: true });
const panel = (page) => page.locator("[data-tool-body]");
const cards = (page) => panel(page).locator("[data-idea]");
const toast = (page) => page.locator("[data-toast]");
const saved = (page) => page.locator("[data-status-save]");
const calls = (page, name) =>
  page.evaluate(
    (command) =>
      window.lilikanSample.calls
        .filter((c) => c.command === command)
        .map((c) => c.req),
    name,
  );
const fault = (page, ...values) =>
  page.evaluate((all) => window.lilikanSample.faults.push(...all), values);
const release = (page) =>
  page.evaluate(() => window.lilikanSample.held.shift()());
const close = (page) =>
  page.evaluate(() => {
    const results = (window.closeResults ??= []);
    const at = results.push("waiting") - 1;
    void window.lilikanSample.requestClose().then((ok) => (results[at] = ok));
  });
const closes = (page) => page.evaluate(() => window.closeResults);

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.addInitScript(() => {
    window.lilikanSample = { faults: [], held: [], calls: [] };
  });
});

// Một Truyện có Chương 1 vừa gõ «Chữ đầu.»; con trỏ ở cuối chữ.
async function openChapter(page, query = "") {
  await page.goto(`/${query}`);
  await button(page, "+ Tạo Truyện").click();
  await addChapter(page, "Chữ đầu.");
}
async function addChapter(page, text) {
  await button(page, "Chương mới").click();
  await expect(writing(page)).toBeFocused();
  await page.keyboard.type(text);
  await expect(saved(page)).toContainText("Đã lưu trên máy");
}
async function openDraft(page) {
  await page.goto("/");
  await page.keyboard.press("Control+n");
  await expect(writing(page)).toBeFocused();
  await page.keyboard.type("Nháp rời.");
  await expect(saved(page)).toContainText("Đã lưu trên máy");
}
async function openBox(page) {
  // Tính năng của Truyện đọc xong thì phím mới mở ô.
  await expect(async () => {
    await page.keyboard.press("Control+Shift+I");
    await expect(field(box(page))).toBeFocused({ timeout: 500 });
  }).toPass();
}
const openPanel = (page) =>
  page.locator('[data-tool-button="idea-panel"]').click();

test("keyboard only: writes an idea at the caret, attached, and types on", async ({
  page,
}) => {
  await openChapter(page);
  await openPanel(page);
  await expect(panel(page)).toContainText("Chưa có ý gắn với Chương này.");
  await writing(page).focus();
  await openBox(page);
  await expect(link(box(page))).toBeChecked();
  await expect(box(page)).toContainText("Tham khảo");
  await page.keyboard.type(LINE);
  await page.keyboard.press("Enter");
  await expect(box(page)).toBeHidden();
  await expect(toast(page)).toContainText("Đã ghi ý vào Truyện chưa đặt tên.");
  await expect(button(toast(page), "Xem ý vừa ghi")).toBeVisible();
  await expect(writing(page)).toBeFocused();
  await page.keyboard.type(" Chữ sau.");
  await expect(writing(page)).toHaveText("Chữ đầu. Chữ sau.");
  await expect(cards(page)).toHaveCount(1);
  await expect(cards(page)).toContainText(LINE);
  const [created] = await calls(page, "ideaCreate");
  const [attached] = await calls(page, "ideaUseAttach");
  expect(attached.idea_id).toBe(created.op_id);
  expect(attached.op_id).not.toBe(created.op_id);
});

test("sits under the caret line and stays inside a 1,100 px window", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1100, height: 700 });
  await openChapter(page);
  const caret = await page.evaluate(() => {
    const { bottom } = getSelection().getRangeAt(0).getBoundingClientRect();
    return bottom;
  });
  await openBox(page);
  const place = await box(page).boundingBox();
  expect(place.y).toBeGreaterThanOrEqual(caret);
  expect(place.y - caret).toBeLessThan(40);
  expect(place.x).toBeGreaterThanOrEqual(0);
  expect(place.x + place.width).toBeLessThanOrEqual(1100);
});

test("the column field attaches too; without the link the idea stays free", async ({
  page,
}) => {
  await openChapter(page);
  await openPanel(page);
  await expect(link(panel(page))).toBeChecked();
  await field(panel(page)).fill("Ý có gắn");
  await page.keyboard.press("Enter");
  await expect(cards(page)).toHaveCount(1);
  await link(panel(page)).uncheck();
  await field(panel(page)).fill("Ý tự do");
  await page.keyboard.press("Enter");
  await expect(field(panel(page))).toHaveValue("");
  await expect.poll(() => calls(page, "ideaCreate")).toHaveLength(2);
  expect(await calls(page, "ideaUseAttach")).toHaveLength(1);
  const [first, second] = await calls(page, "ideaCreate");
  expect(second.scope_id).toBe(first.scope_id);
  // Lượt sau lại gắn sẵn.
  await expect(link(panel(page))).toBeChecked();
  await expect(cards(page)).toHaveCount(1);
  await button(toast(page), "Xem ý vừa ghi").click();
  await expect(cards(page)).toHaveCount(2);
  await expect(
    button(page.locator(`[data-idea="${second.op_id}"]`), "Đọc ý «Ý tự do»"),
  ).toBeFocused();
});

test("a refused write keeps the text and retries the same operation", async ({
  page,
}) => {
  await openChapter(page);
  await openBox(page);
  await fault(page, { command: "ideaCreate", code: "db.busy" });
  await page.keyboard.type(LINE);
  await page.keyboard.press("Enter");
  await expect(box(page).getByRole("alert").last()).not.toBeEmpty();
  await expect(field(box(page))).toHaveValue(LINE);
  await button(box(page), "Thử lại").click();
  await expect(box(page)).toBeHidden();
  const [first, second] = await calls(page, "ideaCreate");
  expect(second).toEqual(first);
});

test("a lost reply then edited text ends as one idea with the new text", async ({
  page,
}) => {
  await openChapter(page);
  await openPanel(page);
  await writing(page).focus();
  await openBox(page);
  await fault(page, { command: "ideaCreate", after: true, code: "op.timeout" });
  await page.keyboard.type(LINE);
  await page.keyboard.press("Enter");
  await expect(button(box(page), "Thử lại")).toBeVisible();
  await field(box(page)).fill(`${LINE}, chưa ai đọc`);
  await page.keyboard.press("Enter");
  await expect(box(page)).toBeHidden();
  const created = await calls(page, "ideaCreate");
  expect(created).toHaveLength(2);
  expect(created[1]).toEqual(created[0]);
  const [updated] = await calls(page, "ideaUpdate");
  expect(updated.body).toBe(`${LINE}, chưa ai đọc`);
  expect(updated.op_id).not.toBe(created[0].op_id);
  await expect(cards(page)).toHaveCount(1);
  await expect(cards(page)).toContainText("chưa ai đọc");
});

test("a failed attach only retries the attach", async ({ page }) => {
  await openChapter(page);
  await openBox(page);
  await fault(page, { command: "ideaUseAttach", code: "db.busy" });
  await page.keyboard.type(LINE);
  await page.keyboard.press("Enter");
  await expect(box(page)).toContainText(
    "Đã ghi ý nhưng chưa gắn được vào nơi đang viết.",
  );
  await expect(field(box(page))).toHaveValue("");
  await button(box(page), "Thử lại").click();
  await expect(box(page)).toBeHidden();
  await expect(toast(page)).toContainText("Đã gắn vào Chương 1.");
  expect(await calls(page, "ideaCreate")).toHaveLength(1);
  const [first, second] = await calls(page, "ideaUseAttach");
  expect(second).toEqual(first);
});

test("clicking away keeps the text, Esc drops it", async ({ page }) => {
  await openChapter(page);
  await openBox(page);
  await page.keyboard.type("gõ dở");
  await writing(page).click();
  await expect(box(page)).toBeHidden();
  await openBox(page);
  await expect(field(box(page))).toHaveValue("gõ dở");
  await page.keyboard.press("Escape");
  await expect(box(page)).toBeHidden();
  await expect(writing(page)).toBeFocused();
  await openBox(page);
  await expect(field(box(page))).toHaveValue("");
  expect(await calls(page, "ideaCreate")).toHaveLength(0);
});

test("remembered text survives leaving Studio and is not saved by it", async ({
  page,
}) => {
  await openChapter(page);
  await openBox(page);
  await page.keyboard.type(LINE);
  await writing(page).click();
  await page.evaluate(() => (location.hash = "#/"));
  await expect(button(page, "+ Tạo Truyện")).toBeVisible();
  expect(await calls(page, "ideaCreate")).toHaveLength(0);
  await page.goBack();
  await expect(writing(page)).toBeVisible();
  await writing(page).click();
  await openBox(page);
  await expect(field(box(page))).toHaveValue(LINE);
});

test("closing the window turns remembered text into one attached idea", async ({
  page,
}) => {
  await openChapter(page);
  await openBox(page);
  await page.keyboard.type(LINE);
  await writing(page).click();
  await page.evaluate(() => (location.hash = "#/"));
  await expect(button(page, "+ Tạo Truyện")).toBeVisible();
  await close(page);
  await expect.poll(() => closes(page)).toEqual([true]);
  const created = await calls(page, "ideaCreate");
  const attached = await calls(page, "ideaUseAttach");
  expect(created).toHaveLength(1);
  expect(created[0].body).toBe(LINE);
  expect(attached).toHaveLength(1);
  expect(attached[0].idea_id).toBe(created[0].op_id);
});

test("a refused write keeps the window open once, then asks", async ({
  page,
}) => {
  await openChapter(page);
  await openBox(page);
  await page.keyboard.type(LINE);
  await writing(page).click();
  const busy = { command: "ideaCreate", code: "db.busy" };
  await fault(page, busy, busy);
  await close(page);
  await expect.poll(() => closes(page)).toEqual([false]);
  await expect(toast(page)).toContainText("Ý đang gõ chưa ghi được.");
  await close(page);
  await expect(
    page.getByRole("dialog", { name: "Đóng khi chưa lưu?" }),
  ).toBeVisible();
  const [first, second] = await calls(page, "ideaCreate");
  expect(second).toEqual(first);
});

test("text remembered in chapter 1 attaches to chapter 2 when reopened there", async ({
  page,
}) => {
  await openChapter(page);
  const first = await page.evaluate(() => location.hash);
  await openBox(page);
  await page.keyboard.type(LINE);
  await writing(page).click();
  await page.locator("a.back").click();
  await addChapter(page, "Chương hai.");
  expect(await page.evaluate(() => location.hash)).not.toBe(first);
  await openBox(page);
  await expect(field(box(page))).toHaveValue(LINE);
  await expect(link(box(page), "Gắn vào Chương 2")).toBeChecked();
  await page.keyboard.press("Enter");
  await expect(toast(page)).toContainText("Đã ghi ý vào");
  const [attached] = await calls(page, "ideaUseAttach");
  const [created] = await calls(page, "ideaCreate");
  expect(attached.idea_id).toBe(created.op_id);
});

test("a slow read for the old chapter never covers the new one", async ({
  page,
}) => {
  await openChapter(page);
  await openPanel(page);
  await field(panel(page)).fill("Ý của Chương một");
  await page.keyboard.press("Enter");
  await expect(cards(page)).toHaveCount(1);
  const chapterOne = await page.evaluate(() => location.hash);
  await page.locator("a.back").click();
  // Cột nhớ theo tab nên vẫn mở ở Chương hai (P-F14).
  await addChapter(page, "Chương hai.");
  await field(panel(page)).fill("Ý của Chương hai");
  await page.keyboard.press("Enter");
  await expect(cards(page)).toContainText("Ý của Chương hai");
  const chapterTwo = await page.evaluate(() => location.hash);
  const go = (hash) => page.evaluate((h) => (location.hash = h), hash);
  // Lượt đọc Chương một bị giữ, rồi tác giả về lại Chương hai.
  await fault(page, { command: "ideaList", hold: true });
  await go(chapterOne);
  await expect(writing(page)).toContainText("Chữ đầu.");
  await expect
    .poll(() => page.evaluate(() => window.lilikanSample.held.length))
    .toBe(1);
  await expect(cards(page)).toHaveCount(0);
  await go(chapterTwo);
  await expect(writing(page)).toContainText("Chương hai.");
  await expect(cards(page)).toContainText("Ý của Chương hai");
  await release(page);
  await page.waitForTimeout(100);
  await expect(cards(page)).toHaveCount(1);
  await expect(cards(page)).toContainText("Ý của Chương hai");
});

test("the column follows the read-only frame in focus, the box the edited one", async ({
  page,
}) => {
  // Đủ rộng để hai khung không gộp thành tab con khi cột mở.
  await page.setViewportSize({ width: 1920, height: 900 });
  await openChapter(page);
  await openPanel(page);
  await field(panel(page)).fill("Ý của Chương một");
  await page.keyboard.press("Enter");
  await expect(cards(page)).toHaveCount(1);
  await page.locator("a.back").click();
  await addChapter(page, "Chương hai.");
  await page.getByRole("button", { name: /^Bố cục của tab/ }).click();
  await page
    .getByRole("menuitemradio", { name: "Hai cột", exact: true })
    .click();
  await page
    .locator("[data-panel]:not([inert]) .openers button")
    .first()
    .click();
  const side = page.locator('.ProseMirror[contenteditable="false"]');
  await expect(side).toHaveText("Chữ đầu.");
  await side.click();
  await expect(cards(page)).toContainText("Ý của Chương một");
  await openBox(page);
  await expect(link(box(page), "Gắn vào Chương 2")).toBeChecked();
  await expect(link(panel(page))).toBeChecked();
  await page.keyboard.press("Escape");
  await expect(writing(page)).toBeFocused();
  await expect(writing(page)).toHaveText("Chương hai.");
});

test("the ⋯ menu and the command palette open the box", async ({ page }) => {
  await openChapter(page);
  await button(page, "Lệnh của tài liệu").click();
  await page.getByRole("menuitem", { name: /^Ghi ý nhanh/ }).click();
  await expect(field(box(page))).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(writing(page)).toBeFocused();
  await page.keyboard.press("Control+Shift+P");
  await page.keyboard.type(">Ghi ý nhanh");
  await page.keyboard.press("Enter");
  await expect(field(box(page))).toBeFocused();
});

test("the feature off hides the box and dims attaching, the list stays", async ({
  page,
}) => {
  await openChapter(page);
  await openPanel(page);
  await field(panel(page)).fill(LINE);
  await page.keyboard.press("Enter");
  await expect(cards(page)).toHaveCount(1);
  const hash = await page.evaluate(() => location.hash);
  await page.goto(`/?ideas=off${hash}`);
  await expect(writing(page)).toBeVisible();
  await openPanel(page);
  await expect(panel(page)).toContainText("Ý tưởng đang tắt ở phạm vi này.");
  await expect(cards(page)).toHaveCount(1);
  await expect(field(panel(page))).toHaveCount(0);
  await button(cards(page), `Lệnh của ý «${LINE}»`).click();
  await expect(
    page.getByRole("menuitem", { name: /^Gắn nơi dùng…/ }),
  ).toBeDisabled();
  await page.keyboard.press("Escape");
  await writing(page).click();
  await page.keyboard.press("Control+Shift+I");
  await expect(box(page)).toBeHidden();
  await button(page, "Lệnh của tài liệu").click();
  await expect(page.getByRole("menuitem", { name: /^Ghi ý/ })).toHaveCount(0);
});

test("a draft outside any story keeps its idea in the library, attached", async ({
  page,
}) => {
  await openDraft(page);
  await openPanel(page);
  await writing(page).focus();
  await openBox(page);
  await expect(box(page).getByRole("checkbox")).toBeChecked();
  await page.keyboard.type(LINE);
  await page.keyboard.press("Enter");
  await expect(cards(page)).toHaveCount(1);
  const [attached] = await calls(page, "ideaUseAttach");
  const hash = await page.evaluate(() => location.hash);
  expect(hash).toContain(encodeURIComponent(attached.target_id));
  await panel(page).getByRole("combobox", { name: "Phạm vi" }).click();
  await expect(page.getByRole("option")).toHaveCount(3);
});

test("attaches from a card with this chapter preselected, then undoes it", async ({
  page,
}) => {
  await openChapter(page);
  await openPanel(page);
  await link(panel(page)).uncheck();
  await field(panel(page)).fill(LINE);
  await page.keyboard.press("Enter");
  await button(toast(page), "Xem ý vừa ghi").click();
  await expect(cards(page)).toContainText("Chưa gắn");
  await button(cards(page), `Lệnh của ý «${LINE}»`).click();
  await page.getByRole("menuitem", { name: /^Gắn vào Chương…/ }).click();
  const dialog = page.getByRole("dialog", { name: "Gắn nơi dùng" });
  await expect(dialog.getByRole("option", { selected: true })).toContainText(
    "Chương 1",
  );
  await dialog.getByRole("button", { name: "Gắn", exact: true }).click();
  await expect(cards(page)).toContainText("Tham khảo");
  await button(toast(page), "Hoàn tác").click();
  await expect(cards(page)).toContainText("Chưa gắn");
});

test("opens the full idea on the Ideas page", async ({ page }) => {
  await openChapter(page);
  await openPanel(page);
  await field(panel(page)).fill(LINE);
  await page.keyboard.press("Enter");
  await button(cards(page), `Lệnh của ý «${LINE}»`).click();
  await page.getByRole("menuitem", { name: "Mở ý đầy đủ" }).click();
  await expect(
    page.locator("[data-idea-detail]").getByLabel("Nội dung"),
  ).toHaveValue(LINE);
});

test("Ctrl+N waits for the idea being saved and stays when it fails", async ({
  page,
}) => {
  await openChapter(page);
  await openPanel(page);
  await fault(page, { command: "ideaCreate", hold: true, code: "db.busy" });
  await field(panel(page)).fill(LINE);
  await page.keyboard.press("Enter");
  await expect.poll(() => calls(page, "ideaCreate")).toHaveLength(1);
  const before = (await calls(page, "edDocCreate")).length;
  await page.keyboard.press("Control+n");
  // Ý còn đang gửi: chưa khép phiên viết, chưa có bản thảo mới.
  await page.waitForTimeout(500);
  expect(await calls(page, "edDocCreate")).toHaveLength(before);
  await release(page);
  await expect(button(panel(page), "Thử lại")).toBeVisible();
  await expect(field(panel(page))).toBeFocused();
  await expect(field(panel(page))).toHaveValue(LINE);
  expect(await calls(page, "edDocCreate")).toHaveLength(before);
  // Phiên viết chưa khép: gõ tiếp vẫn lưu.
  await writing(page).click();
  await page.keyboard.press("End");
  await page.keyboard.type(" Thêm.");
  await expect(saved(page)).toContainText("Đã lưu trên máy");
});

test("commits a syllable being composed before the box opens", async ({
  page,
}) => {
  await openChapter(page);
  await openBox(page);
  await page.keyboard.press("Escape");
  // Ô phải mở sau khi bộ gõ chốt: mở trước thì từ đang ghép chốt muộn, trên Windows rơi vào ô ghi ý.
  await page.evaluate(() => {
    window.order = [];
    addEventListener("compositionend", () => window.order.push("committed"), {
      capture: true,
    });
    new MutationObserver(() => {
      if (document.querySelector("[data-capture]")) window.order.push("box");
    }).observe(document.querySelector("[data-quick-idea]"), {
      childList: true,
      subtree: true,
    });
  });
  const cdp = await page.context().newCDPSession(page);
  await cdp.send("Input.imeSetComposition", {
    text: "gió",
    selectionStart: 3,
    selectionEnd: 3,
  });
  await page.keyboard.press("Control+Shift+I");
  await expect(field(box(page))).toBeFocused();
  await expect(writing(page)).toHaveText("Chữ đầu.gió");
  expect(await page.evaluate(() => window.order.slice(0, 2))).toEqual([
    "committed",
    "box",
  ]);
  await expect(field(box(page))).toHaveValue("");
});
