import { expect, test } from "@playwright/test";
import { PARAMS } from "../src/lib/types/gen/params.ts";

// Thẻ Viết tiếp, dải dự phòng và thanh trạng thái trên dữ liệu mẫu (phiếu P-B76).

const SAVE_WAIT = PARAMS.luu.tu_luu_lang;
const PLACE = "Mùa gió chướng › Chương 1 · Cầu Bến Gió";
const DRAFT_CARD = `${PLACE} · bản đang viết · đoạn 4`;
const SAVE_ERROR =
  "Chưa lưu được. Phần bạn đang viết vẫn được giữ lại trên màn hình.";
const BACKUP_ERROR = "Sao lưu lỗi · ổ đích đầy";

const card = (page) => page.locator("[data-resume-card]");
const editor = (page) => page.getByRole("textbox", { name: /^Vùng viết/ });
const notice = (page) => page.locator("[data-resume-notice]");
const bar = (page) => page.locator("[data-status-bar]");
const save = (page) => page.locator("[data-status-save]");
const toast = (page) => page.locator("[data-toast]");
const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const items = (page) =>
  page
    .locator("[data-status-item]")
    .evaluateAll((nodes) =>
      nodes
        .filter(
          (node) =>
            node.ownerDocument.defaultView.getComputedStyle(node).visibility ===
            "visible",
        )
        .map((node) => node.dataset.statusItem),
    );

// Đồng hồ giả: chỉ hết nhịp đợi lưu khi ca thử cho chạy.
async function open(page, query = "") {
  await page.clock.install({ time: new Date(2026, 11, 24, 9, 0) });
  await page.goto(`/#/p/resume${query}`);
  await expect(card(page)).toBeVisible();
}
const settle = (page) => page.clock.runFor(SAVE_WAIT + 100);
const resume = (page) => card(page).getByRole("button").click();
const back = (page) => button(page, "Về Thư viện").click();
const openMain = (page) => button(page, "Mở Cầu Bến Gió").click();

test("the card names the place and one click lands on it", async ({ page }) => {
  await open(page);
  await expect(card(page)).toContainText(DRAFT_CARD);
  await expect(card(page)).toContainText("Điểm trên máy này: v2 · sửa 11:42");
  await expect(card(page).getByRole("button")).toHaveCount(1);
  await resume(page);
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(
    "Chương 1 · Cầu Bến Gió",
  );
  await expect(page.getByText("v2 · bản đang viết")).toBeVisible();
  await expect(notice(page)).toHaveCount(0);
  await expect(editor(page)).toBeFocused();
  await expect(bar(page)).toContainText("Đoạn 4 / 6");
  // Con trỏ thật sự ở cuối đoạn 4, không chỉ là số trên thanh.
  await page.keyboard.type(" Gió.");
  await expect(editor(page).locator("p").nth(3)).toHaveText(/bến cũ\. Gió\.$/);
  await back(page);
  await expect(card(page).getByRole("button")).toBeFocused();
});

for (const [name, sentence, archive, place] of [
  [
    "lost_position",
    "Đoạn đang viết lần trước không còn. Mở ở đoạn 3, chỗ gần nhất còn đúng.",
    false,
    "Đoạn 3 / 5",
  ],
  [
    "archived",
    "Bản v2 đang ở Lưu trữ nên mở bản chính v1 từ đầu Chương.",
    true,
    "Đoạn 1 / 2",
  ],
  [
    "new_device",
    "Máy này chưa có điểm Viết tiếp nên mở bản chính v1. Điểm Viết tiếp lưu theo máy, không theo gói.",
    false,
    "Đoạn 1 / 2",
  ],
  [
    "document_start",
    "Không tìm lại được đoạn đang viết lần trước nên mở v2 từ đầu Chương.",
    false,
    "Đoạn 1 / 6",
  ],
  [
    "lost_version",
    "Bản v2 không còn nên mở bản chính v1 từ đầu Chương.",
    false,
    "Đoạn 1 / 2",
  ],
  [
    "lost_doc",
    "Chương đang viết lần trước đang ở Lưu trữ nên mở «Cầu Bến Gió», tài liệu ở khung chính.",
    true,
    "Đoạn 1 / 2",
  ],
])
  test(`case ${name} starts at the card and explains where it opened`, async ({
    page,
  }) => {
    await open(page, `?case=${name}`);
    await expect(notice(page)).toHaveCount(0);
    await resume(page);
    await expect(notice(page).locator("span").first()).toHaveText(sentence);
    await expect(bar(page)).toContainText(place);
    const view = button(notice(page), "Xem trong Lưu trữ");
    await expect(view).toHaveCount(archive ? 1 : 0);
    if (archive) {
      await view.click();
      await expect(toast(page)).toContainText("Mở Thư viện › Lưu trữ");
    }
  });

