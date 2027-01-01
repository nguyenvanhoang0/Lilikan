// nhóm: ui
import { expect, test } from "@playwright/test";

// Phông và màu chữ mặc định của cả app theo chủ đề: màn nào quên tự khai cũng không rơi về phông có chân, chữ đen
// hay trắng tuyền của trình duyệt. Ba nút khung cửa sổ cùng cỡ, cùng tâm và gọn trong số điểm ảnh nguyên ở tỉ lệ 125 %.

const PAGES = [
  ["Thư viện", "#/"],
  ["Cài đặt", "#/settings"],
  ["Tìm kiếm", "#/search"],
  ["Lưu trữ", "#/p/archive"],
  ["Ý tưởng", "#/p/ideas"],
];

// Chữ đang hiện mà phông ngoài ba phông của app, hoặc đen, trắng tuyền trên nền không phải màu nhấn hay lỗi.
const strays = (page) =>
  page.evaluate(() => {
    const known = /Segoe UI|Source Serif 4|Cascadia Mono|Georgia/;
    const found = new Set();
    const walker = document.createTreeWalker(
      document.body,
      NodeFilter.SHOW_TEXT,
    );
    while (walker.nextNode()) {
      const element = walker.currentNode.parentElement;
      if (!walker.currentNode.data.trim() || !element.checkVisibility())
        continue;
      const style = getComputedStyle(element);
      let ground = element;
      while (
        ground &&
        getComputedStyle(ground).backgroundColor === "rgba(0, 0, 0, 0)"
      )
        ground = ground.parentElement;
      const plain =
        ground === null || ground.matches("body, main, section, aside, .shell");
      const text = walker.currentNode.data.trim().slice(0, 30);
      if (!known.test(style.fontFamily)) found.add(`phông: ${text}`);
      if (plain && ["rgb(0, 0, 0)", "rgb(255, 255, 255)"].includes(style.color))
        found.add(`màu: ${text}`);
    }
    return [...found];
  });

for (const theme of ["nga", "dark"])
  test(
    `every page follows the font and text colour of theme ${theme}`,
    { tag: theme === "nga" ? [] : "@lap" },
    async ({ page }) => {
      for (const [name, hash] of PAGES) {
        await page.goto(`/${hash}`);
        await page.evaluate((value) => {
          document.documentElement.dataset.chuDe = value;
        }, theme);
        await expect(page.locator("h1, h2").first()).toBeVisible();
        expect.soft(await strays(page), name).toEqual([]);
      }
    },
  );

test.describe("at 125 % scaling", () => {
  test.use({ deviceScaleFactor: 1.25 });

  test("window controls share one size and centre line on whole pixels", async ({
    page,
  }) => {
    await page.goto("/");
    const group = page.getByRole("group", { name: "Điều khiển cửa sổ" });
    const shapes = async () =>
      group.locator("svg").evaluateAll((all) =>
        all.map((svg) => {
          const { height, width, y } = svg.getBoundingClientRect();
          return {
            width: width * devicePixelRatio,
            height: height * devicePixelRatio,
            centre: y + height / 2,
          };
        }),
      );
    for (const state of ["Phóng to", "Về cỡ cũ"]) {
      const all = await shapes();
      expect(all).toHaveLength(3);
      for (const shape of all) {
        expect(shape.width).toBeCloseTo(12, 1);
        expect(shape.height).toBeCloseTo(12, 1);
        expect(shape.centre).toBeCloseTo(all[0].centre, 1);
      }
      await group.getByRole("button", { name: state }).click();
    }
  });
});
