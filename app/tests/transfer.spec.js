// nhóm: transfer
import { expect, test } from "@playwright/test";
import { pageTop } from "./support/page-scroll.js";
import {
  applyToAll,
  choiceOf,
  choicesFor,
  importRequest,
} from "../src/lib/features/transfer/transfer.ts";
import { expectClearOfRail } from "./support/job-card";

// Nhập gói và xuất Markdown trên dữ liệu mẫu (phiếu P-B85).

const dialog = (page) => page.getByRole("dialog");
const heading = (page) => page.getByRole("heading", { level: 1 });
const button = (root, name) => root.getByRole("button", { name, exact: true });
const card = (page) => page.getByRole("region", { name: "Việc nền" });
const table = (page) =>
  page.getByRole("table", { name: "Mục trùng ID nhưng khác nội dung" });
const applyAll = (page, name) =>
  page
    .getByRole("radiogroup", { name: "Áp cho tất cả" })
    .getByRole("radio", { name });
const choice = (page, title, name) =>
  page
    .getByRole("radiogroup", { name: `Cách xử lý ${title}`, exact: true })
    .getByRole("radio", { name });
const path = (page) => page.locator("[data-path]");

const CHAPTER_12 = "Chương 12 · Cầu Bến Gió";
const CHAPTER_14 = "Chương 14 · Lá thư gấp tư";
const SAU = "Ông Sáu";
const COLLIDING = "Chương 9 · Nước lên";
// Vào Lưu trữ cùng Quyển nên không chép riêng được.
const BLOCKED = "Chương 34 · Ra cửa sông";
const BLOCKED_REASON =
  "Chương này vào Lưu trữ cùng Quyển 3. Muốn có bản sao thì chép cả Quyển.";
const NEXT = "Tiếp: chọn cách xử lý";
const STEP_MS = 500;

async function open(page, id, query = "") {
  // Ngày trong mẫu ở tháng 12/2026: giờ máy sang năm khác thì màn ghi thêm năm.
  await page.clock.install({ time: new Date(2026, 11, 20, 9) });
  await page.goto(`/#/p/${id}${query}`);
  await expect(page.locator("[data-feature-frame]")).toBeVisible();
}

const openImport = (page, query) => open(page, "import-package-sample", query);
const openExport = (page, query) => open(page, "export-markdown-sample", query);

async function openResolve(page, query) {
  await openImport(page, query);
  await button(page, NEXT).click();
  await expect(table(page)).toBeVisible();
}

// Chọn bằng nhãn như chuột của tác giả; ô radio nằm trong suốt trên nhãn. `force` không chờ hàng đứng yên: danh sách
// vừa vẽ còn dời thì cú bấm trượt, bấm lại.
const select = (radio) =>
  expect(() => radio.check({ force: true, timeout: 2000 })).toPass();

async function expectChoices(page, expected) {
  for (const [title, name] of Object.entries(expected))
    await expect(choice(page, title, name)).toBeChecked();
}

async function finishJob(page) {
  await page.clock.runFor(STEP_MS * 12);
}

