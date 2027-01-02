// Tab và khung nói rõ trạng thái (phiếu P-F10, Bảng ca hàng 1 đến 10), trên Soạn thảo thật với bộ lệnh mẫu.
import { expect, test } from "@playwright/test";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";
import { paperName } from "./support/paper-name.js";

const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const frame = (page, title) =>
  page.locator("[data-frame]:not([inert])").filter({
    has: page.locator("section > header .name", { hasText: title }),
  });
const text = (page, title) => frame(page, title).locator(".ProseMirror");
const writing = (page) => page.getByRole("textbox", { name: "Vùng viết" });
const heading = (page) => page.getByRole("heading", { level: 1 });
const tabs = (page) =>
  page.getByRole("tablist", { name: "Tab soạn thảo" }).getByRole("tab");
const layoutButton = (page) =>
  page.getByRole("button", { name: /^Bố cục của tab/ });
const layoutItem = (page, name) =>
  page.getByRole("menuitemradio", { name, exact: true });
const emptyCell = (page) =>
  page
    .locator("[data-panel]:not([inert])")
    .getByRole("group", { name: "Khung trống" })
    .first();
const scrollTop = (page, title) =>
  frame(page, title)
    .locator("[data-frame-body]")
    .evaluate((node) => node.scrollTop);
const ipcOf = (page) => sampleIpc(page.evaluate.bind(page));

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 800 });
  await page.addInitScript(installSampleHook);
});

async function pickLayout(page, name) {
  await layoutButton(page).click();
  await layoutItem(page, name).click();
}

// Một Truyện có các Chương mang tên cho trước; mở Chương cuối.
async function openStory(page, titles, paragraphs = 1) {
  await page.goto("/");
  await button(page, "+ Tạo Truyện").click();
  for (const title of titles) {
    await button(page, "Chương mới").click();
    await expect(writing(page)).toBeFocused();
    for (let index = 0; index < paragraphs; index += 1) {
      if (index > 0) await page.keyboard.press("Enter");
      await page.keyboard.insertText(
        `Chữ của ${title}.${paragraphs > 1 ? " Dòng dài để xuống hàng khi khung hẹp lại.".repeat(6) : ""}`,
      );
    }
    await paperName(page).click();
    await page.keyboard.type(title);
    await page.keyboard.press("Enter");
    await expect(heading(page)).toHaveText(title);
    if (title !== titles.at(-1))
      await page.getByRole("link", { name: /^(← |Về )/ }).click();
  }
  await expect(writing(page)).toBeVisible();
}

// Bản chính là «Hai», «Một» ở khung bên.
async function openPair(page, paragraphs) {
  await openStory(page, ["Một", "Hai"], paragraphs);
  await pickLayout(page, "Hai cột");
  await emptyCell(page).getByRole("button", { name: /Một$/ }).click();
  await expect(text(page, "Một")).toContainText("Chữ của Một.");
}

const closeFrame = (page, title) =>
  frame(page, title)
    .getByRole("button", { name: /^Đóng khung/ })
    .click();

async function reopen(page, query = "") {
  const hash = await page.evaluate(() => location.hash);
  await page.goto("about:blank");
  await page.goto(`/${query}${hash}`);
  await expect(page.locator(".ProseMirror").first()).toBeVisible();
}

