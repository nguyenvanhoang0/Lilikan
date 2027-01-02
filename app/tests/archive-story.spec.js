import { expect, test } from "@playwright/test";
import { PARAMS } from "../src/lib/types/gen/params.ts";
import { pageWidth } from "./support/page-scroll.js";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

// Lưu trữ Chương, bản thảo và cả Quyển từ trang Truyện, trang Quyển (phiếu P-E33), trên bộ lệnh mẫu.
const SAMPLE_KEY = "lilikan.sample";
const STORY = "e3300000-0000-4000-8000-000000000001";
const CONTEXT = "e3300000-0000-4000-8000-000000000002";
const id = (group, number) =>
  `e3300000-0000-4000-800${group}-${String(number).padStart(12, "0")}`;
const volumeId = (number) => id(1, number);
const chapterId = (number) => id(2, number);
const docId = (number) => id(3, number);
const draftId = (number) => id(4, number);

test.describe.configure({ mode: "parallel" });
test.beforeEach(async ({ page }) => {
  await page.addInitScript(installSampleHook);
});

const ipc = (page) => sampleIpc((run, arg) => page.evaluate(run, arg));
const calls = async (page, command) =>
  (await ipc(page).calls())
    .filter((call) => call.command === command)
    .map((call) => call.req);

const doc = (extra = {}) => ({
  context_id: CONTEXT,
  version_id: "v",
  revision_id: "r",
  content: { type: "doc", content: [{ type: "paragraph" }] },
  ...extra,
});

// `chapters`: Quyển chứa của Chương 1, 2, 3… (0 là ngoài Quyển). `drafts`: Quyển chứa của từng bản thảo.
// `attached`: số mục đi kèm theo số Chương.
async function seed(
  page,
  { volumes = [], chapters = [], drafts = [], attached = {} },
) {
  const state = {
    stories: [
      {
        story: {
          story_id: STORY,
          title: "Mùa gió chướng",
          description: null,
          cover_asset_id: null,
          created_utc_ms: 1,
          updated_utc_ms: 1,
        },
        context_id: CONTEXT,
        volumes: volumes.map((title, index) => ({
          volume_id: volumeId(index + 1),
          title,
          cover_asset_id: null,
        })),
        genre: null,
        word_count: null,
      },
    ],
    chapters: chapters.map((volume, index) => ({
      chapter_id: chapterId(index + 1),
      story_id: STORY,
      volume_id: volume === 0 ? null : volumeId(volume),
      title: `Tên ${index + 1}`,
      kind_id: "main",
      position_no: index + 1,
      chapter_no: index + 1,
      sort_key: String(index + 1).padStart(8, "0"),
      doc_id: docId(index + 1),
      ...(attached[index + 1] ? { attached: attached[index + 1] } : {}),
    })),
    docs: Object.fromEntries([
      ...chapters.map((_, index) => [docId(index + 1), doc()]),
      ...drafts.map((volume, index) => [
        draftId(index + 1),
        doc({
          title: `Nháp ${index + 1}`,
          updated_utc_ms: 1000 - index,
          draft: { volume_id: volume === 0 ? null : volumeId(volume) },
        }),
      ]),
    ]),
    ops: {},
    doc_points: {},
    space_point: null,
    diagnostics: [],
  };
  await page.addInitScript(
    ({ key, value }) => {
      if (!sessionStorage.getItem(key)) sessionStorage.setItem(key, value);
    },
    { key: SAMPLE_KEY, value: JSON.stringify(state) },
  );
}

const STORY_URL = `/#/story/${STORY}`;
const volumeUrl = (number) => `${STORY_URL}/volume/${volumeId(number)}`;
const ARCHIVE_URL = "/#/p/archive";
async function open(page, url, search = "") {
  await page.goto(url.replace("/#", `/${search}#`));
  await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
}
const go = (page, url) =>
  page.evaluate((hash) => (location.hash = hash), url.slice(1));

const row = (page, title) =>
  page.locator("[data-chapter]").filter({ hasText: title });
