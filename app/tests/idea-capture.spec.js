// nhóm: idea-capture
import { expect, test } from "@playwright/test";

// Ghi ý nhanh, Duyệt nhanh và bảng Ý tưởng trên dữ liệu mẫu (phiếu P-B69).

const STORY = "Mùa gió chướng";
const CONFLICT = "case=undo_conflict";

const editor = (page) => page.getByRole("textbox", { name: "Vùng viết" });
const quickBox = (page) => page.locator("[data-quick-idea]");
const quickField = (page) =>
  page.getByRole("textbox", { name: "Ghi ý nhanh", exact: true });
const count = (page) => page.locator("output");
const card = (page) => page.locator("[data-triage-card]");
const cardTitle = (page) => card(page).getByRole("heading");
const meta = (page) => page.getByRole("status").filter({ hasText: " / " });
const button = (page, name) => page.getByRole("button", { name, exact: true });
const toast = (page) => page.locator("[data-toast]");
const frame = (page) => page.locator("[data-feature-frame]");
const idea = (page, title) =>
  page.locator("[data-idea]").filter({ hasText: title });
const scopeFilter = (page) =>
  page.locator("[data-scope]").getByRole("combobox");

async function open(page, view, query = "") {
  await page.goto(`/#/p/${view}${query ? `?${query}` : ""}`);
  await expect(frame(page)).toBeVisible();
  // Phông tới sau lúc đo thì chữ xuống dòng lại, số đo cũ không còn đúng.
  await page.evaluate(() => globalThis.document.fonts.ready);
}

// Mở từ danh mục `#/p` để có nơi mà «Dừng và lưu vị trí» quay về.
async function openFromList(page) {
  await page.goto("/#/p");
  await page
    .getByRole("link", { name: /Duyệt nhanh/ })
    .first()
    .click();
  await expect(card(page)).toBeVisible();
}

async function pick(page, trigger, name) {
  await trigger.click();
  await page.getByRole("option", { name }).click();
}

// Đặt con trỏ (hoặc vùng chọn) theo chữ trong bài, qua vùng chọn của trình duyệt.
async function select(page, from, to = from) {
  await editor(page).focus();
  await editor(page).evaluate(
    (root, [start, end]) => {
      const locate = ({ paragraph, offset }) => {
        const element = root.querySelectorAll("p")[paragraph];
        const text = element.firstChild;
        return [text, offset < 0 ? text.length + 1 + offset : offset];
      };
      root.ownerDocument
        .getSelection()
        .setBaseAndExtent(...locate(start), ...locate(end));
    },
    [from, to],
  );
  // ProseMirror đọc vùng chọn ở `selectionchange`.
  await page.waitForTimeout(50);
}

const selectedText = (page) =>
  page.evaluate(() => globalThis.getSelection().toString());

// Khung của dòng chữ đang có con trỏ, đo từ vùng chọn của trình duyệt trước khi mở ô.
const caretRect = (page) =>
  page.evaluate(() => {
    const range = globalThis.getSelection().getRangeAt(0).cloneRange();
    range.collapse(false);
    const { top, bottom, left } = range.getBoundingClientRect();
    return { top, bottom, left };
  });

// Ghép chữ như bộ gõ Telex: phím trong lúc ghép thuộc về bộ gõ.
async function compose(page, input, text) {
  const session = await page.context().newCDPSession(page);
  await input.focus();
  await session.send("Input.imeSetComposition", {
    text,
    selectionStart: text.length,
    selectionEnd: text.length,
  });
  await imeKey(input, "Enter");
  return () => session.send("Input.insertText", { text });
}

const imeKey = (input, key) =>
  input.dispatchEvent("keydown", {
    key,
    keyCode: 229,
    isComposing: true,
    bubbles: true,
  });

async function expectNoSidewaysScroll(page) {
  const extra = await page.evaluate(
    () =>
      document.querySelector("[data-scroll-pane]").scrollWidth -
      document.querySelector("[data-scroll-pane]").clientWidth,
  );
  expect(extra).toBeLessThanOrEqual(0);
}

async function expectBigTargets(root) {
  const small = await root
    .locator("button, input:not([type=radio]), a, label")
    .evaluateAll((items) =>
      items
        .map((item) => ({ box: item.getBoundingClientRect(), item }))
        .filter(
          ({ box }) => box.width > 0 && (box.width < 24 || box.height < 24),
        )
        .map(({ item }) => item.outerHTML),
    );
  expect(small).toEqual([]);
}

