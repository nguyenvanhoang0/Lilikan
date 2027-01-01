// nhóm: writing-checks, tool-rail
import { expect, test } from "@playwright/test";
import { borderContrast, SURFACES, THEMES } from "./support/border-contrast.js";
import { paperName } from "./support/paper-name.js";
import { sampleIpc } from "./support/sample-ipc.js";

// Cột Kiểm tra trên bài thật của Soạn thảo (phiếu P-F79): ca 1 đến 4b, 6 đến 10, 12, 13, 15 đến 16, 18 đến 21.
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

const editor = (page) => page.getByRole("textbox", { name: "Vùng viết" });
const hits = (page) => page.locator(".check-hit");
const here = (page) => page.locator(".check-here");
const walk = (page) => checks(page).locator("[data-check-walk]");

// Ghi đè chữ đang tô thứ `index`, như tác giả bôi đen rồi gõ.
async function rewrite(page, index, text) {
  await hits(page)
    .nth(index)
    .evaluate((element) => {
      element.ownerDocument.defaultView
        .getSelection()
        .selectAllChildren(element);
      element.closest("[contenteditable]").focus();
    });
  await page.keyboard.insertText(text);
}

// Mỗi chỗ «bỗng» ở một đoạn, cách nhau quá một màn hình.
const TALL = [
  "Trời bỗng tối.",
  "Đò bỗng nghiêng.",
  "Nước bỗng dâng.",
  "Đèn bỗng tắt.",
].flatMap((line) => [line, ...Array.from({ length: 24 }, () => "")]);

test("the walk goes through every place, wraps at both ends and keeps focus in the column", async ({
  page,
}) => {
  await openChecks(page, TALL);
  const row = go(page, "“bỗng” × 4");
  await row.click();
  await expect(walk(page)).toContainText("1 / 4");
  await expect(here(page)).toHaveCount(1);
  const next = button(walk(page), "Chỗ sau");
  const placeOf = () =>
    here(page).evaluate((element) =>
      [...element.ownerDocument.querySelectorAll(".check-hit")].findIndex(
        (hit) => hit.contains(element) || element.contains(hit),
      ),
    );
  for (const [text, index] of [
    ["2 / 4", 1],
    ["3 / 4", 2],
    ["4 / 4", 3],
    ["1 / 4", 0],
  ]) {
    await next.click();
    await expect(walk(page)).toContainText(text);
    expect(await placeOf()).toBe(index);
    await expect(here(page)).toBeInViewport();
    await expect(next).toBeFocused();
  }
  await button(walk(page), "Chỗ trước").click();
  await expect(walk(page)).toContainText("4 / 4");
  await row.click();
  await expect(walk(page)).toHaveCount(0);
  await expect(hits(page)).toHaveCount(0);
});

test("the place being visited stands out from the others, on the sample page too", async ({
  page,
}) => {
  await page.goto("/#/p/writing-checks-page");
  await go(page, "“nhìn” × 4").click();
  await expect(here(page)).toHaveCount(1);
  const color = (locator) =>
    locator.evaluate((element) => getComputedStyle(element).backgroundColor);
  expect(await color(here(page))).not.toBe(await color(hits(page).last()));
});

test("the row being walked stays while its places are rewritten, until none is left", async ({
  page,
}) => {
  await openChecks(page, [
    "Có gió mát.",
    "Rồi gió lặng, và gió nổi.",
    "Hết gió.",
  ]);
  await page.clock.install();
  const row = go(page, "“gió” × 4");
  await row.click();
  await button(walk(page), "Chỗ sau").click();
  await expect(walk(page)).toContainText("2 / 4");

  // Sửa chỗ đang đứng rồi thêm một chỗ: còn hai, dưới số lần báo mà dòng vẫn ở lại.
  await rewrite(page, 1, "bão");
  await expect(walk(page)).toContainText("còn 3 chỗ");
  await rewrite(page, 0, "nắng");
  await page.clock.runFor(1000);
  await expect(walk(page)).toContainText("còn 2 chỗ");
  const kept = checks(page).locator('[data-go][aria-pressed="true"]');
  await expect(kept).toContainText("“gió”");
  await button(walk(page), "Chỗ sau").click();
  await expect(walk(page)).toContainText("1 / 2");
  await expect(here(page)).toHaveText("gió");

  // Chữ gõ thêm không tự vào lượt đang đi.
  await editor(page).locator("p").last().click();
  await page.keyboard.press("End");
  await page.keyboard.insertText(" Lại gió.");
  await page.clock.runFor(1000);
  await expect(walk(page)).toContainText("1 / 2");

  await rewrite(page, 0, "mưa");
  await rewrite(page, 0, "mưa");
  await expect(walk(page)).toContainText("Đã sửa hết");
  await expect(button(walk(page), "Chỗ sau")).toHaveCount(0);
  await page.clock.runFor(1000);
  await expect(walk(page)).toContainText("Đã sửa hết");
  await page.clock.runFor(8000);
  await expect(walk(page)).toHaveCount(0);
  await expect(kept).toHaveCount(0);
});

