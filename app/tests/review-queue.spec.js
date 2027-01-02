// nhóm: review-queue
import { expect, test } from "@playwright/test";
import {
  commandsFor,
  filterItems,
  findExisting,
} from "../src/lib/features/review-queue/queue.ts";

// Cần xử lý, gắn lại đoạn và đưa việc về Cần xử lý, trên dữ liệu mẫu (phiếu P-B81).

const LOST = "Đoạn ở bến gió đã mất chỗ gắn";
const TWINS = "Hai hồ sơ cùng tên Ông Sáu";
const MARK = "Mốc ông Sáu rời bến không khớp";
const STALE = "Hai hồ sơ có thể trùng: Ông Sáu và Sáu lái đò";
const INTENDED = "Bỏ qua, đây là chủ ý";
const NEW_MARK = "Mốc Hạnh nhận thư không khớp";

const frame = (page) => page.locator("[data-feature-frame]");
const rows = (page) =>
  page.getByRole("list", { name: "Danh sách việc" }).locator("> li");
const row = (page, title) =>
  rows(page).filter({ has: page.getByText(title, { exact: true }) });
const count = (page) => page.locator("[data-count]");
const titles = (page) => rows(page).locator("b").allTextContents();
const button = (root, name) => root.getByRole("button", { name, exact: true });
const more = (page, title) => button(page, `Lệnh cho việc ${title}`);
const guide = (page) => page.locator("[data-guide]");
const dialog = (page) => page.getByRole("dialog");
const pane = (page, name) => page.locator(`[data-pane=${name}]`);
const save = (page) => button(dialog(page), "Lưu lần gắn");
const paragraph = (page, number) =>
  dialog(page).getByRole("radio", { name: new RegExp(`^Đoạn ${number} `) });
const toast = (page) => page.locator("[data-toast]");
const undo = (page) => button(toast(page), "Hoàn tác").click();
const heading = (page) => page.getByRole("heading", { level: 1 });

async function open(page, query = "", id = "review-queue-sample") {
  await page.goto(`/#/p/${id}${query}`);
  await expect(heading(page)).toBeVisible();
}

async function choose(page, filter, option) {
  await frame(page)
    .getByRole("combobox", { name: filter, exact: true })
    .click();
  await page.getByRole("option", { name: option, exact: true }).click();
}

async function command(page, title, name) {
  await more(page, title).click();
  await page.getByRole("menuitem", { name, exact: true }).click();
}

const pageOverflow = (page) =>
  page.evaluate(
    () =>
      document.querySelector("[data-scroll-pane]").scrollWidth -
      document.querySelector("[data-scroll-pane]").clientWidth,
  );

const smallTargets = (root) =>
  root.evaluate((node) =>
    [...node.querySelectorAll("button, a[href], input, [role=combobox]")]
      .filter((item) => item.getClientRects().length > 0)
      .map((item) => {
        const target = item.closest("label") ?? item;
        const { width, height } = target.getBoundingClientRect();
        return [target.textContent.trim(), width, height];
      })
      .filter(([, width, height]) => width < 24 || height < 24),
  );

test.describe("rules", () => {
  const item = (extra) => ({
    item_id: "1",
    source_part: "kt",
    dedupe_key: "a",
    state: "open",
    ...extra,
  });

  test("filters by source and state together", () => {
    const items = [
      item({}),
      item({ item_id: "2", source_part: "tl" }),
      item({ item_id: "3", state: "stale" }),
    ];
    const ids = (filter) =>
      filterItems(items, filter).map(({ item_id }) => item_id);
    expect(ids({ source: "", state: "open" })).toEqual(["1", "2"]);
    expect(ids({ source: "kt", state: "" })).toEqual(["1", "3"]);
    expect(ids({ source: "tl", state: "stale" })).toEqual([]);
  });

  test("a finding is the same only when source and key both match", () => {
    const items = [item({})];
    expect(findExisting(items, item({ item_id: "9" }))?.item_id).toBe("1");
    expect(findExisting(items, item({ source_part: "tl" }))).toBeUndefined();
    expect(findExisting(items, item({ dedupe_key: "b" }))).toBeUndefined();
  });

  test("each state offers its own commands", () => {
    expect(commandsFor("open")).toEqual(["dismiss", "close"]);
    expect(commandsFor("done")).toEqual(["reopen"]);
    expect(commandsFor("dismissed")).toEqual(["reopen"]);
    expect(commandsFor("stale")).toEqual(["close"]);
  });
});

