// nhóm: settings-writing
import { expect, test } from "@playwright/test";

// Cài đặt › Soạn thảo và Cài đặt của Truyện, trên dữ liệu mẫu (phiếu P-B78).

const OWN_STORY = "2c31458a-e9f9-5883-9bbc-d7f5317ba6a3";
const LONG_STORY = "c6429ee8-9ad8-42f9-8bba-6fcad040f426";

const frame = (page) => page.locator("[data-feature-frame]");
const row = (page, name) =>
  frame(page)
    .getByRole("listitem")
    .filter({ has: page.getByText(name, { exact: true }) });
const names = (page) => frame(page).getByRole("listitem").locator("b");
const dialog = (page) => page.getByRole("dialog");
const inDialog = (page, name) =>
  dialog(page).getByRole("button", { name, exact: true });
const nameField = (page) => dialog(page).getByLabel("Tên", { exact: true });
const button = (page, name) =>
  frame(page).getByRole("button", { name, exact: true });
const edit = (page, name) => button(page, `Đổi tên hoặc màu của ${name}…`);
const hide = (page, name) => button(page, `Ẩn ${name}…`);
const show = (page, name) => button(page, `Hiện lại ${name}`);
const add = (page) => button(page, "Thêm mục");
const search = (page) => page.getByLabel("Tìm trong danh sách");
const toast = (page) => page.locator("[data-toast]");
const undo = (page) => toast(page).getByRole("button", { name: "Hoàn tác" });
const choose = (page, name) =>
  page.getByRole("radio", { name, exact: true }).locator("..").click();
const applyButton = (page) => button(page, "Áp bộ của Thư viện…");
const convertButton = (page) => button(page, "Chuyển thành bản riêng…");
const mode = (page) => page.locator("[data-mode]");

// Hộp gỡ khỏi trang sau khi focus đã về nơi mở.
const dialogGone = (page) =>
  expect(page.locator("[data-feature-frame] dialog")).toHaveCount(0);

async function open(page, query = "") {
  await page.goto(`/#/p/settings-writing${query}`);
  await expect(
    page.getByRole("heading", { name: "Soạn thảo", exact: true }),
  ).toBeVisible();
}

// Sang màn kia trong cùng trang để giữ dữ liệu trong bộ nhớ.
async function go(page, route, heading) {
  await page.evaluate((hash) => {
    location.hash = hash;
  }, `#/p/${route}`);
  await expect(
    page.getByRole("heading", { name: heading, exact: true }),
  ).toBeVisible();
}

const goLibrary = (page) => go(page, "settings-writing", "Soạn thảo");
const goStory = (page, id) =>
  go(page, `story-settings${id ? `?story=${id}` : ""}`, "Cài đặt của Truyện");

async function startAdd(page, name) {
  await add(page).click();
  await expect(nameField(page)).toBeFocused();
  await nameField(page).fill(name);
}

async function addItem(page, name) {
  await startAdd(page, name);
  await inDialog(page, "Áp dụng").click();
  await dialogGone(page);
}

test("adding a taken name offers four ways and merges without a new item", async ({
  page,
}) => {
  await open(page);
  await startAdd(page, "Bến sông");
  await expect(dialog(page).getByRole("status")).toContainText(
    "«Bến sông» đã có trong danh sách (so không phân biệt dấu, chữ hoa).",
  );
  await expect(inDialog(page, "Áp dụng")).toBeDisabled();
  for (const name of ["Gộp vào mục có sẵn", "Đổi tên", "Giữ cả hai", "Hủy"])
    await expect(inDialog(page, name)).toBeVisible();

  await inDialog(page, "Đổi tên").click();
  await expect(nameField(page)).toHaveValue("");
  await expect(nameField(page)).toBeFocused();
  await expect(dialog(page)).toContainText("Gõ tên khác cho mục này.");

  await nameField(page).fill("Bến sông");
  await inDialog(page, "Gộp vào mục có sẵn").click();
  await dialogGone(page);
  await expect(toast(page)).toContainText("không thêm mục mới");
  await expect(names(page)).toHaveCount(3);

  await startAdd(page, "Bến sông");
  await inDialog(page, "Hủy").click();
  await dialogGone(page);
  await expect(names(page)).toHaveCount(3);
});