test("focus goes to the next row when the finished row leaves", async ({
  page,
}) => {
  await openChecks(page, ["Có gió, gió, gió. Rồi mưa, mưa, mưa, mưa."]);
  await page.clock.install();
  const titles = await checks(page).locator("[data-go] b").allTextContents();
  const row = go(page, titles[0]);
  await row.click();
  const total = await hits(page).count();
  for (let left = total; left > 0; left -= 1) await rewrite(page, 0, "ấy");
  await expect(walk(page)).toContainText("Đã sửa hết");
  await page.clock.runFor(1000);
  await checks(page).locator('[data-go][aria-pressed="true"]').focus();
  await page.clock.runFor(9000);
  await expect(walk(page)).toHaveCount(0);
  await expect(checks(page).locator("[data-go]").first()).toBeFocused();
});

test("the row leaves on Escape, on another row and when its kind is turned off", async ({
  page,
}) => {
  await openChecks(page, [SUDDEN, LULLABY, LULLABY]);
  const sudden = go(page, "“bỗng” × 5");
  await sudden.click();
  await go(page, "“ầu ơ").click();
  await expect(walk(page)).toHaveCount(1);
  await expect(walk(page)).toContainText("1 / 2");
  await page.keyboard.press("Escape");
  await expect(walk(page)).toHaveCount(0);
  await sudden.click();
  await expect(walk(page)).toContainText("1 / 5");
  await turnOff(page, "Từ lặp gần nhau");
  await expect(walk(page)).toHaveCount(0);
  await expect(sudden).toHaveCount(0);
  await expect(hits(page)).toHaveCount(0);
});

test("opening another Chapter ends the walk without saying everything is fixed", async ({
  page,
}) => {
  await openChecks(page, [SUDDEN]);
  await go(page, "“bỗng” × 5").click();
  await expect(walk(page)).toContainText("1 / 5");
  await page.getByRole("link", { name: /^(← |Về )/ }).click();
  await button(page, "Chương mới").click();
  await expect(editor(page)).toHaveText("");
  if ((await checks(page).count()) === 0)
    await button(page, "Kiểm tra").click();
  await expect(walk(page)).toHaveCount(0);
  await expect(checks(page)).not.toContainText("Đã sửa hết");
});

async function showStatusItem(page, name) {
  await button(page, "Mục trên thanh trạng thái").click();
  await page.getByRole("menuitemcheckbox", { name, exact: true }).click();
  await page.keyboard.press("Escape");
}

test("the expected Chapter length shows in the column, and the status bar item opens it", async ({
  page,
}) => {
  await openChecks(page, [Array(200).fill("tre").join(" ")]);
  await expect(section(page, "totals")).toContainText(
    "Dự kiến 2.000 tiếng · 10 %",
  );
  await expect(checks(page).locator(".bar")).toBeVisible();
  await button(page, "Kiểm tra").click();
  await expect(checks(page)).toHaveCount(0);
  await showStatusItem(page, "Độ dài Chương dự kiến");
  const goal = page.locator('[data-status-item="chapter_goal"]');
  await expect(goal).toHaveText("10 % độ dài dự kiến");
  await expect(goal.getByRole("button")).toHaveAttribute(
    "title",
    "200 / 2.000 tiếng · độ dài Chương dự kiến",
  );
  await goal.getByRole("button").click();
  await expect(checks(page)).toBeVisible();
});

test("a profile row says which paragraphs name it", async ({ page }) => {
  await page.goto("/#/p/writing-checks-page");
  const row = section(page, "wiki")
    .locator("li")
    .filter({ has: page.locator("b", { hasText: /^Hạnh ·/ }) });
  await expect(row.locator("small")).toHaveText(/^Nhân vật · đoạn \d/);
});