test("reading another version leaves the point alone, a saved letter moves it", async ({
  page,
}) => {
  await open(page);
  await openMain(page);
  await expect(page.getByRole("note")).toContainText("luôn mở bản chính");
  await editor(page).locator("p").nth(1).click();
  await settle(page);
  await back(page);
  await expect(card(page)).toContainText(DRAFT_CARD);

  await openMain(page);
  await editor(page).press("End");
  await page.keyboard.type("a");
  await expect(save(page)).toHaveText("Đang sửa");
  await expect(toast(page)).toHaveCount(0);
  await settle(page);
  await expect(save(page)).toContainText("Đã lưu trên máy");
  await expect(toast(page)).toContainText(
    "Điểm Viết tiếp trên máy này dời sang v1 · đoạn 1.",
  );
  await back(page);
  await expect(card(page)).toContainText(`${PLACE} · bản chính · đoạn 1`);
});

test("typing undone before the save does not move the point", async ({
  page,
}) => {
  await open(page);
  await openMain(page);
  await editor(page).press("End");
  await page.keyboard.type("a");
  await expect(save(page)).toHaveText("Đang sửa");
  await page.keyboard.press("Control+z");
  await expect(save(page)).toContainText("Đã lưu trên máy");
  await settle(page);
  await expect(toast(page)).toHaveCount(0);
  await back(page);
  await expect(card(page)).toContainText(DRAFT_CARD);
});

test("typing on in the same version moves the paragraph silently", async ({
  page,
}) => {
  await open(page);
  await resume(page);
  await editor(page).locator("p").nth(5).click();
  await page.keyboard.type("a");
  await settle(page);
  await expect(save(page)).toContainText("Đã lưu trên máy");
  await expect(toast(page)).toHaveCount(0);
  await back(page);
  await expect(card(page)).toContainText(`${PLACE} · bản đang viết · đoạn 6`);
});

test("undoing the move returns the point and keeps the text", async ({
  page,
}) => {
  await open(page);
  await openMain(page);
  await editor(page).press("End");
  await page.keyboard.type(" xanh");
  await settle(page);
  await button(toast(page), "Hoàn tác").click();
  await expect(toast(page)).toContainText("trở lại như trước");
  await expect(editor(page)).toContainText("Bến Gió. xanh");
  await back(page);
  await expect(card(page)).toContainText(DRAFT_CARD);
  // Chữ đã lưu còn nguyên, và lần gõ sau vẫn dời điểm.
  await openMain(page);
  await expect(editor(page)).toContainText("Bến Gió. xanh");
  await editor(page).press("End");
  await page.keyboard.type("b");
  await settle(page);
  await expect(toast(page)).toContainText("dời sang v1 · đoạn 1");
});

test("leaving before the save still keeps the text and moves the point", async ({
  page,
}) => {
  await open(page);
  await openMain(page);
  await editor(page).press("End");
  await page.keyboard.type("c");
  await back(page);
  await expect(card(page)).toContainText(`${PLACE} · bản chính · đoạn 1`);
  await openMain(page);
  await expect(editor(page)).toContainText("Bến Gió.c");
});

