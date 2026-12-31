import { expect, test } from "@playwright/test";
import { PARAMS } from "../src/lib/types/gen/params.ts";

// Trang Tiến độ và hộp Ghi lần đăng, trên dữ liệu mẫu (phiếu P-B73).

const LIFE = PARAMS.cua_so.thong_bao_tu_an;
const NOW = new Date(2026, 11, 21, 9, 30);
const BRIDGE = "Chương 12 · Cầu Bến Gió";
const FERRY = "Chương 10 · Đò ngang";
// Nhãn Đã đăng đặt lúc Đăng kỳ tắt, không có đích.
const OLD_MARK = "Chương 8 · Bến cũ";

const tab = (page, name) => page.getByRole("tab", { name, exact: true });
const rows = (page) =>
  page.locator("[data-feature-frame]").getByRole("listitem");
const row = (page, name) => rows(page).filter({ hasText: name });
const recordButton = (page) =>
  page.getByRole("banner").or(page.locator("header")).getByRole("button", {
    name: "Ghi lần đăng…",
  });
const dialog = (page) => page.getByRole("dialog");
const inDialog = (page, name) =>
  dialog(page).getByRole("button", { name, exact: true });
const toast = (page) => page.locator("[data-toast]");
const undo = (page) => toast(page).getByRole("button", { name: "Hoàn tác" });
const day = (page) => dialog(page).getByLabel("Ngày đăng");
const link = (page) => dialog(page).getByLabel("Liên kết");
const box = (locator) =>
  locator.evaluate((node) => {
    const { x, y, width, height } = node.getBoundingClientRect();
    return { x, y, width, height };
  });

// Các việc đã gửi tới hàm gửi của kho mẫu; Vite trả đúng mô-đun màn đang dùng.
const sent = (page, state = "normal") =>
  page.evaluate(async (situation) => {
    const module = await import("/src/lib/features/progress/sample.ts");
    return module.sampleStore(situation).sent.map((action) => action.kind);
  }, state);

async function open(page, query = "") {
  await page.clock.install({ time: NOW });
  await page.goto(`/#/p/progress-sample${query}`);
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Tiến độ");
}

async function chooseChapter(page, name) {
  await dialog(page)
    .getByRole("combobox", { name: /^Chương/ })
    .click();
  await page.getByRole("option", { name }).click();
}

async function record(page, name) {
  await recordButton(page).click();
  await chooseChapter(page, name);
  await inDialog(page, "Ghi lần đăng").click();
  await expect(dialog(page)).toHaveCount(0);
  // Thông báo hiện sau khi hộp đóng hẳn; từ lúc đó việc ghi mới chờ gửi.
  await expect(toast(page)).toContainText(`Đã ghi lần đăng ${name}.`);
}

const more = (page, name) =>
  page.getByRole("button", { name: `Thêm lệnh của ${name}` });

// Menu hiện trước, focus vào mục đầu một nhịp sau. Phím nhấn giữa hai lúc đó rơi vào nút mở.
async function menuReady(page) {
  await expect(page.getByRole("menuitem").first()).toBeFocused();
}

// Hộp ẩn trước, sự kiện `close` tới sau và lúc đó `Dialog` mới trả focus về nơi mở. Màn gỡ hộp sau sự kiện này, nên
// chờ hộp rời trang rồi mới làm tiếp; không thì focus vừa chuyển bị kéo về.
async function dialogGone(page) {
  await expect(page.locator("[data-feature-frame] dialog")).toHaveCount(0);
}

async function command(page, name, item) {
  await more(page, name).click();
  await menuReady(page);
  await page.getByRole("menuitem", { name: item }).click();
}

const stageFilter = (page) => page.getByRole("combobox", { name: /^Nhãn/ });

async function chooseStage(page, name) {
  await stageFilter(page).click();
  await page.getByRole("option", { name, exact: true }).click();
}