// Đặt ngôn ngữ của Chương đang mở ở kho mẫu rồi mở lại app.
async function reopenAs(page, language) {
  const doc = (await sent(page, "edDocOpen")).at(-1).req.doc_id;
  await page.addInitScript(
    ([id, tag]) => {
      globalThis.lilikanSample.languages = { [id]: tag };
    },
    [doc, language],
  );
  await page.waitForTimeout(500);
  await page.reload();
  await expect(editor(page)).toBeVisible();
}

test("an English Chapter is checked and counted in English", async ({
  page,
}) => {
  await openChecks(page, [
    "The boat left the shore and the river took the light and the wind.",
  ]);
  await reopenAs(page, "en");
  await expect(editor(page)).toHaveAttribute("lang", "en");
  if ((await checks(page).count()) === 0)
    await button(page, "Kiểm tra").click();
  await expect(section(page, "totals")).toContainText("2.000 từ");
  await expect(section(page, "repeat").locator("li")).toHaveCount(0);
  await expect(page.locator('[data-status-item="words"]')).toHaveText("14 từ");
});

test("the middle spellcheck choice underlines every version but the Vietnamese one", async ({
  page,
}) => {
  await openChecks(page, [SUDDEN]);
  const chapter = await page.evaluate(() => globalThis.location.hash);
  await page.goto("/#/settings");
  await page
    .locator("[data-settings-general] nav button")
    .filter({ hasText: "Soạn thảo" })
    .click();
  await page
    .getByRole("radiogroup", { name: "Gạch chân lỗi chính tả" })
    .getByRole("radio", { name: "Trừ bản tiếng Việt" })
    .click();
  await page.evaluate((hash) => (globalThis.location.hash = hash), chapter);
  await expect(editor(page)).toHaveAttribute("spellcheck", "false");
  await reopenAs(page, "en");
  await expect(editor(page)).toHaveAttribute("spellcheck", "true");
});

async function openWindow(page) {
  await page.getByRole("button", { name: "Lệnh của bảng Kiểm tra" }).click();
  await page.getByRole("menuitem", { name: "Mở cửa sổ lớn" }).click();
  await expect(page.getByRole("dialog")).toBeVisible();
}
const inColumn = (page) => page.locator("[data-tool-body]");

test("18 a row pressed in the large window is marked after it closes, with the focus on that row", async ({
  page,
}) => {
  await openChecks(page, [SUDDEN]);
  await openWindow(page);
  await go(page.getByRole("dialog"), "“bỗng” × 5").click();
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await expect(hits(page)).toHaveCount(5);
  const row = inColumn(page)
    .locator("[data-go]")
    .filter({ hasText: "“bỗng” × 5" });
  await expect(row).toBeFocused();
  await expect(row).toHaveAttribute("aria-pressed", "true");
  await expect(inColumn(page)).toContainText("1 / 5");
});

test("18 what is marked survives opening and closing the large window", async ({
  page,
}) => {
  await openChecks(page, [SUDDEN]);
  await go(page, "“bỗng” × 5").click();
  await expect(hits(page)).toHaveCount(5);
  await openWindow(page);
  await expect(hits(page)).toHaveCount(5);
  await page.keyboard.press("Escape");
  await expect(page.getByRole("dialog")).toBeHidden();
  await expect(hits(page)).toHaveCount(5);
  await expect(inColumn(page)).toContainText("1 / 5");
  // Đóng cả cột thì thôi tô.
  await button(page, "Kiểm tra").click();
  await expect(hits(page)).toHaveCount(0);
});

test("19 a failed dismissal is told right under its row", async ({ page }) => {
  await openChecks(page, [SUDDEN, FEELING]);
  await ipcOf(page).fail("edCheckDismissalAdd", 1, "db.busy");
  await dismiss(page, "“cảm giác” × 4", "Chương này");
  const row = checks(page).locator("[data-check-row]").filter({
    hasText: "“cảm giác” × 4",
  });
  const failure = page.locator("[data-check-failure]");
  await expect(failure).toHaveCount(1);
  await expect(row.locator("[data-check-failure]")).toContainText(
    "Chưa bỏ qua được “cảm giác” × 4.",
  );
  // Dòng không còn trên màn thì câu lỗi lên đầu cột.
  await turnOff(page, "Từ lặp gần nhau");
  await expect(row).toHaveCount(0);
  await expect(failure).toBeVisible();
  await button(failure, "Thử lại").click();
  await expect(failure).toHaveCount(0);
  await expect(button(checks(page), "Đã bỏ qua · 1")).toBeVisible();
});

