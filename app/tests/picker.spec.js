// nhóm: ui
import { expect, test } from "@playwright/test";

function picker(page, example) {
  const trigger = page
    .locator(`[data-picker-example="${example}"]`)
    .locator("button[aria-controls]");
  const panel = page.locator(".floating:popover-open");
  return {
    trigger,
    panel,
    filter: panel.locator("input"),
    option: (name) => panel.getByRole("option", { name }),
    open: () => trigger.click(),
  };
}

test.beforeEach(async ({ page }) => {
  await page.goto("/#/catalog");
});

test("exposes only the currently open picker to assistive technology", async ({
  page,
}) => {
  const openPanel = page.getByRole("dialog", { name: "Gắn với", exact: true });
  const otherPanel = page.getByRole("dialog", { name: "Chủ thể", exact: true });
  await expect(openPanel).toHaveCount(0);
  await expect(otherPanel).toHaveCount(0);

  const { trigger, open } = picker(page, "multiple");
  await open();
  await expect(openPanel).toBeVisible();
  await expect(otherPanel).toHaveCount(0);
  await trigger.click();
  await expect(openPanel).toHaveCount(0);
  await expect(trigger).toBeFocused();
});

test("summarizes empty, one, two, three and five selections", async ({
  page,
}) => {
  const single = picker(page, "single");
  await expect(single.trigger).toHaveText("Chủ thể: Chọn hồ sơ…");
  await single.open();
  await single.option(/Ông Sáu/).click();
  await expect(single.trigger).toHaveText("Chủ thể: Ông Sáu");
  await expect(single.panel).toHaveCount(0);

  const multiple = picker(page, "multiple");
  await expect(multiple.trigger).toHaveText("Gắn với: Chưa chọn hồ sơ");
  await multiple.open();
  await multiple.option(/Ông Sáu/).click();
  await expect(multiple.trigger).toHaveText("Gắn với: Ông Sáu");
  await multiple.option(/Bến Gò/).click();
  await expect(multiple.trigger).toHaveText("Gắn với: Ông Sáu, Bến Gò");
  await multiple.option(/Ân/).click();
  await expect(multiple.trigger).toHaveText("Gắn với: Ông Sáu, Bến Gò + 1");
  await multiple.option(/Đoạn/).click();
  await multiple.option(/Chương/).click();
  await expect(multiple.trigger).toHaveText("Gắn với: Ông Sáu, Bến Gò + 3");
});

test("always filters names without case or accents and updates the visible groups", async ({
  page,
}) => {
  const { open, filter, panel } = picker(page, "single");
  await open();
  await expect(filter).toHaveAttribute("type", "search");
  await expect(filter).toHaveAttribute("placeholder", "Gõ tên để lọc");
  await expect(panel.getByText("Nhân vật · 3")).toBeVisible();
  await expect(panel.getByText("Địa điểm · 2")).toBeVisible();

  await filter.fill("chuong");
  await expect(panel.getByRole("option")).toHaveText([/Chương/]);
  await expect(panel.getByText("Địa điểm · 1")).toBeVisible();
  await expect(panel.getByText(/Nhân vật ·/)).toHaveCount(0);
  await filter.fill("D");
  await expect(panel.getByRole("option")).toHaveText([/Đoạn/]);
  await expect(panel.getByText("Nhân vật · 1")).toBeVisible();
  await expect(panel.getByRole("listbox", { name: "Địa điểm" })).toHaveCount(0);

  await filter.fill(" qxyz ");
  await expect(panel.getByRole("listbox")).toHaveCount(0);
  await expect(
    panel.getByText("Không có tên nào khớp “ qxyz ”."),
  ).toBeVisible();
  await filter.clear();
  await expect(panel.getByRole("option")).toHaveCount(5);
});

test("sorts by numeric count, then Vietnamese names, within each group", async ({
  page,
}) => {
  const { open, panel } = picker(page, "single");
  await open();
  await expect(panel.getByRole("option")).toHaveText([
    /Ông Sáu.*12 lượt/,
    /Ân.*2 lượt/,
    /Đoạn.*2 lượt/,
    /Bến Gò.*8 lượt/,
    /Chương.*0 lượt/,
  ]);
});

