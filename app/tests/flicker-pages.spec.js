// nhóm: ideas, library, settings, structure, wiki-browse
import { expect, test } from "@playwright/test";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";
import {
  changes,
  holdLoadingDelay,
  installLatency,
  pageLook,
  setLatency,
  startFrames,
  stopFrames,
} from "./support/frames.js";

// Mở màn nào cũng hiện một nhịp (phiếu P-E79, Phần 2). Số ca theo Bảng ca của Phần 2; ca 2 và phần Timeline của ca 5
// nằm ở `flicker.spec.js`, phần Wiki của ca 7 ở `wiki-live.spec.js`.
const STORY = "00000000-0000-0000-0000-000000000010";
const CONTEXT = "00000000-0000-0000-0000-000000000011";
const DOC = "00000000-0000-0000-0000-000000000014";
const STORY_HASH = `#/story/${STORY}`;
const STUDIO_HASH = `#/studio/${CONTEXT}/${DOC}`;

const ipc = (page) => sampleIpc((run, arg) => page.evaluate(run, arg));
const go = (page, hash) =>
  page.evaluate((next) => (globalThis.location.hash = next), hash);
// Nhãn tab của Thư viện kèm số hàng (phiếu P-E73).
const tab = (page, name) =>
  page.getByRole("tab", {
    name: typeof name === "string" ? new RegExp(`^${name}( \\d+)?$`) : name,
  });
const button = (page, name) => page.getByRole("button", { name, exact: true });
const cards = (page) => page.locator("[data-story-id]");
const callsOf = async (page, name) =>
  (await ipc(page).calls()).filter(
    ({ command, done }) => command === name && done,
  ).length;

async function openLibrary(page, query = "") {
  await installLatency(page, 0);
  await page.goto(`/${query}#/`);
  await expect(cards(page).first()).toBeVisible();
}

// Số lần đổi hình sau khi màn cũ rời, không tính nhịp thay màn.
async function changesAfter(page, act, settled) {
  await page.waitForTimeout(150);
  await startFrames(page, pageLook);
  await act();
  await settled();
  await page.waitForTimeout(350);
  return changes(await stopFrames(page)).length - 2;
}

// Kệ có 12 Truyện có bìa, và máy có chỗ đang viết để dòng Viết tiếp hiện.
async function openFullLibrary(page) {
  await openLibrary(page, "?images=12");
  await go(page, STUDIO_HASH);
  const editor = page.locator("[data-frame] .ProseMirror").first();
  await editor.click();
  await page.keyboard.type("a");
  await expect
    .poll(() =>
      page.evaluate(
        () =>
          JSON.parse(
            globalThis.sessionStorage.getItem("lilikan.sample") ?? "{}",
          ).space_point ?? null,
      ),
    )
    .not.toBeNull();
  await go(page, "#/");
  await expect(cards(page).first()).toBeVisible();
  await page.evaluate(() => {
    const key = "lilikan.sample";
    const state = JSON.parse(globalThis.sessionStorage.getItem(key));
    state.stories.slice(0, 12).forEach(({ story }, index) => {
      story.cover_asset_id = `00000000-0000-4000-8000-${String(index + 1).padStart(12, "0")}`;
    });
    globalThis.sessionStorage.setItem(key, JSON.stringify(state));
  });
  await page.reload();
  await expect(cards(page).locator("img").first()).toBeVisible();
  await expect(page.locator("[data-resume-line]")).toBeVisible();
}

