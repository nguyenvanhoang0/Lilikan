import { expect, test } from "@playwright/test";

test.use({ viewport: { width: 1280, height: 800 } });

// Bảng đã chốt trong P-B40, gồm màu Ngà TL chỉnh để đủ tương phản.
const PALETTE = {
  sys: {
    rail: "rgb(35, 61, 50)",
    ink: "rgba(235, 242, 230, 0.82)",
    selected: "rgba(210, 231, 201, 0.22)",
    logo: "rgba(255, 255, 255, 0.09)",
    logoInk: "rgb(243, 239, 227)",
    toast: "rgb(35, 61, 50)",
    toastInk: "rgb(255, 255, 255)",
  },
  giay_am: {
    rail: "rgb(234, 225, 204)",
    ink: "rgb(92, 101, 88)",
    selected: "rgb(60, 98, 79)",
    logo: "rgb(60, 98, 79)",
    logoInk: "rgb(255, 255, 255)",
    toast: "rgb(44, 51, 42)",
    toastInk: "rgb(255, 250, 238)",
  },
  nga: {
    rail: "rgb(239, 234, 218)",
    ink: "rgb(92, 108, 95)",
    selected: "rgb(62, 107, 86)",
    logo: "rgb(62, 107, 86)",
    logoInk: "rgb(255, 255, 255)",
    toast: "rgb(38, 56, 44)",
    toastInk: "rgb(255, 252, 244)",
  },
  dong_co: {
    rail: "rgb(222, 232, 215)",
    ink: "rgb(86, 101, 92)",
    selected: "rgb(62, 107, 86)",
    logo: "rgb(62, 107, 86)",
    logoInk: "rgb(255, 255, 255)",
    toast: "rgb(36, 49, 43)",
    toastInk: "rgb(252, 250, 244)",
  },
  dark: {
    rail: "rgb(18, 35, 28)",
    ink: "rgba(231, 239, 232, 0.84)",
    selected: "rgba(231, 239, 232, 0.2)",
    logo: "rgba(255, 255, 255, 0.07)",
    logoInk: "rgb(243, 239, 227)",
    toast: "rgb(171, 210, 184)",
    toastInk: "rgb(18, 35, 28)",
  },
};

const rail = (page) =>
  page.getByRole("navigation", { name: "Điều hướng chính" });
const titleBar = (page) =>
  page.locator("header").filter({
    has: page.getByRole("group", { name: "Điều khiển cửa sổ" }),
  });
const current = (nav) => nav.getByRole("link", { name: "Thư viện" });
const regular = (nav) => nav.getByRole("link", { name: "Tìm kiếm" });

async function setTheme(page, theme) {
  await page.locator("html").evaluate((root, value) => {
    root.dataset.chuDe = value;
  }, theme);
}

async function paint(page, background, color) {
  return page.evaluate(
    ([background, color]) => {
      const probe = document.createElement("span");
      probe.style.backgroundColor = background;
      probe.style.color = color;
      probe.style.forcedColorAdjust = "none";
      document.body.append(probe);
      const style = getComputedStyle(probe);
      const result = [style.backgroundColor, style.color];
      probe.remove();
      return result;
    },
    [background, color],
  );
}

function composite(color, background) {
  const [r, g, b, alpha = 1] = color.match(/[\d.]+/g).map(Number);
  return [r, g, b].map(
    (channel, index) => channel * alpha + background[index] * (1 - alpha),
  );
}

function contrast(color, background) {
  const luminance = (rgb) =>
    rgb
      .map((channel) => {
        const value = channel / 255;
        return value <= 0.04045
          ? value / 12.92
          : ((value + 0.055) / 1.055) ** 2.4;
      })
      .reduce(
        (sum, value, index) => sum + value * [0.2126, 0.7152, 0.0722][index],
        0,
      );
  const foreground = luminance(composite(color, background));
  const base = luminance(background);
  return (
    (Math.max(foreground, base) + 0.05) / (Math.min(foreground, base) + 0.05)
  );
}

