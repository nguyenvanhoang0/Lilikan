// nhóm: transfer, settings
import { expect, test } from "@playwright/test";
import { PARAMS } from "../src/lib/types/gen/params.ts";
import { sampleIpc } from "./support/sample-ipc.js";

// Xuất Markdown trên kho thật, chạy qua cầu mẫu cùng kiểu (phiếu P-B97).

const button = (root, name) => root.getByRole("button", { name, exact: true });
const heading = (page) => page.getByRole("heading", { level: 1 });
const card = (page) => page.getByRole("region", { name: "Việc nền" });
const dialog = (page) => page.getByRole("dialog", { name: "Thay tệp cũ?" });
const combobox = (page, name) => page.getByRole("combobox", { name });
const DIRECTORY = "D:\\Xuất\\Chương";
const SCREEN = "/#/p/export-markdown";

const MAIN = "story-main";
const BARE = "story-bare";
const UNTITLED = "story-untitled";
const UUID = /^[0-9a-f-]{36}$/;

// Quyển 2 có 25 Chương như Mục tiêu của phiếu.
function vault() {
  const stories = [
    [MAIN, "Mùa gió chướng", ["Đầu mùa", "Gió chướng", ""]],
    [BARE, "Nhà ga cuối tuyến", []],
    [UNTITLED, "", []],
  ].map(([id, title, volumes]) => ({
    story: {
      story_id: id,
      title,
      description: null,
      cover_asset_id: null,
      created_utc_ms: 0,
      updated_utc_ms: 0,
    },
    context_id: `context-${id}`,
    volumes: volumes.map((name, index) => ({
      volume_id: `volume-${index + 1}`,
      title: name,
      cover_asset_id: null,
    })),
    genre: null,
    word_count: null,
  }));
  const chapters = [
    [MAIN, "volume-1", 6],
    [MAIN, "volume-2", 25],
    [MAIN, "volume-3", 2],
    [BARE, null, 1],
  ].flatMap(([story, volume, count]) =>
    Array.from({ length: count }, (_, index) => ({ story, volume, index })),
  );
  return {
    stories,
    chapters: chapters.map(({ story, volume, index }, position) => ({
      chapter_id: `chapter-${position + 1}`,
      story_id: story,
      volume_id: volume,
      title:
        story === BARE
          ? "Chuyến tàu đêm"
          : position === 1
            ? ""
            : `Đoạn ${index + 1}`,
      kind_id: "main",
      position_no: position + 1,
      chapter_no: position + 1,
      sort_key: String(position).padStart(4, "0"),
      doc_id: null,
    })),
    docs: {},
    doc_points: {},
    space_point: null,
    ops: {},
    diagnostics: [],
  };
}

async function open(page, { url = SCREEN, faults = [], state = vault() } = {}) {
  await page.addInitScript(
    ({ state, faults }) => {
      sessionStorage.setItem("lilikan.sample", JSON.stringify(state));
      window.lilikanSample = { faults, held: [], calls: [] };
    },
    { state, faults },
  );
  await page.goto(url);
  const ipc = sampleIpc((run, arg) => page.evaluate(run, arg));
  return {
    ...ipc,
    requests: async (command) =>
      (await ipc.calls())
        .filter((call) => call.command === command)
        .map(({ req }) => req),
  };
}

const go = (page, hash) =>
  page.evaluate((next) => {
    location.hash = next;
  }, hash);
const scope = (page, name) =>
  page
    .getByRole("radiogroup", { name: "Phạm vi xuất" })
    .getByRole("radio", { name })
    .check({ force: true });

async function choose(page, field, option) {
  await combobox(page, field).click();
  await page.getByRole("option", { name: option }).click();
}

async function pickFolder(page) {
  await button(page, "Chọn…").click();
  await expect(page.locator("[data-path]")).toHaveText(DIRECTORY);
}

// Phục hồi rồi mở kho mới: kho đang mở đổi trong lúc việc còn chạy.
async function restoreVault(page) {
  await go(page, "#/settings/data");
  await button(page, "Phục hồi toàn Thư viện…").click();
  const restore = page.getByRole("dialog");
  await button(restore, "Tiếp").click();
  await button(restore, "Phục hồi").click();
  await button(restore, "Mở kho mới").click();
  await expect(heading(page)).toHaveText("Thư viện");
}

