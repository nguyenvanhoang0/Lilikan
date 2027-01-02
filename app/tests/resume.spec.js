// nhóm: resume, studio-tabs
import { expect, test } from "@playwright/test";
import { pageWidth } from "./support/page-scroll.js";
import { PARAMS } from "../src/lib/types/gen/params.ts";
import {
  freezePageClock,
  installSampleHook,
  sampleIpc,
} from "./support/sample-ipc.js";
import { paperName } from "./support/paper-name.js";

// Thẻ Viết tiếp, dải dự phòng và thanh trạng thái trên dữ liệu mẫu (phiếu P-B76).

const SAVE_WAIT = PARAMS.luu.tu_luu_lang;
const PLACE = "Mùa gió chướng › Chương 1 · Cầu Bến Gió";
const DRAFT_CARD = `${PLACE} · bản đang viết`;
const SAVE_ERROR = "Phần bạn đang viết vẫn được giữ lại trên màn hình.";
const BACKUP_ERROR = "Sao lưu lỗi";

const card = (page) => page.locator("[data-resume-card]");
// Chỗ viết tiếp ở đầu trang Thư viện (P-E73).
const line = (page) => page.locator("[data-resume-line]");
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
  await expect(card(page)).toContainText("v2 · sửa 11:42");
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
    "Đoạn bạn viết lần trước không còn. Lilikan mở ở đoạn 3, đoạn gần nhất còn lại.",
    false,
    "Đoạn 3 / 5",
  ],
  [
    "archived",
    "Bản bạn viết lần trước đã vào Lưu trữ nên Lilikan mở bản chính v1, từ đầu bài.",
    // Trang Lưu trữ chưa có hàng cho phiên bản (phiếu P-F20, ca 10).
    false,
    "Đoạn 1 / 2",
  ],
  [
    "new_device",
    "Máy này chưa có điểm Viết tiếp nên Lilikan mở bản chính v1. Mỗi máy giữ điểm Viết tiếp riêng; gói và bản sao lưu không mang theo điểm này.",
    false,
    "Đoạn 1 / 2",
  ],
  [
    "document_start",
    "Không tìm lại được đoạn bạn viết lần trước nên Lilikan mở v2 từ đầu bài.",
    false,
    "Đoạn 1 / 6",
  ],
  [
    "lost_version",
    "Bản bạn viết lần trước không còn nên Lilikan mở bản chính v1, từ đầu bài.",
    false,
    "Đoạn 1 / 2",
  ],
  [
    "lost_doc",
    "Bài bạn viết lần trước đã vào Lưu trữ nên Lilikan mở «Cầu Bến Gió», bài đang ở khung Chính.",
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
      await expect(toast(page)).toContainText("mở Thư viện › Lưu trữ");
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
    "Điểm Viết tiếp trên máy này đã dời sang v1 · đoạn 1.",
  );
  await back(page);
  await expect(card(page)).toContainText(`${PLACE} · bản chính`);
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
  await expect(card(page)).toContainText(`${PLACE} · bản đang viết`);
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
  await expect(toast(page)).toContainText("đã trở lại chỗ cũ");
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
  await expect(card(page)).toContainText(`${PLACE} · bản chính`);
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
  await expect(card(page)).toContainText(`${PLACE} · bản chính`);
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
  const last = "Mùa gió chướng › Chương 2 · Nước ròng · bản chính";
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
  await expect(card(page)).toContainText("Máy này chưa có điểm Viết tiếp");
  await button(card(page), "Mở bản chính của Mùa gió chướng").click();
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
      "edit_right",
      "main_version",
      "words",
      "paragraph",
      "version",
      "language",
      "review_queue",
    ]);
  await status(page, "?writing=0&frames=1&tabs=1");
  await expect(save(page)).toHaveText("Mọi thay đổi đã lưu");
  await expect.poll(() => items(page)).toEqual([]);
  // Đủ khung, tab và bật hết mục: ngoài vùng viết vẫn chỉ còn Sao lưu gần nhất.
  await status(page, "?writing=0&items=all");
  await expect.poll(() => items(page)).toEqual(["last_backup"]);
  await status(page, "?writing=0&items=all&backup=error");
  // Câu lỗi đứng cạnh giờ của tài liệu đang viết (phiếu P-E94, ca 2).
  await expect.poll(() => items(page)).toEqual(["last_backup"]);
  await expect(button(page, BACKUP_ERROR)).toBeVisible();
});

