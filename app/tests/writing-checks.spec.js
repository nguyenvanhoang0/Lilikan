// nhóm: writing-checks
import { expect, test } from "@playwright/test";
import { paperName } from "./support/paper-name.js";
import { sampleIpc } from "./support/sample-ipc.js";

// Kiểm tra trong lúc viết trên dữ liệu mẫu (phiếu P-B98).

const frame = (page) => page.locator("[data-feature-frame]");
const editor = (page) => page.getByRole("textbox", { name: "Vùng viết" });
const checks = (page) => page.locator("[data-writing-checks]");
const section = (page, id) => page.locator(`[data-check-section="${id}"]`);
const sectionIds = (page) =>
  page
    .locator("[data-check-section]")
    .evaluateAll((items) => items.map((item) => item.dataset.checkSection));
const row = (scope, title) =>
  scope.locator("[data-check-row]").filter({ hasText: title });
const rowTitles = (page, id) => section(page, id).locator("li b");
const go = (scope, title) => row(scope, title).locator("[data-go]");
const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const hits = (page) => page.locator(".check-hit");
const dismissed = (page) => page.locator("[data-check-dismissed]");
const toast = (page) => page.locator("[data-toast]");
const paragraph = (page, number) =>
  editor(page)
    .locator("p")
    .nth(number - 1);

async function open(page, query = "", id = "writing-checks-page") {
  await page.goto(`/#/p/${id}${query ? `?${query}` : ""}`);
  await expect(frame(page)).toBeVisible();
  await expect(page.locator("[data-check-limits]")).toBeVisible();
}

// Bài mẫu có đúng năm từ lặp; thêm từ thứ sáu để mục có «Xem thêm».
async function addSixthWord(page) {
  await caretAtEnd(page, 2);
  await page.keyboard.insertText(" Quạ kêu. Rồi quạ bay, xong quạ ngủ.");
  await expect(button(section(page, "repeat"), "Xem thêm 1")).toBeVisible();
}

// Đặt con trỏ ở cuối một đoạn.
async function caretAtEnd(page, number) {
  await editor(page).focus();
  await paragraph(page, number).evaluate((element) => {
    const selection = element.ownerDocument.getSelection();
    selection.selectAllChildren(element);
    selection.collapseToEnd();
  });
}

async function newParagraph(page, after, text) {
  await caretAtEnd(page, after);
  await page.keyboard.press("Enter");
  await page.keyboard.insertText(text);
}

async function dismiss(page, title, scope) {
  await button(row(section(page, "repeat"), title), `Bỏ qua ${title}`).click();
  await button(checks(page), scope).click();
}

const visibleInFrame = (locator) =>
  locator.evaluate((element) => {
    const box = element.getBoundingClientRect();
    const area = element.closest("[data-writing]").getBoundingClientRect();
    return box.top >= area.top && box.bottom <= area.bottom;
  });

test("the goal case: numbers, repeats, going there, dismissing and reporting again", async ({
  page,
}) => {
  await open(page);
  await expect(section(page, "totals").locator("dt")).toHaveText([
    "Tiếng",
    "Ký tự",
    "Câu",
    "Đoạn",
  ]);
  await expect(section(page, "totals").locator("dd").last()).toHaveText("14");
  await expect(row(section(page, "repeat"), "“gió” × 5")).toContainText(
    "trong 90 tiếng · đoạn 8\u2060–\u20609",
  );
  await expect(row(section(page, "length"), "Câu 47 tiếng")).toContainText(
    "đoạn 9 · “Nếu đêm ấy nước không lên…”",
  );
  // Trang viết không bị tô gì khi chưa bấm.
  await expect(hits(page)).toHaveCount(0);

  await go(checks(page), "“gió” × 5").click();
  await expect(hits(page)).toHaveText([/^gió$/i, "gió", "gió", "gió", "gió"]);
  expect(await visibleInFrame(hits(page).first())).toBe(true);

  await dismiss(page, "“tre” × 4", "Chương này");
  await expect(row(section(page, "repeat"), "“tre”")).toHaveCount(0);
  await expect(toast(page)).toContainText(
    "Bỏ qua “tre” × 4 · chương này · báo lại ở cuối mục Kiểm tra",
  );
  await expect(hits(page)).toHaveCount(0);
  const list = button(dismissed(page), "Đã bỏ qua · 1");
  await expect(list).toHaveAttribute("aria-expanded", "false");
  await list.click();
  await expect(row(dismissed(page), "“tre” × 4")).toContainText(
    "Chương này · đoạn 5",
  );
  await button(dismissed(page), "Báo lại “tre” × 4").click();
  await expect(go(section(page, "repeat"), "“tre” × 4")).toBeFocused();
  await expect(dismissed(page)).toHaveCount(0);
});