test("relinks the lost passage, which then leaves the list", async ({
  page,
}) => {
  await open(page);
  await expect(count(page)).toHaveText("6 việc");
  await expect(rows(page)).toHaveCount(6);
  await button(row(page, LOST), "Gắn lại đoạn").click();

  await expect(
    dialog(page).getByRole("heading", { name: "Gắn lại «Đoạn ở bến gió»" }),
  ).toBeVisible();
  await expect(pane(page, "origin")).toContainText("Mốc gốc · bản 2.3");
  await expect(pane(page, "origin")).toContainText("đò qua sông lúc gió lên");
  await expect(pane(page, "current")).toContainText(
    "Bản đang làm việc · Chương 12 · Cầu Bến Gió",
  );
  await expect(dialog(page).getByRole("radio", { checked: true })).toHaveCount(
    0,
  );
  await expect(save(page)).toBeDisabled();

  await paragraph(page, 3).check();
  await save(page).click();
  await expect(dialog(page)).toHaveCount(0);
  await expect(toast(page)).toContainText(
    "Đã gắn lại «Đoạn ở bến gió» vào Chương 12 · Cầu Bến Gió, đoạn 3.",
  );
  await expect(row(page, LOST)).toHaveCount(0);
  await expect(count(page)).toHaveText("5 việc");
  // Hàng thế chỗ nhận focus.
  await expect(button(page, "Gắn thời gian")).toBeFocused();

  await undo(page);
  await expect(toast(page)).toContainText(
    "Đã hoàn tác. Việc trở lại Cần xử lý.",
  );
  await expect(count(page)).toHaveText("6 việc");
  await expect(button(page, "Gắn lại đoạn")).toBeFocused();
});

test("dismisses an item, finds it by state and reopens it", async ({
  page,
}) => {
  await open(page);
  const before = await titles(page);
  await command(page, MARK, INTENDED);
  await expect(toast(page)).toContainText("Đã bỏ qua việc.");
  await expect(count(page)).toHaveText("5 việc");

  await choose(page, "Tình trạng", "Đã bỏ qua");
  await expect(rows(page)).toHaveCount(1);
  await expect(row(page, MARK).locator("[data-state-label]")).toHaveText(
    "Đã bỏ qua",
  );
  await more(page, MARK).click();
  await expect(page.getByRole("menuitem")).toHaveText(["Mở lại"]);
  await page.getByRole("menuitem").click();
  await expect(rows(page)).toHaveCount(0);
  await button(page, "Bỏ lọc").first().click();
  await expect(count(page)).toHaveText("6 việc");
  expect(await titles(page)).toEqual(before);
});

test("closing an item can be undone in place", async ({ page }) => {
  await open(page);
  const before = await titles(page);
  await command(page, TWINS, "Đóng việc");
  await expect(toast(page)).toContainText("Đã đóng việc.");
  await expect(count(page)).toHaveText("5 việc");
  await expect(row(page, TWINS)).toHaveCount(0);
  await undo(page);
  await expect(count(page)).toHaveText("6 việc");
  expect(await titles(page)).toEqual(before);
  await expect(button(row(page, TWINS), "So hồ sơ")).toBeFocused();
});

test("an item whose source changed can only be closed", async ({ page }) => {
  await open(page);
  await expect(row(page, STALE)).toHaveCount(0);
  await choose(page, "Tình trạng", "Nguồn đã đổi");
  await expect(rows(page)).toHaveCount(1);
  await expect(row(page, STALE).locator("[data-state-label]")).toHaveText(
    "Nguồn đã đổi",
  );
  await more(page, STALE).click();
  await expect(page.getByRole("menuitem")).toHaveText(["Đóng việc"]);
  await page.keyboard.press("Escape");
  await button(row(page, STALE), "So hồ sơ").click();
  await expect(guide(page).getByRole("button")).toHaveText(["Quay lại"]);
  await command(page, STALE, "Đóng việc");
  await undo(page);
  await expect(toast(page)).toHaveText(/^\s*Đã hoàn tác\.\s*$/);
  await expect(rows(page)).toHaveCount(1);
});

