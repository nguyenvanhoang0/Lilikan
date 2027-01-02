// nhóm: translation-terms
import { expect, test } from "@playwright/test";
import { pageWidth } from "./support/page-scroll.js";
import { sampleIpc } from "./support/sample-ipc.js";

// «Lấy từ Truyện khác…» của bảng thuật ngữ (phiếu P-G91), trên bảng mẫu A28 của Truyện đầu.

const STORY = "00000000-0000-0000-0000-000000000010";
const OTHER = "2c31458a-e9f9-5883-9bbc-d7f5317ba6a3";
const TIMEOUT = "Việc đang chạy mất quá nhiều thời gian. Thử lại sau.";
const COPY = "Lấy từ Truyện khác…";

const ipc = (page) => sampleIpc((run, arg) => page.evaluate(run, arg));
const copies = async (page) =>
  (await ipc(page).calls())
    .filter(({ command }) => command === "trTermCopy")
    .map(({ req }) => req);
const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const dialog = (page) => page.getByRole("dialog");
const toast = (page) => page.locator("[data-toast]");
const group = (page, name) =>
  page.getByRole("button", { name: new RegExp(`^${name} \\d+$`) });
const row = (page, name) =>
  page
    .locator("[data-item]")
    .filter({ has: page.locator(".name", { hasText: `${name} → ` }) });
const pairDropdown = (page) =>
  page.getByRole("combobox", { name: "Cặp ngôn ngữ" });
const tableMenu = (page) => button(page, "Lệnh của bảng thuật ngữ");

async function open(
  page,
  { faults = [], query = "&terms=design", story = OTHER } = {},
) {
  await page.addInitScript((items) => {
    globalThis.lilikanSample = { calls: [], held: [], faults: items };
  }, faults);
  await page.goto(`/?${query}#/p/translation-terms?story=${story}`);
  await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
}

// Bảng của Truyện kia chưa có cặp nào: chọn dòng VI → EN của Truyện đầu rồi xem trước.
async function preview(page) {
  await button(page, COPY).click();
  await dialog(page)
    .getByRole("option", { name: /VI → EN/ })
    .click();
  await button(dialog(page), "Xem trước").click();
  await expect(page.locator("[data-copy-preview]")).toBeVisible();
}

const submit = (page) =>
  dialog(page).getByRole("button", { name: /^Lấy \d+ mục$/ });

test("terms of another story fill an empty table, link profiles and come off in one undo", async ({
  page,
}) => {
  await open(page);
  await preview(page);
  const link = dialog(page).getByRole("checkbox", {
    name: "Gắn luôn 3 mục vào hồ sơ cùng tên",
  });
  await expect(link).toBeChecked();
  await expect(dialog(page)).toContainText("Bến Gió, Kiếm Tâm, Ông Sáu");
  await submit(page).click();
  await expect(dialog(page)).toBeHidden();
  await expect(toast(page)).toContainText("Đã lấy 7 thuật ngữ từ «");
  await expect(toast(page)).toContainText("Đã gắn 3 mục vào hồ sơ cùng tên.");
  await expect(group(page, "Đã duyệt")).toHaveAccessibleName("Đã duyệt 7");
  await expect(group(page, "Đề xuất")).toHaveCount(0);
  await expect(row(page, "Bến Gió")).toContainText("Windward Wharf");
  await button(toast(page), "Hoàn tác").click();
  await expect(toast(page)).toContainText("Đã gỡ 7 thuật ngữ vừa lấy.");
  await expect(group(page, "Đã duyệt")).toHaveCount(0);
  const [taken, undone] = await copies(page);
  expect(taken.change).toEqual({
    kind: "copy",
    from: {
      story_id: STORY,
      pair: { source_lang: "vi", target_lang: "en" },
    },
    link_profiles: true,
  });
  expect(undone.change).toEqual({ kind: "undo", target_op_id: taken.op_id });
});

test("the preview names what the table already has and lists every name", async ({
  page,
}) => {
  await open(page);
  await preview(page);
  await dialog(page).getByRole("checkbox").uncheck();
  await submit(page).click();
  await expect(toast(page)).not.toContainText("Đã gắn");

  // Mục đã sửa nằm ở Đề xuất vẫn tính là đã có.
  await row(page, "ghe").dblclick();
  await dialog(page)
    .getByLabel(/^Đích · /)
    .fill("boat");
  await button(dialog(page), "Lưu").click();
  await expect(group(page, "Đề xuất")).toHaveAccessibleName("Đề xuất 1");

  await tableMenu(page).click();
  await page.getByRole("menuitem", { name: COPY, exact: true }).click();
  await dialog(page).locator("[role=option]:not([aria-disabled])").click();
  await button(dialog(page), "Xem trước").click();
  await expect(dialog(page)).toContainText(
    "Bảng này đã có mọi mục Đã duyệt của Truyện đó.",
  );
  await expect(submit(page)).toBeDisabled();
  // Nhiều hơn năm tên: câu kể năm tên, mở ra thì đủ bảy.
  await dialog(page)
    .getByText(/^7 mục bảng này đã có nên bỏ qua: .* và 2 mục khác$/)
    .click();
  await expect(dialog(page).getByRole("listitem")).toHaveCount(7);
  await button(dialog(page), "Hủy").click();
  await expect(dialog(page)).toBeHidden();
  await expect(tableMenu(page)).toBeFocused();
});