test("keeps multiple selections through filtering, toggles and clears the full selection", async ({
  page,
}) => {
  const { open, filter, panel, option, trigger } = picker(page, "multiple");
  await open();
  await expect(panel.getByText("Chưa chọn", { exact: true })).toBeVisible();
  await option(/Ông Sáu/).click();
  await expect(panel).toBeVisible();
  await expect(option(/Ông Sáu/)).toHaveAttribute("aria-selected", "true");
  await filter.fill("chuong");
  await option(/Chương/).click();
  await expect(panel.getByText("Đã chọn 2")).toBeVisible();
  await option(/Chương/).click();
  await expect(panel.getByText("Đã chọn 1")).toBeVisible();
  await panel.getByRole("button", { name: "Bỏ chọn" }).click();
  await expect(panel.getByText("Chưa chọn", { exact: true })).toBeVisible();
  await expect(trigger).toHaveText("Gắn với: Chưa chọn hồ sơ");
  await filter.clear();
  await expect(
    panel.locator('[role="option"][aria-selected="true"]'),
  ).toHaveCount(0);
});

test("moves keyboard focus across groups and returns focus to the trigger on Escape", async ({
  page,
}) => {
  const { trigger, panel, filter, option } = picker(page, "multiple");
  await trigger.focus();
  await page.keyboard.press("ArrowDown");
  await expect(filter).toBeFocused();
  await page.keyboard.press("ArrowDown");
  await expect(option(/Ông Sáu/)).toBeFocused();
  await page.keyboard.press("ArrowDown");
  await expect(option(/Ân/)).toBeFocused();
  await page.keyboard.press("ArrowDown");
  await expect(option(/Đoạn/)).toBeFocused();
  await page.keyboard.press("ArrowDown");
  await expect(option(/Bến Gò/)).toBeFocused();
  await page.keyboard.press("ArrowUp");
  await expect(option(/Đoạn/)).toBeFocused();
  await page.keyboard.press("Home");
  await expect(option(/Ông Sáu/)).toBeFocused();
  await page.keyboard.press("Space");
  await expect(option(/Ông Sáu/)).toHaveAttribute("aria-selected", "true");
  await page.keyboard.press("End");
  await expect(option(/Chương/)).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(option(/Chương/)).toHaveAttribute("aria-selected", "true");
  await page.keyboard.press("ArrowUp");
  await page.keyboard.press("Escape");
  await expect(panel).toHaveCount(0);
  await expect(trigger).toBeFocused();
  await expect(trigger).toHaveText("Gắn với: Ông Sáu, Chương");
});

test("dismisses the picker when Shift+Tab moves from its opener to another control", async ({
  page,
}) => {
  const multiple = picker(page, "multiple");
  const single = picker(page, "single");
  await multiple.trigger.focus();
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("ArrowDown");
  await expect(multiple.option(/Ông Sáu/)).toBeFocused();
  await page.keyboard.press("Space");
  await page.keyboard.press("ArrowUp");
  await expect(multiple.filter).toBeFocused();

  await page.keyboard.press("Shift+Tab");
  await expect(multiple.trigger).toBeFocused();
  await expect(multiple.trigger).toHaveAttribute("aria-expanded", "true");
  await page.keyboard.press("Shift+Tab");
  await expect(single.trigger).toBeFocused();
  await expect(multiple.trigger).toHaveAttribute("aria-expanded", "false");
  await expect(multiple.panel).toHaveCount(0);
  await page.keyboard.press("Escape");
  await expect(single.trigger).toBeFocused();
  await expect(multiple.trigger).toHaveText("Gắn với: Ông Sáu");

  await page.keyboard.press("ArrowDown");
  await expect(single.filter).toBeFocused();
  await expect(single.panel).toHaveCount(1);
  await page.keyboard.press("Escape");
  await expect(single.trigger).toBeFocused();
  await expect(single.panel).toHaveCount(0);
  await expect(multiple.trigger).toHaveText("Gắn với: Ông Sáu");
});

test("keeps focus moves inside the picker and dismisses on forward Tab or Escape from the opener", async ({
  page,
}) => {
  const { trigger, open, panel, filter } = picker(page, "multiple");
  const next = picker(page, "empty").trigger;
  const clear = panel.getByRole("button", { name: "Bỏ chọn" });

  await open();
  await expect(filter).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(clear).toBeFocused();
  await page.keyboard.press("Shift+Tab");
  await expect(filter).toBeFocused();
  await page.keyboard.press("Shift+Tab");
  await expect(trigger).toBeFocused();
  await expect(trigger).toHaveAttribute("aria-expanded", "true");
  await page.keyboard.press("Escape");
  await expect(panel).toHaveCount(0);
  await expect(trigger).toBeFocused();

  await page.keyboard.press("ArrowDown");
  await expect(filter).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(clear).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(next).toBeFocused();
  await expect(panel).toHaveCount(0);
  await expect(trigger).toHaveText("Gắn với: Chưa chọn hồ sơ");
});