for (const [theme, colors] of Object.entries(PALETTE)) {
  test(`B40 applies the ${theme} palette to the live shell`, async ({
    page,
  }) => {
    await page.emulateMedia({ colorScheme: "light" });
    await page.goto("/");
    const nav = rail(page);
    await expect(current(nav)).toHaveAttribute("aria-current", "page");
    await setTheme(page, theme);

    await expect.soft(nav).toHaveCSS("background-color", colors.rail);
    await expect.soft(nav).toHaveCSS("color", colors.ink);
    await expect
      .soft(titleBar(page))
      .toHaveCSS("background-color", colors.rail);
    await expect.soft(titleBar(page)).toHaveCSS("color", colors.ink);
    await expect
      .soft(current(nav))
      .toHaveCSS("background-color", colors.selected);
    await expect.soft(current(nav)).toHaveCSS("color", "rgb(255, 255, 255)");
    await expect
      .soft(nav.getByRole("img"))
      .toHaveCSS("background-color", colors.logo);
    await expect.soft(nav.getByRole("img")).toHaveCSS("color", colors.logoInk);
    expect(
      await paint(page, "var(--color-toast)", "var(--color-on-toast)"),
    ).toEqual([colors.toast, colors.toastInk]);
  });
}

async function railItemPaint(item) {
  return item.evaluate((node) => ({
    rail: getComputedStyle(node.closest("nav")).backgroundColor,
    fill: getComputedStyle(node).backgroundColor,
    text: getComputedStyle(node.querySelector("[data-nav-label]")).color,
    icon: getComputedStyle(node.querySelector("path")).stroke,
  }));
}

function expectRailContrast({ rail, fill, text, icon }, state, iconMinimum) {
  // Nền khi rê và nền mục đang mở có thể bán trong suốt.
  const background = composite(fill, composite(rail, [0, 0, 0]));
  expect
    .soft(contrast(text, background), `${state} text`)
    .toBeGreaterThanOrEqual(4.5);
  expect
    .soft(contrast(icon, background), `${state} icon`)
    .toBeGreaterThanOrEqual(iconMinimum);
}

test("B40 keeps rail text and glyphs legible at rest and on hover", async ({
  page,
  context,
}) => {
  await page.emulateMedia({ colorScheme: "light" });
  await page.goto("/");
  const selected = current(rail(page));
  await expect(selected).toHaveAttribute("aria-current", "page");

  const catalog = await context.newPage();
  await catalog.emulateMedia({ colorScheme: "light" });
  await catalog.goto("/#/catalog");
  const preview = catalog.locator(
    '[data-catalog-entry="Navbar"] nav[data-position="right"]',
  );
  const normal = current(preview);
  await expect(normal).toBeVisible();
  await expect(normal).not.toHaveAttribute("aria-current", "page");
  await expect(normal).toBeEnabled();

  for (const [theme, palette] of Object.entries(PALETTE)) {
    await setTheme(page, theme);
    await setTheme(catalog, theme);
    const resting = await railItemPaint(normal);
    expect(resting.text).toBe(palette.ink);
    expectRailContrast(resting, `${theme} rest`, 3);

    await normal.hover();
    const hovered = await railItemPaint(normal);
    expect(hovered.fill).not.toBe(resting.fill);
    expectRailContrast(hovered, `${theme} hover`, 3);
    await catalog.mouse.move(0, 0);
    expect(await railItemPaint(normal)).toEqual(resting);

    const active = await railItemPaint(selected);
    expectRailContrast(active, `${theme} current`, 4.5);
    await selected.hover();
    expect(await railItemPaint(selected)).toEqual(active);
    await page.mouse.move(0, 0);
  }
});

test("B40 gives only the current item a rounded painted tile", async ({
  page,
}) => {
  await page.goto("/");
  const nav = rail(page);
  await expect(current(nav)).toHaveAttribute("aria-current", "page");
  await expect(current(nav)).toHaveCSS("border-radius", "12px");
  await expect(current(nav)).not.toHaveCSS(
    "background-color",
    "rgba(0, 0, 0, 0)",
  );
  await expect(regular(nav)).toHaveCSS("border-radius", "0px");
  await expect(regular(nav)).toHaveCSS("background-color", "rgba(0, 0, 0, 0)");
  await current(nav).focus();
  await expect(current(nav)).toHaveCSS("outline-color", "rgb(255, 255, 255)");
});