test("keeping both numbers the new item and undo removes it", async ({
  page,
}) => {
  await open(page);
  for (const name of ["Bến sông (2)", "Bến sông (3)"]) {
    await startAdd(page, "Bến sông");
    await inDialog(page, "Giữ cả hai").click();
    await dialogGone(page);
    await expect(row(page, name)).toContainText("Chưa dùng");
  }
  await undo(page).click();
  await expect(row(page, "Bến sông (3)")).toHaveCount(0);
  await expect(row(page, "Bến sông (2)")).toHaveCount(1);
});

test("names are compared without marks, and a number makes a new name", async ({
  page,
}) => {
  await open(page);
  const notice = dialog(page).getByRole("status");
  await startAdd(page, "ben song");
  await expect(notice).toContainText("«Bến sông» đã có");
  await nameField(page).fill("Bến sông 2");
  await expect(notice).toHaveCount(0);
  await expect(inDialog(page, "Áp dụng")).toBeEnabled();
  await inDialog(page, "Hủy").click();
  await dialogGone(page);

  await goStory(page, OWN_STORY);
  await startAdd(page, "do ngang");
  await expect(notice).toContainText("«Đò ngang» đã có");
});

test("renaming a used tag previews two stories before it applies", async ({
  page,
}) => {
  await open(page);
  await expect(row(page, "Nhân vật phụ")).toContainText("12 hồ sơ");
  await edit(page, "Nhân vật phụ").click();
  await expect(inDialog(page, "Tiếp")).toBeDisabled();
  await nameField(page).fill("Người qua đường");
  await inDialog(page, "Tiếp").click();
  await expect(
    dialog(page).getByRole("heading", { name: "Xem trước tác động" }),
  ).toBeVisible();
  await expect(dialog(page)).toContainText(
    "Đổi tên Nhân vật phụ → Người qua đường",
  );
  await expect(dialog(page)).toContainText("2 Truyện tham chiếu · 12 hồ sơ");

  await inDialog(page, "Quay lại").click();
  await expect(nameField(page)).toHaveValue("Người qua đường");
  await expect(nameField(page)).toBeFocused();
  await inDialog(page, "Tiếp").click();
  await inDialog(page, "Áp thay đổi").click();
  await dialogGone(page);
  await expect(edit(page, "Người qua đường")).toBeFocused();
  await undo(page).click();
  await expect(row(page, "Nhân vật phụ")).toHaveCount(1);
});

test("changing only the color of a used type previews the color", async ({
  page,
}) => {
  await open(page);
  await choose(page, "Nhãn loại");
  await edit(page, "Địa điểm").click();
  await dialog(page).getByRole("radio", { name: "Màu mặc định" }).focus();
  await page.keyboard.press("ArrowLeft");
  await inDialog(page, "Tiếp").click();
  await expect(dialog(page)).toContainText("Đổi màu Địa điểm · Tím");
  await inDialog(page, "Áp thay đổi").click();
  await dialogGone(page);
  await expect(row(page, "Địa điểm")).toContainText("Tím · 5 hồ sơ");
});

test("merging two tags of one profile counts that profile once", async ({
  page,
}) => {
  await open(page);
  await edit(page, "Bến sông").click();
  await nameField(page).fill("nhan vat phu");
  await inDialog(page, "Gộp vào mục có sẵn").click();
  await expect(dialog(page)).toContainText("Gộp Bến sông → Nhân vật phụ");
  await expect(dialog(page)).toContainText("2 Truyện tham chiếu · 3 hồ sơ");
  await expect(dialog(page)).toContainText("sau khi gộp có 14 hồ sơ");
  await expect(names(page)).toHaveCount(3);
  await inDialog(page, "Áp thay đổi").click();
  await dialogGone(page);
  await expect(row(page, "Nhân vật phụ")).toContainText("14 hồ sơ");
  await expect(row(page, "Bến sông")).toHaveCount(0);
  await expect(edit(page, "Nhân vật phụ")).toBeFocused();
  await undo(page).click();
  await expect(row(page, "Nhân vật phụ")).toContainText("12 hồ sơ");
  await expect(row(page, "Bến sông")).toContainText("3 hồ sơ");
});

