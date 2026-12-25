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

// `sang` dùng đúng bảng màu của `sys` khi Windows sáng (P-B90).
PALETTE.sang = PALETTE.sys;

// `sang` không theo Windows: thử khi máy tối, vì ở máy sáng nó luôn trùng `sys` (P-B90).
const systemScheme = (theme) => (theme === "sang" ? "dark" : "light");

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
    await page.emulateMedia({ colorScheme: systemScheme(theme) });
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
      .soft(current(nav).locator("svg path.spines"))
      .toHaveCSS("fill", "rgb(255, 255, 255)");
    await expect
      .soft(current(nav).locator("svg path.dots"))
      .toHaveCSS("fill", "rgb(224, 174, 138)");
    expect(
      await paint(page, "var(--color-toast)", "var(--color-on-toast)"),
    ).toEqual([colors.toast, colors.toastInk]);
  });
}

async function railItemPaint(item) {
  return item.evaluate((node) => {
    const glyph =
      node.querySelector("path.spines") ?? node.querySelector("path");
    const style = getComputedStyle(glyph);
    return {
      rail: getComputedStyle(node.closest("nav")).backgroundColor,
      fill: getComputedStyle(node).backgroundColor,
      text: getComputedStyle(node.querySelector("[data-nav-label]")).color,
      // Logo mới tô nền đặc (fill) thay cho nét mảnh (stroke) của các icon khác.
      icon: glyph.classList.contains("spines") ? style.fill : style.stroke,
    };
  });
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
    await page.emulateMedia({ colorScheme: systemScheme(theme) });
    await catalog.emulateMedia({ colorScheme: systemScheme(theme) });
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
  await page.goto("/");
  const nav = rail(page);
  const library = current(nav);
  const search = regular(nav);
  const logo = library.locator("svg");
  await expect(logo).toHaveAttribute("viewBox", "0 0 64 64");
  const logoBox = await logo.boundingBox();
  const libraryBox = await library.boundingBox();
  const searchBox = await search.boundingBox();
  const libraryLabel = await library.locator("[data-nav-label]").boundingBox();
  const searchLabel = await search.locator("[data-nav-label]").boundingBox();
  expect([logoBox.width, logoBox.height]).toEqual([28, 28]);
  expect(libraryBox.height).toBeCloseTo(searchBox.height, 1);
  expect(Math.abs(libraryLabel.x - searchLabel.x)).toBeLessThanOrEqual(0.5);

  await page.setViewportSize({ width: 760, height: 600 });
  const compactLibrary = await library.boundingBox();
  const compactLogo = await logo.boundingBox();
  const outer = await nav.boundingBox();
  expect([compactLibrary.width, compactLibrary.height]).toEqual([40, 40]);
  expect([compactLogo.width, compactLogo.height]).toEqual([28, 28]);
  expect(compactLogo.x - compactLibrary.x).toBeCloseTo(
    (compactLibrary.width - compactLogo.width) / 2,
    1,
  );
  expect(compactLogo.y - compactLibrary.y).toBeCloseTo(
    (compactLibrary.height - compactLogo.height) / 2,
    1,
  );
  expect(compactLogo.x).toBeGreaterThanOrEqual(outer.x);
  expect(compactLogo.x + compactLogo.width).toBeLessThanOrEqual(
    outer.x + outer.width,
  );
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

// Mọi biến CSS khai ở :root, cộng `color-scheme`, đọc giá trị đã tính. Bỏ biến riêng của thành phần:
// bản dev nạp kiểu của thành phần dần dần, nên danh sách tên có thể dài thêm giữa hai lần đọc.
async function themeValues(page) {
  return page.evaluate(() => {
    const names = new Set();
    const collect = (rules) => {
      for (const rule of rules) {
        if (rule.selectorText?.startsWith(":root")) {
          for (const name of rule.style) {
            if (name.startsWith("--")) names.add(name);
          }
        }
        if (rule.styleSheet) collect(rule.styleSheet.cssRules);
        if (rule.cssRules) collect(rule.cssRules);
      }
    };
    for (const sheet of document.styleSheets) collect(sheet.cssRules);
    const style = getComputedStyle(document.documentElement);
    return Object.fromEntries(
      ["color-scheme", ...names]
        .sort()
        .map((name) => [name, style.getPropertyValue(name).trim()]),
    );
  });
}

// Mục tiêu P-B90: chọn Sáng khi Windows tối, đổi Windows lúc trang đang mở, rồi về Theo hệ thống.
test("B90 keeps the light theme while the system scheme changes", async ({
  page,
}) => {
  await page.emulateMedia({ colorScheme: "dark" });
  await page.goto("/#/catalog");
  const samples = page
    .locator('[data-catalog-entry="Navbar"]')
    .getByRole("navigation");
  const expectRail = (theme) =>
    expect(samples.first()).toHaveCSS("background-color", PALETTE[theme].rail);
  const choose = async (name) => {
    await page.getByRole("combobox", { name: "Chủ đề" }).click();
    await page.getByRole("option", { name, exact: true }).click();
  };
  const root = page.locator("html");
  await expectRail("dark");

  await choose("Sáng");
  await expect(root).toHaveAttribute("data-chu-de", "sang");
  for (const colorScheme of ["dark", "light", "dark"]) {
    await page.emulateMedia({ colorScheme });
    await expectRail("sang");
    await expect(root).toHaveCSS("color-scheme", "light");
  }

  await choose("Theo hệ thống");
  await expectRail("dark");
  await expect(root).toHaveCSS("color-scheme", "dark");
});

test("B90 gives the light theme every value of sys on a light system", async ({
  page,
}) => {
  await page.emulateMedia({ colorScheme: "light" });
  await page.goto("/#/catalog");
  await expect(page.getByRole("combobox", { name: "Chủ đề" })).toBeVisible();
  const light = await themeValues(page);
  expect(light["color-scheme"]).toBe("light");
  expect(light["--color-bg"]).toBe("#f3f5f2");

  await page.emulateMedia({ colorScheme: "dark" });
  // `sys` vẫn theo Windows và trùng `dark`: khối sáng dùng chung không được thắng khối tối.
  const systemDark = await themeValues(page);
  expect(systemDark).not.toEqual(light);
  await setTheme(page, "dark");
  expect(await themeValues(page)).toEqual(systemDark);

  await setTheme(page, "sang");
  expect(await themeValues(page)).toEqual(light);
});

for (const theme of ["giay_am", "sang"]) {
  test(`B40 uses system surfaces, ink and selection in forced colors (${theme})`, async ({
    page,
    context,
  }) => {
    await page.emulateMedia({ forcedColors: "active", colorScheme: "light" });
    await page.goto("/");
    const nav = rail(page);
    await expect(current(nav)).toHaveAttribute("aria-current", "page");
    await setTheme(page, theme);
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
    await expect
      .soft(current(nav).locator("svg path.spines"))
      .toHaveCSS("fill", onHighlight);
    await expect
      .soft(current(nav).locator("svg path.dots"))
      .toHaveCSS("fill", onHighlight);

    const catalog = await context.newPage();
    await catalog.emulateMedia({
      forcedColors: "active",
      colorScheme: "light",
    });
    await catalog.goto("/#/catalog");
    const ordinary = current(
      catalog.locator(
        '[data-catalog-entry="Navbar"] nav[data-position="right"]',
      ),
    );
    await expect(ordinary).toBeVisible();
    await setTheme(catalog, theme);
    await ordinary.hover();
    await expect(ordinary).toHaveCSS("color", ink);
    await expect
      .soft(ordinary.locator("svg path.spines"))
      .toHaveCSS("fill", ink);
    await expect.soft(ordinary.locator("svg path.dots")).toHaveCSS("fill", ink);

    const status = await context.newPage();
    await status.emulateMedia({
      forcedColors: "active",
      colorScheme: "light",
    });
    await status.goto("/#/vault-status");
    const mark = titleBar(status).locator(".mark");
    await expect(mark).toBeVisible();
    await setTheme(status, theme);
    await expect.soft(mark).toHaveCSS("background-color", canvas);
    await expect.soft(mark.locator("svg path.spines")).toHaveCSS("fill", ink);
    await expect.soft(mark.locator("svg path.dots")).toHaveCSS("fill", ink);
  });
}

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
  sang: "rgba(0, 0, 0, 0)",
  dark: "rgba(0, 0, 0, 0)",
};

