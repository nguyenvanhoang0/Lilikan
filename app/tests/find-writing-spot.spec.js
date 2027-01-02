// nhóm: editor, studio-tabs
// Ctrl+F trong bài: về lại chỗ đang viết, tìm được chữ trong ngoặc (phiếu P-F39, Phần 2, ca 12 đến 13d).
import { expect, test } from "@playwright/test";

const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const writing = (page) => page.locator(".tiptap");
const spot = (page) => button(page, "← Về chỗ đang viết");
const find = (page) =>
  page.getByRole("textbox", { name: "Tìm trong tài liệu" });
const count = (page) => page.locator(".find-bar .count");
const scrollTop = (page) =>
  page
    .locator("[data-frame-body]")
    .first()
    .evaluate((node) => Math.round(node.scrollTop));

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 800 });
  await page.goto("/");
  await button(page, "+ Tạo Truyện").click();
  await button(page, "Chương mới").click();
  await expect(writing(page)).toBeFocused();
});

// 60 đoạn, «bến sông» ở đoạn 2, 4 và 6; con trỏ ở giữa đoạn 50.
async function longChapter(page) {
  for (let line = 1; line <= 60; line += 1) {
    await page.keyboard.insertText(
      [2, 4, 6].includes(line) ? `Dòng ${line} ở bến sông.` : `Dòng ${line}.`,
    );
    if (line < 60) await page.keyboard.press("Enter");
  }
  for (let step = 0; step < 10; step += 1) await page.keyboard.press("ArrowUp");
  await page.keyboard.press("Home");
}

async function findThird(page) {
  await page.keyboard.press("Control+f");
  await find(page).fill("bến sông");
  await expect(count(page)).toContainText("/ 3");
  for (let turn = 0; turn < 3; turn += 1) {
    if ((await count(page).textContent())?.startsWith("3")) break;
    await page.keyboard.press("Enter");
  }
  await expect(count(page)).toContainText("3 / 3");
}

for (const way of ["click", "F6"])
  test(`case 12: after the search the line leads back to the caret and the scroll (${way})`, async ({
    page,
  }) => {
    await longChapter(page);
    const before = await scrollTop(page);
    await findThird(page);
    await page.keyboard.press("Escape");
    await expect(writing(page)).toBeFocused();
    await expect(spot(page)).toBeVisible();
    expect(await scrollTop(page)).toBeLessThan(before);
    if (way === "click") await spot(page).click();
    else {
      for (let step = 0; step < 12; step += 1) {
        await page.keyboard.press("F6");
        if (await spot(page).evaluate((node) => node.matches(":focus"))) break;
      }
      await expect(spot(page)).toBeFocused();
      await page.keyboard.press("Enter");
    }
    await expect(spot(page)).toHaveCount(0);
    await expect(writing(page)).toBeFocused();
    expect(Math.abs((await scrollTop(page)) - before)).toBeLessThanOrEqual(2);
    await page.keyboard.type("X");
    await expect(writing(page).locator("p").nth(49)).toHaveText("XDòng 50.");
  });

test("case 13: typing, clicking elsewhere and another tab each drop the line", async ({
  page,
}) => {
  await longChapter(page);
  for (const leave of [
    () => page.keyboard.type("a"),
    () => writing(page).locator("p").nth(8).click(),
    async () => {
      await page.keyboard.press("Control+t");
      await page.keyboard.press("Control+1");
    },
  ]) {
    await writing(page).locator("p").nth(49).click();
    await findThird(page);
    await page.keyboard.press("Escape");
    await expect(spot(page)).toBeVisible();
    await leave();
    await expect(spot(page)).toHaveCount(0);
  }
});

test("case 13: a second search still remembers the place before the first", async ({
  page,
}) => {
  await longChapter(page);
  await findThird(page);
  await page.keyboard.press("Escape");
  await expect(spot(page)).toBeVisible();
  await page.keyboard.press("Control+f");
  await expect(spot(page)).toHaveCount(0);
  await find(page).fill("Dòng 9.");
  await page.keyboard.press("Escape");
  await spot(page).click();
  await page.keyboard.type("X");
  await expect(writing(page).locator("p").nth(49)).toHaveText("XDòng 50.");
});

test("case 13: nothing is offered while the old place is still in view", async ({
  page,
}) => {
  await page.keyboard.insertText("Hạnh ra bến sông rồi về.");
  await page.keyboard.press("Control+f");
  await find(page).fill("bến sông");
  await expect(count(page)).toContainText("1 / 1");
  await page.keyboard.press("Escape");
  await expect(writing(page)).toBeFocused();
  await expect(spot(page)).toHaveCount(0);
});

test("case 13: a paragraph replaced as a whole leads back to its start", async ({
  page,
}) => {
  await longChapter(page);
  await page.keyboard.press("End");
  await page.keyboard.press("ArrowLeft");
  await page.keyboard.press("Control+h");
  await find(page).fill("Dòng 50.");
  await page.getByRole("textbox", { name: /^Thay/ }).fill("Câu mới");
  await button(page, "Thay").click();
  await expect(writing(page).locator("p").nth(49)).toHaveText("Câu mới");
  await find(page).fill("bến sông");
  await expect(count(page)).toContainText("/ 3");
  await find(page).press("Escape");
  await spot(page).click();
  await page.keyboard.type("X");
  await expect(writing(page).locator("p").nth(49)).toHaveText("XCâu mới");
});

test("case 13b: straight quotes in the box find curly quotes in the text", async ({
  page,
}) => {
  await page.keyboard.insertText("“Đi đi,” Hạnh nói.");
  await page.keyboard.press("Control+f");
  for (const [typed, hit] of [
    ['"Đi', "“Đi"],
    ['Đi đi,"', "Đi đi,”"],
  ]) {
    await find(page).fill(typed);
    await expect(count(page)).toContainText("1 / 1");
    await expect(writing(page).locator(".find-current")).toHaveText(hit);
  }
});
