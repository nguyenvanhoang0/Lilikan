import { expect, test } from "@playwright/test";
import { pageWidth } from "./support/page-scroll.js";
import { sampleIpc } from "./support/sample-ipc.js";

// Thuật ngữ bản dịch trên cầu lệnh (phiếu P-E12) và mười một ca kiểm của A28.

const STORY = "00000000-0000-0000-0000-000000000010";
const PLAIN_STORY = "2c31458a-e9f9-5883-9bbc-d7f5317ba6a3";
const PROFILE = "00000000-0000-0000-0000-0000000000";
const TIMEOUT = "Việc đang chạy mất quá nhiều thời gian. Thử lại sau.";

const ipc = (page) => sampleIpc((run, arg) => page.evaluate(run, arg));
const calls = async (page, name) =>
  (await ipc(page).calls())
    .filter(({ command }) => command === name)
    .map(({ req }) => req);
const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const row = (page, name) =>
  page.locator("[data-term]").filter({
    has: page
      .locator("[role=cell]:first-child")
      .getByText(name, { exact: true }),
  });
const status = (page, name) =>
  page.getByRole("radio", { name: new RegExp(`^${name} \\d+$`) });
const dialog = (page) => page.getByRole("dialog");
const source = (page) => dialog(page).getByLabel(/^Gốc · /);
const target = (page) => dialog(page).getByLabel(/^Đích · /);
const toast = (page) => page.locator("[data-toast]");
const undo = (page) => button(toast(page), "Hoàn tác");
const add = (page) => button(page, "Thêm thuật ngữ…").first();
const pairDropdown = (page) =>
  page.getByRole("combobox", { name: "Cặp ngôn ngữ" });

async function open(
  page,
  { faults = [], query = "&terms=design", story = STORY } = {},
) {
  await page.addInitScript((items) => {
    globalThis.lilikanSample = { calls: [], held: [], faults: items };
  }, faults);
  await page.goto(`/?${query}#/p/translation-terms?story=${story}`);
  await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
}

async function menu(page, name, item) {
  await row(page, name).hover();
  await button(page, `Lệnh của thuật ngữ ${name}`).click();
  await page.getByRole("menuitem", { name: item, exact: true }).click();
}

async function fill(page, original, translated) {
  await source(page).fill(original);
  await target(page).fill(translated);
}

test("a term added from the story page is approved, edited and kept", async ({
  page,
}) => {
  await open(page, { query: "&terms=on" });
  await page.goto(`/?terms=on#/story/${STORY}`);
  await page
    .getByRole("link", { name: "Thuật ngữ bản dịch", exact: true })
    .click();
  // Chưa có thuật ngữ nhưng Truyện có bản dịch tiếng Anh: có sẵn cặp đó.
  await expect(pairDropdown(page)).toContainText("VI → EN");
  await expect(
    page.getByText("Chưa có thuật ngữ cho Tiếng Việt → Tiếng Anh."),
  ).toBeVisible();

  await add(page).click();
  await expect(source(page)).toBeFocused();
  await fill(page, "Lão Lục", "Old Six");
  await button(dialog(page), "Hồ sơ Wiki: Không gắn hồ sơ").click();
  await page.getByRole("option", { name: "Lão Lục" }).click();
  await button(dialog(page), "Thêm đề xuất").click();
  await expect(dialog(page)).toBeHidden();
  await expect(status(page, "Đề xuất")).toBeChecked();
  await expect(row(page, "Lão Lục")).toContainText("Old Six");
  await expect(status(page, "Đề xuất")).toHaveAccessibleName("Đề xuất 1");
  const [created] = await calls(page, "trTermSave");
  expect(created).toEqual({
    op_id: expect.any(String),
    story_id: STORY,
    term_id: null,
    source_lang: "vi",
    target_lang: "en",
    source_text: "Lão Lục",
    target_text: "Old Six",
    note: null,
    profile_id: `${PROFILE}62`,
  });

  await button(row(page, "Lão Lục"), "Duyệt").click();
  await expect(toast(page)).toContainText("Đã duyệt «Lão Lục» → «Old Six».");
  await expect(undo(page)).toBeVisible();
  // Bảng ở lại ô đang xem, không tự nhảy sang Đã duyệt.
  await expect(row(page, "Lão Lục")).toHaveCount(0);
  await expect(status(page, "Đề xuất")).toBeChecked();
  await status(page, "Đã duyệt").click();
  await menu(page, "Lão Lục", "Sửa…");
  await expect(dialog(page)).toContainText("Lưu xong, thuật ngữ về Đề xuất.");
  await target(page).fill("Old Luc");
  await button(dialog(page), "Lưu").click();
  await expect(status(page, "Đề xuất")).toHaveAccessibleName("Đề xuất 1");
  await expect(status(page, "Đã duyệt")).toHaveAccessibleName("Đã duyệt 0");
  await page.reload();
  await expect(status(page, "Đề xuất")).toBeChecked();
  await expect(row(page, "Lão Lục")).toContainText("Old Luc");
});

