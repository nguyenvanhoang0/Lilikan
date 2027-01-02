// nhóm: resume, archive
// Mở lại app: dải báo tự hết, chỗ đang viết đã vào Lưu trữ, và thanh trạng thái khi tên dài (phiếu P-F20, Bảng ca).
import { expect, test } from "@playwright/test";
import { paperName } from "./support/paper-name.js";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

const SAMPLE_KEY = "lilikan.sample";
// 63 chữ cái, tên dài nhất phiếu đòi thử.
const LONG =
  "Đêm nước rong cuối mùa gió chướng ở bến đò cũ dưới chân cầu Kênh Ngang, Hạnh canh";
const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const writing = (page) => page.getByRole("textbox", { name: "Vùng viết" });
const heading = (page) => page.getByRole("heading", { level: 1 });
// Chỗ viết tiếp ở đầu trang Thư viện (P-E73).
const line = (page) => page.locator("[data-resume-line]");
const notice = (page) => page.locator("[data-resume-notice]");
const bar = (page) => page.locator("[data-status-bar]");
const save = (page) => page.locator("[data-status-save]");
const item = (page, id) => page.locator(`[data-status-item="${id}"]`);
const more = (page) => button(bar(page), "Các mục khác");
const marked = (page) => page.locator("[data-highlighted]");
const ipcOf = (page) => sampleIpc(page.evaluate.bind(page));
const lost = (code) => ({ code, retry: false, detail: null, fields: null });
const stateOf = (page) =>
  page.evaluate((key) => JSON.parse(sessionStorage.getItem(key)), SAMPLE_KEY);
const library = (page) =>
  page
    .getByRole("navigation")
    .getByRole("link", { name: "Thư viện", exact: true });
const visibleItems = (page) =>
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

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.addInitScript(installSampleHook);
});

async function newStory(page) {
  await page.goto("/");
  await button(page, "+ Tạo Truyện").click();
}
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
    .poll(async () => (await stateOf(page)).space_point?.target.doc_id ?? "")
    .not.toBe("");
}
async function reopen(page, address = "/") {
  await page.goto("about:blank");
  await page.goto(address);
}
// Bản trả của lõi khi điểm mất chỗ: trộn vào hai lượt đọc điểm đầu của lần mở kế.
const loseResume = (page, patch) =>
  page.addInitScript((patch) => {
    const fault = { command: "edResumeGet", patch };
    globalThis.lilikanSample.faults.push(fault, fault);
  }, patch);
// Đặt hàng của Lưu trữ ngay trước khi app chạy.
const putArchive = (page, rows) =>
  page.addInitScript(
    ({ key, rows }) => {
      const state = sessionStorage.getItem(key);
      if (state === null) return;
      const next = JSON.parse(state);
      next.archive = { rows, restored: {} };
      sessionStorage.setItem(key, JSON.stringify(next));
    },
    { key: SAMPLE_KEY, rows },
  );
const row = (id, item_kind, title, archived_utc_ms, number = null) => ({
  number,
  object_id: id,
  item_kind,
  title,
  scope_id: "a",
  story_id: "a",
  story_title: "Mùa gió chướng",
  archived_utc_ms,
  root_id: id,
  volume: null,
  attached: null,
});
const NOW = Date.UTC(2026, 11, 20, 5);
// Chương cần tìm nằm sau 30 bản thảo: trang thứ hai của Lưu trữ.
const secondPage = (id) => [
  ...Array.from({ length: 30 }, (_, index) =>
    row(`d${index}`, "doc", `Nháp ${index}`, NOW - index),
  ),
  row(id, "chapter", "Bến đợi", NOW - 100, 12),
];

test("P-F20 row 1: the notice goes away with the first save and stays away across tabs", async ({
  page,
}) => {
  await newStory(page);
  await newChapter(page, "Bến đợi", "Nước lên chậm.");
  await loseResume(page, { fallback: "nearest_paragraph" });
  await reopen(page);
  await expect(notice(page)).toContainText("đoạn gần nhất còn lại");
  // Chỉ đọc, đổi tab qua lại: dải còn nguyên.
  const tabs = page
    .getByRole("tablist", { name: "Tab soạn thảo" })
    .getByRole("tab");
  await page.keyboard.press("Control+t");
  await expect(tabs).toHaveCount(2);
  await tabs.first().click();
  await expect(notice(page)).toBeVisible();
  await writing(page).click();
  await page.keyboard.type(" Gió đổi.");
  await expect(save(page)).toContainText("Đã lưu trên máy ·");
  await expect(notice(page)).toHaveCount(0);
  await tabs.nth(1).click();
  await expect(writing(page)).toHaveCount(0);
  await tabs.first().click();
  await expect(writing(page)).toBeVisible();
  await expect(notice(page)).toHaveCount(0);
});

