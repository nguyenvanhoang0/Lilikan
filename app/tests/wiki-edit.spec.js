// nhóm: wiki-edit
import { expect, test } from "@playwright/test";
import { pageTop, scrollPageTo } from "./support/page-scroll.js";
import { readFile } from "node:fs/promises";

// Tạo và soạn hồ sơ Wiki trên dữ liệu mẫu (phiếu P-B66).

const SAU = "00000000-0000-0000-0000-000000000022";
const MERGED = "4575de41-6393-5ae5-b6b8-d988a074c2d1";
const UPSTREAM = "Chèo đò ngược con nước";
const PROPERTIES = "Đặc tính và công dụng";

const title = (page) => page.getByRole("heading", { level: 1 });
const nameBox = (page) => page.getByRole("textbox", { name: "Tên hồ sơ" });
const card = (page, name) => page.getByRole("region", { name, exact: true });
const body = (page, name) =>
  page.getByRole("textbox", { name: `Bài viết · ${name}` });
const button = (page, name) => page.getByRole("button", { name, exact: true });
const wikiMenu = (page) => button(page, "Mục Wiki");
const dialog = (page) => page.getByRole("dialog");
const item = (page, name) => page.getByRole("menuitem", { name, exact: true });
const toast = (page, text) =>
  page.getByRole("status").filter({ hasText: text });

async function open(page, route = "wiki-edit-sample") {
  await page.goto(`/#/p/${route}`);
  await expect(title(page).or(page.getByText("Không tìm thấy"))).toBeVisible();
}

async function command(page, trigger, name) {
  await button(page, trigger).click();
  await item(page, name).click();
}

async function tick(page, menuItem, ...labels) {
  await command(page, "Mục Wiki", menuItem);
  for (const label of labels)
    await dialog(page).getByRole("checkbox", { name: label }).check();
  await button(page, "Xong").click();
  await expect(dialog(page)).toBeHidden();
}

const setMode = (page, name) =>
  page.getByRole("radio", { name, exact: true }).check();

async function box(locator) {
  const result = await locator.boundingBox();
  expect(result).not.toBeNull();
  return result;
}

const fitsWidth = (page) =>
  page.evaluate(
    () =>
      document.querySelector("[data-scroll-pane]").scrollWidth <=
      document.querySelector("[data-scroll-pane]").clientWidth,
  );

test("creates a profile without a form, asking first when the name is taken", async ({
  page,
}) => {
  await open(page, "wiki-new-sample");
  await expect(title(page)).toHaveText("Hồ sơ mới");
  await expect(page.getByText(/^Trang trống\. Mở Mục Wiki ▾/)).toBeVisible();
  await expect(page.getByRole("radiogroup")).toHaveCount(0);

  await nameBox(page).fill("Ông Sáu");
  await expect(
    page.getByText("Đã có hồ sơ tên «Ông Sáu» (Nhân vật)."),
  ).toBeVisible();
  await expect(button(page, "Mở hồ sơ đó")).toBeVisible();
  await expect(button(page, "Vẫn tạo hồ sơ mới")).toBeVisible();
  await expect(page.getByText("Thêm làm bí danh")).toHaveCount(0);
  // Đang trùng tên thì Enter và mất focus chưa tạo.
  await nameBox(page).press("Enter");
  await nameBox(page).blur();
  await expect(title(page)).toHaveText("Hồ sơ mới");

  await nameBox(page).fill("Bà Tư");
  await expect(button(page, "Mở hồ sơ đó")).toHaveCount(0);
  await nameBox(page).press("Enter");
  await expect(title(page)).toHaveText("Bà Tư");
  await expect(toast(page, "Đã tạo hồ sơ «Bà Tư».")).toBeVisible();

  await tick(page, "Gắn nhãn…", "Nhân vật");
  await expect(
    page.locator(".types").getByText("Loại: Nhân vật"),
  ).toBeVisible();
  await tick(page, "Thêm hoặc bỏ mục…", "Tính cách và động cơ");
  await setMode(page, "Điền trường");
  const personality = card(page, "Tính cách và động cơ");
  await personality.getByRole("button", { name: /^Thêm nội dung/ }).click();
  await expect(
    personality.getByLabel("Tính cách", { exact: true }).last(),
  ).toBeFocused();
  await page.keyboard.type("Hay cười");
  await personality.getByRole("textbox", { name: "Giọng nói" }).fill("Khàn");

  await command(page, "Lệnh của trường Giọng nói", "Ẩn trường");
  await expect(
    personality.getByRole("textbox", { name: "Giọng nói" }),
  ).toHaveCount(0);
  await expect(personality).toContainText(
    "1 trường ẩn ở mọi hồ sơ của Truyện · Giọng nói (giữ giá trị, kiểu và mã)",
  );
  await button(page, "Hiện lại Giọng nói").click();
  await expect(
    personality.getByRole("textbox", { name: "Giọng nói" }),
  ).toHaveValue("Khàn");
  await expect(
    personality.getByRole("textbox", { name: "Tính cách" }),
  ).toHaveValue("Hay cười");
});

