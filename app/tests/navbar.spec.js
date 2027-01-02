// nhóm: app, settings-general, transfer
import { expect, test } from "@playwright/test";
import { composite, contrast } from "./support/contrast.js";

// Thanh điều hướng (phiếu P-F22): vòng focus, mục đang ở, chú giải và nhãn nổi, cỡ biểu tượng.

const rail = (page) =>
  page.getByRole("navigation", { name: "Điều hướng chính" });
const appName = (page) =>
  page
    .locator("header")
    .filter({ has: page.getByRole("group", { name: "Điều khiển cửa sổ" }) });
const current = (page) => rail(page).locator('[aria-current="page"]');
const link = (page, name) =>
  rail(page).getByRole("link", { name, exact: true });
const closedItem = (page, name) =>
  rail(page).getByRole("button", { name, exact: true });
const tip = (item) => item.locator("[data-nav-tip]");

// Trang chưa mở kho của bản mẫu.
const VAULT_CLOSED = "/?backup-found=library";

// Một Truyện của dữ liệu mẫu.
const STORY = "00000000-0000-0000-0000-000000000010";

const THEMES = [
  { name: "sys-light", theme: "sys", colorScheme: "light" },
  { name: "sys-dark", theme: "sys", colorScheme: "dark" },
  { name: "sang", theme: "sang", colorScheme: "dark" },
  { name: "giay_am", theme: "giay_am", colorScheme: "light" },
  { name: "nga", theme: "nga", colorScheme: "light" },
  { name: "dong_co", theme: "dong_co", colorScheme: "light" },
  { name: "dark", theme: "dark", colorScheme: "light" },
];

async function setTheme(page, { theme, colorScheme }) {
  await page.emulateMedia({ colorScheme });
  await page.locator("html").evaluate((root, value) => {
    root.dataset.chuDe = value;
  }, theme);
}

// Đi bằng phím để `:focus-visible` khớp như khi tác giả bấm Tab.
async function tabTo(page, item) {
  for (let step = 0; step < 40; step += 1) {
    if (await item.evaluate((node) => node === document.activeElement)) return;
    await page.keyboard.press("Tab");
  }
  throw new Error("Tab never reached the item");
}

// Tương phản của vòng focus với nền mục, vì vòng nằm trong mục; tính cả độ mờ đặt lên nút.
async function ringContrast(item) {
  const paint = await item.evaluate((node) => {
    const style = getComputedStyle(node);
    return {
      rail: getComputedStyle(node.closest("nav")).backgroundColor,
      fill: style.backgroundColor,
      ring: style.outlineColor,
      ringStyle: style.outlineStyle,
      opacity: Number(style.opacity),
    };
  });
  expect(paint.ringStyle).toBe("solid");
  const base = composite(paint.rail, [0, 0, 0]);
  const fill = composite(paint.fill, base);
  const mix = (color) =>
    color.map(
      (channel, index) =>
        channel * paint.opacity + base[index] * (1 - paint.opacity),
    );
  const rgb = (color) => `rgb(${color.join(", ")})`;
  const ring = rgb(mix(composite(paint.ring, fill)));
  return contrast(ring, mix(fill));
}

// Nhãn nổi hiện đủ trên vùng trang: không bị cắt, không bị trang che.
async function expectTipOnPage(page, item, text) {
  await expect(tip(item)).toBeVisible();
  await expect(tip(item)).toHaveText(text);
  await expect(item).not.toHaveAttribute("title");
  const nav = await rail(page).boundingBox();
  const box = await tip(item).boundingBox();
  const { width, height } = page.viewportSize();
  expect(box.x).toBeGreaterThanOrEqual(nav.x + nav.width);
  expect(box.x + box.width).toBeLessThanOrEqual(width);
  expect(box.y).toBeGreaterThanOrEqual(0);
  expect(box.y + box.height).toBeLessThanOrEqual(height);
  // Nhãn không nhận chuột, nên bật tạm để hỏi điểm nào nằm trên cùng.
  const onTop = await tip(item).evaluate((node) => {
    node.style.pointerEvents = "auto";
    const { left, right, top, bottom } = node.getBoundingClientRect();
    const middle = (top + bottom) / 2;
    const seen = [left + 2, (left + right) / 2, right - 2].map(
      (x) => document.elementFromPoint(x, middle) === node,
    );
    node.style.pointerEvents = "";
    return seen;
  });
  expect(onTop).toEqual([true, true, true]);
}

