// nhóm: ui, settings
import { expect, test } from "@playwright/test";
import { contrast } from "./support/contrast.js";
import { installSampleHook } from "./support/sample-ipc.js";

// Công tắc, dải báo, hộp đổi tên… của phiếu P-F42, đo ngay trên màn dùng chúng. Phần đo ở trang catalog:
// `shared-controls.spec.js`.
const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
// Truyện mới có một Chương, con trỏ ở vùng viết.
async function newChapter(page) {
  await page.goto("/");
  await button(page, "+ Tạo Truyện").click();
  await button(page, "Chương mới").click();
  await expect(page.getByRole("textbox", { name: "Vùng viết" })).toBeFocused();
}
const dialog = (page) => page.getByRole("dialog");
const rgb = (color) => color.match(/[\d.]+/g).map(Number);
const styles = (locator, names, pseudo) =>
  locator.evaluate(
    (node, [list, part]) =>
      list.map((name) => getComputedStyle(node, part).getPropertyValue(name)),
    [names, pseudo],
  );
const style = async (locator, name, pseudo) =>
  (await styles(locator, [name], pseudo))[0];
// Giá trị mà trình duyệt gán cho một màu hệ thống hay một token.
const systemColor = (page, color) =>
  page.evaluate((value) => {
    const probe = document.body.appendChild(document.createElement("i"));
    probe.style.forcedColorAdjust = "none";
    probe.style.color = value;
    const { color: result } = getComputedStyle(probe);
    probe.remove();
    return result;
  }, color);

test.describe("forced colors", () => {
  test.beforeEach(({ page }) => page.emulateMedia({ forcedColors: "active" }));

  test("the open search result has a ring and a ready index a solid dot (2f2)", async ({
    page,
  }) => {
    await page.addInitScript(installSampleHook);
    await page.goto("/#/search");
    await page.getByRole("searchbox", { name: "Truy vấn" }).fill("ông Sáu");
    const rows = page.locator("[data-search-result]");
    const row = (pressed) =>
      page.locator(
        `[data-search-result][aria-pressed="${pressed}"], [data-search-result] [aria-pressed="${pressed}"]`,
      );
    await expect(rows.first()).toBeVisible();
    await row("false").first().click();
    // Con trỏ rời hàng để chỉ còn dấu của hàng đang chọn.
    await page.getByRole("searchbox", { name: "Truy vấn" }).focus();
    const highlight = await systemColor(page, "Highlight");
    expect(
      await styles(row("true").first(), ["outline-style", "outline-color"]),
    ).toEqual(["solid", highlight]);
    expect(await style(row("false").first(), "outline-style")).toBe("none");
    expect(await style(row("false").first(), "border-top-color")).toBe(
      await systemColor(page, "Canvas"),
    );
    const state = page.locator(".index-state");
    await expect(state).toHaveAttribute("data-state", "ready");
    expect(await style(state.locator("i"), "background-color")).toBe(
      await systemColor(page, "CanvasText"),
    );
  });

  test("an empty cover has an edge (2g)", async ({ page }) => {
    await newChapter(page);
    await page.goto("/#/");
    await page.locator("[data-story-id]").first().click();
    const cover = page.getByRole("button", { name: "Thêm ảnh bìa…" });
    await expect(cover).toBeVisible();
    expect(
      await styles(cover, ["border-top-style", "border-top-width"]),
    ).toEqual(["solid", "1px"]);
  });

  test("Bold shows on and off, and the edit dot is not white on white (2h, 2i)", async ({
    page,
  }) => {
    await newChapter(page);
    const bold = page
      .getByRole("toolbar", { name: "Thanh định dạng" })
      .getByRole("button", { name: "Đậm" });
    await expect(bold).toHaveAttribute("aria-pressed", "false");
    const off = await style(bold, "background-color");
    await page.keyboard.press("Control+b");
    await expect(bold).toHaveAttribute("aria-pressed", "true");
    expect(await styles(bold, ["background-color", "color"])).toEqual([
      await systemColor(page, "Highlight"),
      await systemColor(page, "HighlightText"),
    ]);
    expect(await style(bold, "background-color")).not.toBe(off);
    // Thanh nổi trên vùng chọn cũng vậy.
    await page.keyboard.insertText("Gió chướng về sớm.");
    await page.keyboard.press("Shift+Home");
    const floating = page
      .locator("[data-selection-bar]")
      .getByRole("button", { name: "Đậm" });
    await expect(floating).toHaveAttribute("aria-pressed", "true");
    expect(await styles(floating, ["background-color", "color"])).toEqual([
      await systemColor(page, "Highlight"),
      await systemColor(page, "HighlightText"),
    ]);
    await page.goto("/#/p/studio");
    const dot = page.locator("[data-tab-strip] .dot, [data-cell] .dot").first();
    await expect(dot).toBeVisible();
    expect(await style(dot, "background-color")).toBe(
      await systemColor(page, "CanvasText"),
    );
  });

  test("the open settings group has a bar and answers hover (2k)", async ({
    page,
  }) => {
    await page.goto("/#/p/settings-general");
    const groups = page.locator("[data-settings-general] nav .group");
    const open = groups.and(page.locator('[aria-current="page"]'));
    expect(
      await styles(open, ["border-left-width", "border-left-color"]),
    ).toEqual(["3px", await systemColor(page, "Highlight")]);
    const other = groups.and(page.locator(":not([aria-current])")).first();
    expect(await style(other, "border-left-width")).not.toBe("3px");
    expect(await style(other, "outline-style")).toBe("none");
    await other.hover();
    expect(await style(other, "outline-style")).toBe("solid");
  });

  test("a running job keeps its moving bar (2l)", async ({ page }) => {
    await page.goto("/#/catalog");
    const bar = page
      .locator('[data-catalog-entry="BackgroundJob"] .progress span')
      .first();
    await expect(bar).toBeAttached();
    expect(await style(bar, "background-color")).toBe(
      await systemColor(page, "Highlight"),
    );
  });

  test("card colors keep their paint and the chosen one a ring (3)", async ({
    page,
  }) => {
    await page.goto("/#/p/settings-writing");
    await button(page, "Thêm mục").click();
    const swatches = dialog(page).locator(".swatches label");
    await expect(swatches).toHaveCount(6);
    const paints = await swatches.evaluateAll((nodes) =>
      nodes.map((node) => getComputedStyle(node).backgroundColor),
    );
    expect(new Set(paints).size).toBe(6);
    const rings = await swatches.evaluateAll((nodes) =>
      nodes.map((node) => [
        node.querySelector("input").checked,
        getComputedStyle(node).outlineStyle,
      ]),
    );
    expect(rings.filter(([checked]) => checked)).toHaveLength(1);
    for (const [checked, ring] of rings)
      expect(ring).toBe(checked ? "solid" : "none");
  });
});

