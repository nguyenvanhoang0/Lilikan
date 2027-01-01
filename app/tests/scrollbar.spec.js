// nhóm: ui
import { expect, test } from "@playwright/test";

// Chromium headless tự ẩn thanh mặc định nếu giữ cờ này.
test.use({ launchOptions: { ignoreDefaultArgs: ["--hide-scrollbars"] } });

const root = (page) => page.locator("html");
const probe = (page) => page.getByTestId("scrollbar-probe");

// Tạo vùng tràn trên trang thật để lỗi ở CSS gốc hiện ra ngay cả trước khi catalog có vùng mẫu.
test.beforeEach(async ({ page }) => {
  await page.goto("/#/catalog");
  await page.getByRole("heading", { level: 1 }).waitFor();
  await page.evaluate(() => {
    const region = document.createElement("div");
    region.dataset.testid = "scrollbar-probe";
    region.style.cssText =
      "position:fixed; z-index:10; top:8px; left:8px; width:180px; height:140px; border:3px solid; overflow:auto; background:var(--color-paper)";
    const content = document.createElement("div");
    content.style.cssText = "width:500px; height:500px";
    const button = document.createElement("button");
    button.textContent = "Focus target";
    content.append(button);
    region.append(content);
    document.body.append(region);
  });
});

async function gutter(region) {
  return region.evaluate((element) => {
    const style = getComputedStyle(element);
    const border = (side) =>
      parseFloat(style.getPropertyValue(`border-${side}-width`));
    return [
      element.offsetWidth -
        element.clientWidth -
        border("left") -
        border("right"),
      element.offsetHeight -
        element.clientHeight -
        border("top") -
        border("bottom"),
    ];
  });
}

async function pseudo(region, selector, property) {
  return region.evaluate(
    (element, [selector, property]) =>
      getComputedStyle(
        element,
        `::-webkit-scrollbar-${selector}`,
      ).getPropertyValue(property),
    [selector, property],
  );
}

async function useMode(page, mode) {
  await root(page).evaluate((element, mode) => {
    element.dataset.sb = mode;
  }, mode);
}

async function idleThumbColor(region) {
  return region.evaluate((element) => {
    const swatch = document.createElement("span");
    swatch.style.color =
      "color-mix(in srgb, var(--color-text) 26%, transparent)";
    element.append(swatch);
    const color = getComputedStyle(swatch).color;
    swatch.remove();
    return color;
  });
}

// CSSOM trả trạng thái rê của vùng cuộn cho pseudo-element. Đọc điểm ảnh để thấy màu ngón được vẽ.
async function thumbPixel(region) {
  const screenshot = await region.screenshot();
  return region.evaluate(async (element, base64) => {
    const bytes = Uint8Array.from(atob(base64), (byte) => byte.charCodeAt(0));
    const image = await createImageBitmap(
      new Blob([bytes], { type: "image/png" }),
    );
    const canvas = new OffscreenCanvas(image.width, image.height);
    const context = canvas.getContext("2d");
    context.drawImage(image, 0, 0);
    image.close();
    const border = parseFloat(getComputedStyle(element).borderRightWidth);
    const x = canvas.width - border - 4;
    return Array.from(context.getImageData(x, 20, 1, 1).data);
  }, screenshot.toString("base64"));
}

test("defaults to an eight-pixel gutter on both axes", async ({ page }) => {
  await expect(root(page)).not.toHaveAttribute("data-sb", /.+/);
  expect(await gutter(probe(page))).toEqual([8, 8]);
});

