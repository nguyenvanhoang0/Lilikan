// nhóm: ideas
import { expect, test } from "@playwright/test";

// Trang Ý tưởng trên dữ liệu mẫu (phiếu P-B68).

const LAMP = "Ngọn đèn dưới chân cầu";
const SCENE = "Đêm trước khi đi";
const CHAPTER = "Chương 12 · Cầu Bến Gió";
const THREE_USES = "Câu hát của người gác bến";
const PLACES_LOST = "Lời hẹn sau mùa chướng";
const LAST_FERRY = "Một chuyến đò cuối";
const ARCHIVED = "Cây cầu ván thiếu một nhịp";

const main = (page) => page.locator("[data-ideas-main]");
const rows = (page) => page.locator("[data-idea-id]");
const row = (page, title) =>
  page.getByRole("listitem", { name: title, exact: true });
const detail = (page) => page.locator("[data-idea-detail]");
const use = (page, target) =>
  detail(page).locator("[data-use]").filter({ hasText: target });
const useState = (page, target, state) =>
  use(page, target).getByRole("radio", { name: state, exact: true });
const button = (root, name) => root.getByRole("button", { name, exact: true });
const toast = (page) => page.locator("[data-toast]");
const dialog = (page, name) => page.getByRole("dialog", { name });
const combo = (root, name) => root.getByRole("combobox", { name });

async function open(page, state) {
  await page.goto(`/#/p/ideas-sample${state ? `?state=${state}` : ""}`);
  await expect(page.locator("[data-feature-frame]")).toBeVisible();
  // Phông tới sau lúc đo thì chữ xuống dòng lại, số đo cũ không còn đúng.
  await page.evaluate(() => globalThis.document.fonts.ready);
}

async function pick(page, root, label, option) {
  await combo(root, label).click();
  await page.getByRole("option", { name: option }).first().click();
}

async function openIdea(page, title) {
  await button(row(page, title), "Mở ý").click();
  await expect(
    detail(page).getByRole("heading", { name: title }),
  ).toBeFocused();
}

async function attach(page, target) {
  await button(detail(page), "Gắn nơi dùng…").click();
  const box = dialog(page, "Gắn nơi dùng");
  await box.getByRole("option", { name: target }).click();
  await button(box, "Gắn").click();
  await expect(box).toBeHidden();
}

async function detach(page, target) {
  await button(use(page, target), `Lệnh cho nơi dùng ${target}`).click();
  await page.getByRole("menuitem", { name: "Gỡ nơi dùng này" }).click();
}

const sidewaysScroll = (page) =>
  page.evaluate(
    () =>
      document.querySelector("[data-scroll-pane]").scrollWidth -
      document.querySelector("[data-scroll-pane]").clientWidth,
  );

test("filters, attaches, detaches and restores a use with its state", async ({
  page,
}) => {
  await open(page);
  await pick(page, main(page), "Vòng đời", "Giữ");
  await pick(page, main(page), "Tag", "Bến sông");
  await openIdea(page, LAMP);

  await attach(page, CHAPTER);
  await expect(toast(page)).toContainText(`${CHAPTER} · Tham khảo.`);
  await expect(useState(page, CHAPTER, "Tham khảo")).toBeChecked();
  await useState(page, CHAPTER, "Dự định dùng").click();
  await expect(useState(page, CHAPTER, "Dự định dùng")).toBeChecked();

  await expect(useState(page, SCENE, "Đã dùng")).toBeChecked();
  await detach(page, SCENE);
  await expect(use(page, SCENE)).toHaveCount(0);
  await expect(
    detail(page).getByRole("heading", { name: /^Nơi dùng/ }),
  ).toBeFocused();
  await button(toast(page), "Hoàn tác").click();
  await expect(useState(page, SCENE, "Đã dùng")).toBeChecked();
  await expect(useState(page, CHAPTER, "Dự định dùng")).toBeChecked();
  await expect(detail(page).locator("[data-use]").first()).toContainText(SCENE);

  await button(detail(page), "Đóng chi tiết").click();
  await expect(detail(page)).toHaveCount(0);
  await expect(button(row(page, LAMP), "Mở ý")).toBeFocused();
  await expect(rows(page)).toHaveCount(4);
  await expect(combo(main(page), "Vòng đời")).toContainText("Giữ");
  await expect(combo(main(page), "Tag")).toContainText("Bến sông");
});