// Hồi quy, xanh trên Dropdown cũ: phím chốt tổ hợp không chọn hàng.
test("does not select while IME commits Enter in the search field", async ({
  page,
}) => {
  const { open, filter, option, panel, trigger } = picker(page, "scroll");
  await open();
  await expect(filter).toBeFocused();
  await filter.fill("Chương 20");
  await expect(option(/Chương 20/)).toBeVisible();
  await filter.dispatchEvent("keydown", { key: "Enter", isComposing: true });
  await filter.dispatchEvent("keydown", { key: "Enter", keyCode: 229 });
  await expect(panel).toBeVisible();
  await expect(option(/Chương 20/)).toHaveAttribute("aria-selected", "false");
  await filter.press("Enter");
  await expect(panel).toHaveCount(0);
  await expect(trigger).toHaveText("Chương: Chương 20");
});

test("labels each listbox and selected option for assistive technology", async ({
  page,
}) => {
  const single = picker(page, "single");
  await single.open();
  const dialog = page.getByRole("dialog", { name: "Chủ thể", exact: true });
  await expect(single.trigger).toHaveAttribute("aria-haspopup", "dialog");
  await expect(single.trigger).toHaveAttribute("aria-expanded", "true");
  await expect(single.trigger).toHaveAttribute(
    "aria-controls",
    await dialog.getAttribute("id"),
  );
  await expect(
    dialog.getByRole("listbox", { name: "Nhân vật" }),
  ).toHaveAttribute("aria-multiselectable", "false");
  await single.filter.press("Escape");
  const multiple = picker(page, "multiple");
  await multiple.open();
  const places = multiple.panel.getByRole("listbox", { name: "Địa điểm" });
  await expect(places).toHaveAttribute("aria-multiselectable", "true");
  await expect(places.getByRole("option", { name: /Bến Gò/ })).toHaveAttribute(
    "aria-selected",
    "false",
  );
  await multiple.option(/Bến Gò/).click();
  await expect(places.getByRole("option", { name: /Bến Gò/ })).toHaveAttribute(
    "aria-selected",
    "true",
  );
});

test("renders circular radios and rounded square checkboxes", async ({
  page,
}) => {
  const single = picker(page, "single");
  await single.open();
  await expect(single.option(/Ông Sáu/).locator(".mark")).toHaveCSS(
    "border-radius",
    "50%",
  );
  await single.filter.press("Escape");

  const multiple = picker(page, "multiple");
  await multiple.open();
  const option = multiple.option(/Ông Sáu/);
  const mark = option.locator(".mark");
  await expect(mark).toHaveCSS("border-radius", "5px");
  await option.click();
  await expect(mark).toHaveText("✓");
});

test("caps the trigger at 320 px and truncates a long name without covering the chevron", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1440, height: 1200 });
  const { trigger } = picker(page, "scroll");
  const box = await trigger.boundingBox();
  expect(box.width).toBe(320);
  const value = trigger.locator(".value");
  expect(
    await value.evaluate((node) => node.scrollWidth > node.clientWidth),
  ).toBe(true);
  const chevron = await trigger.locator(".chevron").boundingBox();
  const label = await value.boundingBox();
  expect(label.x + label.width).toBeLessThan(chevron.x);
  await expect(trigger).toHaveAttribute(
    "aria-label",
    /Chuyến trở về qua miền đồng cỏ/,
  );
});

test("measures a 340 px menu capped at 380 px and scrolls to row forty", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1280, height: 1200 });
  const { trigger, open, panel, filter, option } = picker(page, "scroll");
  await trigger.evaluate((node) => node.scrollIntoView({ block: "center" }));
  await open();
  await expect(panel.getByRole("option")).toHaveCount(40);
  const box = await panel.boundingBox();
  expect(box.width).toBe(340);
  expect(box.height).toBe(380);
  await expect(panel).toHaveCSS("padding", "6px");
  const firstRow = await panel.getByRole("option").nth(0).boundingBox();
  const secondRow = await panel.getByRole("option").nth(1).boundingBox();
  expect(secondRow.y - (firstRow.y + firstRow.height)).toBeCloseTo(1);
  expect(await panel.evaluate((node) => node.scrollHeight)).toBeGreaterThan(
    box.height,
  );
  await filter.press("ArrowDown");
  await page.keyboard.press("End");
  const last = option(/Chương 40/);
  await expect(last).toBeFocused();
  await expect(last).toBeInViewport();
  const finalRow = await last.boundingBox();
  expect(finalRow.y + finalRow.height).toBeLessThanOrEqual(box.y + box.height);
});