test("hiding a used tag previews, keeps its uses and can be shown again", async ({
  page,
}) => {
  await open(page);
  const before = await row(page, "Bến sông").innerText();
  await hide(page, "Bến sông").click();
  await expect(dialog(page)).toContainText("Ẩn Bến sông");
  await expect(dialog(page)).toContainText("2 Truyện tham chiếu · 3 hồ sơ");
  await inDialog(page, "Hủy").click();
  await dialogGone(page);
  await expect(row(page, "Bến sông")).not.toContainText("Đã ẩn");

  await hide(page, "Bến sông").click();
  await inDialog(page, "Áp thay đổi").click();
  await dialogGone(page);
  await expect(row(page, "Bến sông")).toContainText("3 hồ sơ · Đã ẩn");
  await expect(show(page, "Bến sông")).toBeFocused();
  await show(page, "Bến sông").click();
  expect(await row(page, "Bến sông").innerText()).toBe(before);

  // Mục chưa dùng thì ẩn ngay, có Hoàn tác.
  await hide(page, "Địa danh ven sông").click();
  await expect(dialog(page)).toHaveCount(0);
  await expect(row(page, "Địa danh ven sông")).toContainText("Đã ẩn");
  await undo(page).click();
  await expect(row(page, "Địa danh ven sông")).not.toContainText("Đã ẩn");
});

test("merging into a hidden item says so and shows it again", async ({
  page,
}) => {
  await open(page);
  await hide(page, "Địa danh ven sông").click();
  await startAdd(page, "dia danh ven song");
  await expect(dialog(page).getByRole("status")).toContainText("đang ẩn");
  await inDialog(page, "Gộp vào mục có sẵn").click();
  await dialogGone(page);
  await expect(toast(page)).toContainText("hiện lại mục đó");
  await expect(row(page, "Địa danh ven sông")).not.toContainText("Đã ẩn");
  await expect(names(page)).toHaveCount(3);
});

test("a library change reaches following stories only", async ({ page }) => {
  await open(page);
  await addItem(page, "Con nước");
  await goStory(page);
  await expect(mode(page)).toHaveText("Tham chiếu Thư viện");
  await expect(row(page, "Con nước")).toHaveCount(1);
  await expect(add(page)).toHaveCount(0);
  await expect(edit(page, "Con nước")).toHaveCount(0);

  await goStory(page, OWN_STORY);
  await expect(mode(page)).toHaveText("Bản riêng");
  await expect(row(page, "Con nước")).toHaveCount(0);
  await expect(names(page)).toHaveText([
    "Nhân vật phụ",
    "Bến sông",
    "Đò ngang",
    "Xóm chài",
  ]);
});

test("a story turns its reference into an own copy to edit", async ({
  page,
}) => {
  await open(page);
  await goStory(page);
  await applyButton(page).click();
  await expect(
    dialog(page).getByRole("radio", { name: /^Tham chiếu/ }),
  ).toBeFocused();
  await expect(inDialog(page, "Áp bộ")).toBeDisabled();
  await inDialog(page, "Quay lại").click();
  await dialogGone(page);

  await convertButton(page).click();
  await inDialog(page, "Chép và chuyển").click();
  await dialogGone(page);
  await expect(mode(page)).toHaveText("Bản riêng");
  await expect(convertButton(page)).toHaveCount(0);
  await expect(applyButton(page)).toBeFocused();
  await expect(row(page, "Nhân vật phụ")).toContainText("7 hồ sơ");

  await edit(page, "Nhân vật phụ").click();
  await nameField(page).fill("Người làng");
  await inDialog(page, "Tiếp").click();
  await expect(dialog(page)).toContainText("7 hồ sơ trong Truyện này");
  await expect(dialog(page)).not.toContainText("Truyện tham chiếu");
  await inDialog(page, "Áp thay đổi").click();
  await dialogGone(page);
  await expect(row(page, "Người làng")).toHaveCount(1);

  await goLibrary(page);
  await expect(row(page, "Nhân vật phụ")).toContainText("5 hồ sơ");
  await edit(page, "Nhân vật phụ").click();
  await nameField(page).fill("Khách qua đò");
  await inDialog(page, "Tiếp").click();
  await expect(dialog(page)).toContainText("1 Truyện tham chiếu · 5 hồ sơ");
});