test("recording Chapter 12 marks it published with its exact version", async ({
  page,
}) => {
  await open(page);
  await expect(row(page, BRIDGE)).toContainText("Xong nháp");
  await expect(row(page, "Bến đợi")).toContainText("Sẵn sàng đăng");
  await expect(row(page, FERRY)).toContainText("Đã đăng");

  await recordButton(page).click();
  await expect(inDialog(page, "Ghi lần đăng")).toBeDisabled();
  await chooseChapter(page, BRIDGE);
  await expect(
    dialog(page).getByRole("combobox", { name: /^Bản đã lưu/ }),
  ).toContainText("Bản v2");
  await expect(dialog(page).getByLabel("Trang tác giả")).toBeChecked();
  await expect(day(page)).toHaveValue("21/12/2026");
  await inDialog(page, "Ghi lần đăng").click();

  await expect(toast(page)).toContainText(`Đã ghi lần đăng ${BRIDGE}.`);
  // Ở lại danh sách đang xem, hàng có dấu «Đang ghi».
  await expect(tab(page, "Theo Chương")).toHaveAttribute(
    "aria-selected",
    "true",
  );
  await expect(row(page, BRIDGE)).toContainText("Đã đăng bản v2");
  await expect(row(page, BRIDGE)).toContainText("Đang ghi");
  await expect(recordButton(page)).toBeFocused();
  await tab(page, "Lần đăng").click();
  await expect(rows(page).first()).toContainText(BRIDGE);
  await expect(rows(page).first()).toContainText("21/12/2026 · Đăng lại");
  await expect(rows(page).first()).toContainText("Đang ghi");
  const count = await rows(page).count();

  await undo(page).click();
  await expect(rows(page)).toHaveCount(count - 1);
  await expect(page.getByText("Đang ghi")).toHaveCount(0);
  await tab(page, "Theo Chương").click();
  await expect(row(page, BRIDGE)).toContainText("Xong nháp");
  await page.clock.runFor(LIFE * 2);
  expect(await sent(page)).toEqual([]);
});

test.describe("sending waits for the notice to close", () => {
  test("once after it expires", async ({ page }) => {
    await open(page);
    await record(page, BRIDGE);
    await page.clock.runFor(LIFE - 2000);
    expect(await sent(page)).toEqual([]);
    await page.clock.runFor(3000);
    await expect(toast(page)).toHaveCount(0);
    await expect(page.getByText("Đang ghi")).toHaveCount(0);
    await expect(row(page, BRIDGE)).toContainText("Đã đăng bản v2");
    await page.clock.runFor(LIFE * 2);
    expect(await sent(page)).toEqual(["record"]);
  });

  test("at once when leaving the page, and undo is gone", async ({ page }) => {
    await open(page);
    await record(page, BRIDGE);
    await page.clock.runFor(3000);
    expect(await sent(page)).toEqual([]);
    await page.evaluate(() => (globalThis.location.hash = "#/library"));
    await expect(toast(page)).toHaveCount(0);
    expect(await sent(page)).toEqual(["record"]);
    await page.clock.runFor(LIFE * 2);
    expect(await sent(page)).toEqual(["record"]);
    await page.evaluate(
      () => (globalThis.location.hash = "#/p/progress-sample"),
    );
    await expect(row(page, BRIDGE)).toContainText("Đã đăng bản v2");
  });

  test("at once when the window closes", async ({ page }) => {
    await open(page);
    await record(page, BRIDGE);
    await page.evaluate(() =>
      globalThis.dispatchEvent(new PageTransitionEvent("pagehide")),
    );
    expect(await sent(page)).toEqual(["record"]);
    await expect(toast(page)).toHaveCount(0);
  });

  test("the first record goes out when a second one is made", async ({
    page,
  }) => {
    await open(page);
    await record(page, BRIDGE);
    await record(page, "Chương 14 · Qua vàm");
    expect(await sent(page)).toEqual(["record"]);
    await expect(row(page, BRIDGE)).not.toContainText("Đang ghi");
    await expect(row(page, "Qua vàm")).toContainText("Đang ghi");
    await undo(page).click();
    await expect(row(page, "Qua vàm")).toContainText("Xong nháp");
    await expect(row(page, BRIDGE)).toContainText("Đã đăng bản v2");
    await page.clock.runFor(LIFE * 2);
    expect(await sent(page)).toEqual(["record"]);
  });
});