test.describe("quick idea", () => {
  test("saving returns the caret and raises the count", async ({ page }) => {
    await open(page, "idea-quick-sample");
    await expect(count(page)).toHaveText("Ý tưởng · 17");
    await select(page, { paragraph: 1, offset: 7 });
    await page.keyboard.press("Control+Shift+I");
    await expect(quickField(page)).toBeFocused();
    await expect(quickField(page)).toHaveAttribute(
      "placeholder",
      "Ghi một dòng",
    );
    await page.keyboard.type("Đèn tắt đúng lúc triều lên");
    await page.keyboard.press("Enter");
    await expect(quickBox(page)).toBeHidden();
    await expect(editor(page)).toBeFocused();
    await expect(count(page)).toHaveText("Ý tưởng · 18");
    await page.keyboard.type("XYZ");
    await expect(editor(page).locator("p").nth(1)).toHaveText(
      /^Khi ngọXYZn đèn tắt/,
    );
  });

  test("saving and cancelling both restore a selected range", async ({
    page,
  }) => {
    await open(page, "idea-quick-sample");
    for (const finish of ["Enter", "Escape"]) {
      await select(
        page,
        { paragraph: 0, offset: 5 },
        { paragraph: 1, offset: 8 },
      );
      const before = await selectedText(page);
      expect(before.length).toBeGreaterThan(20);
      await page.keyboard.press("Control+Shift+I");
      await page.keyboard.type("một ý");
      await page.keyboard.press(finish);
      await expect(editor(page)).toBeFocused();
      expect(await selectedText(page)).toBe(before);
      // Ctrl+Shift+I của vùng viết vốn là In nghiêng: không được đổi định dạng chữ đang bôi.
      await expect(editor(page).locator("em")).toHaveCount(0);
    }
    await expect(count(page)).toHaveText("Ý tưởng · 18");
  });

  for (const theme of ["light", "dark"])
    test(
      `the hint inside the field stays readable: ${theme}`,
      { tag: theme === "light" ? [] : "@lap" },
      async ({ page }) => {
        await page.emulateMedia({ colorScheme: theme });
        await open(page, "idea-panel-sample");
        const [hint, muted] = await quickField(page).evaluate((input) => [
          globalThis.getComputedStyle(input, "::placeholder").color,
          globalThis.getComputedStyle(
            input.parentElement.querySelector("small"),
          ).color,
        ]);
        expect(hint).toBe(muted);
      },
    );

  test("a blank line is refused at the field", async ({ page }) => {
    await open(page, "idea-quick-sample");
    await select(page, { paragraph: 0, offset: 3 });
    await page.keyboard.press("Control+Shift+I");
    await page.keyboard.type("   ");
    await page.keyboard.press("Enter");
    await expect(quickBox(page)).toContainText("Nhập ít nhất một chữ.");
    await expect(quickField(page)).toHaveAttribute("aria-invalid", "true");
    await page.keyboard.type("a");
    await expect(quickBox(page)).not.toContainText("Nhập ít nhất một chữ.");
    await expect(count(page)).toHaveText("Ý tưởng · 17");
  });

  test("Enter and Escape belong to the input method while composing", async ({
    page,
  }) => {
    await open(page, "idea-quick-sample");
    await select(page, { paragraph: 0, offset: 3 });
    await page.keyboard.press("Control+Shift+I");
    const commit = await compose(page, quickField(page), "triều");
    await imeKey(quickField(page), "Escape");
    await expect(quickBox(page)).toBeVisible();
    await expect(count(page)).toHaveText("Ý tưởng · 17");
    await commit();
    await expect(quickField(page)).toHaveValue("triều");
    await page.keyboard.press("Enter");
    await expect(quickBox(page)).toBeHidden();
    await expect(count(page)).toHaveText("Ý tưởng · 18");
  });

  test("clicking elsewhere keeps the text for the next time", async ({
    page,
  }) => {
    await open(page, "idea-quick-sample");
    await select(page, { paragraph: 0, offset: 3 });
    await page.keyboard.press("Control+Shift+I");
    await page.keyboard.type("chưa xong");
    await editor(page).locator("p").last().click();
    await expect(quickBox(page)).toBeHidden();
    await page.keyboard.press("Control+Shift+I");
    await expect(quickField(page)).toHaveValue("chưa xong");
    await page.keyboard.press("Escape");
    await page.keyboard.press("Control+Shift+I");
    await expect(quickField(page)).toHaveValue("");
  });

  test("the menu opens the same box; Escape returns to its button", async ({
    page,
  }) => {
    await open(page, "idea-quick-sample");
    const tools = button(page, "Thêm công cụ");
    await expect(tools.locator("svg")).toHaveCount(1);
    await tools.click();
    await page.keyboard.press("Escape");
    await expect(tools).toBeFocused();
    await tools.click();
    await page.getByRole("menuitem", { name: /Ghi ý nhanh/ }).click();
    await expect(quickField(page)).toBeFocused();
  });

  for (const [name, size, place] of [
    [
      "the last line",
      { width: 1440, height: 640 },
      { paragraph: 7, offset: -1 },
    ],
    [
      "the right edge",
      { width: 760, height: 900 },
      { paragraph: 0, offset: 0 },
    ],
    [
      "a middle line",
      { width: 1440, height: 900 },
      { paragraph: 3, offset: 9 },
    ],
    ["1100 px", { width: 1100, height: 900 }, { paragraph: 3, offset: -1 }],
  ])
    test(`the box stays inside the window and off the line: ${name}`, async ({
      page,
    }) => {
      await page.setViewportSize(size);
      await open(page, "idea-quick-sample");
      await select(page, place);
      if (name === "the right edge") await page.keyboard.press("End");
      await editor(page).evaluate((root) => {
        const node = root.ownerDocument.getSelection().focusNode;
        node.parentElement.scrollIntoView({ block: "nearest" });
      });
      const line = await caretRect(page);
      if (name === "the right edge") expect(line.left).toBeGreaterThan(600);
      if (name === "the last line")
        expect(line.bottom).toBeGreaterThan(size.height - 110);
      await page.keyboard.press("Control+Shift+I");
      await expect(quickField(page)).toBeFocused();
      const box = await quickBox(page).boundingBox();
      expect(box.x).toBeGreaterThanOrEqual(0);
      expect(box.y).toBeGreaterThanOrEqual(0);
      expect(box.x + box.width).toBeLessThanOrEqual(size.width);
      expect(box.y + box.height).toBeLessThanOrEqual(size.height);
      const gap = Math.max(
        box.y - line.bottom,
        line.top - (box.y + box.height),
      );
      expect(gap).toBeGreaterThanOrEqual(4);
      await expectNoSidewaysScroll(page);
    });

  test("the box follows its line when the window changes size", async ({
    page,
  }) => {
    await page.setViewportSize({ width: 1440, height: 900 });
    await open(page, "idea-quick-sample");
    await select(page, { paragraph: 3, offset: -1 });
    await page.keyboard.press("Control+Shift+I");
    await page.setViewportSize({ width: 700, height: 900 });
    const gap = async () => {
      const paragraph = await editor(page).locator("p").nth(3).boundingBox();
      const box = await quickBox(page).boundingBox();
      return box.y - (paragraph.y + paragraph.height);
    };
    await expect.poll(gap).toBeGreaterThanOrEqual(4);
    expect(await gap()).toBeLessThan(12);
  });

  test("a standalone draft sends its ideas to the library", async ({
    page,
  }) => {
    await open(page, "idea-quick-sample", "doc=draft");
    await expect(count(page)).toHaveText("Ý tưởng · 4");
    await page.keyboard.press("Control+Shift+I");
    await page.keyboard.type("Ý của Thư viện");
    await page.keyboard.press("Enter");
    await expect(count(page)).toHaveText("Ý tưởng · 5");
    await open(page, "idea-panel-sample");
    await pick(page, scopeFilter(page), "Độc lập");
    await expect(idea(page, "Ý của Thư viện")).toBeVisible();
  });

  test("read-only, off and busy", async ({ page }) => {
    await open(page, "idea-quick-sample", "state=read_only");
    await expect(frame(page)).toContainText("Kho đang mở chỉ đọc.");
    await page.keyboard.press("Control+Shift+I");
    await expect(quickField(page)).toHaveCount(0);
    await button(page, "Thêm công cụ").click();
    await expect(
      page.getByRole("menuitem", { name: /Ghi ý nhanh/ }),
    ).toBeDisabled();

    await open(page, "idea-quick-sample", "state=off");
    await expect(frame(page)).toContainText(
      "Ý tưởng đang tắt ở phạm vi này. Ý đã ghi vẫn nằm trong kho. Bật lại ở Bộ công cụ.",
    );
    await page.keyboard.press("Control+Shift+I");
    await expect(quickField(page)).toHaveCount(0);

    await open(page, "idea-quick-sample", "state=busy");
    await editor(page).click();
    await page.keyboard.press("Control+Shift+I");
    await page.keyboard.type("giữ chữ này");
    await page.keyboard.press("Enter");
    await expect(quickField(page)).toHaveValue("giữ chữ này");
    await expect(quickBox(page)).toContainText("Kho đang bận.");
    await button(page, "Thử lại").click();
    await expect(quickField(page)).toBeFocused();
    await expect(quickField(page)).toHaveValue("giữ chữ này");
    await page.keyboard.press("Enter");
    await expect(count(page)).toHaveText("Ý tưởng · 18");
  });
});