test("the four sections come in order and list rows with their counts", async ({
  page,
}) => {
  await open(page);
  await expect(checks(page).locator("h3 > span:first-child")).toHaveText([
    "Lượng chữ, câu, đoạn",
    "Từ lặp gần nhau",
    "Độ dài câu và đoạn",
    "Từ khóa Wiki",
  ]);
  // Cụm từ đứng trước (phiếu P-F79), rồi tới từ, lặp sát nhau hơn thì đứng trên (phiếu P-G95).
  const words = [
    "“như người đang” × 2",
    "“tre” × 4",
    "“nhìn” × 4",
    "“bỗng” × 3",
    "“gió” × 5",
    "“lặng” × 3",
  ];
  await expect(rowTitles(page, "repeat")).toHaveText(words);
  await expect(row(checks(page), "như người đang")).toContainText(
    "cụm từ · trong 44 tiếng · đoạn 1 và 3",
  );

  await expect(rowTitles(page, "length")).toHaveText([
    "Câu 47 tiếng",
    "Câu 43 tiếng",
    "Đoạn 214 tiếng",
    "4 câu liền mở đầu “Cô”",
  ]);
  await expect(rowTitles(page, "wiki").first()).toHaveText(
    "“Sáu lái đò” → Ông Sáu?",
  );
  await expect(page.locator("[data-open-count]")).toHaveText("10");
  await expect(page.locator("[data-check-limits]")).toHaveText(
    "Báo khi một từ lặp từ 3 lần trong 100 tiếng, câu quá 40, đoạn quá 200 (Tiếng Việt).",
  );

  await addSixthWord(page);
  // «quạ» sát nhau nhất nên đứng đầu nhóm từ, dù chỉ ba lần.
  const shown = [words[0], "“quạ” × 3", ...words.slice(1, 5)];
  await expect(rowTitles(page, "repeat")).toHaveText(shown);
  await button(section(page, "repeat"), "Xem thêm 1").click();
  await expect(rowTitles(page, "repeat")).toHaveText([...shown, "“lặng” × 3"]);
  await button(section(page, "repeat"), "Thu gọn").click();
  await expect(rowTitles(page, "repeat")).toHaveCount(6);
});

test("dismissing here survives edits but not a new use elsewhere", async ({
  page,
}) => {
  await open(page);
  await dismiss(page, "“lặng” × 3", "Chỗ này");
  await expect(row(section(page, "repeat"), "“lặng”")).toHaveCount(0);
  await newParagraph(page, 13, "Bến sông lặng thinh.");
  await expect(row(section(page, "repeat"), "“lặng” × 4")).toContainText(
    "đoạn 11\u2060–\u206014",
  );
});

test("typing updates the row and keeps the scroll, caret and open section", async ({
  page,
}) => {
  await open(page);
  await addSixthWord(page);
  await button(section(page, "repeat"), "Xem thêm 1").click();
  const column = page.locator("aside", { has: checks(page) });
  const scrolled = await column.evaluate((element) => {
    element.scrollTop = 160;
    return element.scrollTop;
  });
  expect(scrolled).toBe(160);
  await caretAtEnd(page, 5);
  await page.keyboard.insertText(" Bụi tre im.");
  await expect(row(section(page, "repeat"), "“tre” × 5")).toBeVisible();
  expect(await column.evaluate((element) => element.scrollTop)).toBe(160);
  await expect(editor(page)).toBeFocused();
  await expect(rowTitles(page, "repeat")).toHaveCount(7);
  await page.keyboard.insertText(" Rồi thôi.");
  await expect(paragraph(page, 5)).toContainText("Bụi tre im. Rồi thôi.");
});

test("focus stays on the same row when typing reorders the list", async ({
  page,
}) => {
  await open(page);
  await caretAtEnd(page, 6);
  await page.keyboard.insertText(" Nhìn mãi. Lại nhìn.");
  await go(section(page, "repeat"), "“nhìn” × 4").focus();
  await expect(rowTitles(page, "repeat").nth(1)).toHaveText("“nhìn” × 6");
  await expect(go(section(page, "repeat"), "“nhìn” × 6")).toBeFocused();
});