test("the story page shows the link only while the feature is on", async ({
  page,
}) => {
  await page.goto(`/#/story/${STORY}`);
  await expect(
    page.getByRole("link", { name: "Hành trình viết", exact: true }),
  ).toBeVisible();
  await expect(
    page.getByRole("link", { name: "Timeline", exact: true }),
  ).toBeVisible();
  await expect(
    page.getByRole("link", { name: "Thuật ngữ bản dịch", exact: true }),
  ).toHaveCount(0);
});

test("a new term opens in suggestions and undo removes it", async ({
  page,
}) => {
  await open(page);
  await expect(status(page, "Đã duyệt")).toBeChecked();
  await add(page).click();
  await fill(page, "Bà Tư", "Aunt Tu");
  await button(dialog(page), "Thêm đề xuất").click();
  await expect(status(page, "Đề xuất")).toHaveAccessibleName("Đề xuất 3");
  await expect(row(page, "Bà Tư")).toBeVisible();
  await undo(page).click();
  await expect(toast(page)).toContainText("Đã bỏ đề xuất vừa thêm.");
  await expect(row(page, "Bà Tư")).toHaveCount(0);
});

test("undoing an add keeps a term that has been approved since", async ({
  page,
}) => {
  await open(page, {
    faults: [{ command: "trTermRemove", code: "conflict.state" }],
  });
  await add(page).click();
  await fill(page, "Bà Tư", "Aunt Tu");
  await button(dialog(page), "Thêm đề xuất").click();
  await undo(page).click();
  await expect(toast(page)).toContainText("vẫn giữ nguyên");
  await expect(undo(page)).toHaveCount(0);
  await expect(row(page, "Bà Tư")).toBeVisible();
});

test("approve, reject and restore can each be undone", async ({ page }) => {
  await open(page);
  await status(page, "Đề xuất").click();
  await button(row(page, "Lão Lục"), "Duyệt").click();
  await expect(status(page, "Đã duyệt")).toHaveAccessibleName("Đã duyệt 8");
  await expect(status(page, "Đề xuất")).toHaveAccessibleName("Đề xuất 1");
  await undo(page).click();
  await expect(row(page, "Lão Lục")).toBeVisible();
  await button(row(page, "Hạnh"), "Từ chối").click();
  await expect(status(page, "Từ chối")).toHaveAccessibleName("Từ chối 2");
  await undo(page).click();
  await expect(row(page, "Hạnh")).toBeVisible();
  await status(page, "Từ chối").click();
  await button(row(page, "Cô Ba"), "Đưa về đề xuất").click();
  await expect(status(page, "Đề xuất")).toHaveAccessibleName("Đề xuất 3");
  await undo(page).click();
  await expect(row(page, "Cô Ba")).toBeVisible();
  await status(page, "Đã duyệt").click();
  await menu(page, "ghe", "Từ chối");
  await expect(status(page, "Từ chối")).toHaveAccessibleName("Từ chối 2");
});

