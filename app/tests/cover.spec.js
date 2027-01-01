// nhóm: library, structure
import { readFile } from "node:fs/promises";
import { expect, test } from "@playwright/test";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

// Ảnh bìa (phiếu P-B58) trên bộ lệnh mẫu. `?images=<số>` đặt sẵn ảnh trong thư viện ảnh; ảnh mẫu số 1, 4, 7… là
// ngang 4000 × 1000, số 2, 5, 8… là dọc 1000 × 4000. Mỗi nhóm ca ứng với dòng Nghiệm thu:
//   B58-1 đổi bìa Truyện và Quyển từ hai nguồn, tải lại vẫn còn; bỏ bìa giữ ảnh; bàn phím và trả focus;
//   B58-2 khung xem thấy trọn ảnh ngang và dọc, không cuộn;
//   B58-3 bấm thẻ và bìa nhỏ vẫn mở trang;
//   B58-4 lưới tải theo lượt: đủ, không trùng, lỗi, lọc, kết quả về muộn;
//   B58-5 hủy không gọi lệnh đổi bìa; lỗi nhập và gửi lại;
//   B58-6 ảnh hỏng, ảnh ngoài tầm nhìn, thu hồi URL đối tượng.
const workspace = JSON.parse(
  await readFile(
    new URL("../src/lib/samples/workspace.json", import.meta.url),
    "utf8",
  ),
);
const STORY = workspace.stories[1];
const VOLUME = workspace.volumes[0];
const STORY_URL = `#/story/${STORY.story_id}`;
const VOLUME_URL = `#/story/${VOLUME.story_id}/volume/${VOLUME.volume_id}`;
const ASSET = (number) =>
  `00000000-0000-4000-8000-${String(number).padStart(12, "0")}`;

test.beforeEach(async ({ page }) => {
  await page.addInitScript(installSampleHook);
  // Đếm URL đối tượng còn sống.
  await page.addInitScript(() => {
    const live = new Set();
    globalThis.liveUrls = live;
    const create = URL.createObjectURL.bind(URL);
    const revoke = URL.revokeObjectURL.bind(URL);
    URL.createObjectURL = (blob) => {
      const url = create(blob);
      live.add(url);
      return url;
    };
    URL.revokeObjectURL = (url) => {
      live.delete(url);
      revoke(url);
    };
  });
});

const ipc = (page) => sampleIpc((run, arg) => page.evaluate(run, arg));
const calls = async (page, command) =>
  (await ipc(page).calls())
    .filter((call) => call.command === command)
    .map((call) => call.req);
const liveUrls = (page) => page.evaluate(() => globalThis.liveUrls.size);
const addCover = (page) =>
  page.getByRole("button", { name: "Thêm ảnh bìa…", exact: true });
const viewCover = (page) =>
  page.getByRole("button", { name: "Xem ảnh bìa", exact: true });
const dialog = (page) => page.getByRole("dialog", { name: "Ảnh bìa" }).last();
const grid = (page) => page.getByRole("group", { name: "Thư viện ảnh" });
const thumbs = (page) => grid(page).getByRole("button", { name: / \d+$/ });
const button = (page, name) => page.getByRole("button", { name, exact: true });
const viewerImage = (page) => page.getByRole("img", { name: "Ảnh bìa" });
const scrollToEnd = (page) =>
  grid(page).evaluate((node) => node.scrollTo(0, node.scrollHeight));

async function open(page, hash, search = "?images=3") {
  await page.goto(`/${search}${hash}`);
  await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
}

async function setCover(page, number) {
  await addCover(page).click();
  await thumbs(page)
    .filter({ hasText: new RegExp(` ${number}$`) })
    .click();
  await button(page, "Lưu").click();
  await expect(viewCover(page)).toBeVisible();
}

