import { expect, test } from "@playwright/test";

// Mục Quyển của trang Truyện theo canvas A0 09/12 (phiếu P-B20), trên bộ lệnh mẫu.
// Bất biến, mỗi bất biến một ca:
//   B20-1 bộ chọn Cột / Lưới chỉ hiện khi Truyện có Quyển, mặc định Cột; đổi Lưới rồi về Cột giữ trạng thái
//         mở / thu của từng Quyển; kiểu xem giữ trong lần chạy, tải lại về Cột (Đã chốt "Nơi nhớ kiểu xem");
//   B20-2 "+ Chương cuối Quyển N" tạo Chương có `volume_id` của đúng Quyển thứ N rồi mở trình viết;
//   B20-3 bàn phím tới bộ chọn bằng Tab, đổi bằng mũi tên; bìa nhỏ và bìa thẻ có tên đọc được.
const SAMPLE_KEY = "lilikan.sample";

test.beforeEach(async ({ page }) => {
  await page.addInitScript(() => {
    window.lilikanSample = { faults: [], held: [], calls: [] };
  });
});

const viewChoice = (page) =>
  page.getByRole("radiogroup", { name: "Kiểu xem Quyển" });
const volumeCards = (page) =>
  page.getByRole("article").locator(".volume-grid").getByRole("listitem");

// Tạo Truyện mới qua Kệ, chèn các Quyển vào dữ liệu mẫu của tab rồi tải lại trang Truyện.
// Bộ lệnh mẫu chưa có lệnh tạo Quyển nên Quyển đặt thẳng vào trạng thái lưu trong sessionStorage.
async function storyWithVolumes(page, titles) {
  await page.goto("/");
  await page.getByRole("button", { name: "Truyện mới" }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(
    "Truyện chưa đặt tên",
  );
  const ids = await page.evaluate(
    ({ key, titles }) => {
      const state = JSON.parse(sessionStorage.getItem(key));
      state.stories[0].story.title = "Sông dài";
      state.stories[0].volumes = titles.map((title) => ({
        volume_id: crypto.randomUUID(),
        title,
        cover_asset_id: null,
      }));
      sessionStorage.setItem(key, JSON.stringify(state));
      return state.stories[0].volumes.map((volume) => volume.volume_id);
    },
    { key: SAMPLE_KEY, titles },
  );
  await page.reload();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Sông dài");
  return ids;
}

test("B20-1 view choice shows only with volumes and keeps each volume open or closed", async ({
  page,
}) => {
  await page.goto("/");
  await page.getByRole("button", { name: "Truyện mới" }).click();
  const article = page.getByRole("article");
  await expect(article).toContainText("Truyện chưa có Quyển nào.");
  await expect(viewChoice(page)).toHaveCount(0);

  await storyWithVolumes(page, ["Mùa nước", "Bến cũ", ""]);
  await expect(viewChoice(page)).toBeVisible();
  await expect(page.getByRole("radio", { name: "Cột" })).toBeChecked();
  await expect(article.locator("details")).toHaveCount(3);
  await expect(article.locator("details[open]")).toHaveCount(3);

  // Thu Quyển 2 ở kiểu Cột.
  await article.getByText("Quyển 2 · Bến cũ").click();
  await expect(article.locator("details").nth(1)).not.toHaveAttribute(
    "open",
    "",
  );

  await page.getByRole("radio", { name: "Lưới" }).check();
  await expect(article.locator("details")).toHaveCount(0);
  await expect(volumeCards(page)).toHaveCount(3);
  await expect(volumeCards(page).nth(1)).toContainText("Quyển 2");
  await expect(volumeCards(page).nth(1)).toContainText("Bến cũ");
  await expect(volumeCards(page).nth(1)).toContainText("0 Chương");
  await expect(volumeCards(page).nth(2)).toContainText("Chưa đặt tên");
  await expect(volumeCards(page).nth(2)).toContainText(
    "Quyển 3 · chưa đặt tên",
  );

  await page.getByRole("radio", { name: "Cột" }).check();
  const details = article.locator("details");
  await expect(details).toHaveCount(3);
  await expect(details.nth(0)).toHaveAttribute("open", "");
  await expect(details.nth(1)).not.toHaveAttribute("open", "");
  await expect(details.nth(2)).toHaveAttribute("open", "");

  // Kiểu xem chung cho lần chạy: rời trang Truyện rồi quay lại vẫn Lưới; tải lại app về Cột.
  await page.getByRole("radio", { name: "Lưới" }).check();
  await page.getByRole("link", { name: "← Thư viện" }).click();
  await page.getByRole("link", { name: /^Sông dài/ }).click();
  await expect(page.getByRole("radio", { name: "Lưới" })).toBeChecked();
  await expect(volumeCards(page)).toHaveCount(3);
  await page.reload();
  await expect(page.getByRole("radio", { name: "Cột" })).toBeChecked();
});

for (const [view, number] of [
  ["Lưới", 2],
  ["Cột", 3],
]) {
  test(`B20-2 new chapter at the end of volume ${number} in ${view} belongs to that volume and opens the writer`, async ({
    page,
  }) => {
    const ids = await storyWithVolumes(page, [
      "Mùa nước",
      "Bến cũ",
      "Đò ngang",
    ]);
    await page.getByRole("radio", { name: view }).check();
    await page
      .getByRole("button", { name: `+ Chương cuối Quyển ${number}` })
      .click();
    await expect(page.getByRole("heading", { level: 1 })).toHaveText(
      "Đang viết",
    );
    await expect(
      page.getByRole("textbox", { name: "Vùng viết" }),
    ).toBeFocused();

    const created = await page.evaluate(() =>
      window.lilikanSample.calls
        .filter((call) => call.command === "libChapterCreate")
        .map((call) => call.req.volume_id),
    );
    expect(created).toEqual([ids[number - 1]]);
    const chapters = await page.evaluate(
      (key) => JSON.parse(sessionStorage.getItem(key)).chapters,
      SAMPLE_KEY,
    );
    expect(chapters.at(-1).volume_id).toBe(ids[number - 1]);
  });
}

test("B20-3 keyboard reaches the view choice and covers have readable names", async ({
  page,
}) => {
  const ids = await storyWithVolumes(page, ["Mùa nước", ""]);
  const article = page.getByRole("article");

  // Bìa nhỏ ở Cột mở trang Quyển, tên đọc theo tên đầy đủ; Quyển chưa đặt tên chỉ đọc nhãn vị trí.
  await expect(
    article.getByRole("link", { name: "Mở trang Quyển 1 · Mùa nước" }),
  ).toHaveAttribute("href", new RegExp(`${ids[0]}$`));
  await expect(
    article.getByRole("link", { name: "Mở trang Quyển 2", exact: true }),
  ).toHaveAttribute("href", new RegExp(`${ids[1]}$`));

  await page.getByRole("button", { name: "Chương mới" }).focus();
  await page.keyboard.press("Tab");
  await expect(page.getByRole("radio", { name: "Cột" })).toBeFocused();
  await page.keyboard.press("ArrowRight");
  await expect(page.getByRole("radio", { name: "Lưới" })).toBeChecked();
  await expect(page.getByRole("radio", { name: "Lưới" })).toBeFocused();
  await expect(volumeCards(page)).toHaveCount(2);

  const cover = volumeCards(page)
    .first()
    .getByRole("link", { name: "Mở trang Quyển 1 · Mùa nước" });
  await cover.click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Mùa nước");
  await expect(page).toHaveURL(new RegExp(`${ids[0]}$`));
});