test("a future or malformed date is refused at the field", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await open(page);
  await recordButton(page).click();
  await chooseChapter(page, BRIDGE);
  await day(page).fill("22/12/2026");
  await expect(day(page)).not.toHaveAttribute("aria-invalid", "true");
  await inDialog(page, "Ghi lần đăng").click();
  await expect(dialog(page)).toBeVisible();
  await expect(day(page)).toHaveAccessibleDescription(
    "Ngày đăng không thể sau hôm nay.",
  );
  await expect(day(page)).toBeFocused();
  expect((await box(dialog(page))).width).toBe(560);
  const scrolls = await dialog(page).evaluate((node) =>
    [node, ...node.querySelectorAll("*")].some(
      (item) =>
        item.scrollHeight > item.clientHeight + 1 &&
        ["auto", "scroll"].includes(getComputedStyle(item).overflowY),
    ),
  );
  expect(scrolls).toBe(false);
  await day(page).fill("31/02/2026");
  await expect(day(page)).toHaveAccessibleDescription(/^Nhập ngày theo dạng/);
  await day(page).fill("20/12/2026");
  await expect(day(page)).not.toHaveAttribute("aria-invalid", "true");
  await inDialog(page, "Ghi lần đăng").click();
  await tab(page, "Lần đăng").click();
  await expect(rows(page).first()).toContainText("20/12/2026");
});

test("events stay apart by kind and by target", async ({ page }) => {
  await open(page);
  await expect(row(page, FERRY)).toContainText("Đã đăng bản v2");
  // Tiếng Việt đã gỡ thì không Đã đăng, dù bản tiếng Anh còn đăng.
  await expect(row(page, BRIDGE)).not.toContainText("Đã đăng");
  await tab(page, "Lần đăng").click();
  const ferry = row(page, FERRY);
  await expect(ferry).toHaveCount(3);
  for (const [index, text] of ["Đăng lại", "Đã gỡ", "Đã đăng"].entries())
    await expect(ferry.nth(index)).toContainText(text);
  const home = row(page, "Nhà ngoại");
  await expect(home).toHaveCount(2);
  await expect(home.filter({ hasText: "Trang tác giả" })).toContainText(
    "Bản v1",
  );
  await expect(home.filter({ hasText: "Bản tin" })).toContainText("Bản v2");

  await page.getByRole("radio", { name: "Bản tin" }).click();
  await expect(rows(page)).toHaveCount(1);
  await tab(page, "Theo Chương").click();
  await expect(row(page, FERRY)).toContainText("Xong nháp");
});

test("binding a version to an old record, then undoing it", async ({
  page,
}) => {
  await open(page);
  await tab(page, "Lần đăng").click();
  const old = row(page, BRIDGE).filter({ hasText: "20/11/2026" });
  await expect(old).toContainText("Đã đăng 20/11 · chưa gắn bản");
  // Chương chưa có bản đã lưu thì không có gì để gắn.
  await expect(
    row(page, "Bên kia mùa nước lớn").getByRole("button", {
      name: "Gắn bản…",
    }),
  ).toBeDisabled();

  await old.getByRole("button", { name: "Gắn bản…" }).click();
  await expect(dialog(page)).toContainText(BRIDGE);
  await expect(dialog(page)).toContainText("20/11/2026");
  await expect(dialog(page).getByRole("textbox")).toHaveCount(0);
  await dialog(page)
    .getByRole("combobox", { name: /^Bản đã lưu/ })
    .click();
  await expect(page.getByRole("option")).toHaveCount(2);
  await page.getByRole("option", { name: "Bản v1" }).click();
  await inDialog(page, "Bổ sung bản").click();
  await expect(old).toHaveCount(1);
  await expect(old).toContainText("20/11/2026 · Đã đăng");
  await expect(old).not.toContainText("chưa gắn bản");
  await expect(old).toContainText("Bản v1");
  await expect(old).toContainText("Đang ghi");
  await undo(page).click();
  await expect(old).toContainText("Đã đăng 20/11 · chưa gắn bản");
  await page.clock.runFor(LIFE * 2);
  expect(await sent(page)).toEqual([]);
});