test("P-F22 row 1: the focus ring stays above 3 : 1 on the open rail", async ({
  page,
}) => {
  await page.goto("/");
  const items = {
    current: link(page, "Thư viện"),
    regular: link(page, "Tìm kiếm"),
    unavailable: closedItem(page, "Trở lại vùng viết"),
  };
  for (const [state, item] of Object.entries(items)) {
    await tabTo(page, item);
    for (const theme of THEMES) {
      await setTheme(page, theme);
      expect
        .soft(await ringContrast(item), `${theme.name} ${state}`)
        .toBeGreaterThan(3);
    }
  }
});

test("P-F22 row 1: the focus ring stays above 3 : 1 on dimmed items before a vault opens", async ({
  page,
}) => {
  await page.goto(VAULT_CLOSED);
  const item = closedItem(page, "Cài đặt");
  await tabTo(page, item);
  for (const theme of THEMES) {
    await setTheme(page, theme);
    expect.soft(await ringContrast(item), theme.name).toBeGreaterThan(3);
  }
  // Biểu tượng vẫn mờ để thấy là chưa dùng được.
  await expect(item.locator("svg")).toHaveCSS("opacity", "0.45");
});

for (const path of [
  "wiki-profile?id=ho-so-1",
  "wiki",
  "archive",
  `review-queue?story=${STORY}`,
  `progress?story=${STORY}`,
  "timelines",
  "journey",
]) {
  test(`P-F22 row 2: ${path.split("?")[0]} keeps Thư viện as the current item`, async ({
    page,
  }) => {
    await page.goto(`/#/p/${path}`);
    await expect(current(page)).toHaveCount(1);
    await expect(current(page)).toHaveAccessibleName("Thư viện");
    // Việc và Tiến độ của Truyện là tab của trang Truyện (P-F18): địa chỉ cũ tự đổi sang địa chỉ của tab.
    const [screen, query] = path.split("?story=");
    // Lưu trữ, Wiki, Timeline là tab của Thư viện (phiếu P-F97).
    const inLibrary = ["wiki", "archive", "timelines"].includes(screen);
    await expect(page).toHaveURL(
      inLibrary
        ? new RegExp(`#/library\\?tab=${screen}$`)
        : query === undefined
          ? new RegExp(`#/p/${screen.split("?")[0]}`)
          : new RegExp(`#/story/${query}\\?tab=${screen}`),
    );
    // Trang Truyện có đường dẫn trở về «Thư viện» ở chỗ tên app.
    await expect(appName(page)).toContainText(
      query === undefined && !inLibrary ? "Lilikan" : "Thư viện",
    );
  });
}