test("applying the library to an own copy previews what stays and what goes", async ({
  page,
}) => {
  await open(page);
  await goStory(page, OWN_STORY);
  const before = await names(page).allInnerTexts();
  await applyButton(page).click();
  await dialog(page)
    .getByRole("radio", { name: /^Tham chiếu/ })
    .check({ force: true });
  await inDialog(page, "Tiếp").click();
  const section = (title) =>
    dialog(page).locator("section").filter({ hasText: title });
  await expect(section("Ở lại Truyện này, chỉ đọc")).toContainText(
    "Đò ngang · Thẻ Wiki · 2 hồ sơ",
  );
  await expect(section("Bỏ, vì chưa dùng")).toContainText("Xóm chài");
  await expect(section("Nối với mục cùng tên")).toContainText("Bến sông");
  await inDialog(page, "Áp bộ").click();
  await dialogGone(page);

  await expect(mode(page)).toHaveText("Tham chiếu Thư viện");
  await expect(applyButton(page)).toBeFocused();
  await expect(row(page, "Đò ngang")).toContainText("Chỉ có ở Truyện này");
  await expect(row(page, "Xóm chài")).toHaveCount(0);
  await expect(row(page, "Địa danh ven sông")).toHaveCount(1);
  await expect(add(page)).toHaveCount(0);

  await undo(page).click();
  await expect(mode(page)).toHaveText("Bản riêng");
  expect(await names(page).allInnerTexts()).toEqual(before);
  await expect(row(page, "Đò ngang")).not.toContainText("Chỉ có ở");
});

test("a following story links a kept item once the library has its name", async ({
  page,
}) => {
  await open(page);
  await goStory(page, OWN_STORY);
  await applyButton(page).click();
  await dialog(page)
    .getByRole("radio", { name: /^Tham chiếu/ })
    .check({ force: true });
  await inDialog(page, "Tiếp").click();
  await inDialog(page, "Áp bộ").click();
  await dialogGone(page);

  // Chưa có tên trùng: chọn lại Tham chiếu thì không có gì để áp.
  await applyButton(page).click();
  await expect(inDialog(page, "Áp bộ")).toBeDisabled();
  await inDialog(page, "Quay lại").click();
  await dialogGone(page);

  await goLibrary(page);
  await addItem(page, "do ngang");
  await goStory(page, OWN_STORY);
  // Không tự nối: hai dòng cho tới khi tác giả áp lại.
  await expect(row(page, "Đò ngang")).toContainText("Chỉ có ở Truyện này");
  await expect(row(page, "do ngang")).toContainText("Chưa dùng");

  await applyButton(page).click();
  await expect(
    dialog(page).getByRole("radio", { name: /^Tham chiếu/ }),
  ).toBeChecked();
  await inDialog(page, "Tiếp").click();
  await expect(
    dialog(page).locator("section").filter({ hasText: "Nối với mục cùng tên" }),
  ).toContainText("do ngang · Thẻ Wiki");
  await inDialog(page, "Áp bộ").click();
  await dialogGone(page);
  await expect(mode(page)).toHaveText("Tham chiếu Thư viện");
  await expect(row(page, "Đò ngang")).toHaveCount(0);
  await expect(row(page, "do ngang")).toContainText("2 hồ sơ");
  await expect(row(page, "do ngang")).not.toContainText("Chỉ có ở");

  await undo(page).click();
  await expect(row(page, "Đò ngang")).toContainText("Chỉ có ở Truyện này");
  await expect(row(page, "do ngang")).toContainText("Chưa dùng");
});