const names = (page) => page.locator("[data-chapter]").getByRole("link");
const more = (page, title) => row(page, title).locator("[data-more] button");
const item = (page, name) => page.getByRole("menuitem", { name, exact: true });
const button = (root, name) => root.getByRole("button", { name, exact: true });
const dialog = (page) => page.getByRole("dialog");
const toast = (page) => page.locator("[data-toast]");
const undo = (page) => button(toast(page), "Hoàn tác");
const archived = (page) =>
  page.getByRole("list", { name: "Mục trong Lưu trữ" }).getByRole("listitem");
const volumeMenu = (page, number) => button(page, `Lệnh của Quyển ${number}`);
const draftRow = (page, title) =>
  page.getByRole("listitem").filter({ hasText: title });

async function archiveChapter(page, title) {
  await more(page, title).click();
  await item(page, "Lưu trữ").click();
}
async function archiveVolume(page, number) {
  await volumeMenu(page, number).click();
  await item(page, "Lưu trữ cả Quyển…").click();
}

// Quyển 1 giữ Chương 1–11, Quyển 2 giữ Chương 12–14.
const TWO_VOLUMES = {
  volumes: ["Đầu mùa", "Gió chướng"],
  chapters: [...Array.from({ length: 11 }, () => 1), 2, 2, 2],
  attached: { 12: { docs: 2, notes: 3, versions: 4 } },
};

test("chapter 12 goes with its drafts, notes and versions, and comes back in place", async ({
  page,
}) => {
  await seed(page, TWO_VOLUMES);
  await open(page, volumeUrl(2));
  await archiveChapter(page, "Tên 12");
  const box = dialog(page);
  await expect(
    box.getByRole("heading", {
      name: "Lưu trữ Chương 12 · Tên 12 và 9 mục đi kèm?",
    }),
  ).toBeVisible();
  await expect(box.getByRole("listitem")).toHaveText([
    /Bản thảo cấu thành Chương\s*2/,
    /Ghi chú của Chương\s*3/,
    /Phiên bản\s*4/,
  ]);
  await expect(box).toContainText("Mùa gió chướng › Quyển 2");
  await expect(button(box, "Hủy")).toBeFocused();
  expect(await calls(page, "vaultArchive")).toEqual([]);
  await button(box, "Lưu trữ 10 mục").click();
  await expect(toast(page)).toContainText(
    "Đã lưu trữ Chương 12 · Tên 12 và 9 mục đi kèm.",
  );
  await expect(names(page)).toHaveText(["Tên 13", "Tên 14"]);
  await expect(row(page, "Tên 13").locator(".number")).toHaveText("12");
  await expect(more(page, "Tên 13")).toBeFocused();
  expect(await calls(page, "vaultArchive")).toEqual([
    {
      op_id: expect.any(String),
      object_id: chapterId(12),
      undo_of_op_id: null,
    },
  ]);

  await undo(page).click();
  await expect(toast(page)).toContainText(
    "Đã hoàn tác. «Tên 12» trở lại Quyển 2 · Gió chướng.",
  );
  await expect(names(page)).toHaveText(["Tên 12", "Tên 13", "Tên 14"]);
  await expect(more(page, "Tên 12")).toBeFocused();
  expect(await calls(page, "vaultRestore")).toEqual([
    {
      op_id: expect.any(String),
      object_id: chapterId(12),
      outside_volume: false,
    },
  ]);
});

test("the archive page opens at the item and counts the same attached items", async ({
  page,
}) => {
  await seed(page, TWO_VOLUMES);
  await open(page, volumeUrl(2));
  await archiveChapter(page, "Tên 12");
  await button(dialog(page), "Lưu trữ 10 mục").click();
  await button(toast(page), "Xem trong Lưu trữ").click();
  await expect(page).toHaveURL(new RegExp(`focus=${chapterId(12)}`));
  await expect(archived(page)).toHaveCount(1);
  await expect(archived(page).first()).toHaveAttribute(
    "data-highlighted",
    /.*/,
  );
  await button(archived(page), "Khôi phục Chương 12 · Tên 12").click();
  await expect(toast(page)).toContainText(
    "Đã khôi phục Chương 12 · Tên 12 và 9 mục đi kèm",
  );
});