test("undoing an edit restores the content, then the status", async ({
  page,
}) => {
  await open(page);
  // Mục giữ ID hồ sơ đã gộp: Hoàn tác phải gửi lại đúng ID cũ.
  await menu(page, "Ông Sáu", "Sửa…");
  await target(page).fill("Mister Six");
  await button(dialog(page), "Lưu").click();
  await expect(row(page, "Ông Sáu")).toHaveCount(0);
  await undo(page).click();
  await expect(row(page, "Ông Sáu")).toContainText("Old Sau");
  const saves = await calls(page, "trTermSave");
  expect(saves.map(({ profile_id }) => profile_id)).toEqual([
    "4575de41-6393-5ae5-b6b8-d988a074c2d1",
    "4575de41-6393-5ae5-b6b8-d988a074c2d1",
  ]);
  expect((await calls(page, "trTermStatusSet")).at(-1).status).toBe("approved");
});

test("an edit whose status cannot be restored asks for a new approval", async ({
  page,
}) => {
  await open(page, {
    faults: [{ command: "trTermStatusSet", code: "db.busy" }],
  });
  await menu(page, "ghe", "Sửa…");
  await target(page).fill("junk");
  await button(dialog(page), "Lưu").click();
  await undo(page).click();
  await expect(toast(page)).toContainText("Cần duyệt lại.");
  await status(page, "Đề xuất").click();
  await expect(row(page, "ghe")).toContainText("sampan");
});

test("resending an add after a timeout keeps one term", async ({ page }) => {
  await open(page, {
    faults: [{ command: "trTermSave", code: "op.timeout", after: true }],
  });
  await add(page).click();
  await fill(page, "Bà Tư", "Aunt Tu");
  await dialog(page).getByLabel("Ghi chú").fill("cô bán bánh");
  await button(dialog(page), "Thêm đề xuất").click();
  await expect(dialog(page).getByRole("alert")).toHaveText(TIMEOUT);
  await expect(source(page)).toHaveValue("Bà Tư");
  await expect(target(page)).toHaveValue("Aunt Tu");
  await expect(dialog(page).getByLabel("Ghi chú")).toHaveValue("cô bán bánh");
  await button(dialog(page), "Thêm đề xuất").click();
  await expect(dialog(page)).toBeHidden();
  await expect(row(page, "Bà Tư")).toHaveCount(1);
  const [first, second] = await calls(page, "trTermSave");
  expect(second).toEqual(first);
});

test("changed text after a timeout does not add a second term", async ({
  page,
}) => {
  await open(page, {
    faults: [{ command: "trTermSave", code: "op.timeout", after: true }],
  });
  await add(page).click();
  await fill(page, "Bà Tư", "Aunt Tu");
  await button(dialog(page), "Thêm đề xuất").click();
  await target(page).fill("Aunt Four");
  await button(dialog(page), "Thêm đề xuất").click();
  await expect(dialog(page).getByRole("alert")).toContainText(
    "đã lưu mục này với nội dung cũ",
  );
  await button(dialog(page), "Hủy").click();
  await status(page, "Đề xuất").click();
  await expect(row(page, "Bà Tư")).toHaveCount(1);
  await expect(row(page, "Bà Tư")).toContainText("Aunt Tu");
});

test("sending keeps the primary button dimmed", async ({ page }) => {
  await open(page, { faults: [{ command: "trTermSave", hold: true }] });
  await add(page).click();
  await fill(page, "Bà Tư", "Aunt Tu");
  await button(dialog(page), "Thêm đề xuất").click();
  await expect(button(dialog(page), "Thêm đề xuất")).toBeDisabled();
  await page.keyboard.press("Escape");
  await expect(dialog(page)).toBeVisible();
  await page.evaluate(() => globalThis.lilikanSample.held.shift()());
  await expect(dialog(page)).toBeHidden();
});

