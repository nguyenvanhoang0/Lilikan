// nhóm: ui
import { expect, test } from "@playwright/test";
import { contrast } from "./support/contrast.js";

// Công tắc, ô nhập, danh sách chọn, nút của phiếu P-F42, đo trên trang catalog.
const THEMES = ["sang", "giay_am", "nga", "dong_co", "dark"];
const CARD_COLORS = ["green", "blue", "ochre", "brick", "purple", "default"];

const entry = (page, name) => page.locator(`[data-catalog-entry="${name}"]`);

async function openCatalog(page) {
  await page.goto("/#/catalog");
  await expect(entry(page, "Button")).toBeVisible();
}

const setTheme = (page, theme) =>
  page.evaluate(
    (next) => document.documentElement.setAttribute("data-chu-de", next),
    theme,
  );

const style = (locator, name, pseudo) =>
  locator.evaluate(
    (node, [property, part]) =>
      getComputedStyle(node, part).getPropertyValue(property),
    [name, pseudo],
  );

const rgb = (color) => color.match(/[\d.]+/g).map(Number);

test("a locked switch is half transparent (1)", async ({ page }) => {
  await openCatalog(page);
  const switches = entry(page, "Switch").getByRole("switch");
  const opacity = (index) =>
    style(switches.nth(index).locator(".track"), "opacity");
  expect(await opacity(1)).toBe("1");
  expect(await opacity(2)).toBe("0.5");
});

test("forced colors keep on and off switches apart (2)", async ({ page }) => {
  await page.emulateMedia({ forcedColors: "active" });
  await openCatalog(page);
  const switches = entry(page, "Switch").getByRole("switch");
  const paint = async (index) => {
    const control = switches.nth(index);
    return {
      track: await style(control.locator(".track"), "background-color"),
      thumb: await style(control.locator(".thumb"), "background-color"),
    };
  };
  const off = await paint(0);
  const on = await paint(1);
  expect(off.track).not.toBe(on.track);
  expect(off.thumb).not.toBe(off.track);
  expect(on.thumb).not.toBe(on.track);
});

test("forced colors draw the close mark of a dialog (2d)", async ({ page }) => {
  await page.emulateMedia({ forcedColors: "active" });
  await openCatalog(page);
  await entry(page, "Dialog").getByRole("button").first().click();
  const close = page.locator("dialog[open] .close");
  await expect(close).toBeVisible();
  const mark = await style(
    close.locator("span"),
    "background-color",
    "::before",
  );
  const paper = await style(page.locator("dialog[open]"), "background-color");
  expect(contrast(mark, rgb(paper))).toBeGreaterThanOrEqual(4.5);
});

test("forced colors tick only the chosen option (2e)", async ({ page }) => {
  await page.emulateMedia({ forcedColors: "active" });
  await openCatalog(page);
  await entry(page, "Dropdown").getByRole("combobox").first().click();
  const options = page.locator(".floating:popover-open [role=option]");
  await expect(options.first()).toBeVisible();
  const ticks = await options.evaluateAll((nodes) =>
    nodes.map((node) => [
      node.getAttribute("aria-selected"),
      getComputedStyle(node.querySelector(".check")).visibility,
    ]),
  );
  for (const [selected, visibility] of ticks)
    expect(visibility).toBe(selected === "true" ? "visible" : "hidden");
  await page.keyboard.press("ArrowDown");
  const active = page.locator('[role="option"][data-overlay-active]');
  expect(await style(active, "outline-style")).toBe("solid");
});

test("forced colors gray out a button at its limit (2f)", async ({ page }) => {
  await page.emulateMedia({ forcedColors: "active" });
  await openCatalog(page);
  const buttons = entry(page, "Pagination").getByRole("button");
  const gray = await page.evaluate(() => {
    const probe = document.body.appendChild(document.createElement("i"));
    probe.style.color = "GrayText";
    const { color } = getComputedStyle(probe);
    probe.remove();
    return color;
  });
  await expect(buttons.first()).toHaveAttribute("aria-disabled", "true");
  for (const name of ["color", "border-top-color"]) {
    expect(await style(buttons.first(), name)).toBe(gray);
    expect(await style(buttons.last(), name)).not.toBe(gray);
  }
});

test("forced colors underline only the open tab (2f)", async ({ page }) => {
  await page.emulateMedia({ forcedColors: "active" });
  await openCatalog(page);
  const tabs = entry(page, "Tabs").getByRole("tab");
  const lines = await tabs.evaluateAll((nodes) =>
    nodes.map((node) => [
      node.getAttribute("aria-selected"),
      getComputedStyle(node).borderBottomColor,
    ]),
  );
  const open = lines.find(([selected]) => selected === "true")[1];
  for (const [selected, line] of lines)
    if (selected !== "true") expect(line).not.toBe(open);
});