async function submitStory(page) {
  await pickFolder(page);
  await button(page, "Xuất").click();
}

test("goes from Settings to 25 exported files of the second volume", async ({
  page,
}) => {
  const ipc = await open(page, { url: "/#/settings/data" });
  const block = page.getByRole("region", { name: "Nhập và xuất" });
  await expect(block).toContainText(
    "Mỗi Chương một tệp .md; chọn Chương, Quyển hoặc cả Truyện.",
  );
  await expect(block.getByRole("button")).toHaveText([
    "Nhập gói…",
    "Xuất Markdown…",
    "Xuất gói Truyện…",
  ]);
  await button(block, "Xuất Markdown…").click();
  await expect(page).toHaveURL(/#\/p\/export-markdown$/);

  await expect(button(page, "Xuất")).toBeDisabled();
  await choose(page, "Truyện", "Mùa gió chướng");
  await scope(page, "Quyển");
  await choose(page, "Quyển", "Quyển 2 · Gió chướng · 25 Chương");
  await pickFolder(page);
  await button(page, "Xuất").click();

  await expect(card(page)).toContainText("Xuất Markdown · Quyển 2");
  await expect(card(page)).toContainText("Xong · 25 tệp");
  await expect(heading(page)).toHaveText("Đã xuất 25 tệp");
  const main = page.getByRole("main");
  await expect(main).toContainText(DIRECTORY);
  await expect(main).not.toContainText(".md");
  await expect(main).not.toContainText("rút gọn");
  const [request, ...others] = await ipc.requests("vaultExport");
  expect(others).toEqual([]);
  expect(request).toEqual({
    op_id: expect.stringMatching(UUID),
    story_id: MAIN,
    context_id: `context-${MAIN}`,
    scope: { Volume: "volume-2" },
    include_archived: false,
    replace_existing: false,
    directory: DIRECTORY,
  });

  await button(
    page.getByRole("region", { name: "Đã xuất 25 tệp" }),
    "Đóng",
  ).click();
  await expect(page).toHaveURL(/#\/settings\/data$/);
  await button(block, "Xuất Markdown…").click();
  await expect(heading(page)).toHaveText("Xuất Markdown");
  await expect(card(page)).toHaveCount(0);
});

test("sends the chosen chapter or the whole story", async ({ page }) => {
  const ipc = await open(page);
  await pickFolder(page);
  await scope(page, "Chương");
  await combobox(page, "Chương").click();
  // Chương trống tên chỉ còn số, như ở Thư viện.
  await expect(
    page.getByRole("option", { name: "Chương 2", exact: true }),
  ).toBeVisible();
  await page.getByRole("option", { name: "Chương 7 · Đoạn 1" }).click();
  await page
    .getByRole("checkbox", { name: "Gồm cả Chương đang ở Lưu trữ" })
    .check();
  await button(page, "Xuất").click();
  await expect(heading(page)).toHaveText("Đã xuất 1 tệp");
  // Xuất một Chương thì lệnh có trả tên tệp.
  await expect(page.getByRole("main")).toContainText("001-Đoạn 1.md");
  await button(page.getByRole("region", { name: /^Đã xuất/ }), "Đóng").click();

  await go(page, "#/p/export-markdown");
  await button(page, "Xuất").click();
  await expect(heading(page)).toHaveText("Đã xuất 33 tệp");
  const requests = await ipc.requests("vaultExport");
  expect(
    requests.map(({ scope, include_archived }) => [scope, include_archived]),
  ).toEqual([
    [{ Chapter: "chapter-7" }, true],
    ["Story", false],
  ]);
  expect(requests[1].op_id).not.toBe(requests[0].op_id);
});

test("names untitled stories and volumes and reads every shelf page", async ({
  page,
}) => {
  const state = vault();
  const [first] = state.stories;
  for (let index = 0; index < 60; index += 1)
    state.stories.push({
      ...first,
      story: {
        ...first.story,
        story_id: `more-${index}`,
        title: `Truyện ${index}`,
      },
      volumes: [],
    });
  const ipc = await open(page, { state });
  await scope(page, "Quyển");
  await combobox(page, "Quyển").click();
  await expect(page.getByRole("option")).toHaveText([
    "Quyển 1 · Đầu mùa · 6 Chương",
    "Quyển 2 · Gió chướng · 25 Chương",
    "Quyển 3 · 2 Chương",
  ]);
  await page.keyboard.press("Escape");
  await combobox(page, "Truyện").click();
  await expect(page.getByRole("option")).toHaveCount(63);
  await expect(
    page.getByRole("option", { name: "Truyện chưa đặt tên" }),
  ).toHaveCount(1);
  const pages = await ipc.requests("libShelfList");
  expect(pages.map(({ offset, limit }) => [offset, limit])).toEqual([
    [0, null],
    [24, null],
    [48, null],
  ]);
  // Quyển và Chương chỉ đọc cho Truyện đang chọn.
  expect(await ipc.requests("libChapterList")).toHaveLength(1);
});

test("never shows chapters of the story that was left while loading", async ({
  page,
}) => {
  const ipc = await open(page, {
    faults: [
      { command: "libChapterList", match: { story_id: MAIN }, hold: true },
    ],
  });
  await scope(page, "Chương");
  await expect(page.getByRole("status")).toContainText("Đang tải");
  await expect.poll(ipc.held).toHaveLength(1);
  await pickFolder(page);
  await expect(button(page, "Xuất")).toBeDisabled();
  await choose(page, "Truyện", "Nhà ga cuối tuyến");
  const chapter = combobox(page, "Chương");
  await expect(chapter).toContainText("Chuyến tàu đêm");
  await ipc.release("libChapterList", 1);
  await expect
    .poll(async () => (await ipc.calls()).every(({ done }) => done))
    .toBe(true);
  await expect(chapter).toContainText("Chuyến tàu đêm");
  await chapter.click();
  await expect(page.getByRole("option")).toHaveCount(1);
});

test("a failed read of the story offers another try", async ({ page }) => {
  await open(page, {
    faults: [
      { command: "libShelfList", code: "db.busy" },
      { command: "libStoryGet", code: "db.busy" },
    ],
  });
  await button(page, "Thử lại").click();
  await expect(combobox(page, "Truyện")).toBeVisible();
  await expect(page.getByText("Kho đang bận.")).toBeVisible();
  await button(page, "Thử lại").click();
  await expect(page.getByText("Kho đang bận.")).toHaveCount(0);
  await pickFolder(page);
  await expect(button(page, "Xuất")).toBeEnabled();
});

test("cancels a running export and can run it again", async ({ page }) => {
  const ipc = await open(page, {
    faults: [{ command: "vaultJobStatus", callNumber: 2, hold: true }],
  });
  await submitStory(page);
  await expect(card(page)).toContainText("Đang chạy");
  await expect.poll(ipc.held).toHaveLength(1);
  await button(card(page), "Hủy").click();
  await expect.poll(() => ipc.requests("vaultJobCancel")).toHaveLength(1);
  await ipc.release("vaultJobStatus", 2);
  await expect(card(page)).toContainText("Đã dừng");
  const [first] = await ipc.requests("vaultExport");
  expect((await ipc.requests("vaultJobCancel"))[0].job_id).toBe(first.op_id);
  await button(card(page), "Chạy lại").click();
  await expect(heading(page)).toHaveText("Đã xuất 33 tệp");
  const [, second] = await ipc.requests("vaultExport");
  expect(second).toEqual({ ...first, op_id: second.op_id });
  expect(second.op_id).not.toBe(first.op_id);
});

test("cancel pressed before the job is accepted still stops it", async ({
  page,
}) => {
  const ipc = await open(page, {
    faults: [{ command: "vaultExport", hold: true }],
  });
  await submitStory(page);
  await button(card(page), "Hủy").click();
  expect(await ipc.requests("vaultJobCancel")).toEqual([]);
  await ipc.release("vaultExport", 1);
  await expect(card(page)).toContainText("Đã dừng");
});

test("shows the same card after leaving and coming back", async ({ page }) => {
  const ipc = await open(page, {
    faults: [{ command: "vaultJobStatus", callNumber: 2, hold: true }],
  });
  await choose(page, "Truyện", "Nhà ga cuối tuyến");
  await scope(page, "Chương");
  await submitStory(page);
  await expect.poll(ipc.held).toHaveLength(1);
  await go(page, "#/library");
  await expect(heading(page)).toHaveText("Thư viện");
  await go(page, "#/p/export-markdown");
  await expect(card(page)).toContainText("Chương 34 · Chuyến tàu đêm");
  await expect(card(page)).toContainText("Đang chạy");
  await expect(combobox(page, "Truyện")).toContainText("Nhà ga cuối tuyến");
  await expect(combobox(page, "Chương")).toContainText("Chuyến tàu đêm");
  await expect(page.locator("[data-path]")).toHaveText(DIRECTORY);

  // Xong trong lúc ở trang khác.
  await go(page, "#/library");
  await expect(heading(page)).toHaveText("Thư viện");
  await ipc.release("vaultJobStatus", 2);
  await expect
    .poll(async () => (await ipc.calls()).every(({ done }) => done))
    .toBe(true);
  await go(page, "#/p/export-markdown");
  await expect(card(page)).toContainText("Xong · 1 tệp");
  await expect(heading(page)).toHaveText("Đã xuất 1 tệp");
  expect(await ipc.requests("vaultExport")).toHaveLength(1);

  // Đã đóng thẻ rồi rời màn thì lần sau bắt đầu lượt mới.
  await button(card(page), "Đóng").click();
  await go(page, "#/library");
  await expect(heading(page)).toHaveText("Thư viện");
  await go(page, "#/p/export-markdown");
  await expect(heading(page)).toHaveText("Xuất Markdown");
});

test("retries a timed out vaultExport with the same op_id", async ({
  page,
}) => {
  const ipc = await open(page, {
    faults: [
      {
        command: "vaultExport",
        callNumber: 1,
        code: "op.timeout",
        after: true,
      },
    ],
  });
  await submitStory(page);
  await button(card(page), "Thử lại").click();
  await expect(heading(page)).toHaveText("Đã xuất 33 tệp");
  const [first, second] = await ipc.requests("vaultExport");
  expect(second).toEqual(first);
});

// P-E56 ca 1: lượt hỏi tiến độ lỗi không có nghĩa là việc hỏng.
const readFaults = (codes, from = 2) =>
  codes.map((code, index) => ({
    command: "vaultJobStatus",
    callNumber: from + index,
    code,
  }));
// Thay hẳn câu trả lời để việc mẫu không tiến thêm.
const RUNNING = { phase: "running", item_count: 7, receipt: null, error: null };
const recheck = (page) => button(card(page), "Kiểm tra lại");

for (const code of ["db.busy", "op.timeout"])
  test(`P-E56 case 1 ${code} while reading progress keeps the job running`, async ({
    page,
  }) => {
    const ipc = await open(page, {
      faults: [
        ...readFaults([code, code, code]),
        { command: "vaultJobStatus", callNumber: 5, hold: true },
      ],
    });
    await submitStory(page);
    await expect.poll(ipc.held).toHaveLength(1);
    await expect(card(page)).toContainText("Đang chạy");
    await expect(card(page).getByRole("alert")).toHaveCount(0);
    await expect(recheck(page)).toHaveCount(0);
    await ipc.release("vaultJobStatus", 5);
    await expect(heading(page)).toHaveText("Đã xuất 33 tệp");
    expect(await ipc.requests("vaultExport")).toHaveLength(1);
  });

test("P-E56 case 1 ten busy reads in a row stop and only read again on request", async ({
  page,
}) => {
  const ipc = await open(page, {
    // Lượt 11 đọc được nên lần bận sau đếm lại từ đầu; mười lần liền là 12 đến 21.
    faults: [
      ...readFaults(Array(9).fill("db.busy")),
      { command: "vaultJobStatus", callNumber: 11, replace: RUNNING },
      ...readFaults(Array(10).fill("db.busy"), 12),
    ],
  });
  await submitStory(page);
  await expect(recheck(page)).toBeVisible({ timeout: 15_000 });
  await expect(card(page)).toContainText("Đang chạy");
  await expect(card(page).getByRole("alert")).toContainText("Kho đang bận");
  expect(await ipc.requests("vaultJobStatus")).toHaveLength(21);
  await page.waitForTimeout(3 * PARAMS.goi.chu_ky_hoi_tien_do);
  expect(await ipc.requests("vaultJobStatus")).toHaveLength(21);

  await recheck(page).focus();
  await page.keyboard.press("Enter");
  await expect(heading(page)).toHaveText("Đã xuất 33 tệp");
  const [{ op_id }] = await ipc.requests("vaultExport");
  expect(await ipc.requests("vaultExport")).toHaveLength(1);
  for (const { job_id } of await ipc.requests("vaultJobStatus"))
    expect(job_id).toBe(op_id);
});

test("P-E56 case 1 another read error keeps the card and offers a new check", async ({
  page,
}) => {
  const ipc = await open(page, {
    faults: [
      ...readFaults(["internal.bug"]),
      { command: "vaultJobStatus", callNumber: 3, hold: true },
    ],
  });
  await submitStory(page);
  await expect(card(page).getByRole("alert")).toContainText(
    "Lilikan gặp lỗi ngoài dự kiến.",
  );
  await expect(card(page)).toContainText("Đang chạy");
  await expect(button(card(page), "Hủy")).toBeVisible();
  await expect(button(card(page), "Đóng")).toHaveCount(0);
  await recheck(page).focus();
  await page.keyboard.press("Enter");
  await expect.poll(ipc.held).toHaveLength(1);
  // Nút vừa bấm biến mất: tiêu điểm ở lại thẻ, câu lỗi cũ cũng đi.
  await expect(recheck(page)).toHaveCount(0);
  await expect(card(page).getByRole("alert")).toHaveCount(0);
  await expect(page.locator("[data-job-slot]")).toBeFocused();
  await ipc.release("vaultJobStatus", 3);
  await expect(heading(page)).toHaveText("Đã xuất 33 tệp");
  expect(await ipc.requests("vaultExport")).toHaveLength(1);
});

test("P-E56 case 1 cancelling while the check is stopped reads the job again", async ({
  page,
}) => {
  const ipc = await open(page, { faults: readFaults(["internal.bug"]) });
  await submitStory(page);
  await expect(recheck(page)).toBeVisible();
  await button(card(page), "Hủy").click();
  await expect(card(page)).toContainText("Đã dừng");
  await expect(recheck(page)).toHaveCount(0);
  expect(await ipc.requests("vaultExport")).toHaveLength(1);
});

// Hồi quy, xanh trên mã cũ: đổi kho thì thôi hỏi.
test("P-E56 case 1 a new vault stops the retries of the old one", async ({
  page,
}) => {
  const ipc = await open(page, {
    url: "/?backup-generations=3#/p/export-markdown",
    faults: [
      { command: "vaultJobStatus", callNumber: 2, code: "db.busy", hold: true },
    ],
  });
  await submitStory(page);
  await expect.poll(ipc.held).toHaveLength(1);
  await restoreVault(page);
  await ipc.release("vaultJobStatus", 2);
  await page.waitForTimeout(3 * PARAMS.goi.chu_ky_hoi_tien_do);
  const [{ op_id }] = await ipc.requests("vaultExport");
  const polls = await ipc.requests("vaultJobStatus");
  expect(polls.filter(({ job_id }) => job_id === op_id)).toHaveLength(2);
  await go(page, "#/p/export-markdown");
  await expect(heading(page)).toHaveText("Xuất Markdown");
  await expect(card(page)).toHaveCount(0);
});

test("P-E56 case 2 a failed cancel says so and can be pressed again", async ({
  page,
}) => {
  const ipc = await open(page, {
    faults: [
      {
        command: "vaultJobStatus",
        callNumber: 2,
        replace: RUNNING,
        hold: true,
      },
      { command: "vaultJobStatus", callNumber: 3, hold: true },
      { command: "vaultJobCancel", callNumber: 1, code: "db.busy" },
    ],
  });
  await submitStory(page);
  await expect.poll(ipc.held).toHaveLength(1);
  await button(card(page), "Hủy").click();
  const alert = card(page).getByRole("alert");
  await expect(alert).toContainText("Kho đang bận");
  await expect(card(page)).toContainText("Đang chạy");
  // Lượt hỏi tiến độ kế tiếp không xóa câu lỗi khi tác giả chưa kịp đọc.
  await ipc.release("vaultJobStatus", 2);
  await expect.poll(ipc.held).toHaveLength(1);
  await expect(card(page)).toContainText("đã xử lý 7 mục");
  await expect(alert).toContainText("Kho đang bận");
  await button(card(page), "Hủy").click();
  await expect(alert).toHaveCount(0);
  await expect.poll(() => ipc.requests("vaultJobCancel")).toHaveLength(2);
  await ipc.release("vaultJobStatus", 3);
  await expect(card(page)).toContainText("Đã dừng");
});

test("agreeing to replace files sends a new op_id, also after coming back", async ({
  page,
}) => {
  const ipc = await open(page, {
    url: "/?export-conflict=1#/p/export-markdown",
  });
  await submitStory(page);
  await expect(dialog(page)).toBeVisible();
  await go(page, "#/library");
  await expect(heading(page)).toHaveText("Thư viện");
  await go(page, "#/p/export-markdown");
  await button(dialog(page), "Thay tệp cũ").click();
  await expect(heading(page)).toHaveText("Đã xuất 33 tệp");
  const [first, second] = await ipc.requests("vaultExport");
  expect(second).toEqual({
    ...first,
    op_id: second.op_id,
    replace_existing: true,
  });
  expect(second.op_id).not.toBe(first.op_id);
});

test("lists at most eight existing files before replacing them", async ({
  page,
}) => {
  const ipc = await open(page, {
    url: "/?export-conflict=1#/p/export-markdown",
  });
  await submitStory(page);
  const names = dialog(page).getByRole("listitem");
  await expect(names).toHaveCount(9);
  await expect(names.first()).toHaveText("001-Đoạn 1.md");
  await expect(names.last()).toHaveText("và 25 tệp nữa");
  await expect(card(page)).toHaveCount(0);
  for (const size of [
    { width: 1500, height: 950 },
    { width: 840, height: 600 },
  ]) {
    await page.setViewportSize(size);
    const box = await dialog(page).boundingBox();
    expect(box.y).toBeGreaterThanOrEqual(0);
    expect(box.y + box.height).toBeLessThanOrEqual(size.height);
    const { scroll, client } = await page.evaluate(() => ({
      scroll: document.querySelector("[data-scroll-pane]").scrollWidth,
      client: document.querySelector("[data-scroll-pane]").clientWidth,
    }));
    expect(scroll).toBe(client);
  }
  await button(dialog(page), "Giữ tệp cũ").click();
  await expect(dialog(page)).toBeHidden();
  await expect(button(page, "Xuất")).toBeFocused();
  expect(await ipc.requests("vaultExport")).toHaveLength(1);
});

test("forgets the export of the previous vault", async ({ page }) => {
  const ipc = await open(page, {
    url: "/?backup-generations=3#/p/export-markdown",
    faults: [{ command: "vaultJobStatus", callNumber: 2, hold: true }],
  });
  await submitStory(page);
  await expect.poll(ipc.held).toHaveLength(1);

  await restoreVault(page);
  await ipc.release("vaultJobStatus", 2);
  await page.waitForTimeout(3 * PARAMS.goi.chu_ky_hoi_tien_do);
  const exported = (await ipc.requests("vaultExport"))[0].op_id;
  const polls = (await ipc.requests("vaultJobStatus")).filter(
    ({ job_id }) => job_id === exported,
  );
  expect(polls).toHaveLength(2);

  await go(page, "#/p/export-markdown");
  await expect(heading(page)).toHaveText("Xuất Markdown");
  await expect(card(page)).toHaveCount(0);
  await expect(page.locator("[data-path]")).toHaveText("Chưa chọn");
});

test("an empty vault says so and cannot export", async ({ page }) => {
  await open(page, { state: { ...vault(), stories: [], chapters: [] } });
  await expect(page.getByText("Kho này chưa có Truyện nào.")).toBeVisible();
  await pickFolder(page);
  await expect(button(page, "Xuất")).toBeDisabled();
});

// P-A90, ca 13: xuất không ghi gì vào kho nên kho chỉ đọc vẫn xuất được.
test("a read-only vault still exports", async ({ page }) => {
  await open(page, { url: "/?vault=read-only#/p/export-markdown" });
  await submitStory(page);
  await expect(heading(page)).toHaveText("Đã xuất 33 tệp");
});

test("errors keep the B4 sentence and next step", async ({ page }) => {
  const ipc = await open(page, {
    faults: [
      { command: "vaultFolderPick", code: "io.permission" },
      { command: "vaultExport", callNumber: 1, code: "io.unreadable" },
      { command: "vaultExport", callNumber: 2, code: "io.legacy_encoding" },
      {
        command: "vaultExport",
        callNumber: 3,
        code: "io.unreadable",
        fields: [{ field: "m03_wiki", reason_key: "missing_codec" }],
      },
    ],
  });
  await button(page, "Chọn…").click();
  await expect(card(page)).toContainText(
    "Máy không cho phép đọc hoặc ghi tệp này.",
  );
  await button(card(page), "Chọn thư mục khác…").click();
  await expect(page.locator("[data-path]")).toHaveText(DIRECTORY);
  await expect(card(page)).toHaveCount(0);

  for (const message of ["Không đọc được tệp này.", "Tệp dùng bảng mã cũ"]) {
    await button(page, "Xuất").click();
    await expect(card(page)).toContainText(message);
    await button(card(page), "Chọn tệp khác…").click();
    await expect(card(page)).toHaveCount(0);
  }
  await button(page, "Xuất").click();
  await expect(card(page).locator(".actions").getByRole("button")).toHaveText([
    "Đóng",
  ]);
  expect(await ipc.requests("vaultFolderPick")).toHaveLength(4);
});

test("fits a window of 840 px", async ({ page }) => {
  await page.setViewportSize({ width: 840, height: 700 });
  await open(page);
  await scope(page, "Quyển");
  await expect(combobox(page, "Quyển")).toBeVisible();
  const overflow = () =>
    page.evaluate(
      () =>
        document.querySelector("[data-scroll-pane]").scrollWidth -
        document.querySelector("[data-scroll-pane]").clientWidth,
    );
  expect(await overflow()).toBe(0);
  await go(page, "#/settings/data");
  const entry = button(page, "Xuất Markdown…");
  await entry.scrollIntoViewIfNeeded();
  await expect(entry).toBeInViewport({ ratio: 1 });
  expect(await overflow()).toBe(0);
});

const status = (page) => page.getByRole("main").getByRole("status");

// P-G29, ca 8: phạm vi không có Chương nào thì nói trước, không chạy rồi báo «Đã xuất 0 tệp».
test("P-G29 case 8 an empty volume or story cannot be exported", async ({
  page,
}) => {
  const state = vault();
  state.chapters = state.chapters.filter(
    ({ story_id, volume_id }) => story_id === MAIN && volume_id !== "volume-3",
  );
  await open(page, { state });
  await pickFolder(page);
  await expect(button(page, "Xuất")).toBeEnabled();
  await scope(page, "Quyển");
  await expect(button(page, "Xuất")).toBeEnabled();
  await choose(page, "Quyển", /^Quyển 3/);
  await expect(status(page)).toHaveText("Quyển chưa có Chương nào.");
  await expect(button(page, "Xuất")).toBeDisabled();

  await choose(page, "Truyện", "Nhà ga cuối tuyến");
  await scope(page, "Truyện");
  await expect(status(page)).toHaveText("Truyện này chưa có Chương.");
  await expect(button(page, "Xuất")).toBeDisabled();
});

test("P-G29 case 8 archived chapters need the archive option", async ({
  page,
}) => {
  const state = vault();
  state.chapters = state.chapters.filter(
    ({ story_id, volume_id }) => story_id === MAIN && volume_id === "volume-1",
  );
  const archived = (id, story, volume) => ({
    number: null,
    object_id: id,
    item_kind: "chapter",
    title: "",
    scope_id: story,
    story_id: story,
    story_title: "",
    archived_utc_ms: 1,
    root_id: id,
    volume: volume && {
      number: 3,
      volume_id: volume,
      title: "",
      archived: false,
    },
    attached: null,
  });
  state.archive = {
    rows: [archived("a", MAIN, "volume-3"), archived("b", BARE, null)],
    restored: {},
  };
  await open(page, { state });
  await pickFolder(page);
  const hint =
    "Mọi Chương ở đây đang ở Lưu trữ. Đánh dấu “Gồm cả Chương đang ở Lưu trữ” để xuất.";
  const option = page.getByRole("checkbox", {
    name: "Gồm cả Chương đang ở Lưu trữ",
  });
  await scope(page, "Quyển");
  await choose(page, "Quyển", /^Quyển 2/);
  await option.check({ force: true });
  await expect(status(page)).toHaveText("Quyển chưa có Chương nào.");
  await option.uncheck({ force: true });

  await choose(page, "Quyển", /^Quyển 3/);
  await expect(status(page)).toHaveText(hint);
  await expect(button(page, "Xuất")).toBeDisabled();
  await option.check({ force: true });
  await expect(status(page)).toHaveCount(0);
  await expect(button(page, "Xuất")).toBeEnabled();

  await option.uncheck({ force: true });
  await choose(page, "Truyện", "Nhà ga cuối tuyến");
  await scope(page, "Truyện");
  await expect(status(page)).toHaveText(hint);
});

// P-G29, ca 9: lý do lõi trả trong `detail` phải tới được câu và nút.
test("P-G29 case 9 a lost destination asks for another folder", async ({
  page,
}) => {
  await open(page, {
    faults: [
      {
        command: "vaultExport",
        code: "io.unreadable",
        detail: JSON.stringify({ reason: "target_lost" }),
      },
    ],
  });
  await submitStory(page);
  await expect(card(page)).toContainText(
    "Không còn tới được nơi lưu: ổ đã rút hoặc đường dẫn đã mất.",
  );
  await button(card(page), "Chọn thư mục khác…").click();
  await expect(card(page)).toHaveCount(0);
});

test("P-G29 case 10 a missing folder explains the disabled button", async ({
  page,
}) => {
  await open(page);
  const path = page.locator("[data-path]");
  await expect(path).toHaveText("Chưa chọn");
  const color = (locator) =>
    locator.evaluate((node) => getComputedStyle(node).color);
  expect(await color(path)).toBe(
    await color(page.getByText("Thư mục đích", { exact: true })),
  );
  const submit = button(page, "Xuất");
  await expect(submit).toBeDisabled();
  await expect(page.getByTitle("Chọn thư mục đích trước")).toContainText(
    "Xuất",
  );
  await pickFolder(page);
  await expect(page.getByTitle("Chọn thư mục đích trước")).toHaveCount(0);
  await expect(submit).toBeEnabled();
  expect(await color(path)).not.toBe(
    await color(page.getByText("Thư mục đích", { exact: true })),
  );
});

// P-G29, ca 3 và 7: kết quả nêu tệp thừa của lượt trước và số tệp từ Lưu trữ.
test("P-G29 cases 3 and 7 the result names leftovers and archived files", async ({
  page,
}) => {
  const leftovers = Array.from(
    { length: 10 },
    (_, index) => `00${index}-Cũ.md`,
  );
  await open(page, {
    faults: Array.from({ length: 20 }, () => ({
      command: "vaultJobStatus",
      receipt: { leftover_files: leftovers, archived_count: 2 },
    })),
  });
  await submitStory(page);
  const pane = page.getByRole("region", { name: /^Đã xuất/ });
  await expect(pane).toContainText("Trong đó có 2 tệp từ Lưu trữ.");
  await expect(pane).toContainText(
    "Tệp của lần xuất trước nay không còn dùng. Lilikan không xóa tệp nào:",
  );
  await expect(pane.getByRole("listitem")).toHaveText([
    ...leftovers.slice(0, 8),
    "và 2 tệp nữa",
  ]);
});