test("P-F22 row 2: a screen registered under settings keeps Cài đặt as the current item", async ({
  page,
}) => {
  await page.goto("/#/p/export-markdown");
  await expect(current(page)).toHaveCount(1);
  await expect(current(page)).toHaveAccessibleName("Cài đặt");
  await expect(appName(page)).toContainText("Lilikan");
  // Vẫn là liên kết về Cài đặt.
  await link(page, "Cài đặt").click();
  await expect(page).toHaveURL(/#\/settings$/);
});

test("P-F22 row 2: Tìm kiếm and Cài đặt keep their own current item", async ({
  page,
}) => {
  for (const [path, name] of [
    ["search", "Tìm kiếm"],
    ["settings", "Cài đặt"],
    ["library", "Thư viện"],
  ]) {
    await page.goto(`/#/${path}`);
    await expect(current(page)).toHaveCount(1);
    await expect(current(page)).toHaveAccessibleName(name);
  }
});

for (const width of [1440, 820]) {
  test(`P-F22 rows 3 and 5: items before a vault opens say why at ${width} px`, async ({
    page,
  }) => {
    await page.setViewportSize({ width, height: 800 });
    await page.goto(VAULT_CLOSED);
    // «Trợ giúp» mở được khi chưa có kho (phiếu P-F70), nên không có lý do.
    for (const [name, reason, hint] of [
      ["Cài đặt", "Mở kho trước", "Mở kho trước để dùng Cài đặt"],
      ["Trợ giúp", "", "Trợ giúp"],
    ]) {
      const item = closedItem(page, name);
      const box = await item.boundingBox();
      expect([box.width, box.height]).toEqual([40, 40]);
      await expect(item).toHaveAccessibleDescription(reason);
      await expect(tip(item)).toBeHidden();

      await tabTo(page, item);
      await expectTipOnPage(page, item, hint);
      await item.evaluate((node) => node.blur());
      await item.hover();
      await expectTipOnPage(page, item, hint);
      await page.mouse.move(width - 1, 1);
      await expect(tip(item)).toBeHidden();
    }
  });
}

test("P-F22 row 4: logo and icons share one 20 px column", async ({ page }) => {
  await page.goto("/");
  const items = [
    link(page, "Thư viện"),
    link(page, "Tìm kiếm"),
    link(page, "Cài đặt"),
  ];
  const labels = [];
  for (const item of items) {
    const glyph = await item.locator("svg").boundingBox();
    expect.soft([glyph.width, glyph.height]).toEqual([20, 20]);
    expect.soft((await item.boundingBox()).height).toBe(40);
    labels.push((await item.locator("[data-nav-label]").boundingBox()).x);
  }
  expect(Math.max(...labels) - Math.min(...labels)).toBeLessThanOrEqual(0.5);
});

test("P-F22 row 5: the compact rail names each item on focus and on hover", async ({
  page,
}) => {
  await page.setViewportSize({ width: 820, height: 700 });
  await page.goto("/");
  for (const [item, text] of [
    [link(page, "Thư viện"), "Thư viện"],
    [link(page, "Tìm kiếm"), "Tìm kiếm"],
    [closedItem(page, "Trở lại vùng viết"), "Chưa mở tài liệu nào"],
    [link(page, "Cài đặt"), "Cài đặt (Ctrl+,)"],
  ]) {
    await expect(tip(item)).toBeHidden();
    await tabTo(page, item);
    await expectTipOnPage(page, item, text);
    await item.evaluate((node) => node.blur());
    await expect(tip(item)).toBeHidden();
    await item.hover();
    await expectTipOnPage(page, item, text);
    await page.mouse.move(819, 1);
  }
  // Lý do không mất khi bỏ `title`.
  await expect(
    closedItem(page, "Trở lại vùng viết"),
  ).toHaveAccessibleDescription("Chưa mở tài liệu nào");
});

test("P-F22 row 5: a labelled rail keeps the browser tooltip and has no floating label", async ({
  page,
}) => {
  await page.setViewportSize({ width: 820, height: 700 });
  await page.goto("/");
  await page.setViewportSize({ width: 1100, height: 700 });
  await expect(link(page, "Tìm kiếm")).toHaveAttribute("title", "Tìm kiếm");
  await expect(rail(page).locator("[data-nav-tip]")).toHaveCount(0);
});

test("P-F22 row 6: the Cài đặt tooltip names the shortcut, its accessible name does not", async ({
  page,
}) => {
  await page.goto("/");
  const settings = rail(page).locator('a[href="#/settings"]');
  await expect(settings).toHaveAttribute("title", "Cài đặt (Ctrl+,)");
  await expect(settings).toHaveAccessibleName("Cài đặt");
  await page.keyboard.press("Control+,");
  await expect(page).toHaveURL(/#\/settings/);
});

// Thanh điều hướng khi tài liệu có tên dài (phiếu P-F78 Phần 2).
const STUDIO = `/#/studio/00000000-0000-0000-0000-000000000011/00000000-0000-0000-0000-000000000014`;
const FULL_NAME = "Chương 1 · Cầu Bến Gió";

async function openStudio(page) {
  await page.goto(STUDIO);
  await expect(link(page, "Trở lại vùng viết")).toHaveAttribute(
    "aria-current",
    "page",
  );
}

for (const length of [62, 101, 154])
  test(`P-F78 row 1: a ${length}-character chapter name never widens the page`, async ({
    page,
  }) => {
    const name = "Cầu Bến Gió ".repeat(20).slice(0, length - 1) + "x";
    await page.route("**/src/lib/samples/workspace.json*", async (route) => {
      const response = await route.fetch();
      const body = (await response.text()).replaceAll("Cầu Bến Gió", name);
      await route.fulfill({ response, body });
    });
    await openStudio(page);
    for (const hash of [null, "#/library", "#/settings"]) {
      if (hash) await page.evaluate((to) => (location.hash = to), hash);
      for (const width of [600, 700, 820]) {
        await page.setViewportSize({ width, height: 700 });
        const write = link(page, "Trở lại vùng viết");
        await expect(tip(write)).toBeHidden();
        const wide = () =>
          page.evaluate(() => document.documentElement.scrollWidth);
        expect(await wide()).toBe(width);
        await write.hover();
        await expect(tip(write)).toBeVisible();
        await expect(tip(write)).toContainText(name);
        const box = await tip(write).boundingBox();
        expect(box.x + box.width).toBeLessThanOrEqual(width);
        expect(await wide()).toBe(width);
        await page.mouse.move(width - 1, 1);
      }
    }
  });

test("P-F78 row 2: the rail is as wide on every page, in every theme", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1440, height: 800 });
  await openStudio(page);
  for (const theme of THEMES) {
    const widths = [];
    for (const hash of [
      STUDIO.slice(1),
      "#/library",
      "#/search",
      "#/settings",
    ]) {
      await page.evaluate((to) => (location.hash = to), hash);
      await expect(current(page)).toHaveCount(1);
      await setTheme(page, theme);
      widths.push((await rail(page).boundingBox()).width);
    }
    expect(new Set(widths).size, `${theme.name}: ${widths}`).toBe(1);
  }
});