test("lists a tag shared by two scopes once and finds both scopes", async ({
  page,
}) => {
  await open(page);
  await combo(main(page), "Tag").click();
  await expect(page.getByRole("option")).toHaveText([
    "Mọi tag",
    "Bến sông",
    "Chi tiết",
    "Nhân vật",
  ]);
  await page.getByRole("option", { name: "Bến sông" }).click();
  await pick(page, main(page), "Vòng đời", "Giữ");
  await expect(rows(page)).toHaveCount(4);
  await expect(rows(page).filter({ hasText: "Thư viện" })).toHaveCount(1);
});

test("filters by scope, use and unaccented text", async ({ page }) => {
  await open(page);
  await expect(rows(page)).toHaveCount(12);
  await pick(page, main(page), "Phạm vi", "Độc lập");
  await expect(rows(page)).toHaveCount(4);
  await pick(page, main(page), "Phạm vi", "Trong Truyện này");
  await expect(rows(page)).toHaveCount(8);
  await pick(page, main(page), "Phạm vi", "Gắn với bản thảo này");
  await expect(rows(page)).toHaveCount(5);
  await pick(page, main(page), "Nơi dùng", "Dự định dùng");
  await expect(rows(page)).toHaveCount(2);
  await pick(page, main(page), "Phạm vi", "Tất cả");
  await pick(page, main(page), "Nơi dùng", "Chưa gắn");
  await expect(rows(page)).toHaveCount(4);
  await pick(page, main(page), "Nơi dùng", "Mọi nơi dùng");
  await page.getByLabel("Tìm trong ý tưởng").fill("ngon den");
  await expect(rows(page)).toHaveCount(1);
  await expect(row(page, LAMP)).toBeVisible();
  // Vài từ rời nhau, không theo thứ tự (phiếu P-G02).
  await page.getByLabel("Tìm trong ý tưởng").fill("den ngon");
  await expect(rows(page)).toHaveCount(1);
  await expect(row(page, LAMP)).toBeVisible();
});

test("keeps the search on committed text while Telex composes", async ({
  page,
}) => {
  await open(page);
  const search = page.getByLabel("Tìm trong ý tưởng");
  await search.focus();
  const session = await page.context().newCDPSession(page);
  await session.send("Input.imeSetComposition", {
    text: "tấm",
    selectionStart: 3,
    selectionEnd: 3,
  });
  await expect(search).toHaveValue("tấm");
  await expect(rows(page)).toHaveCount(12);
  await session.send("Input.insertText", { text: "tấm" });
  await expect(rows(page)).toHaveCount(1);
});

test("changes one of three uses and leaves the others", async ({ page }) => {
  await open(page);
  await expect(row(page, THREE_USES)).toContainText("3 nơi dùng");
  await openIdea(page, THREE_USES);
  await useState(page, "Chương 13", "Đã dùng").click();
  await expect(useState(page, "Chương 13", "Đã dùng")).toBeChecked();
  await expect(
    useState(page, "Hồi ức của ông Sáu", "Dự định dùng"),
  ).toBeChecked();
  await expect(useState(page, CHAPTER, "Đã dùng")).toBeChecked();
});

test("refuses a late undo once the same target is attached again", async ({
  page,
}) => {
  await open(page);
  await openIdea(page, LAMP);
  await detach(page, SCENE);
  // Thông báo «Đã gắn…» sẽ thay nút này, nên giữ lại hàm Hoàn tác của lượt gỡ để gọi sau.
  await page.evaluate(async () => {
    const { currentToast } = await import("/src/lib/shell/toast.ts");
    globalThis.lateUndo = currentToast().onundo;
  });
  await attach(page, SCENE);
  await expect(toast(page)).toContainText("Đã gắn nơi dùng");
  await page.evaluate(() => globalThis.lateUndo());
  await expect(toast(page)).toContainText(
    "Chưa làm được việc này ở trạng thái hiện tại.",
  );
  await expect(detail(page).locator("[data-use]")).toHaveCount(1);
  await expect(useState(page, SCENE, "Tham khảo")).toBeChecked();
});

