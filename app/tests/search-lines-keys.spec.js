// nhóm: search
// Phiếu P-F43, Phần 2: dòng phạm vi, phím mũi tên, nút quay lại, câu tìm dài, dải mật độ và khoảng cách.
import { readFileSync } from "node:fs";
import { expect, test } from "@playwright/test";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

const queryBox = (page) => page.getByRole("searchbox", { name: "Truy vấn" });
const list = (page) =>
  page.getByRole("region", { name: "Kết quả tìm", exact: true });
const rows = (page) => list(page).locator("[data-search-result]");
const excerpts = (page) => list(page).locator("[data-search-segment]");
const preview = (page) =>
  page.getByRole("region", { name: "Xem nhanh", exact: true });
const button = (scope, name) => scope.getByRole("button", { name });
const choose = (page, name) =>
  page.getByRole("radio", { name, exact: true }).check();
const back = (page) => page.locator("[data-search-header]").getByRole("button");
const rail = (page, name) =>
  page
    .getByRole("navigation", { name: "Điều hướng chính" })
    .getByRole("link", { name, exact: true });
const CHAPTER =
  "#/studio/00000000-0000-0000-0000-000000000011/00000000-0000-0000-0000-000000000014";

async function open(page, options = "", query = "ông Sáu") {
  await page.addInitScript(installSampleHook);
  await page.goto(`/${options}#/search`);
  if (query) await queryBox(page).fill(query);
}

test("row 6: the preview computes the same segment keys as the core", async () => {
  const { readPassages } =
    await import("../src/lib/features/search/passages.ts");
  // Lõi chạy cùng tệp mẫu ở n5_search/tests/unicode.rs.
  const { noi_dung, doan } = JSON.parse(
    readFileSync(
      new URL(
        "../../docs/phat-trien/hop-dong/mau-tim/khoa_doan.json",
        import.meta.url,
      ),
      "utf8",
    ),
  );
  expect(readPassages({ type: "doc", content: noi_dung })).toEqual(
    doan.map(({ khoa, chu }) => ({ key: khoa, text: chu })),
  );
});

test("row 10: the scope line says the current main text is searched", async ({
  page,
}) => {
  await open(page);
  const scope = page
    .locator(".summary > div")
    .filter({ hasText: /^\s*Phạm vi/ });
  await expect(scope.locator("dd")).toHaveText(
    /^\s*Truyện · Mùa gió chướng · bản chính hiện tại\s*$/,
  );
  // Câu tìm ngắn hiện đủ, không bị cắt như câu dài (hàng 13).
  const query = page.locator(".summary [title]");
  await expect(query).toHaveText("«ông Sáu»");
  expect(
    await query.evaluate((node) => node.scrollWidth - node.clientWidth),
  ).toBe(0);
});

// Bốn cấp thêm chữ thì vẫn trong ba dòng, để danh sách không thấp đi ở cửa sổ hẹp (duyệt vòng 1 #1676).
for (const [scopeName, scopeText] of [
  [/^Truyện · Mùa gió chướng/, "Truyện · Mùa gió chướng"],
  [/^Quyển · Quyển 2/, "Quyển · Quyển 2"],
])
  for (const [level, unit] of [
    ["Cơ bản", undefined],
    ["Nâng cao", "Đoạn"],
    ["Nâng cao", "Quyển"],
  ])
    test(`row 10: the four levels take three lines at most at 1100 pixels: ${scopeText}, ${unit ?? level}`, async ({
      page,
    }) => {
      await page.setViewportSize({ width: 1100, height: 620 });
      await open(page);
      await page.getByRole("combobox", { name: "Trong", exact: true }).click();
      await page.getByRole("option", { name: scopeName }).first().click();
      await choose(page, level);
      if (unit) await choose(page, unit);
      const summary = page.getByLabel("Bốn cấp của truy vấn");
      await expect(summary).toContainText(`${scopeText} · bản chính hiện tại`);
      await expect(rows(page).first()).toBeVisible();
      const lines = await summary.evaluate((node) => {
        const range = document.createRange();
        range.selectNodeContents(node);
        // Nhãn và chữ cùng dòng lệch nhau vài px vì khác cỡ chữ.
        const tops = [...range.getClientRects()]
          .filter(({ width }) => width > 0)
          .map(({ bottom }) => bottom)
          .sort((a, b) => a - b);
        return tops.filter((top, at) => !at || top - tops[at - 1] > 6).length;
      });
      expect(lines).toBeLessThanOrEqual(3);
    });