test("P-F78 row 3: the compact rail describes the chapter it leads to", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1100, height: 700 });
  await openStudio(page);
  const write = link(page, "Trở lại vùng viết");
  await expect(write).toHaveAccessibleDescription(
    `Trở lại vùng viết · ${FULL_NAME}`,
  );
  await page.setViewportSize({ width: 820, height: 700 });
  await expect(write).toHaveAccessibleDescription(
    `Trở lại vùng viết · ${FULL_NAME}`,
  );
  await expect(link(page, "Thư viện")).toHaveAccessibleDescription("");
});

test("P-F78 row 4: hover draws a one-pixel border in forced colors", async ({
  page,
}) => {
  await page.emulateMedia({ forcedColors: "active" });
  await page.goto("/");
  const item = link(page, "Tìm kiếm");
  await expect(item).not.toHaveCSS("outline-style", "solid");
  await item.hover();
  await expect(item).toHaveCSS("outline-style", "solid");
  await expect(item).toHaveCSS("outline-width", "1px");
  await expect(item).toHaveCSS("outline-offset", "-1px");
});

test("P-F78 row 5: the window title follows the open studio tab", async ({
  page,
}) => {
  await page.goto("/?chapters=3#/story/" + STORY);
  await openStudio(page);
  await expect(page).toHaveTitle(/Cầu Bến Gió/);
  const tabs = page.getByRole("tab");
  await page.keyboard.press("Control+t");
  await expect(tabs).not.toHaveCount(1);
  await expect(page).not.toHaveTitle(/Cầu Bến Gió/);
});