for (const [position, [x, y, edge, axis]] of Object.entries(EDGES)) {
  test(`B40 places the ${position} rail line against the page edge`, async ({
    page,
  }) => {
    await page.emulateMedia({ colorScheme: "light" });
    await page.goto(position === "left" ? "/" : "/#/catalog");
    const sample = page.locator('[data-catalog-entry="Navbar"]');
    const nav =
      position === "left"
        ? rail(page)
        : sample.locator(`nav[data-position="${position}"]`);
    const area =
      position === "left" ? page.getByRole("main") : nav.locator("+ div");
    await expect(current(nav)).toBeVisible();
    // Phông của các mục phía trên có thể đổi chiều cao trang Catalog.
    // Đọc cả hai hộp trong cùng một lượt để cuộn trang không xen giữa.
    const [box, neighbor] = await page.evaluate(
      async ([rail, adjacent]) => {
        await document.fonts.ready;
        return [rail, adjacent].map((element) => {
          const { x, y, width, height } = element.getBoundingClientRect();
          return { x, y, width, height };
        });
      },
      [await nav.elementHandle(), await area.elementHandle()],
    );
    const size = axis === "x" ? "width" : "height";
    if (edge === "right" || edge === "bottom") {
      expect(box[axis] + box[size]).toBeCloseTo(neighbor[axis], 1);
    } else {
      expect(neighbor[axis] + neighbor[size]).toBeCloseTo(box[axis], 1);
    }

    for (const [theme, color] of Object.entries(RAIL_LINE_COLORS)) {
      await page.emulateMedia({ colorScheme: systemScheme(theme) });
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
  const mark = frame.locator(".mark");
  const svg = mark.locator("svg");
  await expect(mark).toHaveCSS("background-color", PALETTE.giay_am.logo);
  await expect(svg).toHaveAttribute("viewBox", "0 0 16 16");
  const markBox = await mark.boundingBox();
  const svgBox = await svg.boundingBox();
  expect([markBox.width, markBox.height]).toEqual([22, 22]);
  expect([svgBox.width, svgBox.height]).toEqual([16, 16]);
  await expect(svg.locator("path.spines")).toHaveCSS(
    "fill",
    PALETTE.giay_am.logoInk,
  );
  await expect(svg.locator("path.dots")).toHaveCSS(
    "fill",
    "rgb(224, 174, 138)",
  );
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

// Nghiệm thu P-B92: logo là nút Thư viện, không còn ô Lilikan riêng; Tab từ đầu thanh vào thẳng Thư viện.
test("B92 uses the logo as the single Library button and paints dots per theme", async ({
  page,
}) => {
  await page.goto("/");
  const nav = rail(page);
  await regular(nav).click();
  await expect(regular(nav)).toHaveAttribute("aria-current", "page");
  await expect(current(nav)).toHaveCount(1);
  await expect(nav.getByLabel("Lilikan")).toHaveCount(0);
  await expect(nav.getByRole("img")).toHaveCount(0);

  // Sau khi bấm Tìm kiếm, blur() vẫn giữ điểm bắt đầu Tab tại đó; bấm vùng tiêu đề ngay trước thanh.
  await titleBar(page).locator(".title").click();
  await page.keyboard.press("Tab");
  await expect(current(nav)).toBeFocused();

  for (const [theme, palette] of Object.entries(PALETTE)) {
    await page.emulateMedia({ colorScheme: systemScheme(theme) });
    await setTheme(page, theme);
    await expect(current(nav).locator("svg path.spines"), theme).toHaveCSS(
      "fill",
      palette.ink,
    );
    await expect(current(nav).locator("svg path.dots"), theme).toHaveCSS(
      "fill",
      "rgb(196, 118, 76)",
    );
  }

  await current(nav).locator("svg").click();
  await expect(
    page.getByRole("heading", { name: "Thư viện", exact: true }),
  ).toBeVisible();
  await expect(current(nav)).toHaveAttribute("aria-current", "page");
  for (const theme of Object.keys(PALETTE)) {
    await page.emulateMedia({ colorScheme: systemScheme(theme) });
    await setTheme(page, theme);
    await expect(current(nav).locator("svg path.spines"), theme).toHaveCSS(
      "fill",
      "rgb(255, 255, 255)",
    );
    await expect(current(nav).locator("svg path.dots"), theme).toHaveCSS(
      "fill",
      "rgb(224, 174, 138)",
    );
  }
});

// Nghiệm thu P-B92: đo đủ bốn vị trí của thanh trong Catalog và logo dải tiêu đề trong/ngoài vỏ.
test("B92 renders the logo in all four rail positions and only outside the shell in the title bar", async ({
  page,
}) => {
  await page.goto("/#/catalog");
  const sample = page.locator('[data-catalog-entry="Navbar"]');
  for (const [position, active] of [
    ["left", true],
    ["right", false],
    ["top", true],
    ["bottom", false],
  ]) {
    const nav = sample.locator(`nav[data-position="${position}"]`);
    const library = current(nav);
    const svg = library.locator("svg");
    await expect(nav.getByLabel("Lilikan")).toHaveCount(0);
    await expect(svg).toHaveAttribute("viewBox", "0 0 64 64");
    const box = await svg.boundingBox();
    expect([box.width, box.height], position).toEqual([28, 28]);
    await expect(svg.locator("path.dots"), position).toHaveCSS(
      "fill",
      active ? "rgb(224, 174, 138)" : "rgb(196, 118, 76)",
    );
  }

  await page.goto("/");
  await expect(titleBar(page).locator(".mark")).toHaveCount(0);
  await expect(titleBar(page).locator("svg.logo-mark")).toHaveCount(0);

  await page.goto("/#/vault-status");
  const mark = titleBar(page).locator(".mark");
  await expect(mark).toBeVisible();
  const markBox = await mark.boundingBox();
  const svgBox = await mark.locator("svg").boundingBox();
  expect([markBox.width, markBox.height]).toEqual([22, 22]);
  expect([svgBox.width, svgBox.height]).toEqual([16, 16]);
});