test("leaving the name box lists the profile, and a listed name is taken", async ({
  page,
}) => {
  await open(page, "wiki-new-sample");
  await nameBox(page).fill("  Bà Tư ");
  // Một lần bấm vừa làm ô tên mất focus vừa mở được menu.
  await wikiMenu(page).click();
  await expect(page.getByRole("menu")).toBeVisible();
  await expect(title(page)).toHaveText("Bà Tư");
  await page.keyboard.press("Escape");

  await page.goto("/#/p/wiki-edit-sample");
  await expect(title(page)).toHaveText("Con đò của ông Sáu");
  await page.goto("/#/p/wiki-new-sample");
  await expect(nameBox(page)).toHaveValue("");
  await nameBox(page).fill("ba tu");
  await expect(page.getByText("Đã có hồ sơ tên «Bà Tư».")).toBeVisible();
  await button(page, "Vẫn tạo hồ sơ mới").click();
  await expect(title(page)).toHaveText("ba tu");
  await expect(button(page, "Mở hồ sơ đó")).toHaveCount(0);

  // Rời trang khi con trỏ còn trong ô tên: chưa xác nhận nên không tạo.
  await page.goto("/#/p/wiki-edit-sample");
  await expect(title(page)).toHaveText("Con đò của ông Sáu");
  await page.goto("/#/p/wiki-new-sample");
  await nameBox(page).fill("Cô Út");
  await page.goto("/#/p/wiki-edit-sample");
  await expect(title(page)).toHaveText("Con đò của ông Sáu");
  await command(page, "Lệnh của mục Tổng quan", "Trích dẫn từ hồ sơ khác…");
  await expect(dialog(page).getByRole("listitem")).toHaveText([
    /^Hạnh/,
    /^Ông Sáu/,
    /^Bến Gió/,
    /^Làng Hạ/,
    /^Châu Hải Đông/,
    /^Cha Hạnh/,
    /^Mẹ Hạnh/,
    /^Bà Tư/,
    /^ba tu/,
  ]);
});

test("only a move inside the page confirms the name", async ({ page }) => {
  await open(page, "wiki-new-sample");
  await nameBox(page).fill("Bà Tư");
  // Đổi cửa sổ: ô vẫn là phần tử đang chọn của trang khi nhận blur.
  await nameBox(page).evaluate((input) =>
    input.dispatchEvent(new FocusEvent("blur")),
  );
  await expect(title(page)).toHaveText("Hồ sơ mới");
  // Đang ghép vần thì chưa xong tên.
  await nameBox(page).dispatchEvent("compositionstart");
  await nameBox(page).blur();
  await expect(title(page)).toHaveText("Hồ sơ mới");
  await nameBox(page).focus();
  await nameBox(page).dispatchEvent("compositionend");
  // Bấm lối đi nơi khác: rời trang, không tạo.
  await page.getByRole("link", { name: "Danh mục màn" }).focus();
  await expect(title(page)).toHaveText("Hồ sơ mới");
  await expect(nameBox(page)).toBeEditable();
  // Bấm chỗ trống trong trang thì tạo.
  await nameBox(page).focus();
  await page.getByText(/^Trang trống\. Mở Mục Wiki/).click();
  await expect(title(page)).toHaveText("Bà Tư");
});

test("matches names without accents, aliases and merged names", async ({
  page,
}) => {
  await open(page, "wiki-new-sample");
  for (const [typed, message] of [
    [" ong sau ", "Đã có hồ sơ tên «Ông Sáu» (Nhân vật)."],
    ["Ông lái đò", "«Ông lái đò» là tên khác của hồ sơ «Ông Sáu» (Nhân vật)."],
    ["Sáu lái đò", "«Sáu lái đò» là tên khác của hồ sơ «Ông Sáu» (Nhân vật)."],
  ]) {
    await nameBox(page).fill(typed);
    await expect(page.getByText(message)).toBeVisible();
  }
  await nameBox(page).fill("Ông Sá");
  await expect(button(page, "Mở hồ sơ đó")).toHaveCount(0);
  await nameBox(page).fill("Sáu lái đò");
  await button(page, "Mở hồ sơ đó").click();
  await expect(page).toHaveURL(
    new RegExp(`wiki-edit-sample\\?profile=${SAU}$`),
  );
  await expect(title(page)).toHaveText("Ông Sáu");
});

test("an exact match wins over one that only differs in accents", async ({
  page,
}) => {
  await open(page);
  const found = await page.evaluate(async () => {
    const { blankProfile, findSameName } =
      await import("/src/lib/features/wiki-edit/profile.ts");
    const profiles = [blankProfile("a", "Bà Từ"), blankProfile("b", "Bà Tư")];
    return [
      findSameName("Bà Tư", profiles)?.profile.id,
      findSameName("ba tu", profiles)?.profile.id,
      findSameName("Bà Tư", profiles, "b")?.profile.id,
      findSameName("  ", [blankProfile("c", "")])?.profile.id,
    ];
  });
  expect(found).toEqual(["b", "a", "a", undefined]);
});