test("each open item shows its source and what it still needs", async ({
  page,
}) => {
  await open(page);
  await expect(rows(page).locator(".source")).toHaveText([
    "Wiki · Có thể trùng",
    "Wiki × Timeline",
    "Gắn lại · Chương 12",
    "Timeline · Cầu Bến Gió",
    "Xóa hồ sơ · 19/12",
    "Lưu trữ Quyển · 30/11",
  ]);
  await expect(rows(page).locator("[data-state-label]")).toHaveText([
    "Chờ rà soát",
    "Chờ rà soát",
    "Cần gắn lại",
    "Thiếu giờ",
    "Chờ rà soát",
    "Chờ rà soát",
  ]);
  await expect(rows(page).locator("[data-follow]")).toHaveText([
    "So hồ sơ",
    "Xem mâu thuẫn",
    "Gắn lại đoạn",
    "Gắn thời gian",
    "Xem chỗ trỏ",
    "Xem chỗ trỏ",
  ]);
});

test("only duplicates and data conflicts can be dismissed as intended", async ({
  page,
}) => {
  await open(page);
  const labels = [];
  for (const title of await titles(page)) {
    await more(page, title).click();
    labels.push(await page.getByRole("menuitem").first().textContent());
    await page.keyboard.press("Escape");
  }
  expect(labels.map((label) => label.trim())).toEqual([
    INTENDED,
    INTENDED,
    "Bỏ qua",
    "Bỏ qua",
    "Bỏ qua",
    "Bỏ qua",
  ]);
});

test("the source filter lists nine choices and can be searched", async ({
  page,
}) => {
  await open(page);
  await frame(page)
    .getByRole("combobox", { name: "Nguồn", exact: true })
    .click();
  await expect(page.getByRole("option")).toHaveText([
    "Mọi nguồn",
    "Wiki",
    "Wiki × Timeline",
    "Gắn lại",
    "Timeline",
    "Xóa hồ sơ",
    "Lưu trữ Quyển",
    "Xóa Chương",
    "Gộp hồ sơ",
  ]);
  // Enter lúc đang ghép Telex thuộc bộ gõ: chưa chọn nguồn nào.
  const input = page.getByRole("combobox", { name: /Lọc/ });
  const session = await page.context().newCDPSession(page);
  await input.focus();
  await session.send("Input.imeSetComposition", {
    text: "xóa",
    selectionStart: 3,
    selectionEnd: 3,
  });
  await input.dispatchEvent("keydown", {
    key: "Enter",
    keyCode: 229,
    isComposing: true,
    bubbles: true,
  });
  await expect(input).toBeVisible();
  await expect(count(page)).toHaveText("6 việc");
  await session.send("Input.insertText", { text: "xóa" });
  await expect(page.getByRole("option")).toHaveText([
    "Xóa hồ sơ",
    "Xóa Chương",
  ]);
  await input.press("Enter");
  await expect(count(page)).toHaveText("1 việc");
});

test("opening an item and going back keeps page, filter and row", async ({
  page,
}) => {
  await open(page, "?state=many");
  await expect(count(page)).toHaveText("100 việc");
  await expect(rows(page)).toHaveCount(24);
  await expect(page.getByText("100 mục · 24 mục một trang")).toBeVisible();
  await choose(page, "Nguồn", "Timeline");
  const total = await count(page).textContent();
  await choose(page, "Nguồn", "Mọi nguồn");
  const pager = page.getByRole("navigation", {
    name: "Các trang của danh sách việc",
  });
  await button(pager, "2").click();
  const before = await titles(page);
  const target = rows(page).nth(9);
  const follow = target.locator("[data-follow] button");
  await follow.click();
  await expect(target.locator("[data-guide]")).toBeVisible();
  await button(guide(page), "Quay lại").click();
  await expect(guide(page)).toHaveCount(0);
  await expect(follow).toBeFocused();
  expect(await titles(page)).toEqual(before);
  await expect(pager.locator("[aria-current=page]")).toHaveText("2");
  expect(total).not.toBe("100 việc");

  // Rời màn rồi về lại: vẫn trang 2.
  await page.evaluate(() => (location.hash = "#/library"));
  await expect(frame(page)).toHaveCount(0);
  await page.goBack();
  await expect(pager.locator("[aria-current=page]")).toHaveText("2");
  expect(await titles(page)).toEqual(before);
});

