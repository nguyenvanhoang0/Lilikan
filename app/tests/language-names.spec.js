// nhóm: translation-terms, wiki-browse
// «Tên theo ngôn ngữ» ở hồ sơ Wiki, đọc và ghi vào bảng Thuật ngữ (phiếu P-F76 Phần 2).
import { expect, test } from "@playwright/test";
import { sampleIpc } from "./support/sample-ipc.js";

const STORY = "00000000-0000-0000-0000-000000000010";
const profileId = (no) => `00000000-0000-0000-0000-0000000000${no}`;
const OLD_SAU = profileId(22);
const SWORD = profileId(61);
const BA_TU = profileId(65);
const BOAT = profileId(66);
const SHARED = profileId(67);

const ipc = (page) => sampleIpc((run, arg) => page.evaluate(run, arg));
const calls = async (page, name) =>
  (await ipc(page).calls())
    .filter(({ command }) => command === name)
    .map(({ req }) => req);
const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const names = (page) => page.getByRole("group", { name: "Tên theo ngôn ngữ" });
const items = (page) => names(page).getByRole("listitem");
const add = (page) => names(page).getByRole("button", { name: /^Thêm tên/ });
const dialog = (page) => page.getByRole("dialog");
const source = (page) => dialog(page).getByLabel(/^Gốc · /);
const target = (page) => dialog(page).getByLabel(/^Đích · /);
const toast = (page) => page.locator("[data-toast]");
const suggestions = (page) =>
  dialog(page).getByRole("group", { name: "Tên khác ở Wiki, bấm để dùng" });

async function open(page, id, { faults = [], query = "?terms=design" } = {}) {
  await page.addInitScript((list) => {
    globalThis.lilikanSample = { calls: [], held: [], faults: list };
  }, faults);
  await page.goto(`/${query}#/p/wiki-profile?id=${id}`);
  await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
}

test("each translation is a line that opens its own entry", async ({
  page,
}) => {
  await open(page, SWORD);
  await expect(items(page)).toHaveText([
    "EN · Heart Sword · Đã duyệt",
    "JA · 心剣 · Đã duyệt",
  ]);
  // Mỗi cặp ngôn ngữ đọc đúng một lần.
  expect(await calls(page, "trTermList")).toHaveLength(2);

  await names(page).getByRole("link", { name: /^JA/ }).focus();
  await page.keyboard.press("Enter");
  await expect(
    page.getByRole("combobox", { name: "Cặp ngôn ngữ" }),
  ).toContainText("VI → JA");
  await expect(page.getByRole("option", { selected: true })).toContainText(
    "Kiếm Tâm → 心剣",
  );
  await expect(
    page.locator("[data-list-reader-page]").getByRole("heading"),
  ).toContainText("心剣");
  await button(page, "Quay lại").click();
  await expect(items(page)).toHaveCount(2);
  // Bảng đã nhớ nên quay lại không đọc thêm bảng nào; lượt thứ ba là của chính màn Thuật ngữ.
  expect(await calls(page, "trTermList")).toHaveLength(3);
});

test("a name added from the profile shows at once and can be undone", async ({
  page,
}) => {
  await open(page, BOAT);
  await expect(names(page)).toContainText("Chưa có");
  await add(page).click();
  await expect(source(page)).toHaveValue("Chợ Nổi");
  await page.keyboard.press("Escape");
  await expect(dialog(page)).toBeHidden();
  await expect(add(page)).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(source(page)).toHaveValue("Chợ Nổi");
  await expect(button(dialog(page), "Hồ sơ Wiki: Chợ Nổi")).toBeVisible();
  await expect(suggestions(page)).toHaveCount(0);
  await target(page).fill("Floating Market");
  await target(page).press("Enter");
  await expect(dialog(page)).toBeHidden();
  await expect(items(page)).toHaveText(["EN · Floating Market · Đã duyệt"]);
  await expect(add(page)).toBeFocused();
  expect(await calls(page, "trTermSave")).toEqual([
    {
      op_id: expect.any(String),
      story_id: STORY,
      term_id: null,
      source_lang: "vi",
      target_lang: "en",
      source_text: "Chợ Nổi",
      target_text: "Floating Market",
      note: null,
      profile_id: BOAT,
    },
  ]);
  await button(toast(page), "Hoàn tác").click();
  await expect(toast(page)).toContainText("Đã bỏ thuật ngữ vừa thêm.");
  await expect(names(page)).toContainText("Chưa có");
});

test("the next language without a name is chosen, and a second way is a second line", async ({
  page,
}) => {
  // Cô Ba đã có tên tiếng Anh (bị từ chối), chưa có tên tiếng Nhật.
  await open(page, profileId(63));
  await expect(items(page)).toHaveText(["EN · Miss Three · Từ chối"]);
  await add(page).click();
  const language = (name) => dialog(page).getByRole("combobox", { name });
  await expect(language("Ngôn ngữ đích")).toContainText("Tiếng Nhật");
  await target(page).fill("三姉さん");
  await button(dialog(page), "Để Đề xuất").click();
  await expect(items(page)).toHaveText([
    "EN · Miss Three · Từ chối",
    "JA · 三姉さん · Đề xuất",
  ]);
  await add(page).click();
  await language("Ngôn ngữ đích").click();
  await page.getByRole("option", { name: "Tiếng Anh", exact: true }).click();
  await expect(dialog(page).locator("[data-duplicate]")).toContainText(
    "Miss Three",
  );
  await target(page).fill("Co Ba");
  await button(dialog(page), "Thêm và duyệt").click();
  await expect(items(page)).toHaveText([
    "EN · Co Ba · Đã duyệt",
    "EN · Miss Three · Từ chối",
    "JA · 三姉さん · Đề xuất",
  ]);
});

