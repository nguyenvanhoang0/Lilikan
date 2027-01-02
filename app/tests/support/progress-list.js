// Ba danh sách của trang Tiến độ nằm trong khung «Danh sách và trang đọc»: hàng chỉ để chọn, nút và ⋯ ở trang đọc
// (phiếu P-F57).
import { expect } from "@playwright/test";

const list = (page) => page.locator("[data-list-reader]");

export const rows = (page) => list(page).getByRole("option");

// Hàng tách số và tên Chương, nên «Chương 12 · Cầu Bến Gió» tìm theo phần tên.
export const row = (page, name) =>
  rows(page).filter({
    hasText:
      typeof name === "string" ? name.replace(/^Chương \d+ · /, "") : name,
  });

// Lựa chọn của ô chọn đang mở; hàng của danh sách cũng mang vai `option`.
export const choices = (page, name) =>
  page
    .locator("[role=option]:not([data-item])")
    .and(page.getByRole("option", name === undefined ? {} : { name }));

export const reader = (page) => page.locator("[data-list-reader-page]");

// Chọn một hàng; trả về trang đọc của nó.
export async function pick(page, target) {
  const item = typeof target === "string" ? row(page, target).first() : target;
  const name = await item.locator(".name").innerText();
  await item.click();
  await expect(reader(page).getByRole("heading", { level: 3 })).toContainText(
    name,
  );
  return reader(page);
}

// Các nhóm theo thứ tự trên màn: tên, số ghi ở đầu nhóm.
export const groupHeads = (page) =>
  list(page)
    .locator("[data-group]")
    .evaluateAll((heads) =>
      heads.map((head) => [
        head.querySelector("span").textContent,
        Number(head.querySelector("small").textContent),
      ]),
    );