test("keeping both closes quietly when the item already has that name", async ({
  page,
}) => {
  await open(page);
  // Mục chưa dùng: «Địa danh ven sông» đổi thành «Bến sông (2)».
  await edit(page, "Địa danh ven sông").click();
  await nameField(page).fill("Bến sông (2)");
  await inDialog(page, "Áp dụng").click();
  await dialogGone(page);
  // Mục đang dùng: «Nhân vật phụ» đổi thành «Bến sông (3)».
  await edit(page, "Nhân vật phụ").click();
  await nameField(page).fill("Bến sông (3)");
  await inDialog(page, "Tiếp").click();
  await inDialog(page, "Áp thay đổi").click();
  await dialogGone(page);
  const before = await names(page).allInnerTexts();

  for (const name of ["Bến sông (2)", "Bến sông (3)"]) {
    const last = await toast(page).innerText();
    await edit(page, name).click();
    await nameField(page).fill("Bến sông");
    // Số trống kế tiếp của mục (3) là chính nó, vì (2) đã có mục khác giữ.
    await inDialog(page, "Giữ cả hai").click();
    await dialogGone(page);
    await expect(edit(page, name)).toBeFocused();
    expect(await names(page).allInnerTexts()).toEqual(before);
    expect(await toast(page).innerText()).toBe(last);
  }

  // Tên giữ nguyên nhưng đổi màu: chỉ là đổi màu, không báo đổi tên.
  await edit(page, "Bến sông (2)").click();
  await nameField(page).fill("Bến sông");
  await dialog(page).getByRole("radio", { name: "Tím" }).check({ force: true });
  await inDialog(page, "Giữ cả hai").click();
  await dialogGone(page);
  await expect(row(page, "Bến sông (2)")).toContainText("Tím");
  await expect(toast(page)).toContainText("Đã sửa Bến sông (2).");
});

test("each situation shows its own sentence", async ({ page }) => {
  const ADD_FIRST =
    "Chưa có mục trong danh sách này. Chọn Thêm mục để bắt đầu.";
  await open(page, "?state=first");
  await expect(frame(page)).toContainText(ADD_FIRST);
  await addItem(page, "Bến sông");
  await expect(row(page, "Bến sông")).toHaveCount(1);

  await open(page, "?state=no_match");
  await expect(search(page)).not.toHaveValue("");
  await expect(frame(page)).toContainText(
    "Không có mục khớp. Thử tên khác hoặc xóa chữ đang tìm.",
  );
  await search(page).fill("ben");
  await expect(names(page)).toHaveText(["Bến sông"]);

  // Tên mới không còn khớp ô tìm: hàng rời danh sách, focus về ô tìm.
  await edit(page, "Bến sông").click();
  await nameField(page).fill("Cầu tre");
  await inDialog(page, "Tiếp").click();
  await inDialog(page, "Áp thay đổi").click();
  await dialogGone(page);
  await expect(search(page)).toBeFocused();
});

for (const [state, message] of [
  ["read_only", /chỉ/],
  ["locked", /./],
]) {
  test(`${state} dims every write but still reads and opens`, async ({
    page,
  }) => {
    await open(page, `?state=${state}`);
    await expect(frame(page).getByRole("status")).toContainText(message);
    await expect(add(page)).toBeDisabled();
    await expect(edit(page, "Bến sông")).toBeDisabled();
    await expect(hide(page, "Bến sông")).toBeDisabled();
    await expect(
      page.getByRole("switch", { name: "Tô vai trò trong vùng viết" }),
    ).toBeDisabled();
    await expect(page.getByRole("radio", { name: "Segoe UI" })).toBeDisabled();
    await expect(
      page.getByRole("radio", { name: "Lớn", exact: true }),
    ).toBeDisabled();
    await choose(page, "Loại cảnh");
    await expect(row(page, "Hội thoại")).toContainText("18 cảnh");
    await search(page).fill("hoi tuong");
    await expect(names(page)).toHaveText(["Hồi tưởng"]);
    await button(page, "Mở danh sách công cụ…").click();
    await expect(toast(page)).toBeVisible();

    await goStory(page, `${OWN_STORY}&state=${state}`);
    await expect(applyButton(page)).toBeDisabled();
    await expect(add(page)).toBeDisabled();
    await expect(edit(page, "Đò ngang")).toBeDisabled();
    await go(page, `story-settings?state=${state}`, "Cài đặt của Truyện");
    await expect(convertButton(page)).toBeDisabled();
  });
}

test("undoing a list change keeps the font chosen in between", async ({
  page,
}) => {
  await open(page);
  await hide(page, "Địa danh ven sông").click();
  await choose(page, "Segoe UI");
  await page
    .getByRole("switch", { name: "Tô vai trò trong vùng viết" })
    .click();
  await undo(page).click();
  await expect(row(page, "Địa danh ven sông")).not.toContainText("Đã ẩn");
  await expect(page.getByRole("radio", { name: "Segoe UI" })).toBeChecked();
  await expect(
    page.getByRole("switch", { name: "Tô vai trò trong vùng viết" }),
  ).toBeChecked();
});