test("P-E79 part 2 case 1: from the Studio back to a full Library", async ({
  page,
}) => {
  await openFullLibrary(page);
  await go(page, STUDIO_HASH);
  await expect(page.locator("[data-frame] .ProseMirror").first()).toBeVisible();
  await setLatency(page, 25);
  await page.waitForTimeout(200);
  await startFrames(page, () => {
    const { document, innerHeight } = globalThis;
    const cards = [...document.querySelectorAll("[data-story-id]")].filter(
      (card) => card.getBoundingClientRect().top < innerHeight,
    );
    if (cards.length === 0) return null;
    return {
      resume: document.querySelector("[data-resume-line]") !== null,
      bare: cards.filter(
        (card) =>
          card.querySelector(".cover") &&
          ![...card.querySelectorAll("img")].some(
            (image) => image.complete && image.naturalWidth > 0,
          ),
      ).length,
      height: document.querySelector(".library").offsetHeight,
    };
  });
  const reads = await callsOf(page, "libShelfList");
  await go(page, "#/");
  await expect.poll(() => callsOf(page, "libShelfList")).toBe(reads + 1);
  await page.waitForTimeout(350);
  const steps = changes(await stopFrames(page)).filter((step) => step !== null);
  // Thẻ, bìa và chiều cao đúng ngay từ khung hình đầu có Kệ. Truyện thứ 13 trở đi vốn không có bìa.
  expect(steps).toHaveLength(1);
  expect(steps[0].resume).toBe(true);
  expect(steps[0].bare).toBe(0);
});

test("P-E79 part 2 case 1: the four rows change at most once after the old screen leaves", async ({
  page,
}) => {
  // Máy bận làm lượt đầu vượt khoảng chờ chung thì các phần được hiện riêng, đúng thiết kế (ca 4). Ca này đo việc các
  // phần đợi nhau, nên khoảng chờ không được hết.
  await holdLoadingDelay(page);
  await openLibrary(page);
  await setLatency(page, 25);
  const drafts = page.getByRole("heading", { name: /^Bản thảo · \d/ });
  const editor = page.locator("[data-frame] .ProseMirror").first();
  const measured = {};
  const measure = async (name, act, settled) => {
    measured[name] = await changesAfter(page, act, settled);
  };
  await measure(
    "story, first",
    () => go(page, STORY_HASH),
    () => expect(drafts).toBeVisible(),
  );
  await measure(
    "studio",
    () => go(page, STUDIO_HASH),
    () => expect(editor).toBeVisible(),
  );
  await measure(
    "library",
    () => go(page, "#/"),
    () => expect(cards(page).first()).toBeVisible(),
  );
  for (const round of ["first", "again"])
    for (const name of ["Timeline", "Ý tưởng", "Lưu trữ", "Wiki"]) {
      // Playwright tự cuộn tới tab trước khi bấm: cuộn sẵn, để nhịp cuộn đó không tính vào màn.
      await tab(page, name).scrollIntoViewIfNeeded();
      await measure(
        `${name}, ${round}`,
        () => tab(page, name).click(),
        () => expect(tab(page, name)).toHaveAttribute("aria-selected", "true"),
      );
    }
  await measure(
    "story, again",
    () => go(page, STORY_HASH),
    () => expect(drafts).toBeVisible(),
  );
  for (const [name, count] of Object.entries(measured))
    expect
      .soft(count, name)
      .toBeLessThanOrEqual(/again|library/.test(name) ? 0 : 1);
});

test("P-E79 part 2 case 3: a profile created elsewhere joins the Wiki tab without moving it", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1100, height: 700 });
  await openLibrary(page);
  const count = page.getByText(/^\d+ hồ sơ$/);
  await tab(page, "Wiki").click();
  await expect(count).toHaveText("9 hồ sơ");
  await go(page, "#/p/wiki-new");
  await page.getByRole("combobox", { name: /^Thuộc về/ }).click();
  await page.getByRole("option", { name: "Mùa gió chướng" }).first().click();
  await page.getByRole("textbox", { name: "Tên hồ sơ" }).fill("Ông Tư");
  await page.getByText("Nhân vật", { exact: true }).click();
  await page.keyboard.press("Enter");
  await expect(page).toHaveURL(/#\/p\/wiki-profile/);
  await ipc(page).hold("wikiProfileList", undefined);
  await go(page, "#/");
  // Danh sách có ngay trong lúc lượt đọc lại còn bị giữ.
  await expect(count).toBeVisible();
  await expect.poll(() => ipc(page).held()).toHaveLength(1);
  const pane = page.locator("[data-scroll-pane]");
  await count.scrollIntoViewIfNeeded();
  const top = await pane.evaluate((node) => node.scrollTop);
  const [{ callNumber }] = await ipc(page).held();
  await ipc(page).release("wikiProfileList", callNumber);
  await expect(count).toHaveText("10 hồ sơ");
  expect(await pane.evaluate((node) => node.scrollTop)).toBe(top);
});