for (const [name, url, command] of [
  ["story", STORY_URL, "libStoryUpdate"],
  ["volume", VOLUME_URL, "libVolumeUpdate"],
]) {
  test(`B58-1 ${name} cover changes from both sources and survives a reload`, async ({
    page,
  }) => {
    await open(page, url);
    await setCover(page, 3);
    expect((await calls(page, command)).at(-1).cover).toEqual({
      set: { asset_id: ASSET(3) },
    });
    await expect(viewCover(page)).toBeFocused();
    await page.reload();
    await expect(viewCover(page).locator("img")).toBeVisible();

    await viewCover(page).click();
    await button(page, "Đổi ảnh…").click();
    await page.getByRole("radio", { name: "Từ máy" }).click();
    await button(page, "Chọn tệp…").click();
    await expect(
      page.getByRole("img", { name: "Xem trước ảnh bìa" }),
    ).toBeVisible();
    // Chưa Lưu thì chưa đổi.
    expect(await calls(page, command)).toHaveLength(0);
    await button(page, "Lưu").click();
    // Hộp đổi đóng, khung xem ở lại với ảnh mới.
    await expect(button(page, "Đổi ảnh…")).toBeFocused();
    await expect(viewerImage(page)).toBeVisible();
    const [imported] = await calls(page, "libImageImport");
    expect((await calls(page, command)).at(-1).cover).toEqual({
      set: { asset_id: imported.op_id },
    });
  });
}

test("B58-1 shelf shows the new cover and clearing keeps the image", async ({
  page,
}) => {
  await open(page, STORY_URL);
  await setCover(page, 3);
  await page.getByRole("link", { name: "← Thư viện" }).click();
  const card = page.locator(`[data-story-id="${STORY.story_id}"]`);
  await expect(card.locator("img")).toBeVisible();
  // B58-3: thẻ ở Thư viện mở trang, không mở khung xem.
  await card.locator(".cover").click();
  await expect(viewCover(page)).toBeVisible();
  await expect(page.getByRole("dialog")).toHaveCount(0);

  // Chỉ dùng bàn phím: mở, bỏ, focus về ô bìa.
  await viewCover(page).focus();
  await page.keyboard.press("Enter");
  await expect(button(page, "Đổi ảnh…")).toBeFocused();
  await page.keyboard.press("Tab");
  await page.keyboard.press("Enter");
  await expect(addCover(page)).toBeFocused();
  expect((await calls(page, "libStoryUpdate")).at(-1).cover).toBe("clear");
  await page.keyboard.press("Enter");
  await expect(thumbs(page)).toHaveCount(3);
  await page.keyboard.press("Escape");
  await expect(addCover(page)).toBeFocused();
});

test("B58-1 each closed layer returns focus to its opener", async ({
  page,
}) => {
  await open(page, STORY_URL);
  await setCover(page, 3);
  await page.keyboard.press("Enter");
  await page.keyboard.press("Enter");
  await expect(thumbs(page)).toHaveCount(3);
  await page.keyboard.press("Escape");
  await expect(button(page, "Đổi ảnh…")).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(viewCover(page)).toBeFocused();
  await viewCover(page).click();
  await page.mouse.click(5, 5);
  await expect(viewCover(page)).toBeFocused();
});

test("B58-1 a failed save or clear keeps the old cover", async ({ page }) => {
  await open(page, STORY_URL);
  await setCover(page, 3);
  await viewCover(page).click();
  const sent = (await calls(page, "libStoryUpdate")).length;
  await ipc(page).fail("libStoryUpdate", sent + 1, "db.busy");
  await button(page, "Bỏ ảnh bìa").click();
  await expect(page.locator("[data-presentation]")).toBeVisible();
  await expect(viewerImage(page)).toBeVisible();

  await button(page, "Đổi ảnh…").click();
  await thumbs(page).first().click();
  await ipc(page).fail("libStoryUpdate", sent + 2, "db.busy");
  await button(page, "Lưu").click();
  await expect(dialog(page).locator("[data-presentation]")).toBeVisible();
  await button(page, "Thử lại").click();
  await expect(button(page, "Đổi ảnh…")).toBeFocused();
  // MHT-06: gửi lại cùng `op_id`.
  const updates = await calls(page, "libStoryUpdate");
  expect(updates.at(-1)).toEqual(updates.at(-2));
});

for (const [name, start, action] of [
  ["save", "Đổi ảnh…", "Lưu"],
  ["clear", null, "Bỏ ảnh bìa"],
]) {
  test(`B58-1 a ${name} in flight keeps its layer open so a late failure shows`, async ({
    page,
  }) => {
    await open(page, STORY_URL);
    await setCover(page, 3);
    await viewCover(page).click();
    const layers = start === null ? 1 : 2;
    if (start !== null) {
      await button(page, start).click();
      await thumbs(page).first().click();
    }
    const next = (await calls(page, "libStoryUpdate")).length + 1;
    await ipc(page).fail("libStoryUpdate", next, "db.busy", { hold: true });
    await button(page, action).click();
    await expect.poll(() => ipc(page).held()).toHaveLength(1);
    // Lần Esc thứ hai Chromium đóng `<dialog>` mà không hỏi, nên phải chặn từ phím.
    await page.keyboard.press("Escape");
    await page.keyboard.press("Escape");
    if (start === null) await page.mouse.click(5, 5);
    else await dialog(page).getByTitle("Đóng").click({ force: true });
    await expect(page.locator("dialog[open]")).toHaveCount(layers);
    await ipc(page).release("libStoryUpdate", next);
    await expect(
      page.locator("dialog[open]").last().locator("[data-presentation]"),
    ).toBeVisible();
    // Có kết quả rồi thì Esc đóng lại được.
    await page.keyboard.press("Escape");
    await expect(page.locator("dialog[open]")).toHaveCount(layers - 1);
  });
}