test("ready is confirmed and revoked from the chapter menu", async ({
  page,
}) => {
  const name = "Chương 14 · Qua vàm";
  await open(page);
  await command(page, name, "Xác nhận sẵn sàng đăng…");
  await expect(dialog(page).getByLabel("Trang tác giả")).toBeChecked();
  await inDialog(page, "Xác nhận").click();
  await expect(row(page, name)).toContainText("Sẵn sàng đăng");
  await expect(more(page, name)).toBeFocused();
  await tab(page, "Kho sẵn sàng").click();
  await expect(rows(page)).toHaveCount(3);
  await undo(page).click();
  await expect(rows(page)).toHaveCount(2);
  await tab(page, "Theo Chương").click();
  await expect(row(page, name)).toContainText("Xong nháp");

  await command(page, "Chương 13 · Bến đợi", "Thu hồi sẵn sàng đăng");
  await expect(row(page, "Bến đợi")).toContainText("Xong nháp");
  await expect(row(page, "Bến đợi")).toContainText("Đang ghi");
  await tab(page, "Kho sẵn sàng").click();
  await expect(rows(page)).toHaveCount(1);
  await undo(page).click();
  await expect(rows(page)).toHaveCount(2);
  await tab(page, "Theo Chương").click();
  await command(page, "Chương 13 · Bến đợi", "Thu hồi sẵn sàng đăng");
  await page.clock.runFor(LIFE + 1000);
  expect(await sent(page)).toEqual(["revoke"]);
  await expect(row(page, "Bến đợi")).toContainText("Xong nháp");
});

test("stock opens the dialog with its own version and target", async ({
  page,
}) => {
  await open(page);
  await tab(page, "Kho sẵn sàng").click();
  const chapter = row(page, "Mái chèo");
  const opener = chapter.getByRole("button", { name: "Mở bản đã lưu" });
  await opener.click();
  await expect(chapter.getByRole("group")).toBeFocused();
  await chapter.getByRole("button", { name: "Quay lại" }).click();
  await expect(opener).toBeFocused();
  await opener.click();
  await chapter.getByRole("button", { name: "Ghi lần đăng…" }).click();
  await expect(dialog(page)).toContainText("Chương 15 · Mái chèo");
  await expect(dialog(page).getByLabel("Bản tin")).toBeChecked();
  await inDialog(page, "Ghi lần đăng").click();
  // Hàng đã mở hộp rời kho, focus về tiêu đề.
  await expect(rows(page)).toHaveCount(1);
  await expect(page.getByRole("heading", { level: 1 })).toBeFocused();
});

