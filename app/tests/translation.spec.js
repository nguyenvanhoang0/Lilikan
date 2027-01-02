// nhóm: translation
// Đối chiếu bản dịch trên dữ liệu mẫu (phiếu P-B86): hai khung, trạng thái nguồn, các hộp và tình huống.
import { expect, test } from "@playwright/test";
import { pageTop } from "./support/page-scroll.js";

const VIEW = "/#/p/translation";
const VI = "VI v2 · Sửa đoạn kết";
const NEEDS_REVIEW = "Cần rà · nguồn đã có v2";

const main = (page) => page.locator('[data-frame="main"]');
const side = (page) => page.locator('[data-frame="side"]');
const writing = (page) => page.getByRole("textbox", { name: VI });
const body = (frame) => frame.getByRole("group", { name: /^Nội dung / });
const dialog = (page) => page.getByRole("dialog");
const compare = (page) =>
  page.getByRole("button", { name: "Đối chiếu bản dịch…" });
const mark = (page) =>
  side(page).getByRole("button", { name: "Đánh dấu đã rà" });
const status = (page) => side(page).getByRole("status");

async function openView(page, query = "") {
  await page.goto(VIEW + query);
  await expect(writing(page)).toBeVisible();
}

async function openTranslation(page, name) {
  await compare(page).click();
  await dialog(page).getByRole("option", { name }).click();
  await dialog(page).getByRole("button", { name: "Mở cạnh bản gốc" }).click();
  await expect(side(page)).toBeVisible();
}

async function confirmMark(page) {
  await mark(page).click();
  await dialog(page).getByRole("button", { name: "Đánh dấu đã rà" }).click();
  await expect(dialog(page)).toBeHidden();
}

async function pick(page, label, option) {
  await dialog(page).getByRole("combobox", { name: label }).click();
  await page.getByRole("option", { name: option }).click();
}

async function typeInOriginal(page, text) {
  await writing(page).locator("p").first().click();
  await page.keyboard.press("Home");
  await page.keyboard.type(text);
}

// Đặt cửa sổ sao cho vùng khung rộng đúng `width`. Thanh điều hướng rộng theo phông của máy, nên cùng một cửa sổ
// cho vùng khung khác nhau giữa Windows và Linux.
async function setAreaWidth(page, width) {
  const area = page.locator(".area");
  const viewport = page.viewportSize();
  const now = (await area.boundingBox()).width;
  await page.setViewportSize({
    width: Math.round(viewport.width + width - now),
    height: viewport.height,
  });
  await expect
    .poll(() => area.evaluate((node) => node.clientWidth))
    .toBe(width);
}

const pressComposing = (page, key) =>
  page.evaluate((value) => {
    document.activeElement.dispatchEvent(
      new KeyboardEvent("keydown", {
        key: value,
        isComposing: true,
        bubbles: true,
        cancelable: true,
      }),
    );
  }, key);

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
});

test("the original opens alone, then a translation opens beside it", async ({
  page,
}) => {
  await openView(page);
  await expect(side(page)).toHaveCount(0);
  await openTranslation(page, /^EN v2/);

  await expect(main(page)).toContainText("Đang sửa");
  await expect(writing(page)).toHaveAttribute("contenteditable", "true");
  await expect(side(page)).toContainText("EN v2");
  await expect(side(page)).toContainText("Chỉ đọc");
  await expect(side(page)).toContainText(
    /en · từ VI v1 lưu \d\d:\d\d \d\d\/\d\d/,
  );
  await expect(status(page)).toHaveText(NEEDS_REVIEW);
  await expect(side(page)).toContainText(
    "Chưa có cảnh tương ứng. Hai khung cuộn độc lập.",
  );
  await expect(main(page).locator(".paper")).toHaveAttribute("lang", "vi");
  await expect(side(page).locator(".paper")).toHaveAttribute("lang", "en");

  await confirmMark(page);
  await expect(status(page)).toHaveText("Đã rà với VI v2");
  await expect(mark(page)).toBeDisabled();
  await expect(body(side(page))).toBeFocused();
});

test("closing the side frame returns to one frame and its opener", async ({
  page,
}) => {
  await openView(page);
  await openTranslation(page, /^EN v2/);
  await page.getByRole("button", { name: "Đóng khung Phụ" }).click();
  await expect(side(page)).toHaveCount(0);
  await expect(compare(page)).toBeFocused();
  expect((await main(page).boundingBox()).width).toBeGreaterThan(1200);
});