test("undoing after an edit keeps and names the edited term", async ({
  page,
}) => {
  await open(page, {
    faults: [
      {
        command: "trTermCopy",
        callNumber: 2,
        patch: { terms: 6, untouched: ["ghe"] },
      },
    ],
  });
  await preview(page);
  await submit(page).click();
  await button(toast(page), "Hoàn tác").click();
  await expect(toast(page)).toContainText(
    "Đã sửa sau khi lấy nên giữ lại: ghe.",
  );
});

test("a lost answer is sent again with the same operation", async ({
  page,
}) => {
  await open(page, {
    faults: [{ command: "trTermCopy", code: "op.timeout", after: true }],
  });
  await preview(page);
  await submit(page).click();
  await expect(dialog(page).getByRole("alert")).toHaveText(TIMEOUT);
  // Đổi lựa chọn lúc này sẽ thành một lượt khác, nên ô chọn khóa tới khi biết kết quả.
  await expect(dialog(page).getByRole("checkbox")).toBeDisabled();
  await button(dialog(page), "Thử lại").click();
  await expect(group(page, "Đã duyệt")).toHaveAccessibleName("Đã duyệt 7");
  const sent = await copies(page);
  expect(sent).toHaveLength(2);
  expect(sent[1]).toEqual(sent[0]);
});

test("leaving after a lost answer shows what the vault already took", async ({
  page,
}) => {
  await open(page, {
    faults: [{ command: "trTermCopy", code: "op.timeout", after: true }],
  });
  await preview(page);
  await submit(page).click();
  await expect(dialog(page).getByRole("alert")).toHaveText(TIMEOUT);
  await page.keyboard.press("Escape");
  await expect(dialog(page)).toBeHidden();
  await expect(pairDropdown(page)).toContainText("VI → EN");
  await expect(group(page, "Đã duyệt")).toHaveAccessibleName("Đã duyệt 7");
});

test("a story that cannot be used is dimmed with its reason", async ({
  page,
}) => {
  await open(page, { story: STORY });
  await tableMenu(page).focus();
  await page.keyboard.press("Enter");
  await page.keyboard.press("Enter");
  const option = dialog(page).getByRole("option").first();
  await expect(option).toHaveAttribute("aria-disabled", "true");
  await expect(option).toContainText("Chưa có mục Đã duyệt cho VI → EN");
  await option.click({ force: true });
  await expect(button(dialog(page), "Xem trước")).toBeDisabled();
  await page.keyboard.press("Escape");
  await expect(tableMenu(page)).toBeFocused();
});

test("an archived story is listed as such and can be chosen", async ({
  page,
}) => {
  const pair = { source_lang: "vi", target_lang: "en" };
  await open(page, {
    story: STORY,
    // Lượt đọc lúc mở màn, lúc mở hộp và lúc xem trước.
    faults: Array.from({ length: 3 }, () => ({
      command: "trTermCopyPreview",
      replace: {
        stories: [
          {
            story_id: OTHER,
            title: "Phần một",
            archived: true,
            pairs: [{ ...pair, pending: 0, approved: 1, rejected: 0 }],
          },
        ],
        preview: {
          terms: 1,
          existing: [],
          linkable: [],
          ambiguous: ["Cô Ba"],
        },
      },
    })),
  });
  await tableMenu(page).click();
  await page.getByRole("menuitem", { name: COPY, exact: true }).click();
  await dialog(page)
    .getByRole("option", { name: "Phần một · Lưu trữ" })
    .click();
  await button(dialog(page), "Xem trước").click();
  await expect(dialog(page)).toContainText(
    "1 mục có nhiều hồ sơ cùng tên nên để chưa gắn: Cô Ba",
  );
  await expect(dialog(page).getByRole("checkbox")).toHaveCount(0);
});

test("one story or a read-only vault dims the command and says why", async ({
  page,
}) => {
  await open(page, {
    story: STORY,
    faults: [
      {
        command: "trTermCopyPreview",
        replace: { stories: [], preview: null },
      },
    ],
  });
  const item = page.getByRole("menuitem", { name: COPY, exact: true });
  await tableMenu(page).click();
  await expect(item).toHaveAttribute("aria-disabled", "true");
  await expect(item).toContainText("Kho chưa có Truyện nào khác.");

  await page.goto(
    `/?terms=design&vault=read-only#/p/translation-terms?story=${STORY}`,
  );
  await tableMenu(page).click();
  await expect(item).toHaveAttribute("aria-disabled", "true");
  await expect(item).toContainText("Kho đang mở chỉ đọc.");
  await page.goto(
    `/?terms=design&vault=read-only#/p/translation-terms?story=${OTHER}`,
  );
  await expect(button(page, COPY)).toBeDisabled();
  await expect(
    page.locator(".actions").getByText("Kho đang mở chỉ đọc."),
  ).toBeVisible();
});

test("the feature turned off leaves no way in", async ({ page }) => {
  await open(page, {
    story: STORY,
    faults: [{ command: "trTermList", patch: { enabled: false } }],
  });
  await expect(page.locator("[data-terms-off]")).toBeVisible();
  await expect(tableMenu(page)).toHaveCount(0);
  await expect(button(page, COPY)).toHaveCount(0);
});

test("the preview stays inside the window at both widths", async ({ page }) => {
  await open(page);
  await preview(page);
  for (const width of [1100, 1440]) {
    await page.setViewportSize({ width, height: 800 });
    const box = await dialog(page).boundingBox();
    expect(box.x).toBeGreaterThanOrEqual(0);
    expect(box.x + box.width).toBeLessThanOrEqual(width);
    const action = await submit(page).boundingBox();
    expect(action.y + action.height).toBeLessThanOrEqual(box.y + box.height);
    expect(await pageWidth(page)).toBe(width);
  }
});