test("a chapter with nothing extra goes at once, and a double click writes once", async ({
  page,
}) => {
  await seed(page, { chapters: [0, 0] });
  await open(page, STORY_URL);
  await ipc(page).hold("vaultArchive", 1);
  await archiveChapter(page, "Tên 1");
  await archiveChapter(page, "Tên 1");
  await expect.poll(() => ipc(page).held()).toHaveLength(1);
  await ipc(page).release("vaultArchive", 1);
  await expect(toast(page)).toContainText("Đã lưu trữ Chương 1 · Tên 1.");
  await expect(names(page)).toHaveText(["Tên 2"]);
  await expect(dialog(page)).toHaveCount(0);
  expect(await calls(page, "vaultArchive")).toHaveLength(1);
});

test("archiving the last chapter leaves the empty state and focuses its heading", async ({
  page,
}) => {
  await seed(page, { chapters: [0] });
  await open(page, STORY_URL);
  await archiveChapter(page, "Tên 1");
  await expect(names(page)).toHaveCount(0);
  await expect(page.getByText("Chưa có Chương ngoài Quyển.")).toBeVisible();
  await expect(
    page.getByRole("heading", { name: "Chương ngoài Quyển" }),
  ).toBeFocused();
});

test("undo says so when the volume has been archived meanwhile", async ({
  page,
}) => {
  await seed(page, { volumes: ["Một"], chapters: [1, 1] });
  await open(page, volumeUrl(1));
  await archiveChapter(page, "Tên 1");
  await expect(names(page)).toHaveText(["Tên 2"]);
  await ipc(page).hold("vaultRestore", 1);
  await undo(page).click();
  await expect.poll(() => ipc(page).held()).toHaveLength(1);
  await archiveVolume(page, 1);
  await button(dialog(page), "Lưu trữ 2 mục").click();
  await expect(page.getByText("Quyển 1 đang ở Lưu trữ.")).toBeVisible();
  await ipc(page).release("vaultRestore", 1);
  await expect(toast(page)).toContainText(
    "Không hoàn tác được vì mục này đã đổi ở nơi khác.",
  );
  await expect(undo(page)).toHaveCount(0);
  await expect(button(toast(page), "Xem trong Lưu trữ")).toBeVisible();
});

test("an undo that lost its answer is sent again with the same op_id", async ({
  page,
}) => {
  await seed(page, { chapters: [0, 0] });
  await open(page, STORY_URL);
  await archiveChapter(page, "Tên 1");
  // Kho đã ghi, chỉ mất câu trả lời.
  await ipc(page).fail("vaultRestore", 1, "op.timeout", { after: true });
  await undo(page).click();
  await expect(toast(page)).toContainText("Chưa hoàn tác được");
  // Chưa bấm lại, trang đã đọc lại và hiện Chương vừa trở lại.
  await expect(names(page)).toHaveText(["Tên 1", "Tên 2"]);
  await undo(page).click();
  await expect(toast(page)).toContainText("Đã hoàn tác.");
  await expect(names(page)).toHaveText(["Tên 1", "Tên 2"]);
  const [first, second] = await calls(page, "vaultRestore");
  expect(second).toEqual(first);
});

test("a volume whose undo lost its answer is shown again at once", async ({
  page,
}) => {
  await seed(page, { volumes: ["Một"], chapters: [1, 1] });
  await open(page, volumeUrl(1));
  await archiveVolume(page, 1);
  await button(dialog(page), "Lưu trữ 3 mục").click();
  await expect(page.getByText("Quyển 1 đang ở Lưu trữ.")).toBeVisible();
  await ipc(page).fail("vaultRestore", 1, "op.timeout", { after: true });
  await undo(page).click();
  await expect(toast(page)).toContainText("Chưa hoàn tác được");
  await expect(names(page)).toHaveText(["Tên 1", "Tên 2"]);
  await expect(undo(page)).toBeVisible();
});