test("row 1: a layout that does not fit says which way the window is short", async ({
  page,
}) => {
  await openStory(page, ["Một"]);
  await page.setViewportSize({ width: 900, height: 800 });
  await pickLayout(page, "Hai cột");
  await expect(layoutButton(page)).toHaveAccessibleName(
    "Bố cục của tab: Hai cột, đang hiện Một khung",
  );
  await layoutButton(page).click();
  const menu = page.getByRole("menu");
  await expect(menu).toContainText("đang hiện 1 khung vì cửa sổ chưa đủ rộng");
  await expect(layoutItem(page, "Hai cột")).toHaveAccessibleDescription(
    "Cần cửa sổ rộng hơn",
  );
  await expect(layoutItem(page, "Hai cột")).toBeEnabled();
  await expect(layoutItem(page, "Hai cột")).toHaveAttribute(
    "aria-checked",
    "true",
  );
  await expect(layoutItem(page, "Một khung")).toHaveAccessibleDescription("");
  await page.keyboard.press("Escape");

  // Rộng mà thấp: chỉ hai bố cục xếp chồng thiếu, và thiếu chiều cao.
  await page.setViewportSize({ width: 1700, height: 560 });
  await expect(layoutButton(page)).toHaveAccessibleName(
    "Bố cục của tab: Hai cột",
  );
  await layoutButton(page).click();
  for (const name of ["Một lớn, hai nhỏ xếp chồng", "Hai trên, một dưới"])
    await expect(layoutItem(page, name)).toHaveAccessibleDescription(
      "Cần cửa sổ cao hơn",
    );
  await expect(layoutItem(page, "Ba cột")).toHaveAccessibleDescription("");
  await layoutItem(page, "Một lớn, hai nhỏ xếp chồng").click();
  await expect(layoutButton(page)).toHaveAccessibleName(
    "Bố cục của tab: Một lớn, hai nhỏ xếp chồng, đang hiện Hai cột",
  );

  await page.setViewportSize({ width: 900, height: 560 });
  await layoutButton(page).click();
  await expect(
    layoutItem(page, "Một lớn, hai nhỏ xếp chồng"),
  ).toHaveAccessibleDescription("Cần cửa sổ lớn hơn");
  await page.keyboard.press("Escape");

  // Đủ chỗ lại thì bố cục đã chọn hiện ra, chữ báo hết.
  await page.setViewportSize({ width: 1700, height: 900 });
  await expect(layoutButton(page)).toHaveAccessibleName(
    "Bố cục của tab: Một lớn, hai nhỏ xếp chồng",
  );
});

test("row 2: with no main copy the empty cell continues at the saved place", async ({
  page,
}) => {
  await openPair(page);
  // Bấm giữa chữ «Chữ» và «của» bằng tọa độ, như tác giả đặt con trỏ bằng chuột.
  const spot = await text(page, "Hai")
    .locator("p")
    .evaluate((node) => {
      const range = document.createRange();
      range.setStart(node.firstChild, 3);
      const { left, top, height } = range.getBoundingClientRect();
      return { x: left, y: top + height / 2 };
    });
  await page.mouse.click(spot.x, spot.y);
  await page.keyboard.type("+");
  await expect(text(page, "Hai")).toHaveText("Chữ+ của Hai.");
  await closeFrame(page, "Hai");
  await expect(heading(page)).toHaveText("Chưa có tài liệu đang mở");
  const resume = button(emptyCell(page), "Viết tiếp · Hai");
  await expect(resume).toBeVisible();
  await expect(emptyCell(page).getByRole("button")).toHaveCount(2);
  await resume.click();
  await expect(heading(page)).toHaveText("Hai");
  await expect(text(page, "Hai")).toBeFocused();
  await page.keyboard.type("|");
  await expect(text(page, "Hai")).toHaveText("Chữ+| của Hai.");
  await expect(frame(page, "Hai").locator("section > header .role")).toHaveText(
    "Chính",
  );
  // Khung bên không bị đụng tới.
  await expect(text(page, "Một")).toHaveAttribute("contenteditable", "false");
});

test("row 2: a chapter chosen with no main copy can be typed in at once", async ({
  page,
}) => {
  await openStory(page, ["Không", "Một", "Hai"]);
  await pickLayout(page, "Hai cột");
  await emptyCell(page).getByRole("button", { name: /Một$/ }).click();
  await closeFrame(page, "Hai");
  await button(emptyCell(page), "Chọn Chương…").click();
  const dialog = page.getByRole("dialog");
  await dialog.getByRole("combobox").fill("Không");
  await expect(dialog.getByRole("option").first()).toContainText("Không");
  await page.keyboard.press("Enter");
  await expect(heading(page)).toHaveText("Không");
  await expect(text(page, "Không")).toBeFocused();
  await page.keyboard.type("|");
  await expect(text(page, "Không")).toContainText("|");
});