test("a target already attached is dimmed and cannot be chosen", async ({
  page,
}) => {
  await open(page);
  await openIdea(page, LAMP);
  await button(detail(page), "Gắn nơi dùng…").click();
  const box = dialog(page, "Gắn nơi dùng");
  const taken = box.getByRole("option", { name: SCENE });
  await expect(taken).toBeDisabled();
  await expect(taken).toContainText("Đã gắn");
  await taken.click({ force: true });
  await expect(button(box, "Gắn")).toBeDisabled();
  await expect(box.getByRole("option", { name: "Quyển" })).toHaveCount(0);
  await button(box, "Hủy").click();
  await expect(detail(page).locator("[data-use]")).toHaveCount(1);
  await expect(useState(page, SCENE, "Đã dùng")).toBeChecked();
});

test("keeps uses whose target is archived or gone", async ({ page }) => {
  await open(page);
  await openIdea(page, PLACES_LOST);
  const archived = use(page, "Chương 4 · Mùa nước cũ");
  await expect(archived).toContainText("Đang ở Lưu trữ");
  await expect(button(archived, "Chương 4 · Mùa nước cũ")).toHaveCount(0);
  const gone = use(page, "Cảnh ở chợ nổi");
  await expect(gone).toContainText("Nơi dùng không còn");
  await expect(button(gone, "Cảnh ở chợ nổi")).toHaveCount(0);
  await button(gone, "Lệnh cho nơi dùng Cảnh ở chợ nổi").click();
  await expect(page.getByRole("menuitem")).toHaveText(["Gỡ nơi dùng này"]);
});

test("edits the body and the tags of the same scope", async ({ page }) => {
  await open(page);
  await openIdea(page, LAMP);
  await detail(page).getByLabel("Nội dung").fill("Đèn tắt lúc nước ròng.");
  await expect(row(page, LAMP)).toContainText("Đèn tắt lúc nước ròng.");

  await button(detail(page), "Bỏ tag Bến sông khỏi ý").click();
  await expect(detail(page).getByText("Chưa có tag nào.")).toBeVisible();
  await expect(
    detail(page).getByRole("heading", { name: "Tag", exact: true }),
  ).toBeFocused();
  await button(detail(page), "Thêm tag…").click();
  await expect(page.getByRole("menuitem")).toHaveCount(4);
  await page.getByRole("menuitem", { name: "Chi tiết" }).click();
  await expect(row(page, LAMP)).toContainText("Chi tiết · Mùa gió chướng");

  await button(detail(page), "Thêm tag…").click();
  await page.getByRole("menuitem", { name: "Tạo tag mới…" }).click();
  const box = dialog(page, "Tạo tag trong Mùa gió chướng");
  await box.getByLabel("Tên tag").fill("Đèn");
  await page.keyboard.press("Enter");
  await expect(box).toBeHidden();
  await expect(row(page, LAMP)).toContainText("Chi tiết · Đèn");
  await expect(button(detail(page), "Thêm tag…")).toBeFocused();
});

test("Enter and Esc belong to Telex while it composes", async ({ page }) => {
  await open(page);
  await openIdea(page, LAMP);
  await button(detail(page), "Thêm tag…").click();
  await page.getByRole("menuitem", { name: "Tạo tag mới…" }).click();
  const box = dialog(page, "Tạo tag trong Mùa gió chướng");
  const field = box.getByLabel("Tên tag");
  await field.fill("Đèn");
  for (const key of ["Enter", "Escape"])
    await field.dispatchEvent("keydown", {
      key,
      keyCode: 229,
      isComposing: true,
      bubbles: true,
    });
  await expect(box).toBeVisible();
  await expect(row(page, LAMP)).not.toContainText("Đèn ·");
  await page.keyboard.press("Escape");
  await expect(box).toBeHidden();
  await expect(button(detail(page), "Thêm tag…")).toBeFocused();
});