test("typing never lands in the translation and F6 moves between frames", async ({
  page,
}) => {
  await openView(page);
  await openTranslation(page, /^EN v2/);
  const translated = side(page).getByRole("textbox");
  const before = await translated.innerText();
  await expect(body(side(page))).toBeFocused();
  await page.keyboard.type("xyz");
  await translated.locator("p").first().click();
  await page.keyboard.type("xyz");
  expect(await translated.innerText()).toBe(before);

  await page.keyboard.press("F6");
  await expect(writing(page)).toBeFocused();
  await page.keyboard.type("Nghe này. ");
  await expect(writing(page)).toContainText("Nghe này.");
  expect(await translated.innerText()).toBe(before);
  await page.keyboard.press("F6");
  await expect(body(side(page))).toBeFocused();
});

test("typing after a review needs a review again at once", async ({ page }) => {
  await openView(page);
  await openTranslation(page, /^EN v2/);
  await confirmMark(page);
  await typeInOriginal(page, "a");
  await expect(status(page)).toHaveText("Cần rà · nguồn đã sửa sau lần dịch");
  await expect(mark(page)).toBeEnabled();
});

test("a newer version alone is a hint, not a review request", async ({
  page,
}) => {
  await openView(page);
  await openTranslation(page, /^EN v1/);
  await expect(status(page)).toContainText("Khớp với VI v1");
  await expect(status(page)).toContainText("Nguồn đã có v2");
  await expect(status(page)).not.toContainText("Cần rà");
});

test("undoing a review restores the old source, not only its label", async ({
  page,
}) => {
  await openView(page);
  await openTranslation(page, /^EN v2/);
  const meta = side(page).getByText(/^· en · từ VI v/);
  const before = await meta.innerText();
  await confirmMark(page);
  await expect(meta).toContainText("VI v2");
  // Gõ tiếp giữa hai việc: nguồn cũ vẫn phải về đúng mốc của v1.
  await typeInOriginal(page, "a");
  await page.getByRole("button", { name: "Hoàn tác" }).click();
  await expect(meta).toHaveText(before);
  await expect(status(page)).toHaveText(NEEDS_REVIEW);
});

test("cancelling the confirmation keeps the source", async ({ page }) => {
  await openView(page);
  await openTranslation(page, /^EN v2/);
  const before = await side(page).locator("header").innerText();
  await mark(page).click();
  await expect(dialog(page)).toContainText(/từ VI v1 .* sang VI v2/);
  await dialog(page).getByRole("button", { name: "Hủy" }).click();
  await expect(dialog(page)).toBeHidden();
  await expect(status(page)).toHaveText(NEEDS_REVIEW);
  expect(await side(page).locator("header").innerText()).toBe(before);
  await expect(mark(page)).toBeFocused();
});

test("a missing source is named, the text stays readable, linking has no undo", async ({
  page,
}) => {
  await openView(page);
  await openTranslation(page, /^FR v1/);
  await expect(status(page)).toHaveText("Thiếu bản nguồn");
  await expect(side(page).getByRole("textbox")).toContainText("Quai du Vent");
  await confirmMark(page);
  await expect(status(page)).toHaveText("Đã rà với VI v2");
  await expect(page.getByText("Đã rà FR v1 với VI v2.")).toBeVisible();
  await expect(page.getByRole("button", { name: "Hoàn tác" })).toHaveCount(0);
});

test("an unlinked draft becomes a translation of a chosen point", async ({
  page,
}) => {
  await openView(page);
  await compare(page).click();
  await expect(dialog(page)).toContainText(
    "Bản thảo English · Nháp chưa liên kết",
  );
  await dialog(page)
    .getByRole("button", { name: "Đánh dấu là bản dịch…" })
    .first()
    .click();
  await expect(
    dialog(page).getByRole("combobox", { name: "Bản thảo", exact: true }),
  ).toContainText("The bridge");
  // Mốc cũ nhất của VI v1: v1 đã sửa sau mốc này nên bản dịch cần rà ngay.
  await dialog(page).getByRole("combobox", { name: "Mốc của bản gốc" }).click();
  await page
    .getByRole("option", { name: /^VI v1/ })
    .last()
    .click();
  await dialog(page)
    .getByRole("button", { name: "Đánh dấu là bản dịch", exact: true })
    .click();
  await expect(side(page).getByRole("heading")).toHaveText("The bridge");
  await expect(status(page)).toHaveText(NEEDS_REVIEW);
  await compare(page).click();
  await expect(dialog(page)).not.toContainText("Bản thảo English");
});