test("a failed save shows itself on a hidden bar until it succeeds", async ({
  page,
}) => {
  await open(page, "?save=error&hidden=1");
  await openMain(page);
  await editor(page).press("End");
  await page.keyboard.type("a");
  await settle(page);
  await expect(save(page)).toContainText(SAVE_ERROR);
  // Chưa lưu được thì điểm chưa dời; chữ còn cả khi rời đi rồi mở lại.
  await back(page);
  await expect(card(page)).toContainText(DRAFT_CARD);
  await openMain(page);
  await expect(editor(page)).toContainText("Bến Gió.a");
  await button(bar(page), "Thử lại").press("Enter");
  await expect(bar(page)).toHaveCount(0);
  // Thanh biến mất thì focus về vùng viết, gõ tiếp được ngay.
  await expect(editor(page)).toBeFocused();
  await back(page);
  await expect(card(page)).toContainText(`${PLACE} · bản chính · đoạn 1`);
});

test("retrying from the hidden bar at the library focuses the card", async ({
  page,
}) => {
  await open(page, "?save=error&hidden=1");
  await button(bar(page), "Thử lại").press("Enter");
  await expect(bar(page)).toHaveCount(0);
  await expect(card(page).getByRole("button")).toBeFocused();
});

test("retrying saves the waiting text of every document", async ({ page }) => {
  await open(page, "?save=error");
  await openMain(page);
  await editor(page).press("End");
  await page.keyboard.type("a");
  await back(page);
  await button(page, "Mở Nước ròng").click();
  await editor(page).press("End");
  await page.keyboard.type("b");
  await button(bar(page), "Thử lại").click();
  await expect(save(page)).toContainText("Đã lưu trên máy");
  // Điểm dời một lần, tới chỗ gõ sau cùng.
  await expect(toast(page)).toHaveCount(1);
  await expect(toast(page)).toContainText("dời sang v1 · đoạn 1");
  await back(page);
  const last = "Mùa gió chướng › Chương 2 · Nước ròng · bản chính · đoạn 1";
  await expect(card(page)).toContainText(last);

  // Chữ «a» đã thật sự lưu: gõ thêm rồi hoàn tác là về đúng bản đã lưu, không còn gì để lưu.
  await openMain(page);
  await expect(editor(page)).toContainText("Bến Gió.a");
  await editor(page).press("End");
  await page.keyboard.type("c");
  await expect(save(page)).toHaveText("Đang sửa");
  await page.keyboard.press("Control+z");
  await expect(save(page)).toContainText("Đã lưu trên máy");
  await back(page);
  await expect(card(page)).toContainText(last);
});

test("first, loading and read-only situations say their own words", async ({
  page,
}) => {
  await open(page, "?state=first");
  await expect(card(page)).toContainText("Chưa có trên máy này");
  await button(card(page), "Mùa gió chướng · mở bản chính").click();
  await expect(notice(page)).toHaveAttribute(
    "data-resume-notice",
    "new_device",
  );

  await page.goto("/#/p/resume?state=loading");
  await expect(card(page)).toHaveCount(0);
  await expect(page.locator("[data-feature-frame]")).toContainText("Đang tải");

  await page.goto("/#/p/resume?state=read_only");
  await expect(page.locator("[data-feature-frame]")).toContainText("chỉ đọc");
  await resume(page);
  await expect(editor(page)).toHaveAttribute("contenteditable", "false");
  await expect(page.getByRole("heading", { level: 1 })).toBeFocused();
  await expect(bar(page)).toContainText("Đoạn 4 / 6");
  await back(page);
  await openMain(page);
  await expect(page.getByText("v1 · bản chính").first()).toBeVisible();
});

const status = async (page, query = "") => {
  await page.goto(`/#/p/status-bar${query}`);
  await expect(page.locator("[data-status-host]")).toBeVisible();
};
const narrow = (page, width) =>
  page
    .locator("[data-status-host]")
    .evaluate((node, value) => (node.style.inlineSize = `${value}px`), width);