// Bất biến 1: bộ lọc, mục đang chọn và chỗ cuộn còn nguyên khi về lại.
test("P-E79 part 2 keeps the filter, the open idea and the scroll of the Ideas tab", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1100, height: 700 });
  await openLibrary(page);
  await tab(page, "Ý tưởng").click();
  const rows = page.locator("[data-idea-id]");
  const detail = page.locator("[data-idea-detail]");
  for (const text of ["Lá thư trong mái chèo", "Bến cũ đổi tên"]) {
    await button(page, "Ghi ý").first().click();
    const dialog = page.getByRole("dialog");
    await dialog.getByLabel("Nội dung").fill(text);
    await button(dialog, "Ghi ý").click();
    await expect(detail.getByLabel("Nội dung")).toHaveValue(text);
  }
  const search = page.getByRole("textbox", { name: "Tìm trong ý tưởng" });
  await search.fill("mái chèo");
  await expect(rows).toHaveCount(1);
  await button(rows.first(), "Mở ý").click();
  await expect(detail.getByLabel("Nội dung")).toHaveValue(
    "Lá thư trong mái chèo",
  );
  const pane = page.locator("[data-scroll-pane]");
  const top = await pane.evaluate((node) => node.scrollTop);
  await tab(page, "Wiki").click();
  await expect(page.getByText("9 hồ sơ")).toBeVisible();
  const lists = await callsOf(page, "ideaList");
  await tab(page, "Ý tưởng").click();
  await expect(search).toHaveValue("mái chèo");
  await expect(rows).toHaveCount(1);
  await expect(detail.getByLabel("Nội dung")).toHaveValue(
    "Lá thư trong mái chèo",
  );
  // Mở lại không lấy focus khỏi tab vừa bấm.
  await expect(tab(page, "Ý tưởng")).toBeFocused();
  expect(await pane.evaluate((node) => node.scrollTop)).toBe(top);
  expect(await callsOf(page, "ideaList")).toBe(lists + 1);
});

test("P-E79 part 2 gives a tab back its own scroll position after scrolling in another tab", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1100, height: 600 });
  await openLibrary(page);
  await tab(page, "Ý tưởng").click();
  const rows = page.locator("[data-idea-id]");
  const detail = page.locator("[data-idea-detail]");
  for (let number = 1; number <= 6; number += 1) {
    await button(page, "Ghi ý").first().click();
    const dialog = page.getByRole("dialog");
    await dialog.getByLabel("Nội dung").fill(`Ý số ${number}`);
    await button(dialog, "Ghi ý").click();
    await expect(rows).toHaveCount(number);
    await expect(dialog).toHaveCount(0);
  }
  await button(detail, "Đóng chi tiết").click();
  await expect(detail).toHaveCount(0);
  const pane = page.locator("[data-scroll-pane]");
  const scroll = () => pane.evaluate((node) => Math.round(node.scrollTop));
  await pane.evaluate((node) => node.scrollBy(0, 9999));
  const bottom = await scroll();
  // Bấm từ mã để trình duyệt không tự cuộn tới dải tab.
  await tab(page, "Wiki").evaluate((node) => node.click());
  await expect(page.getByText("9 hồ sơ")).toBeAttached();
  await pane.evaluate((node) => (node.scrollTop = 40));
  await expect.poll(scroll).toBe(40);
  await tab(page, "Ý tưởng").evaluate((node) => node.click());
  await expect(rows).toHaveCount(6);
  await expect.poll(scroll).toBe(bottom);
});