test("B40 sizes the rail logo and keeps it within the compact rail", async ({
  page,
}) => {
  await page.setViewportSize({ width: 760, height: 600 });
  await page.goto("/");
  const nav = rail(page);
  const logo = nav.getByRole("img");
  await expect(logo).toHaveCSS("border-radius", "11px");
  const box = await logo.boundingBox();
  const outer = await nav.boundingBox();
  expect([box.width, box.height]).toEqual([38, 38]);
  expect(box.x - outer.x).toBe((outer.width - box.width) / 2);
  expect(box.y + box.height).toBeLessThan((await current(nav).boundingBox()).y);
});

test("B40 follows the live system scheme and updates the catalog without a reload", async ({
  page,
  context,
}) => {
  await page.emulateMedia({ colorScheme: "light" });
  await page.goto("/");
  const nav = rail(page);
  await expect(nav).toHaveCSS("background-color", PALETTE.sys.rail);
  await page.emulateMedia({ colorScheme: "dark" });
  await expect(nav).toHaveCSS("background-color", PALETTE.dark.rail);
  await expect(titleBar(page)).toHaveCSS("background-color", PALETTE.dark.rail);
  await expect(current(nav)).toHaveCSS(
    "background-color",
    PALETTE.dark.selected,
  );

  // Catalog được chọn lúc khởi động; mở riêng để vỏ đang chạy không xử lý đổi hash.
  const catalog = await context.newPage();
  await catalog.emulateMedia({ colorScheme: "dark" });
  await catalog.goto("/#/catalog");
  const sample = catalog.locator('[data-catalog-entry="Navbar"]');
  const samples = sample.getByRole("navigation");
  await expect(samples).toHaveCount(4);
  await expect(samples.first()).toHaveCSS(
    "background-color",
    PALETTE.dark.rail,
  );
  await catalog.evaluate(() => {
    window.sameDocument = true;
  });
  await catalog.getByRole("combobox", { name: "Chủ đề" }).click();
  await catalog.getByRole("option", { name: "Giấy ấm" }).click();
  for (const nav of await samples.all()) {
    await expect(nav).toHaveCSS("background-color", PALETTE.giay_am.rail);
  }
  expect(await catalog.evaluate(() => window.sameDocument)).toBe(true);
});

test("B40 uses system surfaces, ink and selection in forced colors", async ({
  page,
  context,
}) => {
  await page.emulateMedia({ forcedColors: "active", colorScheme: "light" });
  await page.goto("/");
  const nav = rail(page);
  await expect(current(nav)).toHaveAttribute("aria-current", "page");
  await setTheme(page, "giay_am");
  const [canvas, ink] = await paint(page, "Canvas", "ButtonText");
  const [highlight, onHighlight] = await paint(
    page,
    "Highlight",
    "HighlightText",
  );

  await expect.soft(nav).toHaveCSS("background-color", canvas);
  await expect.soft(nav).toHaveCSS("color", ink);
  await expect.soft(titleBar(page)).toHaveCSS("background-color", canvas);
  await expect.soft(titleBar(page)).toHaveCSS("color", ink);
  await expect.soft(current(nav)).toHaveCSS("background-color", highlight);
  await expect(current(nav)).toHaveCSS("color", onHighlight);

  const catalog = await context.newPage();
  await catalog.emulateMedia({ forcedColors: "active", colorScheme: "light" });
  await catalog.goto("/#/catalog");
  const ordinary = current(
    catalog.locator('[data-catalog-entry="Navbar"] nav[data-position="right"]'),
  );
  await expect(ordinary).toBeVisible();
  await setTheme(catalog, "giay_am");
  await ordinary.hover();
  await expect(ordinary).toHaveCSS("color", ink);
});

const EDGES = {
  left: [-1, 0, "right", "x"],
  right: [1, 0, "left", "x"],
  top: [0, -1, "bottom", "y"],
  bottom: [0, 1, "top", "y"],
};

const RAIL_LINE_COLORS = {
  giay_am: "rgba(44, 51, 42, 0.09)",
  nga: "rgba(50, 74, 57, 0.09)",
  dong_co: "rgba(36, 49, 43, 0.09)",
  sys: "rgba(0, 0, 0, 0)",
  dark: "rgba(0, 0, 0, 0)",
};