test("Wiki names that differ and merged, archived or purged profiles show", async ({
  page,
}) => {
  await open(page);
  await expect(row(page, "Kiếm Tâm")).toContainText("Wiki ghi «Heart-Sword»");
  await expect(row(page, "Ông Sáu").locator("[data-profile-chip]")).toHaveText(
    "Ông Sáu",
  );
  const archived = row(page, "Xóm Lưới").locator("[data-profile-chip]");
  await expect(archived).toHaveText("Xóm Lưới · đã lưu trữ, không vào gói");
  await expect(archived).toHaveCSS("border-top-style", "dashed");
  expect(
    await archived
      .locator("span")
      .evaluate((node) => node.scrollWidth - node.clientWidth),
  ).toBeLessThanOrEqual(0);
  // Hồ sơ đã xóa vĩnh viễn: sửa cách dịch vẫn lưu được và giữ ID cũ.
  await expect(row(page, "Đò Năm")).toContainText("Hồ sơ không còn trong Wiki");
  await menu(page, "Đò Năm", "Sửa…");
  await target(page).fill("Fifth Ferry");
  await button(dialog(page), "Lưu").click();
  await expect(dialog(page)).toBeHidden();
  expect((await calls(page, "trTermSave"))[0].profile_id).toBe(`${PROFILE}99`);
});

test("the dialog says what the Wiki records for the linked profile", async ({
  page,
}) => {
  await open(page);
  await menu(page, "Kiếm Tâm", "Sửa…");
  const line = dialog(page).locator("[data-wiki-line]");
  await expect(line).toContainText("Wiki ghi «Heart-Sword» cho Kiếm Tâm ở EN.");
  await target(page).fill("Heart-Sword");
  await expect(line).toHaveText("Trùng tên EN trên Wiki của Kiếm Tâm.");
});

test("profiles without a target name are read only when opened", async ({
  page,
}) => {
  await open(page);
  await expect(row(page, "ghe")).toBeVisible();
  expect(await calls(page, "trTermMissingList")).toHaveLength(0);
  const block = page.locator("[data-missing]");
  await button(block, "Hồ sơ chưa có tên ở EN").click();
  await expect(button(block, "Hồ sơ chưa có tên ở EN (2)")).toBeVisible();
  await expect(block.getByRole("listitem")).toHaveCount(2);
  await expect(block).toContainText("chưa có tên đích");
  await button(
    block.getByRole("listitem").filter({ hasText: "Bà Tư" }),
    "Thêm thuật ngữ…",
  ).click();
  await expect(source(page)).toHaveValue("Bà Tư");
  await expect(button(dialog(page), "Hồ sơ Wiki: Bà Tư")).toBeVisible();
  await expect(dialog(page)).toContainText("Bà Tư chưa có tên EN trên Wiki");
  await target(page).fill("Aunt Tu");
  await button(dialog(page), "Thêm đề xuất").click();
  await expect(button(block, "Hồ sơ chưa có tên ở EN (1)")).toBeVisible();
});

test("duplicates name the existing term and still save", async ({ page }) => {
  await open(page);
  await add(page).click();
  await fill(page, "ông sáu", "Mister Six");
  await expect(dialog(page).locator("[data-duplicate]")).toContainText(
    "Đã có «Ông Sáu» → «Old Sau» (Đã duyệt).",
  );
  await source(page).fill("ong sau");
  await expect(dialog(page).locator("[data-duplicate]")).toHaveCount(0);
  await source(page).fill("Ông Sáu");
  await button(dialog(page), "Thêm đề xuất").click();
  await expect(row(page, "Ông Sáu")).toContainText("Mister Six");
});

test("an empty target is named at its field and nothing is sent", async ({
  page,
}) => {
  await open(page);
  await add(page).click();
  await source(page).fill("Bà Tư");
  await button(dialog(page), "Thêm đề xuất").click();
  await expect(dialog(page).getByText("Nhập tên đích.")).toBeVisible();
  await expect(target(page)).toBeFocused();
  await expect(dialog(page).getByText("Nhập tên gốc.")).toHaveCount(0);
  expect(await calls(page, "trTermSave")).toHaveLength(0);
});

