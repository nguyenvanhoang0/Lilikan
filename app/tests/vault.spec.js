import { expect, test } from "@playwright/test";

for (const code of ["ipc.unknown", "vault.not_found"]) {
  test(`normalizes ${code} with retry: true`, async ({ page }) => {
    await page.addInitScript((code) => {
      window.__TAURI_INTERNALS__ = {
        invoke: () =>
          Promise.reject({ code, retry: true, detail: null, fields: null }),
      };
    }, code);
    await page.goto("/#/vault-status");

    const result = await page.evaluate(async () => {
      const { vaultStatus } = await import("/src/lib/bridge/vault.ts");
      return vaultStatus({ path: null }).catch((error) => error);
    });

    expect(result).toEqual({
      code: "internal.bug",
      retry: false,
      detail: null,
      fields: null,
    });
  });
}

test("keeps the keyboard focus and ignores repeat activation during IPC", async ({
  page,
}) => {
  await page.addInitScript(() => {
    window.vaultStatusCalls = 0;
    window.__TAURI_INTERNALS__ = {
      invoke: () => {
        window.vaultStatusCalls += 1;
        return new Promise((resolve) => {
          window.finishVaultStatus = () =>
            resolve({
              folder_exists: true,
              read_only: false,
              last_backup_utc_ms: null,
            });
        });
      },
    };
  });
  await page.goto("/#/vault-status");
  const invoke = page.getByRole("button", { name: "Gọi lệnh mẫu" });
  const simulateError = page.getByRole("button", { name: "Thử lỗi kho" });

  await page.keyboard.press("Tab");
  await expect(invoke).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(page.getByRole("status")).toHaveText("Đang gọi lệnh…");
  await expect(invoke).toBeDisabled();
  await expect(simulateError).toBeDisabled();
  await expect(invoke).toBeFocused();
  await page.keyboard.press("Enter");
  expect(await page.evaluate(() => window.vaultStatusCalls)).toBe(1);
  await page.evaluate(() => window.finishVaultStatus());
  await expect(
    page.getByRole("region", { name: "Kết quả lệnh mẫu" }),
  ).toBeVisible();
  await expect(invoke).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(simulateError).toBeFocused();
});

test("shows the catalog error in a dialog and returns focus", async ({
  page,
}) => {
  await page.addInitScript(() => {
    window.__TAURI_INTERNALS__ = {
      invoke: () =>
        Promise.reject({
          code: "vault.not_found",
          retry: false,
          detail: "Diagnostic detail",
          fields: null,
        }),
    };
  });
  await page.goto("/#/vault-status");
  const trigger = page.getByRole("button", { name: "Thử lỗi kho" });
  await trigger.press("Enter");
  const dialog = page.getByRole("dialog", { name: "Lệnh thất bại" });
  await expect(dialog).toHaveAccessibleDescription(
    "Không tìm thấy thư mục kho. Có thể thư mục đã bị dời hoặc đổi tên.",
  );
  await expect(dialog).not.toContainText("Diagnostic detail");
  await expect(dialog.getByRole("button", { name: "Đóng" })).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();
  await expect(trigger).toBeFocused();
});

test("waits for dialog close before reopening on Enter", async ({ page }) => {
  await page.addInitScript(() => {
    window.vaultStatusCalls = 0;
    window.__TAURI_INTERNALS__ = {
      invoke: () => {
        window.vaultStatusCalls += 1;
        return Promise.reject({
          code: "vault.not_found",
          retry: false,
          detail: null,
          fields: null,
        });
      },
    };
  });
  await page.goto("/#/vault-status");
  const trigger = page.getByRole("button", { name: "Thử lỗi kho" });
  const dialog = page.getByRole("dialog", { name: "Lệnh thất bại" });
  await trigger.press("Enter");
  await expect(dialog).toBeVisible();

  // Giữ sự kiện close để tái hiện Enter đến sau khi hộp thoại đã ẩn
  // nhưng trước khi mã dọn trạng thái của lượt đó chạy.
  await page.locator("dialog").evaluate((element) => {
    element.addEventListener(
      "close",
      (event) => {
        event.stopImmediatePropagation();
        window.finishDialogClose = () =>
          element.dispatchEvent(new Event("close"));
      },
      { capture: true, once: true },
    );
  });
  await page.keyboard.press("Escape");
  await page.keyboard.press("Enter");
  await expect
    .poll(() => page.evaluate(() => window.finishDialogClose !== undefined))
    .toBe(true);
  await page.evaluate(() => window.finishDialogClose());

  expect(await page.evaluate(() => window.vaultStatusCalls)).toBe(1);
  await expect(page.locator("dialog[open]")).toHaveCount(0);
  await expect(trigger).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(dialog).toHaveAccessibleDescription(
    "Không tìm thấy thư mục kho. Có thể thư mục đã bị dời hoặc đổi tên.",
  );
  const close = dialog.getByRole("button", { name: "Đóng" });
  await expect(close).toBeFocused();
  expect(await page.evaluate(() => window.vaultStatusCalls)).toBe(2);
  await page.keyboard.press("Enter");
  await expect(page.locator("dialog[open]")).toHaveCount(0);
  await expect(trigger).toBeFocused();
});

test("shows input.invalid inline without taking focus", async ({ page }) => {
  await page.addInitScript(() => {
    window.__TAURI_INTERNALS__ = {
      invoke: () =>
        Promise.reject({
          code: "input.invalid",
          retry: false,
          detail: null,
          fields: [{ field: "path", reason_key: "required" }],
        }),
    };
  });
  await page.goto("/#/vault-status");
  const trigger = page.getByRole("button", { name: "Gọi lệnh mẫu" });
  await trigger.press("Enter");

  await expect(page.getByRole("alert")).toHaveText(
    "Có thông tin chưa hợp lệ. Xem lại các trường được đánh dấu.",
  );
  await expect(page.locator("dialog[open]")).toHaveCount(0);
  await expect(trigger).toBeFocused();
});
