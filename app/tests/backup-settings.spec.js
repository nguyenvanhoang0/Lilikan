// nhóm: settings, settings-general
import { expect, test } from "@playwright/test";
import { expectClearOfRail } from "./support/job-card";
import { pageWidth } from "./support/page-scroll.js";
import {
  freezePageClock,
  installSampleHook,
  sampleIpc,
} from "./support/sample-ipc";

// Nút lặp ở nhiều hàng nên tên truy cập có thêm tên phạm vi.
const backupNow = (scope) =>
  scope.getByRole("button", { name: /^Sao lưu ngay/ });
const button = (page, name) => page.getByRole("button", { name, exact: true });
const table = (page) =>
  page.getByRole("table", { name: "Độ phủ sao lưu theo phạm vi" });
const row = (page, name) =>
  table(page).getByRole("row", { name: new RegExp(name) });
const job = (page) => page.getByRole("region", { name: "Việc nền" });
const dialog = (page) => page.getByRole("dialog");
const requests = async (ipc, command) =>
  (await ipc.calls())
    .filter((call) => call.command === command)
    .map((call) => call.req);
const openRestore = (page) => button(page, "Phục hồi toàn Thư viện…").click();

async function settings(page, query = "") {
  await page.addInitScript(installSampleHook);
  await page.goto(`/${query}#/settings/data`);
  await expect(
    page.getByRole("heading", { name: "Dữ liệu", exact: true }),
  ).toBeVisible({ timeout: 2000 });
  return sampleIpc(page.evaluate.bind(page));
}

test("opens settings from the rail and returns to the original place", async ({
  page,
}) => {
  await page.goto("/");
  await expect(
    page.getByRole("link", { name: "Cài đặt", exact: true }),
  ).toBeVisible({ timeout: 2000 });
  await page.getByRole("link", { name: "Cài đặt", exact: true }).click();
  await expect(page).toHaveURL(/#\/settings$/);
  await button(page, "Trở lại Thư viện").click();
  await expect(page).toHaveURL(/#\/library$/);
});

test("shows missing coverage and preserves existing coverage until publication", async ({
  page,
}) => {
  await freezePageClock(page);
  const ipc = await settings(page);
  await expect(row(page, "Nhà ga cuối tuyến")).toContainText("Chưa có");
  await expect(row(page, "Nhà ga cuối tuyến")).toContainText("Chờ sao lưu");
  const scope = row(page, "Mùa gió chướng");
  const previous = await scope.getByRole("cell").nth(1).textContent();
  await ipc.hold("vaultJobStatus", 1);
  await backupNow(scope).click();
  await expect
    .poll(ipc.held)
    .toContainEqual({ command: "vaultJobStatus", callNumber: 1 });
  await expect(scope).toContainText("Đang sao lưu");
  await expect(backupNow(scope)).toBeDisabled();
  await expect(scope.getByRole("cell").nth(1)).toHaveText(previous);
  await ipc.release("vaultJobStatus", 1);
  await page.clock.runFor(1500);
  await expect(scope).toContainText("Đã sao lưu");
  await expect(scope.getByRole("cell").nth(1)).not.toHaveText(previous);
});

test("retries unanswered timeouts with one op_id and completed failures with a new op_id", async ({
  page,
}) => {
  const ipc = await settings(page, "?backup-failure=1");
  await ipc.fail("vaultBackupNow", 1, "op.timeout", { after: true });
  const scope = row(page, "Mùa gió chướng");
  await backupNow(scope).click();
  await button(
    page.getByRole("region", { name: "Việc nền" }),
    "Thử lại",
  ).click();
  await expect
    .poll(async () =>
      (await ipc.calls())
        .filter((call) => call.command === "vaultBackupNow")
        .map((call) => call.req.op_id),
    )
    .toHaveLength(2);
  const ids = (await ipc.calls())
    .filter((call) => call.command === "vaultBackupNow")
    .map((call) => call.req.op_id);
  expect(ids[0]).toBe(ids[1]);
  await expect(
    button(page.getByRole("region", { name: "Việc nền" }), "Đóng"),
  ).toBeVisible();
  await button(page.getByRole("region", { name: "Việc nền" }), "Đóng").click();
  await backupNow(row(page, "Những lá thư gửi từ")).click();
  await button(
    page.getByRole("region", { name: "Việc nền" }),
    "Thử lại",
  ).click();
  const all = (await ipc.calls())
    .filter((call) => call.command === "vaultBackupNow")
    .map((call) => call.req.op_id);
  expect(all).toHaveLength(4);
  expect(all[3]).not.toBe(all[2]);
});

for (const count of [3, 5]) {
  test(`restores a new vault with ${count} generations`, async ({ page }) => {
    const ipc = await settings(page, `?backup-generations=${count}`);
    await button(page, "Phục hồi toàn Thư viện…").click();
    const dialog = page.getByRole("dialog");
    if (count === 3) await expect(dialog.getByRole("radio")).toHaveCount(3);
    else {
      await dialog.getByRole("combobox", { name: "Thế hệ" }).click();
      await expect(dialog.getByRole("option")).toHaveCount(5);
      await page.keyboard.press("ArrowDown");
      await page.keyboard.press("Enter");
    }
    await button(dialog, "Tiếp").click();
    await expect(dialog).toContainText("Một kho mới");
    await button(dialog, "Phục hồi").click();
    await expect(dialog).toContainText(
      "Kho mới nằm ở Cài đặt › Dữ liệu › Kho.",
    );
    expect(
      (await ipc.calls()).filter((call) => call.command === "vaultOpen"),
    ).toHaveLength(1);
    await button(dialog, "Mở kho mới").click();
    await expect
      .poll(
        async () =>
          (await ipc.calls()).filter((call) => call.command === "vaultOpen")
            .length,
      )
      .toBe(2);
  });
}

test("refuses a corrupt generation and keeps the open vault", async ({
  page,
}) => {
  const ipc = await settings(page, "?backup-corrupt=1");
  await button(page, "Phục hồi toàn Thư viện…").click();
  await button(page, "Tiếp").click();
  await button(page, "Phục hồi").click();
  const job = page.getByRole("region", { name: "Việc nền" });
  await expect(job).toContainText("Không đọc được bản sao lưu này.");
  await expect(job).not.toContainText("io.unreadable");
  await expect(button(page, "Mở kho mới")).toHaveCount(0);
  expect(
    (await ipc.calls()).filter((call) => call.command === "vaultOpen"),
  ).toHaveLength(1);
});

// Phiếu P-F88, ca 1: cả ở Cài đặt › Dữ liệu.
test("P-F88 settings move on to the next package, then to another folder (1)", async ({
  page,
}) => {
  const ipc = await settings(page, "?backup-corrupt=1&backup-generations=2");
  await button(page, "Phục hồi toàn Thư viện…").click();
  const dialog = page.getByRole("dialog");
  const job = page.getByRole("region", { name: "Việc nền" });
  await button(dialog, "Tiếp").click();
  await button(dialog, "Phục hồi").click();
  await button(job, "Chọn bản khác…").click();
  await expect(dialog.getByText("· không đọc được")).toHaveCount(1);
  await expect(dialog.getByRole("radio").nth(1)).toBeChecked();
  await button(dialog, "Tiếp").click();
  await button(dialog, "Phục hồi").click();
  await expect(button(job, "Chọn thư mục khác…")).toBeVisible();
  await expect(button(job, "Chọn bản khác…")).toHaveCount(0);
  const restores = (await ipc.calls()).filter(
    ({ command }) => command === "vaultBackupRestore",
  );
  expect(new Set(restores.map(({ req }) => req.package_directory)).size).toBe(
    2,
  );
});

// Rút ổ đích khi đang phục hồi: gói vẫn lành nên không gắn nhãn, không nhường chỗ cho bản cũ hơn. Gói hỏng thật ở
// lượt sau thì mới gắn. Lỗi về ở lúc gửi lệnh hay lúc đọc tiến độ đều vậy.
for (const command of ["vaultBackupRestore", "vaultJobStatus"])
  test(`P-F88 a lost destination in ${command} keeps the newest package (1)`, async ({
    page,
  }) => {
    const ipc = await settings(page, "?backup-corrupt=1&backup-generations=2");
    const dialog = page.getByRole("dialog");
    const job = page.getByRole("region", { name: "Việc nền" });
    const lost = {
      code: "io.unreadable",
      retry: false,
      detail: JSON.stringify({ reason: "target_lost" }),
      fields: null,
    };
    if (command === "vaultJobStatus")
      await page.evaluate((error) => {
        globalThis.lilikanSample.faults.push({
          command: "vaultJobStatus",
          callNumber: 1,
          patch: { phase: "failed", error },
        });
      }, lost);
    else
      await ipc.fail(command, 1, lost.code, {
        retry: lost.retry,
        detail: lost.detail,
      });
    await button(page, "Phục hồi toàn Thư viện…").click();
    await button(dialog, "Tiếp").click();
    await button(dialog, "Phục hồi").click();
    await expect(job).toContainText("Không còn tới được nơi lưu");
    await button(job, "Chọn lại nơi lưu…").click();
    await expect(dialog.getByRole("radio")).toHaveCount(2);
    await expect(dialog.getByText("· không đọc được")).toHaveCount(0);
    await expect(dialog.getByRole("radio").first()).toBeChecked();

    await button(dialog, "Tiếp").click();
    await button(dialog, "Phục hồi").click();
    await button(job, "Chọn bản khác…").click();
    await expect(dialog.getByText("· không đọc được")).toHaveCount(1);
    await expect(dialog.getByRole("radio").nth(1)).toBeChecked();
  });

test("rejects synced destinations without replacing the previous setting", async ({
  page,
}) => {
  const ipc = await settings(page, "?backup-picker=onedrive");
  await button(page, "Đổi nơi lưu…").click();
  await expect(page.getByRole("dialog")).toContainText("OneDrive");
  await expect(button(page, "Chọn thư mục trên máy…")).toBeVisible();
  await expect(page.locator("[data-backup-destination]")).not.toContainText(
    "OneDrive",
  );
  expect(
    (await ipc.calls()).filter((call) => call.command === "cfgLocalSet"),
  ).toHaveLength(1);
});

test("4c focuses relink, shows mismatch without writing, and offers rebuilding", async ({
  page,
}) => {
  await page.goto("/?backup-missing=workspace&backup-picker=other-vault");
  await expect(button(page, "Chỉ chỗ mới…")).toBeFocused({ timeout: 2000 });
  await expect(button(page, "Dựng lại bộ tệp từ bản làm việc…")).toBeVisible();
  await button(page, "Chỉ chỗ mới…").click();
  await expect(page.getByRole("dialog")).toContainText("Chưa có gì được ghi");
  await expect(button(page, "Chọn thư mục khác…")).toBeVisible();
});

test("4c without a workspace only offers opening another vault", async ({
  page,
}) => {
  await page.goto("/?backup-missing=no-workspace");
  await expect(button(page, "Mở kho khác…")).toBeFocused({ timeout: 2000 });
  await expect(button(page, "Chỉ chỗ mới…")).toHaveCount(0);
  await expect(button(page, "Dựng lại bộ tệp từ bản làm việc…")).toHaveCount(0);
});

test("backup layout follows B4 and reflows without clipping", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1500, height: 950 });
  await settings(page);
  const sidebar = await page.locator("[data-settings-sidebar]").boundingBox();
  const header = await table(page).getByRole("row").first().boundingBox();
  const coverageRow = await table(page).getByRole("row").nth(1).boundingBox();
  expect(sidebar.width).toBe(272);
  expect(header.height).toBe(30);
  expect(coverageRow.height).toBeGreaterThanOrEqual(44);
  await page.setViewportSize({ width: 390, height: 720 });
  await expect.poll(() => pageWidth(page)).toBe(390);
});