test("P-F20 row 1: saving another document leaves the notice alone", async ({
  page,
}) => {
  await newStory(page);
  await newChapter(page, "Một", "Chữ của Một.");
  await page.getByRole("link", { name: /^(← |Về )/ }).click();
  await newChapter(page, "Hai", "Chữ của Hai.");
  await loseResume(page, { fallback: "nearest_paragraph" });
  await reopen(page);
  await expect(notice(page)).toBeVisible();
  await besideFirst(page, "Một");
  await button(page, "Sửa ở đây").click();
  const editing = page.locator('.ProseMirror[contenteditable="true"]');
  await expect(editing).toHaveText("Chữ của Một.");
  await editing.click();
  await page.keyboard.type("Thêm. ");
  await expect(save(page)).toContainText("Đã lưu trên máy ·");
  await expect(notice(page)).toBeVisible();
});

async function besideFirst(page, title) {
  await page.getByRole("button", { name: /^Bố cục của tab/ }).click();
  await page
    .getByRole("menuitemradio", { name: "Hai cột", exact: true })
    .click();
  await page
    .locator("[data-panel]:not([inert]) .openers button", { hasText: title })
    .first()
    .click();
  await expect(page.locator(".ProseMirror")).toHaveCount(2);
}

for (const width of [1100, 1440])
  test(
    `P-F20 row 3: a long name is cut at ${width} px and the words stay`,
    { tag: width === 1100 ? [] : "@lap" },
    async ({ page }) => {
      await newStory(page);
      await newChapter(page, "Một", "Chữ của Một.");
      await page.getByRole("link", { name: /^(← |Về )/ }).click();
      await newChapter(page, LONG, "Chữ của Hai.");
      await besideFirst(page, "Một");
      await page.keyboard.press("Control+t");
      await page
        .getByRole("tablist", { name: "Tab soạn thảo" })
        .getByRole("tab")
        .first()
        .click();
      await page.setViewportSize({ width, height: 900 });
      await expect
        .poll(() => visibleItems(page))
        .toEqual(
          expect.arrayContaining(["edit_right", "main_version", "words"]),
        );
      const right = item(page, "edit_right").locator("[title]");
      // Tab mang tên của chính tài liệu: tên chỉ ghi một lần, chú giải đủ tên.
      await expect(right).toHaveText(`✎ Quyền sửa: ${LONG}`);
      await expect(right).toHaveAttribute(
        "title",
        `Khung đang giữ quyền sửa: ${LONG}`,
      );
      await expect(
        item(page, "main_version").locator("[title]"),
      ).toHaveAttribute("title", `Tab có khung Chính: ${LONG}`);
      // Không mục nào tràn thanh hay đè nhau.
      const boxes = await page
        .locator("[data-status-item]")
        .evaluateAll((nodes) =>
          nodes
            .filter(
              (node) =>
                node.ownerDocument.defaultView.getComputedStyle(node)
                  .visibility === "visible",
            )
            .map((node) => node.getBoundingClientRect())
            .map(({ left, right }) => ({ left, right })),
        );
      const outer = await bar(page).boundingBox();
      expect(boxes.at(-1).right).toBeLessThanOrEqual(outer.x + outer.width);
      boxes
        .slice(1)
        .forEach(({ left }, index) =>
          expect(left).toBeGreaterThanOrEqual(boxes[index].right - 0.5),
        );
      for (const id of ["edit_right", "main_version"])
        expect(
          (await item(page, id).boundingBox()).width,
        ).toBeGreaterThanOrEqual(159.5);
    },
  );