test("a draft in the language of the original is refused with a reason", async ({
  page,
}) => {
  await openView(page);
  await compare(page).click();
  await dialog(page)
    .getByRole("button", { name: "Đánh dấu là bản dịch…" })
    .last()
    .click();
  const confirm = dialog(page).getByRole("button", {
    name: "Đánh dấu là bản dịch",
    exact: true,
  });
  await expect(dialog(page).getByRole("alert")).toHaveText(
    "Bản dịch phải khác ngôn ngữ với bản gốc, Tiếng Việt.",
  );
  await expect(confirm).toBeDisabled();
  await pick(page, "Bản thảo", /The bridge/);
  await expect(dialog(page).getByRole("alert")).toHaveText("");
  await expect(confirm).toBeEnabled();
});

test("without translations the dialog offers to create one", async ({
  page,
}) => {
  await openView(page, "?state=first");
  await compare(page).click();
  await expect(dialog(page)).toContainText("Chưa có bản dịch cho bản gốc này.");
  await expect(
    dialog(page).getByRole("button", { name: "Mở cạnh bản gốc" }),
  ).toHaveCount(0);
  await dialog(page).getByRole("button", { name: "Tạo bản dịch…" }).click();
  await expect(
    dialog(page).getByRole("combobox", { name: "Ngôn ngữ" }),
  ).toBeFocused();
  await pick(page, "Ngôn ngữ", "Tiếng Việt (vi)");
  const confirm = dialog(page).getByRole("button", {
    name: "Tạo bản dịch",
    exact: true,
  });
  await expect(confirm).toBeDisabled();
  await pick(page, "Ngôn ngữ", "日本語 (ja)");
  await confirm.click();
  await expect(side(page).locator("header")).toContainText("JA v1");
  await expect(status(page)).toHaveText("Khớp với VI v2");
  await expect(side(page).locator(".paper")).toHaveAttribute("lang", "ja");
});

test("Esc returns focus to the opener from every step of the dialog", async ({
  page,
}) => {
  await openView(page);
  for (const step of [null, "Tạo bản dịch…", "Đánh dấu là bản dịch…"]) {
    await compare(page).click();
    if (step) {
      await dialog(page).getByRole("button", { name: step }).first().click();
      await expect(dialog(page).getByRole("combobox").first()).toBeFocused();
    }
    await page.keyboard.press("Escape");
    await expect(dialog(page)).toHaveCount(0);
    await expect(compare(page)).toBeFocused();
  }
});

test("Enter and Esc of a composition stay with the input method", async ({
  page,
}) => {
  await openView(page);
  await compare(page).click();
  await dialog(page).getByRole("button", { name: "Tạo bản dịch…" }).click();
  await dialog(page).getByRole("combobox", { name: "Ngôn ngữ" }).click();
  const filter = page.getByRole("combobox", { name: "Lọc Ngôn ngữ" });
  await expect(filter).toBeFocused();
  await filter.fill("Tiêng");
  await pressComposing(page, "Enter");
  await pressComposing(page, "Escape");
  await expect(filter).toBeVisible();
  await expect(dialog(page)).toBeVisible();
  await expect(side(page)).toHaveCount(0);
});

