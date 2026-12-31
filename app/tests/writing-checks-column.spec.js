import { expect, test } from "@playwright/test";
import { borderContrast, SURFACES, THEMES } from "./support/border-contrast.js";
import { paperName } from "./support/paper-name.js";
import { sampleIpc } from "./support/sample-ipc.js";

// Cột Kiểm tra trên bài thật của Soạn thảo (phiếu P-F79): ca 3, 7 đến 10, 12, 15 đến 16.
const SUDDEN =
  "Trời bỗng tối. Đò bỗng nghiêng, nước bỗng dâng. Hạnh bỗng đứng dậy, đèn bỗng tắt.";
const LULLABY = "Ầu ơ, gió đưa cây cải về trời.";
const FEELING =
  "Một cảm giác lạnh buốt. Rồi cảm giác ấm dần. Hết cảm giác đau, thêm cảm giác buồn ngủ.";

const checks = (page) => page.locator("[data-writing-checks]");
const section = (page, id) => page.locator(`[data-check-section="${id}"]`);
const titles = (page) => section(page, "repeat").locator("li b");
const groups = (page) => section(page, "repeat").locator("h4");
const go = (page, title) =>
  checks(page).locator("[data-go]").filter({ hasText: title });
const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const ipcOf = (page) => sampleIpc((run, arg) => page.evaluate(run, arg));
const sent = async (page, command) =>
  (await ipcOf(page).calls()).filter((call) => call.command === command);

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.addInitScript(() => {
    globalThis.lilikanSample = { faults: [], held: [], calls: [] };
  });
});

async function openChecks(page, lines) {
  await page.goto("/");
  await button(page, "+ Tạo Truyện").click();
  await button(page, "Chương mới").click();
  await expect(page.getByRole("textbox", { name: "Vùng viết" })).toBeFocused();
  for (const [index, line] of lines.entries()) {
    if (index > 0) await page.keyboard.press("Enter");
    await page.keyboard.insertText(line);
  }
  await paperName(page).click();
  await page.keyboard.type("Cầu");
  await page.keyboard.press("Enter");
  await button(page, "Kiểm tra").click();
  await expect(section(page, "totals")).toBeVisible();
}

async function dismiss(page, title, scope) {
  await button(checks(page), `Bỏ qua ${title}`).click();
  await button(checks(page), scope).click();
}

async function turnOff(page, ...kinds) {
  await button(checks(page), "Sắp xếp và ẩn").click();
  for (const name of kinds)
    await page
      .locator("[data-check-kinds]")
      .getByRole("checkbox", { name })
      .click();
  await button(checks(page), "Sắp xếp và ẩn").click();
}

test("the marked row stays visibly selected after the pointer leaves", async ({
  page,
}) => {
  await openChecks(page, [SUDDEN]);
  const sudden = go(page, "“bỗng” × 5");
  await expect(sudden).toHaveAttribute(
    "title",
    "Tới chỗ lặp và tô các chỗ trùng",
  );
  const background = () =>
    sudden.evaluate((element) => getComputedStyle(element).backgroundColor);
  const plain = await background();
  await sudden.click();
  await page.mouse.move(5, 5);
  await expect(sudden).toHaveAttribute("aria-pressed", "true");
  expect(await background()).not.toBe(plain);
});

test("phrases come first under their own name, words after", async ({
  page,
}) => {
  await openChecks(page, [LULLABY, LULLABY, SUDDEN]);
  await expect(groups(page)).toHaveText(["Cụm từ lặp lại", "Từ lặp gần nhau"]);
  await expect(titles(page)).toHaveText([
    "“ầu ơ gió đưa cây cải về trời” × 2",
    "“bỗng” × 5",
  ]);
});

test("a two-syllable word is one row, and only phrases turned off uncovers syllables", async ({
  page,
}) => {
  await openChecks(page, [LULLABY, LULLABY, LULLABY, FEELING]);
  await expect(titles(page)).toHaveText([
    "“ầu ơ gió đưa cây cải về trời” × 3",
    "“cảm giác” × 4",
  ]);
  await turnOff(page, "Cụm từ lặp lại");
  await expect(titles(page).first()).toHaveText("“cảm giác” × 4");
  expect(await titles(page).count()).toBeGreaterThan(1);
});

test("nothing left says what was dismissed or turned off, with a way back", async ({
  page,
}) => {
  await openChecks(page, [SUDDEN]);
  const repeat = section(page, "repeat");
  const limits = page.locator("[data-check-limits]");
  await dismiss(page, "“bỗng” × 5", "Chương này");
  await expect(repeat).toContainText(
    "Không còn chỗ nào ngoài 1 chỗ đã bỏ qua.",
  );
  await expect(repeat).not.toContainText("Không có từ nào lặp");
  await turnOff(page, "Từ lặp gần nhau");
  await expect(repeat).toContainText("Đang tắt báo từ lặp");
  await expect(limits).not.toContainText("từ lặp");
  await expect(limits).toContainText("câu quá 40");
  await button(repeat, "Bật lại").click();
  await expect(repeat).not.toContainText("Đang tắt");
  await expect(limits).toContainText("một từ lặp từ 3 lần");
  expect(
    await checks(page).evaluate((element) =>
      element.contains(element.ownerDocument.activeElement),
    ),
  ).toBe(true);
  await turnOff(page, "Từ lặp gần nhau", "Câu và đoạn dài");
  await expect(limits).toHaveCount(0);
});

