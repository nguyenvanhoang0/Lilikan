// nhóm: chinh, app
import { expect, test } from "@playwright/test";

// Nghiệm thu P-C10: màn Chưa mở kho do Hủy làm mất mốc của lần khởi động.
for (const cancelFirst of [true, false]) {
  test(`P-C10 Library readiness after ${cancelFirst ? "cancelling and reopening a vault" : "opening a vault directly"}`, async ({
    page,
  }) => {
    await page.addInitScript((cancelFirst) => {
      const observed = { openResults: [], shelfReads: 0, readyMarks: [] };
      window.startupVaultIpc = observed;
      window.ideaScopeReads = [];
      window.isTauri = true;
      window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener() {} };
      window.__TAURI_INTERNALS__ = {
        metadata: { currentWindow: { label: "main" } },
        transformCallback: () => 1,
        async invoke(command, args) {
          switch (command) {
            case "plugin:event|unlisten":
              return;
            case "plugin:event|listen":
              return 1;
            case "vault_open":
              if (cancelFirst && observed.openResults.length === 0) {
                observed.openResults.push("cancelled");
                return { status: "cancelled" };
              }
              observed.openResults.push("opened");
              return {
                status: "opened",
                vault_id: "a08ce3ec-3b6a-44ca-991d-7fe89e3affd2",
                format_version: 1,
                unknown_capabilities: [],
                vault_status: {
                  folder_exists: true,
                  vault_folder: "/vault",
                  folder_state: "ok",
                  folder_error: null,
                  read_only: false,
                  last_backup_utc_ms: null,
                },
              };
            case "vault_folder_pick":
              return "/vault";
            case "vault_last_get":
              return { last_opened: null, last_attempt: null };
            case "ed_resume_get":
              return {
                point: null,
                reason: null,
                recent: [],
                resume_relocated: false,
                point_source: null,
              };
            case "idea_list":
              return {
                items: [],
                next: null,
                total: 0,
                tag_names: [],
                library_id: null,
              };
            case "lib_shelf_list":
              // Bộ lọc Truyện của Ý tưởng đọc theo tên, độc lập với lần mở Kệ.
              if (args.req.sort === "title_asc") {
                window.ideaScopeReads.push(args.req.offset);
                return { stories: [], total_stories: 0, library_id: null };
              }
              observed.shelfReads += 1;
              return { stories: [], total_stories: 0 };
            case "cfg_diag_mark":
              if (args.req.observation.kind === "ready") {
                observed.readyMarks.push(args.req.observation.mark);
              }
              return { accepted: true };
            default:
              throw new Error(`Unexpected startup IPC command: ${command}`);
          }
        },
      };
    }, cancelFirst);

    await page.goto("/");
    if (cancelFirst) {
      await expect(
        page.getByRole("heading", { name: "Chưa mở kho nào" }),
      ).toBeVisible();
      expect(await page.evaluate(() => window.startupVaultIpc)).toEqual({
        openResults: ["cancelled"],
        shelfReads: 0,
        readyMarks: ["first_window"],
      });
      await page.getByRole("button", { name: "Mở kho…", exact: true }).click();
    }

    const library = page.getByRole("region", { name: "Thư viện" });
    await expect(
      library.getByRole("button", { name: "+ Tạo Truyện", exact: true }),
    ).toBeEnabled();
    const observed = await page.evaluate(
      () =>
        new Promise((resolve) =>
          requestAnimationFrame(() => resolve(window.startupVaultIpc)),
        ),
    );
    // Tab Wiki đứng trước nên phải chọn Ý tưởng thì màn đó mới đọc.
    await library.getByRole("tab", { name: /^Ý tưởng/ }).click();
    await expect
      .poll(() => page.evaluate(() => window.ideaScopeReads))
      .toEqual([0]);
    expect(observed).toEqual({
      openResults: cancelFirst ? ["cancelled", "opened"] : ["opened"],
      shelfReads: 1,
      readyMarks: cancelFirst
        ? ["first_window"]
        : ["first_window", "library_ready"],
    });
  });
}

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