test("frames keep the measured widths and fold into tabs", async ({ page }) => {
  await openView(page);
  await openTranslation(page, /^EN v2/);
  const widths = async () => [
    (await main(page).boundingBox()).width,
    (await side(page).boundingBox()).width,
  ];
  const near = (expected) => async () =>
    (await widths()).every(
      (width, index) => Math.abs(width - expected[index]) <= 1,
    );
  // Vùng khung của cửa sổ 1.440, 1.100 và ngay dưới ngưỡng 928 px, đo với thanh điều hướng 153 px.
  await setAreaWidth(page, 1287);
  await expect.poll(near([743, 496])).toBe(true);

  await setAreaWidth(page, 947);
  await expect.poll(near([560, 339])).toBe(true);
  const [left, right] = [
    await main(page).boundingBox(),
    await side(page).boundingBox(),
  ];
  expect(right.x - (left.x + left.width)).toBeCloseTo(16, 0);
  const overflow = () =>
    page.evaluate(() => {
      const { scrollWidth, clientWidth } =
        document.querySelector("[data-scroll-pane]");
      return scrollWidth - clientWidth;
    });
  expect(await overflow()).toBeLessThanOrEqual(0);
  await expect(page.getByRole("tablist", { name: "Hai khung" })).toHaveCount(0);

  await setAreaWidth(page, 927);
  const tabs = page.getByRole("tablist", { name: "Hai khung đối chiếu" });
  await expect(tabs.getByRole("tab")).toHaveCount(2);
  await expect(side(page)).toBeVisible();
  await expect(main(page)).toBeHidden();
  await page.keyboard.press("F6");
  await expect(writing(page)).toBeFocused();
  await expect(side(page)).toBeHidden();
  await tabs.getByRole("tab").first().focus();
  await page.keyboard.press("ArrowRight");
  await expect(tabs.getByRole("tab").last()).toBeFocused();
  await expect(side(page)).toBeVisible();
  expect(await overflow()).toBeLessThanOrEqual(0);
});

test("every target is at least 24 px and stays inside its frame", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1100, height: 900 });
  await openView(page);
  // Vùng khung hẹp nhất còn đủ hai khung; hẹp hơn thì xếp thành tab và khung gốc ẩn đi.
  await setAreaWidth(page, 928);
  await openTranslation(page, /^EN v1/);
  const small = () =>
    page.evaluate(() =>
      [
        ...document.querySelectorAll(
          "[data-frame] button, dialog[open] button, dialog[open] [role=option]",
        ),
      ]
        .filter((node) => node.getClientRects().length > 0)
        .filter((node) => {
          const box = node.getBoundingClientRect();
          const frame = node.closest("[data-frame], dialog");
          const bounds = frame.getBoundingClientRect();
          return (
            box.width < 24 ||
            box.height < 24 ||
            box.left < bounds.left ||
            box.right > bounds.right
          );
        })
        .map((node) => node.textContent),
    );
  expect(await small()).toEqual([]);
  // Khung Phụ hẹp nhất: nút × vẫn ở góc phải, cùng hàng với «Chỉ đọc».
  const close = await page
    .getByRole("button", { name: "Đóng khung Phụ" })
    .boundingBox();
  const state = await side(page).getByText("Chỉ đọc").boundingBox();
  expect(close.x).toBeGreaterThan(state.x + state.width);
  expect(
    Math.abs(close.y + close.height / 2 - state.y - state.height / 2),
  ).toBeLessThanOrEqual(2);
  await compare(page).click();
  expect(await small()).toEqual([]);
});

test("folding and unfolding keeps text, undo history and scroll", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1440, height: 500 });
  await openView(page);
  await openTranslation(page, /^EN v2/);
  await typeInOriginal(page, "Chữ mới gõ. ");

  await setAreaWidth(page, 1287);

  const mainBody = body(main(page));
  const sideBody = body(side(page));
  const top = (frame) => frame.evaluate((node) => node.scrollTop);
  await mainBody.hover();
  await page.mouse.wheel(0, 120);
  await expect.poll(() => top(mainBody)).toBeGreaterThan(100);
  expect(await top(sideBody)).toBe(0);
  // Cuộn quá cuối khung gốc cũng không kéo trang hay khung dịch theo.
  await page.mouse.wheel(0, 9000);
  await page.mouse.wheel(0, 9000);
  await expect
    .poll(() =>
      mainBody.evaluate(
        (node) => node.scrollHeight - node.clientHeight - node.scrollTop,
      ),
    )
    .toBeLessThanOrEqual(1);
  expect(await top(sideBody)).toBe(0);
  expect(await pageTop(page)).toBe(0);

  await mainBody.evaluate((node) => (node.scrollTop = 150));
  await sideBody.evaluate((node) => (node.scrollTop = 200));
  await setAreaWidth(page, 927);
  await expect(page.getByRole("tab", { name: VI })).toBeVisible();
  await setAreaWidth(page, 1287);
  await expect(page.getByRole("tab", { name: VI })).toHaveCount(0);
  await expect.poll(() => top(mainBody)).toBe(150);
  await expect.poll(() => top(sideBody)).toBe(200);
  await expect(writing(page)).toContainText("Chữ mới gõ.");
  await writing(page).focus();
  await page.keyboard.press("Control+z");
  await expect(writing(page)).not.toContainText("Chữ mới gõ.");
});