test("reporting again waits for the dismissal still being written", async ({
  page,
}) => {
  await openChecks(page, [SUDDEN]);
  await ipcOf(page).hold("edCheckDismissalAdd", 1);
  await dismiss(page, "“bỗng” × 5", "Chương này");
  await button(checks(page), "Đã bỏ qua · 1").click();
  await button(checks(page), "Báo lại “bỗng” × 5").click();
  await expect(go(page, "“bỗng” × 5")).toBeVisible();
  expect(await sent(page, "edCheckDismissalRemove")).toHaveLength(0);
  await expect(page.locator("[data-toast]")).not.toContainText(["Báo lại"]);
  await ipcOf(page).release("edCheckDismissalAdd", 1);
  await expect
    .poll(async () => (await sent(page, "edCheckDismissalRemove")).length)
    .toBe(1);
  await expect(go(page, "“bỗng” × 5")).toBeVisible();
  await expect(checks(page).locator("[data-check-dismissed]")).toHaveCount(0);
});

test("a dismissal that never answers becomes an error, and Retry keeps its op_id", async ({
  page,
}) => {
  await openChecks(page, [SUDDEN]);
  await page.clock.install();
  await ipcOf(page).hold("edCheckDismissalAdd", 1);
  await dismiss(page, "“bỗng” × 5", "Chương này");
  await expect(go(page, "“bỗng” × 5")).toHaveCount(0);
  await page.clock.runFor(60_000);
  const failure = page.locator("[data-check-failure]");
  await expect(failure).toContainText("Chưa bỏ qua được “bỗng” × 5.");
  await expect(go(page, "“bỗng” × 5")).toBeVisible();
  await button(failure, "Thử lại").click();
  await expect(failure).toHaveCount(0);
  const [first, second] = await sent(page, "edCheckDismissalAdd");
  expect(second.req.op_id).toBe(first.req.op_id);
});

test("an arrangement that never answers does not block the next one", async ({
  page,
}) => {
  await openChecks(page, [SUDDEN]);
  await page.clock.install();
  await ipcOf(page).hold("cfgLocalSet", 1);
  await turnOff(page, "Câu và đoạn dài");
  await page.clock.runFor(60_000);
  const failure = page.getByText("Chưa nhớ được cách sắp xếp cột Kiểm tra.");
  await expect(failure).toBeVisible();
  await turnOff(page, "Từ lặp gần nhau");
  await expect
    .poll(async () => (await sent(page, "cfgLocalSet")).at(-1)?.req.value)
    .toContain("-word_repeat,phrase_repeat,-long");
  await expect(failure).toHaveCount(0);
});

test("control borders reach 3 : 1 in every theme", async ({ page }) => {
  await openChecks(page, [SUDDEN]);
  const expectBorder = async (control) => {
    for (const { theme, colorScheme } of THEMES) {
      await page.emulateMedia({ colorScheme, forcedColors: "none" });
      await page.locator("html").evaluate((root, value) => {
        root.dataset.chuDe = value;
      }, theme);
      const measured = await borderContrast(control, SURFACES);
      for (const [surface, ratio] of Object.entries(measured))
        expect(
          ratio,
          `${theme}/${colorScheme} on ${surface}`,
        ).toBeGreaterThanOrEqual(3);
    }
  };
  const arrange = button(checks(page), "Sắp xếp và ẩn");
  await button(checks(page), "Bỏ qua “bỗng” × 5").click();
  await page.mouse.move(5, 5);
  await expectBorder(arrange);
  await expectBorder(button(checks(page), "Chỗ này"));
  await arrange.click();
  await page.mouse.move(5, 5);
  await expectBorder(button(checks(page), "Đưa Từ lặp gần nhau xuống"));
});

test("row titles use the body size", async ({ page }) => {
  await openChecks(page, [SUDDEN]);
  const [title, body] = await titles(page)
    .first()
    .evaluate((element) => {
      const probe = element.ownerDocument.createElement("i");
      probe.style.fontSize = "var(--font-size-body)";
      element.append(probe);
      const sizes = [element, probe].map(
        (item) => getComputedStyle(item).fontSize,
      );
      probe.remove();
      return sizes;
    });
  expect(title).toBe(body);
});

test("forced colors keep the goal bar and the profile dots", async ({
  page,
}) => {
  await page.emulateMedia({ forcedColors: "active" });
  await page.goto("/#/p/writing-checks-page");
  const bar = checks(page).locator(".bar");
  await expect(bar).toBeVisible();
  const [track, fill, dot] = await Promise.all(
    [bar, bar.locator("i"), checks(page).locator(".dot").first()].map((item) =>
      item.evaluate((element) => {
        const { borderTopWidth, backgroundColor } = getComputedStyle(element);
        const page = element.ownerDocument.body;
        return {
          border: parseFloat(borderTopWidth),
          filled:
            backgroundColor !== getComputedStyle(page).backgroundColor &&
            backgroundColor !== "rgba(0, 0, 0, 0)",
        };
      }),
    ),
  );
  expect(track.border).toBeGreaterThan(0);
  expect(fill.filled).toBe(true);
  expect(dot.filled || dot.border > 0).toBe(true);
});