async function openTags(page) {
  await button(main(page), "Thêm lệnh của Ý tưởng").click();
  await page.getByRole("menuitem", { name: "Quản lý tag…" }).click();
  return dialog(page, "Quản lý tag");
}

const tagRow = (box, name) => box.getByRole("group", { name, exact: true });

test("asks before removing a tag and says how many ideas use it", async ({
  page,
}) => {
  await open(page);
  await pick(page, main(page), "Tag", "Bến sông");
  const box = await openTags(page);
  await expect(box.locator("[data-tag]")).toHaveCount(6);
  const shared = tagRow(box, "Bến sông · Mùa gió chướng");
  await button(shared, "Bỏ tag").click();
  const confirm = dialog(page, "Bỏ tag «Bến sông»?");
  await expect(confirm).toContainText("3 ý của Mùa gió chướng");
  await button(confirm, "Hủy").click();
  await expect(button(shared, "Bỏ tag")).toBeFocused();
  await expect(box.locator("[data-tag]")).toHaveCount(6);
  await expect(rows(page)).toHaveCount(4);

  await button(shared, "Bỏ tag").click();
  await button(confirm, "Bỏ tag").click();
  await expect(shared).toHaveCount(0);
  await expect(tagRow(box, "Bến sông · Thư viện")).toBeVisible();
  await expect(rows(page)).toHaveCount(1);
  await expect(toast(page)).toHaveCount(0);
});

test("renames and adds tags, refusing a name taken in the scope", async ({
  page,
}) => {
  await open(page);
  const box = await openTags(page);
  await button(tagRow(box, "Chi tiết · Thư viện"), "Đổi tên").click();
  const rename = dialog(page, "Đổi tên tag «Chi tiết»");
  await expect(rename.getByLabel("Tên tag")).toHaveValue("Chi tiết");
  await rename.getByLabel("Tên tag").fill("nhân  vật");
  await button(rename, "Đổi tên").click();
  await expect(rename).toContainText("Thư viện đã có tag tên này.");
  await rename.getByLabel("Tên tag").fill("Đồ vật");
  await button(rename, "Đổi tên").click();
  await expect(tagRow(box, "Đồ vật · Thư viện")).toBeVisible();
  await expect(tagRow(box, "Chi tiết · Mùa gió chướng")).toBeVisible();

  await button(box, "Thêm tag…").click();
  const create = dialog(page, "Tạo tag trong Thư viện");
  await button(create, "Tạo tag").click();
  await expect(create).toContainText("Nhập ít nhất một chữ.");
  await create.getByLabel("Tên tag").fill("Đồ vật");
  await button(create, "Tạo tag").click();
  await expect(create).toContainText("Thư viện đã có tag tên này.");
  await create.getByLabel("Tên tag").fill("Mùa nước");
  await button(create, "Tạo tag").click();
  await expect(tagRow(box, "Mùa nước · Thư viện")).toBeVisible();
  await button(box, "Đóng").click();
  await expect(button(main(page), "Thêm lệnh của Ý tưởng")).toBeFocused();
});