test("an undo that never reached the vault leaves the page as it was", async ({
  page,
}) => {
  await seed(page, { chapters: [0, 0] });
  await open(page, STORY_URL);
  await archiveChapter(page, "Tên 1");
  await expect(names(page)).toHaveText(["Tên 2"]);
  await ipc(page).fail("vaultRestore", 1, "op.timeout");
  await undo(page).click();
  await expect(toast(page)).toContainText("Chưa hoàn tác được");
  await expect(names(page)).toHaveText(["Tên 2"]);
  await undo(page).click();
  await expect(names(page)).toHaveText(["Tên 1", "Tên 2"]);
});

test("undo returns a chapter next to the ones that moved meanwhile", async ({
  page,
}) => {
  await seed(page, { volumes: ["Một"], chapters: [1, 1, 1] });
  await open(page, volumeUrl(1));
  await archiveChapter(page, "Tên 1");
  await expect(names(page)).toHaveText(["Tên 2", "Tên 3"]);
  await ipc(page).hold("vaultRestore", 1);
  await undo(page).click();
  await more(page, "Tên 3").click();
  await item(page, "Lên").click();
  await button(dialog(page), "Áp thay đổi").click();
  await expect(names(page)).toHaveText(["Tên 3", "Tên 2"]);
  // Danh sách đổi trước khi lượt dời báo xong; nhả sớm hơn thì thông báo dời thay mất thông báo hoàn tác.
  await expect(toast(page)).toContainText("Đã đổi thứ tự");
  await ipc(page).release("vaultRestore", 1);
  await expect(toast(page)).toContainText("Đã hoàn tác.");
  await expect(names(page)).toHaveText(["Tên 1", "Tên 3", "Tên 2"]);
  await expect(more(page, "Tên 1")).toBeFocused();
});

test("P-F77 row 8c3: a silent core does not hold the archive write, and the retry is the same one", async ({
  page,
}) => {
  await page.clock.install();
  await seed(page, { chapters: [0, 0] });
  await open(page, STORY_URL);
  await ipc(page).hold("vaultArchive", 1);
  await archiveChapter(page, "Tên 1");
  await expect.poll(() => calls(page, "vaultArchive")).toHaveLength(1);
  await page.clock.fastForward(PARAMS.luu.cho_ket_qua_toi_da);
  await expect(dialog(page)).toContainText("mất quá nhiều thời gian");
  await expect(button(dialog(page), "Hủy")).toBeEnabled();
  await button(dialog(page), "Thử lại").click();
  await expect(names(page)).toHaveText(["Tên 2"]);
  const [first, second] = await calls(page, "vaultArchive");
  expect(second).toEqual(first);
});

test("a write that timed out is sent again with the same op_id", async ({
  page,
}) => {
  await seed(page, { chapters: [0, 0] });
  await open(page, STORY_URL);
  await ipc(page).fail("vaultArchive", 1, "op.timeout");
  await archiveChapter(page, "Tên 1");
  // Lỗi lần đầu mở hộp kèm lý do, Thử lại gửi lại đúng lượt đó.
  await ipc(page).fail("vaultArchive", 2, "op.timeout");
  await button(dialog(page).getByRole("alert"), "Thử lại").click();
  await expect.poll(() => calls(page, "vaultArchive")).toHaveLength(2);
  await button(dialog(page), "Hủy").click();
  await expect(dialog(page)).toHaveCount(0);
  await archiveChapter(page, "Tên 1");
  await expect(toast(page)).toContainText("Đã lưu trữ Chương 1 · Tên 1.");
  await expect(names(page)).toHaveText(["Tên 2"]);
  const ops = (await calls(page, "vaultArchive")).map((req) => req.op_id);
  expect(ops).toHaveLength(3);
  expect(new Set(ops).size).toBe(1);
});

test("nothing is archived while the attached items cannot be read", async ({
  page,
}) => {
  await seed(page, { ...TWO_VOLUMES });
  await open(page, volumeUrl(2));
  await ipc(page).fail("vaultArchivePreview", 1, "db.busy");
  await archiveChapter(page, "Tên 12");
  const box = dialog(page);
  await expect(box.getByRole("alert")).toContainText(
    "Chưa đọc được các mục đi cùng nên chưa lưu trữ.",
  );
  await expect(button(box, "Lưu trữ")).toBeDisabled();
  await button(box, "Thử lại").click();
  await expect(button(box, "Lưu trữ 10 mục")).toBeEnabled();
  expect(await calls(page, "vaultArchive")).toEqual([]);
});