test("keeps the menu anchored above the trigger as the filter resizes it", async ({
  page,
}) => {
  const errors = [];
  page.on("pageerror", (error) => errors.push(error.message));
  await page.setViewportSize({ width: 1000, height: 550 });
  const { trigger, open, panel, filter } = picker(page, "scroll");
  await trigger.evaluate((node) => node.scrollIntoView({ block: "end" }));
  await open();
  await expect(panel).toHaveAttribute("data-side", "above");

  for (const [query, count] of [
    ["Chương 40", 1],
    ["", 40],
    ["Chương 20", 1],
  ]) {
    await filter.fill(query);
    await expect(panel.getByRole("option")).toHaveCount(count);
    await expect
      .poll(async () => {
        const menu = await panel.boundingBox();
        const anchor = await trigger.boundingBox();
        return anchor.y - menu.y - menu.height;
      })
      .toBe(4);
  }

  expect(errors).toEqual([]);
});

test("fits the menu inside a narrow window without overlapping the trigger or row columns", async ({
  page,
}) => {
  const viewport = { width: 300, height: 620 };
  await page.setViewportSize(viewport);
  const { trigger, open, panel, filter, option } = picker(page, "multiple");
  await open();
  const menu = await panel.boundingBox();
  const anchor = await trigger.boundingBox();
  expect(menu.x).toBeGreaterThan(0);
  expect(menu.x + menu.width).toBeLessThan(viewport.width);
  expect(menu.y).toBeGreaterThan(0);
  expect(menu.y + menu.height).toBeLessThan(viewport.height);
  const gap = Math.max(
    menu.y - anchor.y - anchor.height,
    anchor.y - menu.y - menu.height,
  );
  expect(gap).toBe(4);
  expect(await panel.evaluate((node) => node.scrollWidth)).toBeLessThanOrEqual(
    menu.width,
  );
  const search = await filter.boundingBox();
  const heading = await panel.getByText("Nhân vật · 3").boundingBox();
  expect(search.y + search.height).toBeLessThanOrEqual(heading.y);
  const row = option(/Ông Sáu/);
  const boxes = [];
  for (const name of ["mark", "swatch", "text", "count"]) {
    boxes.push(await row.locator(`.${name}`).boundingBox());
  }
  for (let i = 1; i < boxes.length; i += 1) {
    expect(boxes[i - 1].x + boxes[i - 1].width).toBeLessThanOrEqual(boxes[i].x);
  }
  const lastRow = await option(/Chương/).boundingBox();
  const footer = await panel
    .getByRole("button", { name: "Bỏ chọn" })
    .boundingBox();
  expect(lastRow.y + lastRow.height).toBeLessThanOrEqual(footer.y);
});

const appearances = [
  { theme: "sys", colorScheme: "light" },
  { theme: "sys", colorScheme: "dark" },
  { theme: "sang", colorScheme: "dark" },
  { theme: "giay_am", colorScheme: "light" },
  { theme: "nga", colorScheme: "light" },
  { theme: "dong_co", colorScheme: "light" },
  { theme: "dark", colorScheme: "light" },
  { theme: "sys", colorScheme: "light", forcedColors: "active" },
];

for (const { theme, colorScheme, forcedColors } of appearances) {
  test(
    `keeps row height and readable labels in ${theme}/${colorScheme}${forcedColors ? "/contrast" : ""}`,
    { tag: theme === "sang" || forcedColors ? [] : "@lap" },
    async ({ page }) => {
      await page.emulateMedia({
        colorScheme,
        forcedColors: forcedColors ?? "none",
      });
      // Sau P-B38 chủ đề là combobox nhiều mục; đặt thẳng thuộc tính chủ đề như ca tương phản của catalog.
      // App áp chủ đề đã lưu sau khi trang hiện; đặt trước lúc đó thì bị ghi đè và ca đo chủ đề mặc định (P-E70).
      await expect(picker(page, "multiple").trigger).toBeVisible();
      await page.evaluate((chuDe) => {
        document.documentElement.dataset.chuDe = chuDe;
      }, theme);
      const { open, option } = picker(page, "multiple");
      await open();
      const row = option(/Ông Sáu/);
      const box = await row.boundingBox();
      expect(box.height).toBeGreaterThanOrEqual(36);
      await expect(row.getByText("Người giữ bến")).toBeVisible();
      await expect(row.getByText("12 lượt")).toBeVisible();
      await row.click();
      await expect(row).toHaveAttribute("aria-selected", "true");
      const colors = await row.evaluate((node) => {
        const win = node.ownerDocument.defaultView;
        const foreground = win.getComputedStyle(
          node.querySelector(".description"),
        ).color;
        const background = win.getComputedStyle(node).backgroundColor;
        const luminance = (color) => {
          const [r, g, b] = color.match(/[\d.]+/g).map((value) => {
            const channel = Number(value) / 255;
            return channel <= 0.04045
              ? channel / 12.92
              : ((channel + 0.055) / 1.055) ** 2.4;
          });
          return 0.2126 * r + 0.7152 * g + 0.0722 * b;
        };
        const text = luminance(foreground);
        const paper = luminance(background);
        return (Math.max(text, paper) + 0.05) / (Math.min(text, paper) + 0.05);
      });
      await expect(page.locator("html")).toHaveAttribute("data-chu-de", theme);
      expect(colors).toBeGreaterThanOrEqual(4.5);
    },
  );
}