test("nothing is recomputed while the input method is composing", async ({
  page,
}) => {
  await open(page);
  await caretAtEnd(page, 5);
  const client = await page.context().newCDPSession(page);
  await client.send("Input.imeSetComposition", {
    text: " tre",
    selectionStart: 4,
    selectionEnd: 4,
  });
  // Quá hai lượt chờ mà vẫn đang ghép chữ.
  await page.waitForTimeout(1000);
  await expect(paragraph(page, 5)).toContainText("bờ rạch. tre");
  await expect(row(section(page, "repeat"), "“tre” × 4")).toBeVisible();
  await client.send("Input.insertText", { text: " tre" });
  await expect(row(section(page, "repeat"), "“tre” × 5")).toBeVisible();
});

test("going there keeps focus and caret, adds no undo step, and typing elsewhere keeps the marks", async ({
  page,
}) => {
  await open(page);
  await caretAtEnd(page, 2);
  await page.keyboard.insertText(" Vắng tanh.");
  await expect(paragraph(page, 2)).toContainText("Vắng tanh.");
  await go(checks(page), "“nhìn” × 4").click();
  await expect(go(checks(page), "“nhìn” × 4")).toBeFocused();
  await expect(hits(page)).toHaveCount(4);
  await go(checks(page), "Câu 47 tiếng").press("Enter");
  await expect(go(checks(page), "Câu 47 tiếng")).toBeFocused();
  await expect(hits(page).first()).toContainText("Nếu đêm ấy");

  // Con trỏ của bài còn nguyên chỗ cũ.
  await editor(page).focus();
  await page.keyboard.insertText(" Thật.");
  await expect(paragraph(page, 2)).toContainText("Vắng tanh. Thật.");
  await expect(hits(page).first()).toContainText("Nếu đêm ấy");

  await go(checks(page), "“nhìn” × 4").click();
  await expect(hits(page)).toHaveCount(4);
  await editor(page).focus();
  await page.keyboard.press("Control+z");
  await expect(paragraph(page, 2)).not.toContainText("Vắng tanh. Thật.");
});

test("editing one marked word keeps the others; the same row or Escape clears", async ({
  page,
}) => {
  await open(page);
  await addSixthWord(page);
  const wind = go(checks(page), "“gió” × 5");
  await wind.click();
  await expect(hits(page)).toHaveCount(5);
  await expect(wind).toHaveAttribute("aria-pressed", "true");
  // Gõ dính vào chữ đầu: chỉ chữ đó hết tô, các chữ khác dời theo.
  await hits(page)
    .first()
    .evaluate((element) => {
      const selection = element.ownerDocument.getSelection();
      selection.selectAllChildren(element);
      selection.collapseToEnd();
    });
  await page.keyboard.insertText("ng");
  await expect(hits(page)).toHaveText(["gió", "gió", "gió", "gió"]);
  await page.waitForTimeout(600);
  await expect(hits(page)).toHaveCount(4);

  // Mở thêm dòng không phải bỏ qua, nên vẫn tô.
  await button(section(page, "repeat"), "Xem thêm 1").click();
  await expect(hits(page)).toHaveCount(4);
  await page.keyboard.press("Escape");
  await expect(hits(page)).toHaveCount(0);

  const look = go(checks(page), "“nhìn” × 4");
  await look.click();
  await expect(hits(page)).toHaveCount(4);
  await look.click();
  await expect(hits(page)).toHaveCount(0);
  await expect(look).toHaveAttribute("aria-pressed", "false");
  await look.click();
  await page.keyboard.press("Escape");
  await expect(hits(page)).toHaveCount(0);
  await expect(look).toBeFocused();
});

test("a row clicked right after typing marks the current text", async ({
  page,
}) => {
  await open(page);
  await caretAtEnd(page, 4);
  await editor(page).evaluate((element) => {
    const text = element.querySelectorAll("p")[4].firstChild;
    element.ownerDocument.getSelection().collapse(text, 0);
  });
  await page.keyboard.insertText("Kìa, ");
  await go(checks(page), "“tre” × 4").click();
  await expect(hits(page)).toHaveText(["tre", "Tre", "tre", "tre"]);
});

test("decomposed text is marked on the right letters", async ({ page }) => {
  await open(page, "state=first");
  await editor(page).focus();
  await page.keyboard.insertText(
    "Má đợi. Tối má đến, sáng má về.".normalize("NFD"),
  );
  await go(checks(page), "“má” × 3").click();
  const marked = await hits(page).allTextContents();
  expect(marked.map((text) => text.normalize("NFC"))).toEqual([
    "Má",
    "má",
    "má",
  ]);
});