test("changing the pair replaces the table, counts and missing block", async ({
  page,
}) => {
  await open(page, {
    faults: [{ command: "trTermList", callNumber: 2, hold: true }],
  });
  await pairDropdown(page).click();
  await page.getByRole("option", { name: "VI → JA" }).click();
  // Lượt đọc cặp mới chưa về: không còn hàng nào của cặp cũ.
  await expect(pairDropdown(page)).toContainText("VI → JA");
  await expect(page.locator("[data-term]")).toHaveCount(0);
  await page.evaluate(() => globalThis.lilikanSample.held.shift()());
  await expect(page.locator("[data-term]")).toHaveCount(1);
  await expect(row(page, "Kiếm Tâm")).toContainText("心剣");
  await expect(status(page, "Đề xuất")).toHaveAccessibleName("Đề xuất 1");
  await expect(button(page, "Hồ sơ chưa có tên ở JA")).toBeVisible();
});

test("a story without a pair lets the author choose two languages", async ({
  page,
}) => {
  await open(page, { query: "&terms=on", story: PLAIN_STORY });
  await expect(
    page.getByRole("heading", { name: "Chưa có thuật ngữ.", exact: true }),
  ).toBeVisible();
  await expect(pairDropdown(page)).toHaveCount(0);
  await add(page).click();
  const language = dialog(page).getByRole("combobox", {
    name: "Ngôn ngữ đích",
  });
  await language.click();
  await page.getByRole("option", { name: "Tiếng Việt" }).click();
  await fill(page, "Lão Lục", "Old Six");
  await button(dialog(page), "Thêm đề xuất").click();
  await expect(
    dialog(page).getByText("Chọn hai ngôn ngữ khác nhau."),
  ).toBeVisible();
  expect(await calls(page, "trTermSave")).toHaveLength(0);
  await language.click();
  await page.getByRole("option", { name: "Tiếng Nhật" }).click();
  await button(dialog(page), "Thêm đề xuất").click();
  await expect(pairDropdown(page)).toContainText("VI → JA");
  await expect(row(page, "Lão Lục")).toBeVisible();
});

test("with the Wiki off the table stays and linked terms keep their profile", async ({
  page,
}) => {
  await open(page, { query: "&terms=design&wiki=off" });
  await expect(page.locator("[data-wiki-off]")).toBeVisible();
  await expect(
    page.getByRole("columnheader", { name: "Hồ sơ Wiki" }),
  ).toHaveCount(0);
  await expect(page.locator("[data-missing]")).toHaveCount(0);
  await menu(page, "Kiếm Tâm", "Sửa…");
  await expect(dialog(page).getByText("Hồ sơ Wiki")).toHaveCount(0);
  await target(page).fill("Sword of Heart");
  await button(dialog(page), "Lưu").click();
  await expect(dialog(page)).toBeHidden();
  expect((await calls(page, "trTermSave"))[0].profile_id).toBe(`${PROFILE}61`);
});

test("the feature turned off keeps the table and dims every write", async ({
  page,
}) => {
  await open(page, {
    faults: [{ command: "trTermList", patch: { enabled: false } }],
  });
  await expect(page.locator("[data-terms-off]")).toContainText(
    "Thuật ngữ bản dịch thuộc Đối chiếu bản dịch Nâng cao.",
  );
  await expect(row(page, "Kiếm Tâm")).toBeVisible();
  await expect(add(page)).toBeDisabled();
});

test("a read-only vault still searches and dims every write", async ({
  page,
}) => {
  await open(page, { query: "&terms=design&vault=read-only" });
  await expect(page.getByText("Kho đang mở chỉ đọc.")).toBeVisible();
  await expect(add(page)).toBeDisabled();
  await status(page, "Đề xuất").click();
  await expect(button(row(page, "Lão Lục"), "Duyệt")).toBeDisabled();
  await expect(button(row(page, "Lão Lục"), "Từ chối")).toBeDisabled();
  await expect(button(page, "Lệnh của thuật ngữ Lão Lục")).toBeDisabled();
  await row(page, "Lão Lục").dblclick();
  await expect(dialog(page)).toHaveCount(0);
  await page.getByRole("searchbox").fill("ben");
  await expect(page.locator("[data-term]")).toHaveCount(1);
});

