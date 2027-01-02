import { expect, test } from "@playwright/test";
import { PARAMS } from "../src/lib/types/gen/params.ts";
import { sampleIpc } from "./support/sample-ipc.js";

// Xuất một Truyện thành tệp gói ở Cài đặt (phiếu P-A90, Phần 2), chạy qua cầu mẫu cùng kiểu.

const button = (root, name) => root.getByRole("button", { name, exact: true });
const heading = (page) => page.getByRole("heading", { level: 1 });
const card = (page) => page.getByRole("region", { name: "Việc nền" });
const dialog = (page) => page.getByRole("dialog", { name: "Thay tệp cũ?" });
const box = (page) =>
  page.getByRole("region", { name: "Xuất gói Truyện", exact: true });
const submit = (page) => button(box(page), "Xuất gói Truyện…");
const SCREEN = "/#/p/export-markdown";
const UUID = /^[0-9a-f-]{36}$/;
const MAIN = "story-main";
const FILE = /^D:\\Gói\\Mùa gió chướng · \d{4}-\d{2}-\d{2}\.lilikan$/;
const DONE = /^Đã xuất Mùa gió chướng · \d{4}-\d{2}-\d{2}\.lilikan, 4,2 MB$/;

function vault() {
  const stories = [
    [MAIN, "Mùa gió chướng"],
    ["story-bare", "Nhà ga cuối tuyến"],
  ].map(([id, title]) => ({
    story: {
      story_id: id,
      title,
      description: null,
      cover_asset_id: null,
      created_utc_ms: 0,
      updated_utc_ms: 0,
    },
    context_id: `context-${id}`,
    volumes: [],
    genre: null,
    word_count: null,
  }));
  return {
    stories,
    chapters: stories.map(({ story }, index) => ({
      chapter_id: `chapter-${index + 1}`,
      story_id: story.story_id,
      volume_id: null,
      title: "Bến đợi",
      kind_id: "main",
      position_no: 1,
      chapter_no: 1,
      sort_key: "0001",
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

test("goes from Settings to one package file of the chosen story", async ({
  page,
}) => {
  const ipc = await open(page, { url: "/#/settings/data" });
  await expect(page.getByRole("main")).toContainText(
    "không có trong gói của từng Truyện.",
  );
  await button(page, "Xuất Markdown…").click();
  await page.getByRole("combobox", { name: "Truyện" }).click();
  await page.getByRole("option", { name: "Nhà ga cuối tuyến" }).click();
  await expect(box(page)).toContainText("Nhà ga cuối tuyến");
  await page.getByRole("combobox", { name: "Truyện" }).click();
  await page.getByRole("option", { name: "Mùa gió chướng" }).click();
  await expect(box(page)).toContainText("Mùa gió chướng");
  await expect(box(page)).toContainText(
    "Markdown để đọc ở nơi khác; gói để mở lại bằng Lilikan ở máy khác.",
  );
  await expect(box(page)).toContainText(
    "Gói có mọi thứ của Truyện: bản cũ, ý tưởng, hồ sơ và mục đã cất. Gửi cho người đọc thì dùng Xuất Markdown.",
  );
  // Không cần chọn thư mục đích: hộp lưu của Windows hỏi.
  await submit(page).click();

  await expect(card(page)).toContainText("Xuất gói · Mùa gió chướng");
  await expect(heading(page)).toHaveText(DONE);
  await expect(
    page.getByRole("main").getByText("D:\\Gói", { exact: true }),
  ).toBeVisible();
  await expect(card(page)).toContainText("4,2 MB");
  await expect(card(page)).not.toContainText("tệp");
  expect(await ipc.requests("vaultPackageExport")).toEqual([
    {
      op_id: expect.stringMatching(UUID),
      story_id: MAIN,
      path: null,
      replace_existing: false,
    },
  ]);
  expect(await ipc.requests("vaultExport")).toEqual([]);
  expect(await ipc.requests("vaultSavePick")).toEqual([
    { suggested: expect.stringMatching(/^Mùa gió chướng · .*\.lilikan$/) },
  ]);

  await button(card(page), "Đóng").click();
  await button(page.getByRole("region", { name: DONE }), "Đóng").click();
  await expect(page).toHaveURL(/#\/settings\/data$/);
});

test("the row in Settings opens the screen at the package box", async ({
  page,
}) => {
  const ipc = await open(page, { url: "/#/settings/data" });
  const block = page.getByRole("region", { name: "Nhập và xuất" });
  await expect(block).toContainText(
    "Markdown để đọc ở nơi khác; gói để mở lại bằng Lilikan ở máy khác.",
  );
  await button(block, "Xuất gói Truyện…").press("Enter");
  await expect(page).toHaveURL(/#\/p\/export-markdown\?focus=package$/);
  await expect(submit(page)).toBeFocused();
  await expect(submit(page)).toBeInViewport();
  // Bàn phím đi tiếp được ngay, không phải tìm lại khối.
  await page.keyboard.press("Enter");
  await expect(heading(page)).toHaveText(DONE);
  expect(await ipc.requests("vaultPackageExport")).toHaveLength(1);
});

test("closing the save dialog changes nothing and gives focus back", async ({
  page,
}) => {
  const ipc = await open(page, {
    faults: [{ command: "vaultSavePick", hold: true, replace: null }],
  });
  await submit(page).focus();
  await page.keyboard.press("Enter");
  await expect.poll(ipc.held).toHaveLength(1);
  await expect(card(page)).toBeVisible();
  await expect(submit(page)).toBeDisabled();
  await ipc.release("vaultSavePick", 1);
  await expect(card(page)).toHaveCount(0);
  await expect(heading(page)).toHaveText("Xuất Markdown");
  await expect(submit(page)).toBeFocused();
  expect(await ipc.requests("vaultJobStatus")).toEqual([]);
});

test("cancels halfway and runs again to the same file", async ({ page }) => {
  const ipc = await open(page, {
    faults: [{ command: "vaultJobStatus", callNumber: 2, hold: true }],
  });
  await submit(page).click();
  await expect(card(page)).toContainText("Đang chạy");
  await expect(card(page)).not.toContainText("đã xử lý");
  await expect.poll(ipc.held).toHaveLength(1);
  await button(card(page), "Hủy").click();
  await expect.poll(() => ipc.requests("vaultJobCancel")).toHaveLength(1);
  await ipc.release("vaultJobStatus", 2);
  await expect(card(page)).toContainText("Đã dừng");
  await button(card(page), "Chạy lại").click();
  await expect(heading(page)).toHaveText(DONE);
  const [first, second] = await ipc.requests("vaultPackageExport");
  expect(second).toEqual({
    ...first,
    op_id: second.op_id,
    path: expect.stringMatching(FILE),
  });
  expect(second.op_id).not.toBe(first.op_id);
  expect(await ipc.requests("vaultSavePick")).toHaveLength(1);
});

test("a file that appeared later is replaced only after asking", async ({
  page,
}) => {
  const ipc = await open(page, {
    url: `/?export-conflict=1${SCREEN.slice(1)}`,
  });
  await submit(page).click();
  await expect(dialog(page).getByRole("listitem")).toHaveText([
    /^Mùa gió chướng · .*\.lilikan$/,
  ]);
  await button(dialog(page), "Giữ tệp cũ").click();
  await expect(dialog(page)).toBeHidden();
  await expect(submit(page)).toBeFocused();
  expect(await ipc.requests("vaultPackageExport")).toHaveLength(1);

  await submit(page).click();
  await button(dialog(page), "Thay tệp cũ").click();
  await expect(heading(page)).toHaveText(DONE);
  const [, second, third] = await ipc.requests("vaultPackageExport");
  expect(second.path).toBeNull();
  expect(third).toEqual({
    op_id: expect.stringMatching(UUID),
    story_id: MAIN,
    path: expect.stringMatching(FILE),
    replace_existing: true,
  });
  expect(third.op_id).not.toBe(second.op_id);
});

test("an unanswered export is sent again with the same op_id", async ({
  page,
}) => {
  const ipc = await open(page, {
    faults: [
      { command: "vaultPackageExport", code: "op.timeout", after: true },
    ],
  });
  await submit(page).click();
  await button(card(page), "Thử lại").click();
  await expect(heading(page)).toHaveText(DONE);
  const [first, second] = await ipc.requests("vaultPackageExport");
  expect(second).toEqual(first);
  expect(await ipc.requests("vaultSavePick")).toHaveLength(1);
});

test("a lost destination opens the save dialog again", async ({ page }) => {
  const ipc = await open(page, {
    faults: [{ command: "vaultPackageExport", code: "io.permission" }],
  });
  await submit(page).click();
  await expect(card(page)).toContainText(
    "Máy không cho phép đọc hoặc ghi tệp này.",
  );
  await button(card(page), "Chọn thư mục khác…").click();
  await expect(heading(page)).toHaveText(DONE);
  const [first, second] = await ipc.requests("vaultPackageExport");
  expect(second).toEqual({ ...first, op_id: second.op_id });
  expect(second.op_id).not.toBe(first.op_id);
  expect(await ipc.requests("vaultFolderPick")).toEqual([]);
});

test("another vault forgets the running package", async ({ page }) => {
  const ipc = await open(page, {
    url: "/?backup-generations=3#/p/export-markdown",
    faults: [{ command: "vaultJobStatus", callNumber: 2, hold: true }],
  });
  await submit(page).click();
  await expect.poll(ipc.held).toHaveLength(1);
  // Phục hồi rồi mở kho mới: kho đang mở đổi trong lúc việc còn chạy.
  await go(page, "#/settings/data");
  await button(page, "Phục hồi toàn Thư viện…").click();
  const restore = page.getByRole("dialog");
  await button(restore, "Tiếp").click();
  await button(restore, "Phục hồi").click();
  await button(restore, "Mở kho mới").click();
  await expect(heading(page)).toHaveText("Thư viện");
  await ipc.release("vaultJobStatus", 2);
  await page.waitForTimeout(3 * PARAMS.goi.chu_ky_hoi_tien_do);
  const [{ op_id }] = await ipc.requests("vaultPackageExport");
  const polls = (await ipc.requests("vaultJobStatus")).filter(
    ({ job_id }) => job_id === op_id,
  );
  expect(polls).toHaveLength(2);
  await go(page, "#/p/export-markdown");
  await expect(heading(page)).toHaveText("Xuất Markdown");
  await expect(card(page)).toHaveCount(0);
});

test("a read-only vault still exports the package", async ({ page }) => {
  await open(page, { url: `/?vault=read-only${SCREEN.slice(1)}` });
  await submit(page).click();
  await expect(heading(page)).toHaveText(DONE);
});

// Ca 12b: cả gói lẫn Markdown mở được nơi lưu; nơi lưu đã mất thì nói rõ, không nhắc tới thư mục kho.
for (const kind of ["package", "Markdown"])
  test(`case 12b opens the folder of a finished ${kind} export`, async ({
    page,
  }) => {
    const ipc = await open(page, {
      faults: [
        {
          command: "vaultJobFolderShow",
          callNumber: 2,
          code: "vault.not_found",
        },
      ],
    });
    if (kind === "package") await submit(page).click();
    else {
      await button(page, "Chọn…").click();
      await button(page, "Xuất").click();
    }
    await expect(heading(page)).toHaveText(/^Đã xuất/);
    await button(card(page), "Mở thư mục").click();
    await button(card(page), "Đóng").click();
    const result = page.getByRole("region", { name: /^Đã xuất/ });
    const open_ = button(result, "Mở thư mục");
    await expect(result.getByRole("alert")).toHaveCount(0);
    await open_.click();
    await expect(result.getByRole("alert")).toHaveText(
      "Không còn tới được nơi lưu: ổ đã rút hoặc đường dẫn đã mất.",
    );
    await open_.click();
    await expect(result.getByRole("alert")).toHaveCount(0);
    const command = kind === "package" ? "vaultPackageExport" : "vaultExport";
    const [{ op_id }] = await ipc.requests(command);
    expect(await ipc.requests("vaultJobFolderShow")).toEqual(
      Array.from({ length: 3 }, () => ({ job_id: op_id })),
    );
  });

test("an empty vault offers no package", async ({ page }) => {
  await open(page, { state: { ...vault(), stories: [], chapters: [] } });
  await expect(submit(page)).toBeDisabled();
});

test("fits windows of 1440, 1100 and 840 px", async ({ page }) => {
  await open(page);
  for (const size of [
    { width: 1440, height: 900 },
    { width: 1100, height: 700 },
    { width: 840, height: 700 },
  ]) {
    await page.setViewportSize(size);
    await submit(page).scrollIntoViewIfNeeded();
    await expect(submit(page)).toBeInViewport({ ratio: 1 });
    const overflow = await page.evaluate(() => {
      const pane = document.querySelector("[data-scroll-pane]");
      return pane.scrollWidth - pane.clientWidth;
    });
    expect(overflow).toBe(0);
  }
});

// Hộp lưu của Windows đã hỏi thay tệp có sẵn; lượt ghi lỗi rồi «Thử lại» thì không hỏi lần nữa.
test("P-C50 row 6: a retry keeps the consent given in the save dialog", async ({
  page,
}) => {
  const ipc = await open(page);
  await submit(page).click();
  await expect(heading(page)).toHaveText(DONE);
  await button(card(page), "Đóng").click();
  await go(page, "#/settings/data");
  await expect(heading(page)).not.toHaveText(DONE);
  await go(page, SCREEN.slice(2));
  const error = {
    code: "op.timeout",
    retry: true,
    detail: null,
    fields: null,
  };
  await ipc.fail("vaultJobStatus", undefined, undefined, {
    replace: { phase: "failed", item_count: 0, receipt: null, error },
  });
  await submit(page).click();
  await button(card(page), "Thử lại").click();
  await expect(heading(page)).toHaveText(DONE);
  await expect(dialog(page)).toHaveCount(0);
  const [, second, third] = await ipc.requests("vaultPackageExport");
  expect(second).toMatchObject({ path: null, replace_existing: false });
  expect(third).toMatchObject({
    path: expect.stringMatching(FILE),
    replace_existing: true,
  });
  expect(await ipc.requests("vaultSavePick")).toHaveLength(2);
});

// Câu của lượt sao lưu hay lượt lưu chữ không được hiện ở lượt xuất.
for (const [code, fields, message] of [
  ["input.too_large", null, "Truyện này quá lớn để xuất thành một gói."],
  [
    "io.unreadable",
    [{ field: "m01_idea", reason_key: "missing_codec" }],
    "Chưa xuất được gói vì bản này chưa xuất được phần Ý tưởng.",
  ],
  // Không biết tên phần thì vẫn là câu của lượt xuất, không phải câu đọc tệp.
  ...[
    { field: "wiki_profiles", reason_key: "missing_record" },
    { field: "unknown_table", reason_key: "unsupported_table" },
  ].map((field) => [
    "io.unreadable",
    [field],
    "Chưa xuất được gói vì bản này chưa xuất được một phần của Truyện.",
  ]),
])
  test(`P-C50 row 5: ${[code, fields?.[0].reason_key].filter(Boolean).join(" ")} has its own sentence`, async ({
    page,
  }) => {
    await open(page, {
      faults: [
        {
          command: "vaultJobStatus",
          callNumber: 1,
          replace: {
            phase: "failed",
            item_count: 0,
            receipt: null,
            error: { code, retry: false, detail: null, fields },
          },
        },
      ],
    });
    await submit(page).click();
    await expect(card(page)).toContainText(message);
  });

const closing = (page) =>
  page.getByRole("dialog", { name: "Dừng xuất và đóng?" });
const askToClose = (page) =>
  page.evaluate(() => {
    window.closeResult = window.lilikanSample.requestClose();
  });
const closed = (page) => page.evaluate(() => window.closeResult);

test("P-C50 row 10: the question is not in the page until it is asked", async ({
  page,
}) => {
  await open(page);
  await expect(submit(page)).toBeVisible();
  await expect(page.getByText("Dừng xuất và đóng?")).toHaveCount(0);
});

test("P-C50 row 10: closing during an export asks, and staying lets it finish", async ({
  page,
}) => {
  const ipc = await open(page, {
    faults: [{ command: "vaultJobStatus", callNumber: 1, hold: true }],
  });
  await submit(page).click();
  await expect.poll(ipc.held).toHaveLength(1);
  await askToClose(page);
  await expect(button(closing(page), "Ở lại")).toBeFocused();
  expect(await closed(page)).toBe(false);
  await askToClose(page);
  await expect(closing(page)).toHaveCount(1);
  await button(closing(page), "Ở lại").click();
  await expect(closing(page)).toBeHidden();
  await ipc.release("vaultJobStatus", 1);
  await expect(heading(page)).toHaveText(DONE);
  expect(await ipc.requests("vaultJobCancel")).toEqual([]);
  // Xong rồi thì đóng ngay, không hỏi.
  await askToClose(page);
  expect(await closed(page)).toBe(true);
});

test("P-C50 row 10: stopping cancels the export and waits for it to end", async ({
  page,
}) => {
  const ipc = await open(page, {
    faults: [{ command: "vaultJobStatus", callNumber: 1, hold: true }],
  });
  await submit(page).click();
  await expect.poll(ipc.held).toHaveLength(1);
  await askToClose(page);
  await button(closing(page), "Dừng xuất và đóng").click();
  await expect.poll(() => ipc.requests("vaultJobCancel")).toHaveLength(1);
  const [exported] = await ipc.requests("vaultPackageExport");
  const [cancelled] = await ipc.requests("vaultJobCancel");
  expect(cancelled.job_id).toBe(exported.op_id);
  await expect(closing(page)).toBeHidden();
  // Hỏi lại tiến độ sau lệnh hủy, tức là chờ lõi dọn xong mới đóng. Lượt hỏi của thẻ vẫn đang bị giữ.
  await expect
    .poll(async () => {
      const names = (await ipc.calls()).map(({ command }) => command);
      return (
        names.lastIndexOf("vaultJobStatus") - names.indexOf("vaultJobCancel")
      );
    })
    .toBeGreaterThan(0);
});
