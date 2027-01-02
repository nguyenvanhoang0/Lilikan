// nhóm: search
// Phiếu P-F43: chọn được Truyện để tìm, đọc được đoạn trước và sau, có lối sang Ý tưởng và Wiki.
import { expect, test } from "@playwright/test";
import {
  freezePageClock,
  installSampleHook,
  sampleIpc,
} from "./support/sample-ipc.js";

const queryBox = (page) => page.getByRole("searchbox", { name: "Truy vấn" });
const list = (page) =>
  page.getByRole("region", { name: "Kết quả tìm", exact: true });
const rows = (page) => list(page).locator("[data-search-result]");
const preview = (page) =>
  page.getByRole("region", { name: "Xem nhanh", exact: true });
const paragraphs = (page) =>
  preview(page).locator(
    "[data-current-segment], [data-beside], [data-preview-gap]",
  );
const button = (scope, name) => scope.getByRole("button", { name });
const scopeBox = (page) =>
  page.getByRole("combobox", { name: "Trong", exact: true });
const choices = (page) =>
  page.getByRole("listbox", { name: "Trong" }).getByRole("option");

async function open(page, options = "", query = "ông Sáu") {
  await page.addInitScript(installSampleHook);
  await page.goto(`/${options}#/search`);
  if (query) await queryBox(page).fill(query);
}

test("rows 1 and 1b: volumes sit one step in, under the chosen story only", async ({
  page,
}) => {
  await open(page);
  await scopeBox(page).click();
  await expect(choices(page).nth(0)).toHaveText(/^\s*Truyện · Mùa gió chướng/);
  await expect(choices(page).nth(1)).toHaveText(/^\s*Quyển ·/);
  await expect(choices(page).nth(2)).toHaveText(/^\s*Quyển · Quyển 1/);
  await expect(choices(page).nth(3)).toHaveText(/^\s*Truyện ·/);
  const left = (index) =>
    choices(page)
      .nth(index)
      .locator(".text > span")
      .first()
      .evaluate((node) => node.getBoundingClientRect().left);
  expect((await left(1)) - (await left(0))).toBe(16);
  expect(await left(3)).toBe(await left(0));
  await choices(page).nth(3).click();
  await expect(scopeBox(page)).not.toHaveText(/Mùa gió chướng/);
  await expect(page.getByText(/^\s*Không có đoạn hay hồ sơ/)).toBeVisible();
  await scopeBox(page).click();
  await expect(choices(page).filter({ hasText: /^\s*Quyển/ })).toHaveCount(0);
});

test("row 1b: the partial note stops advising a narrower scope once there is none", async ({
  page,
}) => {
  await open(page, "?search_size=large", "Hạnh");
  await expect(
    page.getByText(/^\s*Đang hiện 100 trên 361 đoạn.*phạm vi hẹp hơn/),
  ).toBeVisible();
  await scopeBox(page).click();
  await choices(page).nth(1).click();
  await expect(
    page.getByText(
      /^\s*Đang hiện 100 trên \d+ đoạn\. Gõ thêm chữ để xem hết\.\s*$/,
    ),
  ).toBeVisible();
});

test("rows 5 to 7: real neighbours, no blank ones, and a mark where text is skipped", async ({
  page,
}) => {
  await open(page, "", "người giữ bến");
  // Một chỗ khớp ở đoạn 2: một đoạn trước, hai đoạn sau.
  await expect(paragraphs(page)).toHaveText([
    /Ông Sáu đứng đợi bên cầu/,
    /Ông Sáu nghe người giữ bến gọi/,
    /Đến tối, chú Sáu/,
    /Dưới bến, ông ông/,
  ]);
  await expect(preview(page).locator("[data-beside]")).toHaveCount(3);
  await expect(preview(page).locator("[data-current-segment]")).toHaveText(
    /nghe người giữ bến/,
  );
  const color = (selector) =>
    preview(page)
      .locator(selector)
      .first()
      .evaluate((node) => getComputedStyle(node).color);
  expect(await color("[data-beside]")).not.toBe(
    await color("[data-current-segment]"),
  );
});

test("row 5: hits far apart are separated by the number of the next one", async () => {
  const { previewPassages, readPassages } =
    await import("../src/lib/features/search/passages.ts");
  const text = (value) => ({
    type: "paragraph",
    content: value ? [{ type: "text", text: value }] : [],
  });
  const content = {
    type: "doc",
    content: Array.from({ length: 40 }, (_, index) =>
      // Đoạn 5 trống, đoạn 6 là danh sách hai mục.
      index === 5
        ? {
            type: "bulletList",
            content: ["mục một", "mục hai"].map((item) => ({
              type: "listItem",
              content: [text(item)],
            })),
          }
        : text(index === 4 ? "" : `đoạn ${index + 1}`),
    ),
  };
  const hit = (index) => ({
    hit: {
      segment_key: `/content/${index}`,
      excerpt: `đoạn ${index + 1}`,
      match_utf16: [0, 4],
    },
  });
  const passages = readPassages(content);
  const shown = (hits, position, read = passages) =>
    previewPassages(hits, position, read).map(({ text, gapBefore }) =>
      gapBefore === null ? text : `⋯${gapBefore} ${text}`,
    );
  expect(shown([hit(0), hit(3), hit(32)], 1)).toEqual([
    "đoạn 1",
    "đoạn 2",
    "đoạn 3",
    "đoạn 4",
    "mục một",
    "mục hai",
    "⋯33 đoạn 33",
  ]);
  expect(shown([hit(39)], 0)).toEqual(["đoạn 38", "đoạn 39", "đoạn 40"]);
  expect(shown([hit(0)], 0)).toEqual(["đoạn 1", "đoạn 2", "đoạn 3"]);
  // Chưa đọc được mốc: chỉ có đoạn khớp, dấu ngăn vẫn đúng.
  expect(shown([hit(0), hit(32)], 0, [])).toEqual(["đoạn 1", "⋯33 đoạn 33"]);
});