test("a whole volume goes with its chapters and drafts, and comes back", async ({
  page,
}) => {
  await seed(page, { ...TWO_VOLUMES, drafts: [2] });
  await open(page, volumeUrl(2));
  await ipc(page).hold("vaultArchivePreview", 1);
  await archiveVolume(page, 2);
  const box = dialog(page);
  await expect(box.getByRole("status")).toBeVisible();
  await expect(button(box, "Lưu trữ Quyển")).toBeDisabled();
  await ipc(page).release("vaultArchivePreview", 1);
  await expect(
    box.getByRole("heading", {
      name: "Lưu trữ Quyển 2 · Gió chướng và 4 mục đi kèm?",
    }),
  ).toBeVisible();
  // Chương 12 có 2, 3, 4; Chương 13 và 14 mỗi Chương một bài, một phiên bản.
  await expect(box.getByRole("listitem")).toHaveText([
    /Chương\s*4 bản thảo cấu thành Chương · 3 ghi chú · 6 phiên bản\s*3/,
    /Bản thảo của Quyển\s*1/,
  ]);
  await button(box, "Lưu trữ 5 mục").click();
  await expect(toast(page)).toContainText(
    "Đã lưu trữ Quyển 2 · Gió chướng và 4 mục đi kèm.",
  );
  await expect(page.getByText("Quyển 2 đang ở Lưu trữ.")).toBeVisible();
  const see = page.locator("article").getByRole("button", {
    name: "Xem trong Lưu trữ",
  });
  await expect(see).toBeFocused();
  expect(await calls(page, "libVolumeDelete")).toEqual([
    {
      op_id: expect.any(String),
      story_id: STORY,
      volume_id: volumeId(2),
      context_id: null,
      mode: "archive",
    },
  ]);
  await undo(page).click();
  await expect(toast(page)).toContainText(
    "Đã hoàn tác. Quyển 2 trở lại Mùa gió chướng.",
  );
  await expect(names(page)).toHaveText(["Tên 12", "Tên 13", "Tên 14"]);
  await expect(draftRow(page, "Nháp 1")).toBeVisible();
  await expect(volumeMenu(page, 2)).toBeFocused();
  expect(await calls(page, "vaultRestore")).toMatchObject([
    { object_id: volumeId(2) },
  ]);
});

test("an empty volume is deleted for good, and the box and undo say so", async ({
  page,
}) => {
  await seed(page, { volumes: ["Trống"], chapters: [0] });
  await open(page, volumeUrl(1));
  await archiveVolume(page, 1);
  const box = dialog(page);
  await expect(
    box.getByRole("heading", { name: "Xóa Quyển 1 · Trống?" }),
  ).toBeVisible();
  await expect(box).toContainText("bị xóa hẳn, không vào Lưu trữ");
  await button(box, "Xóa Quyển").click();
  await expect(toast(page)).toContainText("Đã xóa Quyển 1 · Trống.");
  await expect(button(toast(page), "Xem trong Lưu trữ")).toHaveCount(0);
  await expect(page.getByText("Quyển 1 đã được xóa.")).toBeVisible();
  await undo(page).click();
  await expect(toast(page)).toContainText("Đã hoàn tác.");
  await expect(volumeMenu(page, 1)).toBeVisible();
  const [deleted] = await calls(page, "libVolumeDelete");
  expect(await calls(page, "libVolumeDeleteUndo")).toEqual([
    { op_id: expect.any(String), undo_of_op_id: deleted.op_id },
  ]);
  expect(await calls(page, "vaultRestore")).toEqual([]);
});

test("a write that landed without an answer still ends in one message with undo", async ({
  page,
}) => {
  await seed(page, { chapters: [0, 0] });
  await open(page, STORY_URL);
  await ipc(page).fail("vaultArchive", 1, "op.timeout", { after: true });
  await archiveChapter(page, "Tên 1");
  await button(dialog(page).getByRole("alert"), "Thử lại").click();
  await expect(toast(page)).toContainText("Đã lưu trữ Chương 1 · Tên 1.");
  await undo(page).click();
  await expect(names(page)).toHaveText(["Tên 1", "Tên 2"]);
});