test("B58-1 the zoom icon shows on hover and on focus", async ({ page }) => {
  await open(page, STORY_URL);
  await setCover(page, 3);
  const zoom = viewCover(page).locator(".zoom");
  await page.getByRole("heading", { level: 1 }).focus();
  await page.evaluate(() => document.activeElement.blur());
  await page.mouse.move(0, 0);
  await expect(zoom).toHaveCSS("opacity", "0");
  await viewCover(page).hover();
  await expect(zoom).toHaveCSS("opacity", "1");
  await page.mouse.move(0, 0);
  await expect(zoom).toHaveCSS("opacity", "0");
  await page.keyboard.press("Tab");
  while (!(await viewCover(page).evaluate((n) => n === document.activeElement)))
    await page.keyboard.press("Tab");
  await expect(zoom).toHaveCSS("opacity", "1");
});

for (const [name, url, title, crumb] of [
  ["story", STORY_URL, STORY.title, `Thư viện › ${STORY.title}`],
  ["volume", VOLUME_URL, "Quyển 1", /.+ › Quyển 1$/],
]) {
  test(`B58-1 ${name} dialog names its target, preview first`, async ({
    page,
  }) => {
    await open(page, url);
    await addCover(page).click();
    const box = page.getByRole("dialog", {
      name: `Ảnh bìa · ${title}`,
      exact: true,
    });
    await expect(box).toBeVisible();
    await expect(box.locator(".crumb")).toHaveText(crumb);
    // Chưa có bìa và chưa chọn ảnh: bìa mặc định mang tên (A21 `.cvp`).
    await expect(box.locator("figure b")).toHaveText(title);
    const preview = await box.locator("figure").boundingBox();
    const source = await box.getByRole("radiogroup").boundingBox();
    expect(preview.x + preview.width).toBeLessThan(source.x);
    await thumbs(page).first().click();
    await expect(box.locator("figure b")).toHaveCount(0);
  });
}

test("B58-1 the chosen image stands out in forced colors", async ({ page }) => {
  await page.emulateMedia({ forcedColors: "active" });
  await open(page, STORY_URL);
  await addCover(page).click();
  await thumbs(page).first().click();
  const border = (index) =>
    thumbs(page)
      .nth(index)
      .evaluate((node) => getComputedStyle(node).borderTopColor);
  expect(await border(0)).not.toBe(await border(1));
});

test("B58-1 the dialog previews the current cover until a new one is chosen", async ({
  page,
}) => {
  await open(page, STORY_URL);
  await setCover(page, 3);
  await viewCover(page).click();
  await button(page, "Đổi ảnh…").click();
  await expect(
    page.getByRole("img", { name: "Xem trước ảnh bìa" }),
  ).toBeVisible();
  await expect(button(page, "Lưu")).toBeDisabled();
});

for (const [shape, number, ratio] of [
  ["landscape", 1, 4],
  ["portrait", 2, 0.25],
]) {
  for (const width of [1000, 360]) {
    test(
      `B58-2 ${shape} image fits a ${width} × 600 window`,
      { tag: width === 360 ? [] : "@lap" },
      async ({ page }) => {
        await page.setViewportSize({ width: 1000, height: 600 });
        await open(page, STORY_URL);
        await setCover(page, number);
        await page.setViewportSize({ width, height: 600 });
        await viewCover(page).click();
        await expect(viewerImage(page)).toBeVisible();
        const seen = await viewerImage(page).evaluate((image) => {
          const { left, top, right, bottom } = image.getBoundingClientRect();
          const viewer = image.closest("dialog");
          return {
            left,
            top,
            right,
            bottom,
            scrolls: [
              viewer,
              document.querySelector("[data-scroll-pane]"),
            ].some(
              (node) =>
                node.scrollWidth > node.clientWidth ||
                (node === viewer && node.scrollHeight > node.clientHeight),
            ),
          };
        });
        expect(seen.left).toBeGreaterThanOrEqual(0);
        expect(seen.top).toBeGreaterThanOrEqual(0);
        expect(seen.right).toBeLessThanOrEqual(width);
        expect(seen.bottom).toBeLessThanOrEqual(600);
        const shown = (seen.right - seen.left) / (seen.bottom - seen.top);
        expect(Math.abs(shown / ratio - 1)).toBeLessThan(0.02);
        expect(seen.scrolls).toBe(false);
        await expect(
          dialog(page).getByRole("button", { name: "Đóng" }),
        ).toBeInViewport({ ratio: 1 });
      },
    );
  }
}

