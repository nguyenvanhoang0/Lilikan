import { expect, test } from "@playwright/test";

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
  await expect(rowTitles(page, "repeat")).toHaveText([
    "“gió” × 5",
    "“tre” × 4",
    "“nhìn” × 4",
    "“bỗng” × 3",
    "“lặng” × 3",
  ]);
  const more = button(section(page, "repeat"), "Xem thêm 1");
  await more.click();
  await expect(rowTitles(page, "repeat").last()).toHaveText(
    "“như người đang” × 2",
  );
  await expect(row(checks(page), "như người đang")).toContainText(
    "cụm từ · trong 44 tiếng · đoạn 1 và 3",
  );
  await button(section(page, "repeat"), "Thu gọn").click();
  await expect(rowTitles(page, "repeat")).toHaveCount(5);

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
  await expect(rowTitles(page, "repeat")).toHaveCount(6);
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
  await expect(rowTitles(page, "repeat").first()).toHaveText("“nhìn” × 6");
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

test("going there keeps focus and caret, adds no undo step, and typing clears it", async ({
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
  await expect(hits(page)).toHaveCount(0);

  await go(checks(page), "“nhìn” × 4").click();
  await expect(hits(page)).toHaveCount(4);
  await editor(page).focus();
  await page.keyboard.press("Control+z");
  await expect(paragraph(page, 2)).not.toContainText("Vắng tanh. Thật.");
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
  await expect(go(section(page, "repeat"), "“tre” × 4")).toBeFocused();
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
  await expect(row(wiki, "Ông Sáu ×")).toContainText("Nhân vật");
  const before = await row(wiki, "Ông Sáu ×").locator("b").textContent();
  await go(wiki, "“Sáu lái đò”").click();
  await expect(hits(page)).toHaveText(["Sáu lái đò"]);
  await button(wiki, "Gắn “Sáu lái đò” với Ông Sáu").click();
  await expect(toast(page)).toContainText(
    "Đã liên kết “Sáu lái đò” với Ông Sáu.",
  );
  await expect(row(wiki, "→")).toHaveCount(0);
  await expect(row(wiki, "Ông Sáu ×").locator("b")).not.toHaveText(before);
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

test("a standalone draft has no story scope, wiki or review work", async ({
  page,
}) => {
  await open(page, "doc=draft");
  expect(await sectionIds(page)).toEqual(["totals", "repeat", "length"]);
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
  });

  test("off hides the wiki section and names stay out of repeats", async ({
    page,
  }) => {
    await open(page, "state=off");
    expect(await sectionIds(page)).toEqual(["totals", "repeat", "length"]);
    await button(section(page, "repeat"), "Xem thêm 1").click();
    await expect(row(checks(page), "hạnh")).toHaveCount(0);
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
  await page.locator('[data-tool-button="writing-checks"]').click();
  await expect(row(checks(page), "“gió” × 5")).toBeVisible();
  await button(checks(page), "Bỏ qua Câu 47 tiếng ở đoạn 9").click();
  // Đóng cột rồi mở lại vẫn nhớ điều đã bỏ qua.
  const tool = page.locator('[data-tool-button="writing-checks"]');
  await tool.click();
  await expect(checks(page)).toHaveCount(0);
  await tool.click();
  await expect(row(checks(page), "Câu 47 tiếng")).toHaveCount(0);
});

for (const width of [240, 420, 460])
  test(`at ${width} px nothing scrolls sideways and targets reach 24 px`, async ({
    page,
  }) => {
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
  });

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