test("P-E79 part 2 case 4: a slow draft list leaves the shelf usable and loads in its own place", async ({
  page,
}) => {
  await installLatency(page, 0);
  await page.addInitScript(() => {
    globalThis.lilikanLatency.by.libDraftList = 3000;
  });
  await page.goto("/#/");
  await expect(cards(page).first()).toBeVisible({ timeout: 2500 });
  const panel = page.getByRole("tabpanel");
  await expect(panel.getByRole("status")).toHaveText("Đang tải…");
  await expect(tab(page, "Bản thảo")).toHaveAttribute("aria-selected", "true");
  await expect(button(page, "+ Tạo Truyện")).toBeEnabled();
  const before = await cards(page).first().boundingBox();
  await expect(tab(page, /^Bản thảo \d/)).toBeVisible({ timeout: 5000 });
  expect(await cards(page).first().boundingBox()).toEqual(before);
});

for (const [name, open, command, kept] of [
  ["the shelf", "#/", "libShelfList", "[data-story-id]"],
  ["the Story page", STORY_HASH, "libStoryGet", ".story .cover"],
])
  test(`P-E79 part 2 case 5: a failed background read keeps ${name} and offers a retry`, async ({
    page,
  }) => {
    await openLibrary(page);
    await go(page, open);
    await expect(page.locator(kept).first()).toBeVisible();
    await go(page, "#/settings");
    await expect(page.locator(kept)).toHaveCount(0);
    await ipc(page).fail(command, undefined, "db.busy");
    await go(page, open);
    const retry = button(page, "Thử lại");
    await expect(retry).toBeVisible();
    await expect(page.locator(kept).first()).toBeVisible();
    await retry.click();
    await expect(retry).toHaveCount(0);
    await expect(page.locator(kept).first()).toBeVisible();
  });

test("P-E79 part 2 case 5: a failed idea list keeps the ideas that are showing", async ({
  page,
}) => {
  await openLibrary(page);
  await tab(page, "Ý tưởng").click();
  await button(page, "Ghi ý").first().click();
  const dialog = page.getByRole("dialog");
  await dialog.getByLabel("Nội dung").fill("Bến cũ đổi tên");
  await button(dialog, "Ghi ý").click();
  const rows = page.locator("[data-idea-id]");
  await expect(rows).toHaveCount(1);
  await tab(page, "Wiki").click();
  await expect(rows).toHaveCount(0);
  await ipc(page).fail("ideaList", undefined, "db.busy");
  await tab(page, "Ý tưởng").click();
  const retry = button(page.getByRole("tabpanel"), "Thử lại");
  await expect(retry).toBeVisible();
  await expect(rows).toHaveCount(1);
  await retry.click();
  await expect(retry).toHaveCount(0);
  await expect(rows).toHaveCount(1);
});

test("P-E79 part 2 case 5: a failed read of an empty Archive does not blame the filter", async ({
  page,
}) => {
  await openLibrary(page);
  await tab(page, "Lưu trữ").click();
  const empty = page.getByText("Chưa có mục nào trong Lưu trữ.");
  await expect(empty).toBeVisible();
  await tab(page, "Wiki").click();
  await expect(empty).toHaveCount(0);
  await ipc(page).fail("vaultArchiveList", undefined, "db.busy");
  await tab(page, "Lưu trữ").click();
  const retry = button(page.getByRole("tabpanel"), "Thử lại");
  await expect(retry).toBeVisible();
  await expect(empty).toBeVisible();
  await expect(page.getByText("Không có mục khớp bộ lọc")).toHaveCount(0);
  await expect(button(page, "Bỏ lọc")).toHaveCount(0);
  await retry.click();
  await expect(retry).toHaveCount(0);
  await expect(empty).toBeVisible();
});