test("shows the default items in order and nothing the context lacks", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await status(page);
  await expect(save(page)).toHaveText("Đã lưu trên máy · 20:34");
  await expect
    .poll(() => items(page))
    .toEqual([
      "edit_rights",
      "main_version",
      "words",
      "paragraph",
      "version",
      "language",
      "review",
    ]);
  await status(page, "?writing=0&frames=1&tabs=1");
  await expect(save(page)).toHaveText("Mọi thay đổi đã lưu");
  await expect.poll(() => items(page)).toEqual([]);
  // Đủ khung, tab và bật hết mục: ngoài vùng viết vẫn chỉ còn Lần sao lưu.
  await status(page, "?writing=0&items=all");
  await expect.poll(() => items(page)).toEqual(["backup"]);
  await status(page, "?writing=0&items=all&backup=error");
  await expect.poll(() => items(page)).toEqual([]);
  await expect(button(page, BACKUP_ERROR)).toBeVisible();
});

test("the menu toggles items and Escape returns focus to it", async ({
  page,
}) => {
  await status(page);
  const choose = button(page, "Mục trên thanh trạng thái");
  await choose.click();
  const words = page.getByRole("menuitemcheckbox", { name: "Số tiếng" });
  await expect(page.getByRole("menuitemcheckbox")).toHaveCount(12);
  await expect(words).toHaveAttribute("aria-checked", "true");
  await page.keyboard.press("Escape");
  await expect(choose).toBeFocused();
  await choose.click();
  await words.click();
  await expect(page.locator('[data-status-item="words"]')).toHaveCount(0);
  await choose.click();
  await expect(words).toHaveAttribute("aria-checked", "false");
});

test("save state and backup error survive every item being off", async ({
  page,
}) => {
  await status(page, "?items=none");
  await expect(page.locator("[data-status-item]")).toHaveCount(0);
  await expect(save(page)).toBeVisible();
  await status(page, "?items=none&hidden=1");
  await expect(bar(page)).toHaveCount(0);
  await status(page, "?items=none&hidden=1&backup=error");
  await button(page, BACKUP_ERROR).click();
  await expect(toast(page)).toContainText("Mở Cài đặt › Dữ liệu");
  await status(page, "?save=error&hidden=1&state=read_only");
  await expect(save(page)).toContainText(SAVE_ERROR);
  await expect(button(page, "Thử lại")).toBeDisabled();
});

test("retrying from the bar keeps focus on the save state", async ({
  page,
}) => {
  await status(page, "?save=error");
  await button(page, "Thử lại").press("Enter");
  await expect(save(page).getByRole("button")).toBeFocused();
  await expect(save(page)).toContainText("Đã lưu trên máy");
});

test("retrying from a hidden bar moves focus to the text above it", async ({
  page,
}) => {
  await status(page, "?save=error&hidden=1");
  await button(page, "Thử lại").press("Enter");
  await expect(bar(page)).toHaveCount(0);
  await expect(page.getByRole("heading", { level: 1 })).toBeFocused();
});

// Mọi phần đang thấy nằm trọn trong thanh, trên một hàng, không đè nhau.
const barProblems = (page) =>
  bar(page).evaluate((node) => {
    const view = node.ownerDocument.defaultView;
    const outer = node.getBoundingClientRect();
    const boxes = [...node.querySelectorAll("button, .message")]
      .filter(
        (item) =>
          view.getComputedStyle(item).visibility === "visible" &&
          !item.closest("[popover]"),
      )
      .map((item) => ({
        text: item.textContent.trim(),
        target: item.tagName === "BUTTON",
        box: item.getBoundingClientRect(),
      }))
      .sort((a, b) => a.box.left - b.box.left);
    return boxes.flatMap(({ text, target, box }, index) => {
      const problems = [];
      if (box.left < outer.left - 0.5 || box.right > outer.right + 0.5)
        problems.push(`${text}: outside`);
      if (box.top < outer.top || box.bottom > outer.bottom + 0.5)
        problems.push(`${text}: wrapped`);
      if (target && (box.width < 24 || box.height < 24))
        problems.push(`${text}: small target`);
      const next = boxes[index + 1];
      if (next && box.right > next.box.left + 0.5)
        problems.push(`${text}: over ${next.text}`);
      return problems;
    });
  });