test("row 2: without a saved place only the chapter list is offered", async ({
  page,
}) => {
  await openPair(page);
  await ipcOf(page).fail("edResumeGet", undefined, "internal.bug");
  await closeFrame(page, "Hai");
  await expect(button(emptyCell(page), "Chọn Chương…")).toBeVisible();
  await expect(emptyCell(page).getByRole("button")).toHaveCount(1);
});

test("row 2: a read-only vault opens the main copy again for reading", async ({
  page,
}) => {
  await openStory(page, ["Một", "Hai"]);
  await reopen(page, "?vault=read-only");
  await pickLayout(page, "Hai cột");
  await emptyCell(page).getByRole("button", { name: /Một$/ }).click();
  await closeFrame(page, "Hai");
  await button(emptyCell(page), "Chọn Chương…").click();
  await page.getByRole("dialog").getByRole("combobox").fill("Hai");
  await expect(
    page.getByRole("dialog").getByRole("option").first(),
  ).toContainText("Hai");
  await page.keyboard.press("Enter");
  await expect(heading(page)).toHaveText("Hai");
  await expect(text(page, "Hai")).toHaveAttribute("contenteditable", "false");
});

test("row 3: frames at the top of the text stay there when the layout or grip changes", async ({
  page,
}) => {
  await openPair(page, 12);
  await frame(page, "Hai")
    .locator("[data-frame-body]")
    .evaluate((node) => (node.scrollTop = 0));
  expect(await scrollTop(page, "Một")).toBe(0);
  const width = (title) =>
    frame(page, title).evaluate((node) => node.clientWidth);
  const before = await width("Một");
  await page.getByRole("separator").focus();
  for (let step = 0; step < 2; step += 1)
    await page.keyboard.press("ArrowLeft");
  await expect.poll(() => width("Một")).not.toBe(before);
  // Bù chỗ đọc chạy sau `ResizeObserver`.
  await page.evaluate(
    () => new Promise((done) => requestAnimationFrame(() => setTimeout(done))),
  );
  expect(await scrollTop(page, "Một")).toBe(0);
  expect(await scrollTop(page, "Hai")).toBe(0);
  await pickLayout(page, "Ba cột");
  await page.waitForTimeout(100);
  expect(await scrollTop(page, "Một")).toBe(0);
});

// P-F77, hàng 8: trên máy chậm, lượt cuộn và lượt đổi bề rộng rơi vào cùng một khung hình. Ép thành một khung hình để ca
// không phụ thuộc tốc độ máy.
test("P-F77 row 8: a scroll right before the width changes is not undone", async ({
  page,
}) => {
  await openPair(page, 12);
  const body = frame(page, "Hai").locator("[data-frame-body]");
  for (const top of [0, 200]) {
    await body.evaluate((node) => (node.scrollTop = node.scrollHeight));
    await page.waitForTimeout(100);
    const before = await body.evaluate((node) => node.clientWidth);
    await body.evaluate((node, wanted) => {
      node.scrollTop = wanted;
      const grip = document.querySelector('[role="separator"]');
      for (let step = 0; step < 2; step += 1)
        grip.dispatchEvent(
          new KeyboardEvent("keydown", { key: "ArrowLeft", bubbles: true }),
        );
    }, top);
    await expect
      .poll(() => body.evaluate((node) => node.clientWidth))
      .not.toBe(before);
    await page.waitForTimeout(100);
    expect(await body.evaluate((node) => node.scrollTop)).toBe(top);
  }
});