test("P-E79 part 2 case 5: a failed resume read keeps the line and the button", async ({
  page,
}) => {
  await openFullLibrary(page);
  const line = page.locator("[data-resume-line]");
  await go(page, "#/settings");
  await expect(line).toHaveCount(0);
  await ipc(page).fail("edResumeGet", undefined, "db.busy");
  await go(page, "#/");
  const retry = button(page, "Thử lại");
  await expect(retry).toBeVisible();
  await expect(line).toContainText("Viết tiếp");
  await expect(button(page, "Viết tiếp")).toBeEnabled();
  await retry.click();
  await expect(retry).toHaveCount(0);
  await expect(line).toBeVisible();
});

test("P-E79 part 2 case 5: a failed resume read keeps the way to the archive", async ({
  page,
}) => {
  await openFullLibrary(page);
  const line = page.locator("[data-resume-line]");
  const view = button(line, "Xem trong Lưu trữ");
  await page.evaluate(() => {
    const patch = {
      point: null,
      point_source: null,
      lost_archive_item: { kind: "chapter", id: "gone" },
    };
    globalThis.lilikanSample.faults.push({ command: "edResumeGet", patch });
  });
  await go(page, "#/settings");
  await expect(line).toHaveCount(0);
  await go(page, "#/");
  await expect(view).toBeVisible();
  await go(page, "#/settings");
  await expect(line).toHaveCount(0);
  await ipc(page).fail("edResumeGet", undefined, "db.busy");
  await go(page, "#/");
  await expect(button(page, "Thử lại")).toBeVisible();
  await expect(line).toHaveCount(1);
  // Nút dựng từ bộ nhớ vẫn mở Lưu trữ.
  await view.click();
  await expect(page).toHaveURL(/focus=gone/);
});

test("P-E79 part 2 case 5: retrying below a kept line moves the focus to «Viết tiếp»", async ({
  page,
}) => {
  await openFullLibrary(page);
  await go(page, "#/settings");
  await expect(page.locator("[data-resume-line]")).toHaveCount(0);
  await ipc(page).fail("edResumeGet", undefined, "db.busy");
  await go(page, "#/");
  await button(page, "Thử lại").press("Enter");
  await expect(button(page, "Thử lại")).toHaveCount(0);
  await expect(button(page, "Viết tiếp")).toBeFocused();
});

// Ghép với P-G02: rời tab lúc chỉ mục đang cập nhật rồi về lại.
test("P-E79 part 2: returning to Ideas while the search is updating never claims no match", async ({
  page,
}) => {
  await openLibrary(page);
  await tab(page, "Ý tưởng").click();
  await button(page, "Ghi ý").first().click();
  const dialog = page.getByRole("dialog");
  await dialog.getByLabel("Nội dung").fill("Lá thư trong mái chèo");
  await button(dialog, "Ghi ý").click();
  const rows = page.locator("[data-idea-id]");
  await expect(rows).toHaveCount(1);
  const behind = () =>
    page.evaluate(() =>
      globalThis.lilikanSample.faults.push({
        command: "ideaList",
        match: { text: "thư chèo" },
        patch: { items: [], total: 0, next: null, index_updating: true },
      }),
    );
  await behind();
  await page
    .getByRole("textbox", { name: "Tìm trong ý tưởng" })
    .fill("thư chèo");
  const updating = page.getByText("Đang cập nhật tìm kiếm…");
  await expect(updating).toBeVisible();
  await tab(page, "Wiki").click();
  await expect(page.getByText("9 hồ sơ")).toBeVisible();
  const lists = await callsOf(page, "ideaList");
  // Hẹn đọc lại của lần trước đã bỏ khi rời tab.
  await page.waitForTimeout(1200);
  expect(await callsOf(page, "ideaList")).toBe(lists);
  await behind();
  await setLatency(page, 25);
  await startFrames(page, () => {
    const { document } = globalThis;
    const main = document.querySelector("[data-ideas-main]");
    if (!main?.checkVisibility({ opacityProperty: true })) return null;
    const { textContent } = main;
    return {
      updating: textContent.includes("Đang cập nhật tìm kiếm"),
      empty: textContent.includes("Không có mục khớp"),
      rows: main.querySelectorAll("[data-idea-id]").length,
    };
  });
  await tab(page, "Ý tưởng").click();
  await expect(rows).toHaveCount(1);
  const steps = changes(await stopFrames(page)).filter((step) => step !== null);
  expect(steps).toEqual([
    { updating: true, empty: false, rows: 0 },
    { updating: false, empty: false, rows: 1 },
  ]);
  // Một lượt lúc về, một lượt hẹn đọc lại; kịp rồi thì thôi.
  await page.waitForTimeout(1200);
  expect(await callsOf(page, "ideaList")).toBe(lists + 2);
});