test.describe("recording from an open row keeps focus in the list", () => {
  const NAME = "Chương 16 · Ngã ba sông";
  const opener = (page) =>
    row(page, NAME).getByRole("button", { name: "Mở tiến độ" });

  async function recordFromRow(page) {
    await opener(page).click();
    await row(page, NAME)
      .getByRole("button", { name: "Ghi lần đăng…" })
      .click();
    await inDialog(page, "Ghi lần đăng").click();
    await expect(toast(page)).toContainText(`Đã ghi lần đăng ${NAME}.`);
  }

  test("the row still listed takes it, also after undo", async ({ page }) => {
    await open(page);
    await recordFromRow(page);
    await expect(opener(page)).toBeFocused();
    await undo(page).click();
    await expect(row(page, NAME)).not.toContainText("Đã đăng");
    await expect(opener(page)).toBeFocused();
  });

  test("a stock row kept by another target takes it", async ({ page }) => {
    await open(page);
    await tab(page, "Kho sẵn sàng").click();
    const chapter = row(page, "Mái chèo");
    const button = chapter.getByRole("button", { name: "Mở bản đã lưu" });
    await button.click();
    await chapter.getByRole("button", { name: "Ghi lần đăng…" }).click();
    await dialog(page).getByRole("radio", { name: "Trang tác giả" }).click();
    await inDialog(page, "Ghi lần đăng").click();
    await expect(toast(page)).toBeVisible();
    await expect(button).toBeFocused();
  });

  test("the title takes it when the row leaves, also after undo", async ({
    page,
  }) => {
    const title = page.getByRole("heading", { level: 1 });
    await open(page);
    await tab(page, "Kho sẵn sàng").click();
    const chapter = row(page, "Mái chèo");
    await chapter.getByRole("button", { name: "Mở bản đã lưu" }).click();
    await chapter.getByRole("button", { name: "Ghi lần đăng…" }).click();
    await inDialog(page, "Ghi lần đăng").click();
    await expect(toast(page)).toBeVisible();
    await expect(title).toBeFocused();
    await undo(page).click();
    await expect(chapter).toHaveCount(1);
    await expect(title).toBeFocused();
  });

  test("undo from another tab does not drop it", async ({ page }) => {
    await open(page);
    await recordFromRow(page);
    await tab(page, "Lần đăng").click();
    await undo(page).click();
    await expect(toast(page)).toHaveCount(0);
    await expect(page.getByRole("heading", { level: 1 })).toBeFocused();
  });
});

test("the label filter belongs to the chapter list only", async ({ page }) => {
  await open(page);
  await chooseStage(page, "Xong nháp");
  const chapters = await rows(page).count();
  for (const [name, count] of [
    ["Kho sẵn sàng", 2],
    ["Lần đăng", 10],
  ]) {
    await tab(page, name).click();
    await expect(stageFilter(page)).toHaveCount(0);
    await expect(rows(page)).toHaveCount(count);
  }
  // Bỏ lọc ở đây cũng không đụng lựa chọn đang ẩn.
  await page.getByRole("combobox", { name: /^Quyển/ }).click();
  await page.getByRole("option", { name: "Quyển 3" }).click();
  await page.getByRole("button", { name: "Bỏ lọc" }).click();
  await expect(rows(page)).toHaveCount(10);
  await tab(page, "Theo Chương").click();
  await expect(stageFilter(page)).toContainText("Xong nháp");
  await expect(rows(page)).toHaveCount(chapters);
});

test("a published label without a target is revoked, then undone", async ({
  page,
}) => {
  const COMMAND = "Thu hồi nhãn không đích";
  const old = row(page, OLD_MARK);
  const total = (count) =>
    page.locator(".counts").getByText(`${count} đã đăng`, { exact: true });
  await open(page);
  await expect(old).toContainText("Đã đăng bản v1");
  await expect(total(4)).toBeVisible();
  // Hàng không có mốc loại này thì không có mục đó.
  await more(page, "Chương 13 · Bến đợi").click();
  await menuReady(page);
  await expect(page.getByRole("menuitem")).toHaveCount(2);
  await page.keyboard.press("Escape");

  await command(page, OLD_MARK, COMMAND);
  await expect(toast(page)).toContainText(
    `Đã thu hồi nhãn không đích của ${OLD_MARK}.`,
  );
  await expect(old).toContainText("Xong nháp");
  await expect(old).toContainText("Đang ghi");
  await expect(total(3)).toBeVisible();
  await expect(more(page, OLD_MARK)).toBeFocused();
  await undo(page).click();
  await expect(old).toContainText("Đã đăng bản v1");
  await expect(total(4)).toBeVisible();

  await command(page, OLD_MARK, COMMAND);
  await page.clock.runFor(LIFE + 1000);
  expect(await sent(page)).toEqual(["revoke_untargeted"]);
  await expect(total(3)).toBeVisible();
});

