// nhóm: ui, editor, studio-tabs, tool-rail
// Nhãn nổi của nút chỉ có hình trong Soạn thảo (phiếu P-F88, hàng 18), trên bộ lệnh mẫu.
import { expect, test } from "@playwright/test";
import { installSampleHook } from "./support/sample-ipc.js";

test.beforeEach(({ page }) => installSampleHook(page));

const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const tip = (page) => page.locator("[data-icon-tip]");

async function openChapter(page, width) {
  await page.setViewportSize({ width, height: 800 });
  await page.goto("/");
  await button(page, "+ Tạo Truyện").click();
  await button(page, "Chương mới").click();
  await expect(page.locator(".ProseMirror").first()).toBeFocused();
}

// Nút đang giữ focus: tên, có chữ nhìn thấy được không, và nhãn nổi đang hiện.
const focused = (page) =>
  page.evaluate(() => {
    const node = document.activeElement;
    const shown = document.querySelector("[data-icon-tip]");
    const box = shown?.getBoundingClientRect();
    return {
      control: node?.matches("button, a[href]") === true,
      name: node?.getAttribute("aria-label") ?? "",
      // Chữ cái hay chữ số thật, không tính «⋯», «▾», «←».
      lettered: /[\p{L}\p{N}]/u.test(node?.innerText ?? ""),
      tip: shown?.matches(":popover-open") ? shown.textContent.trim() : null,
      inside:
        !box ||
        (box.left >= 0 &&
          box.top >= 0 &&
          box.right <= innerWidth &&
          box.bottom <= innerHeight),
    };
  });

for (const width of [1100, 1440])
  test(
    `every icon button of the Studio shows its name on keyboard focus at ${width} px`,
    { tag: width === 1100 ? [] : "@lap" },
    async ({ page }) => {
      await openChapter(page, width);
      await page.getByRole("link", { name: /^Về / }).first().focus();
      // Focus bằng lệnh chưa phải bàn phím: đi lùi rồi tới lại bằng Tab.
      await page.keyboard.press("Shift+Tab");
      const seen = new Map();
      for (let step = 0; step < 60; step++) {
        await page.keyboard.press("Tab");
        const at = await focused(page);
        if (!at.control || at.lettered || at.name === "") continue;
        // Bút chì đứng sát tên bài đang hiện đủ chữ, dùng chung với trang Truyện; hàng 18 không gồm nút này.
        if (at.name.startsWith("Đổi tên ")) continue;
        if (seen.has(at.name)) break;
        seen.set(at.name, at.tip);
        expect(at.inside, at.name).toBe(true);
      }
      const missing = [...seen]
        .filter(([, text]) => !text)
        .map(([name]) => name);
      expect(missing).toEqual([]);
      const names = [...seen.keys()].join("\n");
      for (const name of [
        /^Về /m,
        /^Tab mới$/m,
        /^Bố cục của tab/m,
        /^Lệnh của tài liệu$/m,
        /thanh trạng thái/m,
      ])
        expect(names).toMatch(name);
    },
  );

test("the format bar names each button while arrowing, with its shortcut", async ({
  page,
}) => {
  await openChapter(page, 1440);
  const bar = page.getByRole("toolbar", { name: "Thanh định dạng" });
  const bold = button(bar, "Đậm");
  await bold.focus();
  await page.keyboard.press("ArrowRight");
  await expect(tip(page)).toHaveText("Nghiêng (Ctrl+I)");
  await page.keyboard.press("ArrowLeft");
  await expect(tip(page)).toHaveText("Đậm (Ctrl+B)");
  await expect(bold).toBeFocused();
  // Esc cất nhãn; về bài viết thì không còn nhãn.
  await page.keyboard.press("Escape");
  await expect(tip(page)).toHaveCount(0);
});

test("a label under the resting pointer does not hold back Esc", async ({
  page,
}) => {
  await openChapter(page, 1440);
  await page.keyboard.press("F11");
  const exit = page.locator("[data-focus-exit]");
  await expect(exit).toBeVisible();
  await button(page, "Chèn").hover();
  await expect(tip(page)).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(exit).toHaveCount(0);
});

test("the pointer shows one label, and pressing the button puts it away", async ({
  page,
}) => {
  await openChapter(page, 1440);
  const layout = page.getByRole("button", { name: /^Bố cục của tab/ });
  await layout.hover();
  await expect(tip(page)).toHaveText(/^Bố cục của tab: .+Ctrl\+\\$/);
  await expect(layout).not.toHaveAttribute("title");
  await expect(tip(page)).toHaveCSS("pointer-events", "none");
  await layout.click();
  await expect(page.getByRole("menu")).toBeVisible();
  await expect(tip(page)).toHaveCount(0);
  await page.keyboard.press("Escape");
  await page.locator(".ProseMirror").first().click();
  await expect(tip(page)).toHaveCount(0);
});