test("fields keep their edge and hint readable in every theme (4)", async ({
  page,
}) => {
  await openCatalog(page);
  const field = entry(page, "TextField").locator("input:enabled").first();
  await field.evaluate((node) => {
    node.placeholder = "Gợi ý";
  });
  for (const theme of THEMES) {
    await setTheme(page, theme);
    const paper = rgb(await style(field, "background-color"));
    expect(
      contrast(await style(field, "border-top-color"), paper),
      theme,
    ).toBeGreaterThanOrEqual(3);
    expect(
      contrast(await style(field, "color", "::placeholder"), paper),
      theme,
    ).toBeGreaterThanOrEqual(4.5);
  }
});

test("card colors stand out from every theme (6)", async ({ page }) => {
  await openCatalog(page);
  for (const theme of THEMES) {
    await setTheme(page, theme);
    const colors = await page.evaluate((names) => {
      const probe = document.body.appendChild(document.createElement("i"));
      const read = (token) => {
        probe.style.color = "";
        probe.style.color = `var(${token})`;
        return getComputedStyle(probe).color;
      };
      const result = {
        cards: names.map((name) => read(`--color-card-${name}`)),
        grounds: ["--color-bg", "--color-paper"].map(read),
        text: read("--color-text"),
      };
      probe.remove();
      return result;
    }, CARD_COLORS);
    expect(new Set([...colors.cards, colors.text]).size, theme).toBe(7);
    for (const card of colors.cards)
      for (const ground of colors.grounds)
        expect(
          contrast(card, rgb(ground)),
          `${theme} ${card}`,
        ).toBeGreaterThanOrEqual(3);
  }
});

test("a long option stays inside 420 px with its full name (6c, 6d)", async ({
  page,
}) => {
  await openCatalog(page);
  const box = entry(page, "Dropdown").getByRole("combobox").first();
  await box.evaluate((node) => {
    node.style.width = "220px";
  });
  await box.click();
  const option = page.locator(".floating:popover-open [role=option]").first();
  await expect(option).toBeVisible();
  const name = option.locator(".text > span").first();
  await expect(name).toHaveAttribute("title", /.+/);
  await name.evaluate((node) => {
    node.textContent = "Người giữ đèn ở bến sông cũ ".repeat(6);
  });
  const list = page.locator(".floating:popover-open");
  expect((await list.boundingBox()).width).toBeLessThanOrEqual(420);
  expect(await style(name, "text-overflow")).toBe("ellipsis");
  await page.keyboard.press("Escape");
  const label = box.locator(".label");
  await label.evaluate((node) => {
    node.textContent = "Hồ sơ của người giữ đèn ".repeat(3);
  });
  const outer = await box.boundingBox();
  const value = await box.locator(".value").boundingBox();
  expect(value.width).toBeGreaterThan(20);
  expect(value.x + value.width).toBeLessThanOrEqual(outer.x + outer.width);
});

// HD-464: danh sách 24 Quyển từng cao hết cửa sổ, che cả tên hộp và dải khung.
for (const [name, top, height] of [
  ["below the button", 300, 760],
  ["above the button", 600, 760],
  ["above, in a low window", 300, 420],
]) {
  test(`a list of 24 options ${name} is at most 340 px and clear of the title bar (6c)`, async ({
    page,
  }) => {
    await page.setViewportSize({ width: 1100, height });
    await openCatalog(page);
    const box = entry(page, "Dropdown").getByRole("combobox").first();
    await box.evaluate((node, y) => {
      Object.assign(node.style, {
        position: "fixed",
        zIndex: 1,
        top: `${y}px`,
      });
    }, top);
    await box.click();
    const list = page.locator(".floating:popover-open");
    await list.evaluate((node) => {
      const option = node.querySelector("[role=option]");
      for (let count = 0; count < 24; count += 1)
        option.parentElement.append(option.cloneNode(true));
      window.dispatchEvent(new Event("resize"));
    });
    const shown = await list.boundingBox();
    expect(shown.height).toBeLessThanOrEqual(340);
    expect(shown.y).toBeGreaterThanOrEqual(36);
    expect(await list.evaluate((node) => node.scrollHeight)).toBeGreaterThan(
      340,
    );
    // Vẫn nằm sát nút đã mở nó.
    const gap =
      shown.y > top
        ? shown.y - (top + (await box.boundingBox()).height)
        : top - (shown.y + shown.height);
    expect(Math.round(gap)).toBe(4);
  });
}