// Chữ rộng thêm như ở phông DejaVu Sans của CI: chỗ của hàng không được tính theo độ dài câu.
for (const spacing of ["0px", "0.4px"])
  test(`row 13: a long query keeps the index status on the same line at 1100 pixels, letters ${spacing} wider`, async ({
    page,
  }) => {
    await page.setViewportSize({ width: 1100, height: 620 });
    await open(page, "", "");
    await page.addStyleTag({
      content: `[data-search-page] .controls * { letter-spacing: ${spacing}; }`,
    });
    const top = () =>
      page
        .locator("[data-search-grid]")
        .evaluate((node) => node.getBoundingClientRect().top);
    await queryBox(page).fill("ông Sáu");
    await expect(
      page.locator("[data-search-page] .controls").first(),
    ).toContainText("«ong Sau»");
    const short = await top();
    for (const length of [46, 68, 100]) {
      const query = LONG.repeat(3).slice(0, length - 1) + "ạ";
      await queryBox(page).fill(query);
      await expect(page.locator(".summary [title]")).toHaveAttribute(
        "title",
        query,
      );
      expect(await top(), `${length}`).toBeLessThanOrEqual(short);
    }
  });

test("row 11: arrow keys work from an excerpt as from its row", async ({
  page,
}) => {
  await open(page);
  await rows(page).nth(1).click();
  await excerpts(page).first().focus();
  await page.keyboard.press("ArrowRight");
  await expect(preview(page)).toContainText("Đoạn 2 / 14");
  await expect(excerpts(page).nth(1)).toBeFocused();
  // Đi quá năm đoạn đang hiện thì danh sách mở thêm đúng đoạn đó.
  for (let step = 0; step < 4; step += 1)
    await page.keyboard.press("ArrowRight");
  await expect(preview(page)).toContainText("Đoạn 6 / 14");
  await expect(excerpts(page).nth(5)).toBeFocused();
  await page.keyboard.press("ArrowLeft");
  await expect(excerpts(page).nth(4)).toBeFocused();
  // Tab tới đoạn khác mà chưa bấm: đi tiếp từ đoạn có con trỏ.
  await excerpts(page).first().focus();
  await page.keyboard.press("ArrowRight");
  await expect(preview(page)).toContainText("Đoạn 2 / 14");
  await page.keyboard.press("ArrowDown");
  await expect(rows(page).nth(2)).toBeFocused();
  await excerpts(page).first().focus();
  await page.keyboard.press("ArrowUp");
  await expect(rows(page).nth(1)).toBeFocused();
});

test("row 11: the preview takes left and right, and leaves up and down to scrolling", async ({
  page,
}) => {
  await open(page);
  await rows(page).nth(1).click();
  await preview(page).locator("[data-current-segment]").click();
  await page.keyboard.press("ArrowRight");
  await expect(preview(page)).toContainText("Đoạn 2 / 14");
  await button(preview(page), "Mở ở đoạn này").focus();
  await page.keyboard.press("ArrowRight");
  await expect(preview(page)).toContainText("Đoạn 3 / 14");
  await page.keyboard.press("ArrowLeft");
  await expect(preview(page)).toContainText("Đoạn 2 / 14");
  await page.evaluate(() =>
    addEventListener("keydown", (event) => {
      window.lastKeyTaken = event.defaultPrevented;
    }),
  );
  await page.keyboard.press("ArrowDown");
  expect(await page.evaluate(() => window.lastKeyTaken)).toBe(false);
  await expect(rows(page).nth(1)).toHaveAttribute("aria-pressed", "true");
  // Shift bôi chữ, Alt là Lùi, Tới của cửa sổ.
  for (const key of ["Shift+ArrowRight", "Alt+ArrowRight"]) {
    await page.keyboard.press(key);
    expect(await page.evaluate(() => window.lastKeyTaken)).toBe(false);
  }
  await expect(preview(page)).toContainText("Đoạn 2 / 14");
});

