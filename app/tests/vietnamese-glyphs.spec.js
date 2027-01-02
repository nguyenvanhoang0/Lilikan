// nhóm: ui
import { expect, test } from "@playwright/test";
import { createHash } from "node:crypto";
import { readFile, readdir } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { build } from "vite";

const FONT_FAMILY = "Source Serif 4";
const FONT_STYLES = ["normal", "italic"];
const GLYPHS = "ấầắằếềốồẤẦẮẰẾỀỐỒ";
const SAMPLE = "Tiếng, hầu, nắng, bằng, thấy, nhiều, cố, rồi";
const MAX_WIDTH_DELTA_PX = 0.5;
// SHA-256 của LICENSE.md ở tag Adobe 4.004, dùng LF và bỏ khoảng trắng cuối dòng.
const ADOBE_OFL_SHA256 =
  "f7ad9da94f0388be99eb4062221badb63687354d4d75862409aebb5da59f594b";

async function openWritingArea(page) {
  await page.goto("/");
  await page.getByRole("button", { name: "+ Tạo Truyện", exact: true }).click();
  await page.getByRole("button", { name: "Chương mới" }).click();
  const editor = page.getByRole("textbox", { name: "Vùng viết" });
  await expect(editor).toBeFocused();
  return editor;
}

test("the production build ships the six Source Serif 4 fonts with the Adobe OFL", async ({}, testInfo) => {
  const root = fileURLToPath(new URL("../", import.meta.url));
  const outDir = testInfo.outputPath("dist");
  await build({ root, build: { outDir, emptyOutDir: true }, logLevel: "warn" });

  const assets = await readdir(join(outDir, "assets"));
  const fonts = assets.filter(
    (name) => name.startsWith("source-serif-4-") && name.endsWith(".woff2"),
  );
  expect(fonts).toHaveLength(6);
  for (const subset of ["latin", "latin-ext", "vietnamese"]) {
    for (const style of FONT_STYLES) {
      const prefix = `source-serif-4-${subset}-wght-${style}-`;
      expect(fonts.filter((name) => name.startsWith(prefix))).toHaveLength(1);
    }
  }

  const notice = await readFile(join(outDir, "THIRD-PARTY-NOTICES.txt"));
  const license = await readFile(join(root, "src/lib/ui/token/fonts/OFL.txt"));
  expect(notice.equals(license), "shipped notice matches OFL.txt").toBe(true);
  const digest = createHash("sha256")
    .update(notice.toString("utf8").replaceAll("\r\n", "\n"))
    .digest("hex");
  expect(digest, "full Adobe 4.004 license and copyright").toBe(
    ADOBE_OFL_SHA256,
  );
});

test("the writing area loads Source Serif 4 in both styles", async ({
  page,
}) => {
  const editor = await openWritingArea(page);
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
  const editor = await openWritingArea(page);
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