test("the menu toggles items and Escape returns focus to it", async ({
  page,
}) => {
  await status(page);
  const choose = button(page, "Mục trên thanh trạng thái");
  await choose.click();
  const words = page.getByRole("menuitemcheckbox", { name: "Số tiếng" });
  await expect(page.getByRole("menuitemcheckbox")).toHaveCount(13);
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
    const more = button(page, "Các mục khác");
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
      // Từ cuối lên, riêng Số tiếng (phiếu P-F20, hàng 3) rồi Phiên bản (phiếu P-F69) ở lại sau cùng.
      const last = ["version", "words"];
      const order = [...last, ...all.filter((id) => !last.includes(id))];
      expect(visible).toContain("version");
      expect(visible).toEqual(
        all.filter((id) => order.slice(0, visible.length).includes(id)),
      );
      await expect(more).toHaveCount(visible.length < all.length ? 1 : 0);
      counts.push(visible.length);
    }
    // Rộng nhất thì đủ cả mười ba mục, ở mọi phông.
    expect(counts[0]).toBe(13);
    expect(counts.at(-1)).toBeLessThan(counts[0]);
    expect(counts).toEqual([...counts].sort((a, b) => b - a));
    // Mục cuối là Sao lưu gần nhất, vào ⋯ trước tiên và vẫn dùng được từ đó.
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
  await button(page, "Các mục khác").click();
  await expect(
    page.getByRole("menuitem", { name: /Sao lưu lỗi|Đã lưu/ }),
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
  const more = button(page, "Các mục khác");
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

// Soạn thảo và Thư viện thật trên bộ lệnh mẫu (phiếu P-E26).
test.describe("the real studio and library", () => {
  const SAMPLE_KEY = "lilikan.sample";
  const writing = (page) => page.getByRole("textbox", { name: "Vùng viết" });
  const heading = (page) => page.getByRole("heading", { level: 1 });
  const ipcOf = (page) => sampleIpc(page.evaluate.bind(page));
  // Sửa kho mẫu ngay trước khi app chạy: trang đang rời đi còn ghi đè kho của nó.
  const patchState = (page, patch) =>
    page.addInitScript(
      ({ key, patch }) => {
        const state = sessionStorage.getItem(key);
        if (state !== null)
          sessionStorage.setItem(
            key,
            JSON.stringify({ ...JSON.parse(state), ...patch }),
          );
      },
      { key: SAMPLE_KEY, patch },
    );
  // Kết quả dự phòng mà lõi trả khi điểm mất bản, mất Doc: trộn vào hai lượt đọc điểm đầu của lần mở kế.
  const loseResume = (page, patch) =>
    page.addInitScript((patch) => {
      const fault = { command: "edResumeGet", patch };
      globalThis.lilikanSample.faults.push(fault, fault);
    }, patch);
  const spacePoint = (page) =>
    page.evaluate(
      (key) => JSON.parse(sessionStorage.getItem(key)).space_point,
      SAMPLE_KEY,
    );
  const reopen = async (page, address = "/") => {
    await page.goto("about:blank");
    await page.goto(address);
  };
  const lost = (code) => ({ code, retry: false, detail: null, fields: null });
  // Bật, tắt một mục từ menu trên thanh.
  async function toggle(page, name) {
    await button(bar(page), "Mục trên thanh trạng thái").click();
    await page.getByRole("menuitemcheckbox", { name, exact: true }).click();
  }

  test.beforeEach(async ({ page }) => {
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.addInitScript(installSampleHook);
  });

  async function newChapter(page, title, words) {
    await button(page, "Chương mới").click();
    await expect(writing(page)).toBeFocused();
    await paperName(page).click();
    await page.keyboard.type(title);
    await page.keyboard.press("Enter");
    await expect(heading(page)).toHaveText(title);
    await writing(page).click();
    await page.keyboard.type(words);
    await expect(save(page)).toContainText("Đã lưu trên máy");
    await expect
      .poll(async () => (await spacePoint(page))?.target.doc_id ?? "")
      .not.toBe("");
  }
  async function newStory(page, address = "/") {
    await page.goto(address);
    await button(page, "+ Tạo Truyện").click();
  }

  test("reopening lands on the chapter without a notice, the card leads back to it", async ({
    page,
  }) => {
    await newStory(page);
    await newChapter(page, "Bến đợi", "Nước lên chậm.");
    await reopen(page);
    await expect(heading(page)).toHaveText("Bến đợi");
    await expect(writing(page)).toBeFocused();
    await expect(notice(page)).toHaveCount(0);
    await page
      .getByRole("navigation")
      .getByRole("link", { name: "Thư viện", exact: true })
      .click();
    await expect(line(page)).toHaveText(
      "Viết tiếp · Truyện chưa đặt tên · Chương 1 · Bến đợi",
    );
    await expect(line(page)).toHaveAttribute("title", /\nv1 · sửa /);
    await button(page, "Viết tiếp").click();
    await expect(heading(page)).toHaveText("Bến đợi");
    await expect(writing(page)).toBeFocused();
    await page.keyboard.type(" Tiếp.");
    await expect(writing(page)).toContainText("Nước lên chậm. Tiếp.");
  });

  for (const [name, outcome, sentence, buttons = 0] of [
    [
      "a lost version",
      {
        fallback: "main_version",
        lost_version_id: "gone",
        reason: lost("notfound.object"),
      },
      "Bản bạn viết lần trước không còn nên Lilikan mở bản chính",
    ],
    [
      "a lost version found through the main pane",
      {
        point_source: "main_pane",
        fallback: "main_version",
        lost_version_id: "gone",
        reason: lost("notfound.archived"),
      },
      "Bản bạn viết lần trước không còn nên Lilikan mở bản chính",
    ],
    [
      "an archived version",
      {
        fallback: "main_version",
        lost_version_id: "gone",
        reason: lost("notfound.archived"),
      },
      "Bản bạn viết lần trước đã vào Lưu trữ nên Lilikan mở bản chính",
    ],
    [
      "an archived chapter",
      {
        point_source: "main_pane",
        reason: lost("notfound.archived"),
        lost_archive_item: { kind: "chapter", id: "gone" },
      },
      "Bài bạn viết lần trước đã vào Lưu trữ nên Lilikan mở «Chương 1 · Bến đợi»",
      1,
    ],
    [
      "a chapter that is gone",
      { point_source: "main_pane", reason: lost("notfound.object") },
      "Bài bạn viết lần trước không còn nên Lilikan mở «Chương 1 · Bến đợi»",
    ],
  ]) {
    test(`reopening after ${name} says so`, async ({ page }) => {
      await newStory(page);
      await newChapter(page, "Bến đợi", "Nước lên chậm.");
      await loseResume(page, outcome);
      await reopen(page);
      await expect(notice(page)).toContainText(sentence);
      // Chỉ Chương đã vào Lưu trữ có hàng để mở tới (phiếu P-F20): không có nút chết.
      await expect(notice(page).getByRole("button")).toHaveCount(buttons);
      await expect(writing(page)).toBeEditable();
    });
  }

  test("nothing left to open stays in the library without a notice or a card", async ({
    page,
  }) => {
    await newStory(page);
    await newChapter(page, "Bến đợi", "Nước lên chậm.");
    await loseResume(page, {
      point: null,
      point_source: null,
      reason: lost("notfound.object"),
    });
    await reopen(page);
    await expect(heading(page)).toHaveText("Thư viện");
    await expect(page.getByRole("heading", { name: "Truyện" })).toBeVisible();
    await expect(notice(page)).toHaveCount(0);
    await expect(line(page)).toHaveCount(0);
  });

  test("a card that cannot be read offers a retry", async ({ page }) => {
    await newStory(page);
    await newChapter(page, "Bến đợi", "Nước lên chậm.");
    const reads = (await ipcOf(page).calls()).filter(
      ({ command }) => command === "edResumeGet",
    ).length;
    await ipcOf(page).fail("edResumeGet", reads + 1, "db.busy");
    await page
      .getByRole("navigation")
      .getByRole("link", { name: "Thư viện", exact: true })
      .click();
    await expect(line(page)).toContainText("Kho đang bận");
    await expect(button(page, "Viết tiếp")).toHaveCount(0);
    await button(line(page), "Thử lại").click();
    await expect(line(page)).toContainText("Bến đợi");
  });

  test("the bar counts the document and reports its save, retry included", async ({
    page,
  }) => {
    await newStory(page);
    await newChapter(page, "Bến đợi", "Nước lên chậm.");
    expect(await items(page)).toEqual(["words", "paragraph", "version"]);
    await expect(bar(page)).toContainText("3 tiếng");
    await expect(bar(page)).toContainText("Đoạn 1 / 1");
    await expect(bar(page)).toContainText("bản chính");
    // Một việc chỉ nói ở một nơi.
    await expect(page.locator(".bar .status")).toHaveCount(0);
    const saves = (await ipcOf(page).calls()).filter(
      ({ command }) => command === "edDocSave",
    ).length;
    await ipcOf(page).fail("edDocSave", undefined, "vault.read_only");
    await page.keyboard.press("Enter");
    await page.keyboard.type("Gió đổi.");
    await expect(save(page)).toContainText(SAVE_ERROR);
    await expect(bar(page)).toContainText("5 tiếng");
    await expect(bar(page)).toContainText("Đoạn 2 / 2");
    await button(save(page), "Thử lại").click();
    await expect(save(page)).toContainText("Đã lưu trên máy");
  });

  // Phiếu P-E70, hàng 1.
  test("P-E70 retrying from the bar returns the focus to the text", async ({
    page,
  }) => {
    await newStory(page);
    await newChapter(page, "Bến đợi", "Nước lên chậm.");
    await ipcOf(page).fail("edDocSave", undefined, "vault.read_only");
    await page.keyboard.type(" Gió");
    await expect(save(page)).toContainText(SAVE_ERROR);
    await button(save(page), "Thử lại").click();
    await expect(save(page)).toContainText("Đã lưu trên máy");
    await expect(writing(page)).toBeFocused();
    await page.keyboard.type(" đổi.");
    await expect(writing(page)).toHaveText("Nước lên chậm. Gió đổi.");
  });

  test("P-E70 a retry that ends late leaves the focus the author has chosen", async ({
    page,
  }) => {
    await newStory(page);
    await newChapter(page, "Bến đợi", "Nước lên chậm.");
    await ipcOf(page).fail("edDocSave", undefined, "vault.read_only");
    await page.keyboard.type(" Gió");
    await expect(save(page)).toContainText(SAVE_ERROR);
    const saves = (await ipcOf(page).calls()).filter(
      ({ command }) => command === "edDocSave",
    ).length;
    await ipcOf(page).hold("edDocSave", saves + 1);
    await button(save(page), "Thử lại").click();
    await expect.poll(async () => (await ipcOf(page).held()).length).toBe(1);
    // Tiptap trả focus ở khung hình kế: chờ xong rồi mới chọn chỗ khác.
    await expect(writing(page)).toBeFocused();
    const chosen = button(page, "Lệnh của tài liệu");
    await chosen.focus();
    await ipcOf(page).release("edDocSave", saves + 1);
    await expect(save(page)).toContainText("Đã lưu trên máy");
    await expect(chosen).toBeFocused();
  });

  // Phiếu P-E70, hàng 2.
  for (const [name, patch, sentence] of [
    [
      "no saved point",
      { point_source: "main_pane" },
      "Bản viết gần nhất · máy này chưa có điểm Viết tiếp",
    ],
    [
      "a saved point whose chapter is gone",
      { point_source: "main_pane", reason: lost("notfound.object") },
      "Bản viết gần nhất · chỗ viết lần trước không còn mở được",
    ],
    [
      "a saved point whose version is gone",
      { fallback: "main_version", reason: lost("notfound.object") },
      null,
    ],
  ]) {
    test(`P-E70 the card says where it leads after ${name}`, async ({
      page,
    }) => {
      await newStory(page);
      await newChapter(page, "Bến đợi", "Nước lên chậm.");
      await page.evaluate((patch) => {
        globalThis.lilikanSample.faults.push({ command: "edResumeGet", patch });
      }, patch);
      await page
        .getByRole("navigation")
        .getByRole("link", { name: "Thư viện", exact: true })
        .click();
      if (sentence === null)
        await expect(line(page)).toHaveAttribute("title", /\nv1 · sửa /);
      else await expect(line(page).getByText(sentence)).toBeVisible();
      await expect(line(page)).toContainText("Bến đợi");
    });
  }

  // Phiếu P-E70, hàng 3.
  test("P-E70 the card names an untitled draft by its first line", async ({
    page,
  }) => {
    await page.goto("/");
    await page
      .getByRole("button", { name: /Tạo nháp$/ })
      .first()
      .click();
    await expect(writing(page)).toBeFocused();
    await page.keyboard.type("Mưa tạnh rồi.");
    await page.keyboard.press("Enter");
    await page.keyboard.type("Dòng hai.");
    await expect(save(page)).toContainText("Đã lưu trên máy");
    await expect
      .poll(async () => (await spacePoint(page))?.target.doc_id ?? "")
      .not.toBe("");
    const recent = () =>
      page.evaluate(
        (key) => JSON.parse(sessionStorage.getItem(key)).recent,
        SAMPLE_KEY,
      );
    const before = await recent();
    await page
      .getByRole("navigation")
      .getByRole("link", { name: "Thư viện", exact: true })
      .click();
    await expect(line(page)).toHaveText("Viết tiếp · Bản thảo «Mưa tạnh rồi.»");
    // Đọc cho thẻ không tính là một lần mở.
    expect(await recent()).toEqual(before);
  });

  // Phiếu P-E70, hàng 4: hồi quy, mã cũ đã đúng.
  test("P-E70 the bar follows the side frame while it is the one edited", async ({
    page,
  }) => {
    await newStory(page);
    await newChapter(page, "Một", "Chữ của Một.");
    await page.getByRole("link", { name: /^(← |Về )/ }).click();
    await newChapter(page, "Hai", "Chữ của Hai đây.");
    await page.getByRole("button", { name: /^Bố cục của tab/ }).click();
    await page
      .getByRole("menuitemradio", { name: "Hai cột", exact: true })
      .click();
    await page
      .locator("[data-panel]:not([inert]) .openers button", { hasText: "Một" })
      .first()
      .click();
    await expect(
      page.locator('.ProseMirror[contenteditable="false"]'),
    ).toHaveText("Chữ của Một.");
    await expect(bar(page)).toContainText("4 tiếng");
    await button(page, "Sửa ở đây").click();
    const editing = page.locator('.ProseMirror[contenteditable="true"]');
    await expect(editing).toHaveText("Chữ của Một.");
    await expect(heading(page)).toHaveText("Hai");
    await expect(bar(page)).toContainText("3 tiếng");
    await ipcOf(page).fail("edDocSave", undefined, "vault.read_only");
    await editing.click();
    await page.keyboard.press("Control+End");
    await page.keyboard.type(" Thêm.");
    await expect(save(page)).toContainText(SAVE_ERROR);
    await expect(bar(page)).toContainText("4 tiếng");
    await button(save(page), "Thử lại").click();
    await expect(save(page)).toContainText("Đã lưu trên máy");
    await expect(editing).toBeFocused();
  });

  test("a failed save stays on the bar while another document has the focus", async ({
    page,
  }) => {
    await newStory(page);
    await newChapter(page, "Một", "Chữ của Một.");
    await page.getByRole("link", { name: /^(← |Về )/ }).click();
    await newChapter(page, "Hai", "Chữ của Hai.");
    await page.getByRole("button", { name: /^Bố cục của tab/ }).click();
    await page
      .getByRole("menuitemradio", { name: "Hai cột", exact: true })
      .click();
    await page
      .locator("[data-panel]:not([inert]) .openers button", { hasText: "Một" })
      .first()
      .click();
    const side = page.locator('.ProseMirror[contenteditable="false"]');
    await expect(side).toHaveText("Chữ của Một.");
    const editing = page.locator('.ProseMirror[contenteditable="true"]');
    await expect(editing).toHaveCount(1);
    await ipcOf(page).fail("edDocSave", undefined, "vault.read_only");
    await editing.click();
    await page.keyboard.press("Control+End");
    await page.keyboard.type(" Chưa lưu.");
    await expect(save(page)).toContainText(SAVE_ERROR);
    await expect(bar(page)).toContainText("5 tiếng");
    await side.click();
    await expect(save(page)).toContainText(SAVE_ERROR);
    await expect(bar(page)).toContainText("5 tiếng");
    await expect(page.locator('[data-status-item="edit_right"]')).toContainText(
      "Quyền sửa: Hai",
    );
    await expect(button(save(page), "Thử lại")).toBeEnabled();
  });

  test("ten items toggle from Settings and the bar, and survive a restart", async ({
    page,
  }) => {
    await newStory(page);
    await newChapter(page, "Bến đợi", "Nước lên chậm.");
    await button(bar(page), "Mục trên thanh trạng thái").click();
    const names = await page.getByRole("menuitemcheckbox").allInnerTexts();
    expect(names).toHaveLength(10);
    for (const name of ["Ngôn ngữ tài liệu", "Số Ý tưởng", "Thời gian phiên"])
      expect(names.join("|")).not.toContain(name);
    await page.keyboard.press("Escape");
    await toggle(page, "Số ký tự");
    await toggle(page, "Độ dài Chương dự kiến");
    await expect(bar(page)).toContainText("14 ký tự");
    await toggle(page, "Vị trí đoạn");
    await page.keyboard.press("Control+,");
    const row = page.locator('[data-setting="status_items"]');
    await expect(row.getByRole("checkbox")).toHaveCount(10);
    await expect(row.getByLabel("Số ký tự")).toBeChecked();
    await expect(row.getByLabel("Vị trí đoạn")).not.toBeChecked();
    await row.getByLabel("Số tiếng").click();
    const writes = (await ipcOf(page).calls()).filter(
      ({ command, req }) =>
        command === "cfgLocalSet" && req.key === "ui.status_items",
    );
    // Mã chưa có số liệu vẫn còn sau khi ghi lại.
    expect(writes.at(-1).req.value.split(",").sort()).toEqual(
      [
        "chapter_goal",
        "chars",
        "edit_right",
        "language",
        "main_version",
        "review_queue",
        "version",
      ].sort(),
    );
    await reopen(page);
    await expect(writing(page)).toBeVisible();
    await expect
      .poll(() => items(page))
      .toEqual(["chars", "version", "chapter_goal"]);
  });

  test("chapter length and today's goal are two numbers, the goal follows the story", async ({
    page,
  }) => {
    await newStory(page);
    await newChapter(page, "Bến đợi", "Nước lên chậm.");
    const story = (await ipcOf(page).calls()).find(
      ({ command }) => command === "libChapterCreate",
    ).req.story_id;
    const goal = (goal_id, scope, target) => ({
      goal_id,
      scope,
      target,
      measure: "words",
      period: "day",
      state: "active",
      waiting: null,
      pinned: true,
      created_utc_ms: 0,
    });
    await toggle(page, "Độ dài Chương dự kiến");
    await toggle(page, "Mục tiêu hôm nay");
    await expect(bar(page)).toContainText("0 % độ dài dự kiến");
    // Chưa có mục tiêu nào.
    await expect(page.locator('[data-status-item="today_goal"]')).toHaveCount(
      0,
    );
    await patchState(page, {
      goals: [goal("other", { story: "another" }, 300)],
    });
    await reopen(page);
    await expect(bar(page)).toContainText("0 % độ dài dự kiến");
    await expect(page.locator('[data-status-item="today_goal"]')).toHaveCount(
      0,
    );
    await patchState(page, {
      goals: [goal("all", "all", 500), goal("own", { story }, 800)],
    });
    await reopen(page);
    await expect(bar(page)).toContainText("0 / 800 tiếng");
    await page
      .getByRole("navigation")
      .getByRole("link", { name: "Thư viện", exact: true })
      .click();
    await button(page, "+ Tạo Truyện").click();
    await newChapter(page, "Khác", "Một hai.");
    await expect(bar(page)).toContainText("0 / 500 tiếng");
  });

  // Nghiệm thu P-F51 ca 4, 8b: mục tiêu tuần đã ghim lên thanh; thanh hỏi `jour.goal` ở Thư viện như lõi.
  test("a pinned weekly goal shows this week's count, asked at the library", async ({
    page,
  }) => {
    await newStory(page);
    await newChapter(page, "Bến đợi", "Nước lên chậm.");
    await toggle(page, "Mục tiêu hôm nay");
    await patchState(page, {
      goals: [
        {
          goal_id: "week",
          scope: "all",
          target: 3000,
          measure: "words",
          period: "week",
          state: "active",
          waiting: null,
          pinned: true,
          created_utc_ms: 0,
        },
      ],
    });
    await reopen(page);
    await expect(bar(page)).toContainText("0 / 3.000 tiếng tuần này");
    const asked = (await ipcOf(page).calls()).filter(
      ({ command }) => command === "cfgScopeGet",
    );
    expect(asked.map(({ req }) => req.target.kind)).toContain("library");
  });

  test("lost replies end in the error, not in an endless saving state", async ({
    page,
  }) => {
    await newStory(page);
    await newChapter(page, "Bến đợi", "Nước lên chậm.");
    await freezePageClock(page);
    for (let sent = 0; sent <= PARAMS.luu.gui_lai_toi_da; sent += 1)
      await ipcOf(page).hold("edDocSave");
    await page.keyboard.type(" Gió.");
    await page.clock.runFor(SAVE_WAIT + 100);
    await expect(save(page)).toContainText("Đang lưu…");
    for (let sent = 0; sent <= PARAMS.luu.gui_lai_toi_da; sent += 1)
      await page.clock.runFor(PARAMS.luu.cho_ket_qua_toi_da + 100);
    await expect(save(page)).toContainText(
      /Phần gõ từ \d\d:\d\d đến giờ chưa lưu được\. Lilikan đang thử lại\./,
    );
    await button(save(page), "Thử lại").click();
    await expect(save(page)).toContainText("Đã lưu trên máy");
    const saves = (await ipcOf(page).calls())
      .filter(({ command }) => command === "edDocSave")
      .slice(-2);
    // Lượt bấm tay gửi lại đúng lượt mất phản hồi.
    expect(saves[1].req.op_id).toBe(saves[0].req.op_id);
  });

  test("the review item counts this story and opens its queue", async ({
    page,
  }) => {
    await newStory(page);
    await newChapter(page, "Bến đợi", "Nước lên chậm.");
    await page.addInitScript(() => {
      const fault = {
        command: "libReviewList",
        patch: {
          items: [],
          next: null,
          counts: [{ item_kind: "rule_hit", count: 3 }],
        },
      };
      globalThis.lilikanSample.faults.push(...Array(6).fill(fault));
    });
    await reopen(page);
    await button(bar(page), "Cần xử lý 3").click();
    await expect(page).toHaveURL(/#\/story\/[^/?]+\?tab=review-queue$/);
    await expect(
      page.getByRole("tab", { name: "Cần xử lý", exact: true }),
    ).toHaveAttribute("aria-selected", "true");
  });

  test("turning the journey tool off leaves only the chapter length", async ({
    page,
  }) => {
    await newStory(page);
    await newChapter(page, "Bến đợi", "Nước lên chậm.");
    await toggle(page, "Độ dài Chương dự kiến");
    await toggle(page, "Mục tiêu hôm nay");
    await patchState(page, {
      goals: [
        {
          goal_id: "all",
          scope: "all",
          target: 500,
          measure: "words",
          period: "day",
          state: "active",
          waiting: null,
          pinned: true,
          created_utc_ms: 0,
        },
      ],
    });
    await reopen(page);
    await expect(bar(page)).toContainText("0 / 500 tiếng");
    await page.addInitScript(() => {
      const fault = {
        command: "cfgScopeGet",
        patch: { features: { "jour.goal": { value: false } } },
      };
      globalThis.lilikanSample.faults.push(...Array(9).fill(fault));
    });
    await reopen(page);
    await expect(bar(page)).toContainText("0 % độ dài dự kiến");
    await expect
      .poll(async () =>
        (await ipcOf(page).calls()).some(
          ({ command, done }) => command === "cfgScopeGet" && done,
        ),
      )
      .toBe(true);
    await expect(page.locator('[data-status-item="today_goal"]')).toHaveCount(
      0,
    );
  });

  test("every item turned off in Settings empties the bar, turned on fills it", async ({
    page,
  }) => {
    // Thư mục kho mẫu có sẵn gói; kho ở nơi đồng bộ thì chưa có nơi lưu nào, giữ đúng «chưa sao lưu» (P-E75).
    const unsaved = "/?backup-vault=synced";
    await newStory(page, unsaved);
    await newChapter(page, "Bến đợi", "Nước lên chậm.");
    const checks = page
      .locator('[data-setting="status_items"]')
      .getByRole("checkbox");
    const setAll = async (on) => {
      await page.keyboard.press("Control+,");
      await expect(checks).toHaveCount(10);
      for (const check of await checks.all()) await check.setChecked(on);
      await page.goBack();
      await expect(writing(page)).toBeVisible();
    };
    await setAll(false);
    await expect(save(page)).toBeVisible();
    await expect.poll(() => items(page)).toEqual([]);
    await setAll(true);
    // Năm mục còn lại chưa có gì để nói: một khung, một tab, không việc, không mục tiêu, chưa sao lưu.
    const full = ["words", "chars", "paragraph", "version", "chapter_goal"];
    await expect.poll(() => items(page)).toEqual(full);
    await reopen(page, unsaved);
    await expect.poll(() => items(page)).toEqual(full);
  });

  test("a read-only vault still counts and locks the choices", async ({
    page,
  }) => {
    await newStory(page);
    await newChapter(page, "Bến đợi", "Nước lên chậm.");
    await page.goto("about:blank");
    await page.goto("/?vault=read-only");
    await expect(bar(page)).toContainText("3 tiếng");
    await button(bar(page), "Mục trên thanh trạng thái").click();
    await expect(
      page.getByRole("menuitemcheckbox", { name: "Số tiếng" }),
    ).toBeDisabled();
  });

  for (const width of [1440, 1100])
    test(
      `the bar sits under the frames at ${width} px, nothing overflows`,
      { tag: width === 1100 ? [] : "@lap" },
      async ({ page }) => {
        await page.setViewportSize({ width, height: 900 });
        await newStory(page);
        await newChapter(page, "Bến đợi", "Nước lên chậm.");
        const box = await bar(page).boundingBox();
        const frames = await page.locator("[data-frame]").first().boundingBox();
        expect(Math.round(box.height)).toBe(34);
        expect(box.y + box.height).toBeLessThanOrEqual(900);
        expect(frames.y + frames.height).toBeLessThanOrEqual(box.y + 0.5);
        expect(await pageWidth(page)).toBe(width);
      },
    );
});