for (const from of ["the profile", "the term list"])
  test(`other Wiki names are offered from ${from} but never chosen alone`, async ({
    page,
  }) => {
    await open(page, BA_TU);
    if (from === "the profile") await add(page).click();
    else {
      await page.goto(`/?terms=design#/p/translation-terms?story=${STORY}`);
      await page
        .locator("[data-item^='missing:']")
        .filter({ hasText: "Bà Tư" })
        .click();
      await button(
        page.locator("[data-list-reader-page]"),
        "Thêm thuật ngữ…",
      ).click();
    }
    await expect(suggestions(page).getByRole("button")).toHaveText([
      "Aunt Four",
      "Dì Tư",
    ]);
    await expect(target(page)).toHaveValue("");
    await button(suggestions(page), "Aunt Four").press("Enter");
    await expect(target(page)).toHaveValue("Aunt Four");
    await expect(target(page)).toBeFocused();
    expect(await calls(page, "trTermSave")).toHaveLength(0);
    await page.keyboard.press("Enter");
    await expect(toast(page)).toContainText("«Bà Tư» → «Aunt Four»");
  });

test("the line is hidden with the feature off and on a shared profile", async ({
  page,
}) => {
  await open(page, SHARED);
  await expect(page.getByText("Phạm vi", { exact: true })).toBeVisible();
  await expect(names(page)).toHaveCount(0);
  // Tính năng tắt ở Truyện: không đọc bảng nào.
  await open(page, OLD_SAU, { query: "" });
  await expect(page.getByText("Phạm vi", { exact: true })).toBeVisible();
  await expect(names(page)).toHaveCount(0);
  expect(await calls(page, "trTermList")).toHaveLength(0);
  // Cờ chưa đọc được mà lõi trả lời đã tắt.
  await open(page, SWORD, {
    faults: [
      { command: "cfgScopeGet", code: "db.busy" },
      { command: "trTermList", patch: { enabled: false } },
    ],
  });
  await expect
    .poll(async () => (await calls(page, "trTermList")).length)
    .toBeGreaterThan(0);
  await expect(names(page)).toHaveCount(0);
});

test("a read-only vault keeps the names and dims the command with its reason", async ({
  page,
}) => {
  await open(page, SWORD, { query: "?terms=design&vault=read-only" });
  await expect(items(page)).toHaveCount(2);
  await expect(add(page)).toBeDisabled();
  await expect(add(page)).toHaveAccessibleDescription(/./);
});

test("a failed read offers a retry and a failed save keeps the typed name", async ({
  page,
}) => {
  await open(page, BOAT, {
    faults: [
      { command: "trTermList", callNumber: 1, code: "db.busy" },
      { command: "trTermSave", callNumber: 1, code: "op.timeout" },
    ],
  });
  await expect(names(page)).toContainText("Chưa đọc được tên theo ngôn ngữ.");
  await button(names(page), "Thử lại").click();
  await add(page).click();
  await target(page).fill("Floating Market");
  await button(dialog(page), "Để Đề xuất").click();
  await expect(dialog(page).getByRole("alert")).toBeVisible();
  await expect(target(page)).toHaveValue("Floating Market");
  await button(dialog(page), "Để Đề xuất").click();
  await expect(items(page)).toHaveText(["EN · Floating Market · Đề xuất"]);
  const [first, second] = await calls(page, "trTermSave");
  expect(second.op_id).toBe(first.op_id);
});

test("changed text after a timeout does not add a second name", async ({
  page,
}) => {
  await open(page, BOAT, {
    faults: [{ command: "trTermSave", code: "op.timeout", after: true }],
  });
  await add(page).click();
  await target(page).fill("Floating Fair");
  await button(dialog(page), "Để Đề xuất").click();
  await expect(dialog(page).getByRole("alert")).toBeVisible();
  await target(page).fill("Floating Market");
  await button(dialog(page), "Để Đề xuất").click();
  await expect(dialog(page).getByRole("alert")).toContainText(
    "đã lưu mục này với nội dung cũ",
  );
  await button(dialog(page), "Hủy").click();
  await expect(items(page)).toHaveText(["EN · Floating Fair · Đề xuất"]);
});

for (const width of [1100, 1440])
  test(
    `the line stays inside the card at ${width} px`,
    { tag: width === 1100 ? [] : "@lap" },
    async ({ page }) => {
      await page.setViewportSize({ width, height: 900 });
      await open(page, SWORD);
      const line = await names(page).boundingBox();
      const card = await page
        .locator("section.card")
        .filter({ has: names(page) })
        .boundingBox();
      expect(line.x + line.width).toBeLessThanOrEqual(card.x + card.width);
      await expect(items(page)).toHaveCount(2);
    },
  );