const errors = [
  ["io.disk_full", undefined, "Ổ đích đã đầy", "Đổi nơi lưu…"],
  [
    "op.timeout",
    "share_violation",
    "Một chương trình khác đang giữ tệp",
    "Thử lại",
  ],
  [
    "io.unreadable",
    "target_lost",
    "Không còn tới được nơi lưu",
    "Chọn lại nơi lưu…",
  ],
  [
    "input.invalid",
    "path_rejected",
    "Windows không nhận đường dẫn",
    "Chọn thư mục khác…",
  ],
  [
    "io.permission",
    undefined,
    "Máy không cho phép đọc hoặc ghi",
    "Chọn thư mục khác…",
  ],
  [
    "io.unreadable",
    "synced_destination",
    "đang được OneDrive hoặc Dropbox đồng bộ",
    "Chọn thư mục trên máy…",
  ],
  [
    "vault.format_newer",
    undefined,
    "Gói hoặc kho này do bản Lilikan mới hơn tạo",
    "Đóng",
  ],
  [
    "conflict.state",
    undefined,
    "Chưa làm được việc này ở trạng thái hiện tại",
    "Xem trước lại",
  ],
  ["op.cancelled", undefined, "Việc đang chạy đã dừng", "Chạy lại"],
];

for (const [code, reasonKey, message, action] of errors) {
  test(`shows one author-facing recovery action for ${code} ${reasonKey ?? ""}`, async ({
    page,
  }) => {
    const ipc = await settings(page);
    await ipc.fail("vaultBackupNow", 1, code, { reasonKey });
    await backupNow(row(page, "Mùa gió chướng")).click();
    const job = page.getByRole("region", { name: "Việc nền" });
    await expect(job.getByRole("alert")).toHaveCount(1);
    await expect(job.getByRole("alert")).toContainText(message);
    await expect(button(job, action)).toHaveCount(1);
    await expect(job).not.toContainText(code);
  });
}

test("asks less often when minimized, at once when shown, and cancels at the job boundary", async ({
  page,
}) => {
  await freezePageClock(page);
  const ipc = await settings(page);
  const job = page.getByRole("region", { name: "Việc nền" });
  await backupNow(row(page, "Mùa gió chướng")).click();
  await expect(job).toContainText("Đang chờ tới lượt");
  await page.clock.runFor(500);
  await expect(job.getByRole("progressbar")).not.toHaveAttribute(
    "aria-valuenow",
  );
  await expect(job.getByRole("progressbar")).toBeVisible();
  await button(job, "Thu gọn thẻ việc nền").click();
  const toggle = button(page, "Sao lưu · Mùa gió chướng");
  await expect(toggle).toBeFocused();
  const count = (await ipc.calls()).filter(
    (call) => call.command === "vaultJobStatus",
  ).length;
  await page.clock.runFor(250);
  expect(
    (await ipc.calls()).filter((call) => call.command === "vaultJobStatus"),
  ).toHaveLength(count);
  await toggle.click();
  await button(job, "Hủy").click();
  await page.clock.runFor(500);
  await expect(job).toContainText("Đã dừng");
  await expect(row(page, "Mùa gió chướng")).toContainText("Chờ sao lưu");
});

test("offers a library backup from empty restore and saves local settings", async ({
  page,
}) => {
  const ipc = await settings(page, "?backup-vault=synced&backup-generations=0");
  await button(page, "Phục hồi toàn Thư viện…").click();
  const dialog = page.getByRole("dialog");
  await expect(dialog).toContainText("Gói cuối phiên của từng Truyện không đủ");
  await button(dialog, "Sao lưu toàn Thư viện").click();
  await expect
    .poll(
      async () =>
        (await ipc.calls()).find((call) => call.command === "vaultBackupNow")
          ?.req,
    )
    .toMatchObject({ scope: { kind: "library" } });
  expect(
    (await ipc.calls()).find((call) => call.command === "vaultBackupNow").req,
  ).not.toHaveProperty("destination");
  const toggle = page.getByRole("switch", {
    name: "Đưa nhật ký vào bản sao lưu kho",
  });
  await toggle.focus();
  await page.keyboard.press("Space");
  await expect(toggle).toHaveAttribute("aria-checked", "false");
  await button(page, "Đổi nơi lưu…").click();
  await expect(page.locator("[data-backup-destination]")).toHaveText(
    "D:\\Sao lưu\\Lilikan",
  );
  await page.reload();
  await expect(toggle).toHaveAttribute("aria-checked", "false");
  await expect(page.locator("[data-backup-destination]")).toHaveText(
    "D:\\Sao lưu\\Lilikan",
  );
});

test("shows non-color state markers and readable text across the six themes", async ({
  page,
}) => {
  const ipc = await settings(page);
  for (const theme of ["sys", "sang", "nga", "dong_co", "giay_am", "dark"]) {
    // `sang` không theo Windows: thử khi máy tối, vì ở máy sáng nó luôn trùng `sys` (P-B90).
    await page.emulateMedia({
      colorScheme: theme === "sang" ? "dark" : "light",
    });
    await page.evaluate((name) => {
      document.documentElement.dataset.chuDe = name;
    }, theme);
    const card = page.locator("[data-backup-card]");
    await expect(card).toContainText("25 Truyện chờ sao lưu");
    await expect(card.locator("[aria-hidden=true]").first()).toHaveText("");
    const contrasts = await card.evaluate((element) => {
      const luminance = (color) => {
        const [red, green, blue] = color
          .match(/[\d.]+/g)
          .map(Number)
          .map((value) => {
            const channel = value / 255;
            return channel <= 0.04045
              ? channel / 12.92
              : ((channel + 0.055) / 1.055) ** 2.4;
          });
        return 0.2126 * red + 0.7152 * green + 0.0722 * blue;
      };
      const background = luminance(getComputedStyle(element).backgroundColor);
      return Array.from(
        element.querySelectorAll(".summary strong, .summary span"),
        (label) => {
          const text = luminance(getComputedStyle(label).color);
          return (
            (Math.max(background, text) + 0.05) /
            (Math.min(background, text) + 0.05)
          );
        },
      );
    });
    expect(contrasts).toHaveLength(2);
    for (const contrast of contrasts)
      expect(contrast).toBeGreaterThanOrEqual(4.5);
  }
  await ipc.fail("vaultBackupNow", 1, "io.disk_full");
  await backupNow(row(page, "Những lá thư gửi từ")).click();
  const status = page.locator("[data-backup-card]");
  await expect(status).toHaveAttribute("data-state", "failed");
  await expect(status.locator("[aria-hidden=true]")).toHaveText("");
  await expect(button(status, "Thử lại")).toBeVisible();
  await expect(button(status, "Đổi nơi lưu…")).toBeVisible();
  await button(page.getByRole("region", { name: "Việc nền" }), "Đóng").click();
  await expect(
    page.getByRole("region", { name: "Thanh trạng thái" }),
  ).toContainText("Sao lưu lỗi");
});

