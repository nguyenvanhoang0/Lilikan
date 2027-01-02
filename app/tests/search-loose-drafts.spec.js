// Phiếu P-U04: mọi chỗ nêu Chương ghi số và tên như nút quay lại; từ nháp rời, nơi đã chọn được nhớ.
import { expect, test } from "@playwright/test";
import workspace from "../src/lib/samples/workspace.json" with { type: "json" };

const [CHAPTER, DRAFT] = workspace.docs;
const studio = ({ context_id, doc_id }) => `#/studio/${context_id}/${doc_id}`;
const UNTITLED = "Chương 8 · Chương chưa đặt tên";
const TITLED = "Chương 9 · Bến thứ 9";

const queryBox = (page) => page.getByRole("searchbox", { name: "Truy vấn" });
const list = (page) =>
  page.getByRole("region", { name: "Kết quả tìm", exact: true });
const rows = (page) => list(page).locator("[data-search-result]");
const preview = (page) =>
  page.getByRole("region", { name: "Xem nhanh", exact: true });
const scopeBox = (page) =>
  page.getByRole("combobox", { name: "Trong", exact: true });
const button = (page, name) => page.getByRole("button", { name, exact: true });
const choose = (page, name) =>
  page.getByRole("radio", { name, exact: true }).check();

async function pickScope(page, name) {
  await scopeBox(page).click();
  await page
    .getByRole("listbox", { name: "Trong" })
    .getByRole("option", { name })
    .click();
}

async function toSearch(page) {
  await page.getByRole("link", { name: "Tìm kiếm", exact: true }).click();
  await expect(queryBox(page)).toBeFocused();
}

async function write(page, doc) {
  await page.goto(`/${studio(doc)}`);
  await expect(page.locator(".tiptap")).toBeVisible();
}

test("case 6: result rows and the preview give the number and the name of a chapter", async ({
  page,
}) => {
  await page.goto("/#/search");
  await queryBox(page).fill("ông Sáu");
  for (const name of [UNTITLED, TITLED]) {
    const row = rows(page).filter({ hasText: name });
    await expect(row.locator("strong")).toHaveText(name);
    await row.click();
    await expect(preview(page).getByRole("heading")).toHaveText(name);
  }
  await choose(page, "Nâng cao");
  await choose(page, "Đoạn");
  await expect(
    rows(page).filter({ hasText: UNTITLED }).first().locator("strong"),
  ).toHaveText(UNTITLED);
  await choose(page, "Quyển");
  await rows(page).filter({ hasText: "Quyển 2" }).first().click();
  await expect(
    list(page).locator("[data-search-excerpts]").getByText(UNTITLED),
  ).toBeVisible();
});

test("case 6: the density strip names the viewed and the hovered chapter", async ({
  page,
}) => {
  await page.goto("/#/search");
  await queryBox(page).fill("ông Sáu");
  await choose(page, "Nâng cao");
  const density = page.locator("[data-search-density]");
  const line = density.locator(".viewed");
  await rows(page).filter({ hasText: UNTITLED }).click();
  await expect(line).toHaveText(`Đang xem: ${UNTITLED}`);
  await expect(density.getByRole("slider")).toHaveAttribute(
    "aria-valuetext",
    `${UNTITLED} · 2 đoạn`,
  );
  const bar = density.locator(".density-bar").nth(2);
  await expect(bar).toHaveAttribute("title", `${TITLED} · 2 đoạn`);
  await bar.hover();
  await expect(line).toHaveText(`${TITLED} · 2 đoạn`);
  // Chương không khớp cũng có tên ở chú giải.
  await expect(density.locator(".density-bar.unmatched")).toHaveAttribute(
    "title",
    "Chương 27 · Bến thứ 27 · 0 đoạn",
  );
});

test("case 6: a chapter matched by its name is numbered too", async ({
  page,
}) => {
  await page.goto("/?search_size=titles#/search");
  await queryBox(page).fill("Hạnh");
  await expect(rows(page).first()).toContainText("Khớp tên Chương");
  await expect(rows(page).first().locator("strong")).toHaveText(
    "Chương 1 · Hạnh qua bến 1",
  );
});

test("case 6: «Chỉ Chương này» reads like the way back to the chapter", async ({
  page,
}) => {
  await write(page, CHAPTER);
  await toSearch(page);
  await queryBox(page).fill("ông Sáu");
  await pickScope(page, /Chỉ Chương này/);
  await expect(scopeBox(page)).toHaveText("Chương 7 · Cầu Bến Gió");
  await expect(
    page.getByText("Chương 7 · Cầu Bến Gió · bản chính hiện tại"),
  ).toBeVisible();
});

test("case 7: the library chosen from a loose draft stays until another choice", async ({
  page,
}) => {
  await write(page, DRAFT);
  await toSearch(page);
  await expect(scopeBox(page)).toHaveText("Nháp");
  await pickScope(page, /^Thư viện ·/);
  for (const comeBack of [
    () => toSearch(page),
    () => page.keyboard.press("Control+Shift+f"),
  ]) {
    await queryBox(page).press("Escape");
    await expect(page.locator(".tiptap")).toBeFocused();
    await comeBack();
    await expect(scopeBox(page)).toHaveText("Thư viện · Bản thảo độc lập");
  }
  await pickScope(page, /^Nháp$/);
  await queryBox(page).press("Escape");
  await expect(page.locator(".tiptap")).toBeFocused();
  await toSearch(page);
  await expect(scopeBox(page)).toHaveText("Nháp");
  // Mở lại app thì quên: về nháp đang mở.
  await pickScope(page, /^Thư viện ·/);
  await write(page, DRAFT);
  await page.reload();
  await expect(page.locator(".tiptap")).toBeVisible();
  await toSearch(page);
  await expect(scopeBox(page)).toHaveText("Nháp");
});

test("case 8: nothing found in a loose draft offers every loose draft, not a story", async ({
  page,
}) => {
  await write(page, DRAFT);
  await toSearch(page);
  await queryBox(page).fill("không hề có chữ này");
  const wider = button(page, "Tìm trong mọi bản thảo độc lập");
  await expect(wider).toBeVisible();
  await expect(button(page, "Tìm trong cả Truyện")).toHaveCount(0);
  await wider.focus();
  await page.keyboard.press("Enter");
  await expect(scopeBox(page)).toHaveText("Thư viện · Bản thảo độc lập");
  // Nút vừa bấm đã mất nên con trỏ về ô tìm; ở Thư viện thì không mời nữa.
  await expect(queryBox(page)).toBeFocused();
  await expect(wider).toHaveCount(0);
  await expect(page.getByText(/^\s*Không có đoạn hay hồ sơ/)).toBeVisible();
  await pickScope(page, /^Truyện · Mùa gió chướng/);
  await expect(page.getByText(/^\s*Không có đoạn hay hồ sơ/)).toBeVisible();
  await expect(wider).toHaveCount(0);
});