test("P-F20 row 3: names shrink to 160 px, then items fold from the end, words and the version last", async ({
  page,
}) => {
  await page.goto(`/#/p/status-bar?name=${encodeURIComponent(LONG)}`);
  const host = page.locator("[data-status-host]");
  await expect(host).toBeVisible();
  const at = async (width) => {
    await host.evaluate(
      (node, value) => (node.style.inlineSize = `${value}px`),
      width,
    );
    // Chờ bộ theo dõi cỡ chạy xong hai khung hình.
    await page.evaluate(
      () =>
        new Promise((done) =>
          requestAnimationFrame(() => requestAnimationFrame(done)),
        ),
    );
    return visibleItems(page);
  };
  const seen = [];
  const names = [];
  for (let width = 2400; width >= 200; width -= 40) {
    seen.push(await at(width));
    const box = await item(page, "edit_right").boundingBox();
    if (seen.at(-1).includes("edit_right")) names.push(box.width);
  }
  const all = seen[0];
  expect(all.slice(0, 3)).toEqual(["edit_right", "main_version", "words"]);
  // Mục chỉ gấp khi tên đã co hết cỡ.
  const cut = seen.findIndex((shown) => shown.length < all.length);
  expect(names[0]).toBeGreaterThan(400);
  expect(names[cut - 1]).toBeLessThan(names[0]);
  expect(Math.min(...names)).toBeGreaterThanOrEqual(159.5);
  // Từ cuối lên, riêng Số tiếng rồi Phiên bản (phiếu P-F69) sau cùng.
  const last = ["version", "words"];
  const order = [...last, ...all.filter((id) => !last.includes(id))];
  for (const shown of seen)
    expect(shown).toEqual(
      all.filter((id) => order.slice(0, shown.length).includes(id)),
    );
  for (const kept of ["words,version", "version"])
    expect(seen.map((shown) => shown.join())).toContain(kept);
  // Nới lại thì về đúng như trước.
  expect(await at(2400)).toEqual(all);
});

test("P-F20 row 4: an item with nothing to do is dim in the overflow menu", async ({
  page,
}) => {
  await newStory(page);
  await newChapter(page, LONG, "Nước lên chậm.");
  // Chỉ còn mục không có việc để làm: Số ký tự và Vị trí đoạn.
  for (const name of ["Số tiếng", "Phiên bản", "Số ký tự"]) {
    await button(bar(page), "Mục trên thanh trạng thái").click();
    await page.getByRole("menuitemcheckbox", { name, exact: true }).click();
  }
  await expect.poll(() => visibleItems(page)).toEqual(["chars", "paragraph"]);
  await bar(page).evaluate((node) => (node.style.inlineSize = "290px"));
  await more(page).click();
  const dim = page.getByRole("menuitem", { name: "Đoạn 1 / 1" });
  await expect(dim).toBeVisible();
  await expect(dim).toBeDisabled();
  await page.keyboard.press("Enter");
  await expect(page.getByRole("menu")).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(page.getByRole("menu")).toHaveCount(0);
  await expect(more(page)).toBeFocused();
});

test("P-F20 row 5: fine, waiting and failed marks differ in shape", async ({
  page,
}) => {
  const mark = (scope) =>
    scope
      .locator("i")
      .first()
      .evaluate((node) => {
        const style = node.ownerDocument.defaultView.getComputedStyle(node);
        return {
          round: style.borderTopLeftRadius !== "0px",
          filled: style.backgroundColor !== "rgba(0, 0, 0, 0)",
        };
      });
  const weight = (scope) =>
    scope.evaluate((node) =>
      Number(node.ownerDocument.defaultView.getComputedStyle(node).fontWeight),
    );
  await page.goto("/#/p/status-bar");
  await expect(save(page)).toContainText("Đã lưu trên máy");
  expect(await mark(save(page))).toEqual({ round: true, filled: true });
  for (const state of ["editing", "saving"]) {
    await page.goto(`/#/p/status-bar?save=${state}`);
    await expect(save(page)).not.toContainText("Đã lưu");
    expect(await mark(save(page))).toEqual({ round: true, filled: false });
  }
  await page.goto("/#/p/status-bar?save=error&backup=error");
  await expect(save(page)).toContainText("Chưa lưu được");
  const failed = { round: false, filled: true };
  expect(await mark(save(page))).toEqual(failed);
  expect(await weight(save(page).getByRole("alert"))).toBeGreaterThan(500);
  const backup = page.locator("[data-status-backup-error]");
  expect(await mark(backup)).toEqual(failed);
  expect(await weight(button(backup, "Sao lưu lỗi"))).toBeGreaterThan(500);
});