test("confirming in the guide finishes the item", async ({ page }) => {
  await open(page);
  await button(row(page, TWINS), "So hồ sơ").click();
  await expect(guide(page)).toContainText("Wiki › Có thể trùng");
  await button(guide(page), "Xác nhận đã rà").click();
  await expect(toast(page)).toContainText(`Đã xong: ${TWINS}.`);
  await expect(count(page)).toHaveText("5 việc");
});

for (const [title, action, confirm] of [
  [TWINS, "So hồ sơ", "Xác nhận đã rà"],
  [MARK, "Xem mâu thuẫn", "Xác nhận đã rà"],
  ["Cảnh đợi đò chưa có giờ kết thúc", "Gắn thời gian", "Xác nhận đã gắn"],
]) {
  test(`double-clicking to finish "${title}" touches nothing else`, async ({
    page,
  }) => {
    await open(page);
    const before = await titles(page);
    const next = before[before.indexOf(title) + 1];
    await button(row(page, title), action).click();
    await button(guide(page), confirm).dblclick();
    await expect(count(page)).toHaveText("5 việc");
    expect(await titles(page)).toEqual(before.filter((item) => item !== title));
    // Lần bấm thứ hai rơi vào hàng vừa trôi lên: không mở gì và không lấy mất focus.
    await expect(guide(page)).toHaveCount(0);
    await expect(dialog(page)).toHaveCount(0);
    await expect(page.getByRole("menu")).toHaveCount(0);
    await expect(row(page, next).locator("[data-follow] button")).toBeFocused();
    // Cú bấm mới vẫn chạy.
    await row(page, before.at(-1)).locator("[data-follow] button").click();
    await expect(guide(page)).toHaveCount(1);
  });
}

test("double-clicking back in the guide keeps focus on its row", async ({
  page,
}) => {
  await open(page);
  const follow = button(row(page, TWINS), "So hồ sơ");
  await follow.click();
  await button(guide(page), "Quay lại").dblclick();
  await expect(guide(page)).toHaveCount(0);
  await expect(dialog(page)).toHaveCount(0);
  await expect(follow).toBeFocused();
});

test("finishing the last item says nothing is left", async ({ page }) => {
  await open(page);
  for (const title of await titles(page))
    await command(page, title, "Đóng việc");
  await expect(count(page)).toHaveText("0 việc");
  await expect(page.getByText("Không còn việc nào cần xử lý.")).toBeVisible();
  await expect(heading(page)).toBeFocused();
});

test("adds a finding once, then opens the item it made", async ({ page }) => {
  await open(page, "", "review-source");
  const findings = page.getByRole("list", { name: "Phát hiện" });
  const finding = (title) =>
    findings.locator("li").filter({ hasText: title }).getByRole("button");
  await expect(finding(TWINS)).toHaveText("Mở việc");
  await expect(finding(NEW_MARK)).toHaveText("Vào Cần xử lý");

  await finding(NEW_MARK).click();
  await expect(toast(page)).toContainText("Đã thêm vào Cần xử lý.");
  await expect(finding(NEW_MARK)).toHaveText("Mở việc");
  await undo(page);
  await expect(toast(page)).toContainText("Đã gỡ việc khỏi Cần xử lý.");
  await expect(finding(NEW_MARK)).toHaveText("Vào Cần xử lý");

  // Bấm đúp: thêm một việc và ở lại màn.
  await finding(NEW_MARK).dblclick();
  await expect(finding(NEW_MARK)).toHaveText("Mở việc");
  await finding(NEW_MARK).click();
  await expect(heading(page)).toHaveText("Cần xử lý");
  await expect(count(page)).toHaveText("7 việc");
  await expect(row(page, NEW_MARK)).toHaveCount(1);
  await expect(button(row(page, NEW_MARK), "Xem mâu thuẫn")).toBeFocused();

  // Quay lại nguồn rồi mở lần nữa: vẫn đúng một việc.
  await button(page, "Về Mùa gió chướng").click();
  await expect(heading(page)).toHaveText("Kiểm tra");
  await finding(NEW_MARK).click();
  await expect(count(page)).toHaveText("7 việc");
});