test("more than three versions use a dropdown", async ({ page }) => {
  await open(page);
  await recordButton(page).click();
  await chooseChapter(page, "Nước rong");
  const versions = dialog(page).getByRole("combobox", { name: /^Bản đã lưu/ });
  await expect(versions).toContainText("Bản v5");
  await versions.click();
  // Năm bản và «Chưa rõ bản».
  await expect(page.getByRole("option")).toHaveCount(6);
  await page.keyboard.press("Escape");
  await expect(versions).toBeFocused();
  await expect(dialog(page)).toBeVisible();
  await chooseChapter(page, "Chợ nổi");
  await expect(dialog(page)).toContainText("Chương này chưa có bản đã lưu.");
  await expect(versions).toContainText("Chưa rõ bản");
});

test.describe("situations", () => {
  const TEXTS = {
    first: "Chưa có Chương trong phạm vi này.",
    read_only: "Kho đang mở chỉ đọc. Bạn vẫn xem được nhưng chưa sửa được.",
    busy: "Kho đang bận. Thử lại sau giây lát.",
    off: "Đăng kỳ đang tắt. Bạn vẫn xem được nhãn tiến độ của Chương.",
    no_match: "Không có mục khớp bộ lọc.",
    locked: "Kho đang bị một chương trình khác giữ.",
    loading: "Đang tải",
  };
  for (const [state, text] of Object.entries(TEXTS))
    test(`${state} says its own line`, async ({ page }) => {
      await open(page, `?state=${state}`);
      await expect(page.locator("[data-feature-frame]")).toContainText(text);
      const list = ["read_only", "off"].includes(state);
      await expect(rows(page)).toHaveCount(list ? 11 : 0);
    });

  test("read-only dims every write and still opens rows", async ({ page }) => {
    await open(page, "?state=read_only");
    await expect(recordButton(page)).toBeDisabled();
    await more(page, "Chương 13 · Bến đợi").click();
    for (const item of await page.getByRole("menuitem").all())
      await expect(item).toHaveAttribute("aria-disabled", "true");
    await page.keyboard.press("Escape");
    await row(page, BRIDGE).getByRole("button", { name: "Mở tiến độ" }).click();
    const detail = row(page, BRIDGE).getByRole("group");
    await expect(detail).toBeVisible();
    await expect(
      detail.getByRole("button", { name: "Ghi lần đăng…" }),
    ).toBeDisabled();
    await tab(page, "Lần đăng").click();
    for (const button of await page
      .getByRole("button", { name: "Gắn bản…" })
      .all())
      await expect(button).toBeDisabled();
    await row(page, FERRY)
      .first()
      .getByRole("button", { name: "Mở bản v2" })
      .click();
    await expect(row(page, FERRY).first().getByRole("group")).toBeVisible();
  });

  test("publishing turned off hides its commands", async ({ page }) => {
    await open(page, "?state=off");
    await expect(page.locator(".off svg")).toBeVisible();
    await expect(row(page, FERRY)).toContainText("Đã đăng");
    await expect(page.getByRole("button", { name: /Ghi lần/ })).toHaveCount(0);
    await expect(page.getByRole("button", { name: /^Thêm lệnh/ })).toHaveCount(
      0,
    );
  });

  test("retry and clearing the filter bring the list back", async ({
    page,
  }) => {
    await open(page, "?state=busy");
    await page.getByRole("button", { name: "Thử lại" }).click();
    await expect(rows(page)).toHaveCount(11);
    await page.goto("/#/p/progress-sample?state=no_match");
    await page.getByRole("button", { name: "Bỏ lọc" }).click();
    await expect(rows(page)).toHaveCount(11);
  });

  test("500 chapters come 24 to a page", async ({ page }) => {
    await open(page, "?state=many");
    await expect(rows(page)).toHaveCount(24);
    await expect(page.getByText("500 mục · 24 mục một trang")).toBeVisible();
    await page.getByRole("button", { name: "21", exact: true }).click();
    await expect(rows(page)).toHaveCount(20);
    // Lọc lại thì về trang đầu.
    await page.getByRole("combobox", { name: /^Quyển/ }).click();
    await page.getByRole("option", { name: "Quyển 2" }).click();
    await expect(rows(page)).toHaveCount(4);
  });
});