test.describe("rules", () => {
  const item = (id, collides = false) => ({
    id,
    kind: "chapter",
    title: id,
    stories: [],
    collides,
    edited: null,
    copy_blocked: null,
    take_blocked: null,
    kept: [],
  });
  const blocked = (id, collides) => ({
    ...item(id, collides),
    copy_blocked: "reason",
  });
  const items = [item("a"), item("b"), item("x", true)];

  test("defaults change nothing in the vault", () => {
    expect(items.map((entry) => choiceOf(entry, {}))).toEqual([
      "keep_local",
      "keep_local",
      "skip",
    ]);
  });

  test("applying to all leaves items without that choice alone", () => {
    const chosen = { x: "copy" };
    expect(applyToAll(items, chosen, "take_incoming")).toEqual({
      a: "take_incoming",
      b: "take_incoming",
      x: "copy",
    });
    expect(applyToAll(items, {}, "copy")).toEqual({
      a: "copy",
      b: "copy",
      x: "copy",
    });
  });

  test("an item that cannot be copied alone offers the other choices", () => {
    expect(choicesFor(blocked("a"))).toEqual(["keep_local", "take_incoming"]);
    expect(choicesFor(blocked("x", true))).toEqual(["skip"]);
  });

  test("copying all leaves blocked items alone and never sends their copy", () => {
    const mixed = [item("a"), blocked("b"), blocked("c"), blocked("x", true)];
    const chosen = applyToAll(mixed, { b: "take_incoming" }, "copy");
    expect(chosen).toEqual({ a: "copy", b: "take_incoming" });
    const preview = { items: mixed, unsupported: [] };
    expect(importRequest(preview, chosen).decisions).toEqual({
      a: "copy",
      b: "take_incoming",
      c: "keep_local",
    });
    // Lựa chọn cũ không còn hợp thì về mặc định, không gửi đi.
    const stale = { a: "copy", b: "copy", c: "copy", x: "copy" };
    expect(importRequest(preview, stale).decisions).toEqual({
      a: "copy",
      b: "keep_local",
      c: "keep_local",
    });
  });

  test("a skipped item sends no decision", () => {
    const preview = { items, unsupported: ["Lịch hư cấu"] };
    expect(importRequest(preview, { a: "copy" })).toEqual({
      decisions: { a: "copy", b: "keep_local" },
      allow_partial: true,
    });
  });
});