test("B58-3 volume covers on the story page open the volume", async ({
  page,
}) => {
  await open(page, VOLUME_URL);
  await setCover(page, 3);
  await page.getByRole("link", { name: /^(← |Về )/ }).click();
  const small = page.getByRole("link", { name: /^Mở trang Quyển 1/ });
  // Ảnh chỉ tải khi vào khung nhìn; hàng tab đẩy mục Quyển xuống dưới mép (phiếu P-F18).
  await small.scrollIntoViewIfNeeded();
  await expect(small.locator("img")).toBeVisible();
  await expect(small).toHaveText("");
  await page.getByText("Lưới", { exact: true }).click();
  await small.scrollIntoViewIfNeeded();
  await expect(small.locator("img")).toBeVisible();
  await expect(small).toHaveText("");
  await small.click();
  await expect(page).toHaveURL(new RegExp(`volume/${VOLUME.volume_id}`));
  await expect(page.getByRole("dialog")).toHaveCount(0);
});

test("B58-4 grid loads 24 images, then the rest once per scroll", async ({
  page,
}) => {
  await open(page, STORY_URL, "?images=30");
  await addCover(page).click();
  await expect(thumbs(page)).toHaveCount(24);
  await ipc(page).hold("libImageList", 2);
  await scrollToEnd(page);
  await expect.poll(() => ipc(page).held()).toHaveLength(1);
  // Hai tín hiệu cuộn liền nhau chỉ gửi một lượt.
  await grid(page).evaluate((node) => {
    node.dispatchEvent(new Event("scroll"));
    node.dispatchEvent(new Event("scroll"));
  });
  expect(await calls(page, "libImageList")).toHaveLength(2);
  await ipc(page).release("libImageList", 2);
  await expect(thumbs(page)).toHaveCount(30);
  expect(new Set(await thumbs(page).allTextContents()).size).toBe(30);
  await scrollToEnd(page);
  expect((await calls(page, "libImageList")).map((req) => req.offset)).toEqual([
    0, 24,
  ]);

  // Lọc phân biệt dấu và tải lại từ đầu.
  await page.getByRole("textbox", { name: "Lọc theo tên" }).fill("cau");
  await expect(
    page.getByText("Không có ảnh nào khớp tên này.", { exact: true }),
  ).toBeVisible();
  await page.getByRole("textbox", { name: "Lọc theo tên" }).fill("cầu");
  await expect(thumbs(page)).toHaveCount(10);
  expect((await calls(page, "libImageList")).at(-1).offset).toBe(0);
});

test("B58-4 a failed page keeps loaded images and can be retried", async ({
  page,
}) => {
  await open(page, STORY_URL, "?images=30");
  await ipc(page).fail("libImageList", 2, "db.busy");
  await addCover(page).click();
  await expect(thumbs(page)).toHaveCount(24);
  await scrollToEnd(page);
  await expect(grid(page).locator("[data-presentation]")).toBeVisible();
  await expect(thumbs(page)).toHaveCount(24);
  // Cuộn tiếp không tự gửi lại lượt lỗi.
  await grid(page).evaluate((node) => node.dispatchEvent(new Event("scroll")));
  expect(await calls(page, "libImageList")).toHaveLength(2);
  await button(page, "Thử lại").click();
  await expect(thumbs(page)).toHaveCount(30);
});