test.describe("triage", () => {
  async function titles(page, keys) {
    const seen = [];
    for (const key of keys) {
      seen.push(await cardTitle(page).innerText());
      await page.keyboard.press(key);
    }
    return seen;
  }

  test("twelve ideas by keyboard, then three undos from the end", async ({
    page,
  }) => {
    await open(page, "idea-triage-sample");
    await expect(card(page)).toBeFocused();
    await expect(meta(page)).toHaveText(
      `${STORY} · thứ tự lúc bắt đầu · 1 / 12`,
    );
    const keys = "g s ArrowRight a g s ArrowRight a g a ArrowRight s".split(
      " ",
    );
    const seen = await titles(page, keys);
    expect(new Set(seen).size).toBe(12);
    await expect(frame(page)).toContainText("Đã duyệt hết lượt này.");
    // Ba bước cuối: Lưu trữ, Bỏ qua, Để sau.
    for (const [index, number] of [
      [11, 12],
      [10, 11],
      [9, 10],
    ]) {
      await page.keyboard.press("Control+z");
      await expect(cardTitle(page)).toHaveText(seen[index]);
      await expect(meta(page)).toContainText(`${number} / 12`);
      await expect(card(page)).toContainText("Mới");
      await expect(card(page)).toBeFocused();
    }
    // Ý vừa ra khỏi Lưu trữ có lại trong danh sách; ý còn lưu trữ thì không.
    await open(page, "idea-panel-sample");
    await pick(page, scopeFilter(page), "Trong Truyện này");
    await expect(idea(page, seen[9])).toContainText("Mới");
    await expect(idea(page, seen[10])).toContainText("Mới");
    await expect(idea(page, seen[11])).toContainText("Mới");
    await expect(idea(page, seen[8])).toContainText("Giữ");
    await expect(idea(page, seen[5])).toContainText("Để sau");
    await expect(idea(page, seen[3])).toHaveCount(0);
  });

  test("the mouse does the same, and undo stays reachable at the end", async ({
    page,
  }) => {
    await open(page, "idea-triage-sample", "scope=library");
    await expect(meta(page)).toContainText("1 / 1");
    await button(page, "Lưu trữ").click();
    await expect(frame(page)).toContainText("Đã duyệt hết lượt này.");
    await button(page, "Hoàn tác").click();
    await expect(card(page)).toBeFocused();
    await expect(button(page, "Hoàn tác")).toBeDisabled();
  });

  test("stopping at the fifth idea asks before going on", async ({ page }) => {
    await openFromList(page);
    const first = await cardTitle(page).innerText();
    await titles(page, ["g", "s", "ArrowRight", "a"]);
    const fifth = await cardTitle(page).innerText();
    await button(page, "Dừng và lưu vị trí").click();
    await expect(page).toHaveURL(/#\/p$/);
    await expect(toast(page)).toContainText("Đã lưu vị trí duyệt.");

    await open(page, "idea-triage-sample");
    await expect(frame(page)).toContainText("đang ở ý 5 / 12");
    await expect(button(page, "Tiếp tục")).toBeFocused();
    await page.keyboard.press("Enter");
    await expect(cardTitle(page)).toHaveText(fifth);
    await expect(meta(page)).toContainText("5 / 12");
    await expect(card(page)).toBeFocused();
    // Các bước trước lúc dừng vẫn hoàn tác được.
    await page.keyboard.press("Control+z");
    await expect(meta(page)).toContainText("4 / 12");
    await button(page, "Dừng và lưu vị trí").click();

    await open(page, "idea-triage-sample");
    await button(page, "Bắt đầu lại").click();
    // Lượt mới chụp lại danh sách: ý đã Giữ, Để sau không còn «Mới».
    await expect(meta(page)).toContainText("1 / 10");
    await expect(cardTitle(page)).not.toHaveText(first);
    await expect(button(page, "Hoàn tác")).toBeDisabled();
  });

  test("restarting after skips goes back to the first idea", async ({
    page,
  }) => {
    await openFromList(page);
    const first = await cardTitle(page).innerText();
    await titles(page, Array(4).fill("ArrowRight"));
    await button(page, "Dừng và lưu vị trí").click();
    await open(page, "idea-triage-sample");
    await button(page, "Bắt đầu lại").click();
    await expect(meta(page)).toContainText("1 / 12");
    await expect(cardTitle(page)).toHaveText(first);
  });

  test("a refused undo says why and changes nothing", async ({ page }) => {
    await open(page, "idea-triage-sample", CONFLICT);
    const [graded] = await titles(page, ["g"]);
    const next = await cardTitle(page).innerText();
    await page.keyboard.press("Control+z");
    await expect(page.getByRole("alert").locator("p")).toHaveText([
      `Không hoàn tác được: ý «${graded}» đã đổi ở nơi khác sau khi bạn chấm. Ý được giữ nguyên.`,
      "Ý sẽ về «Mới» như trước khi bạn chấm; thay đổi ở nơi khác bị bỏ.",
    ]);
    await expect(cardTitle(page)).toHaveText(next);
    await expect(meta(page)).toContainText("2 / 12");
    await page.keyboard.press("ArrowRight");
    await expect(page.getByRole("alert")).toHaveCount(0);
    await expect(button(page, "Vẫn hoàn tác")).toHaveCount(0);
    await open(page, "idea-panel-sample", CONFLICT);
    await pick(page, scopeFilter(page), "Trong Truyện này");
    await expect(idea(page, graded)).toContainText("Giữ");
  });

  test("a changed idea can still be undone, then the steps before it", async ({
    page,
  }) => {
    await open(page, "idea-triage-sample", CONFLICT);
    const [first, graded] = await titles(page, ["ArrowRight", "g"]);
    // Nhấn lại Ctrl+Z không tự ghi đè: phải bấm nút.
    await page.keyboard.press("Control+z");
    await page.keyboard.press("Control+z");
    await expect(meta(page)).toContainText("3 / 12");
    await button(page, "Vẫn hoàn tác").click();
    await expect(page.getByRole("alert")).toHaveCount(0);
    await expect(cardTitle(page)).toHaveText(graded);
    await expect(card(page)).toContainText("Mới");
    await expect(card(page)).toBeFocused();
    await page.keyboard.press("Control+z");
    await expect(cardTitle(page)).toHaveText(first);
    await expect(meta(page)).toContainText("1 / 12");
  });

  test("the step of an idea that is gone can be dropped", async ({ page }) => {
    await open(page, "idea-triage-sample", CONFLICT);
    // Ở tình huống này, ý vừa Lưu trữ bị xóa hẳn ở nơi khác.
    const [first, , third] = await titles(page, ["ArrowRight", "a", "x"]);
    await page.keyboard.press("Control+z");
    await expect(page.getByRole("alert")).toHaveText(
      "Không hoàn tác được: ý này không còn trong kho.",
    );
    await expect(button(page, "Vẫn hoàn tác")).toHaveCount(0);
    await button(page, "Bỏ bước này").click();
    await expect(page.getByRole("alert")).toHaveCount(0);
    // Không còn ý để quay lại: thẻ đang duyệt giữ nguyên, bước trước đó hoàn tác tiếp được.
    await expect(cardTitle(page)).toHaveText(third);
    await expect(card(page)).toBeFocused();
    await page.keyboard.press("Control+z");
    await expect(cardTitle(page)).toHaveText(first);
  });

  test("a refused undo at the end of the run has the same way out", async ({
    page,
  }) => {
    await open(page, "idea-triage-sample", `${CONFLICT}&scope=library`);
    const [graded] = await titles(page, ["s"]);
    await expect(frame(page)).toContainText("Đã duyệt hết lượt này.");
    await button(page, "Hoàn tác").click();
    await button(page, "Vẫn hoàn tác").click();
    await expect(cardTitle(page)).toHaveText(graded);
    await expect(card(page)).toBeFocused();
    await expect(button(page, "Hoàn tác")).toBeDisabled();
  });

  test("stopping and opening the full idea are borderless", async ({
    page,
  }) => {
    await open(page, "idea-triage-sample");
    for (const name of ["Dừng và lưu vị trí", "Mở ý đầy đủ"])
      await expect(button(page, name)).toHaveCSS(
        "border-top-color",
        "rgba(0, 0, 0, 0)",
      );
  });

  test("grading keys need the card and no Ctrl or Alt", async ({ page }) => {
    await open(page, "idea-triage-sample");
    for (const key of ["Control+g", "Alt+s", "Control+a", "Alt+ArrowUp"])
      await page.keyboard.press(key);
    await expect(meta(page)).toContainText("1 / 12");
    await button(page, "Bỏ qua").focus();
    await page.keyboard.press("g");
    await expect(meta(page)).toContainText("1 / 12");
    await card(page).focus();
    await page.keyboard.press("g");
    await expect(meta(page)).toContainText("2 / 12");
    // Ctrl+Z nhận ở cả màn, không cần focus ở thẻ.
    await button(page, "Dừng và lưu vị trí").focus();
    await page.keyboard.press("Control+z");
    await expect(meta(page)).toContainText("1 / 12");
  });

  for (const query of ["scope=all", "scope=story&use=planned", "lifecycle=all"])
    test(`a wide filter asks for one scope first: ${query}`, async ({
      page,
    }) => {
      await open(page, "idea-triage-sample", query);
      await expect(card(page)).toHaveCount(0);
      await expect(frame(page)).toContainText("Chọn ý cần duyệt");
      await page.getByRole("radio", { name: "Thư viện" }).check();
      await page.getByRole("radio", { name: "Giữ" }).check();
      await button(page, "Bắt đầu duyệt").click();
      await expect(meta(page)).toHaveText(
        "Thư viện · thứ tự lúc bắt đầu · 1 / 1",
      );
      await expect(card(page)).toBeFocused();
    });

  test("read-only, busy, first and off", async ({ page }) => {
    await open(page, "idea-triage-sample", "state=read_only");
    await expect(frame(page)).toContainText("Kho đang mở chỉ đọc.");
    await expect(card(page)).toBeFocused();
    const first = await cardTitle(page).innerText();
    for (const key of ["g", "s", "a", "ArrowRight", "Control+z"])
      await page.keyboard.press(key);
    // Bấm cả khi nút mờ: không lệnh nào được chạy.
    for (const name of ["Giữ", "Để sau", "Bỏ qua", "Lưu trữ", "Hoàn tác"]) {
      await expect(button(page, name)).toBeDisabled();
      await button(page, name).click({ force: true });
    }
    await expect(meta(page)).toContainText("1 / 12");
    await expect(cardTitle(page)).toHaveText(first);
    await expect(button(page, "Hoàn tác")).toBeDisabled();
    await expect(button(page, "Mở ý đầy đủ")).toBeEnabled();

    await open(page, "idea-triage-sample", "state=busy");
    await page.keyboard.press("g");
    await expect(meta(page)).toContainText("1 / 12");
    await expect(frame(page)).toContainText("Kho đang bận.");
    await button(page, "Thử lại").click();
    await button(page, "Giữ").click();
    await expect(meta(page)).toContainText("2 / 12");

    await open(page, "idea-triage-sample", "state=first");
    await expect(frame(page)).toContainText("Chưa có ý tưởng nào.");
    await expect(card(page)).toHaveCount(0);

    await open(page, "idea-triage-sample", "state=off");
    await expect(frame(page)).toContainText("Ý tưởng đang tắt ở phạm vi này.");
    await expect(card(page)).toHaveCount(0);
  });
});

test.describe("idea panel", () => {
  test("four scopes in a dropdown, attached ideas first", async ({ page }) => {
    await open(page, "idea-panel-sample");
    await expect(scopeFilter(page)).toContainText("Gắn với bản thảo này");
    await expect(page.locator("[data-idea]")).toHaveCount(4);
    await expect(idea(page, "Lá thư cha để lại")).toContainText(
      "Mới · Nhân vật · Đã dùng",
    );
    await scopeFilter(page).click();
    await expect(page.getByRole("option")).toHaveText([
      /Tất cả/,
      /Độc lập/,
      /Trong Truyện này/,
      /Gắn với bản thảo này\s*Chương 12 · Cầu Bến Gió/,
    ]);
    await page.keyboard.press("Escape");
    await expect(scopeFilter(page)).toBeFocused();
    for (const [name, total] of [
      ["Tất cả", 21],
      ["Độc lập", 4],
      ["Trong Truyện này", 17],
    ]) {
      await pick(page, scopeFilter(page), name);
      await expect(page.locator("[data-idea]")).toHaveCount(total);
    }
  });

  test("capturing in the panel adds an idea to the story", async ({ page }) => {
    await open(page, "idea-panel-sample");
    await quickField(page).click();
    await page.keyboard.type("#đèn @Hạnh giữ lửa");
    await page.keyboard.press("Enter");
    await expect(quickField(page)).toHaveValue("");
    await expect(quickField(page)).toBeFocused();
    await expect(toast(page)).toContainText(`Đã ghi ý vào ${STORY}.`);
    await expect(idea(page, "#đèn @Hạnh giữ lửa")).toHaveCount(0);
    await toast(page).getByRole("button", { name: "Xem ý vừa ghi" }).click();
    await expect(toast(page)).toHaveCount(0);
    await expect(scopeFilter(page)).toContainText("Trong Truyện này");
    await expect(
      idea(page, "#đèn @Hạnh giữ lửa").getByRole("button"),
    ).toBeFocused();
    await expect(page.locator("[data-idea]").first()).toContainText(
      "#đèn @Hạnh giữ lửa",
    );
  });

  test("attaching to the open chapter, with undo", async ({ page }) => {
    await open(page, "idea-panel-sample");
    await pick(page, scopeFilter(page), "Trong Truyện này");
    const title = "Cây cầu ván thiếu một nhịp";
    const more = idea(page, title).getByRole("button");
    const attach = async () => {
      await more.click();
      await page.getByRole("menuitem", { name: "Gắn vào Chương…" }).click();
    };
    const dialog = page.getByRole("dialog", { name: "Gắn nơi dùng" });
    await attach();
    await expect(dialog.getByRole("combobox")).toContainText(
      "Chương 12 · Cầu Bến Gió",
    );
    await page.keyboard.press("Escape");
    await expect(dialog).toBeHidden();
    await expect(more).toBeFocused();

    await attach();
    await button(dialog, "Gắn").click();
    await expect(toast(page)).toContainText(
      "Đã gắn nơi dùng Chương 12 · Cầu Bến Gió · Tham khảo.",
    );
    await expect(idea(page, title)).toContainText("Tham khảo");
    await toast(page).getByRole("button", { name: "Hoàn tác" }).click();
    await expect(idea(page, title)).not.toContainText("Tham khảo");
    await expect(more).toBeFocused();
  });

  test("the target list filters; composing Enter does not submit", async ({
    page,
  }) => {
    await open(page, "idea-panel-sample");
    await idea(page, "Lá thư cha để lại").getByRole("button").click();
    await page.getByRole("menuitem", { name: "Gắn vào Chương…" }).click();
    const dialog = page.getByRole("dialog", { name: "Gắn nơi dùng" });
    await expect(dialog).toContainText("Ý đã gắn với đích này.");
    await expect(button(dialog, "Gắn")).toBeDisabled();
    await dialog.getByRole("combobox").first().click();
    const filter = dialog.locator("input");
    const commit = await compose(page, filter, "đèn");
    await expect(dialog).toBeVisible();
    await expect(toast(page)).toHaveCount(0);
    await commit();
    await expect(page.getByRole("option")).toHaveCount(1);
    await page.keyboard.press("Enter");
    await expect(dialog).toBeVisible();
    await button(dialog, "Gắn").click();
    await expect(toast(page)).toContainText("Chương 14 · Ngọn đèn dầu");
  });

  test("first, read-only, busy and off", async ({ page }) => {
    await open(page, "idea-panel-sample", "state=first");
    await expect(frame(page)).toContainText("Chưa có ý gắn với Chương này.");
    await button(page, "Xem ý của cả Truyện").click();
    await expect(scopeFilter(page)).toContainText("Trong Truyện này");
    await expect(scopeFilter(page)).toBeFocused();

    await open(page, "idea-panel-sample", "state=read_only");
    await expect(quickField(page)).toBeDisabled();
    await expect(page.locator("[data-idea]")).toHaveCount(4);
    await idea(page, "Lá thư cha để lại").getByRole("button").click();
    await expect(
      page.getByRole("menuitem", { name: "Gắn vào Chương…" }),
    ).toBeDisabled();
    await page.keyboard.press("Escape");
    await expect(button(page, "Mở trong Thư viện")).toBeEnabled();

    await open(page, "idea-panel-sample", "state=busy");
    await quickField(page).fill("giữ chữ");
    await quickField(page).press("Enter");
    await expect(quickField(page)).toHaveValue("giữ chữ");

    await open(page, "idea-panel-sample", "state=off");
    await expect(frame(page)).toContainText("Ý tưởng đang tắt ở phạm vi này.");
    await expect(quickField(page)).toHaveCount(0);
    await expect(page.locator("[data-idea]")).toHaveCount(0);
  });

  test("fits a 240 px column", async ({ page }) => {
    await page.setViewportSize({ width: 1100, height: 900 });
    await open(page, "idea-panel-sample");
    const tool = page.locator('[data-feature-frame="tool"]');
    await tool.evaluate((element) => {
      element.style.inlineSize = "240px";
    });
    for (const name of ["Trong Truyện này", "Gắn với bản thảo này"]) {
      await pick(page, scopeFilter(page), name);
      const sizes = await tool.evaluate((element) => ({
        scroll: element.scrollWidth,
        client: element.clientWidth,
      }));
      expect(sizes.scroll).toBeLessThanOrEqual(sizes.client);
    }
    await expectBigTargets(tool);
    await expectNoSidewaysScroll(page);
  });

  // Phông dự phòng của máy khác rộng hơn: giãn chữ thay cho việc cần đúng một phông có sẵn.
  for (const spacing of ["1px", "3px"])
    test(`a wider interface font still fits 240 px: ${spacing}`, async ({
      page,
    }) => {
      await page.setViewportSize({ width: 1100, height: 900 });
      await open(page, "idea-panel-sample");
      const tool = page.locator('[data-feature-frame="tool"]');
      await tool.evaluate((element, letterSpacing) => {
        element.style.inlineSize = "240px";
        element.querySelector("[data-scope] button").style.letterSpacing =
          letterSpacing;
      }, spacing);
      for (const name of ["Trong Truyện này", "Gắn với bản thảo này"]) {
        await pick(page, scopeFilter(page), name);
        const extra = await tool.evaluate(
          (element) => element.scrollWidth - element.clientWidth,
        );
        expect(extra).toBeLessThanOrEqual(0);
      }
    });

  test("sits on the tool rail and keeps its draft in the large window", async ({
    page,
  }) => {
    await open(page, "tool-rail");
    await page.locator('[data-tool-button="idea-panel-sample"]').click();
    await quickField(page).fill("gõ dở");
    await expect(page.locator("[data-idea]")).toHaveCount(4);
    await button(page, "Lệnh của bảng Ý tưởng").click();
    await page.getByRole("menuitem", { name: "Mở cửa sổ lớn" }).click();
    const large = page.getByRole("dialog", { name: "Ý tưởng" });
    await expect(quickField(large)).toHaveValue("gõ dở");
    // Esc lần đầu bỏ chữ, lần sau mới đóng cửa sổ.
    await quickField(large).press("Escape");
    await expect(quickField(large)).toHaveValue("");
    await expect(large).toBeVisible();
    await quickField(large).press("Escape");
    await expect(large).toBeHidden();
  });

  test("attaching while the vault is busy keeps the dialog", async ({
    page,
  }) => {
    await open(page, "idea-panel-sample", "state=busy");
    await pick(page, scopeFilter(page), "Trong Truyện này");
    const title = "Cây cầu ván thiếu một nhịp";
    await idea(page, title).getByRole("button").click();
    await page.getByRole("menuitem", { name: "Gắn vào Chương…" }).click();
    const dialog = page.getByRole("dialog", { name: "Gắn nơi dùng" });
    await button(dialog, "Gắn").click();
    await expect(dialog.getByRole("status")).toHaveText(
      "Kho đang bận. Ý chưa được gắn.",
    );
    await expect(dialog).toBeVisible();
    await expect(toast(page)).toHaveCount(0);
    await button(dialog, "Hủy").click();
    await expect(idea(page, title)).not.toContainText("Tham khảo");
  });

  // Thông báo chung nằm dưới hộp thoại đang mở: trong cửa sổ lớn, kết quả phải bấm được ngay trong bảng.
  async function openLarge(page) {
    await open(page, "tool-rail");
    await page.locator('[data-tool-button="idea-panel-sample"]').click();
    await button(page, "Lệnh của bảng Ý tưởng").click();
    await page.getByRole("menuitem", { name: "Mở cửa sổ lớn" }).click();
    return page.getByRole("dialog", { name: "Ý tưởng" });
  }

  test("the large window shows the saved idea and a way to it", async ({
    page,
  }) => {
    const large = await openLarge(page);
    await quickField(large).fill("Đèn chài ở cửa sông");
    await quickField(large).press("Enter");
    await expect(large.getByRole("status")).toContainText(
      `Đã ghi ý vào ${STORY}.`,
    );
    await expect(toast(page)).toHaveCount(0);
    await expect(idea(large, "Đèn chài ở cửa sông")).toHaveCount(0);
    await button(large, "Xem ý vừa ghi").click();
    await expect(scopeFilter(large)).toContainText("Trong Truyện này");
    await expect(
      idea(large, "Đèn chài ở cửa sông").getByRole("button"),
    ).toBeFocused();
    await expect(button(large, "Xem ý vừa ghi")).toHaveCount(0);
  });

  test("attaching in the large window can be undone there", async ({
    page,
  }) => {
    const large = await openLarge(page);
    await pick(large, scopeFilter(large), "Trong Truyện này");
    const title = "Cây cầu ván thiếu một nhịp";
    const more = idea(large, title).getByRole("button");
    await more.click();
    await large.getByRole("menuitem", { name: "Gắn vào Chương…" }).click();
    await button(
      page.getByRole("dialog", { name: "Gắn nơi dùng" }),
      "Gắn",
    ).click();
    await expect(idea(large, title)).toContainText("Tham khảo");
    await expect(large.getByRole("status")).toContainText(
      "Đã gắn nơi dùng Chương 12 · Cầu Bến Gió · Tham khảo.",
    );
    await button(large, "Hoàn tác").click();
    await expect(idea(large, title)).not.toContainText("Tham khảo");
    await expect(more).toBeFocused();
    await expect(large.getByRole("status")).toHaveText("");
  });

  test("the scope fills the column; the library button ends it at the right", async ({
    page,
  }) => {
    await page.setViewportSize({ width: 1440, height: 1200 });
    await open(page, "tool-rail");
    await page.locator('[data-tool-button="idea-panel-sample"]').click();
    const body = page.locator("[data-tool-body]");
    const inner = await body.evaluate((element) => {
      const { paddingLeft, paddingRight, paddingBottom } =
        globalThis.getComputedStyle(element);
      const box = element.getBoundingClientRect();
      return {
        left: box.left + parseFloat(paddingLeft),
        right: box.right - parseFloat(paddingRight),
        bottom: box.bottom - parseFloat(paddingBottom),
      };
    });
    const scope = await scopeFilter(page).boundingBox();
    expect(Math.abs(scope.x - inner.left)).toBeLessThanOrEqual(1);
    expect(Math.abs(scope.x + scope.width - inner.right)).toBeLessThanOrEqual(
      1,
    );
    const library = await button(page, "Mở trong Thư viện").boundingBox();
    expect(
      Math.abs(library.x + library.width - inner.right),
    ).toBeLessThanOrEqual(1);
    // Đệm 4 px của bảng chừa chỗ cho viền focus.
    expect(
      Math.abs(library.y + library.height - inner.bottom),
    ).toBeLessThanOrEqual(5);
  });
});

for (const view of [
  "idea-triage-sample",
  "idea-quick-sample",
  "idea-panel-sample",
])
  test(`${view} has large targets and no sideways scroll at 1100 px`, async ({
    page,
  }) => {
    await page.setViewportSize({ width: 1100, height: 900 });
    await open(page, view);
    await expectBigTargets(frame(page));
    await expectNoSidewaysScroll(page);
  });