test("search ignores accents and says when nothing matches", async ({
  page,
}) => {
  await open(page);
  const search = page.getByRole("searchbox");
  await search.fill("gio mua");
  await expect(page.locator("[data-term]")).toHaveCount(1);
  await expect(row(page, "gió chướng")).toBeVisible();
  await search.fill("xyz");
  await expect(
    page.getByText("Không có mục ở «Đã duyệt» khớp «xyz»."),
  ).toBeVisible();
  await button(page, "Bỏ lọc").click();
  await expect(page.locator("[data-term]")).toHaveCount(7);
});

test("two thousand terms take one read and typing loses no letter", async ({
  page,
}) => {
  const terms = Array.from({ length: 2000 }, (_, no) => ({
    term_id: `many-${no}`,
    source_text: `Bến số ${no}`,
    target_text: `Wharf ${no}`,
    note: null,
    status: "approved",
    profile_id: null,
    profile: null,
  }));
  const pair = { source_lang: "vi", target_lang: "en" };
  await open(page, {
    faults: [
      {
        command: "trTermList",
        replace: {
          enabled: true,
          wiki_off: false,
          pairs: [{ ...pair, pending: 0, approved: 2000, rejected: 0 }],
          pair,
          terms,
        },
      },
    ],
  });
  await expect(page.locator("[data-term]").first()).toBeVisible();
  expect(await page.locator("[data-term]").count()).toBeLessThan(200);
  const search = page.getByRole("searchbox");
  await search.pressSequentially("ben so 1999");
  await expect(search).toHaveValue("ben so 1999");
  await expect(page.locator("[data-term]")).toHaveCount(1);
  await search.fill("");
  await page.locator("[data-term]").last().scrollIntoViewIfNeeded();
  await expect(row(page, "Bến số 30")).toHaveCount(1);
  expect(await calls(page, "trTermList")).toHaveLength(1);
});

test("the profile box reads one page, finds by name and drops shared ones", async ({
  page,
}) => {
  await open(page, {
    faults: [
      {
        command: "wikiProfileList",
        replace: {
          items: [
            {
              id: `${PROFILE}68`,
              title: "Sông Hậu",
              types: ["place"],
              summary: null,
              updated_utc_ms: 0,
              shared: true,
              other_names: [],
              tags: [],
            },
          ],
          next: "more",
          types: [],
        },
      },
    ],
  });
  await menu(page, "ghe", "Gắn hồ sơ…");
  const filter = dialog(page).getByRole("combobox", {
    name: "Lọc Hồ sơ Wiki",
  });
  await expect(filter).toBeFocused();
  await expect(page.getByRole("option")).toHaveText(["Không gắn hồ sơ"]);
  // Biển Đông là hồ sơ Dùng chung nằm ngoài trang đầu, chỉ lượt tìm ở lõi mới trả về.
  await filter.fill("bien dong");
  await expect
    .poll(async () => (await calls(page, "wikiProfileGet")).length)
    .toBe(1);
  await expect(page.getByText("Không có lựa chọn khớp")).toBeVisible();
  await filter.fill("ba tu");
  await expect(page.getByRole("option", { name: "Bà Tư" })).toBeVisible();
  await filter.press("Enter");
  await expect(button(dialog(page), "Hồ sơ Wiki: Bà Tư")).toBeFocused();
  expect(await calls(page, "wikiProfileList")).toHaveLength(1);
  await button(dialog(page), "Lưu").click();
  await expect(dialog(page)).toBeHidden();
  expect((await calls(page, "trTermSave"))[0].profile_id).toBe(`${PROFILE}65`);
});

test("a linked profile opens on its page and back returns here", async ({
  page,
}) => {
  await open(page);
  // Ông Sáu giữ ID đã gộp: mở hồ sơ hiện hành, không mở ID cũ.
  await menu(page, "Ông Sáu", "Mở hồ sơ Ông Sáu");
  await expect(page).toHaveURL(new RegExp(`wiki-profile\\?id=${PROFILE}22$`));
  await page.goBack();
  await expect(row(page, "Ông Sáu")).toBeVisible();
  await row(page, "ghe").hover();
  await button(page, "Lệnh của thuật ngữ ghe").click();
  await expect(page.getByRole("menuitem")).toHaveText([
    "Sửa…",
    "Từ chối",
    "Gắn hồ sơ…",
  ]);
});