test("a link opens the right list with focus on its item", async ({ page }) => {
  await open(page, "?list=scene&focus=scene-transition");
  await expect(page.getByRole("radio", { name: "Loại cảnh" })).toBeChecked();
  await expect(row(page, "Chuyển cảnh")).toBeFocused();
  await page.goto(
    "/#/p/settings-writing?state=many&list=tag&focus=tag-many-150",
  );
  await expect(row(page, "Bến số 150")).toBeFocused();
  await expect(row(page, "Bến số 150")).toBeInViewport();
});

test("Escape returns focus to the opener at every step", async ({ page }) => {
  await open(page);
  await edit(page, "Nhân vật phụ").click();
  await page.keyboard.press("Escape");
  await dialogGone(page);
  await expect(edit(page, "Nhân vật phụ")).toBeFocused();

  await edit(page, "Nhân vật phụ").click();
  await nameField(page).fill("Khách");
  await page.keyboard.press("Enter");
  await expect(inDialog(page, "Áp thay đổi")).toBeVisible();
  await page.keyboard.press("Escape");
  await dialogGone(page);
  await expect(edit(page, "Nhân vật phụ")).toBeFocused();
  await expect(row(page, "Nhân vật phụ")).toHaveCount(1);

  await goStory(page);
  for (const opener of [applyButton(page), convertButton(page)]) {
    await opener.click();
    await expect(dialog(page)).toBeVisible();
    await page.keyboard.press("Escape");
    await dialogGone(page);
    await expect(opener).toBeFocused();
  }
});

test("Enter while Telex is composing does not submit", async ({ page }) => {
  await open(page);
  await startAdd(page, "Cầu tr");
  const cdp = await page.context().newCDPSession(page);
  await cdp.send("Input.imeSetComposition", {
    text: "e",
    selectionStart: 1,
    selectionEnd: 1,
  });
  for (const key of ["Enter", "Escape"]) {
    // Chromium báo phím của bộ gõ bằng mã 229.
    await nameField(page).evaluate((node, name) => {
      node.dispatchEvent(
        new KeyboardEvent("keydown", {
          key: name,
          keyCode: 229,
          isComposing: true,
          bubbles: true,
          cancelable: true,
        }),
      );
    }, key);
    await expect(nameField(page)).toBeVisible();
  }
  await cdp.send("Input.insertText", { text: "e" });
  await expect(nameField(page)).toHaveValue("Cầu tre");
  await page.keyboard.press("Enter");
  await dialogGone(page);
  await expect(row(page, "Cầu tre")).toHaveCount(1);
});

test("a double click on next does not accept the preview", async ({ page }) => {
  await open(page);
  await edit(page, "Nhân vật phụ").click();
  await nameField(page).fill("Khách");
  await inDialog(page, "Tiếp").dblclick();
  await expect(inDialog(page, "Áp thay đổi")).toBeVisible();
});

const overflow = (page) =>
  page.evaluate(
    () =>
      document.querySelector("[data-scroll-pane]").scrollWidth -
      document.querySelector("[data-scroll-pane]").clientWidth,
  );

test("two hundred tags scroll inside the block under a still search box", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await open(page, "?state=many");
  await expect(names(page)).toHaveCount(200);
  const list = page.getByRole("list", { name: "Thẻ Wiki" });
  const heading = page.getByRole("heading", {
    name: "Bộ danh sách của Thư viện",
  });
  await heading.evaluate((node) => node.scrollIntoView());
  const top = async (locator) => (await locator.boundingBox()).y;
  const before = [await top(heading), await top(search(page))];
  const moved = await list.evaluate((node) => {
    node.scrollTop = node.scrollHeight;
    return node.scrollTop;
  });
  expect(moved).toBeGreaterThan(1000);
  expect([await top(heading), await top(search(page))]).toEqual(before);
  await expect(names(page).last()).toBeInViewport();
});