test("uses an eight-pixel corner, a two-pixel thumb border, and no arrow buttons", async ({
  page,
}) => {
  const region = probe(page);
  expect(await pseudo(region, "button", "display")).toBe("none");
  expect(await pseudo(region, "button", "width")).toBe("0px");
  expect(await pseudo(region, "button", "height")).toBe("0px");
  expect(await gutter(region)).toEqual([8, 8]);
  expect(await pseudo(region, "track", "background-color")).toBe(
    "rgba(0, 0, 0, 0)",
  );
  expect(await pseudo(region, "corner", "background-color")).toBe(
    "rgba(0, 0, 0, 0)",
  );
  expect(await pseudo(region, "thumb", "border-top-width")).toBe("2px");
  expect(await pseudo(region, "thumb", "border-radius")).toBe("8px");
  expect(await pseudo(region, "thumb", "background-color")).toBe(
    await idleThumbColor(region),
  );
});

test("keeps both gutters and reveals the hover thumb by pointer or focus", async ({
  page,
}) => {
  const region = probe(page);
  const color = () => pseudo(region, "thumb", "background-color");
  await page.mouse.move(5, 220);
  const visible = await thumbPixel(region);
  await useMode(page, "hover");
  expect(await gutter(region)).toEqual([8, 8]);
  expect(await color()).toBe("rgba(0, 0, 0, 0)");
  const hidden = await thumbPixel(region);
  expect(hidden).not.toEqual(visible);

  await region.hover();
  await expect.poll(() => thumbPixel(region)).toEqual(visible);
  await page.mouse.move(5, 220);
  await expect.poll(() => thumbPixel(region)).toEqual(hidden);
  await region.getByRole("button").focus();
  await expect.poll(() => thumbPixel(region)).toEqual(visible);
});

test("hides both gutters while wheel and keyboard scrolling still work", async ({
  page,
}) => {
  const region = probe(page);
  await useMode(page, "hide");
  expect(await gutter(region)).toEqual([0, 0]);
  await region.hover();
  await page.mouse.wheel(90, 100);
  const offset = (axis) =>
    region.evaluate((element, axis) => element[axis], axis);
  await expect.poll(() => offset("scrollLeft")).toBeGreaterThan(0);
  await expect.poll(() => offset("scrollTop")).toBeGreaterThan(0);
  await region.getByRole("button").focus();
  const before = await offset("scrollTop");
  await page.keyboard.press("End");
  await expect.poll(() => offset("scrollTop")).toBeGreaterThan(before);
});

test("restores both eight-pixel gutters and a visible thumb in forced colors", async ({
  page,
}) => {
  const region = probe(page);
  await page.mouse.move(5, 220);
  await page.emulateMedia({ forcedColors: "active" });
  for (const mode of ["thin", "hide", "hover"]) {
    await useMode(page, mode);
    expect(await gutter(region)).toEqual([8, 8]);
    const color = await pseudo(region, "thumb", "background-color");
    expect(color).toBe(
      await region.evaluate((element) => {
        const swatch = document.createElement("span");
        swatch.style.color = "CanvasText";
        element.append(swatch);
        const text = getComputedStyle(swatch).color;
        swatch.remove();
        return text;
      }),
    );
  }
  await page.emulateMedia({ forcedColors: "none" });
  await expect(root(page)).toHaveAttribute("data-sb", "hover");
  expect(await gutter(region)).toEqual([8, 8]);
  expect(await pseudo(region, "thumb", "background-color")).toBe(
    "rgba(0, 0, 0, 0)",
  );
});