test("the requested item is opened once, then the filter is kept", async ({
  page,
}) => {
  await open(page, "", "review-source");
  await button(
    page.getByRole("listitem").filter({ hasText: TWINS }),
    "Mở việc",
  ).click();
  await expect(guide(page)).toHaveCount(1);
  await expect(button(row(page, TWINS), "So hồ sơ")).toBeFocused();
  await expect(page).toHaveURL(/#\/p\/review-queue-sample$/);

  await choose(page, "Nguồn", "Timeline");
  await expect(count(page)).toHaveText("1 việc");
  await page.evaluate(() => (location.hash = "#/library"));
  await expect(frame(page)).toHaveCount(0);
  await page.goBack();
  await expect(count(page)).toHaveText("1 việc");
  await expect(guide(page)).toHaveCount(0);

  // Nút «Về …» vẫn dẫn về nơi đã mở; mở lại đúng việc đó thì lại đưa tới.
  await button(page, "Về Mùa gió chướng").click();
  await expect(heading(page)).toHaveText("Kiểm tra");
  await button(
    page.getByRole("listitem").filter({ hasText: TWINS }),
    "Mở việc",
  ).click();
  await expect(count(page)).toHaveText("6 việc");
  await expect(guide(page)).toHaveCount(1);
});

test("undoing an add from the queue moves focus on", async ({ page }) => {
  const addAndOpen = async (query) => {
    await open(page, query, "review-source");
    const finding = page
      .getByRole("listitem")
      .filter({ hasText: NEW_MARK })
      .getByRole("button");
    await finding.click();
    await finding.click();
    await expect(button(row(page, NEW_MARK), "Xem mâu thuẫn")).toBeFocused();
  };
  await addAndOpen("");
  await undo(page);
  await expect(row(page, NEW_MARK)).toHaveCount(0);
  await expect(count(page)).toHaveText("6 việc");
  // Việc vừa gỡ ở cuối danh sách: focus sang hàng cuối còn lại.
  await expect(rows(page).last().locator("[data-follow] button")).toBeFocused();

  // Không còn hàng nào thì về tiêu đề.
  await addAndOpen("?state=first");
  await undo(page);
  await expect(rows(page)).toHaveCount(0);
  await expect(heading(page)).toBeFocused();
});

test("an empty queue ignores the filter kept from another situation", async ({
  page,
}) => {
  await open(page);
  await choose(page, "Tình trạng", "Nguồn đã đổi");
  await expect(rows(page)).toHaveCount(1);
  await page.evaluate(
    () => (location.hash = "#/p/review-queue-sample?state=first"),
  );
  await expect(page.getByText("Không còn việc nào cần xử lý.")).toBeVisible();
  await expect(button(page, "Bỏ lọc")).toHaveCount(0);
  await page.goBack();
  await expect(rows(page)).toHaveCount(1);
  await expect(row(page, STALE)).toBeVisible();
});

test("says how many findings a disabled tool hides", async ({ page }) => {
  const hidden = page.getByText(/phát hiện đang ẩn/);
  await open(page, "?state=off", "review-source");
  await expect(hidden).toHaveText(
    "1 phát hiện đang ẩn vì công cụ của chúng đang tắt.",
  );
  await expect(
    page.getByRole("list", { name: "Phát hiện" }).locator("li"),
  ).toHaveCount(2);
  await open(page, "", "review-source");
  await expect(hidden).toHaveCount(0);
});

test("findings are separate cards and an added one stands out", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await open(page, "", "review-source");
  const cards = page.getByRole("list", { name: "Phát hiện" }).locator("li");
  const [first, second] = [
    await cards.nth(0).boundingBox(),
    await cards.nth(1).boundingBox(),
  ];
  expect(first.width).toBe(760);
  expect(second.y - first.y - first.height).toBeCloseTo(8, 1);
  const border = (index) =>
    cards.nth(index).evaluate((node) => getComputedStyle(node).borderTopColor);
  const plain = await border(1);
  expect(await border(0)).not.toBe(plain);
  await cards.nth(1).getByRole("button").click();
  await expect.poll(() => border(1)).toBe(await border(0));
});

test("opening a finished item shows it under its own state", async ({
  page,
}) => {
  await open(page);
  await command(page, TWINS, INTENDED);
  await page.evaluate(() => (location.hash = "#/p/review-source"));
  await button(
    page.getByRole("listitem").filter({ hasText: TWINS }),
    "Mở việc",
  ).click();
  await expect(row(page, TWINS).locator("[data-state-label]")).toHaveText(
    "Đã bỏ qua",
  );
  await expect(count(page)).toHaveText("1 việc");
});

