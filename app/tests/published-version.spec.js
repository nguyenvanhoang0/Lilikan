// nhóm: progress, versions, studio-tabs
// Mở lại đúng bản đã đăng, từ Tiến độ và từ cột Phiên bản (phiếu P-F46, ca 1, 2, 3, 6, 7), trên bộ lệnh mẫu.
import { expect, test } from "@playwright/test";
import { choices, rows } from "./support/progress-list.js";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1920, height: 900 });
  await page.addInitScript(installSampleHook);
});

const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const writing = (page) =>
  page.locator('.ProseMirror[contenteditable="true"]').first();
const revision = (page) => page.locator("[data-pane-text]");
const column = (page) => page.locator("[data-tool-body]");
const row = (page, no) =>
  column(page)
    .locator("[data-version]")
    .filter({
      has: page.locator("b", { hasText: new RegExp(`^v${no}( ·|$)`) }),
    });
const today = () => {
  const now = new Date();
  const two = (value) => String(value).padStart(2, "0");
  return `${two(now.getDate())}/${two(now.getMonth() + 1)}`;
};

// Chương có chữ «Một.» và một nơi đăng; đang ở Tiến độ.
async function startChapter(page) {
  await page.goto("/");
  await button(page, "+ Tạo Truyện").click();
  const story = await page.evaluate(() => globalThis.location.hash);
  await button(page, "Chương mới").click();
  await expect(writing(page)).toBeFocused();
  await page.keyboard.type("Một.");
  const chapter = await page.evaluate(() => globalThis.location.hash);
  const progress = `${story.split("?")[0]}?tab=progress`;
  await go(page, progress);
  await button(page, "Thêm nơi đăng").click();
  const box = page.getByRole("dialog");
  await box.getByRole("textbox").fill("Blog");
  await button(box, "Thêm").click();
  await expect(box).toHaveCount(0);
  return { chapter, progress };
}

// Về Soạn thảo viết tiếp « Hai.». Rời Tiến độ thì việc ghi ở đó được gửi ngay.
async function writeMore(page, chapter) {
  await go(page, chapter);
  await expect(writing(page)).toHaveText("Một.");
  await writing(page).click();
  await page.keyboard.press("Control+End");
  await page.keyboard.type(" Hai.");
}

// Đăng «Một.» rồi viết tiếp « Hai.»; đang ở Soạn thảo.
async function publishThenWrite(page) {
  const { chapter, progress } = await startChapter(page);
  await button(page, "Ghi lần đăng…").click();
  const box = page.getByRole("dialog");
  await box.getByRole("combobox", { name: /Chương/ }).click();
  await choices(page, /Chương/).click();
  await button(box, "Ghi lần đăng").click();
  await expect(button(page, "Hoàn tác")).toBeVisible();
  await writeMore(page, chapter);
  return { chapter, progress };
}

const go = (page, hash) =>
  page.evaluate((to) => {
    globalThis.location.hash = to;
  }, hash);

async function openFromProgress(page, progress) {
  await go(page, progress);
  await page.getByRole("tab", { name: "Lần đăng" }).click();
  await rows(page).first().click();
  await button(page, "Mở bản v1").click();
}

const saves = async (page) =>
  (await sampleIpc(page.evaluate.bind(page)).calls()).filter(({ command }) =>
    /^(ver(Create|Set|Restore)|edDocSave)/.test(command),
  ).length;

test("case 1, 7: Progress opens the exact published text beside the chapter, compares it, and closes back", async ({
  page,
}) => {
  const { chapter, progress } = await publishThenWrite(page);
  await openFromProgress(page, progress);
  await expect(revision(page)).toHaveText(/Một\.\s*$/);
  await expect(writing(page)).toHaveText("Một. Hai.");
  const before = await saves(page);
  await expect(page.getByText(`v1 · đã đăng ${today()}`).first()).toBeVisible();
  // Địa chỉ là của Chương: tải lại không mở lại bản cũ.
  expect(await page.evaluate(() => globalThis.location.hash)).toBe(chapter);
  await button(page, "So sánh với bản đang viết").click();
  await expect(revision(page).filter({ hasText: "Hai." })).toHaveCount(1);
  await button(page, "Đóng so sánh").first().click();
  await expect(writing(page)).toHaveText("Một. Hai.");
  expect(await saves(page)).toBe(before);
});

test("case 1: the ready stock opens its saved text in the writing page, the second time too", async ({
  page,
}) => {
  const { chapter, progress } = await startChapter(page);
  await rows(page).first().click();
  await page
    .getByRole("button", { name: /^Thêm lệnh của/ })
    .first()
    .click();
  await page.getByRole("menuitem", { name: "Xác nhận sẵn sàng đăng…" }).click();
  await button(page.getByRole("dialog"), "Xác nhận").click();
  await expect(button(page, "Hoàn tác")).toBeVisible();
  await writeMore(page, chapter);
  for (let round = 0; round < 2; round += 1) {
    await go(page, progress);
    await page.getByRole("tab", { name: "Kho sẵn sàng" }).click();
    await rows(page).first().click();
    await button(page, "Mở bản đã lưu").click();
    await expect(revision(page)).toHaveText(/Một\.\s*$/);
    await expect(writing(page)).toHaveText("Một. Hai.");
  }
});

for (const width of [1440, 1920])
  test(`HD-539: at ${width} px the keys go to the published text, not to the chapter being written`, async ({
    page,
  }) => {
    await page.setViewportSize({ width, height: 900 });
    const { progress } = await publishThenWrite(page);
    await openFromProgress(page, progress);
    await expect(revision(page)).toHaveText(/Một\.\s*$/);
    await expect(writing(page)).toBeVisible();
    const reading = page.locator("[data-frame]", { has: revision(page) });
    const held = () =>
      reading.evaluate((frame) =>
        frame.contains(globalThis.document.activeElement),
      );
    await expect.poll(held).toBe(true);
    // Vùng viết nhận quyền sửa muộn vài nhịp: con trỏ vẫn ở lại khung vừa mở.
    await page.waitForTimeout(500);
    expect(await held()).toBe(true);
    await page.keyboard.press("PageDown");
    await page.keyboard.type("x");
    await expect(writing(page)).toHaveText("Một. Hai.");
  });

test("case 2: a published text that is gone says so and opens nothing else", async ({
  page,
}) => {
  const { chapter } = await publishThenWrite(page);
  await go(page, "#/library");
  await expect(writing(page)).toHaveCount(0);
  await go(page, `${chapter}?revision=${crypto.randomUUID()}&version=1`);
  await expect(writing(page)).toHaveText("Một. Hai.");
  await expect(page.getByText("Không còn mốc này.").first()).toBeVisible();
  await expect(revision(page)).toHaveCount(0);
});

test("case 3, 6: without room for two frames the column line opens the published text in a new tab, closing it returns to the row", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1240, height: 900 });
  await publishThenWrite(page);
  await page.locator('[data-tool-button="versions"]').click();
  const line = button(row(page, 1), `Đã đăng ${today()}`);
  await expect(line).toBeVisible();
  const tabs = page.locator("[data-tab-strip]").getByRole("tab");
  const count = await tabs.count();
  await line.click();
  await expect(revision(page)).toHaveText(/Một\.\s*$/);
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await expect(tabs).toHaveCount(count + 1);
  await page
    .getByRole("button", { name: /^Đóng khung/ })
    .first()
    .click();
  await expect(tabs).toHaveCount(count);
  await expect(writing(page)).toHaveText("Một. Hai.");
  await expect(line).toBeFocused();
});