test("row 3: a visible caret near the bottom is not pushed out of sight", async ({
  page,
}) => {
  await openStory(page, ["Một"], 12);
  const body = page.locator("[data-panel]:not([inert]) [data-frame-body]");
  await body.evaluate((node) => (node.scrollTop = 0));
  const box = await body.boundingBox();
  await page.mouse.click(box.x + box.width / 2, box.y + box.height - 40);
  await expect(writing(page)).toBeFocused();
  expect(await body.evaluate((node) => node.scrollTop)).toBe(0);
  await page.setViewportSize({ width: 700, height: 800 });
  await writing(page).evaluate((node) => node.focus({ preventScroll: true }));
  const caretInside = () =>
    page.evaluate(() => {
      const { focusNode, focusOffset } = getSelection();
      const range = document.createRange();
      range.setStart(focusNode, focusOffset);
      const caret = range.getBoundingClientRect();
      const area = focusNode.parentElement
        .closest("[data-frame-body]")
        .getBoundingClientRect();
      return caret.top >= area.top && caret.bottom <= area.bottom;
    });
  // Ở lại đầu bài thì con trỏ đã khuất, nên khung phải cuộn. Chờ khung cuộn trước: chữ chưa kịp xuống dòng
  // theo bề rộng mới thì con trỏ vẫn còn trong khung (P-F71, hàng 11).
  await expect
    .poll(() => body.evaluate((node) => node.scrollTop))
    .toBeGreaterThan(0);
  await expect.poll(caretInside).toBe(true);
  await body.evaluate((node) => (node.scrollTop = 0));
  expect(await caretInside()).toBe(false);
});

test("row 4: Liền khung survives reopening and follows the settings row", async ({
  page,
}) => {
  await openPair(page);
  const gap = () =>
    page.locator("[data-panel]:not([inert]) .area").getAttribute("data-gap");
  await layoutButton(page).click();
  await page.getByRole("menuitemcheckbox", { name: "Liền khung" }).click();
  await expect.poll(gap).toBe("line");
  expect(
    (await ipcOf(page).calls()).findLast(
      ({ command }) => command === "cfgLocalSet",
    ).req,
  ).toMatchObject({ key: "ui.frame_gap", value: "line" });
  await reopen(page);
  await expect.poll(gap).toBe("line");

  await page.keyboard.press("Control+,");
  const row = page.locator('[data-setting="frame_gap"]');
  await expect(row.getByRole("radio", { name: "Liền khung" })).toBeChecked();
  await row.getByRole("radio", { name: "Có khe" }).click();
  await page.goBack();
  await expect.poll(gap).toBe("gap");
});

test("row 4: a read-only vault changes the gap for this opening only", async ({
  page,
}) => {
  await openStory(page, ["Một"]);
  await reopen(page, "?vault=read-only");
  await layoutButton(page).click();
  await page.getByRole("menuitemcheckbox", { name: "Liền khung" }).click();
  const area = page.locator("[data-panel]:not([inert]) .area");
  await expect(area).toHaveAttribute("data-gap", "line");
  expect(
    (await ipcOf(page).calls()).filter(
      ({ command }) => command === "cfgLocalSet",
    ),
  ).toEqual([]);
  await expect(page.locator("[data-toast]")).toHaveCount(0);
  await expect(area).toHaveAttribute("data-gap", "line");
  await reopen(page, "?vault=read-only");
  await expect(area).toHaveAttribute("data-gap", "gap");
});

test("rows 5 and 6: commands that cannot run are hidden, or say why", async ({
  page,
}) => {
  await openPair(page);
  const side = frame(page, "Một");
  await expect(side.getByText("⇥")).toHaveCount(0);
  await side.getByRole("button", { name: /^Lệnh của khung Phụ/ }).click();
  await expect(page.getByRole("menuitem")).toHaveText([
    /Đưa vào khung Chính/,
    /Đổi chỗ/,
    /Đóng khung Phụ/,
  ]);
  await page.keyboard.press("Escape");
  await expect(button(side, "Sửa ở đây")).toHaveAttribute(
    "title",
    "Chuyển quyền sửa sang khung này (Ctrl+Shift+E)",
  );

  await reopen(page, "?vault=read-only");
  await pickLayout(page, "Hai cột");
  await emptyCell(page).getByRole("button", { name: /Một$/ }).click();
  const reason = "Kho đang mở chỉ đọc nên không sửa được ở đây";
  for (const name of ["Sửa ở đây", "Đưa vào khung Chính"]) {
    await expect(button(side, name)).toBeDisabled();
    await expect(button(side, name)).toHaveAttribute("title", reason);
  }
  await side.getByRole("button", { name: /^Lệnh của khung Phụ/ }).click();
  await expect(
    page.getByRole("menuitem", { name: "Đưa vào khung Chính" }),
  ).toHaveAccessibleDescription(reason);
});

