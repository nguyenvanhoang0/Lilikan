// nhóm: search
// Tìm kiếm nhớ trang và dòng đang xem, nhận câu từ thanh Tìm trong bài (phiếu P-F39, Phần 3, ca 14 đến 16b).
import { expect, test } from "@playwright/test";
import { installSampleHook } from "./support/sample-ipc.js";
import { desktopShell } from "./support/search-shell.js";

const STORY = "#/story/00000000-0000-0000-0000-000000000010";
const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const railLink = (page, name) =>
  page
    .getByRole("navigation", { name: "Điều hướng chính" })
    .getByRole("link", { name, exact: true });
const query = (page) => page.getByRole("searchbox", { name: "Truy vấn" });
const writing = (page) => page.locator('.tiptap[contenteditable="true"]');
const row = (page, name) =>
  page.locator("[data-search-result]").filter({ hasText: name });
const scope = (page) => page.getByRole("combobox", { name: "Trong" });
const find = (page) =>
  page.getByRole("textbox", { name: "Tìm trong tài liệu" });

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 800 });
  await page.addInitScript(installSampleHook);
  await page.addInitScript(desktopShell);
  await page.goto(`/${STORY}`);
  await button(page, "Chương mới").click();
  await expect(writing(page)).toBeFocused();
  await page.keyboard.type("Mắt Hạnh màu nâu.");
  await expect(page.locator("[data-status-save]")).toHaveText(/đã lưu/i);
});

const WAYS = {
  Back: (page) => page.goBack(),
  "the rail": (page) => railLink(page, "Tìm kiếm").click(),
  "Ctrl+Shift+F": (page) => page.keyboard.press("Control+Shift+f"),
};

for (const [name, comeBack] of Object.entries(WAYS))
  test(`case 14: ${name} returns to the page and the row that was open`, async ({
    page,
  }) => {
    await page.evaluate(() => (window.searchRows = 45));
    await railLink(page, "Tìm kiếm").click();
    await query(page).fill("Hạnh");
    await button(page, "2").click();
    const chosen = page.locator("[data-search-result]").nth(3);
    const key = await chosen.getAttribute("data-search-result");
    await chosen.click();
    await button(
      page.getByRole("region", { name: "Xem nhanh", exact: true }),
      "Mở ở đoạn này",
    ).click();
    await expect(page.locator("[data-frame]")).toHaveCount(2);
    await comeBack(page);
    await expect(query(page)).toHaveValue("Hạnh");
    const again = page.locator(`[data-search-result="${key}"]`);
    await expect(again).toBeVisible();
    await expect(button(page, "2")).toHaveAttribute("aria-current", "page");
    if (name === "Ctrl+Shift+F") await expect(query(page)).toBeFocused();
    else await expect(again).toBeFocused();
    // Câu mới thì về đầu.
    await query(page).fill("Hạnh ơi");
    await expect(row(page, /Kết quả$|Kết quả\s/).first()).toBeVisible();
    await expect(button(page, "1")).toHaveAttribute("aria-current", "page");
  });

test("case 15b: nothing found in the library offers the whole story", async ({
  page,
}) => {
  await page.evaluate(() => (window.searchRows = 0));
  await railLink(page, "Tìm kiếm").click();
  await query(page).fill("cổ tay");
  await scope(page).click();
  await page.getByRole("option", { name: /^Thư viện ·/ }).click();
  await button(page, "Tìm trong cả Truyện").click();
  await expect(scope(page)).toContainText("Mùa gió chướng");
  await expect(button(page, "Tìm trong cả Truyện")).toHaveCount(0);
});

// Quyết định TL 2/1: bản thảo độc lập không thuộc Truyện nào, nên không mời sang Truyện.
test("case 15b: nothing found in an independent draft offers every independent draft, not a story", async ({
  page,
}) => {
  await page.keyboard.press("Control+n");
  await expect(writing(page)).toHaveText("");
  await expect(writing(page)).toBeFocused();
  await page.evaluate(() => (window.searchRows = 0));
  await railLink(page, "Tìm kiếm").click();
  await expect(scope(page)).toContainText("Nháp");
  await query(page).fill("cổ tay");
  const wider = button(page, "Tìm trong mọi bản thảo độc lập");
  await expect(wider).toBeVisible();
  await expect(button(page, "Tìm trong cả Truyện")).toHaveCount(0);
  await wider.click();
  await expect(scope(page)).toContainText("Thư viện · Bản thảo độc lập");
  await expect(query(page)).toBeFocused();
  await expect(wider).toHaveCount(0);
});

test("case 16: Ctrl+Shift+F brings the words of the find bar, then the selection, else keeps the old query", async ({
  page,
}) => {
  await page.keyboard.press("Control+f");
  await find(page).fill("cổ tay");
  await page.keyboard.press("Control+Shift+f");
  await expect(query(page)).toHaveValue("cổ tay");
  await expect(query(page)).toBeFocused();

  await query(page).press("Escape");
  await expect(writing(page)).toBeFocused();
  await page.keyboard.press("Control+Home");
  for (let step = 0; step < 3; step += 1)
    await page.keyboard.press("Shift+ArrowRight");
  await page.keyboard.press("Control+Shift+f");
  await expect(query(page)).toHaveValue("Mắt");

  await query(page).press("Escape");
  await expect(writing(page)).toBeFocused();
  await page.keyboard.press("Control+End");
  await page.keyboard.press("Control+Shift+f");
  await expect(query(page)).toHaveValue("Mắt");
});

test("case 16b: a find bar with no match leads to the whole story", async ({
  page,
}) => {
  await page.keyboard.press("Control+f");
  await find(page).fill("Hạnh");
  await expect(page.locator(".find-bar .count")).toContainText("1 / 1");
  await expect(button(page, "Tìm trong cả Truyện")).toHaveCount(0);
  await find(page).fill("cổ tay");
  await button(page, "Tìm trong cả Truyện").click();
  await expect(query(page)).toHaveValue("cổ tay");
  await expect(scope(page)).toContainText("Mùa gió chướng");
});