test("P-E79 part 2 case 5: a failed draft list keeps the drafts that are showing", async ({
  page,
}) => {
  await openLibrary(page);
  await go(page, STORY_HASH);
  const heading = page.getByRole("heading", { name: /^Bản thảo · \d/ });
  await expect(heading).toBeVisible();
  await go(page, "#/settings");
  await expect(heading).toHaveCount(0);
  await ipc(page).fail("libDraftList", undefined, "db.busy");
  await go(page, STORY_HASH);
  await expect(button(page, "Thử lại")).toBeVisible();
  await expect(heading).toBeVisible();
  await button(page, "Thử lại").click();
  await expect(button(page, "Thử lại")).toHaveCount(0);
  await expect(heading).toBeVisible();
});

test("P-E79 part 2 case 6: a background read keeps the Volume title being typed", async ({
  page,
}) => {
  await openLibrary(page);
  await go(page, STORY_HASH);
  await expect(page.locator(".volume summary").first()).toBeVisible();
  await go(page, "#/");
  await expect(cards(page).first()).toBeVisible();
  await ipc(page).hold("libStoryGet", undefined);
  await go(page, STORY_HASH);
  const summary = page.locator(".volume summary").first();
  await expect(summary).toBeVisible();
  await expect.poll(() => ipc(page).held()).toHaveLength(1);
  await summary.focus();
  await page.keyboard.press("F2");
  const field = page.locator(".volume-rename input");
  await expect(field).toBeFocused();
  await field.fill("Gió lớn dần");
  const [{ callNumber }] = await ipc(page).held();
  await ipc(page).release("libStoryGet", callNumber);
  await page.waitForTimeout(300);
  await expect(field).toHaveValue("Gió lớn dần");
  await expect(field).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(summary).toContainText("Gió lớn dần");
});

// Duyệt vòng 1: trang sửa được trong lúc còn đọc ngầm, nên bản đọc trước lượt ghi không được đè lên điều vừa lưu, dù
// nó về trước hay sau câu trả lời của lượt ghi.
const rename = (target, field) => async (page) => {
  await target(page).focus();
  await page.keyboard.press("F2");
  await page.locator(field).fill("Tên mới");
  await page.keyboard.press("Enter");
};
const summaryOf = (page) => page.locator(".volume summary").first();
const titleOf = (page) => page.locator("h1").getByRole("button").first();
const chapterOf = (page) =>
  page.getByRole("article").locator(`a[href*="${DOC}"]`).first();