test("4c can rebuild without modifying the previous folder", async ({
  page,
}) => {
  await page.addInitScript(installSampleHook);
  await page.goto("/?backup-missing=workspace");
  await button(page, "Dựng lại bộ tệp từ bản làm việc…").click();
  const dialog = page.getByRole("dialog");
  await expect(button(dialog, "Dựng lại")).toBeDisabled();
  await button(dialog, "Chọn…").click();
  await button(dialog, "Dựng lại").click();
  await expect(dialog).toContainText("Đã dựng lại bộ tệp kho");
  const calls = await sampleIpc(page.evaluate.bind(page)).calls();
  expect(calls.filter((call) => call.command === "vaultOpen")).toHaveLength(1);
  expect(
    calls
      .filter((call) => call.command === "vaultRebuildFolder")
      .map((call) => call.req.destination),
  ).toEqual(["E:\\Viết\\Kho Lilikan (dựng lại)"]);
});

test("complete library backup shows the ready card without inquiry actions", async ({
  page,
}) => {
  await settings(page, "?sample=empty");
  const card = page.locator("[data-backup-card]");
  await expect(card).toHaveAttribute("data-state", "up_to_date");
  await expect(card).toContainText("Mọi phạm vi đã có gói hoàn chỉnh");
  await expect(card.locator("[aria-hidden=true]")).toHaveText("");
  await expect(card.getByRole("button")).toHaveCount(0);
});

test("measures the B4 backup badge, controls, and floating job card", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1500, height: 950 });
  const ipc = await settings(page);
  const card = page.locator("[data-backup-card]");
  const badge = card.locator("[aria-hidden=true]").first();
  const badgeBounds = await badge.boundingBox();
  expect([badgeBounds.width, badgeBounds.height]).toEqual([34, 34]);
  const frame = await page.getByRole("banner").boundingBox();
  expect(frame.height).toBe(36);
  const strip = await page
    .getByRole("region", { name: "Thanh trạng thái" })
    .boundingBox();
  expect(strip.height).toBe(30);
  const columns = await table(page).getByRole("columnheader").all();
  const widths = await Promise.all(
    columns.slice(1).map(async (column) => (await column.boundingBox()).width),
  );
  expect(widths).toEqual([200, 170, 130]);
  await ipc.fail("vaultBackupNow", 1, "io.disk_full");
  await backupNow(row(page, "Mùa gió chướng")).click();
  const job = page.getByRole("region", { name: "Việc nền" });
  await expect(job).toBeVisible();
  const bounds = await job.boundingBox();
  expect(bounds.width).toBe(340);
  expect(1500 - (bounds.x + bounds.width)).toBe(20);
  expect(950 - (bounds.y + bounds.height)).toBe(44);
  await page.setViewportSize({ width: 390, height: 720 });
  const narrow = await job.boundingBox();
  expect(narrow.x).toBeGreaterThanOrEqual(0);
  expect(narrow.x + narrow.width).toBeLessThanOrEqual(390);
});

test.describe("review round 1", () => {
  async function confirmRestore(page, point = 355) {
    const choice = dialog(page).getByRole("radio", {
      name: new RegExp(`Mốc ${point}`),
    });
    await choice.check();
    await button(dialog(page), "Tiếp").click();
    await expect(
      dialog(page).getByText(String(point), { exact: true }),
    ).toBeVisible();
    await button(dialog(page), "Phục hồi").click();
  }

  test("B1 reads catalog reasons from JSON detail and field errors", async ({
    page,
  }) => {
    await settings(page);
    const cases = [
      [
        "io.unreadable",
        false,
        "target_lost",
        "Không còn tới được nơi lưu",
        "Chọn lại nơi lưu…",
      ],
      [
        "op.timeout",
        true,
        "share_violation",
        "Một chương trình khác đang giữ tệp",
        "Thử lại",
      ],
    ];
    const presentations = await page.evaluate(async (inputs) => {
      const { backupError } =
        await import("/src/lib/features/settings/backup-text.ts");
      return inputs.map(([code, retry, reason]) => [
        backupError({
          code,
          retry,
          detail: JSON.stringify({ reason }),
          fields: null,
        }),
        backupError({
          code,
          retry,
          detail: null,
          fields: [{ field: "destination", reason_key: reason }],
        }),
        backupError({ code, retry, detail: "{broken", fields: null }),
      ]);
    }, cases);
    for (const [index, [code, , reason, copy, label]] of cases.entries()) {
      const [detail, field, invalid] = presentations[index];
      expect(detail).toEqual(field);
      expect(detail.message).toContain(copy);
      expect(detail.label).toBe(label);
      expect(invalid.message).not.toContain(reason);
      expect(invalid.message).not.toContain(code);
    }
  });

  test("B1 starts a new submission after a confirmed sharing violation in detail", async ({
    page,
  }) => {
    const ipc = await settings(page);
    await ipc.fail("vaultBackupNow", 1, "op.timeout", {
      detail: JSON.stringify({ reason: "share_violation" }),
    });
    await backupNow(row(page, "Mùa gió chướng")).click();
    await expect(job(page)).toContainText("Một chương trình khác đang giữ tệp");
    await button(job(page), "Thử lại").click();
    const attempts = await requests(ipc, "vaultBackupNow");
    expect(attempts).toHaveLength(2);
    expect(attempts[0].op_id).not.toBe(attempts[1].op_id);
  });

  test("B2 keeps writing and backing up to a separate destination while the vault folder is away", async ({
    page,
  }) => {
    await page.addInitScript(installSampleHook);
    // Nơi lưu riêng không phụ thuộc thư mục kho (P-E90, ca 8b). Nơi lưu theo thư mục kho: P-E75 ca 5 ở dưới.
    await page.addInitScript(() =>
      sessionStorage.setItem(
        "lilikan.backup-sample",
        JSON.stringify({
          "backup.destination": "D:\\Sao lưu\\Lilikan",
          "journal.in_backup": true,
        }),
      ),
    );
    await page.goto("/?backup-missing=workspace");
    const ipc = sampleIpc(page.evaluate.bind(page));
    await button(page, "Để sau, vẫn viết").click();
    await expect(
      page.getByRole("heading", { name: "Thư viện", exact: true }),
    ).toBeVisible();
    await page.getByRole("link", { name: "Cài đặt", exact: true }).click();
    await page
      .locator("[data-settings-general] nav button")
      .filter({ hasText: "Dữ liệu" })
      .click();
    const scope = row(page, "Mùa gió chướng");
    await expect(page.locator("[data-vault-missing]")).toBeVisible();
    await expect(page.getByText(/sao lưu tạm dừng/i)).toHaveCount(0);
    await expect(scope.getByRole("cell").nth(1)).toContainText("12/12/2026");
    await backupNow(scope).click();
    await expect(scope).toContainText("Đã sao lưu");
    expect(await requests(ipc, "vaultBackupNow")).toHaveLength(1);
  });

  test("B2 relinking re-enables backups and keeps existing coverage", async ({
    page,
  }) => {
    await page.goto("/?backup-missing=workspace");
    await button(page, "Chỉ chỗ mới…").click();
    await expect(dialog(page)).toContainText("Đã nối lại thư mục kho");
    await button(dialog(page), "Xong").click();
    await page.getByRole("link", { name: "Cài đặt", exact: true }).click();
    await page
      .locator("[data-settings-general] nav button")
      .filter({ hasText: "Dữ liệu" })
      .click();
    const scope = row(page, "Mùa gió chướng");
    await expect(backupNow(scope)).toBeEnabled();
    await expect(scope.getByRole("cell").nth(1)).toContainText("12/12/2026");
  });

  for (const command of ["vaultFolderRelink", "vaultRebuildFolder"]) {
    test(`B3 replays an unanswered ${command} once with the same target and ID`, async ({
      page,
    }) => {
      await page.addInitScript(installSampleHook);
      await page.goto("/?backup-missing=workspace");
      const ipc = sampleIpc(page.evaluate.bind(page));
      await ipc.fail(command, 1, "op.timeout", { after: true });
      if (command === "vaultFolderRelink") {
        await button(page, "Chỉ chỗ mới…").click();
      } else {
        await button(page, "Dựng lại bộ tệp từ bản làm việc…").click();
        await button(dialog(page), "Chọn…").click();
        await button(dialog(page), "Dựng lại").click();
      }
      await button(dialog(page), "Thử lại").click();
      const confirm = button(dialog(page), "Dựng lại");
      await expect
        .poll(
          async () =>
            (await requests(ipc, command)).length === 2 ||
            (await confirm.isVisible()),
        )
        .toBe(true);
      if (await confirm.isVisible()) await confirm.click();
      const attempts = await requests(ipc, command);
      expect(attempts).toHaveLength(2);
      expect(attempts[1]).toEqual(attempts[0]);
      await expect(dialog(page)).toContainText(
        command === "vaultFolderRelink"
          ? "Đã nối lại thư mục kho"
          : "Đã dựng lại bộ tệp kho",
      );
      const jobs = await requests(ipc, "vaultJobStatus");
      expect([...new Set(jobs.map(({ job_id }) => job_id))]).toEqual([
        attempts[0].op_id,
      ]);
    });
  }

  test("B4 independent confirmations of a generation register distinct vaults", async ({
    page,
  }) => {
    const ipc = await settings(page, "?backup-generations=3");
    const paths = [];
    for (let attempt = 0; attempt < 2; attempt += 1) {
      await openRestore(page);
      await confirmRestore(page);
      await expect(dialog(page)).toContainText(
        "Kho mới nằm ở Cài đặt › Dữ liệu › Kho.",
      );
      paths.push(await dialog(page).locator("dd[title]").getAttribute("title"));
      await button(dialog(page).locator("footer"), "Đóng").click();
    }
    expect(paths[0]).toBeTruthy();
    expect(paths[1]).toBeTruthy();
    expect(paths[1]).not.toBe(paths[0]);
    expect(await requests(ipc, "vaultOpen")).toHaveLength(1);
    const attempts = await requests(ipc, "vaultBackupRestore");
    expect(attempts[1].package_directory).toBe(attempts[0].package_directory);
    expect(attempts[1].op_id).not.toBe(attempts[0].op_id);
  });

  test("B4 an unanswered restoration reuses the existing job", async ({
    page,
  }) => {
    const ipc = await settings(page);
    await ipc.fail("vaultBackupRestore", 1, "op.timeout", { after: true });
    await openRestore(page);
    await confirmRestore(page);
    await button(job(page), "Thử lại").click();
    await expect(dialog(page)).toContainText(
      "Kho mới nằm ở Cài đặt › Dữ liệu › Kho.",
    );
    const attempts = await requests(ipc, "vaultBackupRestore");
    expect(attempts).toHaveLength(2);
    expect(attempts[1]).toEqual(attempts[0]);
    const jobs = await requests(ipc, "vaultJobStatus");
    expect([...new Set(jobs.map(({ job_id }) => job_id))]).toEqual([
      attempts[0].op_id,
    ]);
  });

  test("B5 choosing another restore folder returns to restore without writing the backup setting", async ({
    page,
  }) => {
    const ipc = await settings(page);
    await button(page, "Đổi nơi lưu…").click();
    await expect(page.locator("[data-backup-destination]")).toHaveText(
      "D:\\Sao lưu\\Lilikan",
    );
    const writes = await requests(ipc, "cfgLocalSet");
    await ipc.fail("vaultBackupRestore", 1, "io.permission");
    await openRestore(page);
    await confirmRestore(page);
    await expect(job(page)).toContainText("Máy không cho phép đọc hoặc ghi");
    await button(job(page), "Chọn thư mục khác…").click();
    await expect(dialog(page)).toContainText("Chọn một thế hệ gói");
    expect(await requests(ipc, "cfgLocalSet")).toEqual(writes);
    await confirmRestore(page);
    await expect(dialog(page)).toContainText(
      "Kho mới nằm ở Cài đặt › Dữ liệu › Kho.",
    );
    const attempts = await requests(ipc, "vaultBackupRestore");
    expect(attempts).toHaveLength(2);
    expect(attempts[1].op_id).not.toBe(attempts[0].op_id);
    expect(attempts[1].vault_folder).toBeTruthy();
    expect(attempts[1].vault_folder).not.toBe(attempts[0].vault_folder);
    expect(await requests(ipc, "cfgLocalSet")).toEqual(writes);
  });

  test("B5 refuses a synced restore destination without changing the backup setting", async ({
    page,
  }) => {
    const ipc = await settings(page, "?backup-picker=onedrive");
    await ipc.fail("vaultBackupRestore", 1, "io.permission");
    await openRestore(page);
    await confirmRestore(page);
    await button(job(page), "Chọn thư mục khác…").click();
    await confirmRestore(page);
    await expect(job(page)).toContainText("OneDrive hoặc Dropbox");
    await expect(button(dialog(page), "Mở kho mới")).toHaveCount(0);
    expect(await requests(ipc, "cfgLocalSet")).toEqual([]);
    expect(await requests(ipc, "vaultOpen")).toHaveLength(1);
  });

  for (const count of [3, 5]) {
    test(`returns keyboard focus to the generation selector for ${count} generations`, async ({
      page,
    }) => {
      await settings(page, `?backup-generations=${count}`);
      await openRestore(page);
      const selector =
        count === 3
          ? dialog(page).getByRole("radio", { name: /Mốc 355/ })
          : dialog(page).getByRole("combobox", { name: "Thế hệ" });
      if (count === 3) await selector.check();
      await button(dialog(page), "Tiếp").click();
      await button(dialog(page), "Quay lại").focus();
      await page.keyboard.press("Enter");
      await expect(selector).toBeFocused();
      if (count === 3) await expect(selector).toBeChecked();
    });
  }

  test("refreshes coverage and restore generations after changing the backup destination", async ({
    page,
  }) => {
    await page.addInitScript(() => {
      sessionStorage.setItem(
        "lilikan.backup-sample",
        JSON.stringify({
          "backup.destination": "D:\\Sao lưu\\Lilikan",
          "journal.in_backup": true,
        }),
      );
    });
    const ipc = await settings(page, "?backup-picker=local-other");
    const library = row(page, "Toàn Thư viện");
    await expect(library).toContainText("12/12/2026");
    await ipc.fail("vaultBackupNow", 1, "io.disk_full");
    await button(page, "Đổi nơi lưu…").click();
    await expect(page.locator("[data-backup-destination]")).toHaveText(
      "E:\\Sao lưu",
    );
    // Nơi mới trống thì có ngay một lượt Toàn Thư viện (phiếu P-F88, ca 4c); lượt đó hỏng nên danh sách còn trống.
    await expect(job(page).getByRole("alert")).toBeVisible();
    await expect(library).toContainText("Chưa có");
    await openRestore(page);
    await expect(dialog(page)).toContainText(
      "Phục hồi cần một gói Toàn Thư viện",
    );
    expect(await requests(ipc, "vaultBackupList")).toContainEqual({
      scope: { kind: "library" },
      destination: "E:\\Sao lưu",
    });
  });
});