test("B58-4 a late result of an old filter is dropped", async ({ page }) => {
  await open(page, STORY_URL, "?images=30");
  await addCover(page).click();
  await expect(thumbs(page)).toHaveCount(24);
  await ipc(page).hold("libImageList", 2);
  const filter = page.getByRole("textbox", { name: "Lọc theo tên" });
  await filter.fill("tháp");
  await filter.fill("cầu");
  await expect(thumbs(page)).toHaveCount(10);
  await ipc(page).release("libImageList", 2);
  await expect
    .poll(async () =>
      (await ipc(page).calls())
        .filter((call) => call.command === "libImageList")
        .every((call) => call.done),
    )
    .toBe(true);
  await expect(thumbs(page).first()).toContainText("Cầu Bến Gió");
  await expect(thumbs(page)).toHaveCount(10);
});

test("B58-4 an imported image restarts the grid without duplicates", async ({
  page,
}) => {
  await open(page, STORY_URL, "?images=30");
  await addCover(page).click();
  await expect(thumbs(page)).toHaveCount(24);
  await page.getByRole("radio", { name: "Từ máy" }).click();
  await button(page, "Chọn tệp…").click();
  await page.getByRole("radio", { name: "Thư viện ảnh" }).click();
  await expect(thumbs(page)).toHaveCount(24);
  await expect(thumbs(page).first()).toContainText(" 31");
  await scrollToEnd(page);
  await expect(thumbs(page)).toHaveCount(31);
  expect(new Set(await thumbs(page).allTextContents()).size).toBe(31);
});

test("B58-5 cancelling at every step never changes the cover", async ({
  page,
}) => {
  await open(page, STORY_URL, "?images=3&image-picker=cancel");
  await addCover(page).click();
  await button(page, "Hủy").click();
  await addCover(page).click();
  await thumbs(page).first().click();
  await page.keyboard.press("Escape");
  await addCover(page).click();
  // Mở lại thì lựa chọn cũ đã bỏ.
  await expect(button(page, "Lưu")).toBeDisabled();
  await page.getByRole("radio", { name: "Từ máy" }).click();
  await button(page, "Chọn tệp…").click();
  await expect.poll(() => calls(page, "libImageImport")).toHaveLength(1);
  await expect(page.locator("[data-presentation]")).toHaveCount(0);
  await expect(button(page, "Lưu")).toBeDisabled();
  await button(page, "Hủy").click();
  await expect(addCover(page)).toBeFocused();
  expect(await calls(page, "libStoryUpdate")).toHaveLength(0);
});

test("B58-5 import errors use their sentence and retry keeps the operation", async ({
  page,
}) => {
  await open(page, STORY_URL);
  await addCover(page).click();
  await page.getByRole("radio", { name: "Từ máy" }).click();
  const sentences = [
    [
      "input.invalid",
      "Không đọc được tệp này. Hãy chọn ảnh PNG, JPG, WebP hoặc GIF.",
      "Chọn tệp…",
    ],
    [
      "input.too_large",
      "Ảnh quá lớn. Hãy chọn ảnh không quá 20 MB và mỗi cạnh không quá 12.000 điểm ảnh.",
      "Chọn tệp khác…",
    ],
  ];
  for (const [index, [code, sentence, press]] of sentences.entries()) {
    await ipc(page).fail("libImageImport", index + 1, code);
    await button(page, press).click();
    await expect(page.locator("[data-presentation]")).toContainText(sentence);
    await expect(button(page, "Thử lại")).toHaveCount(0);
  }
  await ipc(page).fail("libImageImport", 3, "db.busy");
  await button(page, "Chọn tệp khác…").click();
  await button(page, "Thử lại").click();
  await expect(
    page.getByRole("img", { name: "Xem trước ảnh bìa" }),
  ).toBeVisible();
  const ids = (await calls(page, "libImageImport")).map((req) => req.op_id);
  expect(ids[3]).toBe(ids[2]);
  expect(new Set(ids).size).toBe(3);
  expect(await calls(page, "libStoryUpdate")).toHaveLength(0);
});

test("B58-6 an unreadable cover falls back and the page still works", async ({
  page,
}) => {
  // Truyện mẫu đầu có mã bìa nhưng không có ảnh: đọc trả `io.unreadable`.
  await open(page, `#/story/${workspace.stories[0].story_id}`);
  await expect.poll(() => calls(page, "libImageRead")).toHaveLength(1);
  await viewCover(page).click();
  await expect(viewerImage(page)).toHaveCount(0);
  await button(page, "Đổi ảnh…").click();
  await thumbs(page).first().click();
  await button(page, "Lưu").click();
  await expect(viewerImage(page)).toBeVisible();
});