test("applies root modes to nested scrollers and reveals each hovered or focused thumb", async ({
  page,
}) => {
  const outer = probe(page);
  await outer.evaluate((element) => {
    const nested = document.createElement("div");
    nested.dataset.testid = "nested-scrollbar-probe";
    nested.style.cssText = "width:100px; height:90px; overflow:auto";
    const content = document.createElement("div");
    content.style.cssText = "width:300px; height:200px";
    const button = document.createElement("button");
    button.textContent = "Inner focus target";
    content.append(button);
    nested.append(content);
    element.firstElementChild.append(nested);
  });
  const nested = page.getByTestId("nested-scrollbar-probe");
  const viewportGutter = () =>
    root(page).evaluate((element) => innerWidth - element.clientWidth);
  for (const [mode, size] of [
    ["thin", 8],
    ["hover", 8],
    ["hide", 0],
  ]) {
    await useMode(page, mode);
    expect(await gutter(outer)).toEqual([size, size]);
    expect(await gutter(nested)).toEqual([size, size]);
    expect(await viewportGutter()).toBe(size);
  }

  await page.mouse.move(5, 220);
  await useMode(page, "thin");
  const outerVisible = await thumbPixel(outer);
  const innerVisible = await thumbPixel(nested);
  await useMode(page, "hover");
  const innerHidden = await thumbPixel(nested);
  expect(innerHidden).not.toEqual(innerVisible);

  await nested.hover();
  await expect.poll(() => thumbPixel(nested)).toEqual(innerVisible);
  await outer.hover({ position: { x: 150, y: 60 } });
  await expect.poll(() => thumbPixel(outer)).toEqual(outerVisible);
  await expect.poll(() => thumbPixel(nested)).toEqual(innerHidden);
  await nested.getByRole("button").focus();
  await expect.poll(() => thumbPixel(nested)).toEqual(innerVisible);
});

test("normalizes an unknown mode to thin and changes without reloading", async ({
  page,
}) => {
  const region = probe(page);
  const modes = await page.evaluate(async () => {
    const { applyScrollbar } = await import("/src/lib/ui/token/appearance.ts");
    if (!applyScrollbar) return null;
    window.scrollbarTestDocument = true;
    const root = document.documentElement;
    applyScrollbar("hide");
    const hide = root.dataset.sb;
    applyScrollbar("unknown");
    return { hide, fallback: root.dataset.sb };
  });
  expect(modes).toEqual({ hide: "hide", fallback: "thin" });
  expect(await gutter(region)).toEqual([8, 8]);
  expect(await page.evaluate(() => window.scrollbarTestDocument)).toBe(true);
});

test("shows a scrollable catalog sample in all six themes without widening a narrow window", async ({
  page,
}) => {
  await probe(page).evaluate((element) => element.remove());
  await page.setViewportSize({ width: 360, height: 780 });
  await page.emulateMedia({ colorScheme: "light" });
  const sample = page.getByRole("region", { name: "Thanh cuộn" });
  const modes = page.getByRole("group", { name: "Thanh cuộn" });
  const themes = page.getByRole("combobox", { name: "Chủ đề" });
  await expect(
    modes.getByRole("radio", { name: "Gọn", exact: true }),
  ).toBeChecked();
  await expect(themes).toHaveAttribute("aria-expanded", "false");
  const options = page.getByRole("listbox", { name: "Chủ đề" });
  const names = ["Theo hệ thống", "Sáng", "Ngà", "Đồng cỏ", "Giấy ấm", "Tối"];
  const colors = new Map();
  for (const name of names) {
    await themes.click();
    await expect(options.getByRole("option")).toHaveText(names);
    await options.getByRole("option", { name, exact: true }).click();
    // `sang` không theo Windows: thử khi máy tối, vì ở máy sáng nó luôn trùng `sys` (P-B90).
    await page.emulateMedia({
      colorScheme: name === "Sáng" ? "dark" : "light",
    });
    expect(await gutter(sample)).toEqual([8, 8]);
    colors.set(name, await pseudo(sample, "thumb", "background-color"));
  }
  expect(colors.get("Sáng")).toBe(colors.get("Theo hệ thống"));
  expect(new Set(colors.values()).size).toBe(names.length - 1);
  await modes.getByRole("radio", { name: "Hiện khi rê", exact: true }).check();
  await expect(root(page)).toHaveAttribute("data-sb", "hover");
  await modes.getByRole("radio", { name: "Ẩn", exact: true }).check();
  await expect(root(page)).toHaveAttribute("data-sb", "hide");
  expect(await gutter(sample)).toEqual([0, 0]);
  const viewport = await root(page).evaluate((element) => [
    element.scrollWidth,
    element.clientWidth,
  ]);
  expect(viewport[0]).toBe(viewport[1]);
});
