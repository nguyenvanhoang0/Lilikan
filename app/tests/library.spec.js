import { expect, test } from "@playwright/test";
import { readFile } from "node:fs/promises";

// Vỏ app, Thư viện, trang Truyện và Quyển của phiếu P-B03 trên bộ mẫu P-D01.
// Bất biến (phien-code.md §6), mỗi bất biến một ca:
//   B03-1 vỏ luôn có thanh điều hướng, Thư viện mở được từ đó và quay lại được;
//   B03-2 Kệ đặt Truyện trên Bản thảo độc lập, cỡ trang và sang trang đổi đúng số mục, quay lại giữ trang;
//   B03-3 trang Truyện và Quyển hiện đủ số liệu, phân biệt chưa có số liệu với số 0, và có trạng thái rỗng,
//         lỗi, cửa sổ hẹp.
const workspace = JSON.parse(
  await readFile(
    new URL("../src/lib/samples/workspace.json", import.meta.url),
    "utf8",
  ),
);
const messages = JSON.parse(
  await readFile(new URL("../src/lib/i18n/vi.json", import.meta.url), "utf8"),
);
const STORY = workspace.stories[0];
const STORY_COUNT = workspace.stories.length;

function trackWarnings(page) {
  const warnings = [];
  page.on("console", (message) => {
    if (message.type() === "warning") warnings.push(message.text());
  });
  return warnings;
}

const nav = (page) =>
  page.getByRole("navigation", { name: "Điều hướng chính" });
const storyCards = (page) =>
  page.getByRole("region", { name: /^Truyện · / }).getByRole("listitem");

test("B03-1 shell has a navbar that opens the Library and comes back", async ({
  page,
}) => {
  const warnings = trackWarnings(page);
  await page.goto("/");

  const library = nav(page).getByRole("link", { name: "Thư viện" });
  await expect(library).toHaveAttribute("aria-current", "page");
  await expect(
    nav(page).getByRole("button", { name: "Trở lại vùng viết" }),
  ).toHaveAttribute("aria-disabled", "true");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Thư viện");

  await page.getByRole("link", { name: new RegExp(`^${STORY.title}`) }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(STORY.title);
  await expect(library).toHaveAttribute("aria-current", "page");

  await library.click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Thư viện");
  await page.goBack();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(STORY.title);
  expect(warnings).toEqual([]);
});

test("B03-2 shelf puts stories above drafts and pages by the chosen size", async ({
  page,
}) => {
  await page.goto("/");
  const stories = page.getByRole("heading", {
    name: `Truyện · ${STORY_COUNT}`,
  });
  const drafts = page.getByRole("heading", { name: /^Bản thảo độc lập · / });
  await expect(stories).toBeVisible();
  await expect(drafts).toBeVisible();
  // Truyện đứng trước Bản thảo độc lập trong thứ tự tài liệu (16 §3 P01, bố cục Kệ).
  expect(
    await stories.evaluate(
      (node, other) =>
        Boolean(
          node.compareDocumentPosition(other) &
          Node.DOCUMENT_POSITION_FOLLOWING,
        ),
      await drafts.elementHandle(),
    ),
  ).toBe(true);
  await expect(
    page.getByRole("region", { name: /^Bản thảo độc lập/ }),
  ).toContainText("Ghi chép về Bến Gió");

  const size = page.getByRole("combobox", { name: "Mỗi trang" });
  await size.click();
  await page.getByRole("option", { name: "10 mục" }).click();
  await expect(storyCards(page)).toHaveCount(10);
  await expect(page.getByText("Trang 1 / 3")).toBeVisible();

  const next = page.getByRole("button", { name: "Trang sau" });
  await next.click();
  await expect(page.getByText("Trang 2 / 3")).toBeVisible();
  await expect(storyCards(page)).toHaveCount(10);
  await next.click();
  await expect(storyCards(page)).toHaveCount(STORY_COUNT - 20);
  await expect(next).toBeDisabled();

  // Quay lại từ Truyện khôi phục trang và cỡ trang (16 §2 Quay lại cấp trang).
  await storyCards(page).first().getByRole("link").click();
  await page.goBack();
  await expect(page.getByText("Trang 3 / 3")).toBeVisible();
  await expect(size).toContainText("10 mục");
});

test("B03-3 story and volume pages show sample data and open volumes", async ({
  page,
}) => {
  await page.goto("/");
  // D01-1: 0 là số liệu, null là chưa có số liệu.
  await expect(
    storyCards(page).filter({ hasText: workspace.stories[1].title }),
  ).toContainText("0 chữ");
  await expect(
    storyCards(page).filter({ hasText: workspace.stories[2].title }),
  ).toContainText("Chưa có số chữ");

  await page.getByRole("link", { name: new RegExp(`^${STORY.title}`) }).click();
  const article = page.getByRole("article");
  await expect(article.locator("img.cover")).toBeVisible();
  await expect(article).toContainText(STORY.genre);
  await expect(article).toContainText("1 Quyển · 2 Chương · 24 chữ");
  await expect(article).toContainText("Bên kia mùa nước lớn");
  // Quyển mở sẵn: Chương trong Quyển thấy được không cần bấm.
  await expect(article.locator("details[open]")).toHaveCount(1);
  await expect(article.getByText("Cầu Bến Gió")).toBeVisible();

  await page.getByRole("link", { name: "Mở trang Quyển 2 ›" }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Quyển 2");
  await expect(page.getByRole("article")).toContainText("Chương 1");
  await expect(page.getByRole("article")).toContainText("Cầu Bến Gió");
  await page.getByRole("link", { name: `← ${STORY.title}` }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(STORY.title);
});

test("B03-3 unknown story shows the default notfound message", async ({
  page,
}) => {
  await page.goto("/#/story/00000000-0000-0000-0000-00000000ffff");
  await expect(page.getByRole("status").last()).toContainText(
    messages["loi.notfound.object"],
  );
});

test("B03-3 empty and error samples show their states", async ({ page }) => {
  await page.goto("/?sample=empty");
  await expect(
    page.getByRole("heading", { name: "Chưa có gì trong Thư viện." }),
  ).toBeVisible();

  await page.goto("/?sample=error");
  await expect(page.getByText(messages["loi.db.busy"])).toBeVisible();
  await expect(page.getByRole("button", { name: "Thử lại" })).toBeVisible();
});

test("B03-3 narrow window keeps the navbar and has no horizontal scroll", async ({
  page,
}) => {
  await page.setViewportSize({ width: 760, height: 600 });
  for (const path of ["/", `/#/story/${STORY.story_id}`]) {
    await page.goto(path);
    await expect(nav(page)).toBeVisible();
    await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
    expect(
      await page.evaluate(
        () =>
          document.documentElement.scrollWidth <=
          document.documentElement.clientWidth,
      ),
    ).toBe(true);
  }
});