for (const [size, height] of [
  ["compact", 26],
  ["medium", 34],
])
  test(`the ${size} bar is ${height} px and folds from the end`, async ({
    page,
  }) => {
    await page.setViewportSize({ width: 2200, height: 900 });
    await status(page, `?size=${size}&items=all`);
    const more = button(page, "Mục chưa đủ chỗ");
    const counts = [];
    for (const width of [1900, 1000, 800, 640, 480]) {
      await narrow(page, width);
      await expect.poll(() => barProblems(page)).toEqual([]);
      const box = await bar(page).boundingBox();
      expect(box.height).toBe(height);
      const visible = await items(page);
      const all = await page
        .locator("[data-status-item]")
        .evaluateAll((nodes) => nodes.map((node) => node.dataset.statusItem));
      expect(visible).toEqual(all.slice(0, visible.length));
      await expect(more).toHaveCount(visible.length < all.length ? 1 : 0);
      counts.push(visible.length);
    }
    // Rộng nhất thì đủ cả mười hai mục, ở mọi phông.
    expect(counts[0]).toBe(12);
    expect(counts.at(-1)).toBeLessThan(counts[0]);
    expect(counts).toEqual([...counts].sort((a, b) => b - a));
    // Mục cuối là Lần sao lưu, vào ⋯ trước tiên và vẫn dùng được từ đó.
    await more.click();
    await page.getByRole("menuitem", { name: "Sao lưu hôm nay 11:44" }).click();
    await expect(toast(page)).toContainText("Mở Cài đặt › Dữ liệu");
    // Nới lại thì mục trở về đúng như trước.
    await narrow(page, 1900);
    await expect.poll(async () => (await items(page)).length).toBe(counts[0]);
  });

test("both errors stay outside the overflow at 480 px", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await status(page, "?items=all&backup=error");
  await narrow(page, 480);
  await expect.poll(() => barProblems(page)).toEqual([]);
  await expect(save(page).getByRole("button")).toBeVisible();
  await expect(button(page, BACKUP_ERROR)).toBeVisible();
  await button(page, "Mục chưa đủ chỗ").click();
  await expect(
    page.getByRole("menuitem", { name: /Sao lưu|Đã lưu/ }),
  ).toHaveCount(0);
  await page.keyboard.press("Escape");

  await status(page, "?items=all&backup=error&save=error");
  await narrow(page, 480);
  await expect.poll(() => barProblems(page)).toEqual([]);
  await expect(button(page, "Thử lại")).toBeVisible();
  await expect(button(page, BACKUP_ERROR)).toBeVisible();
});

test("widening the bar with the overflow menu open keeps the focus", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await status(page);
  await narrow(page, 480);
  const more = button(page, "Mục chưa đủ chỗ");
  await more.click();
  await expect(page.getByRole("menu")).toBeVisible();
  await narrow(page, 1400);
  await expect(more).toHaveCount(1);
  await page.keyboard.press("Escape");
  // Mọi mục đã đủ chỗ nên nút ⋯ biến mất; focus sang mục đầu tiên vừa trở lại, không rơi về trang.
  await expect(more).toHaveCount(0);
  await expect(page.locator("[data-status-item] button:focus")).toHaveCount(1);
});

test("no horizontal page scroll at 1100 px in any view", async ({ page }) => {
  await page.setViewportSize({ width: 1100, height: 900 });
  const wide = () =>
    page.evaluate(() => {
      const root = document.querySelector("[data-scroll-pane]");
      return root.scrollWidth - root.clientWidth;
    });
  await status(page, "?items=all&backup=error&save=error");
  expect(await wide()).toBe(0);
  await page.goto("/#/p/resume?case=lost_doc");
  await expect(card(page)).toBeVisible();
  expect(await wide()).toBe(0);
  await resume(page);
  await expect(notice(page)).toBeVisible();
  expect(await wide()).toBe(0);
});