test("unlinking a profile can be undone", async ({ page }) => {
  await open(page);
  await menu(page, "Bến Gió", "Bỏ gắn hồ sơ");
  await expect(toast(page)).toContainText("Mục về Đề xuất để duyệt lại.");
  await undo(page).click();
  await expect(
    row(page, "Bến Gió").locator("[data-profile-chip]"),
  ).toBeVisible();
});

// Phiếu P-E70, phần 2, hàng 1. Kho mẫu không xóa hồ sơ được nên lỗi của lõi được đặt sẵn.
test("P-E70 undoing an unlink after the profile is gone restores the rest", async ({
  page,
}) => {
  await open(page);
  await menu(page, "Bến Gió", "Bỏ gắn hồ sơ");
  await expect(toast(page)).toContainText("Mục về Đề xuất để duyệt lại.");
  await ipc(page).fail("trTermSave", 2, "notfound.object");
  await undo(page).click();
  await expect(toast(page)).toContainText(
    "Đã hoàn tác. Hồ sơ Wiki không còn nên mục này không gắn lại.",
  );
  await expect(row(page, "Bến Gió")).toBeVisible();
  await expect(row(page, "Bến Gió").locator("[data-profile-chip]")).toHaveCount(
    0,
  );
  const saves = await calls(page, "trTermSave");
  expect(saves).toHaveLength(3);
  expect(saves[1].profile_id).toBe(`${PROFILE}23`);
  expect(saves[2]).toEqual({
    ...saves[1],
    op_id: saves[2].op_id,
    profile_id: null,
  });
  expect((await calls(page, "trTermStatusSet")).at(-1).status).toBe("approved");
});

test("P-E70 undoing an unlink of a removed term reports the error", async ({
  page,
}) => {
  await open(page);
  await menu(page, "Bến Gió", "Bỏ gắn hồ sơ");
  await expect(toast(page)).toContainText("Mục về Đề xuất để duyệt lại.");
  await ipc(page).fail("trTermSave", 2, "notfound.object");
  await ipc(page).fail("trTermSave", 3, "notfound.object");
  await undo(page).click();
  await expect(toast(page)).not.toContainText("Đã bỏ gắn");
  await expect(toast(page)).not.toContainText("Đã hoàn tác");
  expect(await calls(page, "trTermStatusSet")).toHaveLength(0);
});

// Phiếu P-E70, phần 2, hàng 2.
test("P-E70 a pair that cannot be read shows only the error", async ({
  page,
}) => {
  await open(page);
  const reads = (await calls(page, "trTermList")).length;
  await ipc(page).fail("trTermList", reads + 1, "db.busy");
  await pairDropdown(page).click();
  await page.getByRole("option").nth(1).click();
  const failed = page.getByRole("alert");
  await expect(failed).toBeVisible();
  await expect(page.getByText(/^Chưa có thuật ngữ/)).toHaveCount(0);
  await button(failed, "Thử lại").click();
  await expect(failed).toHaveCount(0);
  await expect(page.locator("[data-term]").first()).toBeVisible();
});

// Phiếu P-E70, phần 2, hàng 3.
test("P-E70 a search that ends before the first page lists each profile once", async ({
  page,
}) => {
  const errors = [];
  page.on("pageerror", (error) => errors.push(error.message));
  await open(page, { faults: [{ command: "wikiProfileList", hold: true }] });
  await menu(page, "ghe", "Gắn hồ sơ…");
  await dialog(page)
    .getByRole("combobox", { name: "Lọc Hồ sơ Wiki" })
    .fill("ba tu");
  const found = page.getByRole("option", { name: "Bà Tư" });
  await expect(found).toHaveCount(1);
  await ipc(page).release("wikiProfileList", 1);
  await page.waitForFunction(() =>
    globalThis.lilikanSample.calls
      .filter(({ command }) => command === "wikiProfileList")
      .every(({ done }) => done),
  );
  await expect(found).toHaveCount(1);
  await expect(found).toBeVisible();
  expect(errors).toEqual([]);
});