test("uses Picker for groups or nine or more ungrouped multiple choices", async ({
  page,
}) => {
  const result = await page.evaluate(async () => {
    const { usesDropdown, usesPicker, FILTER_MIN_OPTIONS } =
      await import("/src/lib/ui/overlay/choice.ts");
    return {
      dropdown: [usesDropdown(3), usesDropdown(4), usesDropdown(8)],
      filter: FILTER_MIN_OPTIONS,
      picker: [
        usesPicker({ optionCount: 9, multiple: false, grouped: false }),
        usesPicker({ optionCount: 0, multiple: false, grouped: true }),
        usesPicker({ optionCount: 8, multiple: true, grouped: false }),
        usesPicker({ optionCount: 9, multiple: true, grouped: false }),
        usesPicker({ optionCount: 1, multiple: true, grouped: true }),
      ],
    };
  });
  expect(result).toEqual({
    dropdown: [false, true, true],
    filter: 8,
    picker: [false, true, false, true, true],
  });
});

// Phiếu P-E17, dòng 37 sổ nợ hình: viền điều khiển của Picker theo từng chủ đề, 3 : 1 với nền quanh nó.
const CONTROL_LINES = [
  ["sys", "rgb(119, 133, 125)"],
  ["sang", "rgb(119, 133, 125)"],
  ["giay_am", "rgb(122, 130, 116)"],
  ["nga", "rgb(122, 136, 125)"],
  ["dong_co", "rgb(118, 133, 123)"],
  ["dark", "rgb(140, 156, 146)"],
];

for (const [theme, line] of CONTROL_LINES)
  test(
    `draws the trigger, menu, filter and empty mark with the control line in ${theme}`,
    { tag: theme === "sang" ? [] : "@lap" },
    async ({ page }) => {
      const { trigger, panel, filter, option, open } = picker(page, "multiple");
      // Ứng dụng áp chủ đề đã lưu lúc dựng trang, nên chờ trang hiện rồi mới đổi.
      await expect(trigger).toBeVisible();
      await page.evaluate((chuDe) => {
        document.documentElement.dataset.chuDe = chuDe;
      }, theme);
      await expect(trigger).toHaveCSS("border-top-color", line);
      await open();
      await expect(panel).toHaveCSS("border-top-color", line);
      await expect(filter).toHaveCSS("border-top-color", line);
      const mark = option(/Ông Sáu/).locator(".mark");
      await expect(mark).toHaveCSS("border-top-color", line);
      const ratio = await mark.evaluate((node) => {
        const luminance = (color) => {
          const [r, g, b] = color.match(/[\d.]+/g).map((value) => {
            const channel = Number(value) / 255;
            return channel <= 0.04045
              ? channel / 12.92
              : ((channel + 0.055) / 1.055) ** 2.4;
          });
          return 0.2126 * r + 0.7152 * g + 0.0722 * b;
        };
        const border = luminance(getComputedStyle(node).borderTopColor);
        const paper = luminance(
          getComputedStyle(node.closest("[data-picker-panel]")).backgroundColor,
        );
        return (
          (Math.max(border, paper) + 0.05) / (Math.min(border, paper) + 0.05)
        );
      });
      expect(ratio).toBeGreaterThanOrEqual(3);
      // Menu của thành phần khác giữ viền cũ.
      await page.keyboard.press("Escape");
      await page.getByRole("button", { name: "Thêm lệnh" }).click();
      await expect(page.locator(".floating:popover-open")).not.toHaveCSS(
        "border-top-color",
        line,
      );
    },
  );