test.describe("review round 2", () => {
  const alternateFolder = "E:\\Sao lưu";
  // Kho ở nơi đồng bộ nên chưa có nơi lưu, lượt đầu mở hộp chọn (P-E75).
  const alternateSample =
    "?sample=empty&backup-vault=synced&backup-generations=0&backup-picker=local-other";
  const destination = (page) => page.locator("[data-backup-destination]");

  test("B6 shows the first published generation at the picked destination and reuses the setting", async ({
    page,
  }) => {
    const ipc = await settings(page, alternateSample);
    const library = row(page, "Toàn Thư viện");
    await expect(destination(page)).toHaveText("Hỏi khi sao lưu");
    await expect(library).toContainText("Chưa có");
    await backupNow(library).click();
    await expect(job(page)).toContainText("Xong");
    expect((await requests(ipc, "vaultBackupNow"))[0]).not.toHaveProperty(
      "destination",
    );
    await expect(library).toContainText("Đã sao lưu");
    await expect(destination(page)).toHaveText(alternateFolder);
    expect(await requests(ipc, "vaultBackupList")).toContainEqual({
      scope: { kind: "library" },
      destination: alternateFolder,
    });
    await openRestore(page);
    await expect(
      dialog(page).getByRole("radio", { name: /Mốc 1/ }),
    ).toHaveCount(1);
    await button(dialog(page), "Hủy").click();
    await backupNow(library).click();
    await expect
      .poll(async () => (await requests(ipc, "vaultBackupNow"))[1])
      .toMatchObject({ destination: alternateFolder });
  });

  test("B6 an unanswered first backup replays its job and generation at the picked destination", async ({
    page,
  }) => {
    const ipc = await settings(page, alternateSample);
    await ipc.fail("vaultBackupNow", 1, "op.timeout", { after: true });
    await backupNow(row(page, "Toàn Thư viện")).click();
    await button(job(page), "Thử lại").click();
    await expect(job(page)).toContainText("Xong");
    const submissions = await requests(ipc, "vaultBackupNow");
    expect(submissions).toHaveLength(2);
    expect(submissions[1]).toEqual(submissions[0]);
    expect(submissions[0]).not.toHaveProperty("destination");
    const polls = await requests(ipc, "vaultJobStatus");
    expect(polls.length).toBeGreaterThan(0);
    expect(new Set(polls.map(({ job_id }) => job_id))).toEqual(
      new Set([submissions[0].op_id]),
    );
    await expect(destination(page)).toHaveText(alternateFolder);
    await openRestore(page);
    const generations = dialog(page).getByRole("radio");
    await expect(generations).toHaveCount(1);
    await expect(generations.first()).toHaveAccessibleName(/Mốc 1/);
    await button(dialog(page), "Tiếp").click();
    await button(dialog(page), "Phục hồi").click();
    await expect
      .poll(async () => (await requests(ipc, "vaultBackupRestore"))[0])
      .toMatchObject({
        package_directory: `${alternateFolder}\\${submissions[0].op_id}`,
      });
  });

  test("B6 cancelling the first backup leaves the setting empty and starts no job", async ({
    page,
  }) => {
    const ipc = await settings(
      page,
      "?sample=empty&backup-vault=synced&backup-generations=0&backup-picker=cancel",
    );
    const library = row(page, "Toàn Thư viện");
    const backup = backupNow(library);
    await backup.click();
    await expect(backup).toBeEnabled();
    await expect(library).toContainText("Chưa có");
    await expect(destination(page)).toHaveText("Hỏi khi sao lưu");
    await expect(job(page)).toHaveCount(0);
    expect(await requests(ipc, "vaultBackupNow")).toHaveLength(1);
    expect(await requests(ipc, "vaultJobStatus")).toEqual([]);
  });

  test("B6 dismissing the picker to change a saved destination preserves coverage", async ({
    page,
  }) => {
    await page.addInitScript(
      (path) =>
        sessionStorage.setItem(
          "lilikan.backup-sample",
          JSON.stringify({
            "backup.destination": path,
            "journal.in_backup": true,
          }),
        ),
      "D:\\Sao lưu\\Lilikan",
    );
    const ipc = await settings(page, "?backup-picker=cancel");
    const library = row(page, "Toàn Thư viện");
    await expect(library).toContainText("12/12/2026");
    const change = button(page, "Đổi nơi lưu…");
    await change.click();
    await expect(change).toBeEnabled();
    await expect(library).toContainText("12/12/2026");
    await expect(destination(page)).toHaveText("D:\\Sao lưu\\Lilikan");
    expect(await requests(ipc, "cfgLocalSet")).toEqual([]);
    expect(await requests(ipc, "vaultBackupNow")).toEqual([]);
  });

  test("B6 an implicit synced destination is rejected before saving or queuing", async ({
    page,
  }) => {
    const ipc = await settings(
      page,
      "?sample=empty&backup-vault=synced&backup-generations=0&backup-picker=onedrive",
    );
    await backupNow(row(page, "Toàn Thư viện")).click();
    await expect(job(page)).toContainText("OneDrive");
    await expect(destination(page)).toHaveText("Hỏi khi sao lưu");
    expect(await requests(ipc, "vaultJobStatus")).toEqual([]);
  });

  test("B7 settings preserves search results and the original back destination", async ({
    page,
  }) => {
    await page.goto("/");
    const searchLink = page.getByRole("link", {
      name: "Tìm kiếm",
      exact: true,
    });
    const settingsLink = page.getByRole("link", {
      name: "Cài đặt",
      exact: true,
    });
    await searchLink.click();
    await expect(searchLink).toHaveAttribute("aria-current", "page");
    const query = page.getByRole("searchbox", { name: "Truy vấn" });
    await query.fill("ông Sáu");
    const results = page.getByRole("region", {
      name: "Kết quả tìm",
      exact: true,
    });
    await expect(results).toContainText("14 đoạn");
    await settingsLink.click();
    await page
      .locator("[data-settings-general] nav button")
      .filter({ hasText: "Dữ liệu" })
      .click();
    await expect(settingsLink).toHaveAttribute("aria-current", "page");
    await expect(table(page)).toBeVisible();
    await button(page, "Trở lại trang trước").click();
    await expect(searchLink).toHaveAttribute("aria-current", "page");
    await expect(query).toHaveValue("ông Sáu");
    await expect(results).toContainText("14 đoạn");
    await button(page, "← Thư viện").click();
    await expect(page).toHaveURL(/#\/library$/);
  });
});

// Phiếu P-E16: sửa hình theo sổ nợ hình, dòng 29, 30, 32, 34, và tiêu đề nhóm.
test.describe("P-E16", () => {
  const FULL = "Ổ đích đã đầy nên chưa sao lưu hoặc xuất được.";
  const LOST = "Không còn tới được nơi lưu: ổ đã rút hoặc đường dẫn đã mất.";
  const DENIED = "Máy không cho phép đọc hoặc ghi tệp này.";
  const THEMES = ["sys", "sang", "nga", "dong_co", "giay_am", "dark"];
  const card = (page) => page.locator("[data-backup-card]");
  const strip = (page) =>
    page.getByRole("region", { name: "Thanh trạng thái" });
  const css = (locator, ...names) =>
    locator.evaluate((element, wanted) => {
      const style = getComputedStyle(element);
      return wanted.map((name) => style.getPropertyValue(name));
    }, names);

  async function failBackup(page, ipc, call, title, code, reasonKey) {
    await ipc.fail("vaultBackupNow", call, code, { reasonKey });
    await backupNow(row(page, title)).click();
    await expect(job(page).getByRole("alert")).toBeVisible();
  }
  const dismiss = (page) =>
    button(job(page), "Đóng").and(page.locator(":visible")).click();

  for (const [code, reasonKey, reason, short] of [
    ["io.disk_full", undefined, FULL, "Sao lưu lỗi · ổ đích đầy"],
    ["io.unreadable", "target_lost", LOST, "Sao lưu lỗi · không thấy nơi lưu"],
    ["io.permission", undefined, DENIED, "Sao lưu lỗi · không có quyền ghi"],
  ]) {
    test(`the card keeps the reason for ${code} until the next successful backup`, async ({
      page,
    }) => {
      const ipc = await settings(page);
      await failBackup(page, ipc, 1, "Mùa gió chướng", code, reasonKey);
      await expect(card(page)).toContainText(reason);
      await dismiss(page);
      await expect(job(page)).toHaveCount(0);
      await expect(card(page)).toContainText(reason);
      await expect(card(page)).toContainText("Gói hoàn chỉnh gần nhất vẫn còn");
      await expect(strip(page)).toContainText(short);
      await button(card(page), "Thử lại").click();
      await expect(row(page, "Mùa gió chướng")).toContainText("Đã sao lưu");
      await expect(card(page)).not.toContainText(reason);
      await expect(strip(page)).not.toContainText("Sao lưu lỗi");
    });
  }

  test("an error without a short form only says that the backup failed", async ({
    page,
  }) => {
    const ipc = await settings(page);
    await failBackup(page, ipc, 1, "Mùa gió chướng", "vault.format_newer");
    await expect(card(page)).toContainText("do bản Lilikan mới hơn tạo");
    await expect(strip(page)).toContainText("Sao lưu lỗi");
    await expect(strip(page)).not.toContainText("Sao lưu lỗi ·");
  });

  test("a job that fails after it was queued also leaves its reason on the card", async ({
    page,
  }) => {
    await settings(page, "?backup-failure=1");
    await backupNow(row(page, "Những lá thư gửi từ")).click();
    await expect(job(page).getByRole("alert")).toBeVisible();
    await dismiss(page);
    await expect(card(page)).toContainText(
      "Một chương trình khác đang giữ tệp",
    );
  });

  test("the reason belongs to the scope on the card and survives reopening the page", async ({
    page,
  }) => {
    // Truyện thứ hai lỗi sau khi việc đã vào hàng nên kho mẫu ghi `failed`; Truyện đầu lỗi ngay khi gửi.
    const ipc = await settings(page, "?backup-failure=1");
    const HELD = "Một chương trình khác đang giữ tệp";
    await backupNow(row(page, "Những lá thư gửi từ")).click();
    await expect(job(page).getByRole("alert")).toBeVisible();
    await dismiss(page);
    await failBackup(page, ipc, 2, "Mùa gió chướng", "io.disk_full");
    await dismiss(page);
    await expect(card(page)).toContainText(FULL);
    await expect(card(page)).not.toContainText(HELD);
    await backupNow(row(page, "Mùa gió chướng")).click();
    await expect(row(page, "Mùa gió chướng")).toContainText("Đã sao lưu");
    await expect(card(page)).toContainText(HELD);
    await expect(card(page)).not.toContainText(FULL);
    await button(page, "Trở lại Thư viện").click();
    await page.getByRole("link", { name: "Cài đặt", exact: true }).click();
    await page
      .locator("[data-settings-sidebar]")
      .getByRole("button", { name: /^Dữ liệu/ })
      .click();
    await expect(card(page)).toContainText(HELD);
  });

  test("changing the destination drops the reason of the old one", async ({
    page,
  }) => {
    const ipc = await settings(page);
    await failBackup(page, ipc, 1, "Mùa gió chướng", "io.disk_full");
    await dismiss(page);
    await expect(card(page)).toContainText(FULL);
    await button(card(page), "Đổi nơi lưu…").click();
    await expect(page.locator("[data-backup-destination]")).toHaveText(
      "D:\\Sao lưu\\Lilikan",
    );
    await expect(card(page)).toBeVisible();
    await expect(page.getByText(FULL)).toHaveCount(0);
    await expect(strip(page)).not.toContainText("ổ đích đầy");
  });

  test("the first backup keeps its reason once the picked destination is saved", async ({
    page,
  }) => {
    // Chưa có nơi lưu: hộp chọn mở ngay trong lượt sao lưu, rồi việc lỗi sau khi đã vào hàng.
    await page.addInitScript(() =>
      sessionStorage.setItem(
        "lilikan.backup-sample",
        JSON.stringify({
          "backup.destination": "",
          "journal.in_backup": true,
        }),
      ),
    );
    await settings(
      page,
      "?backup-vault=synced&backup-picker=local-other&backup-failure=1",
    );
    await expect(page.locator("[data-backup-destination]")).toHaveText(
      "Hỏi khi sao lưu",
    );
    await backupNow(row(page, "Những lá thư gửi từ")).click();
    await expect(job(page).getByRole("alert")).toBeVisible();
    await dismiss(page);
    await expect(page.locator("[data-backup-destination]")).toHaveText(
      "E:\\Sao lưu",
    );
    await expect(card(page)).toContainText(
      "Một chương trình khác đang giữ tệp",
    );
  });

  test("closing the folder picker brings the reason back", async ({ page }) => {
    const ipc = await settings(
      page,
      "?sample=empty&backup-vault=synced&backup-generations=0&backup-picker=cancel",
    );
    await failBackup(page, ipc, 1, "Toàn Thư viện", "io.disk_full");
    await dismiss(page);
    await expect(card(page)).toContainText(FULL);
    await button(card(page), "Thử lại").click();
    await expect
      .poll(async () => (await requests(ipc, "vaultBackupNow")).length)
      .toBe(2);
    await expect(button(card(page), "Thử lại")).toBeEnabled();
    await expect(job(page)).toHaveCount(0);
    await expect(card(page)).toContainText(FULL);
    await expect(strip(page)).toContainText("Sao lưu lỗi · ổ đích đầy");
  });

  test("the reason is announced once and not again when the page redraws", async ({
    page,
  }) => {
    const ipc = await settings(page);
    await failBackup(page, ipc, 1, "Mùa gió chướng", "io.disk_full");
    const live = () =>
      page.getByText(FULL).evaluateAll(
        (nodes) =>
          nodes.filter((node) => {
            const region = node.closest(
              "[aria-live], [role=alert], [role=status]",
            );
            return region && region.getAttribute("aria-live") !== "off";
          }).length,
      );
    await expect(page.getByText(FULL)).toHaveCount(2);
    expect(await live()).toBe(1);
    await expect(card(page)).toHaveAttribute("aria-atomic", "false");
    await dismiss(page);
    expect(await live()).toBe(0);
    await page.locator("[data-backup-reason]").evaluate((node) => {
      window.reasonChanges = 0;
      new MutationObserver((list) => {
        window.reasonChanges += list.length;
      }).observe(node, {
        characterData: true,
        childList: true,
        subtree: true,
      });
    });
    await page.getByRole("switch").click();
    await expect(page.getByRole("switch")).toHaveAttribute(
      "aria-checked",
      "false",
    );
    await expect(card(page)).toContainText(FULL);
    expect(await page.evaluate(() => window.reasonChanges)).toBe(0);
  });

  test("marks are drawn shapes with bold state text on the side background", async ({
    page,
  }) => {
    const ipc = await settings(page);
    const mark = (title) =>
      row(page, title).locator("[aria-hidden=true]").first();
    await expect(mark("Nhà ga cuối tuyến")).toHaveText("");
    const box = await mark("Nhà ga cuối tuyến").boundingBox();
    expect([box.width, box.height]).toEqual([8, 8]);
    const shape = (title) =>
      css(
        mark(title),
        "border-top-left-radius",
        "border-top-width",
        "border-top-color",
      );
    // Chấm rỗng: viền mảnh màu viền điều khiển, trong suốt ở giữa.
    const [radius, width, color] = await shape("Nhà ga cuối tuyến");
    expect(parseFloat(radius)).toBeGreaterThanOrEqual(4);
    expect(parseFloat(width)).toBeLessThan(2);
    expect(color).toBe("rgb(119, 133, 125)");
    const state = (title) => row(page, title).getByRole("cell").nth(2);
    expect(await css(state("Nhà ga cuối tuyến"), "font-weight")).toEqual([
      "600",
    ]);

    await failBackup(page, ipc, 1, "Nhà ga cuối tuyến", "io.disk_full");
    // Ô vuông đặc: vẽ bằng viền để còn thấy ở Tương phản cao.
    expect(await shape("Nhà ga cuối tuyến")).toEqual([
      "2px",
      "4px",
      "rgb(168, 58, 42)",
    ]);
    expect(
      await css(state("Nhà ga cuối tuyến"), "font-weight", "color"),
    ).toEqual(["700", "rgb(138, 42, 29)"]);
    expect(await css(strip(page), "background-color")).toEqual([
      "rgb(233, 238, 233)",
    ]);
    expect(await css(card(page).locator("strong"), "color")).toEqual([
      "rgb(138, 42, 29)",
    ]);
    expect(
      await css(button(card(page), "Thử lại"), "background-color"),
    ).toEqual(["rgb(50, 95, 75)"]);

    await page.emulateMedia({ forcedColors: "active" });
    for (const title of ["Nhà ga cuối tuyến", "Mùa gió chướng"]) {
      const [line] = await css(mark(title), "border-top-color");
      const [ground] = await css(page.locator("body"), "background-color");
      expect(line).not.toBe(ground);
    }
  });

  test("new colors stay readable in all six themes", async ({ page }) => {
    const ipc = await settings(page);
    const pending = await css(card(page), "border-top-color");
    expect(pending).toEqual(["rgb(119, 133, 125)"]);
    await failBackup(page, ipc, 1, "Mùa gió chướng", "io.disk_full");
    await dismiss(page);
    const ratio = (locator, against, property = "color") =>
      Promise.all([
        css(locator, property),
        css(against, "background-color"),
      ]).then(([[front], [back]]) => {
        const [a, b] = [front, back].map((color) => {
          const [red, green, blue] = color
            .match(/[\d.]+/g)
            .map((value) => value / 255)
            .map((value) =>
              value <= 0.04045
                ? value / 12.92
                : ((value + 0.055) / 1.055) ** 2.4,
            );
          return 0.2126 * red + 0.7152 * green + 0.0722 * blue;
        });
        return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
      });
    const sidebar = page.locator("[data-settings-sidebar]");
    const back = button(sidebar, "Trở lại Thư viện");
    const sides = {
      sys: "rgb(233, 238, 233)",
      sang: "rgb(233, 238, 233)",
      nga: "rgb(242, 244, 236)",
      dong_co: "rgb(228, 238, 227)",
      giay_am: "rgb(239, 233, 219)",
      dark: "rgb(20, 28, 24)",
    };
    for (const theme of THEMES) {
      await page.emulateMedia({
        colorScheme: theme === "sang" ? "dark" : "light",
      });
      await page.evaluate((name) => {
        document.documentElement.dataset.chuDe = name;
      }, theme);
      expect(await css(sidebar, "background-color"), theme).toEqual([
        sides[theme],
      ]);
      const texts = [
        [card(page).locator("strong"), card(page)],
        [page.locator("[data-backup-reason]"), card(page)],
        [strip(page).getByText("Sao lưu lỗi"), strip(page)],
        [strip(page).getByText("Mọi thay đổi đã lưu"), strip(page)],
        [back, sidebar],
        [sidebar.locator("small").first(), sidebar],
      ];
      for (const [front, ground] of texts)
        expect(await ratio(front, ground), theme).toBeGreaterThanOrEqual(4.5);
      const hollow = row(page, "Nhà ga cuối tuyến")
        .locator("[aria-hidden=true]")
        .first();
      expect(
        await ratio(hollow, page.locator("body"), "border-top-color"),
        theme,
      ).toBeGreaterThanOrEqual(3);
    }
  });

  test("the sidebar shows a data cylinder and a borderless back button", async ({
    page,
  }) => {
    await settings(page);
    const sidebar = page.locator("[data-settings-sidebar]");
    const back = button(sidebar, "Trở lại Thư viện");
    await expect(back.locator("svg")).toHaveCount(1);
    expect(await css(back, "border-top-color", "background-color")).toEqual([
      "rgba(0, 0, 0, 0)",
      "rgba(0, 0, 0, 0)",
    ]);
    await expect(
      sidebar.getByRole("button", { name: /^Dữ liệu/ }).locator("path"),
    ).toHaveAttribute("d", /^M4 6c0/);
    await back.focus();
    await page.keyboard.press("Shift+Tab");
    await page.keyboard.press("Tab");
    await expect(back).toBeFocused();
    expect(await css(back, "outline-style", "outline-width")).toEqual([
      "solid",
      "2px",
    ]);
  });

  test("group headings use the page title style of the app", async ({
    page,
  }) => {
    await settings(page);
    const style = (name) =>
      css(
        page.getByRole("heading", { name, exact: true, level: 2 }),
        "font-size",
        "font-family",
      );
    const [size, family] = await style("Dữ liệu");
    expect(size).toBe("40px");
    expect(family).toContain("Segoe UI");
    expect(family).not.toContain("Source Serif");
    await page
      .locator("[data-settings-sidebar]")
      .getByRole("button", { name: /^Giao diện/ })
      .click();
    expect(await style("Giao diện")).toEqual([size, family]);
  });

  test("the rebuild dialog says no folder is chosen yet", async ({ page }) => {
    await page.goto("/?backup-missing=workspace");
    await button(page, "Dựng lại bộ tệp từ bản làm việc…").click();
    await expect(dialog(page)).toContainText("Chưa chọn thư mục");
    await expect(dialog(page)).not.toContainText("Hỏi khi sao lưu");
    await expect(button(dialog(page), "Dựng lại")).toBeDisabled();
    await button(dialog(page), "Chọn…").click();
    await expect(dialog(page)).not.toContainText("Chưa chọn thư mục");
    await expect(button(dialog(page), "Dựng lại")).toBeEnabled();
  });

  test("the card text never collapses into a narrow column between 360 and 1440 px", async ({
    page,
  }) => {
    const ipc = await settings(page);
    // Câu lý do dài nhất trong danh mục.
    await failBackup(
      page,
      ipc,
      1,
      "Mùa gió chướng",
      "io.unreadable",
      "synced_destination",
    );
    await dismiss(page);
    for (const width of [360, 540, 700, 839, 840, 960, 1100, 1440]) {
      await page.setViewportSize({ width, height: 800 });
      const text = await card(page).locator(".summary").boundingBox();
      expect(text.width, `${width} px`).toBeGreaterThanOrEqual(200);
      expect(await pageWidth(page)).toBe(width);
    }
  });

  for (const [code, reasonKey, reason] of [
    ["io.disk_full", undefined, FULL],
    ["io.unreadable", "target_lost", LOST],
    ["io.permission", undefined, DENIED],
  ]) {
    test(`at 360 px the card stacks and ${code} fits in four lines`, async ({
      page,
    }) => {
      await page.setViewportSize({ width: 360, height: 720 });
      const ipc = await settings(page);
      await failBackup(page, ipc, 1, "Mùa gió chướng", code, reasonKey);
      await dismiss(page);
      await expect(card(page)).toContainText(reason);
      // Phông rộng nhất và hẹp nhất trên máy chạy thử; máy không có thì trình duyệt dùng phông dự phòng.
      for (const font of ["", "DejaVu Sans", "Carlito"]) {
        const seen = await card(page).evaluate((element, family) => {
          const root = document.documentElement.style;
          if (family) root.setProperty("--font-ui", `"${family}", sans-serif`);
          else root.removeProperty("--font-ui");
          const summary = element.querySelector(".summary");
          // Đếm theo tâm chữ: trong một dòng, đáy của chữ 14 px và 12,5 px lệch nhau tới 1 px.
          const countLines = () => {
            const range = document.createRange();
            range.selectNodeContents(summary);
            const half = parseFloat(getComputedStyle(summary).lineHeight) / 2;
            const centres = [];
            for (const { top, bottom, width } of range.getClientRects()) {
              const centre = (top + bottom) / 2;
              if (
                width > 0 &&
                !centres.some((known) => Math.abs(known - centre) < half)
              )
                centres.push(centre);
            }
            return centres.length;
          };
          // Dời thẻ từng px: số dòng không được đổi theo vị trí thẻ trên trang.
          const lines = [0, 1, 2, 3, 4, 5].map((offset) => {
            element.style.marginBlockStart = `${offset}px`;
            return countLines();
          });
          element.style.removeProperty("margin-block-start");
          const box = summary.getBoundingClientRect();
          const mark = element
            .querySelector("[aria-hidden]")
            .getBoundingClientRect();
          const retry = element.querySelector("button").getBoundingClientRect();
          return {
            lines,
            width: box.width,
            besideMark: mark.right <= box.left && mark.bottom > box.top,
            buttonsBelow: retry.top >= box.bottom,
          };
        }, font);
        expect(seen.width, font).toBeGreaterThanOrEqual(200);
        expect(new Set(seen.lines).size, font).toBe(1);
        expect(seen.lines[0], font).toBeGreaterThan(1);
        expect(seen.lines[0], font).toBeLessThanOrEqual(4);
        expect(seen, font).toMatchObject({
          besideMark: true,
          buttonsBelow: true,
        });
        expect(await pageWidth(page), font).toBe(360);
      }
    });
  }
});

// Phiếu P-E17, dòng 33 và 39 sổ nợ hình.
test("P-E17 a failed job closes with a secondary button and offers the fix as the primary one", async ({
  page,
}) => {
  const ipc = await settings(page);
  await ipc.fail("vaultBackupNow", 1, "io.disk_full");
  await backupNow(row(page, "Mùa gió chướng")).click();
  const card = job(page);
  await expect(card.getByRole("alert")).toBeVisible();
  await expect(card.getByRole("button")).toHaveText([
    "−",
    "Đóng",
    "Đổi nơi lưu…",
  ]);
  await expect(button(card, "Đóng")).not.toHaveClass(/primary/);
  await expect(button(card, "Đổi nơi lưu…")).toHaveClass(/primary/);
  await expect(card.locator("strong")).toHaveCSS("font-size", "12.5px");
  await expect(card.locator("small")).toHaveCSS("font-size", "12px");
  await expect(card.getByRole("alert")).toHaveCSS("font-size", "12.5px");
  await page.setViewportSize({ width: 390, height: 720 });
  await expectClearOfRail(page, card);
  await button(card, "Đóng").click();
  await expect(card).toHaveCount(0);
});

// Phiếu P-E75: chưa chọn nơi lưu riêng thì thư mục kho là nơi lưu.
test.describe("P-E75", () => {
  const VAULT = "D:\\Viết\\Kho Lilikan";
  const place = (page) => page.locator("[data-backup-destination]");
  const vaultNote = (page) => page.locator("[data-vault-note]");
  const sameDrive = (page) => page.locator("[data-same-drive]");
  const strip = (page) =>
    page.getByRole("region", { name: "Thanh trạng thái" });
  const NO_BACKUP = "Chưa có bản sao lưu nào ở đây.";
  const ELSEWHERE = "Bản sao lưu nằm ở nơi lưu bạn đã chọn.";

  test("ca 1, 10: the vault folder is the destination and its generations are listed", async ({
    page,
  }) => {
    const ipc = await settings(page);
    await expect(place(page)).toHaveText("Thư mục kho");
    await expect(place(page)).toHaveAttribute("title", VAULT);
    await expect(row(page, "Toàn Thư viện")).toContainText("Đã sao lưu");
    await expect(
      page.getByText("Lilikan lưu trên máy và tự sao lưu theo Truyện"),
    ).toBeVisible();
    // Đã có gói ở đây, và chưa đổi thiết lập nào.
    await expect(vaultNote(page)).toHaveCount(0);
    await expect(strip(page)).not.toContainText("khác mặc định");
    await expect(button(page, "Dùng thư mục kho")).toHaveCount(0);
    for (const request of await requests(ipc, "vaultBackupList"))
      expect(request).not.toHaveProperty("destination");
    await backupNow(row(page, "Nhà ga cuối tuyến")).click();
    await expect(job(page)).toContainText("Xong");
    await expect(place(page)).toHaveText("Thư mục kho");
    await expect(row(page, "Nhà ga cuối tuyến")).toContainText("Đã sao lưu");
  });

  test("ca 3, 8: a chosen destination can be dropped for the vault folder", async ({
    page,
  }) => {
    const ipc = await settings(page, "?backup-picker=local-other");
    await button(page, "Đổi nơi lưu…").click();
    await expect(place(page)).toHaveText("E:\\Sao lưu");
    // Nơi mới trống nên có ngay một lượt; xong lượt đó mới nói bản sao lưu nằm ở đây (phiếu P-F88, ca 4c).
    await expect(job(page)).toContainText("Xong");
    await expect(vaultNote(page)).toHaveText(ELSEWHERE);
    await button(page, "Dùng thư mục kho").click();
    await expect(place(page)).toHaveText("Thư mục kho");
    await expect(row(page, "Toàn Thư viện")).toContainText("Đã sao lưu");
    await expect(vaultNote(page)).toHaveCount(0);
    await expect(button(page, "Dùng thư mục kho")).toHaveCount(0);
    expect((await requests(ipc, "cfgLocalSet")).at(-1)).toMatchObject({
      key: "backup.destination",
      value: "",
    });
  });

  test("ca 5: a missing vault folder says backups are paused, without a failure", async ({
    page,
  }) => {
    await page.goto("/?backup-missing=workspace");
    await button(page, "Để sau, vẫn viết").click();
    await page.evaluate(() => (location.hash = "#/settings/data"));
    await expect(
      page.getByText(
        "Bản đang viết vẫn mở được; sao lưu tạm dừng tới khi nối lại thư mục.",
        { exact: true },
      ),
    ).toBeVisible();
    await expect(row(page, "Toàn Thư viện")).toContainText("Chờ sao lưu");
    await expect(strip(page)).not.toContainText("Sao lưu lỗi");
    // Thư mục đang mất thì không biết trong đó có gì.
    await expect(vaultNote(page)).toHaveCount(0);
  });

  for (const width of [1440, 1100]) {
    test(
      `ca 7: the same drive is called out at ${width} px`,
      { tag: width === 1100 ? [] : "@lap" },
      async ({ page }) => {
        await page.setViewportSize({ width, height: 900 });
        const ipc = await settings(
          page,
          "?backup-same-drive=1&backup-picker=cancel",
        );
        await expect(sameDrive(page)).toContainText(
          "cùng ổ với dữ liệu của Lilikan, chưa chống được hỏng ổ",
        );
        const other = button(page, "Chọn nơi khác ổ…");
        await other.click();
        await expect
          .poll(async () => (await requests(ipc, "cfgLocalSet")).length)
          .toBe(0);
        // Câu cảnh báo là dòng phụ của «Nơi lưu gói», đủ chữ; nút của nó đứng cạnh nút đổi nơi lưu (TL 1/1, P-F42).
        await expect(
          page.locator(".setting-row", { has: place(page) }),
        ).toContainText("chưa chống được hỏng ổ");
        expect(
          await sameDrive(page).evaluate(
            (line) => line.scrollWidth <= line.clientWidth,
          ),
        ).toBe(true);
        const [text, action, change] = await Promise.all([
          sameDrive(page).boundingBox(),
          other.boundingBox(),
          button(page, "Đổi nơi lưu…").boundingBox(),
        ]);
        expect(action.y).toBe(change.y);
        expect(action.x + action.width).toBeLessThanOrEqual(change.x);
        expect(change.y + change.height).toBeLessThanOrEqual(text.y);
        expect(await pageWidth(page)).toBe(width);
      },
    );
  }

  test("ca 7: nothing is claimed when the drives differ or are unknown", async ({
    page,
  }) => {
    await settings(page);
    await expect(row(page, "Toàn Thư viện")).toBeVisible();
    await expect(sameDrive(page)).toHaveCount(0);
  });

  test("part 2: the page says where the text and the packages are", async ({
    page,
  }) => {
    await settings(page, "?sample=empty&backup-generations=0");
    await expect(
      page.getByText(
        "Nơi đặt bộ tệp của bạn, chép sang máy khác được. Bản đang viết nằm trong dữ liệu của Lilikan trên máy này.",
        { exact: true },
      ),
    ).toBeVisible();
    await expect(
      page.getByText(
        "Nên chọn ổ khác với ổ đang chứa dữ liệu của Lilikan để chống hỏng ổ. Thư mục OneDrive, Dropbox không nhận làm nơi lưu.",
        { exact: true },
      ),
    ).toBeVisible();
    await expect(vaultNote(page)).toHaveText(NO_BACKUP);
    await backupNow(row(page, "Toàn Thư viện")).click();
    await expect(job(page)).toContainText("Xong");
    await expect(vaultNote(page)).toHaveCount(0);
  });

  test("part 2: nothing is said about the folder while it is read or unreadable", async ({
    page,
  }) => {
    await page.addInitScript(installSampleHook);
    await page.goto("/?sample=empty&backup-generations=0");
    const ipc = sampleIpc(page.evaluate.bind(page));
    await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
    const calls = (await requests(ipc, "vaultBackupList")).length;
    await ipc.hold("vaultBackupList", calls + 1);
    await page.evaluate(() => (location.hash = "#/settings/data"));
    await expect.poll(ipc.held).toHaveLength(1);
    await expect(vaultNote(page)).toHaveCount(0);
    await expect(place(page)).not.toContainText("Hỏi khi sao lưu");
  });
});

test.describe("P-F88 a new destination", () => {
  const OLD = "Các bản trước vẫn ở D:\\Viết\\Kho Lilikan.";
  const former = (page) => page.locator("[data-former-destination]");
  const vaultNote = (page) => page.locator("[data-vault-note]");

  test("4c: an empty new drive is backed up at once and the page says where the old ones are", async ({
    page,
  }) => {
    const ipc = await settings(page, "?backup-picker=local-other");
    await expect(former(page)).toHaveCount(0);
    await ipc.hold("vaultBackupNow", 1);
    await button(page, "Đổi nơi lưu…").click();
    await expect.poll(ipc.held).toHaveLength(1);
    // Ở nơi mới chưa có gì thì không nói bản sao lưu nằm ở đó.
    await expect(vaultNote(page)).toHaveCount(0);
    await expect(former(page)).toHaveText(OLD);
    await ipc.release("vaultBackupNow", 1);
    await expect(job(page)).toContainText("Xong");
    await expect(row(page, "Toàn Thư viện")).toContainText("Đã sao lưu");
    await expect(vaultNote(page)).toBeVisible();
    await expect(former(page)).toHaveText(OLD);
    expect(await requests(ipc, "vaultBackupNow")).toEqual([
      expect.objectContaining({
        scope: { kind: "library" },
        destination: "E:\\Sao lưu",
      }),
    ]);
    // Về lại nơi đã có gói thì không chạy thêm lượt nào.
    await button(page, "Dùng thư mục kho").click();
    await expect(row(page, "Toàn Thư viện")).toContainText("Đã sao lưu");
    await expect(former(page)).toHaveText("Các bản trước vẫn ở E:\\Sao lưu.");
    expect(await requests(ipc, "vaultBackupNow")).toHaveLength(1);
  });

  for (const [title, code, reasonKey, reason] of [
    ["a full drive", "io.disk_full", undefined, "Ổ đích đã đầy"],
    ["a drive pulled out", "io.unreadable", "target_lost", "ổ đã rút"],
  ])
    test(`4d: ${title} is reported and the old ones are still named`, async ({
      page,
    }) => {
      const ipc = await settings(page, "?backup-picker=local-other");
      await ipc.fail("vaultBackupNow", 1, code, { reasonKey });
      await button(page, "Đổi nơi lưu…").click();
      await expect(job(page).getByRole("alert")).toContainText(reason);
      await expect(former(page)).toHaveText(OLD);
      await expect(vaultNote(page)).toHaveCount(0);
    });
});

test.describe("P-F71", () => {
  const PAUSED =
    "Bản đang viết vẫn mở được; sao lưu tạm dừng tới khi nối lại thư mục.";
  const place = (page) => page.locator("[data-backup-destination]");
  const card = (page) => page.locator("[data-backup-card]");
  const reason = (page) => page.locator("[data-vault-folder-reason]");
  const loseFolder = (page) =>
    page.evaluate(() => globalThis.lilikanSample.loseVaultFolder());

  for (const queued of [false, true]) {
    test(`row 1: losing the vault folder ${queued ? "during" : "before"} a manual backup pauses it`, async ({
      page,
    }) => {
      const ipc = await settings(page);
      await expect(row(page, "Toàn Thư viện")).toContainText("Đã sao lưu");
      if (!queued) await loseFolder(page);
      await backupNow(row(page, "Toàn Thư viện")).click();
      if (queued) {
        await expect
          .poll(async () => (await requests(ipc, "vaultBackupNow")).length)
          .toBe(1);
        await loseFolder(page);
      }
      await expect(page.getByText(PAUSED, { exact: true })).toBeVisible();
      await expect(row(page, "Toàn Thư viện")).toContainText("Chờ sao lưu");
      await expect(card(page)).not.toContainText("lỗi");
    });
  }

  for (const [code, text] of [
    [
      "synced",
      "Kho đang ở trong thư mục đồng bộ nên không dùng làm nơi sao lưu được.",
    ],
    [
      "not_local",
      "Kho không nằm ở ổ trên máy này nên không dùng làm nơi sao lưu được.",
    ],
    ["no_folder", "Kho chưa có thư mục nên không dùng làm nơi sao lưu được."],
  ]) {
    for (const width of [1440, 1100]) {
      test(
        `row 2: ${code} replaces the vault folder button with its reason at ${width} px`,
        { tag: width === 1100 ? [] : "@lap" },
        async ({ page }) => {
          await page.setViewportSize({ width, height: 900 });
          await settings(
            page,
            `?backup-vault=${code}&backup-picker=local-other`,
          );
          await expect(place(page)).toHaveText("Hỏi khi sao lưu");
          await button(page, "Đổi nơi lưu…").click();
          await expect(place(page)).toHaveText("E:\\Sao lưu");
          await expect(reason(page)).toHaveText(text);
          await expect(button(page, "Dùng thư mục kho")).toHaveCount(0);
          expect(await pageWidth(page)).toBe(width);
        },
      );
    }
  }

  // Đọc lại khi cửa sổ được chọn lại, như lúc tác giả vừa rút ổ rồi quay về Lilikan.
  const refocus = (page) =>
    page.evaluate(() => globalThis.dispatchEvent(new Event("focus")));

  for (const [when, first] of [
    ["before", "lose"],
    ["after", "choose"],
  ]) {
    test(`row 2: a vault folder lost ${when} another destination is chosen does not claim backups are paused`, async ({
      page,
    }) => {
      await settings(page, "?backup-picker=local-other");
      if (first === "lose") await loseFolder(page);
      await button(page, "Đổi nơi lưu…").click();
      await expect(place(page)).toHaveText("E:\\Sao lưu");
      if (first === "choose") {
        await expect(button(page, "Dùng thư mục kho")).toBeVisible();
        await loseFolder(page);
        await refocus(page);
      }
      await expect(reason(page)).toHaveText(
        "Không thấy thư mục kho ở D:\\Viết\\Kho Lilikan. Bản sao lưu vẫn ghi vào nơi bạn chọn.",
      );
      await expect(page.getByText(/tạm dừng/i)).toHaveCount(0);
      await expect(button(page, "Dùng thư mục kho")).toHaveCount(0);
      await backupNow(row(page, "Toàn Thư viện")).click();
      await expect(row(page, "Toàn Thư viện")).toContainText("Đã sao lưu");
    });
  }

  // Ca chung với P-E90: nơi lưu tác giả chọn chính là thư mục kho.
  for (const notice of ["refocusing", "a manual backup"]) {
    test(`row 2: losing the vault folder chosen as the destination says so once after ${notice}`, async ({
      page,
    }) => {
      await page.addInitScript(() =>
        sessionStorage.setItem(
          "lilikan.backup-sample",
          JSON.stringify({
            "backup.destination": "D:\\Viết\\Kho Lilikan",
            "journal.in_backup": true,
          }),
        ),
      );
      await settings(page);
      await expect(row(page, "Toàn Thư viện")).toContainText("Đã sao lưu");
      await loseFolder(page);
      if (notice === "refocusing") await refocus(page);
      else await backupNow(row(page, "Toàn Thư viện")).click();
      // Thanh dưới có câu riêng, như thanh của Soạn thảo (P-F42, hàng 5b).
      await expect(
        page
          .getByRole("region", { name: "Sao lưu", exact: true })
          .getByText(/tạm dừng/i),
      ).toHaveCount(1);
      await expect(page.getByText(PAUSED, { exact: true })).toBeVisible();
      await expect(reason(page)).toHaveCount(0);
      await expect(button(page, "Dùng thư mục kho")).toHaveCount(0);
      await expect(row(page, "Toàn Thư viện")).toContainText("Chờ sao lưu");
      await expect(card(page)).not.toContainText("lỗi");
    });
  }

  test("row 3: focus moves to the change button after dropping the destination", async ({
    page,
  }) => {
    await settings(page, "?backup-picker=local-other");
    await button(page, "Đổi nơi lưu…").click();
    await button(page, "Dùng thư mục kho").focus();
    await page.keyboard.press("Enter");
    await expect(button(page, "Dùng thư mục kho")).toHaveCount(0);
    await expect(place(page)).toHaveText("Thư mục kho");
    await expect(button(page, "Đổi nơi lưu…")).toBeFocused();
  });
});