for (const [route, heading] of [
  ["settings-writing", "Soạn thảo"],
  ["settings-writing?state=many", "Soạn thảo"],
  ["story-settings", "Cài đặt của Truyện"],
  [`story-settings?story=${OWN_STORY}`, "Cài đặt của Truyện"],
  [`story-settings?story=${LONG_STORY}`, "Cài đặt của Truyện"],
]) {
  test(`${route} fits 1,100 px and a 595 px slot with large targets`, async ({
    page,
  }) => {
    await page.setViewportSize({ width: 1100, height: 800 });
    await page.goto(`/#/p/${route}`);
    await expect(
      page.getByRole("heading", { name: heading, exact: true }),
    ).toBeVisible();
    expect(await overflow(page)).toBe(0);

    // Khe thật của trang Cài đặt ở cửa sổ 1.100 px.
    const wide = await frame(page).evaluate((node) => {
      node.style.boxSizing = "content-box";
      node.style.padding = "0";
      node.style.inlineSize = "595px";
      node.style.flex = "none";
      const right = node.getBoundingClientRect().right;
      return {
        width: node.clientWidth,
        spill: [...node.querySelectorAll("*")].filter(
          (child) => child.getBoundingClientRect().right > right + 0.5,
        ).length,
        scroll: node.scrollWidth - node.clientWidth,
        small: [...node.querySelectorAll("button, label, input[type=search]")]
          .map((child) => child.getBoundingClientRect())
          .filter((box) => box.width < 24 || box.height < 24).length,
      };
    });
    expect(wide).toEqual({ width: 595, spill: 0, scroll: 0, small: 0 });
  });
}

test("the dialog color targets are at least 24 px", async ({ page }) => {
  await open(page);
  await add(page).click();
  const sizes = await dialog(page)
    .getByRole("radio")
    .evaluateAll((nodes) =>
      nodes.map((node) => {
        const { width, height } = node.getBoundingClientRect();
        return Math.min(width, height);
      }),
    );
  expect(sizes).toHaveLength(6);
  expect(Math.min(...sizes)).toBeGreaterThanOrEqual(24);
});

test("P-E56 case 11 converting previews the items that share a library name", async ({
  page,
}) => {
  await open(page);
  await goStory(page, OWN_STORY);
  await applyButton(page).click();
  await dialog(page)
    .getByRole("radio", { name: /^Tham chiếu/ })
    .check({ force: true });
  await inDialog(page, "Tiếp").click();
  await inDialog(page, "Áp bộ").click();
  await dialogGone(page);
  await goLibrary(page);
  await addItem(page, "do ngang");
  await goStory(page, OWN_STORY);

  await convertButton(page).click();
  await expect(
    dialog(page).locator("section").filter({ hasText: "Nối với mục cùng tên" }),
  ).toContainText("do ngang · Thẻ Wiki");
  await expect(dialog(page).getByRole("radio")).toHaveCount(0);
  // «Quay lại» khi mở thẳng bước xem trước là thôi, không đổi gì.
  await inDialog(page, "Quay lại").click();
  await dialogGone(page);
  await expect(mode(page)).toHaveText("Tham chiếu Thư viện");
  await expect(row(page, "Đò ngang")).toContainText("Chỉ có ở Truyện này");

  await convertButton(page).click();
  await inDialog(page, "Áp bộ").click();
  await dialogGone(page);
  await expect(mode(page)).toHaveText("Bản riêng");
  await expect(row(page, "Đò ngang")).toHaveCount(0);
  await expect(row(page, "do ngang")).toContainText("2 hồ sơ");
  // Nút vừa bấm không còn: tiêu điểm sang nút áp bộ.
  await expect(applyButton(page)).toBeFocused();
});

test("P-F75 auto pair and the quote style have rows with their defaults", async ({
  page,
}) => {
  await open(page);
  const autoPair = page.getByRole("switch", { name: "Tự đóng ngoặc" });
  const style = page.getByRole("radiogroup", { name: "Kiểu ngoặc kép" });
  const radio = (name) => style.getByRole("radio", { name, exact: true });
  await expect(autoPair).toBeChecked();
  await expect(radio("Cong")).toBeChecked();
  await autoPair.click();
  await choose(page, "Thẳng");
  await expect(autoPair).not.toBeChecked();
  await expect(radio("Thẳng")).toBeChecked();

  await open(page, "?state=read_only");
  await expect(autoPair).toBeDisabled();
  await expect(radio("Thẳng")).toBeDisabled();
});