test("row 6: a revision that cannot be read keeps the excerpt and only hides neighbours", async ({
  page,
}) => {
  await open(page, "?search_target=pruned", "người giữ bến");
  await expect(preview(page).locator("[data-current-segment]")).toHaveText(
    /nghe người giữ bến/,
  );
  await expect(preview(page).locator("[data-beside]")).toHaveCount(0);
  const ipc = sampleIpc(page.evaluate.bind(page));
  const reads = (await ipc.calls()).filter(
    ({ command }) => command === "verRevisionGet",
  );
  // Đọc theo kết quả đang chọn, không đọc cho cả danh sách.
  expect(reads).toHaveLength(1);
});

test("row 8: title matches stay on top of every page and out of the numbers", async ({
  page,
}) => {
  await open(page, "?search_size=titles", "Hạnh");
  const titles = list(page).getByRole("region", { name: "Khớp ở tên" });
  await expect(titles.locator("[data-search-result]")).toHaveCount(10);
  await expect(rows(page).first()).toContainText("Khớp tên Chương");
  await page.getByRole("radio", { name: "Nâng cao" }).check();
  for (const unit of ["Đoạn", "Chương"]) {
    await page.getByRole("radio", { name: unit, exact: true }).check();
    await expect(titles.locator("[data-search-result]")).toHaveCount(10);
    await expect(rows(page).first()).toContainText("Khớp tên Chương");
  }
  await page.getByRole("radio", { name: "Đoạn", exact: true }).check();
  // 90 đoạn thật, không tính 10 dòng khớp tên.
  await expect(page.locator(".pager .summary")).toHaveText("1–25");
  await page.getByRole("button", { name: /Trang sau/ }).click();
  await expect(page.locator(".pager .summary")).toHaveText("26–50");
  await expect(titles.locator("[data-search-result]")).toHaveCount(10);
  await titles.locator("[data-search-result]").first().click();
  await expect(preview(page).locator("[data-current-segment]")).toHaveText(
    /Chương 1/,
  );
});

test("row 8b: a stuck index says so with the old results, then the note leaves by itself", async ({
  page,
}) => {
  await freezePageClock(page);
  await open(page, "?search_index=stalled");
  const note = page.getByText(
    "Chỉ mục chưa cập nhật được, kết quả có thể thiếu chữ mới",
    { exact: true },
  );
  await expect(note).toBeVisible();
  await expect(note.getByRole("button")).toHaveCount(0);
  await expect(rows(page).first()).toBeVisible();
  const ipc = sampleIpc(page.evaluate.bind(page));
  const reads = async () =>
    (await ipc.calls()).filter(({ command }) => command === "searchStatus")
      .length;
  const before = await reads();
  await page.clock.runFor(4000);
  expect(await reads()).toBe(before);
  await page.clock.runFor(1500);
  await expect(note).toHaveCount(0);
  await expect(page.locator("[data-index-status]")).toHaveText(
    "Chỉ mục đã cập nhật",
  );
});

test("row 9: nothing found says where it has not looked; tools that are off are not offered", async ({
  page,
}) => {
  await open(page, "", "hải đăng xa");
  await expect(
    page.getByText(
      "Mới tìm trong bản hiện tại của các Chương và bản thảo; chưa tìm trong bản cũ.",
      { exact: true },
    ),
  ).toBeVisible();
  const ipc = sampleIpc(page.evaluate.bind(page));
  await expect
    .poll(async () =>
      (await ipc.calls()).some(({ command }) => command === "cfgScopeGet"),
    )
    .toBe(true);
  await expect(button(list(page), /^Tìm trong/)).toHaveCount(0);
});

test("row 9: Ideas and Wiki open on the words carried over", async ({
  page,
}) => {
  await page.addInitScript(installSampleHook);
  await page.goto("/#/p/wiki?q=h%E1%BA%A3i%20%C4%91%C4%83ng");
  const wiki = page.getByRole("tabpanel").locator(".search input").first();
  await expect(wiki).toHaveValue("hải đăng");
  // Dùng xong thì địa chỉ không giữ câu, để quay lại vẫn gặp bộ lọc vừa sửa.
  await expect(page).toHaveURL(/#\/library\?tab=wiki$/);
  await page.goto("/#/p/ideas?q=h%E1%BA%A3i%20%C4%91%C4%83ng");
  const ideas = page.locator("[data-search] input").first();
  await expect(ideas).toHaveValue("hải đăng");
  await expect(page).toHaveURL(/#\/library\?tab=ideas$/);
  const ipc = sampleIpc(page.evaluate.bind(page));
  const listed = async () =>
    (await ipc.calls()).filter(({ command }) => command === "ideaList").length;
  const before = await listed();
  await ideas.fill("bến");
  await expect.poll(listed).toBeGreaterThan(before);
  await page
    .getByRole("navigation", { name: "Điều hướng chính" })
    .getByRole("link", { name: "Thư viện", exact: true })
    .click();
  await expect(ideas).toHaveCount(0);
  await page.goBack();
  await expect(ideas).toBeVisible();
  // Trang nhớ bộ lọc trong phiên (phiếu P-E79), nên gặp lại câu vừa sửa.
  await expect(ideas).toHaveValue("bến");
});