test("row 11: the query box keeps its arrows and the four buttons name their keys", async ({
  page,
}) => {
  await open(page);
  await rows(page).nth(1).click();
  await queryBox(page).focus();
  await page.keyboard.press("ArrowRight");
  await page.keyboard.press("ArrowDown");
  await expect(preview(page)).toContainText("Đoạn 1 / 14");
  await expect(queryBox(page)).toBeFocused();
  for (const [name, key] of [
    ["Đoạn khớp trước", "←"],
    ["Đoạn khớp sau", "→"],
    ["Kết quả trước", "↑"],
    ["Kết quả sau", "↓"],
  ])
    await expect(button(preview(page), name)).toHaveAttribute(
      "title",
      `${name} (${key})`,
    );
});

test("row 12: with nothing written yet the button names the page that opened Search", async ({
  page,
}) => {
  await page.goto("/#/library");
  await rail(page, "Tìm kiếm").click();
  await expect(back(page)).toHaveText("← Thư viện");
  await rail(page, "Cài đặt").click();
  await rail(page, "Thư viện").click();
  await page
    .getByRole("region", { name: /^Truyện/ })
    .getByRole("link", { name: /Mùa gió chướng/ })
    .first()
    .click();
  await expect(page.getByRole("heading", { level: 1 })).toContainText(
    "Mùa gió chướng",
  );
  await rail(page, "Tìm kiếm").click();
  await expect(back(page)).toHaveText("← Mùa gió chướng");
  // Ghé Cài đặt rồi về: vẫn là nơi đã mở Tìm kiếm.
  await rail(page, "Cài đặt").click();
  await page.getByRole("button", { name: "Trở lại trang trước" }).click();
  await expect(back(page)).toHaveText("← Mùa gió chướng");
  await back(page).click();
  await expect(page).toHaveURL(/#\/story\//);
  await rail(page, "Cài đặt").click();
  await rail(page, "Tìm kiếm").click();
  await expect(back(page)).toHaveText("← Cài đặt");
  await back(page).click();
  await expect(page).toHaveURL(/#\/settings/);
});

test("row 12: with a text being written both buttons name it", async ({
  page,
}) => {
  await page.goto(`/?search_index=rebuilding${CHAPTER}`);
  await expect(page.locator(".tiptap").first()).toBeVisible();
  await rail(page, "Tìm kiếm").click();
  await expect(back(page)).toHaveText("← Chương 1 · Cầu Bến Gió");
  await expect(back(page)).toHaveAttribute(
    "title",
    "Esc · câu tìm vẫn được giữ",
  );
  await expect(
    button(page.locator("[data-search-empty]"), "← Chương 1 · Cầu Bến Gió"),
  ).toBeVisible();
});

const LONG = "Đường về Bến Gió còn xa lắm, ông Sáu ơi, ";
for (const width of [1100, 1440])
  test(
    `row 13: a long query stays inside the page at ${width} pixels`,
    { tag: width === 1100 ? [] : "@lap" },
    async ({ page }) => {
      await page.setViewportSize({ width, height: 900 });
      await open(page, "", "");
      for (const query of [41, 66, 100].flatMap((length) => [
        LONG.repeat(3).slice(0, length - 1) + "ạ",
        "ạ".repeat(length),
      ])) {
        await queryBox(page).fill(query);
        await expect(list(page).locator(".no-hits")).toContainText(query);
        const inside = await page
          .locator("[data-search-page]")
          .evaluate((node) => {
            const over = (box, item) =>
              item.getBoundingClientRect().right -
              box.getBoundingClientRect().right;
            const note = node.querySelector(".no-hits");
            return {
              page: node.scrollWidth - node.clientWidth,
              list:
                note.parentElement.scrollWidth - note.parentElement.clientWidth,
              notes: [...note.querySelectorAll("*")].filter(
                (item) => over(note, item) > 0.5,
              ).length,
              summary:
                node.querySelector(".summary").scrollWidth -
                node.querySelector(".summary").clientWidth,
              controls: [...node.querySelectorAll(".controls *")].filter(
                (item) => over(node, item) > 0.5,
              ).length,
            };
          });
        expect(inside).toEqual({
          page: 0,
          list: 0,
          notes: 0,
          summary: 0,
          controls: 0,
        });
        // Phần bị cắt đọc được ở chú giải, tại câu báo và cả hai nút.
        await expect(
          list(page).locator(".no-hits strong [title]"),
        ).toHaveAttribute("title", query);
        for (const scope of [page.locator(".controls"), list(page)])
          await expect(
            scope
              .locator("[title]", {
                has: page.getByText(/^\s*Tìm không dấu/),
              })
              .or(scope.locator("button[title^='Tìm không dấu']"))
              .first(),
          ).toHaveAttribute("title", /^Tìm không dấu «.+»$/);
      }
      const lines = await list(page)
        .locator(".no-hits strong [title]")
        .evaluate((node) => ({
          cut: node.scrollWidth > node.clientWidth,
          overflow: getComputedStyle(node).textOverflow,
        }));
      expect(lines).toEqual({ cut: true, overflow: "ellipsis" });
    },
  );

test("row 14: paused filters say so, and an empty box makes no claim about matching", async ({
  page,
}) => {
  await open(page, "", "");
  await expect(page.getByText(/^\s*Khớp (không|có) dấu/)).toHaveCount(0);
  await queryBox(page).fill("ông Sáu");
  await expect(page.getByText(/^\s*Khớp có dấu/)).toBeVisible();
  await choose(page, "Nâng cao");
  await button(page, /Thêm điều kiện/).click();
  await page.getByRole("menuitem", { name: "Nguồn" }).click();
  await page.keyboard.press("Escape");
  await choose(page, "Cơ bản");
  await expect(page.locator(".banner")).toContainText(
    "Đang có 1 điều kiện Nâng cao. Điều kiện vẫn giữ nhưng chỉ áp khi ở mức Nâng cao.",
  );
});

test("row 15: the line under the strip follows the pointer and tells how to use it", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await open(page);
  await choose(page, "Nâng cao");
  const density = page.locator("[data-search-density]");
  const line = density.locator(".viewed");
  await expect(line).toHaveText("Đang xem: Cầu Bến Gió");
  const last = await density.locator("[data-chapter]").last().boundingBox();
  await page.mouse.move(last.x + last.width / 2, last.y + last.height / 2);
  await expect(line).toHaveText("Chương 26 · 2 đoạn");
  // Vạch không khớp thì lấy Chương khớp gần nhất, đúng Chương mà lần bấm sẽ mở.
  const none = await density.locator(".density-bar.unmatched").boundingBox();
  await page.mouse.move(none.x + none.width / 2, none.y + 2);
  await expect(line).toHaveText(/^Chương \d+ · \d+ đoạn$/);
  const named = (await line.textContent()).trim();
  await page.mouse.click(none.x + none.width / 2, none.y + 2);
  await page.mouse.move(10, 10);
  await expect(line).toHaveText(`Đang xem: ${named.split(" · ")[0]}`);
  const { height } = await density.boundingBox();
  // Đang chọn hồ sơ: chưa xem Chương nào.
  await rows(page).first().click();
  await expect(line).toHaveText(
    "Bấm vào cột để mở Chương · ←/→ đi qua các Chương có khớp",
  );
  expect((await density.boundingBox()).height).toBe(height);
});

test("row 16: «Thử lại» stands clear of the error above it", async ({
  page,
}) => {
  await open(page, "", "");
  await sampleIpc(page.evaluate.bind(page)).fail(
    "searchQuery",
    1,
    "op.timeout",
  );
  await queryBox(page).fill("ông Sáu");
  await expect(
    button(page.locator("[data-search-empty]"), "Thử lại"),
  ).toBeVisible();
  const gap = await page.locator("[data-search-empty]").evaluate((box) => {
    const [error, retry] = box.children;
    return (
      retry.getBoundingClientRect().top - error.getBoundingClientRect().bottom
    );
  });
  expect(Math.round(gap)).toBe(12);
});
