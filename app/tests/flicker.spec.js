// nhóm: library, structure, timeline
import { readFile } from "node:fs/promises";
import { expect, test } from "@playwright/test";
import { sampleIpc } from "./support/sample-ipc.js";
import {
  changes,
  installLatency,
  setLatency,
  startFrames,
  stopFrames,
} from "./support/frames.js";

// Hết nháy (phiếu P-E79, Phần 1). Số ca theo Bảng ca của phiếu; ca 5 nằm ở nhóm B58-6 của `cover.spec.js`.
const workspace = JSON.parse(
  await readFile(
    new URL("../src/lib/samples/workspace.json", import.meta.url),
    "utf8",
  ),
);
const STORY = workspace.stories.find(({ story_id }) =>
  workspace.volumes.some((volume) => volume.story_id === story_id),
);
const VOLUME = workspace.volumes.find(
  ({ story_id }) => story_id === STORY.story_id,
);
const STORY_URL = `#/story/${STORY.story_id}`;
const VOLUME_URL = `${STORY_URL}/volume/${VOLUME.volume_id}`;

const ipc = (page) => sampleIpc((run, arg) => page.evaluate(run, arg));
const imageReads = async (page) =>
  (await ipc(page).calls()).filter(({ command }) => command === "libImageRead")
    .length;
const button = (page, name) => page.getByRole("button", { name, exact: true });
const stageButton = (page) =>
  page.locator("[data-stage] button:not([disabled])").first();
const thumbs = (page) =>
  page
    .getByRole("group", { name: "Thư viện ảnh" })
    .getByRole("button", { name: / \d+$/ });
const toastUndo = (page) =>
  page.getByRole("button", { name: "Hoàn tác", exact: true });

// Chạy trong trang: ảnh thật sự vẽ được ở vùng `selector`, theo `src`.
const shownImage = (selector) => {
  const image = [
    ...globalThis.document.querySelectorAll(`${selector} img`),
  ].find((node) => node.checkVisibility() && node.complete);
  return image?.naturalWidth ? image.src : null;
};
const loadingShown = () =>
  [...globalThis.document.querySelectorAll("body *")].find(
    (node) =>
      node.childElementCount === 0 &&
      /^Đang (tải|đọc|mở)/.test(node.textContent.trim()) &&
      node.checkVisibility({ visibilityProperty: true }),
  )?.textContent ?? null;

async function pickCover(page, number) {
  await thumbs(page)
    .filter({ hasText: new RegExp(` ${number}$`) })
    .click();
  await button(page, "Lưu").click();
}

async function openWithCover(page, url) {
  await installLatency(page, 0);
  await page.goto(`/?images=5${url}`);
  // Truyện mẫu có thể đã mang mã bìa không có ảnh.
  await page
    .getByRole("button", { name: /^(Thêm ảnh bìa…|Xem ảnh bìa)$/ })
    .click();
  const change = button(page, "Đổi ảnh…");
  await expect(change.or(thumbs(page).first())).toBeVisible();
  if (await change.isVisible()) await change.click();
  await pickCover(page, 3);
  if (await change.isVisible()) await page.keyboard.press("Escape");
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await expect(page.locator(".cover img")).toBeVisible();
}