test("row 7: empty tabs carry their own number and keep it", async ({
  page,
}) => {
  await openStory(page, ["Một"]);
  await writing(page).click();
  for (let count = 2; count <= 4; count += 1) {
    await page.keyboard.press("Control+t");
    await expect(tabs(page)).toHaveCount(count);
  }
  const names = () =>
    tabs(page).evaluateAll((list) => list.map((tab) => tab.ariaLabel));
  expect((await names()).slice(1)).toEqual([
    "Tab mới",
    "Tab mới 2",
    "Tab mới 3",
  ]);
  await button(page, "Đóng tab Tab mới 2").click();
  await expect
    .poll(async () => (await names()).slice(1))
    .toEqual(["Tab mới", "Tab mới 3"]);
  await page.keyboard.press("Control+t");
  await expect
    .poll(async () => (await names()).slice(1))
    .toEqual(["Tab mới", "Tab mới 3", "Tab mới 2"]);
});

test("row 8: grips and empty cells use the control line colour", async ({
  page,
}) => {
  await openStory(page, ["Một", "Hai"]);
  await pickLayout(page, "Hai cột");
  const line = await page.evaluate(() => {
    const probe = document.createElement("i");
    probe.style.color = "var(--color-control-line)";
    document.body.append(probe);
    const { color } = getComputedStyle(probe);
    probe.remove();
    return color;
  });
  const cell = emptyCell(page);
  await expect(cell).toHaveCSS("border-top-color", line);
  await expect(cell.getByRole("button").first()).toHaveCSS(
    "border-top-color",
    line,
  );
  await expect(page.getByRole("separator").locator("span")).toHaveCSS(
    "background-color",
    line,
  );
});

test("row 9: retrying a side frame from the keyboard lands in its body", async ({
  page,
}) => {
  await openStory(page, ["Một", "Hai"]);
  await pickLayout(page, "Hai cột");
  await ipcOf(page).fail("edDocOpen", undefined, "db.busy", {
    match: { is_main_pane: false },
  });
  await emptyCell(page).getByRole("button", { name: /Một$/ }).click();
  const side = frame(page, "Một").or(page.locator("[data-cell='1']")).first();
  await button(side, "Thử lại").focus();
  await page.keyboard.press("Enter");
  await expect(text(page, "Một")).toContainText("Chữ của Một.");
  await expect(frame(page, "Một").locator("[data-frame-body]")).toBeFocused();
});

test("row 10: only the hint of tabs and the layout button shows the key", async ({
  page,
}) => {
  await openStory(page, ["Một"]);
  await page.setViewportSize({ width: 2200, height: 800 });
  await writing(page).click();
  for (let count = 2; count <= 10; count += 1) {
    await page.keyboard.press("Control+t");
    await expect(tabs(page)).toHaveCount(count);
  }
  const second = page.getByRole("tab", { name: "Tab mới", exact: true });
  await expect(second).toHaveAttribute("title", "Tab mới · Ctrl+2");
  await expect(
    page.getByRole("tab", { name: "Tab mới 9", exact: true }),
  ).toHaveAttribute("title", "Tab mới 9");
  await expect(layoutButton(page)).toHaveAccessibleDescription(
    "Bố cục của tab: Hai cột · Ctrl+\\",
  );
  await expect(layoutButton(page)).toHaveAccessibleName(
    "Bố cục của tab: Hai cột",
  );
});