const VOLUME_HASH = `${STORY_HASH}/volume/00000000-0000-0000-0000-000000000012`;
const WRITES = [
  {
    what: "the Story title",
    hash: STORY_HASH,
    command: "libStoryUpdate",
    write: rename(titleOf, ".facts input"),
    shown: titleOf,
  },
  {
    what: "a Volume title on the Story page",
    hash: STORY_HASH,
    command: "libVolumeUpdate",
    write: rename(summaryOf, ".volume-rename input"),
    shown: summaryOf,
  },
  {
    what: "the title of the Volume page",
    hash: VOLUME_HASH,
    command: "libVolumeUpdate",
    write: rename(titleOf, ".facts input"),
    shown: titleOf,
  },
  {
    what: "a Chapter title",
    hash: STORY_HASH,
    command: "libChapterUpdate",
    write: rename(chapterOf, ".editable.row.editing input"),
    shown: chapterOf,
  },
  {
    what: "a cleared Story cover",
    hash: STORY_HASH,
    command: "libStoryUpdate",
    write: async (page) => {
      await button(page, "Xem ảnh bìa").click();
      await button(page, "Bỏ ảnh bìa").click();
    },
    shown: (page) => button(page, "Thêm ảnh bìa…"),
  },
  {
    what: "a new Volume cover",
    hash: VOLUME_HASH,
    command: "libVolumeUpdate",
    write: async (page) => {
      await button(page, "Thêm ảnh bìa…").click();
      const images = page.getByRole("group", { name: "Thư viện ảnh" });
      await images.getByRole("button", { name: / 3$/ }).click();
      await button(page, "Lưu").click();
    },
    shown: (page) => button(page, "Xem ảnh bìa"),
  },
];
for (const { what, hash, command, write, shown } of WRITES)
  for (const order of ["before", "after"])
    test(`P-E79 part 2 case 6: a read answered ${order} the write keeps ${what}`, async ({
      page,
    }) => {
      const calls = ipc(page);
      const release = async (name) => {
        await expect
          .poll(async () => (await calls.held()).map((call) => call.command))
          .toContain(name);
        const call = (await calls.held()).find((held) => held.command === name);
        await calls.release(name, call.callNumber);
      };
      // Không dùng móc độ trễ: nó thả ngay câu trả lời bị giữ sau khi lõi đã đọc.
      await page.addInitScript(installSampleHook);
      await page.goto(`/?images=3${hash}`);
      await expect(page.locator(".facts")).toBeVisible();
      await go(page, "#/");
      await expect(cards(page).first()).toBeVisible();
      // `after`: lõi đã đọc xong bản cũ, chỉ câu trả lời tới muộn.
      await calls.fail("libStoryGet", undefined, undefined, {
        hold: true,
        after: order === "after",
      });
      if (order === "before") await calls.hold(command, undefined);
      const reads = await callsOf(page, "libStoryGet");
      await go(page, hash);
      await expect(page.locator(".facts")).toBeVisible();
      await write(page);
      if (order === "before") {
        await release("libStoryGet");
        await page.waitForTimeout(300);
        await release(command);
      } else {
        await expect.poll(() => callsOf(page, command)).toBe(1);
        await page.waitForTimeout(100);
        await release("libStoryGet");
      }
      await page.waitForTimeout(300);
      const kept = shown(page);
      if (what.endsWith("cover")) await expect(kept).toBeVisible();
      else await expect(kept).toContainText("Tên mới");
      // Bản đọc bị bỏ thì đọc lại đúng một lần; bản đã về trước thì không đọc thêm.
      expect(await callsOf(page, "libStoryGet")).toBe(
        reads + (order === "after" ? 2 : 1),
      );
    });

test("P-E79 part 2 case 7: another vault never shows what the last vault had", async ({
  page,
}) => {
  await openLibrary(page, "?backup-generations=3");
  await go(page, STORY_HASH);
  await expect(page.locator(".story .cover")).toBeVisible();
  await go(page, "#/settings/data");
  await button(page, "Phục hồi toàn Thư viện…").click();
  const dialog = page.getByRole("dialog");
  for (const name of ["Tiếp", "Phục hồi"]) await button(dialog, name).click();
  await expect(button(dialog, "Mở kho mới")).toBeVisible();
  await ipc(page).hold("libShelfList", undefined);
  await startFrames(
    page,
    () => globalThis.document.querySelectorAll("[data-story-id]").length,
  );
  await button(dialog, "Mở kho mới").click();
  await expect.poll(() => ipc(page).held()).toHaveLength(1);
  await expect(
    page.getByRole("heading", { name: "Thư viện", exact: true }),
  ).toBeVisible();
  await page.waitForTimeout(300);
  expect(changes(await stopFrames(page))).toEqual([0]);
  const [{ callNumber }] = await ipc(page).held();
  await ipc(page).release("libShelfList", callNumber);
  await expect(cards(page).first()).toBeVisible();
  await ipc(page).hold("libStoryGet", undefined);
  await go(page, STORY_HASH);
  await expect.poll(() => ipc(page).held()).toHaveLength(1);
  await expect(page.locator(".story .cover")).toHaveCount(0);
});