test("a passage that changed before saving must be chosen again", async ({
  page,
}) => {
  await open(page, "?case=para_changed");
  await button(row(page, LOST), "Gắn lại đoạn").click();
  await paragraph(page, 3).check();
  await save(page).click();
  await expect(dialog(page).getByRole("alert")).toHaveText(
    "Đoạn đã thay đổi, chọn lại vị trí.",
  );
  await expect(dialog(page).getByRole("radio", { checked: true })).toHaveCount(
    0,
  );
  await expect(save(page)).toBeDisabled();
  await expect(paragraph(page, 3)).toBeFocused();
  await expect(toast(page)).toHaveCount(0);

  await paragraph(page, 4).check();
  await expect(dialog(page).getByRole("alert")).toHaveCount(0);
  await save(page).click();
  await expect(toast(page)).toContainText("đoạn 4.");
  await expect(count(page)).toHaveText("5 việc");
});

test("each situation shows its own sentence", async ({ page }) => {
  const list = page.getByRole("list", { name: "Danh sách việc" });
  await open(page, "?state=first");
  await expect(page.getByText("Không còn việc nào cần xử lý.")).toBeVisible();
  await expect(button(page, "Về Thư viện")).toBeVisible();

  await open(page, "?state=loading");
  await expect(frame(page).getByText("Đang tải…")).toBeVisible();
  await expect(list).toHaveCount(0);

  for (const [state, sentence, retry] of [
    ["busy", "Kho đang bận", "Thử lại"],
    ["locked", "Kho đang bị một chương trình khác giữ.", "Mở lại"],
  ]) {
    await open(page, `?state=${state}`);
    await expect(frame(page).getByRole("status")).toContainText(sentence);
    await expect(list).toHaveCount(0);
    await button(page, retry).click();
    await expect(rows(page)).toHaveCount(6);
    await expect(heading(page)).toBeFocused();
  }

  await open(page, "?state=off");
  await expect(
    page.getByText(
      "Việc từ công cụ đang tắt được giữ trong kho. Danh sách chỉ hiện việc có nguồn đang dùng.",
    ),
  ).toBeVisible();
  await expect(
    page.getByText("1 việc đang ẩn vì công cụ của chúng đang tắt."),
  ).toBeVisible();
  await expect(count(page)).toHaveText("5 việc");
  await expect(row(page, MARK)).toHaveCount(0);

  await open(page, "?state=no_match");
  await expect(page.getByText("Không có mục khớp bộ lọc.")).toBeVisible();
  await button(page, "Bỏ lọc").last().click();
  await expect(rows(page)).toHaveCount(6);
});

test("read only dims every write and still lets you look", async ({ page }) => {
  await open(page, "?state=read_only");
  await expect(frame(page).getByRole("status").first()).toContainText(
    "Kho đang mở chỉ đọc.",
  );
  await more(page, TWINS).click();
  for (const name of [INTENDED, "Đóng việc"])
    await expect(page.getByRole("menuitem", { name })).toBeDisabled();
  await page.keyboard.press("Escape");
  await button(row(page, TWINS), "So hồ sơ").click();
  await expect(button(guide(page), "Xác nhận đã rà")).toBeDisabled();
  await button(guide(page), "Quay lại").click();
  await button(row(page, LOST), "Gắn lại đoạn").click();
  await expect(pane(page, "current")).toContainText("Hạnh đứng trên bậc đá");
  await expect(save(page)).toBeDisabled();
  await expect(paragraph(page, 1)).toBeDisabled();
  await pane(page, "current").focus();
  await expect(pane(page, "current")).toBeFocused();
  await page.keyboard.press("Escape");

  await open(page, "?state=read_only", "review-source");
  await expect(button(page, "Vào Cần xử lý").first()).toBeDisabled();
  await button(page, "Mở việc").click();
  await expect(row(page, TWINS)).toBeVisible();
});

