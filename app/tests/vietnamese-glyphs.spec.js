import { expect, test } from "@playwright/test";

const FONT_FAMILY = "Source Serif 4";
const FONT_STYLES = ["normal", "italic"];
const GLYPHS = "ấầắằếềốồẤẦẮẰẾỀỐỒ";
const SAMPLE = "Tiếng, hầu, nắng, bằng, thấy, nhiều, cố, rồi";
const MAX_WIDTH_DELTA_PX = 0.5;

test.beforeEach(async ({ page }) => {
  await page.goto("/");
  await page.getByRole("button", { name: "Truyện mới" }).click();
  await page.getByRole("button", { name: "Chương mới" }).click();
  await expect(page.getByRole("textbox", { name: "Vùng viết" })).toBeFocused();
});

test("the writing area loads Source Serif 4 in both styles", async ({
  page,
}) => {
  const editor = page.getByRole("textbox", { name: "Vùng viết" });
  await page.keyboard.insertText(SAMPLE);
  await editor.press("Enter");
  await editor.press("Control+i");
  await page.keyboard.insertText(SAMPLE.normalize("NFD"));
  await expect(editor.locator("em")).toBeVisible();

  const loadedStyles = await editor.evaluate(async (element, family) => {
    // Buộc tính bố cục sau khi vùng viết có đủ hai kiểu để chờ đúng lượt nạp phông.
    element.getBoundingClientRect();
    await document.fonts.ready;
    return [...document.fonts]
      .filter((face) => face.family === family && face.status === "loaded")
      .map((face) => face.style);
  }, FONT_FAMILY);

  expect([...new Set(loadedStyles)].sort()).toEqual([...FONT_STYLES].sort());
});

// Hồi quy, xanh trên mã cũ với phông dự phòng của Chromium Linux.
test("Vietnamese NFC and NFD have the same width in the writing area", async ({
  page,
}, testInfo) => {
  const editor = page.getByRole("textbox", { name: "Vùng viết" });
  const measurements = await editor.evaluate(
    async (element, { texts, styles }) => {
      const probe = document.createElement("span");
      probe.lang = "vi";
      Object.assign(probe.style, {
        position: "absolute",
        visibility: "hidden",
        whiteSpace: "pre",
        fontFamily: "var(--font-writing)",
      });
      element.after(probe);

      const widthOf = (text) => {
        probe.textContent = text;
        return probe.getBoundingClientRect().width;
      };
      const widths = [];
      for (const style of styles) {
        probe.style.fontStyle = style;
        // Yêu cầu cả hai dạng trước khi đo để phép đo không dùng phông dự phòng lúc đang nạp.
        widthOf(texts.join(" "));
        widthOf(texts.join(" ").normalize("NFD"));
        await document.fonts.ready;

        for (const text of texts) {
          const nfc = widthOf(text.normalize("NFC"));
          const nfd = widthOf(text.normalize("NFD"));
          widths.push({ style, text, nfc, nfd, delta: Math.abs(nfc - nfd) });
        }
      }
      probe.remove();
      return widths;
    },
    { texts: [...GLYPHS, SAMPLE], styles: FONT_STYLES },
  );

  await testInfo.attach("vietnamese-glyph-widths", {
    body: JSON.stringify(measurements, null, 2),
    contentType: "application/json",
  });
  for (const { style, text, nfc, nfd, delta } of measurements) {
    expect.soft(nfc, `${style} ${text}: NFC width`).toBeGreaterThan(0);
    expect.soft(nfd, `${style} ${text}: NFD width`).toBeGreaterThan(0);
    expect
      .soft(delta, `${style} ${text}: NFC ${nfc}px, NFD ${nfd}px`)
      .toBeLessThanOrEqual(MAX_WIDTH_DELTA_PX);
  }
});