test("asks before dropping a new page that already has content", async ({
  page,
}) => {
  await open(page, "wiki-new-sample");
  await tick(page, "Gắn nhãn…", "Nhân vật");
  await nameBox(page).fill("Ông Sáu");
  await button(page, "Mở hồ sơ đó").click();
  await expect(dialog(page)).toContainText("Bỏ trang hồ sơ mới?");
  await page.keyboard.press("Escape");
  await expect(dialog(page)).toBeHidden();
  await expect(button(page, "Mở hồ sơ đó")).toBeFocused();
  await expect(
    page.locator(".types").getByText("Loại: Nhân vật"),
  ).toBeVisible();

  await button(page, "Mở hồ sơ đó").click();
  await button(page, "Bỏ trang mới").click();
  await expect(title(page)).toHaveText("Ông Sáu");
  await expect(dialog(page)).toHaveCount(0);
});

test("leaving the route asks only when the new page has content", async ({
  page,
}) => {
  const away = (hash) =>
    page.evaluate((next) => {
      location.hash = next;
    }, hash);
  await open(page);
  await open(page, "wiki-new-sample");
  await expect(title(page)).toHaveText("Hồ sơ mới");
  await tick(page, "Thêm hoặc bỏ mục…", "Tổng quan");
  await card(page, "Tổng quan")
    .getByRole("button", { name: /^Thêm nội dung/ })
    .click();
  await page.keyboard.type("Đoạn đã viết");

  await away("#/p/wiki-browse");
  await expect(dialog(page)).toContainText("Bỏ trang hồ sơ mới?");
  await expect(page).toHaveURL(/#\/p\/wiki-new-sample$/);
  await button(page, "Ở lại").click();
  await expect(dialog(page)).toBeHidden();
  await expect(body(page, "Tổng quan")).toHaveText("Đoạn đã viết");
  await expect(body(page, "Tổng quan")).toBeFocused();

  // Nút Lùi cũng hỏi; Esc là ở lại.
  await page.evaluate(() => history.back());
  await expect(dialog(page)).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(body(page, "Tổng quan")).toHaveText("Đoạn đã viết");
  await expect(page).toHaveURL(/#\/p\/wiki-new-sample$/);

  // Hai lượt đổi địa chỉ liền nhau: ở lại đúng trang, đồng ý thì tới đích sau cùng.
  await page.evaluate(() => {
    location.hash = "#/library";
    location.hash = "#/p/wiki-edit-sample";
  });
  await expect(dialog(page)).toBeVisible();
  await expect(page).toHaveURL(/#\/p\/wiki-new-sample$/);
  await button(page, "Bỏ trang mới").click();
  await expect(title(page)).toHaveText("Con đò của ông Sáu");
  await expect(page).toHaveURL(/#\/p\/wiki-edit-sample$/);

  // Trang chỉ có tên thì rời ngay; hồ sơ đã vào danh sách cũng vậy.
  await open(page, "wiki-new-sample");
  await nameBox(page).fill("Cô Út");
  await away("#/p/wiki-edit-sample");
  await expect(title(page)).toHaveText("Con đò của ông Sáu");
  await open(page, "wiki-new-sample");
  await tick(page, "Gắn nhãn…", "Nhân vật");
  await nameBox(page).fill("Cô Út");
  await nameBox(page).press("Enter");
  await expect(title(page)).toHaveText("Cô Út");
  await away("#/p/wiki-edit-sample");
  await expect(title(page)).toHaveText("Con đò của ông Sáu");
});

test("the first label comes first", async ({ page }) => {
  await open(page, "wiki-new-sample");
  await tick(page, "Gắn nhãn…", "Vật phẩm", "Nhân vật");
  await expect(page.locator(".types")).toContainText(
    "Loại: Vật phẩm, Nhân vật",
  );
});

test("focus moves on when the pressed button goes away", async ({ page }) => {
  await open(page);
  await setMode(page, "Điền trường");
  const status = card(page, "Tình trạng");
  await command(page, "Lệnh của trường Neo đậu", "Ẩn trường");
  await expect(button(page, "Hiện lại Neo đậu")).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(status.getByRole("textbox", { name: "Neo đậu" })).toBeFocused();
  // Trường không có ô nhập thì về nút ⋯ của trường.
  await command(page, "Lệnh của trường Chủ hiện tại", "Ẩn trường");
  await page.keyboard.press("Enter");
  await expect(button(page, "Lệnh của trường Chủ hiện tại")).toBeFocused();
  // Ở Bản thảo trường trống không hiện: về đầu mục.
  await command(page, "Lệnh của trường Ngoại hình", "Ẩn trường");
  await setMode(page, "Bản thảo");
  await button(page, "Hiện lại Ngoại hình").press("Enter");
  await expect(page.getByRole("heading", { name: "Tình trạng" })).toBeFocused();

  await command(page, `Lệnh của mục ${PROPERTIES}`, "Bỏ mục");
  await expect(button(page, `Hiện lại ${PROPERTIES}`)).toBeFocused();
  await page.getByRole("button", { name: "Hoàn tác" }).press("Enter");
  const heading = page.getByRole("heading", { name: PROPERTIES });
  await expect(heading).toBeFocused();
  await command(page, `Lệnh của mục ${PROPERTIES}`, "Bỏ mục");
  await page.keyboard.press("Enter");
  await expect(heading).toBeFocused();

  // Mục trống bỏ là hết, không có «Hiện lại».
  await tick(page, "Thêm hoặc bỏ mục…", "Nguồn và ghi chú");
  await command(page, "Lệnh của mục Nguồn và ghi chú", "Bỏ mục");
  await expect(wikiMenu(page)).toBeFocused();

  await command(page, "Mục Wiki", "Thêm hoặc bỏ mục…");
  await button(page, "Hiện mục của nhãn khác").press("Enter");
  await expect(
    dialog(page).getByRole("checkbox", { name: "Chỉ số và năng lực" }),
  ).toBeFocused();
  await page.keyboard.press("Escape");

  await open(page, "wiki-new-sample");
  await nameBox(page).fill("Ông Sáu");
  await button(page, "Vẫn tạo hồ sơ mới").press("Enter");
  await expect(nameBox(page)).toBeFocused();
});

test("splits a written item into its own profile and undoes it in place", async ({
  page,
}) => {
  await open(page);
  const properties = card(page, PROPERTIES);
  const text = "Chỉ ông Sáu chèo được lúc nước ròng";
  await expect(properties).toContainText(`${UPSTREAM}. ${text}`);
  await button(page, "Lệnh của mục Tổng quan").click();
  await expect(item(page, "Tách thành hồ sơ riêng…")).toHaveCount(0);
  await page.keyboard.press("Escape");

  await command(page, `Lệnh của mục ${PROPERTIES}`, "Tách thành hồ sơ riêng…");
  await expect(dialog(page)).toContainText(
    `Tách «${UPSTREAM}» thành hồ sơ riêng?`,
  );
  // Focus vào «Loại», không vào ×: Enter không được đóng hộp mà chưa tách (P-F11, ca 9).
  await page.keyboard.press("Enter");
  await expect(dialog(page)).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(dialog(page)).toBeVisible();
  await dialog(page).getByRole("combobox", { name: /^Loại/ }).click();
  await page.getByRole("option", { name: "Thuật ngữ" }).click();
  await button(page, "Tách").click();
  const quote = properties.getByRole("button", {
    name: `Trích dẫn · ${UPSTREAM} (Thuật ngữ)`,
  });
  await expect(quote).toHaveAttribute("aria-expanded", "false");
  await expect(properties).not.toContainText(`${UPSTREAM}. ${text}`);
  await quote.click();
  await expect(properties).toContainText(text);

  // Chữ gõ sau khi tách không bị Hoàn tác xóa.
  await body(page, PROPERTIES).click();
  await page.keyboard.type("Gỗ sao");
  await page.getByRole("button", { name: "Hoàn tác" }).click();
  await expect(properties).toContainText(`${UPSTREAM}. ${text}`);
  await expect(quote).toHaveCount(0);
  await expect(body(page, PROPERTIES)).toHaveText("Gỗ sao");
  await command(page, `Lệnh của mục ${PROPERTIES}`, "Trích dẫn từ hồ sơ khác…");
  await expect(
    page.getByRole("list", { name: "Hồ sơ trong Truyện" }).getByRole("button"),
  ).toHaveText([
    /^Hạnh/,
    /^Ông Sáu/,
    /^Bến Gió/,
    /^Làng Hạ/,
    /^Châu Hải Đông/,
    /^Cha Hạnh/,
    /^Mẹ Hạnh/,
  ]);
});

test("a split profile keeps the text and says where it is quoted", async ({
  page,
}) => {
  await open(page);
  await command(page, `Lệnh của mục ${PROPERTIES}`, "Tách thành hồ sơ riêng…");
  await button(page, "Tách").click();
  await page
    .getByRole("button", {
      name: new RegExp(`^.?Trích dẫn · ${UPSTREAM}|Trích dẫn · ${UPSTREAM}`),
    })
    .click();
  await card(page, PROPERTIES)
    .getByRole("button", { name: "Mở hồ sơ" })
    .click();
  await expect(title(page)).toHaveText(UPSTREAM);
  await expect(
    page.locator(".types").getByText("Loại: Hệ thống, quy tắc"),
  ).toBeVisible();
  await expect(body(page, "Tổng quan")).toContainText("Chỉ ông Sáu chèo được");
  await expect(card(page, "Nguồn và ghi chú")).toContainText(
    "Được trích ở: Con đò của ông Sáu",
  );
});

test("undoing a split from the new profile returns to the source", async ({
  page,
}) => {
  await open(page);
  await command(page, `Lệnh của mục ${PROPERTIES}`, "Tách thành hồ sơ riêng…");
  await button(page, "Tách").click();
  const properties = card(page, PROPERTIES);
  await expect(properties).toContainText("Sửa ở hồ sơ đó.");
  await properties
    .getByRole("button", { name: `Trích dẫn · ${UPSTREAM}` })
    .click();
  await properties.getByRole("button", { name: "Mở hồ sơ" }).click();
  await expect(title(page)).toHaveText(UPSTREAM);
  await page.getByRole("button", { name: "Hoàn tác" }).click();
  await expect(title(page)).toHaveText("Con đò của ông Sáu");
  await expect(card(page, PROPERTIES)).toContainText(
    `${UPSTREAM}. Chỉ ông Sáu`,
  );
  await page.evaluate(() => history.back());
  await expect(title(page)).toHaveText("Con đò của ông Sáu");
});

test.describe("opening at a section", () => {
  const sectionOrder = (page) =>
    page
      .locator("[data-section]")
      .evaluateAll((all) => all.map((entry) => entry.dataset.section));
  const caretAtStart = (page) =>
    page.evaluate(() => {
      const { anchorOffset, isCollapsed } = getSelection();
      return isCollapsed && anchorOffset === 0;
    });
  const at = (section, profile = SAU, state = "") =>
    `wiki-edit-sample?profile=${profile}&section=${section}${state}`;

  test("adds a missing section once and puts the caret in it", async ({
    page,
  }) => {
    await open(page, at("status"));
    await expect(body(page, "Tình trạng")).toBeFocused();
    await expect(card(page, "Tình trạng")).toHaveCount(1);
    await page.keyboard.type("Khỏe");
    const order = await sectionOrder(page);

    await open(page, `wiki-edit-sample?profile=${SAU}`);
    await expect(body(page, "Tình trạng")).not.toBeFocused();
    await open(page, at("status"));
    await expect(body(page, "Tình trạng")).toBeFocused();
    expect(await caretAtStart(page)).toBe(true);
    expect(await sectionOrder(page)).toEqual(order);
    const heading = page.getByRole("heading", { name: "Tình trạng" });
    const bar = await box(page.getByRole("toolbar"));
    expect((await box(heading)).y).toBeGreaterThanOrEqual(bar.y + bar.height);

    // Đổi sang mục khác của cùng hồ sơ; Điền trường thì con trỏ ở đầu ô đầu tiên.
    await setMode(page, "Điền trường");
    await open(page, at("personality"));
    const first = card(page, "Tính cách và động cơ").getByRole("textbox", {
      name: "Tính cách",
    });
    await expect(first).toBeFocused();
    expect(await first.evaluate((input) => input.selectionEnd)).toBe(0);
  });

  test("brings back a dropped section with its content", async ({ page }) => {
    await open(page, `wiki-edit-sample?profile=${SAU}`);
    await command(page, "Lệnh của mục Tính cách và động cơ", "Bỏ mục");
    await open(page, at("personality"));
    await expect(body(page, "Tính cách và động cơ")).toBeFocused();
    await expect(card(page, "Tính cách và động cơ")).toContainText("Ít nói");
  });

  test("ignores sections that do not fit", async ({ page }) => {
    for (const [section, state] of [
      ["khong_co", ""],
      ["geography", ""],
      ["knowledge", ""],
      ["relations", "&state=off"],
      ["status", "&state=read_only"],
      ["status", "&state=locked"],
    ]) {
      await open(page, at(section, SAU, state));
      await expect(title(page)).toHaveText("Ông Sáu");
      await expect(card(page, "Tổng quan")).toBeVisible();
      expect(await sectionOrder(page)).toEqual(["overview", "personality"]);
    }
    // Mục đã có thì kho chỉ đọc vẫn đi tới được.
    await open(page, at("personality", SAU, "&state=read_only"));
    await expect(
      page.getByRole("heading", { name: "Tính cách và động cơ" }),
    ).toBeFocused();
  });
});

test("dropping a section keeps its content and offers it back", async ({
  page,
}) => {
  await open(page);
  await command(page, `Lệnh của mục ${PROPERTIES}`, "Bỏ mục");
  await expect(card(page, PROPERTIES)).toHaveCount(0);
  const line = page.locator(".gone").filter({ hasText: PROPERTIES });
  await expect(line).toContainText("1 mục đã bỏ ·");
  await button(page, `Hiện lại ${PROPERTIES}`).click();
  await expect(card(page, PROPERTIES)).toContainText(UPSTREAM);

  await command(page, `Lệnh của mục ${PROPERTIES}`, "Bỏ mục");
  await page.getByRole("button", { name: "Hoàn tác" }).click();
  await expect(card(page, PROPERTIES)).toContainText(UPSTREAM);
});

test("switching the way of writing keeps text and fields", async ({ page }) => {
  await open(page);
  await body(page, "Tổng quan").click();
  await page.keyboard.press("Control+End");
  await page.keyboard.type(" Mũi sơn xanh.");
  await page.keyboard.press("Enter");
  await page.keyboard.type("Trét lại mỗi mùa nước.");
  const written = await body(page, "Tổng quan").innerHTML();

  await setMode(page, "Điền trường");
  const status = card(page, "Tình trạng");
  await expect(status.getByRole("textbox", { name: "Neo đậu" })).toHaveValue(
    "Chân Cầu Bến Gió",
  );
  await status.getByRole("textbox", { name: "Ngoại hình" }).fill("Cũ");
  await setMode(page, "Bản thảo");
  expect(await body(page, "Tổng quan").innerHTML()).toBe(written);
  await expect(status).toContainText("Ngoại hình: Cũ");
  await setMode(page, "Điền trường");
  await expect(status.getByRole("textbox", { name: "Ngoại hình" })).toHaveValue(
    "Cũ",
  );
});

test("a field read from relations has no input", async ({ page }) => {
  await open(page);
  await setMode(page, "Điền trường");
  const owner = card(page, "Chủ sở hữu").getByRole("group", {
    name: "Chủ hiện tại",
  });
  await expect(owner).toContainText("từ Quan hệ");
  await expect(owner).toContainText("Ông Sáu · từ Chương 1");
  await expect(owner.getByRole("textbox")).toHaveCount(0);
});

// Vùng viết của Soạn thảo bỏ viền và có khoảng trống cuối bài (P-F01); ô viết ở hồ sơ giữ như cũ, kể cả khi trống.
test("an empty body keeps its focus ring and gets no blank tail", async ({
  page,
}) => {
  await open(page);
  const area = body(page, "Tổng quan");
  await area.focus();
  await page.keyboard.press("Control+a");
  await page.keyboard.press("Delete");
  await expect(area).toHaveText("");
  await expect(area).toHaveCSS("outline-style", "solid");
  await expect(area).toHaveCSS("outline-width", "2px");
  await expect(area).toHaveCSS("padding-bottom", "0px");
});

test("the menu goes to a section below the sticky bar", async ({ page }) => {
  await page.setViewportSize({ width: 1100, height: 420 });
  await open(page);
  await command(page, "Mục Wiki", `Đi tới: ${PROPERTIES}`);
  const heading = page.getByRole("heading", { name: PROPERTIES });
  await expect(heading).toBeFocused();
  const bar = await box(page.getByRole("toolbar"));
  expect((await box(heading)).y).toBeGreaterThanOrEqual(bar.y + bar.height);
});

test.describe("situations", () => {
  test("read only keeps everything readable and dims every write", async ({
    page,
  }) => {
    await open(page, "wiki-edit-sample?state=read_only");
    await expect(page.locator(".notice")).toBeVisible();
    await expect(body(page, "Tổng quan")).toHaveAttribute(
      "contenteditable",
      "false",
    );
    await wikiMenu(page).click();
    await expect(item(page, "Gắn nhãn…")).toBeDisabled();
    await expect(item(page, "Thêm hoặc bỏ mục…")).toBeDisabled();
    await expect(item(page, `Đi tới: ${PROPERTIES}`)).toBeEnabled();
    await page.keyboard.press("Escape");
    await button(page, `Lệnh của mục ${PROPERTIES}`).click();
    await expect(page.getByRole("menuitem")).toHaveCount(3);
    for (const entry of await page.getByRole("menuitem").all())
      await expect(entry).toBeDisabled();
    await page.keyboard.press("Escape");
    await expect(button(page, "+ Loại")).toBeDisabled();
    await page.getByRole("button", { name: "Trích dẫn · Ông Sáu" }).click();
    await expect(
      page.getByText("Người giữ chuyến đò cuối ngày."),
    ).toBeVisible();

    await setMode(page, "Điền trường");
    for (const field of await page.getByRole("textbox").all())
      await expect(field).toBeDisabled();
    await button(page, "Lệnh của trường Neo đậu").click();
    await expect(item(page, "Ẩn trường")).toBeDisabled();
    await page.keyboard.press("Escape");
    // Mở hồ sơ khác vẫn ở kho chỉ đọc.
    await button(page, "Mở hồ sơ").click();
    await expect(title(page)).toHaveText("Ông Sáu");
    await expect(page.locator(".notice")).toBeVisible();
  });

  test("a new page in a read-only vault takes no name", async ({ page }) => {
    await open(page, "wiki-new-sample?state=read_only");
    await expect(nameBox(page)).not.toBeEditable();
  });

  test("busy, first, relations off and an unknown address", async ({
    page,
  }) => {
    await open(page, "wiki-edit-sample?state=busy");
    await expect(page.locator(".notice")).toBeVisible();
    await button(page, "Thử lại").click();
    await expect(page.locator(".notice")).toHaveCount(0);

    await open(page, "wiki-edit-sample?state=first");
    await expect(title(page)).toHaveText("Con đò của ông Sáu");
    await expect(page.getByText(/^Trang trống\. Mở Mục Wiki ▾/)).toBeVisible();

    await open(page, "wiki-edit-sample?state=off");
    await setMode(page, "Điền trường");
    await expect(card(page, "Tổng quan")).toBeVisible();
    await expect(page.getByText("từ Quan hệ")).toHaveCount(0);
    await command(page, "Mục Wiki", "Thêm hoặc bỏ mục…");
    await expect(
      dialog(page).getByRole("checkbox", { name: "Tổng quan" }),
    ).toBeVisible();
    await expect(
      dialog(page).getByRole("checkbox", { name: "Quan hệ", exact: true }),
    ).toHaveCount(0);
    await page.keyboard.press("Escape");

    await page.goto("/#/p/wiki-edit-sample?profile=nope");
    await expect(page.getByText("Không tìm thấy hồ sơ này.")).toBeVisible();
    await open(page, `wiki-edit-sample?profile=${MERGED}`);
    await expect(title(page)).toHaveText("Ông Sáu");
  });

  test("the profile picker says when nothing matches", async ({ page }) => {
    await open(page, "wiki-edit-sample?state=no_match");
    await expect(dialog(page)).toContainText("Không có hồ sơ khớp.");
    await dialog(page).getByRole("textbox").fill("ong lai");
    await expect(dialog(page).getByRole("listitem")).toHaveText([/^Ông Sáu/]);
  });
});

test("Enter while composing neither names the page nor picks a profile", async ({
  page,
}) => {
  await open(page, "wiki-new-sample");
  await nameBox(page).fill("Bà Tư");
  await nameBox(page).dispatchEvent("keydown", {
    key: "Enter",
    isComposing: true,
  });
  await expect(title(page)).toHaveText("Hồ sơ mới");
  await nameBox(page).fill("");

  await open(page);
  await expect(title(page)).toHaveText("Con đò của ông Sáu");
  await command(page, `Lệnh của mục ${PROPERTIES}`, "Trích dẫn từ hồ sơ khác…");
  const search = dialog(page).getByRole("textbox", { name: "Tìm hồ sơ" });
  await expect(search).toBeFocused();
  // Giữa vần thì danh sách đứng yên, chốt vần mới lọc.
  await search.dispatchEvent("compositionstart");
  await search.fill("Ông");
  await expect(dialog(page).getByRole("listitem")).toHaveCount(7);
  await search.dispatchEvent("keydown", { key: "Enter", isComposing: true });
  await expect(dialog(page)).toBeVisible();
  await search.dispatchEvent("compositionend");
  // Ô tìm bỏ dấu nên «Ông» khớp cả «Đông».
  await expect(dialog(page).getByRole("listitem")).toHaveText([
    /^Ông Sáu/,
    /^Châu Hải Đông/,
  ]);
  await search.press("Enter");
  await expect(dialog(page)).toBeHidden();
  await expect(card(page, PROPERTIES)).toContainText("Trích dẫn · Ông Sáu");
});

test("Escape returns focus to the button that opened the layer", async ({
  page,
}) => {
  await open(page);
  const more = button(page, `Lệnh của mục ${PROPERTIES}`);
  await wikiMenu(page).click();
  await expect(page.getByRole("menu")).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(wikiMenu(page)).toBeFocused();
  for (const [trigger, entry] of [
    [wikiMenu(page), "Gắn nhãn…"],
    [wikiMenu(page), "Thêm hoặc bỏ mục…"],
    [more, "Tách thành hồ sơ riêng…"],
    [more, "Trích dẫn từ hồ sơ khác…"],
  ]) {
    await trigger.click();
    await item(page, entry).click();
    await expect(dialog(page)).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(dialog(page)).toBeHidden();
    await expect(trigger).toBeFocused();
  }
});

test.describe("geometry", () => {
  for (const way of ["Bản thảo", "Điền trường"])
    test(`density, targets and width in ${way}`, async ({ page }) => {
      await page.setViewportSize({ width: 1440, height: 900 });
      await open(page);
      await setMode(page, way);
      const seen = await page
        .locator("[data-feature-frame]")
        .evaluate((root) => {
          const inView = (element) => {
            const { top, bottom, width, height } =
              element.getBoundingClientRect();
            return width > 0 && height > 0 && bottom > 0 && top < innerHeight;
          };
          const controls = [
            ...document.querySelectorAll(
              "button, a[href], input, textarea, [contenteditable], [role=combobox], [role=menuitem]",
            ),
          ].filter(inView);
          return {
            controls: controls.length,
            characters: document.body.innerText.length,
            small: [
              ...root.querySelectorAll(
                "button, a[href], label:has(input[type=radio])",
              ),
            ]
              .filter(inView)
              .filter((element) => {
                const { width, height } = element.getBoundingClientRect();
                return width < 24 || height < 24;
              })
              .map((element) => element.textContent),
          };
        });
      expect(seen.controls).toBeGreaterThan(5);
      expect(seen.controls).toBeLessThanOrEqual(70);
      expect(seen.characters).toBeLessThanOrEqual(2000);
      expect(seen.small).toEqual([]);

      await page.setViewportSize({ width: 1100, height: 700 });
      expect(await fitsWidth(page)).toBe(true);
      for (const trigger of ["Mục Wiki", `Lệnh của mục ${PROPERTIES}`]) {
        await button(page, trigger).click();
        const menu = await box(page.getByRole("menu"));
        expect(menu.x).toBeGreaterThanOrEqual(0);
        expect(menu.x + menu.width).toBeLessThanOrEqual(1100);
        expect(await fitsWidth(page)).toBe(true);
        await page.keyboard.press("Escape");
      }
    });

  test("the sticky bar never covers the line being written", async ({
    page,
  }) => {
    await page.setViewportSize({ width: 1100, height: 420 });
    await open(page);
    await body(page, "Tổng quan").click();
    for (let line = 0; line < 14; line += 1) {
      await page.keyboard.press("Enter");
      await page.keyboard.type(`Dòng ${line}`);
    }
    const bar = page.getByRole("toolbar");
    const caretTop = () =>
      page.evaluate(() => {
        const { focusNode } = getSelection();
        const element =
          focusNode instanceof Element ? focusNode : focusNode.parentElement;
        return element.getBoundingClientRect().top;
      });
    const barBottom = async () => {
      const { y, height } = await box(bar);
      return y + height;
    };
    // Đi ngược lên từng dòng: con trỏ luôn dừng dưới thanh.
    for (let line = 0; line < 14; line += 1) {
      await page.keyboard.press("ArrowUp");
      await expect
        .poll(async () => (await caretTop()) - (await barBottom()))
        .toBeGreaterThanOrEqual(0);
    }
    // Dòng đang gõ nằm sau thanh thì gõ một chữ là hiện ra.
    await page.keyboard.press("Control+Home");
    await scrollPageTo(page, (await pageTop(page)) + 140);
    await page.keyboard.type("a");
    await expect
      .poll(async () => (await caretTop()) - (await barBottom()))
      .toBeGreaterThanOrEqual(0);

    await setMode(page, "Điền trường");
    const last = page.getByRole("textbox").last();
    await last.focus();
    for (let step = 0; step < 12; step += 1) {
      await page.keyboard.press("Shift+Tab");
      const focused = page.locator(".card :focus");
      if ((await focused.count()) === 0) break;
      expect((await box(focused)).y).toBeGreaterThanOrEqual(await barBottom());
    }
  });
});

// Windows lấy tệp về với xuống dòng CRLF; đưa về LF ngay khi đọc.
const tableLines = (text, name) =>
  text
    .replaceAll("\r\n", "\n")
    .split(`\n[${name}]\n`)[1]
    .split("\n[")[0]
    .split("\n")
    .filter((line) => /^\w+ = /.test(line));

test("sample types and sections copy the code catalog", async ({ page }) => {
  const toml = await readFile(
    new URL("../../docs/phat-trien/sqlite/danh_muc_ma.toml", import.meta.url),
    "utf8",
  );
  const table = (name) => tableLines(toml, name);
  const crlf = toml.replaceAll(/\r?\n/g, "\r\n");
  for (const name of ["wiki_type", "wiki_section"])
    expect(tableLines(crlf, name)).toEqual(table(name));
  const types = table("wiki_type").map((line) => {
    const [, type_code, name] = /^(\w+) = "(.+)"/.exec(line);
    return { type_code, name };
  });
  const sections = table("wiki_section").map((line) => {
    const [, section_code] = /^(\w+) =/.exec(line);
    const feature = /feature = "([^"]+)"/.exec(line)?.[1];
    return {
      section_code,
      name: /ten = "([^"]+)"/.exec(line)[1],
      applies_to: JSON.parse(/ap_dung = (\[[^\]]*\])/.exec(line)[1]),
      ...(feature ? { feature } : {}),
    };
  });
  expect(types).toHaveLength(7);
  expect(sections).toHaveLength(18);
  await open(page);
  const sample = await page.evaluate(async () => {
    const { SAMPLE_SECTIONS, SAMPLE_TYPES } =
      await import("/src/lib/features/wiki-edit/sample.ts");
    return { types: SAMPLE_TYPES, sections: SAMPLE_SECTIONS };
  });
  expect(sample).toEqual({ types, sections });
});

test("P-F88 a body of a newer version is called a wiki body, not a chapter (14)", async ({
  page,
}) => {
  await page.goto("/");
  await page.evaluate(async () => {
    const [{ mount }, { default: BodyEditor }] = await Promise.all([
      import("/@id/svelte"),
      import("/src/lib/features/wiki-edit/BodyEditor.svelte"),
    ]);
    const target = document.createElement("div");
    document.body.replaceChildren(target);
    mount(BodyEditor, {
      target,
      props: {
        content: {
          type: "doc",
          content: [
            { type: "future", content: [{ type: "text", text: "Bến cũ" }] },
          ],
        },
        label: "Bài viết",
        lang: "vi",
        readOnly: false,
        onchange: () => {},
      },
    });
  });
  await expect(page.getByRole("status")).toHaveText(
    "Bài này được viết bằng bản Lilikan mới hơn nên ở đây chỉ đọc được. Cập nhật Lilikan để sửa.",
  );
  await expect(page.getByRole("textbox", { name: "Bài viết" })).toHaveText(
    "Bến cũ",
  );
});