test("keyboard: Escape returns focus and an IME Enter stays in the field", async ({
  page,
}) => {
  await open(page);
  await recordButton(page).focus();
  await page.keyboard.press("Enter");
  await expect(dialog(page)).toBeVisible();
  await page.keyboard.press("Escape");
  await dialogGone(page);
  await expect(recordButton(page)).toBeFocused();

  await more(page, BRIDGE).focus();
  await page.keyboard.press("Enter");
  await menuReady(page);
  await page.keyboard.press("Escape");
  await expect(more(page, BRIDGE)).toBeFocused();
  await command(page, BRIDGE, "Xác nhận sẵn sàng đăng…");
  await expect(dialog(page)).toBeVisible();
  await page.keyboard.press("Escape");
  await dialogGone(page);
  await expect(more(page, BRIDGE)).toBeFocused();

  await recordButton(page).click();
  await chooseChapter(page, BRIDGE);
  await link(page).focus();
  const session = await page.context().newCDPSession(page);
  await session.send("Input.imeSetComposition", {
    text: "tiếng",
    selectionStart: 5,
    selectionEnd: 5,
  });
  await link(page).dispatchEvent("keydown", {
    key: "Enter",
    keyCode: 229,
    isComposing: true,
    bubbles: true,
  });
  await expect(dialog(page)).toBeVisible();
  await session.send("Input.insertText", { text: "tiếng" });
  await expect(link(page)).toHaveValue("tiếng");
  await page.keyboard.press("Enter");
  await expect(dialog(page)).toHaveCount(0);
  await expect(toast(page)).toBeVisible();
});

test("nothing overflows at 1.100 px and every target is at least 24 px", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1100, height: 900 });
  await open(page);
  const check = async () => {
    const result = await page.evaluate(() => ({
      overflow:
        document.querySelector("[data-scroll-pane]").scrollWidth -
        document.querySelector("[data-scroll-pane]").clientWidth,
      frame: [...document.querySelectorAll("[data-feature-frame]")].some(
        (node) => node.scrollWidth > node.clientWidth,
      ),
      small: [
        ...document.querySelectorAll(
          "[data-feature-frame] button, dialog button, dialog input, [data-feature-frame] input",
        ),
      ]
        .map((node) => node.getBoundingClientRect())
        .filter(
          ({ width, height }) => width > 0 && Math.min(width, height) < 24,
        ).length,
    }));
    expect(result).toEqual({ overflow: 0, frame: false, small: 0 });
  };
  await record(page, BRIDGE);
  await check();
  // Nhãn và nút của một hàng không chồng nhau, kể cả khi có dấu «Đang ghi».
  const state = await box(row(page, BRIDGE).getByText("Đang ghi"));
  const action = await box(
    row(page, BRIDGE).getByRole("button", { name: "Mở tiến độ" }),
  );
  expect(state.x + state.width).toBeLessThanOrEqual(action.x);
  for (const name of ["Kho sẵn sàng", "Lần đăng"]) {
    await tab(page, name).click();
    await rows(page).first().getByRole("button").first().click();
    await check();
  }
  await recordButton(page).click();
  await check();
});