test("a hidden frame's child tab alone is underlined in forced colors (2i)", async ({
  page,
}) => {
  await page.emulateMedia({ forcedColors: "active" });
  await page.setViewportSize({ width: 1400, height: 800 });
  await page.goto("/#/p/studio");
  await page.getByRole("button", { name: /^Bố cục của tab/ }).click();
  await page.getByRole("menuitemradio", { name: "Hai cột" }).click();
  await page
    .getByRole("button", { name: /^Mở Chương 11/ })
    .first()
    .click();
  await page.setViewportSize({ width: 1000, height: 800 });
  const children = page
    .getByRole("tablist", { name: "Tab con của khung cuối" })
    .getByRole("tab");
  await expect(children).toHaveCount(2);
  const lines = await children.evaluateAll((nodes) =>
    nodes.map((node) => [
      node.getAttribute("aria-selected"),
      getComputedStyle(node).borderBottomColor,
    ]),
  );
  const open = lines.find(([selected]) => selected === "true")[1];
  const other = lines.find(([selected]) => selected !== "true")[1];
  expect(other).not.toBe(open);
});

test("the chosen place to attach has a ring and a tick (2e)", async ({
  page,
}) => {
  await page.goto("/#/p/ideas-sample");
  await button(page, "Mở ý").first().click();
  await button(page, "Gắn nơi dùng…").click();
  const option = dialog(page).getByRole("option").first();
  await option.click();
  await expect(option).toHaveAttribute("aria-selected", "true");
  expect(await style(option, "box-shadow")).not.toBe("none");
  expect(await style(option, "border-bottom-width", "::after")).toBe("2px");
  await expect(
    dialog(page).locator('[role="option"][aria-selected="true"]'),
  ).toHaveCount(1);
});

test("an unchosen card has a visible circle in every theme (4c)", async ({
  page,
}) => {
  await page.goto("/#/catalog");
  const marks = page.locator(
    '[data-catalog-entry="SelectionCards"] .card:not(.selected) .mark',
  );
  await expect(marks.first()).toBeVisible();
  for (const theme of ["sang", "giay_am", "nga", "dong_co", "dark"]) {
    await page.evaluate(
      (next) => document.documentElement.setAttribute("data-chu-de", next),
      theme,
    );
    const paper = rgb(await systemColor(page, "var(--color-paper)"));
    expect(
      contrast(await style(marks.first(), "border-top-color"), paper),
      theme,
    ).toBeGreaterThanOrEqual(3);
  }
});

test("a read-only band is a warning, not an error (5)", async ({ page }) => {
  await newChapter(page);
  await page.goto(`/?vault=read-only${new URL(page.url()).hash}`);
  const band = page.getByRole("status").filter({
    hasText: "Kho đang mở chỉ đọc",
  });
  await expect(band).toBeVisible();
  expect(await style(band, "background-color")).toBe(
    await systemColor(page, "var(--color-warning-bg)"),
  );
  expect(await systemColor(page, "var(--color-warning-bg)")).not.toBe(
    await systemColor(page, "var(--color-error-bg)"),
  );
});

test("an error inside the page casts no shadow (5b)", async ({ page }) => {
  await page.goto("/#/catalog");
  const errors = page.locator(
    '[data-catalog-entry="ErrorState"] [data-presentation="toast"]',
  );
  await expect(errors.first()).toBeVisible();
  const shadows = await errors.evaluateAll((nodes) =>
    nodes.flatMap((node) =>
      [node, ...node.querySelectorAll("*")].map(
        (part) => getComputedStyle(part).boxShadow,
      ),
    ),
  );
  expect(new Set(shadows)).toEqual(new Set(["none"]));
});