test("suggests a Wiki name without writing when the idea is read", async ({
  page,
}) => {
  await open(page);
  await openIdea(page, LAST_FERRY);
  const hint = detail(page).getByText("«Bà Năm» chưa có hồ sơ.");
  await button(detail(page), "Để sau").click();
  await expect(hint).toHaveCount(0);
  await button(detail(page), "Đóng chi tiết").click();
  await openIdea(page, LAST_FERRY);
  await expect(hint).toBeVisible();
  await button(detail(page), "Bỏ qua").click();
  await expect(hint).toHaveCount(0);
  await button(toast(page), "Hoàn tác").click();
  await expect(hint).toBeVisible();
  const create = button(detail(page), "Tạo hồ sơ ‘Bà Năm’…");
  const plus = await create.locator("svg").boundingBox();
  expect([plus.width, plus.height]).toEqual([16, 16]);
  await create.click();
  await expect(page).toHaveURL(/#\/p\/wiki-new-sample/);
});

// Hoàn tác bằng bàn phím: nút trong thông báo mất cùng thông báo, focus phải ở lại cột chi tiết.
async function undoByKeyboard(page) {
  await expect(toast(page)).toBeVisible();
  await button(toast(page), "Hoàn tác").focus();
  await page.keyboard.press("Enter");
  await expect(toast(page)).toHaveCount(0);
}

test("keyboard undo of a detach returns focus to the uses heading", async ({
  page,
}) => {
  await open(page);
  await openIdea(page, LAMP);
  await button(use(page, SCENE), `Lệnh cho nơi dùng ${SCENE}`).focus();
  await page.keyboard.press("Enter");
  await page.getByRole("menuitem", { name: "Gỡ nơi dùng này" }).focus();
  await page.keyboard.press("Enter");
  await undoByKeyboard(page);
  await expect(use(page, SCENE)).toHaveCount(1);
  await expect(
    detail(page).getByRole("heading", { name: /^Nơi dùng/ }),
  ).toBeFocused();
});

for (const name of ["Bỏ qua", "Để sau"])
  test(`keyboard undo of «${name}» returns focus to the title`, async ({
    page,
  }) => {
    await open(page);
    await openIdea(page, LAST_FERRY);
    await button(detail(page), name).focus();
    await page.keyboard.press("Enter");
    await undoByKeyboard(page);
    await expect(
      detail(page).getByText("«Bà Năm» chưa có hồ sơ."),
    ).toBeVisible();
    await expect(
      detail(page).getByRole("heading", { name: LAST_FERRY }),
    ).toBeFocused();
  });

test("keyboard undo of an attach returns focus to the attach button", async ({
  page,
}) => {
  await open(page);
  await openIdea(page, LAMP);
  await attach(page, CHAPTER);
  await undoByKeyboard(page);
  await expect(use(page, CHAPTER)).toHaveCount(0);
  await expect(button(detail(page), "Gắn nơi dùng…")).toBeFocused();
});

test("shows archived ideas only under their own choice, read only", async ({
  page,
}) => {
  await open(page);
  await expect(row(page, ARCHIVED)).toHaveCount(0);
  await pick(page, main(page), "Vòng đời", "Lưu trữ");
  await expect(rows(page)).toHaveCount(1);
  await openIdea(page, ARCHIVED);
  await expect(detail(page)).toContainText("chỉ xem được");
  await expect(detail(page).getByLabel("Nội dung")).not.toBeEditable();
  await expect(button(detail(page), "Gắn nơi dùng…")).toBeDisabled();
});

test("clears a filter that matches nothing", async ({ page }) => {
  await open(page, "no_match");
  await expect(page.getByText("Không có mục khớp bộ lọc.")).toBeVisible();
  await button(page, "Bỏ lọc").click();
  await expect(rows(page)).toHaveCount(12);
  await expect(page.getByLabel("Tìm trong ý tưởng")).toBeFocused();
});

test("keeps the page of 5,000 ideas when an idea is closed", async ({
  page,
}) => {
  await open(page, "many");
  await expect(main(page)).toContainText("5.000 mục · 24 mục một trang");
  const pager = page.getByRole("navigation", { name: "Trang ý tưởng" });
  await expect(button(pager, "209")).toBeVisible();
  await button(pager, "2").click();
  await button(pager, "3").click();
  const last = rows(page).last();
  const title = await last.locator("b").textContent();
  await button(last, "Mở ý").click();
  await expect(detail(page)).toBeInViewport();
  await button(detail(page), "Đóng chi tiết").click();
  await expect(button(pager, "3")).toHaveAttribute("aria-current", "page");
  await expect(button(row(page, title), "Mở ý")).toBeFocused();
  await pick(page, main(page), "Vòng đời", "Mới");
  await expect(button(pager, "1")).toHaveAttribute("aria-current", "page");
});

test("says what each situation means", async ({ page }) => {
  await open(page, "first");
  await expect(page.getByText("Chưa có ý tưởng nào.")).toBeVisible();
  await open(page, "off");
  await expect(page.getByText("Ý tưởng đang tắt ở phạm vi này.")).toBeVisible();
  await expect(page.getByText("Bật lại ở Bộ công cụ.")).toBeVisible();
  await open(page, "loading");
  await expect(main(page).locator("[aria-busy=true]")).toBeVisible();
  await expect(rows(page)).toHaveCount(0);
  for (const [state, message, action] of [
    ["busy", "Kho đang bận. Thử lại sau giây lát.", "Thử lại"],
    ["locked", "Kho đang bị một chương trình khác giữ.", /^Mở lại/],
  ]) {
    await open(page, state);
    await expect(main(page)).toContainText(message);
    await expect(rows(page)).toHaveCount(0);
    await main(page).getByRole("button", { name: action }).click();
    await expect(rows(page)).toHaveCount(12);
  }
});

test("a read only vault still opens ideas but writes nothing", async ({
  page,
}) => {
  await open(page, "read_only");
  await expect(main(page)).toContainText("Kho đang mở chỉ đọc.");
  await openIdea(page, LAST_FERRY);
  const panel = detail(page);
  await expect(panel.getByLabel("Nội dung")).not.toBeEditable();
  for (const name of ["Gắn nơi dùng…", "Tạo hồ sơ ‘Bà Năm’…", "Bỏ qua"])
    await expect(button(panel, name)).toBeDisabled();
  await expect(button(panel, "Thêm tag…")).toHaveCount(0);
  for (const radio of await panel.getByRole("radio").all())
    await expect(radio).toBeDisabled();
  await button(use(page, CHAPTER), `Lệnh cho nơi dùng ${CHAPTER}`).click();
  await expect(
    page.getByRole("menuitem", { name: "Gỡ nơi dùng này" }),
  ).toBeDisabled();
  await page.getByRole("menuitem", { name: "Mở nơi dùng" }).click();
  await expect(toast(page)).toContainText(CHAPTER);
  const box = await openTags(page);
  for (const name of ["Đổi tên", "Bỏ tag", "Thêm tag…"])
    await expect(button(box, name).first()).toBeDisabled();
});

test("hides commands that lead nowhere yet", async ({ page }) => {
  await open(page);
  await openIdea(page, LAMP);
  for (const name of ["Ghi ý", "Duyệt nhanh", "Sao chép để dùng riêng…"])
    await expect(button(page, name)).toHaveCount(0);
  await button(main(page), "Thêm lệnh của Ý tưởng").click();
  await expect(page.getByRole("menuitem")).toHaveText(["Quản lý tag…"]);
  await page.keyboard.press("Escape");
  await expect(button(main(page), "Thêm lệnh của Ý tưởng")).toBeFocused();
});

for (const width of [1440, 1100])
  test(
    `fits the list and a 360 px column at ${width} px`,
    { tag: width === 1100 ? [] : "@lap" },
    async ({ page }) => {
      await page.setViewportSize({ width, height: 900 });
      await open(page, "many");
      await row(page, THREE_USES).getByRole("button").click();
      const column = await detail(page).boundingBox();
      const list = await main(page).boundingBox();
      expect(column.width).toBe(360);
      expect(column.x).toBeGreaterThanOrEqual(list.x + list.width);
      expect(list.width).toBeGreaterThanOrEqual(480);
      expect(await sidewaysScroll(page)).toBeLessThanOrEqual(0);
      for (const root of [main(page), detail(page)])
        expect(
          await root.evaluate((node) => node.scrollWidth - node.clientWidth),
        ).toBeLessThanOrEqual(0);
      const low = await page
        .locator("[data-feature-frame]")
        .getByRole("button")
        .evaluateAll((items) =>
          items
            .filter((item) => item.getBoundingClientRect().height < 24)
            .map((item) => item.textContent.trim()),
        );
      expect(low).toEqual([]);
    },
  );