test("composing Enter does not send and Escape returns focus", async ({
  page,
}) => {
  await open(page);
  await add(page).click();
  await fill(page, "Bà Tư", "Aunt Tu");
  // `composed` là sự kiện Enter mà bộ gõ Telex phát ra khi chốt vần.
  const sent = await target(page).evaluate((input) =>
    input.dispatchEvent(
      new KeyboardEvent("keydown", {
        key: "Enter",
        bubbles: true,
        cancelable: true,
        isComposing: true,
      }),
    ),
  );
  expect(sent).toBe(false);
  await expect(dialog(page)).toBeVisible();
  expect(await calls(page, "trTermSave")).toHaveLength(0);
  // Esc trong ô chọn hồ sơ chỉ đóng danh sách, Esc lần sau mới đóng hộp.
  await button(dialog(page), "Hồ sơ Wiki: Không gắn hồ sơ").click();
  await page.keyboard.press("Escape");
  await expect(page.getByRole("option")).toHaveCount(0);
  await expect(dialog(page)).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(dialog(page)).toBeHidden();
  await expect(add(page)).toBeFocused();
  await add(page).click();
  await fill(page, "Bà Tư", "Aunt Tu");
  await target(page).press("Enter");
  await expect(row(page, "Bà Tư")).toBeVisible();
});

test("rows open by double click, right click and Shift+F10", async ({
  page,
}) => {
  await open(page);
  await row(page, "ghe").dblclick();
  await expect(source(page)).toHaveValue("ghe");
  await page.keyboard.press("Escape");
  await row(page, "gió chướng").click({ button: "right" });
  await page.getByRole("menuitem", { name: "Sửa…", exact: true }).click();
  await expect(source(page)).toHaveValue("gió chướng");
  await page.keyboard.press("Escape");
  await button(page, "Lệnh của thuật ngữ Bến Gió").focus();
  await page.keyboard.press("Shift+F10");
  await expect(
    page.getByRole("menuitem", { name: "Bỏ gắn hồ sơ" }),
  ).toBeVisible();
});

test("approving moves focus to the row that takes its place", async ({
  page,
}) => {
  await open(page);
  await status(page, "Đề xuất").click();
  await button(row(page, "Lão Lục"), "Duyệt").focus();
  await page.keyboard.press("Enter");
  await expect(row(page, "Hạnh")).toBeFocused();
});

test("a failed first read offers a retry", async ({ page }) => {
  await open(page, {
    faults: [{ command: "trTermList", code: "db.busy" }],
  });
  await expect(page.getByText("Chưa đọc được thuật ngữ.")).toBeVisible();
  await button(page, "Thử lại").click();
  await expect(row(page, "Kiếm Tâm")).toBeVisible();
});

test("columns stay inside the window from 840 px and never overlap", async ({
  page,
}) => {
  for (const width of [840, 1280]) {
    await page.setViewportSize({ width, height: 800 });
    await open(page);
    expect((await add(page).locator("svg").boundingBox()).width).toBe(16);
    await status(page, "Đề xuất").click();
    const cells = await row(page, "Lão Lục")
      .getByRole("cell")
      .evaluateAll((nodes) =>
        nodes.map((node) => {
          const { left, right } = node.getBoundingClientRect();
          return { left, right, spill: node.scrollWidth - node.clientWidth };
        }),
      );
    expect(cells).toHaveLength(5);
    cells.forEach((cell, no) => {
      expect(cell.spill).toBeLessThanOrEqual(0);
      if (no > 0) expect(cell.left).toBeGreaterThanOrEqual(cells[no - 1].right);
    });
    expect(cells.at(-1).right).toBeLessThanOrEqual(width);
    expect(await pageWidth(page)).toBe(
      await page.evaluate(() => globalThis.innerWidth),
    );
  }
});