test("P-E79 part 2 case 8: the Studio has the Chapter title from its first frame", async ({
  page,
}) => {
  await openLibrary(page);
  await go(page, STORY_HASH);
  await expect(page.locator(".story .cover")).toBeVisible();
  await setLatency(page, 25);
  await startFrames(page, () => {
    const { document } = globalThis;
    const paper = document.querySelector("[data-paper-name]");
    return {
      bar: document.querySelector(".frame .title").textContent.trim(),
      paper: paper?.checkVisibility({ opacityProperty: true })
        ? paper.textContent.trim()
        : null,
    };
  });
  await go(page, STUDIO_HASH);
  await expect(page.locator("[data-frame] .ProseMirror").first()).toBeVisible();
  await page.waitForTimeout(300);
  const seen = changes(await stopFrames(page));
  // Tên trên giấy và trên dải khung cửa sổ cùng đổi một nhịp, không qua «Đang viết» hay đường dẫn thiếu số Chương.
  expect(seen).toHaveLength(2);
  expect(seen[0].paper).toBeNull();
  expect(seen[1].paper).toBe("Cầu Bến Gió");
  expect(seen[1].bar).toMatch(/Chương \d+.*Cầu Bến Gió$/s);
});

// TL 31/12: từ lần mở thứ hai Lưu trữ không hiện chữ chờ, kể cả khi lệnh trễ 150 ms và cần ba lượt đọc nối nhau.
test("P-E79 part 2 shows no loading text when returning to the Archive tab at 150 ms", async ({
  page,
}) => {
  await openLibrary(page);
  await setLatency(page, 150);
  const empty = page.getByText("Chưa có mục nào trong Lưu trữ.");
  await tab(page, "Lưu trữ").click();
  await expect(empty).toBeVisible();
  await tab(page, "Timeline").click();
  await expect(page.locator("[data-item]").first()).toBeVisible();
  await startFrames(page, () => {
    const { document } = globalThis;
    const selected = document.querySelector(
      '[role="tab"][aria-selected="true"]',
    );
    if (!selected?.textContent.trim().startsWith("Lưu trữ")) return null;
    const panel = document.querySelector('[role="tabpanel"]');
    return {
      ready: panel.textContent.includes("Chưa có mục nào trong Lưu trữ."),
      waiting: panel.querySelector('[role="status"]') !== null,
    };
  });
  await tab(page, "Lưu trữ").click();
  await page.waitForTimeout(700);
  expect(
    changes(await stopFrames(page)).filter((step) => step !== null),
  ).toEqual([{ ready: true, waiting: false }]);
});

// TL 31/12: bìa cuộn khỏi tầm nhìn được thu hồi, miễn cuộn trở lại chỉ thay một nhịp.
test("P-E79 part 2 brings a cover back in a single step after scrolling away", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1100, height: 600 });
  await openFullLibrary(page);
  await setLatency(page, 25);
  const pane = page.locator("[data-scroll-pane]");
  const cover = cards(page).first().locator("img");
  await expect(cover).toBeVisible();
  await pane.evaluate((node) => (node.scrollTop = node.scrollHeight));
  await expect(cover).toHaveCount(0);
  await startFrames(page, () => {
    const card = globalThis.document.querySelector("[data-story-id]");
    if (card.getBoundingClientRect().bottom < 0) return null;
    return [...card.querySelectorAll("img")].some(
      (image) => image.complete && image.naturalWidth > 0,
    );
  });
  await pane.evaluate((node) => (node.scrollTop = 0));
  await expect(cover).toBeVisible();
  await page.waitForTimeout(300);
  const steps = changes(await stopFrames(page)).filter((step) => step !== null);
  expect([[true], [false, true]]).toContainEqual(steps);
});