test("the scope question closes with Escape and works by keyboard", async ({
  page,
}) => {
  await open(page);
  const target = row(section(page, "repeat"), "“gió” × 5");
  const ask = button(target, "Bỏ qua “gió” × 5");
  await go(target.locator(".."), "“gió” × 5").focus();
  await page.keyboard.press("Tab");
  await expect(ask).toBeFocused();
  await page.keyboard.press("Enter");
  const group = target.getByRole("group", {
    name: "Chủ ý lặp “gió”? Bỏ qua ở:",
  });
  await expect(group.getByRole("button")).toHaveText([
    "Chỗ này",
    "Chương này",
    "Cả Truyện",
  ]);
  await page.keyboard.press("Tab");
  await expect(button(group, "Chỗ này")).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(group).toBeHidden();
  await expect(ask).toBeFocused();

  await page.keyboard.press("Enter");
  await page.keyboard.press("Tab");
  await page.keyboard.press("Tab");
  await page.keyboard.press("Enter");
  // Dòng thế chỗ nhận focus.
  await expect(go(section(page, "repeat"), "“lặng” × 3")).toBeFocused();
});

test("long sentences and paragraphs are dismissed on the spot", async ({
  page,
}) => {
  await open(page);
  await button(checks(page), "Bỏ qua Câu 47 tiếng ở đoạn 9").click();
  await expect(rowTitles(page, "length")).toHaveCount(3);
  await button(checks(page), "Bỏ qua Đoạn 214 tiếng ở đoạn 9").click();
  await expect(rowTitles(page, "length")).toHaveCount(2);
  await button(dismissed(page), "Đã bỏ qua · 2").click();
  await expect(dismissed(page).locator("small")).toHaveText([
    "Chỗ này · đoạn 9",
    "Chỗ này · đoạn 9",
  ]);
  await expect(page.locator("[data-open-count]")).toHaveText("8");
});

test("wiki names: link with undo, dismiss, open and mark", async ({ page }) => {
  await open(page);
  const wiki = section(page, "wiki");
  await expect(row(wiki, "Ông Sáu ·")).toContainText("Nhân vật");
  const before = await row(wiki, "Ông Sáu ·").locator("b").textContent();
  await go(wiki, "“Sáu lái đò”").click();
  await expect(hits(page)).toHaveText(["Sáu lái đò"]);
  await button(wiki, "Gắn “Sáu lái đò” với Ông Sáu").click();
  await expect(toast(page)).toContainText(
    "Đã liên kết “Sáu lái đò” với Ông Sáu.",
  );
  await expect(row(wiki, "→")).toHaveCount(0);
  await expect(row(wiki, "Ông Sáu ·").locator("b")).not.toHaveText(before);
  await button(toast(page), "Hoàn tác").click();
  await expect(row(wiki, "→")).toHaveCount(1);
  await button(wiki, "Bỏ qua “Sáu lái đò”").click();
  await expect(row(wiki, "→")).toHaveCount(0);
  await button(dismissed(page), "Đã bỏ qua · 1").click();
  await expect(row(dismissed(page), "Sáu lái đò")).toContainText(
    "Chương này · từ khóa Wiki",
  );
  await button(wiki, "Mở hồ sơ Hạnh").click();
  await expect(toast(page)).toContainText("Mở hồ sơ Hạnh.");
});

test("sections can be reordered and hidden for this session", async ({
  page,
}) => {
  await open(page);
  await button(checks(page), "Sắp xếp và ẩn").click();
  const up = button(checks(page), "Đưa Từ khóa Wiki lên");
  await up.click();
  await expect(up).toBeFocused();
  expect(await sectionIds(page)).toEqual([
    "totals",
    "repeat",
    "wiki",
    "length",
  ]);
  await expect(
    button(checks(page), "Đưa Lượng chữ, câu, đoạn lên"),
  ).toHaveAttribute("aria-disabled", "true");
  await page.getByRole("checkbox", { name: "Hiện Từ lặp gần nhau" }).click();
  await expect(section(page, "repeat").locator("li")).toHaveCount(0);
  await expect(page.locator("[data-open-count]")).toHaveText("4");
  await button(checks(page), "Sắp xếp và ẩn").click();
  expect(await sectionIds(page)).toEqual(["totals", "wiki", "length"]);
});