test("the message follows what was written, not what was read before", async ({
  page,
}) => {
  await seed(page, { volumes: ["Một"], chapters: [1] });
  await open(page, volumeUrl(1));
  // Nơi khác dời hết Chương đi ngay trước lượt ghi nên lõi xóa hẳn Quyển.
  await ipc(page).fail("libVolumeDelete", 1, undefined, {
    patch: { archived: false },
  });
  await archiveVolume(page, 1);
  await button(dialog(page), "Lưu trữ 2 mục").click();
  await expect(toast(page)).toContainText("Đã xóa Quyển 1 · Một.");
  await expect(button(toast(page), "Xem trong Lưu trữ")).toHaveCount(0);
  await expect(page.getByText("Quyển 1 đã được xóa.")).toBeVisible();
  await undo(page).click();
  await expect.poll(() => calls(page, "libVolumeDeleteUndo")).toHaveLength(1);
});

test("a draft goes from its row and comes back, also after leaving the page", async ({
  page,
}) => {
  await seed(page, { volumes: ["Một"], chapters: [1], drafts: [0, 0] });
  await open(page, STORY_URL);
  await button(draftRow(page, "Nháp 1"), "Lưu trữ").click();
  await expect(toast(page)).toContainText("Đã lưu trữ «Nháp 1».");
  await expect(draftRow(page, "Nháp 1")).toHaveCount(0);
  await expect(page.getByRole("link", { name: /Nháp 2/ })).toBeFocused();
  await go(page, volumeUrl(1));
  await expect(volumeMenu(page, 1)).toBeVisible();
  await go(page, STORY_URL);
  await expect(draftRow(page, "Nháp 2")).toBeVisible();
  await undo(page).click();
  await expect(toast(page)).toContainText(
    "Đã hoàn tác. «Nháp 1» trở lại Mùa gió chướng › Bản thảo.",
  );
  await expect(draftRow(page, "Nháp 1")).toBeVisible();
});

test("an untitled draft is named by its first words", async ({ page }) => {
  await seed(page, { chapters: [0], drafts: [0] });
  await page.addInitScript(
    ({ key, draft }) => {
      const state = JSON.parse(sessionStorage.getItem(key));
      const text = [{ type: "text", text: "Nước lớn đêm rằm" }];
      state.docs[draft].title = "";
      state.docs[draft].content.content = [
        { type: "paragraph", content: text },
      ];
      sessionStorage.setItem(key, JSON.stringify(state));
    },
    { key: SAMPLE_KEY, draft: draftId(1) },
  );
  await open(page, STORY_URL);
  await button(draftRow(page, "Nước lớn đêm rằm"), "Lưu trữ").click();
  await expect(toast(page)).toContainText("Đã lưu trữ «Nước lớn đêm rằm».");
  await expect(
    page.getByText("Chưa có bài nào để ngoài Chương."),
  ).toBeVisible();
});

test("a draft being edited elsewhere is reported and stays", async ({
  page,
}) => {
  await seed(page, { chapters: [0], drafts: [0] });
  await open(page, STORY_URL);
  await ipc(page).fail("vaultArchive", 1, "conflict.edit_rights");
  await button(draftRow(page, "Nháp 1"), "Lưu trữ").click();
  await expect(toast(page)).toContainText(
    "«Nháp 1» đang được sửa ở khung khác nên chưa lưu trữ.",
  );
  await expect(draftRow(page, "Nháp 1")).toBeVisible();
  await expect(dialog(page)).toHaveCount(0);
});