test.describe("import", () => {
  test("shows the counts before writing, then the five items and defaults", async ({
    page,
  }) => {
    await openImport(page);
    await expect(heading(page)).toHaveText("Nhập gói · xem trước");
    const main = page.getByRole("main");
    await expect(main).toContainText(
      "Mua-gio-chuong.lilikan · chưa ghi gì vào kho.",
    );
    await expect(main).toContainText("355 · tạo 05/12 18:02");
    await expect(main).toContainText(
      "2 liên kết tới hồ sơ Wiki không có trong gói và trong kho",
    );
    await expect(
      main.getByRole("listitem").filter({ visible: true }),
    ).toHaveText([
      /^\s*Chương:\s*134 trong gói, 12 mới\s*$/,
      /^\s*Hồ sơ:\s*5 trong gói, 2 mới\s*$/,
      /^\s*14\s*mục mới\s*$/,
      /^\s*120\s*trùng hệt, dùng lại\s*$/,
      /^\s*4\s*khác nhau, cần chọn\s*$/,
      /^\s*1\s*xung đột định danh\s*$/,
    ]);
    await expect(card(page)).toHaveCount(0);

    await button(page, NEXT).click();
    await expect(heading(page)).toHaveText("Nhập gói · 5 mục cần bạn chọn");
    await expect(heading(page)).toBeFocused();
    await expectChoices(page, {
      [CHAPTER_12]: "Giữ trong kho",
      [CHAPTER_14]: "Giữ trong kho",
      [SAU]: "Giữ trong kho",
      [BLOCKED]: "Giữ trong kho",
      [COLLIDING]: "Bỏ mục này",
    });
    await expect(choice(page, COLLIDING, "Nhận từ gói")).toHaveCount(0);
    for (const name of ["Giữ bản trong kho", "Nhận bản trong gói"])
      await expect(applyAll(page, name)).not.toBeChecked();
    await expect(table(page)).toContainText(
      /Trong kho sửa hôm nay 11:42 · trong gói sửa 05\/12 18:02/,
    );
    await expect(table(page)).toContainText(
      "Hồ sơ Dùng chung · đang dùng ở: Mùa gió chướng, Đồ ma lệnh",
    );
  });

  test("applies one choice to all, then changes a single item", async ({
    page,
  }) => {
    await openResolve(page);
    await select(applyAll(page, "Nhận bản trong gói"));
    await expectChoices(page, {
      [CHAPTER_12]: "Nhận từ gói",
      [CHAPTER_14]: "Nhận từ gói",
      [SAU]: "Nhận từ gói",
      [BLOCKED]: "Nhận từ gói",
      [COLLIDING]: "Bỏ mục này",
    });
    await select(choice(page, CHAPTER_14, "Tạo bản sao"));
    await expectChoices(page, {
      [CHAPTER_12]: "Nhận từ gói",
      [CHAPTER_14]: "Tạo bản sao",
      [SAU]: "Nhận từ gói",
      [BLOCKED]: "Nhận từ gói",
      [COLLIDING]: "Bỏ mục này",
    });
    // Không còn đúng cho mọi mục, và bấm lại phải áp được lần nữa.
    await expect(applyAll(page, "Nhận bản trong gói")).not.toBeChecked();
    await select(applyAll(page, "Nhận bản trong gói"));
    await expectChoices(page, { [CHAPTER_14]: "Nhận từ gói" });
  });

  test("copying all skips the item that cannot be copied alone", async ({
    page,
  }) => {
    await openResolve(page);
    const row = table(page).getByRole("row").filter({ hasText: BLOCKED });
    const copy = choice(page, BLOCKED, "Tạo bản sao");
    await expect(copy).toBeVisible();
    await expect(copy).toBeDisabled();
    await expect(row).toContainText(BLOCKED_REASON);
    await expect(table(page).getByText(BLOCKED_REASON)).toHaveCount(1);
    // Mờ hơn lựa chọn bấm được cùng hàng.
    const color = (name) =>
      row
        .getByText(name, { exact: true })
        .evaluate((node) => getComputedStyle(node).color);
    expect(await color("Tạo bản sao")).not.toBe(await color("Nhận từ gói"));

    await select(choice(page, BLOCKED, "Nhận từ gói"));
    await select(applyAll(page, "Tạo bản sao"));
    const expected = {
      [CHAPTER_12]: "Tạo bản sao",
      [CHAPTER_14]: "Tạo bản sao",
      [SAU]: "Tạo bản sao",
      [BLOCKED]: "Nhận từ gói",
      [COLLIDING]: "Tạo bản sao",
    };
    await expectChoices(page, expected);
    // Bấm thẳng vào chữ mờ cũng không đổi.
    await row.getByText("Tạo bản sao", { exact: true }).click({ force: true });
    await expectChoices(page, expected);
    // Phím mũi tên đi qua lựa chọn mờ.
    await choice(page, BLOCKED, "Nhận từ gói").focus();
    await page.keyboard.press("ArrowRight");
    await expectChoices(page, { [BLOCKED]: "Giữ trong kho" });
  });

  test("keeps the choices after going back", async ({ page }) => {
    await openResolve(page);
    await select(choice(page, SAU, "Tạo bản sao"));
    await select(choice(page, COLLIDING, "Tạo bản sao"));
    await button(page, "Quay lại").click();
    await expect(heading(page)).toHaveText("Nhập gói · xem trước");
    await button(page, NEXT).click();
    await expectChoices(page, {
      [CHAPTER_12]: "Giữ trong kho",
      [SAU]: "Tạo bản sao",
      [COLLIDING]: "Tạo bản sao",
    });
  });

  test("runs to the end and counts what was written", async ({ page }) => {
    await openResolve(page);
    await select(choice(page, SAU, "Nhận từ gói"));
    await button(page, "Nhập").click();
    await expect(card(page)).toContainText("Nhập gói · Mua-gio-chuong.lilikan");
    await expect(card(page)).toContainText("Đang chờ tới lượt");
    await page.clock.runFor(STEP_MS);
    await expect(card(page)).toContainText("Đang chạy · đã xử lý 40 mục");
    await expect(card(page)).toContainText("Bạn vẫn viết được trong lúc chạy.");
    await expect(card(page)).not.toContainText("%");
    await expect(button(page, "Nhập")).toBeDisabled();
    await expect(choice(page, SAU, "Giữ trong kho")).toBeDisabled();
    await finishJob(page);
    await expect(card(page)).toContainText("Xong · 15 mục");
    // Khung thôi mời chọn và nêu kết quả (HD-264).
    await expect(heading(page)).toHaveText("Đã nhập 15 mục");
    await expect(page.getByRole("main")).toContainText("12 Chương · 3 hồ sơ");
    await button(card(page), "Đóng").click();
    await expect(card(page)).toHaveCount(0);
    await button(page.getByRole("main"), "Đóng").click();
    await expect(page).toHaveURL(/#\/library$/);
  });

  test("stops midway, says what is kept and runs again", async ({ page }) => {
    await openResolve(page);
    await select(choice(page, SAU, "Nhận từ gói"));
    await button(page, "Nhập").click();
    await page.clock.runFor(STEP_MS * 2);
    await button(card(page), "Hủy").click();
    await expect(card(page)).toContainText("Đã dừng");
    await expect(card(page)).toContainText(
      "Việc đang chạy đã dừng. Bạn có thể chạy lại. Mục đã nhập xong vẫn giữ.",
    );
    await finishJob(page);
    await expect(card(page)).toContainText("Đã dừng");
    await button(card(page), "Chạy lại").click();
    await finishJob(page);
    await expect(card(page)).toContainText("Xong · 15 mục");
  });

  test("closing a stopped job returns to the same choices", async ({
    page,
  }) => {
    await openResolve(page);
    await select(choice(page, SAU, "Nhận từ gói"));
    await button(page, "Nhập").click();
    await button(card(page), "Hủy").click();
    await button(card(page), "Đóng").click();
    await expect(card(page)).toHaveCount(0);
    await expect(heading(page)).toBeFocused();
    await expectChoices(page, { [SAU]: "Nhận từ gói" });
    await expect(button(page, "Nhập")).toBeEnabled();
  });

  test("a package that adds nothing offers only to close", async ({ page }) => {
    await openImport(page, "?case=same");
    await expect(heading(page)).toHaveText("Không có gì mới");
    await expect(page.getByRole("main")).toContainText(
      "Mọi mục trong gói đã có trong kho và giống hệt. Lilikan không ghi gì.",
    );
    await expect(button(page, "Nhập")).toHaveCount(0);
    await button(page.getByRole("main"), "Đóng").click();
    await expect(page).toHaveURL(/#\/library$/);
  });

  test("a package without differing items skips the second step", async ({
    page,
  }) => {
    await openImport(page, "?case=new_only");
    await expect(button(page, NEXT)).toHaveCount(0);
    await button(page, "Nhập").click();
    await finishJob(page);
    await expect(card(page)).toContainText("Xong · 14 mục");
  });

  test("names the part Lilikan does not understand yet", async ({ page }) => {
    await openImport(page, "?case=partial");
    await expect(page.getByRole("main")).toContainText(
      "Lilikan chưa hiểu phần Lịch hư cấu nên giữ nguyên phần đó trong gói. Các phần còn lại được nhập.",
    );
  });
});

test.describe("export", () => {
  test("exports the second volume and reports the file count", async ({
    page,
  }) => {
    await openExport(page);
    await expect(page.getByRole("combobox", { name: "Quyển" })).toContainText(
      "Quyển 2 · Gió chướng · 25 Chương",
    );
    await button(page, "Chọn…").click();
    await expect(path(page)).toHaveAttribute("title", /^D:\\Tài liệu\\/);
    await button(page, "Xuất").click();
    await expect(card(page)).toContainText("Xuất Markdown · Quyển 2");
    await page.clock.runFor(STEP_MS);
    await expect(card(page)).toContainText("Đang chạy");
    await finishJob(page);
    await expect(card(page)).toContainText("Xong · 25 tệp");
    await expect(heading(page)).toHaveText("Đã xuất 25 tệp");
    const main = page.getByRole("main");
    await expect(main).toContainText(
      /007-Cầu Bến Gió\.md\s*·\s*008-Lá thư gấp tư\.md\s*…/,
    );
    await expect(main).toContainText(
      "Một số tên tệp được rút gọn cho vừa giới hạn của Windows.",
    );
    await expect(button(page, "Mở thư mục")).toHaveCount(0);
    // Đóng thẻ thì kết quả vẫn còn.
    await button(card(page), "Đóng").click();
    await expect(card(page)).toHaveCount(0);
    await expect(heading(page)).toHaveText("Đã xuất 25 tệp");
    await expect(heading(page)).toBeFocused();
  });

  test("follows the scope, the story and the archive box", async ({ page }) => {
    await openExport(page);
    const scope = (name) =>
      page
        .getByRole("radiogroup", { name: "Phạm vi xuất" })
        .getByRole("radio", { name });
    await select(scope("Chương"));
    await expect(page.getByRole("combobox", { name: "Chương" })).toBeVisible();
    await select(scope("Truyện"));
    await expect(page.getByRole("combobox")).toHaveCount(2);
    await page.getByRole("combobox", { name: "Truyện" }).click();
    await page.getByRole("option", { name: "Nhà ga cuối tuyến" }).click();
    await select(scope("Quyển"));
    await expect(page.getByText("Truyện này chưa có Quyển.")).toBeVisible();
    await expect(button(page, "Xuất")).toBeDisabled();
    await page.getByRole("combobox", { name: "Truyện" }).click();
    await page.getByRole("option", { name: "Mùa gió chướng" }).click();
    await page.getByRole("combobox", { name: "Quyển" }).click();
    await page.getByRole("option", { name: /^Quyển 2/ }).click();
    await page
      .getByRole("checkbox", { name: "Gồm cả Chương đang ở Lưu trữ" })
      .check();
    await button(page, "Xuất").click();
    await finishJob(page);
    await expect(heading(page)).toHaveText("Đã xuất 27 tệp");
  });

  test("asks before replacing files and gives focus back on Esc", async ({
    page,
  }) => {
    await openExport(page);
    await button(page, "Xuất").click();
    await finishJob(page);
    await button(
      page.getByRole("region", { name: "Đã xuất 25 tệp" }),
      "Đóng",
    ).click();
    await expect(page).toHaveURL(/#\/library$/);
    await page.evaluate(() => (location.hash = "#/p/export-markdown-sample"));
    await expect(heading(page)).toHaveText("Xuất Markdown");

    await button(page, "Xuất").click();
    await expect(dialog(page)).toContainText("Thay tệp cũ?");
    await expect(card(page)).toHaveCount(0);
    // `Dialog` chung đồng bộ lại ở sự kiện `close` đến sau; mở lại hộp trước lúc đó thì sự kiện ấy đóng luôn hộp mới.
    await dialog(page).evaluate((node) =>
      node.addEventListener("close", () => (window.dialogClosed = true)),
    );
    await page.keyboard.press("Escape");
    await expect
      .poll(() => page.evaluate(() => window.dialogClosed))
      .toBe(true);
    await expect(dialog(page)).toBeHidden();
    await expect(button(page, "Xuất")).toBeFocused();

    await page.keyboard.press("Enter");
    await button(dialog(page), "Giữ tệp cũ").click();
    await expect(button(page, "Xuất")).toBeFocused();
    await button(page, "Xuất").click();
    await button(dialog(page), "Thay tệp cũ").click();
    await finishJob(page);
    await expect(heading(page)).toHaveText("Đã xuất 25 tệp");
  });

  test("needs a destination folder first", async ({ page }) => {
    await openExport(page, "?state=first");
    await expect(path(page)).toHaveText("Chưa chọn");
    await expect(button(page, "Xuất")).toBeDisabled();
    await button(page, "Chọn…").click();
    await expect(button(page, "Xuất")).toBeEnabled();
  });

  test("keys pressed while composing stay with the input method", async ({
    page,
  }) => {
    await openExport(page);
    const trigger = page.getByRole("combobox", { name: "Truyện" });
    await trigger.click();
    const filter = page.getByRole("combobox", { name: /Lọc/ });
    await filter.fill("nhà ga");
    for (const key of ["Enter", "Escape"]) {
      await filter.dispatchEvent("keydown", {
        key,
        keyCode: 229,
        isComposing: true,
        bubbles: true,
      });
      await expect(filter).toBeVisible();
    }
    await expect(trigger.first()).toContainText("Mùa gió chướng");
    await page.keyboard.press("Escape");
    await expect(filter).toBeHidden();
    await expect(trigger).toBeFocused();
    await expect(trigger).toContainText("Mùa gió chướng");
  });
});

const CHOOSE_FILE = "Chọn tệp khác…";
const CHOOSE_FOLDER = "Chọn thư mục khác…";
const ERRORS = [
  [
    "io.disk_full",
    "Ổ đích đã đầy nên chưa sao lưu hoặc xuất được.",
    "Đổi nơi lưu…",
  ],
  [
    "op.timeout.share_violation",
    "Một chương trình khác đang giữ tệp ở nơi lưu. Đóng chương trình đó rồi thử lại.",
    "Thử lại",
  ],
  [
    "io.unreadable.target_lost",
    "Không còn tới được nơi lưu: ổ đã rút hoặc đường dẫn đã mất.",
    "Chọn lại nơi lưu…",
  ],
  [
    "input.invalid.path_rejected",
    "Windows không nhận đường dẫn hoặc tên này. Chọn thư mục có đường dẫn ngắn hơn.",
    CHOOSE_FOLDER,
  ],
  ["io.permission", "Máy không cho phép đọc hoặc ghi tệp này.", CHOOSE_FOLDER],
  [
    "io.unreadable.synced_destination",
    "Thư mục này đang được OneDrive hoặc Dropbox đồng bộ nên Lilikan không lưu gói vào đây. Chọn thư mục chỉ ở trên máy.",
    "Chọn thư mục trên máy…",
  ],
  [
    "vault.format_newer",
    "Gói hoặc kho này do bản Lilikan mới hơn tạo. Cập nhật Lilikan để dùng.",
    null,
  ],
  [
    "io.unreadable",
    "Không đọc được tệp này. Tệp có thể bị hỏng hoặc không phải của Lilikan.",
    CHOOSE_FILE,
  ],
  [
    "io.unreadable.missing_asset",
    "Gói thiếu 3 ảnh nên chưa ghi gì.",
    CHOOSE_FILE,
  ],
  [
    "conflict.state",
    "Chưa làm được việc này ở trạng thái hiện tại.",
    "Xem trước lại",
  ],
  [
    "io.legacy_encoding",
    "Tệp dùng bảng mã cũ nên Lilikan chưa nhập được.",
    CHOOSE_FILE,
  ],
  [
    "vault.id_mismatch",
    "Thư mục này thuộc một kho khác nên Lilikan không nối lại.",
    CHOOSE_FOLDER,
  ],
  ["op.cancelled", "Việc đang chạy đã dừng. Bạn có thể chạy lại.", "Chạy lại"],
];

test.describe("error table", () => {
  for (const [code, message, action] of ERRORS)
    test(`${code} shows its sentence and one next step`, async ({ page }) => {
      for (const id of ["import-package-sample", "export-markdown-sample"]) {
        await open(page, id, `?error=${code}`);
        await expect(card(page)).toContainText(message);
        const names = card(page).locator(".actions").getByRole("button");
        await expect(names).toHaveText(action ? ["Đóng", action] : ["Đóng"]);
        await names.last().click();
        // Bước tiếp chạy được: thử lại thì có việc mới, còn lại thẻ đóng và màn dùng tiếp được.
        if (action === "Thử lại" || action === "Chạy lại")
          await expect(card(page)).toContainText("Đang chờ tới lượt");
        else await expect(card(page)).toHaveCount(0);
        await page.goto("about:blank");
      }
    });

  test("existing files ask a question instead of showing an error", async ({
    page,
  }) => {
    await openExport(page, "?error=conflict.state.exists");
    await expect(dialog(page)).toContainText("Thay tệp cũ?");
    await expect(card(page)).toHaveCount(0);
  });
});

test.describe("situations", () => {
  test("loading checks the package and can be left", async ({ page }) => {
    await openImport(page, "?state=loading");
    await expect(page.getByText("Đang kiểm gói")).toBeVisible();
    await expect(button(page, NEXT)).toHaveCount(0);
    await button(page, "Hủy").click();
    await expect(page).toHaveURL(/#\/library$/);
  });

  test("read only blocks writing but still lets the author look", async ({
    page,
  }) => {
    const notice = page.getByText(
      "Kho đang mở chỉ đọc. Bạn vẫn xem được nhưng chưa sửa được.",
    );
    await openResolve(page, "?state=read_only");
    await expect(notice).toBeVisible();
    await expect(button(page, "Nhập")).toBeDisabled();
    await button(page, "Quay lại").click();
    await expect(button(page, NEXT)).toBeEnabled();
    await openExport(page, "?state=read_only");
    await expect(notice).toBeVisible();
    await expect(button(page, "Xuất")).toBeDisabled();
    await page.getByRole("combobox", { name: "Quyển" }).click();
    await expect(page.getByRole("option")).toHaveCount(3);
    // Lối chạy lại trong thẻ cũng là lệnh ghi.
    await openImport(page, "?state=read_only&error=op.cancelled");
    await expect(button(card(page), "Chạy lại")).toBeDisabled();
  });
});

test("focus stays on the job card through its states", async ({ page }) => {
  await openResolve(page);
  await button(page, "Nhập").click();
  const slot = page.locator("[data-job-slot]");
  await expect(slot).toBeFocused();
  await button(card(page), "Hủy").focus();
  await page.keyboard.press("Enter");
  await expect(slot).toBeFocused();
  await button(card(page), "Thu gọn thẻ việc nền").click();
  await expect(card(page)).toHaveCount(0);
  const chip = slot.getByRole("button");
  await expect(chip).toBeFocused();
  await expect(chip).toContainText("Đã dừng");
  await page.keyboard.press("Enter");
  await expect(slot).toBeFocused();
  await expect(card(page)).toBeVisible();
});

test.describe("geometry", () => {
  const box = async (locator) => {
    const result = await locator.boundingBox();
    expect(result).not.toBeNull();
    return result;
  };

  for (const viewport of [
    { width: 1440, height: 900 },
    { width: 1100, height: 700 },
  ])
    test(
      `500 items scroll inside the table at ${viewport.width}px`,
      { tag: viewport.width === 1100 ? [] : "@lap" },
      async ({ page }) => {
        await page.setViewportSize(viewport);
        await openResolve(page, "?state=many");
        await expect(heading(page)).toHaveText(
          "Nhập gói · 501 mục cần bạn chọn",
        );
        const rows = table(page).getByRole("row");
        await expect(rows).toHaveCount(502);
        // Hàng ngoài khung nhìn chưa vẽ, hàng trong khung thì có.
        const painted = (row) =>
          row
            .getByRole("cell")
            .first()
            .evaluate((node) =>
              node.checkVisibility({ contentVisibilityAuto: true }),
            );
        await expect.poll(() => painted(rows.nth(1))).toBe(true);
        expect(await painted(rows.last())).toBe(false);
        const before = await box(rows.first());
        const pageTopBefore = await pageTop(page);
        await table(page).hover();
        await page.mouse.wheel(0, 4000);
        await expect
          .poll(() => table(page).evaluate((node) => node.scrollTop))
          .toBeGreaterThan(1000);
        expect(await pageTop(page)).toBe(pageTopBefore);
        expect(await box(rows.first())).toEqual(before);
        await expect(rows.first()).toBeInViewport({ ratio: 1 });
        await expect(button(page, "Nhập")).toBeInViewport({ ratio: 1 });
        // Đầu bảng nằm trên các hàng đang cuộn qua.
        const covered = await rows.first().evaluate((node) => {
          const { x, y, width, height } = node.getBoundingClientRect();
          const top = document.elementFromPoint(x + width - 40, y + height / 2);
          return node.contains(top);
        });
        expect(covered).toBe(true);
      },
    );

  test("fits 1100 px with targets of at least 24 px", async ({ page }) => {
    await page.setViewportSize({ width: 1100, height: 900 });
    const measure = async (root) => {
      const overflow = await page.evaluate(
        () =>
          document.querySelector("[data-scroll-pane]").scrollWidth -
          document.querySelector("[data-scroll-pane]").clientWidth,
      );
      expect(overflow).toBe(0);
      const targets = root.locator("button, input, [role=combobox]");
      const small = await targets.evaluateAll((nodes) =>
        nodes
          .filter((node) => node.getClientRects().length > 0)
          .map((node) => (node.type === "checkbox" ? node.parentElement : node))
          .map((node) => [node.outerHTML, node.getBoundingClientRect()])
          .filter(([, rect]) => rect.width < 24 || rect.height < 24)
          .map(([html]) => html),
      );
      expect(small).toEqual([]);
    };
    const main = page.getByRole("main");
    await openImport(page);
    await measure(main);
    await button(page, NEXT).click();
    await measure(main);
    // Ba lựa chọn nằm một hàng, trong cột của mình.
    const group = page.getByRole("radiogroup", {
      name: `Cách xử lý ${CHAPTER_12}`,
    });
    expect((await box(group)).height).toBeLessThan(40);
    await button(page, "Nhập").click();
    await measure(main);
    await openExport(page);
    await button(page, "Chọn…").click();
    await measure(main);
  });

  test("three choices stay on one row in a wider interface font", async ({
    page,
  }) => {
    await page.setViewportSize({ width: 1100, height: 900 });
    await openResolve(page);
    // Verdana trên Windows cùng bề rộng chữ với DejaVu Sans của máy CI Linux.
    await page.evaluate(() =>
      document.documentElement.style.setProperty(
        "--font-ui",
        '"DejaVu Sans", Verdana, sans-serif',
      ),
    );
    const group = page.getByRole("radiogroup", {
      name: `Cách xử lý ${CHAPTER_12}`,
    });
    const cell = await box(group.locator("xpath=ancestor::*[@role='cell'][1]"));
    const choices = await box(group);
    expect(choices.height).toBeLessThan(40);
    expect(cell.width).toBe(330);
    expect(choices.x + choices.width).toBeLessThanOrEqual(cell.x + cell.width);
    const overflow = await page.evaluate(
      () =>
        document.querySelector("[data-scroll-pane]").scrollWidth -
        document.querySelector("[data-scroll-pane]").clientWidth,
    );
    expect(overflow).toBe(0);
  });

  for (const [key, direction] of [
    ["Shift+Tab", "backwards"],
    ["Tab", "forwards"],
  ])
    test(`tabbing ${direction} keeps the focused choice below the header`, async ({
      page,
    }) => {
      await page.setViewportSize({ width: 1100, height: 900 });
      await openResolve(page, "?state=many");
      const rows = table(page).getByRole("row");
      await rows.nth(60).getByRole("radio", { checked: true }).focus();
      const hidden = [];
      for (let step = 0; step < 20; step += 1) {
        await page.keyboard.press(key);
        const covered = await table(page).evaluate((node) => {
          const focus = document.activeElement.getBoundingClientRect();
          const header = node.querySelector("[role=row]");
          const frame = node.getBoundingClientRect();
          return {
            inside: node.contains(document.activeElement),
            above: header.getBoundingClientRect().bottom - focus.top,
            below: focus.bottom - frame.bottom,
          };
        });
        expect(covered.inside).toBe(true);
        if (covered.above > 0.5 || covered.below > 0.5) hidden.push(covered);
      }
      expect(hidden).toEqual([]);
    });

  test("a long folder is cut in the middle and stays on one line", async ({
    page,
  }) => {
    await page.setViewportSize({ width: 1100, height: 900 });
    await openExport(page);
    const short = await box(path(page));
    await button(page, "Chọn…").click();
    await expect(path(page)).toHaveText(
      /^D:\\Tài liệu\\Truyện…ió chướng\\Markdown$/,
    );
    expect(await box(path(page))).toEqual(short);
    const clipped = await path(page).evaluate(
      (node) => node.scrollWidth > node.clientWidth,
    );
    expect(clipped).toBe(false);
  });

  test("the job card does not cover the primary button", async ({ page }) => {
    await page.setViewportSize({ width: 1440, height: 900 });
    await openExport(page, "?error=io.disk_full");
    const pane = await box(button(page, "Xuất"));
    const job = await box(card(page));
    expect(pane.y + pane.height <= job.y || pane.x + pane.width <= job.x).toBe(
      true,
    );
  });
});

// Phiếu P-E17, dòng 39 sổ nợ hình: thẻ của Nhập, Xuất cũng nằm trong vùng trang ở cửa sổ hẹp.
for (const [name, query] of [
  ["running", ""],
  ["failed", "?error=io.disk_full"],
])
  test(`P-E17 the ${name} job card clears the rail at 390 px`, async ({
    page,
  }) => {
    await page.setViewportSize({ width: 390, height: 720 });
    await openExport(page, query);
    if (name === "running") await button(page, "Xuất").click();
    await expect(card(page)).toBeVisible();
    await expectClearOfRail(page, card(page));
    await button(card(page), "Thu gọn thẻ việc nền").click();
    await expectClearOfRail(page, page.locator("[data-job-slot]"));
  });