test("renaming starts with the old name selected (6b)", async ({ page }) => {
  await page.goto("/#/p/journey-sample");
  await page.getByRole("tab", { name: "Cột mốc", exact: true }).click();
  await button(page, "Tạo cột mốc…").click();
  await page.getByLabel("Tên cột mốc").fill("Xong Quyển 1");
  await button(page, "Lưu cột mốc").click();
  await page
    .getByRole("button", { name: /^Lệnh cho cột mốc/ })
    .first()
    .click();
  await page.getByRole("menuitem", { name: "Đổi tên…" }).click();
  const field = dialog(page).getByLabel("Tên");
  await expect(field).toBeFocused();
  const old = await field.inputValue();
  expect(
    await field.evaluate((node) => [node.selectionStart, node.selectionEnd]),
  ).toEqual([0, old.length]);
  // Gõ đè được ngay, không phải tự bôi.
  await page.keyboard.type("Xong nháp");
  await expect(field).toHaveValue("Xong nháp");
});

test("renaming an item of a writing list selects the old name, and going back does not (6b)", async ({
  page,
}) => {
  await page.goto("/#/p/settings-writing");
  const first = page
    .locator("[data-feature-frame]")
    .getByRole("listitem")
    .first();
  const old = await first.locator("b").innerText();
  await button(page, `Đổi tên hoặc màu của ${old}…`).click();
  const field = dialog(page).getByRole("textbox");
  await expect(field).toBeFocused();
  await expect(field).toHaveValue(old);
  const selection = () =>
    field.evaluate((node) => [node.selectionStart, node.selectionEnd]);
  expect(await selection()).toEqual([0, old.length]);
  await page.keyboard.type("Tên mới");
  await expect(field).toHaveValue("Tên mới");
  // Quay lại từ bước xem trước là gõ tiếp, không phải đổi tên từ đầu.
  await button(dialog(page), "Tiếp").click();
  await button(dialog(page), "Quay lại").click();
  await expect(field).toBeFocused();
  const [start, end] = await selection();
  expect(start).toBe(end);
});

for (const width of [1100, 1440])
  test(`the list of a picker in a dialog stays inside the dialog at ${width} px (6c)`, async ({
    page,
  }) => {
    await page.setViewportSize({ width, height: 800 });
    await page.goto("/#/p/ideas");
    await button(page, "Ghi ý").first().click();
    await dialog(page).getByRole("combobox", { name: "Nơi chứa" }).click();
    const list = page.locator(".floating:popover-open");
    await expect(list).toBeVisible();
    const outer = await dialog(page).boundingBox();
    const shown = await list.boundingBox();
    expect(shown.x).toBeGreaterThanOrEqual(outer.x);
    expect(shown.x + shown.width).toBeLessThanOrEqual(outer.x + outer.width);
    // Tên dài vẫn cắt bằng «…», không tạo thanh cuộn ngang.
    expect(
      await list.evaluate((node) => node.scrollWidth - node.clientWidth),
    ).toBe(0);
  });

test("a hidden item stays readable in every theme (7)", async ({ page }) => {
  await page.goto("/#/p/settings-writing");
  const first = page
    .locator("[data-feature-frame]")
    .getByRole("listitem")
    .first();
  const name = await first.locator("b").innerText();
  await button(page, `Ẩn ${name}…`).click();
  await dialog(page).getByRole("button").last().click();
  await expect(button(page, `Hiện lại ${name}`)).toBeVisible();
  const hidden = page
    .getByRole("listitem")
    .filter({ has: button(page, `Hiện lại ${name}`) });
  const title = hidden.locator("b");
  for (const theme of ["sang", "giay_am", "nga", "dong_co", "dark"]) {
    await page.evaluate(
      (next) => document.documentElement.setAttribute("data-chu-de", next),
      theme,
    );
    // Độ mờ của mọi khối cha cũng làm nhạt chữ.
    const opacity = await title.evaluate((node) => {
      let result = 1;
      for (let part = node; part; part = part.parentElement)
        result *= Number(getComputedStyle(part).opacity);
      return result;
    });
    expect(opacity).toBe(1);
    const paper = rgb(await systemColor(page, "var(--color-paper)"));
    expect(
      contrast(await style(title, "color"), paper),
      theme,
    ).toBeGreaterThanOrEqual(4.5);
  }
});

test("removing a relation asks with a red outlined button (P3-4)", async ({
  page,
}) => {
  await page.goto("/#/p/relations?id=00000000-0000-0000-0000-000000000021");
  await page.getByRole("button", { name: /^Gỡ: / }).first().click();
  const remove = dialog(page).locator("footer button").last();
  await expect(remove).toHaveText("Gỡ quan hệ");
  const red = await systemColor(page, "var(--color-error)");
  expect(
    await styles(remove, ["color", "border-top-color", "background-color"]),
  ).toEqual([red, red, "rgba(0, 0, 0, 0)"]);
});