test("B58-6 read-only vault can view but not change a cover", async ({
  page,
}) => {
  await open(
    page,
    `#/story/${workspace.stories[0].story_id}`,
    "?vault=read-only",
  );
  await viewCover(page).click();
  await expect(
    dialog(page).getByRole("button", { name: "Đóng" }),
  ).toBeFocused();
  await expect(button(page, "Đổi ảnh…")).toHaveCount(0);
  await open(page, STORY_URL, "?vault=read-only");
  await expect(addCover(page)).toHaveCount(0);
});

test("B58-6 untyped blobs of the four formats decode", async ({ page }) => {
  await open(page, STORY_URL);
  for (const file of [
    "alpha.png",
    "portrait.jpg",
    "alpha.webp",
    "motion.gif",
  ]) {
    const bytes = await readFile(
      new URL(`./fixtures/p-b58/${file}`, import.meta.url),
    );
    const width = await page.evaluate(async (data) => {
      const url = URL.createObjectURL(new Blob([new Uint8Array(data)]));
      const image = new Image();
      image.src = url;
      await image.decode();
      URL.revokeObjectURL(url);
      return image.naturalWidth;
    }, Array.from(bytes));
    expect(width).toBeGreaterThan(0);
  }
});

test("B58-6 grid reads only visible images, one at a time, and frees them", async ({
  page,
}) => {
  await open(page, STORY_URL, "?images=30");
  await ipc(page).hold("libImageRead", 1);
  await addCover(page).click();
  await expect(thumbs(page)).toHaveCount(24);
  await expect.poll(() => ipc(page).held()).toHaveLength(1);
  expect(await calls(page, "libImageRead")).toHaveLength(1);
  await ipc(page).release("libImageRead", 1);
  await expect(thumbs(page).first().locator("img")).toBeVisible();
  const visible = await thumbs(page).evaluateAll((nodes) => {
    const area = nodes[0].parentElement.getBoundingClientRect();
    return nodes.filter((node) => {
      const frame = node.querySelector(".frame").getBoundingClientRect();
      return frame.bottom > area.top && frame.top < area.bottom;
    }).length;
  });
  expect(visible).toBeLessThan(24);
  await expect.poll(() => liveUrls(page)).toBe(visible);
  expect(await calls(page, "libImageRead")).toHaveLength(visible);
  await scrollToEnd(page);
  await expect(thumbs(page).first().locator("img")).toHaveCount(0);
  await page.keyboard.press("Escape");
  await expect.poll(() => liveUrls(page)).toBe(0);
});

test("B58-6 a shelf of 48 covers reads only those in view", async ({
  page,
}) => {
  // Bản mẫu chỉ ghi trạng thái sau một mutation.
  await open(page, STORY_URL);
  await setCover(page, 3);
  // Nhân Truyện mẫu thành 48, mỗi Truyện một bìa, rồi mở lại.
  await page.evaluate((asset) => {
    for (const [key, text] of Object.entries({ ...sessionStorage })) {
      let state;
      try {
        state = JSON.parse(text);
      } catch {
        continue;
      }
      if (!Array.isArray(state?.stories) || !state.images) continue;
      const first = state.stories[1];
      state.stories = Array.from({ length: 48 }, () => {
        const copy = structuredClone(first);
        copy.story.story_id = crypto.randomUUID();
        copy.story.cover_asset_id = asset;
        return copy;
      });
      sessionStorage.setItem(key, JSON.stringify(state));
    }
  }, ASSET(3));
  await page.goto("/?images=3#/");
  await page.reload();
  const cards = page.locator("[data-story-id]");
  await page.getByRole("combobox", { name: /^Mỗi trang/ }).click();
  await page.getByRole("option", { name: "48 mục" }).click();
  await expect(cards).toHaveCount(48);
  // Nút cỡ trang ở cuối trang nên thẻ đầu đang ngoài tầm nhìn.
  await cards.first().scrollIntoViewIfNeeded();
  await expect(cards.first().locator("img")).toBeVisible();
  await expect
    .poll(async () => (await liveUrls(page)) > 0 && (await liveUrls(page)) < 48)
    .toBe(true);
  expect((await calls(page, "libImageRead")).length).toBeLessThan(48);
  await cards.first().click();
  await expect(viewCover(page)).toBeVisible();
  // Rời Thư viện chỉ còn URL của bìa trang Truyện.
  await expect.poll(() => liveUrls(page)).toBeLessThanOrEqual(1);
});