for (const [name, code, message] of [
  ["a finished write", null, "Đã lưu trữ Chương 12 · Tên 12"],
  ["a failed write", "db.busy", "Chưa lưu trữ được Chương 12 · Tên 12."],
])
  test(`leaving during the write reports ${name} once`, async ({ page }) => {
    await seed(page, TWO_VOLUMES);
    await open(page, volumeUrl(2));
    await page.evaluate(() => {
      window.toasts = [];
      new MutationObserver((records) => {
        for (const { addedNodes } of records)
          for (const node of addedNodes)
            if (node.matches?.("[data-toast]"))
              window.toasts.push(node.textContent);
      }).observe(document.body, { childList: true, subtree: true });
    });
    if (code) await ipc(page).fail("vaultArchive", 1, code, { hold: true });
    else await ipc(page).hold("vaultArchive", 1);
    await archiveChapter(page, "Tên 12");
    await button(dialog(page), "Lưu trữ 10 mục").click();
    await expect.poll(() => ipc(page).held()).toHaveLength(1);
    await go(page, STORY_URL);
    await expect(
      page.getByRole("heading", { name: "Mùa gió chướng" }),
    ).toBeVisible();
    await ipc(page).release("vaultArchive", 1);
    await expect(toast(page)).toContainText(message);
    expect(await page.evaluate(() => window.toasts.length)).toBe(1);
  });

test("a read-only vault keeps the commands visible but locked", async ({
  page,
}) => {
  await seed(page, { volumes: ["Một"], chapters: [1], drafts: [1] });
  await open(page, volumeUrl(1), "?vault=read-only");
  await more(page, "Tên 1").click();
  await expect(item(page, "Lưu trữ")).toHaveAttribute("aria-disabled", "true");
  await page.keyboard.press("Escape");
  await volumeMenu(page, 1).click();
  await expect(item(page, "Lưu trữ cả Quyển…")).toHaveAttribute(
    "aria-disabled",
    "true",
  );
  await page.keyboard.press("Escape");
  await expect(button(draftRow(page, "Nháp 1"), "Lưu trữ")).toBeDisabled();
});

test("words typed just before survive archiving and restoring", async ({
  page,
}) => {
  await seed(page, { volumes: ["Một"], chapters: [1, 1] });
  await open(page, volumeUrl(1));
  await row(page, "Tên 1").getByRole("link").click();
  const editor = page.locator(".ProseMirror").first();
  await editor.click();
  await page.keyboard.type("Gió chướng về sớm");
  await go(page, volumeUrl(1));
  await archiveChapter(page, "Tên 1");
  await expect(names(page)).toHaveText(["Tên 2"]);
  await undo(page).click();
  await expect(names(page)).toHaveText(["Tên 1", "Tên 2"]);
  await row(page, "Tên 1").getByRole("link").click();
  await expect(editor).toContainText("Gió chướng về sớm");
});

test("works by keyboard, and the box stops mentioning tools that are off", async ({
  page,
}) => {
  await seed(page, TWO_VOLUMES);
  await page.addInitScript(() => {
    const off = { value: false, source: { kind: "catalog" } };
    const patch = { features: { "tl.lin": off, "wiki.prof": off } };
    for (let index = 0; index < 5; index += 1)
      globalThis.lilikanSample.faults.push({ command: "cfgScopeGet", patch });
  });
  await open(page, volumeUrl(2));
  await more(page, "Tên 12").focus();
  await page.keyboard.press("ArrowUp");
  await expect(item(page, "Lưu trữ")).toBeFocused();
  await page.keyboard.press("Enter");
  const box = dialog(page);
  await expect(button(box, "Lưu trữ 10 mục")).toBeVisible();
  await expect(box).not.toContainText("Timeline");
  await expect(box).not.toContainText("Wiki");
  await page.keyboard.press("Escape");
  await expect(more(page, "Tên 12")).toBeFocused();
  expect(await calls(page, "vaultArchive")).toEqual([]);
});

test("fits a 1100 px window", async ({ page }) => {
  await page.setViewportSize({ width: 1100, height: 900 });
  await seed(page, { ...TWO_VOLUMES, drafts: [2] });
  await open(page, volumeUrl(2));
  expect(await pageWidth(page)).toBe(1100);
  const promote = await button(
    draftRow(page, "Nháp 1"),
    "Tạo Chương từ bản thảo…",
  ).boundingBox();
  const archive = await button(
    draftRow(page, "Nháp 1"),
    "Lưu trữ",
  ).boundingBox();
  expect(promote.x + promote.width).toBeLessThanOrEqual(archive.x);
});