test.describe("P-F20 row 6: retrying the card", () => {
  async function failCard(page) {
    await newStory(page);
    await newChapter(page, "Bến đợi", "Nước lên chậm.");
    const reads = (await ipcOf(page).calls()).filter(
      ({ command }) => command === "edResumeGet",
    ).length;
    await ipcOf(page).fail("edResumeGet", reads + 1, "db.busy");
    await library(page).click();
    await expect(button(page, "Thử lại")).toBeVisible();
    return reads + 1;
  }

  test("moves the focus to «Viết tiếp»", async ({ page }) => {
    await failCard(page);
    await button(page, "Thử lại").press("Enter");
    await expect(button(page, "Viết tiếp")).toBeFocused();
  });

  test("moves the focus to the way to the archive", async ({ page }) => {
    await failCard(page);
    await page.evaluate(() => {
      const patch = {
        point: null,
        point_source: null,
        lost_archive_item: { kind: "chapter", id: "ch12" },
      };
      globalThis.lilikanSample.faults.push({ command: "edResumeGet", patch });
    });
    await button(page, "Thử lại").press("Enter");
    await expect(button(line(page), "Xem trong Lưu trữ")).toBeFocused();
  });

  test("moves the focus to the title when the point is gone", async ({
    page,
  }) => {
    await failCard(page);
    await page.evaluate(() => {
      const patch = { point: null, point_source: null };
      globalThis.lilikanSample.faults.push({ command: "edResumeGet", patch });
    });
    await button(page, "Thử lại").press("Enter");
    await expect(heading(page)).toHaveText("Thư viện");
    await expect(heading(page)).toBeFocused();
    await expect(line(page)).toHaveCount(0);
  });

  test("leaves the focus the author has moved elsewhere", async ({ page }) => {
    const failed = await failCard(page);
    await ipcOf(page).hold("edResumeGet", failed + 1);
    await button(page, "Thử lại").press("Enter");
    await expect.poll(async () => (await ipcOf(page).held()).length).toBe(1);
    await library(page).focus();
    await ipcOf(page).release("edResumeGet", failed + 1);
    await expect(line(page)).toContainText("Bến đợi");
    await expect(library(page)).toBeFocused();
  });
});

for (const readOnly of [false, true])
  test(`P-F20 case ${readOnly ? 12 : 8}: the notice opens the archive at the chapter, on its second page`, async ({
    page,
  }) => {
    await newStory(page);
    await newChapter(page, "Bến đợi", "Nước lên chậm.");
    await loseResume(page, {
      point_source: "main_pane",
      reason: lost("notfound.archived"),
      lost_archive_item: { kind: "chapter", id: "ch12" },
    });
    await putArchive(page, secondPage("ch12"));
    await reopen(page, readOnly ? "/?vault=read-only" : "/");
    await expect(notice(page)).toContainText("đã vào Lưu trữ nên Lilikan mở");
    await button(notice(page), "Xem trong Lưu trữ").press("Enter");
    await expect(marked(page)).toHaveCount(1);
    await expect(marked(page)).toContainText("Chương 12 · Bến đợi");
    await expect(marked(page)).toBeInViewport({ ratio: 1 });
    await expect(page.getByText("trang 2 / 2")).toBeVisible();
    if (readOnly)
      await expect(marked(page).getByRole("button").first()).toBeDisabled();
  });

test("P-F20 case 8b, 9, 11: the only chapter was archived, the library says so and leads to it", async ({
  page,
}) => {
  await newStory(page);
  await newChapter(page, "Bến đợi", "Nước lên chậm.");
  await page.getByRole("link", { name: /^(← |Về )/ }).click();
  await page.locator("[data-more] button").click();
  await page.getByRole("menuitem", { name: "Lưu trữ", exact: true }).click();
  await expect(page.locator("[data-toast]")).toContainText("Đã lưu trữ");
  await reopen(page);
  await expect(heading(page)).toHaveText("Thư viện");
  await expect(line(page)).toContainText("Chương 1 · Bến đợi đã vào Lưu trữ");
  await expect(line(page).getByRole("button")).toHaveCount(1);
  await button(line(page), "Xem trong Lưu trữ").click();
  await expect(marked(page)).toContainText("Chương 1 · Bến đợi");
  await expect(marked(page)).toBeInViewport({ ratio: 1 });
});

test("P-F20 case 8b: the row cannot be read, the way to the archive stays", async ({
  page,
}) => {
  await newStory(page);
  await newChapter(page, "Bến đợi", "Nước lên chậm.");
  await loseResume(page, {
    point: null,
    point_source: null,
    reason: lost("notfound.archived"),
    lost_archive_item: { kind: "chapter", id: "ch12" },
  });
  await page.addInitScript(() =>
    globalThis.lilikanSample.faults.push({
      command: "vaultArchiveList",
      code: "db.busy",
    }),
  );
  await reopen(page);
  await expect(line(page)).toContainText("Chỗ viết lần trước đã vào Lưu trữ");
  await button(line(page), "Xem trong Lưu trữ").click();
  // Ca 11: mục đã rời Lưu trữ trước khi bấm; trang không biết nó đi đâu (phiếu P-F97, ca 5).
  await expect(page.locator("[data-toast]")).toContainText(
    "Mục này không còn trong Lưu trữ.",
  );
});