test("a standalone draft has no story scope, name to link or review work", async ({
  page,
}) => {
  await open(page, "doc=draft");
  // Tên lấy từ hồ sơ Dùng chung (phiếu P-G95).
  expect(await sectionIds(page)).toEqual([
    "totals",
    "repeat",
    "length",
    "wiki",
  ]);
  await expect(rowTitles(page, "wiki")).toHaveText([
    "Ông Sáu · 1 chỗ khớp tên",
  ]);
  await button(checks(page), "Bỏ qua “đò” × 3").click();
  await expect(checks(page).getByRole("group").getByRole("button")).toHaveText([
    "Chỗ này",
    "Bản thảo này",
  ]);
  await expect(page.getByText("ở Cần xử lý")).toHaveCount(0);
});

test("English text uses words and its own limits", async ({ page }) => {
  await open(page, "doc=english");
  await expect(section(page, "totals").locator("dt").first()).toHaveText("Từ");
  await expect(row(checks(page), "“wind” × 3")).toContainText(
    "từ · đoạn 1\u2060–\u20602",
  );
  await expect(row(checks(page), "Câu 35 từ")).toBeVisible();
  await expect(page.locator("[data-check-limits]")).toContainText(
    "3 lần trong 80 từ, câu quá 30, đoạn quá 150 (English)",
  );
});

test.describe("situations", () => {
  test("first: nothing to check until there is text", async ({ page }) => {
    await open(page, "state=first");
    await expect(section(page, "totals")).toContainText(
      "Chưa có chữ để kiểm tra.",
    );
    await expect(checks(page).locator("li")).toHaveCount(0);
    await editor(page).focus();
    await page.keyboard.insertText("Gió lên.");
    await expect(section(page, "totals").locator("dd").first()).toHaveText("2");
  });

  test("read only still checks and goes there, but cannot link", async ({
    page,
  }) => {
    await open(page, "state=read_only");
    await go(checks(page), "“gió” × 5").click();
    await expect(hits(page)).toHaveCount(5);
    await expect(
      button(checks(page), "Gắn “Sáu lái đò” với Ông Sáu"),
    ).toBeDisabled();
    const skip = button(checks(page), "Bỏ qua “gió” × 5");
    await expect(skip).toBeDisabled();
    await expect(skip).toHaveAttribute("title", /Kho đang mở chỉ đọc/);
  });

  test("off hides the wiki section and names stay out of repeats", async ({
    page,
  }) => {
    await open(page, "state=off");
    expect(await sectionIds(page)).toEqual(["totals", "repeat", "length"]);
    await expect(rowTitles(page, "repeat")).toHaveCount(6);
    // Dòng phụ có thể nhắc tên ở cạnh từ lặp, nên chỉ xét từ được báo.
    await expect(
      rowTitles(page, "repeat").filter({ hasText: "hạnh" }),
    ).toHaveCount(0);
  });

  test("many: 20,000 words keep up with typing", async ({ page }) => {
    await open(page, "state=many");
    await expect(row(checks(page), "“gió” × 5")).toBeVisible();
    await caretAtEnd(page, 5);
    await page.keyboard.type(" tre tím", { delay: 30 });
    await expect(row(checks(page), "“tre” × 5")).toBeVisible();
    await expect(paragraph(page, 5)).toContainText("bờ rạch. tre tím");
  });
});