// Trong hộp thì hộp là khung: danh sách không thò ra ngoài, dù ô nằm sát mép nào.
for (const side of ["start", "end"])
  test(`a long list opened at the ${side} of a dialog stays inside it (6c)`, async ({
    page,
  }) => {
    await openCatalog(page);
    await entry(page, "Dialog").getByRole("button").nth(1).click();
    const dialog = page.locator("dialog[open]");
    const box = dialog.getByRole("combobox").first();
    await box.evaluate((node, edge) => {
      node.style.width = "120px";
      node.parentElement.style.display = "grid";
      node.style.justifySelf = edge;
    }, side);
    await box.click();
    const list = page.locator(".floating:popover-open");
    await list.evaluate((node) => {
      node.querySelector("[role=option] .text > span").textContent =
        "Người giữ đèn ở bến sông cũ ".repeat(6);
      window.dispatchEvent(new Event("resize"));
    });
    const outer = await dialog.boundingBox();
    const shown = await list.boundingBox();
    expect(shown.width).toBeGreaterThan(300);
    expect(shown.x).toBeGreaterThanOrEqual(outer.x);
    expect(shown.x + shown.width).toBeLessThanOrEqual(outer.x + outer.width);
  });

test("a picker keeps its whole label when narrow, and its edge pales when locked (HD-203, HD-270)", async ({
  page,
}) => {
  await openCatalog(page);
  const box = entry(page, "Picker").locator(".trigger").first();
  const open = await style(box, "border-top-color");
  await box.evaluate((node) => {
    node.style.width = "130px";
    node.querySelector(".value").textContent = "Người giữ đèn ở bến sông cũ";
  });
  const cut = (part) =>
    box
      .locator(part)
      .evaluate((node) => node.scrollWidth - node.clientWidth > 0);
  expect(await cut(".label")).toBe(false);
  expect(await cut(".value")).toBe(true);
  await box.evaluate((node) => {
    node.disabled = true;
  });
  const locked = await style(box, "border-top-color");
  expect(locked).not.toBe(open);
  const dropdown = entry(page, "Dropdown").getByRole("combobox").first();
  await dropdown.evaluate((node) => {
    node.disabled = true;
  });
  expect(await style(dropdown, "border-top-color")).toBe(locked);
});

test("hover answers on menus, tabs, lists, cards and page numbers, not on the chosen one (P3-1)", async ({
  page,
}) => {
  await openCatalog(page);
  const hovered = async (control) => {
    await page.mouse.move(0, 0);
    const before = await style(control, "background-color");
    await control.hover();
    return [before, await style(control, "background-color")];
  };
  const selected = await page.evaluate(() => {
    const probe = document.body.appendChild(document.createElement("i"));
    probe.style.color = "var(--color-selected)";
    const { color } = getComputedStyle(probe);
    probe.remove();
    return color;
  });
  for (const control of [
    entry(page, "Menu").locator(".trigger").first(),
    entry(page, "Tabs").locator('[role="tab"][aria-selected="false"]').first(),
    entry(page, "SelectableList")
      .locator('[role="option"][aria-selected="false"]')
      .first(),
    entry(page, "SelectionCards").locator(".card:not(.selected)").first(),
    entry(page, "Pagination")
      .locator(".pages > button:not([aria-current]):not(.button)")
      .first(),
  ]) {
    const [before, after] = await hovered(control);
    expect(before, String(control)).not.toBe(selected);
    expect(after, String(control)).toBe(selected);
  }
  for (const control of [
    entry(page, "Tabs").locator('[role="tab"][aria-selected="true"]'),
    entry(page, "SelectableList").locator(
      '[role="option"][aria-selected="true"]',
    ),
    entry(page, "Pagination").locator('[aria-current="page"]'),
  ]) {
    const [before, after] = await hovered(control);
    expect(after, String(control)).toBe(before);
  }
});

test("hover answers on a button, not on a locked one, and an open list is edged (P3-1, P3-2)", async ({
  page,
}) => {
  await openCatalog(page);
  const secondary = entry(page, "Button")
    .locator("button:enabled:not([aria-disabled])")
    .filter({ hasNotText: /^$/ })
    .last();
  const before = await style(secondary, "background-color");
  await secondary.hover();
  expect(await style(secondary, "background-color")).not.toBe(before);
  const locked = entry(page, "Button").locator("button:disabled").first();
  const still = await style(locked, "background-color");
  await locked.hover({ force: true });
  expect(await style(locked, "background-color")).toBe(still);
  const box = entry(page, "Dropdown").getByRole("combobox").first();
  const closed = await style(box, "border-top-color");
  await box.click();
  await expect(box).toHaveAttribute("aria-expanded", "true");
  expect(await style(box, "border-top-color")).not.toBe(closed);
});

test("typing a plain letter reaches an accented menu item (P3-3)", async ({
  page,
}) => {
  await openCatalog(page);
  await entry(page, "Menu").getByRole("button").first().click();
  const items = page.getByRole("menuitem");
  await expect(items.first()).toBeFocused();
  const target = items.filter({ hasText: /^\s*Đ/ }).first();
  // Có hai mục bắt đầu bằng «D» và «Đ»: bấm lại đi tiếp mục sau, rồi quay vòng.
  await page.keyboard.press("d");
  await expect(items.filter({ hasText: /^\s*Dời/ })).toBeFocused();
  await page.keyboard.press("d");
  await expect(target).toBeFocused();
});