for (const [position, [x, y, edge, axis]] of Object.entries(EDGES)) {
  test(`B40 places the ${position} rail line against the page edge`, async ({
    page,
  }) => {
    await page.emulateMedia({ colorScheme: "light" });
    let release;
    const gate = new Promise((resolve) => {
      release = resolve;
    });
    if (position === "top" || position === "bottom")
      await page.route("**/*.woff2", async (route) => {
        await gate;
        await route.continue();
      });
    await page.goto(position === "left" ? "/" : "/#/catalog", {
      waitUntil: "domcontentloaded",
    });
    const sample = page.locator('[data-catalog-entry="Navbar"]');
    const nav =
      position === "left"
        ? rail(page)
        : sample.locator(`nav[data-position="${position}"]`);
    const area =
      position === "left" ? page.getByRole("main") : nav.locator("+ div");
    await expect(current(nav)).toBeVisible();
    const snapshot = () =>
      nav.evaluate((el) => {
        const root = document.documentElement;
        const prev = el.closest("[data-catalog-entry]")?.previousElementSibling;
        const area = el.nextElementSibling;
        const rect = (node) => {
          const { x, y, width, height } = node.getBoundingClientRect();
          return [x, y, width, height];
        };
        return {
          nav: rect(el),
          area: rect(area),
          scrollY,
          gutter: getComputedStyle(root).scrollbarGutter,
          viewport: [root.clientWidth, root.clientHeight],
          fonts: document.fonts.status,
          prev: [prev.dataset.catalogEntry, prev.scrollWidth, prev.clientWidth],
          above: [...document.querySelectorAll("[data-catalog-entry]")]
            .filter(
              (n) => n.offsetTop < el.closest("[data-catalog-entry]").offsetTop,
            )
            .map((n) => [n.dataset.catalogEntry, n.offsetHeight]),
          overflow: [...document.querySelectorAll("*")]
            .filter(
              (n) =>
                n.clientWidth &&
                n.scrollWidth > n.clientWidth &&
                getComputedStyle(n).overflowX === "auto",
            )
            .map((n) => [
              n.className,
              n.scrollWidth,
              n.clientWidth,
              n.offsetHeight - n.clientHeight,
            ]),
        };
      });
    const before = position === "left" ? null : await snapshot();
    const box = await nav.boundingBox();
    release();
    await page.evaluate(() => document.fonts.ready);
    const neighbor = await area.boundingBox();
    if (before)
      console.log(
        JSON.stringify({
          position,
          box,
          neighbor,
          before,
          after: await snapshot(),
        }),
      );
    const size = axis === "x" ? "width" : "height";
    if (edge === "right" || edge === "bottom") {
      expect(box[axis] + box[size]).toBeCloseTo(neighbor[axis], 1);
    } else {
      expect(neighbor[axis] + neighbor[size]).toBeCloseTo(box[axis], 1);
    }

    for (const [theme, color] of Object.entries(RAIL_LINE_COLORS)) {
      await setTheme(page, theme);
      await expect(nav).toHaveCSS(
        "box-shadow",
        `${color} ${x}px ${y}px 0px 0px inset`,
      );
    }
  });
}

test("B40 paints the title bar mark and uses tokens for the close button", async ({
  page,
}) => {
  await page.emulateMedia({ colorScheme: "light" });
  await page.goto("/#/vault-status");
  const frame = titleBar(page);
  await expect(frame).toBeVisible();
  await setTheme(page, "giay_am");
  const mark = frame.getByText("L", { exact: true });
  await expect(mark).toHaveCSS("background-color", PALETTE.giay_am.logo);
  await expect(mark).toHaveCSS("color", PALETTE.giay_am.logoInk);
  await expect(frame).toHaveCSS(
    "box-shadow",
    "rgba(44, 51, 42, 0.09) 0px -1px 0px 0px inset",
  );

  const expected = await paint(
    page,
    "var(--frame-close)",
    "var(--frame-close-pressed)",
  );
  expect(expected).toEqual(["rgb(177, 58, 43)", "rgb(150, 47, 34)"]);
  const close = frame.getByRole("button", { name: "Đóng" });
  const closePaint = () =>
    close.evaluate(
      (element) => getComputedStyle(element, "::before").backgroundColor,
    );
  await close.hover();
  await expect.poll(closePaint).toBe(expected[0]);
  await page.mouse.down();
  try {
    await expect.poll(closePaint).toBe(expected[1]);
  } finally {
    await page.mouse.move(0, 100);
    await page.mouse.up();
  }
});
