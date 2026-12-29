// Đo chỗ của thẻ việc nền so với vùng trang và thanh điều hướng (phiếu P-E17).
import { expect } from "@playwright/test";

/**
 * Đặt thanh điều hướng ở cạnh trái hoặc phải. Vỏ hôm nay luôn dựng thanh bên trái dù thành phần đã nhận vị trí,
 * nên cạnh phải được dựng bằng cách đổi thứ tự cột của vỏ.
 */
export async function placeRail(page, side) {
  await page.evaluate((position) => {
    const rail = document.querySelector("nav[data-position]");
    const shell = rail.closest(".shell");
    const right = position === "right";
    rail.dataset.position = position;
    rail.parentElement.style.order = right ? "2" : "";
    shell.querySelector("main").style.order = right ? "1" : "";
    shell.style.gridTemplateColumns = right
      ? `minmax(0, 1fr) ${rail.offsetWidth}px`
      : "";
  }, side);
}

/** Thẻ nằm trọn trong cửa sổ và vùng trang, không chạm thanh điều hướng ở cả hai cạnh. */
export async function expectClearOfRail(page, card) {
  for (const side of ["left", "right"]) {
    await placeRail(page, side);
    const rail = await page.locator("nav[data-position]").boundingBox();
    const main = await page.getByRole("main").boundingBox();
    const box = await card.boundingBox();
    const { width, height } = page.viewportSize();
    expect(rail.x === 0, side).toBe(side === "left");
    expect(box.x, side).toBeGreaterThanOrEqual(main.x);
    expect(box.x + box.width, side).toBeLessThanOrEqual(main.x + main.width);
    expect(
      box.x >= rail.x + rail.width || box.x + box.width <= rail.x,
      side,
    ).toBe(true);
    expect(box.width, side).toBeGreaterThan(width / 2);
    expect(box.y, side).toBeGreaterThanOrEqual(0);
    expect(box.y + box.height, side).toBeLessThanOrEqual(height);
  }
  await placeRail(page, "left");
}