test("the last line opens the review queue", async ({ page }) => {
  await open(page);
  await button(checks(page), "2 việc của Chương này ở Cần xử lý").click();
  await expect(page).toHaveURL(/#\/p\/review-queue-sample$/);
});

test("the tool also sits on the rail", async ({ page }) => {
  await page.goto("/#/p/tool-rail");
  await page.locator('[data-tool-button="writing-checks-sample"]').click();
  await expect(row(checks(page), "“gió” × 5")).toBeVisible();
  await button(checks(page), "Bỏ qua Câu 47 tiếng ở đoạn 9").click();
  // Đóng cột rồi mở lại vẫn nhớ điều đã bỏ qua.
  const tool = page.locator('[data-tool-button="writing-checks-sample"]');
  await tool.click();
  await expect(checks(page)).toHaveCount(0);
  await tool.click();
  await expect(row(checks(page), "Câu 47 tiếng")).toHaveCount(0);
});

for (const width of [240, 420, 460])
  test(
    `at ${width} px nothing scrolls sideways and targets reach 24 px`,
    { tag: width === 240 ? [] : "@lap" },
    async ({ page }) => {
      await open(page, `width=${width}`);
      await button(checks(page), "Bỏ qua “gió” × 5").click();
      await button(checks(page), "Sắp xếp và ẩn").click();
      await button(checks(page), "Bỏ qua Câu 47 tiếng ở đoạn 9").click();
      await button(dismissed(page), "Đã bỏ qua · 1").click();
      const column = page.locator("aside", { has: checks(page) });
      const size = await column.evaluate((element) => ({
        overflow: element.scrollWidth - element.clientWidth,
        small: [...element.querySelectorAll("button, label")]
          .map((target) => {
            const box = target.getBoundingClientRect();
            return [target.textContent.trim(), box.width, box.height];
          })
          .filter(([, across, down]) => across < 24 || down < 24),
      }));
      expect(size).toEqual({ overflow: 0, small: [] });
    },
  );

test("a frame from 460 px of content uses two columns", async ({ page }) => {
  const columns = () =>
    checks(page)
      .locator(".sections")
      .evaluate((element) => getComputedStyle(element).columnCount);
  await open(page, "width=420");
  expect(await columns()).toBe("auto");
  await open(page, "width=520");
  expect(await columns()).toBe("2");
});

// Trên Soạn thảo thật và bộ lệnh mẫu (phiếu P-E27).
test.describe("in the studio", () => {
  const SAMPLE_KEY = "lilikan.sample";
  const PATCH_KEY = "lilikan.sample.patch";
  const text = (scope) => scope.locator(".ProseMirror");
  const tool = (page) => page.locator('[data-tool-button="writing-checks"]');
  const studioFrame = (page, title) =>
    page.locator("[data-frame]:not([inert])").filter({
      has: page.locator("section > header .name", { hasText: title }),
    });
  const ipcOf = (page) => sampleIpc(page.evaluate.bind(page));
  const sent = async (page, command) =>
    (await ipcOf(page).calls()).filter((call) => call.command === command);
  const SUDDEN =
    "Trời bỗng tối. Đò bỗng nghiêng, nước bỗng dâng. Hạnh bỗng đứng dậy, đèn bỗng tắt.";

  test.beforeEach(async ({ page }) => {
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.addInitScript(
      ([from, to]) => {
        const patched = sessionStorage.getItem(from);
        if (patched !== null) sessionStorage.setItem(to, patched);
        sessionStorage.removeItem(from);
        globalThis.lilikanSample = { faults: [], held: [], calls: [] };
      },
      [PATCH_KEY, SAMPLE_KEY],
    );
  });

  async function newChapter(page, title, lines) {
    await button(page, "Chương mới").click();
    await expect(text(page)).toBeFocused();
    for (const [index, line] of lines.entries()) {
      if (index > 0) await page.keyboard.press("Enter");
      await page.keyboard.insertText(line);
    }
    await paperName(page).click();
    await page.keyboard.type(title);
    await page.keyboard.press("Enter");
    await expect(page.getByRole("heading", { level: 1 })).toHaveText(title);
  }

  async function openChecks(page, lines) {
    await page.goto("/");
    await button(page, "+ Tạo Truyện").click();
    await newChapter(page, "Cầu", lines);
    await tool(page).click();
    await expect(section(page, "totals")).toBeVisible();
  }

  const saved = (page, value) =>
    expect
      .poll(() =>
        page.evaluate(
          ([key, part]) =>
            (sessionStorage.getItem(key) ?? "").includes(
              JSON.stringify(part).slice(1, -1),
            ),
          [SAMPLE_KEY, value],
        ),
      )
      .toBe(true);

  async function reopen(page) {
    await page.reload();
    await expect(text(page).first()).toBeVisible();
    await tool(page).click();
    await expect(section(page, "totals")).toBeVisible();
  }

  test("a repeated word: go there, dismiss, reopen the app, report again", async ({
    page,
  }) => {
    await openChecks(page, [SUDDEN]);
    const sudden = go(section(page, "repeat"), "“bỗng” × 5");
    await expect(row(section(page, "repeat"), "“bỗng”")).toContainText(
      "bỗng tối · bỗng nghiêng · bỗng dâng · bỗng đứng · bỗng tắt",
    );
    await sudden.click();
    await expect(hits(page)).toHaveCount(5);
    await expect(sudden).toBeFocused();
    await dismiss(page, "“bỗng” × 5", "Chương này");
    await expect(toast(page)).toContainText("Bỏ qua “bỗng” × 5");
    await expect(row(section(page, "repeat"), "“bỗng”")).toHaveCount(0);
    await saved(page, SUDDEN);

    await reopen(page);
    await expect(button(dismissed(page), "Đã bỏ qua · 1")).toBeVisible();
    await expect(row(section(page, "repeat"), "“bỗng”")).toHaveCount(0);
    await button(dismissed(page), "Đã bỏ qua · 1").click();
    await button(dismissed(page), "Báo lại “bỗng” × 5").click();
    await expect(sudden).toBeVisible();
    await expect(toast(page)).toContainText("Báo lại “bỗng” × 5");
  });

  test("a refused dismissal comes back with Retry and keeps its op_id", async ({
    page,
  }) => {
    await openChecks(page, [SUDDEN]);
    await ipcOf(page).fail("edCheckDismissalAdd", 1, "db.busy");
    await dismiss(page, "“bỗng” × 5", "Chương này");
    const failure = page.locator("[data-check-failure]");
    await expect(failure).toContainText("Chưa bỏ qua được “bỗng” × 5.");
    await expect(row(section(page, "repeat"), "“bỗng” × 5")).toBeVisible();
    await expect(dismissed(page)).toHaveCount(0);
    await expect(toast(page)).toHaveCount(0);

    await button(failure, "Thử lại").click();
    await expect(toast(page)).toContainText("Bỏ qua “bỗng” × 5");
    await expect(failure).toHaveCount(0);
    const [first, second] = await sent(page, "edCheckDismissalAdd");
    expect(second.req.op_id).toBe(first.req.op_id);
    await saved(page, SUDDEN);
    await reopen(page);
    await expect(button(dismissed(page), "Đã bỏ qua · 1")).toBeVisible();
  });

  test("closing the column while a dismissal is written still says it once", async ({
    page,
  }) => {
    await openChecks(page, [SUDDEN]);
    await ipcOf(page).hold("edCheckDismissalAdd", 1);
    await dismiss(page, "“bỗng” × 5", "Chương này");
    await expect(row(section(page, "repeat"), "“bỗng”")).toHaveCount(0);
    await expect(toast(page)).toHaveCount(0);
    await tool(page).click();
    await expect(checks(page)).toHaveCount(0);
    await ipcOf(page).release("edCheckDismissalAdd", 1);
    await expect(toast(page)).toHaveCount(1);
    await expect(toast(page)).toContainText("Bỏ qua “bỗng” × 5");
    await tool(page).click();
    await expect(button(dismissed(page), "Đã bỏ qua · 1")).toBeVisible();
  });

  test("the 600th profile is a name, not a repeat, and opens its page", async ({
    page,
  }) => {
    await openChecks(page, ["Nhớ Quyên. Đợi Quyên, gọi Quyên, tìm Quyên."]);
    await saved(page, "Nhớ Quyên");
    await page.evaluate(
      ([from, to]) => {
        const state = JSON.parse(sessionStorage.getItem(from));
        const [story] = state.stories;
        state.wiki = Array.from({ length: 600 }, (_, index) => ({
          other_names: [],
          tags: [],
          id: `profile-${index + 1}`,
          scope_id: story.story.story_id,
          title: index === 599 ? "Quyên" : `Người ${index + 1}`,
          archived: false,
          aliases: [],
          type_codes: [],
          summary: null,
          updated_utc_ms: 0,
          shared: false,
          redirected_from: null,
          types: [],
          sections: [],
          suggestions: [],
        }));
        sessionStorage.setItem(to, JSON.stringify(state));
      },
      [SAMPLE_KEY, PATCH_KEY],
    );
    await reopen(page);
    await expect(rowTitles(page, "wiki")).toHaveText([
      "Quyên · 4 chỗ khớp tên",
    ]);
    await expect(rowTitles(page, "repeat")).toHaveCount(0);
    expect(await sent(page, "wikiProfileList")).toHaveLength(2);
    await button(section(page, "wiki"), "Mở hồ sơ Quyên").click();
    await expect(page).toHaveURL(/wiki-profile\?id=profile-600/);
  });

  test("a report kind switched off stays off after reopening", async ({
    page,
  }) => {
    const long = Array.from({ length: 45 }, (_, i) => `a${i}`).join(" ");
    await openChecks(page, [`${long}.`]);
    await expect(rowTitles(page, "length")).toHaveText(["Câu 45 tiếng"]);
    await button(checks(page), "Sắp xếp và ẩn").click();
    const kinds = page.locator("[data-check-kinds]");
    await expect(kinds.getByRole("checkbox")).toHaveCount(4);
    await kinds.getByRole("checkbox", { name: "Câu và đoạn dài" }).click();
    await expect(rowTitles(page, "length")).toHaveCount(0);
    await expect
      .poll(async () => (await sent(page, "cfgLocalSet")).at(-1)?.req.value)
      .toBe(
        "totals,repeat,length,wiki,word_repeat,phrase_repeat,-long,same_start",
      );
    await saved(page, long);

    await reopen(page);
    await expect(section(page, "length")).toContainText("Câu trung bình");
    await expect(rowTitles(page, "length")).toHaveCount(0);
  });

  test("the word count on the status bar opens the column", async ({
    page,
  }) => {
    await page.goto("/");
    await button(page, "+ Tạo Truyện").click();
    await newChapter(page, "Cầu", [SUDDEN]);
    await expect(checks(page)).toHaveCount(0);
    await page.getByRole("button", { name: /tiếng/ }).last().click();
    await expect(checks(page)).toBeVisible();
  });

  test("results follow the frame being edited and the chapter opened", async ({
    page,
  }) => {
    await page.setViewportSize({ width: 1900, height: 900 });
    await page.goto("/");
    await button(page, "+ Tạo Truyện").click();
    await newChapter(page, "Thư", ["Mực phai, mực nhạt, mực khô."]);
    await page.getByRole("link", { name: /^(← |Về )/ }).click();
    await newChapter(page, "Cầu", [SUDDEN]);
    await tool(page).click();
    await expect(rowTitles(page, "repeat")).toHaveText(["“bỗng” × 5"]);
    await dismiss(page, "“bỗng” × 5", "Chương này");
    await expect(rowTitles(page, "repeat")).toHaveCount(0);

    await page.getByRole("button", { name: /^Bố cục của tab/ }).click();
    await page
      .getByRole("menuitemradio", { name: "Hai cột", exact: true })
      .click();
    await page
      .locator("[data-panel]:not([inert]) .openers button", { hasText: "Thư" })
      .first()
      .click();
    const letter = studioFrame(page, "Thư");
    await expect(text(letter)).toContainText("Mực phai");
    await button(letter, "Sửa ở đây").click();
    await expect(rowTitles(page, "repeat")).toHaveText(["“mực” × 3"]);
    // Điều đã bỏ qua của Chương kia không lẫn sang.
    await expect(dismissed(page)).toHaveCount(0);
  });

  test("a read-only vault dims the commands, Wiki off hides its section", async ({
    page,
  }) => {
    await openChecks(page, [SUDDEN]);
    await saved(page, SUDDEN);
    const address = new URL(page.url());
    address.search = "?vault=read-only&wiki=off";
    await page.goto(address.href);
    await expect(text(page).first()).toContainText("bỗng");
    await tool(page).click();
    await expect(button(checks(page), "Bỏ qua “bỗng” × 5")).toBeDisabled();
    expect(await sectionIds(page)).toEqual(["totals", "repeat", "length"]);
  });

  test("a failed read of the dismissals offers Retry", async ({ page }) => {
    await page.goto("/");
    await button(page, "+ Tạo Truyện").click();
    await newChapter(page, "Cầu", [SUDDEN]);
    await ipcOf(page).fail("edCheckDismissalList", 1, "db.busy");
    await tool(page).click();
    const retry = page.getByRole("button", { name: "Thử lại", exact: true });
    await retry.click();
    await expect(row(section(page, "repeat"), "“bỗng” × 5")).toBeVisible();
    await expect(retry).toHaveCount(0);
  });

  test("20,000 words: typing stays quick with the column open", async ({
    page,
  }, info) => {
    test.setTimeout(90_000);
    const words = Array.from({ length: 200 }, (_, i) => `chữ${i}`);
    const line = `Rồi ${words.join(" ")}.`;
    await openChecks(
      page,
      Array.from({ length: 100 }, () => line),
    );
    await expect(section(page, "totals")).toContainText("20.100");
    await text(page).focus();
    const times = await page.evaluate(async () => {
      const spent = [];
      for (let turn = 0; turn < 30; turn += 1) {
        const start = performance.now();
        globalThis.document.execCommand("insertText", false, "a");
        await new Promise((done) => requestAnimationFrame(() => done()));
        spent.push(performance.now() - start);
        await new Promise((done) => setTimeout(done, 60));
      }
      return spent.sort((a, b) => a - b);
    });
    const note = `median ${times[15].toFixed(1)} ms, max ${times[29].toFixed(1)} ms`;
    info.annotations.push({ type: "typing", description: note });
    console.log(note);
    expect(times[15]).toBeLessThan(100);
  });
});