test("19 a failed report-again is told under its row in the dismissed list", async ({
  page,
}) => {
  await openChecks(page, [SUDDEN]);
  await dismiss(page, "“bỗng” × 5", "Chương này");
  await button(checks(page), "Đã bỏ qua · 1").click();
  await ipcOf(page).fail("edCheckDismissalRemove", 1, "db.busy");
  await button(checks(page), "Báo lại “bỗng” × 5").click();
  await expect(
    page.locator("[data-check-dismissed] li [data-check-failure]"),
  ).toContainText("Chưa báo lại được “bỗng” × 5.");
  await expect(page.locator("[data-check-failure]")).toHaveCount(1);
});

test("20 a read-only vault arranges the column for the session and writes nothing", async ({
  page,
}) => {
  await openChecks(page, [SUDDEN]);
  const { hash } = new URL(page.url());
  await page.goto(`/?vault=read-only${hash}`);
  await button(page, "Kiểm tra").click();
  await expect(go(page, "“bỗng” × 5")).toBeVisible();
  await turnOff(page, "Từ lặp gần nhau");
  await expect(go(page, "“bỗng” × 5")).toHaveCount(0);
  await expect(checks(page)).toContainText("Đang tắt báo từ lặp");
  await expect(button(inColumn(page), "Thử lại")).toHaveCount(0);
  expect(await sent(page, "cfgLocalSet")).toHaveLength(0);
  await button(page, "Kiểm tra").click();
  await button(page, "Kiểm tra").click();
  await expect(checks(page)).toContainText("Đang tắt báo từ lặp");
});

async function openFailing(page, command) {
  await openChecks(page, [SUDDEN]);
  await button(page, "Kiểm tra").click();
  const at = (await sent(page, command)).length + 1;
  await ipcOf(page).fail(command, at, "db.busy");
  await ipcOf(page).fail(command, at + 1, "db.busy");
  await button(page, "Kiểm tra").click();
  return at;
}

async function retryTwice(page, scope, command, at) {
  const again = button(scope, "Thử lại");
  await again.focus();
  await page.keyboard.press("Enter");
  await expect
    .poll(async () => (await sent(page, command)).length)
    .toBe(at + 1);
  await expect(again).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(again).toHaveCount(0);
  await expect(button(checks(page), "Sắp xếp và ẩn")).toBeFocused();
}

test("21 failing to read Wiki names is told inside Từ khóa Wiki", async ({
  page,
}) => {
  const at = await openFailing(page, "wikiProfileList");
  const wiki = section(page, "wiki");
  await expect(wiki).toContainText("Chưa đọc được tên trong Wiki.");
  await expect(button(inColumn(page), "Thử lại")).toHaveCount(1);
  await expect(go(page, "“bỗng” × 5")).toBeVisible();
  await retryTwice(page, wiki, "wikiProfileList", at);
});

test("21 failing to read what was dismissed keeps the counts and 16 px between parts", async ({
  page,
}) => {
  // Bài khác đang giữ sổ thì điều đã bỏ qua của bài này chưa đọc được lần nào.
  await page.addInitScript(() => {
    globalThis.lilikanSample.faults.push(
      { command: "edCheckDismissalList", callNumber: 1, code: "db.busy" },
      { command: "edCheckDismissalList", callNumber: 2, code: "db.busy" },
    );
  });
  await openChecks(page, [SUDDEN]);
  await expect(section(page, "totals")).toContainText("Tiếng 16");
  await expect(section(page, "repeat")).toContainText(
    "Chưa báo ở đây vì chưa đọc được các điều đã bỏ qua.",
  );
  const part = checks(page).locator("[data-check-dismissed]");
  await expect(part).toContainText("Chưa đọc được các điều đã bỏ qua.");
  const gap = await part.evaluate(
    (element) =>
      element.getBoundingClientRect().top -
      element.previousElementSibling.getBoundingClientRect().bottom,
  );
  expect(Math.round(gap)).toBe(16);
  await retryTwice(page, part, "edCheckDismissalList", 1);
  await expect(go(page, "“bỗng” × 5")).toBeVisible();
});