test("Escape returns focus to the opener and composing keys do not save", async ({
  page,
}) => {
  await open(page);
  await more(page, LOST).click();
  await page.keyboard.press("Escape");
  await expect(more(page, LOST)).toBeFocused();

  const opener = button(row(page, LOST), "Gắn lại đoạn");
  await opener.click();
  await expect(button(dialog(page), "Hủy")).toBeFocused();
  await paragraph(page, 2).check();
  for (const key of ["Enter", "Escape"])
    await paragraph(page, 2).dispatchEvent("keydown", {
      key,
      keyCode: 229,
      isComposing: true,
      bubbles: true,
      cancelable: true,
    });
  await expect(dialog(page)).toBeVisible();
  await expect(paragraph(page, 2)).toBeChecked();
  await page.keyboard.press("ArrowDown");
  await expect(paragraph(page, 3)).toBeChecked();
  await page.keyboard.press("Escape");
  await expect(dialog(page)).toHaveCount(0);
  await expect(opener).toBeFocused();
  await expect(count(page)).toHaveText("6 việc");
});

for (const viewport of [
  { width: 1440, height: 900 },
  { width: 1100, height: 700 },
]) {
  test(
    `fits at ${viewport.width} px`,
    { tag: viewport.width === 1100 ? [] : "@lap" },
    async ({ page }) => {
      await page.setViewportSize(viewport);
      await open(page, "?state=many");
      await expect(rows(page)).toHaveCount(24);
      // Trang dài nên có thanh cuộn dọc.
      expect(
        await page.evaluate(
          () =>
            document.querySelector("[data-scroll-pane]").scrollHeight >
            document.querySelector("[data-scroll-pane]").clientHeight,
        ),
      ).toBe(true);
      await rows(page).first().locator("[data-follow] button").click();
      expect(await pageOverflow(page)).toBe(0);
      expect(await smallTargets(frame(page))).toEqual([]);
      // Cột nút nằm trọn trong hàng và không đè lên cột tình trạng.
      const clipped = await rows(page).evaluateAll((items) =>
        items.filter((item) => {
          const bounds = item.getBoundingClientRect();
          const pill = item
            .querySelector("[data-state-label]")
            .getBoundingClientRect();
          const buttons = [...item.querySelectorAll(".actions button")].map(
            (node) => node.getBoundingClientRect(),
          );
          return (
            buttons.length !== 2 ||
            buttons.some(
              ({ left, right }) => right > bounds.right || left < pill.right,
            )
          );
        }),
      );
      expect(clipped).toEqual([]);

      await open(page, "", "review-source");
      expect(await pageOverflow(page)).toBe(0);
      expect(await smallTargets(frame(page))).toEqual([]);
    },
  );
}

test("the relink window is 760 px and each pane scrolls alone", async ({
  page,
}) => {
  for (const viewport of [
    { width: 1440, height: 900 },
    { width: 1100, height: 700 },
    { width: 1100, height: 330 },
  ]) {
    await page.setViewportSize(viewport);
    await open(page);
    await button(row(page, LOST), "Gắn lại đoạn").click();
    const box = await dialog(page).boundingBox();
    expect(box.width).toBe(760);
    expect(box.y + box.height).toBeLessThanOrEqual(viewport.height);
    await expect(save(page)).toBeInViewport({ ratio: 1 });
    expect(await smallTargets(dialog(page))).toEqual([]);
    const current = await pane(page, "current").boundingBox();
    const footer = await save(page).boundingBox();
    expect(current.y + current.height).toBeLessThanOrEqual(footer.y);
    await page.keyboard.press("Escape");
    await expect(dialog(page)).toHaveCount(0);
  }

  // Cửa sổ thấp: hai khung đều dài hơn chỗ còn lại, cuộn khung này không kéo khung kia hay thân hộp.
  await button(row(page, LOST), "Gắn lại đoạn").click();
  const tops = () =>
    dialog(page).evaluate((node) =>
      ["[data-pane=origin]", "[data-pane=current]", ".body"].map(
        (selector) => node.querySelector(selector).scrollTop,
      ),
    );
  const scroll = (name) =>
    pane(page, name).evaluate((node) => node.scrollTo(0, 20));
  await scroll("origin");
  expect(await tops()).toEqual([20, 0, 0]);
  await scroll("current");
  expect(await tops()).toEqual([20, 20, 0]);
  await paragraph(page, 10).focus();
  await expect(paragraph(page, 10)).toBeInViewport();
  expect((await tops())[2]).toBe(0);
});