// Chương mẫu ngoài Quyển không có Doc nên nhãn khóa; Chương mới tạo thì đặt nhãn được.
async function addChapter(page) {
  await page.evaluate((hash) => (location.hash = hash), STORY_URL);
  await button(page, "Chương mới").click();
  await expect(page).toHaveURL(/#\/(studio|doc)/);
  await page.evaluate((hash) => (location.hash = hash), STORY_URL);
  await expect(stageButton(page)).toBeVisible();
}

async function pickStage(page, name) {
  await stageButton(page).click();
  await page.getByRole("menuitemradio", { name, exact: true }).click();
}

for (const [name, url, area] of [
  ["1 the Story cover", STORY_URL, ".cover"],
  ["2 the Volume cover in Column", STORY_URL, ".volume-thumb"],
  ["2 the Volume cover in Grid", STORY_URL, ".volume-cover"],
]) {
  test(`P-E79 ${name} stays through every frame while the Story is edited`, async ({
    page,
  }) => {
    await openWithCover(page, area === ".cover" ? url : VOLUME_URL);
    await addChapter(page);
    if (area === ".volume-cover")
      await page.getByRole("radio", { name: "Lưới" }).check();
    const image = page.locator(`${area} img`).first();
    await page.locator(area).first().scrollIntoViewIfNeeded();
    await expect(image).toBeVisible();
    const before = await imageReads(page);
    await setLatency(page, 25);
    await startFrames(page, shownImage, area);
    await pickStage(page, "Đang viết");
    await expect(stageButton(page)).toContainText("Đang viết");
    await toastUndo(page).click();
    await expect(stageButton(page)).not.toContainText("Đang viết");
    await button(page, "Quyển mới").click();
    await expect(page.getByText("Đã tạo Quyển")).toBeVisible();
    await toastUndo(page).click();
    await expect(page.getByText("Đã tạo Quyển")).toHaveCount(0);
    const frames = await stopFrames(page);
    expect(frames.length).toBeGreaterThan(10);
    expect(changes(frames)).toEqual([expect.stringMatching(/^blob:/)]);
    expect(await imageReads(page)).toBe(before);
  });
}

test("P-E79 3 a new cover replaces the old one in a single step", async ({
  page,
}) => {
  await openWithCover(page, STORY_URL);
  const viewer = page.getByRole("dialog");
  await button(page, "Xem ảnh bìa").click();
  await button(page, "Đổi ảnh…").click();
  await setLatency(page, 25, { libImageRead: 150 });
  await expect(thumbs(page).first()).toBeVisible();
  await startFrames(page, shownImage, ".cover");
  await pickCover(page, 2);
  await expect.poll(() => viewer.count()).toBeLessThan(2);
  await page.waitForTimeout(600);
  const steps = changes(await stopFrames(page));
  expect(steps).toHaveLength(2);
  expect(steps).not.toContain(null);
});

test("P-E79 4 a removed or unreadable cover falls back to the default", async ({
  page,
}) => {
  await openWithCover(page, STORY_URL);
  await button(page, "Xem ảnh bìa").click();
  await button(page, "Đổi ảnh…").click();
  await expect(thumbs(page).nth(4).locator("img")).toBeVisible();
  for (let extra = 1; extra <= 2; extra += 1)
    await ipc(page).fail("libImageRead", undefined, "io.unreadable");
  await pickCover(page, 1);
  await expect(page.locator(".cover img:visible")).toHaveCount(0);
});

for (const ms of [25, 150])
  test(`P-E79 6 no frame shows the loading text when commands take ${ms} ms`, async ({
    page,
  }) => {
    await installLatency(page, 0);
    await page.goto("/#/");
    await expect(page.locator("[data-story-id]").first()).toBeVisible();
    await setLatency(page, ms);
    await startFrames(page, loadingShown);
    // Lưu trữ cần ba lượt đọc nối nhau: 150 ms mỗi lượt là chờ thật 450 ms, nên chỉ đo ở 25 ms.
    for (const name of [
      "Timeline",
      "Wiki",
      "Ý tưởng",
      ...(ms < 100 ? ["Lưu trữ"] : []),
    ]) {
      const tab = page.getByRole("tab", {
        name: new RegExp(`^${name}( \\d+)?$`),
      });
      await tab.click();
      await expect(tab).toHaveAttribute("aria-selected", "true");
      await page.waitForTimeout(ms * 4 + 50);
    }
    await page.goto(`/${STORY_URL}`);
    await expect(page.locator(".story .cover")).toBeVisible();
    await page.waitForTimeout(ms * 2 + 50);
    expect(changes(await stopFrames(page))).toEqual([null]);
  });

for (const ms of [400, 3000])
  test(`P-E79 7 the loading text appears late and in place when a command takes ${ms} ms`, async ({
    page,
  }) => {
    await installLatency(page, 0);
    await page.goto(`/${STORY_URL}`);
    const drafts = page.getByRole("heading", { name: /^Bản thảo/ });
    await expect(drafts).toBeVisible();
    await page.goto("/#/");
    // Màn đã dịch xong mã, nhưng phiên mới nên chưa có bản nào của trang Truyện để hiện ngay.
    await page.reload();
    await expect(page.locator("[data-story-id]").first()).toBeVisible();
    await setLatency(page, 0, { libDraftList: ms });
    await startFrames(page, () => {
      const box = globalThis.document
        .querySelector(".story section:has(> .loading)")
        ?.getBoundingClientRect();
      if (!box) return null;
      const text = [
        ...globalThis.document.querySelectorAll('[role="status"]'),
      ].some(
        (node) =>
          node.textContent.includes("Đang tải…") &&
          node.checkVisibility({ visibilityProperty: true }),
      );
      return { height: box.height, text };
    });
    await page.goto(`/${STORY_URL}`);
    await expect(
      page.getByRole("heading", { name: /^Bản thảo · \d/ }),
    ).toBeVisible({ timeout: 8000 });
    const frames = (await stopFrames(page)).filter(({ value }) => value);
    const [first] = frames;
    const late = frames.find(({ value }) => value.text);
    expect(first.value.text).toBe(false);
    expect(late).toBeDefined();
    // Chỉ đo cận dưới, thấp hơn 200 ms: khung hình đầu có thể tới muộn khi máy bận. Chữ có hiện trước khi lệnh
    // trả lời hay không đã do chính `late` cho biết.
    expect(late.at - first.at).toBeGreaterThan(100);
    expect(new Set(frames.map(({ value }) => value.height)).size).toBe(1);
  });

test("P-E79 8 the new stage label shows at once and returns when the write fails", async ({
  page,
}) => {
  await installLatency(page, 0);
  await page.goto("/#/");
  await addChapter(page);
  const before = (await stageButton(page).textContent()).trim();
  // Hàng đầu là Chương mẫu bị khóa, hàng sau là Chương vừa tạo.
  const target = page.locator("[data-stage]").nth(1);
  await ipc(page).hold("libProgressConfirm", 1);
  await pickStage(page, "Đang viết");
  await expect.poll(() => ipc(page).held()).toHaveLength(1);
  await expect(target).toContainText("Đang viết");
  await ipc(page).release("libProgressConfirm", 1);
  await toastUndo(page).click();
  await expect(target).toContainText(before);

  await ipc(page).fail("libProgressConfirm", undefined, "io.write_failed");
  await setLatency(page, 200);
  await startFrames(page, () =>
    globalThis.document
      .querySelectorAll("[data-stage]")[1]
      .querySelector("button")
      .getAttribute("aria-label"),
  );
  await pickStage(page, "Đang viết");
  await expect(page.getByText(/^Chưa đổi được nhãn/)).toBeVisible();
  await expect(target).toContainText(before);
  const labels = changes(await stopFrames(page));
  expect(labels.map((label) => label.split(": ").at(-1))).toEqual([
    before,
    "Đang viết",
    before,
  ]);
});

// Phần 2, ca 2 và ca 5: đi khỏi một tab đã xem rồi về lại.
test("P-E79 part 2 case 2: returning to the Timeline tab shows its list in every frame and keeps the scroll", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1100, height: 700 });
  await installLatency(page, 25);
  await page.goto("/#/");
  const tab = (name) =>
    page.getByRole("tab", { name: new RegExp(`^${name}( \\d+)?$`) });
  const rows = page.locator("[data-item]");
  await tab("Timeline").click();
  await expect(rows.first()).toBeVisible();
  const scroll = () =>
    page.locator("[data-scroll-pane]").evaluate((pane) => pane.scrollTop);
  const before = await scroll();
  await tab("Wiki").click();
  await expect(page.getByRole("tabpanel")).toContainText("9 hồ sơ");
  const reads = async () =>
    (await ipc(page).calls()).filter(
      ({ command, done }) => command === "tlTimelineAllList" && done,
    ).length;
  const known = await reads();
  await startFrames(page, () => {
    const { document } = globalThis;
    const selected = document.querySelector(
      '[role="tab"][aria-selected="true"]',
    );
    return selected?.textContent.trim().startsWith("Timeline")
      ? document.querySelectorAll("[data-item]").length
      : null;
  });
  await tab("Timeline").click();
  // Vẫn đọc lại ngầm.
  await expect.poll(reads).toBe(known + 1);
  const counts = changes(await stopFrames(page)).filter(
    (value) => value !== null,
  );
  expect(counts).toEqual([await rows.count()]);
  expect(await scroll()).toBe(before);
});

test("P-E79 part 2 case 5: a failed background read keeps the Timeline list and offers a retry", async ({
  page,
}) => {
  await installLatency(page, 0);
  await page.goto("/#/");
  const tab = (name) =>
    page.getByRole("tab", { name: new RegExp(`^${name}( \\d+)?$`) });
  const rows = page.locator("[data-item]");
  await tab("Timeline").click();
  await expect(rows.first()).toBeVisible();
  await tab("Wiki").click();
  await ipc(page).fail("tlTimelineAllList", undefined, "db.busy");
  await tab("Timeline").click();
  const retry = page
    .getByRole("tabpanel")
    .getByRole("button", { name: "Thử lại", exact: true });
  await expect(retry).toBeVisible();
  await expect(rows.first()).toBeVisible();
  await retry.click();
  await expect(retry).toHaveCount(0);
  await expect(rows.first()).toBeVisible();
});