test("folding keeps the frame that was clicked last, and its keys", async ({
  page,
}) => {
  await openView(page);
  await openTranslation(page, /^EN v2/);
  await setAreaWidth(page, 1287);
  // Bấm chuột, không qua F6: khung gốc đang giữ focus phải còn thấy khi hai khung thành tab con.
  await typeInOriginal(page, "AAA ");
  await setAreaWidth(page, 927);
  const tab = (name) => page.getByRole("tab", { name });
  await expect(tab(VI)).toHaveAttribute("aria-selected", "true");
  await expect(writing(page)).toBeFocused();
  await page.keyboard.type("BBB ");
  await expect(writing(page)).toContainText("AAA BBB ");

  // Chiều ngược lại: khung Phụ nhận focus thì khung Phụ còn thấy.
  await setAreaWidth(page, 1287);
  await side(page).getByRole("heading").click();
  await expect(body(side(page))).toBeFocused();
  await setAreaWidth(page, 927);
  await expect(tab(/^EN v2/)).toHaveAttribute("aria-selected", "true");
  await expect(body(side(page))).toBeFocused();
});

test("folded frames are tab panels named by their tabs", async ({ page }) => {
  await openView(page);
  await openTranslation(page, /^EN v2/);
  await setAreaWidth(page, 1287);
  await expect(page.getByRole("tabpanel")).toHaveCount(0);
  await setAreaWidth(page, 927);
  const panel = (name) => page.getByRole("tabpanel", { name });
  await expect(panel(/^EN v2/)).toHaveAttribute("data-frame", "side");
  await page.getByRole("tab", { name: VI }).click();
  await expect(panel(VI)).toHaveAttribute("data-frame", "main");
  await expect(page.getByRole("tabpanel")).toHaveCount(1);
  await setAreaWidth(page, 1287);
  await expect(page.getByRole("tabpanel")).toHaveCount(0);
});

test("read only: writing commands fade, viewing still works", async ({
  page,
}) => {
  await openView(page, "?state=read_only");
  await expect(page.getByText(/chỉ đọc/i).first()).toBeVisible();
  await expect(writing(page)).toHaveAttribute("contenteditable", "false");
  await compare(page).click();
  await expect(
    dialog(page).getByRole("button", { name: "Tạo bản dịch…" }),
  ).toBeDisabled();
  for (const button of await dialog(page)
    .getByRole("button", { name: "Đánh dấu là bản dịch…" })
    .all())
    await expect(button).toBeDisabled();
  await page.keyboard.press("Escape");
  await openTranslation(page, /^EN v2/);
  await expect(mark(page)).toBeDisabled();
  await expect(side(page).getByRole("textbox")).toContainText("Wind Wharf");
});

test("loading, busy and off show their own sentence", async ({ page }) => {
  await page.goto(`${VIEW}?state=loading`);
  await expect(page.locator(".view .area")).toHaveCount(0);
  await expect(page.getByText("Đang tải…", { exact: true })).toBeVisible();

  await page.goto(`${VIEW}?state=off`);
  await expect(
    page.getByRole("heading", { name: "Tính năng này đang tắt ở đây." }),
  ).toBeVisible();

  await page.goto(`${VIEW}?state=busy`);
  await page.getByRole("button", { name: "Thử lại" }).click();
  await expect(writing(page)).toBeVisible();

  // Thử lại chỉ có tác dụng cho lần này: sang tình huống khác rồi quay về thì lại báo bận.
  await page.goto(`${VIEW}?state=read_only`);
  await expect(writing(page)).toBeVisible();
  await page.goto(`${VIEW}?state=busy`);
  await expect(page.getByRole("button", { name: "Thử lại" })).toBeVisible();
});

test("Enter in a dialog list does not open until the button is pressed", async ({
  page,
}) => {
  await openView(page);
  await compare(page).click();
  await dialog(page)
    .getByRole("option", { name: /^EN v2/ })
    .focus();
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  await expect(side(page)).toHaveCount(0);
  await dialog(page).getByRole("button", { name: "Mở cạnh bản gốc" }).click();
  await expect(side(page).locator("header")).toContainText("EN v1");
});
