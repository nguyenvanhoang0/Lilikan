// nhóm: app
import { expect, test } from "@playwright/test";
import { clipboardText } from "./support/clipboard.js";
import { pageTop, pageWidth } from "./support/page-scroll.js";

const recent = "D:\\Viết\\Kho gần nhất";
const attempted = "E:\\Đĩa viết\\Kho vừa chọn";
const opened = (exists) => ({
  status: "opened",
  vault_status: {
    folder_exists: exists,
    folder_state: exists ? "ok" : "missing",
  },
});
const cancelled = { status: "cancelled" };
const folder = (vault_folder, folder_exists = true) => ({
  vault_folder,
  folder_exists,
});
const error = (code, retry) => ({ code, retry, detail: null, fields: null });
const button = (page, name) => page.getByRole("button", { name, exact: true });
// Tab Wiki đứng trước nên phải chọn Ý tưởng thì màn đó mới đọc bộ lọc Truyện.
const openIdeas = (page) => page.getByRole("tab", { name: /^Ý tưởng/ }).click();

async function start(
  page,
  results,
  lastOpened = folder(recent),
  lastAttempt = folder(attempted),
  picked = null,
  {
    holdPicker = false,
    revealRace = false,
    holdIncident = false,
    lookupError = null,
    pickerErrors = [],
    resumePoint = null,
    // Sổ không ghi lượt mở vừa lỗi.
    staleAttempt = false,
    // Kết quả của từng lượt phục hồi: lỗi, hoặc thư mục kho mới (P-E71).
    restores = [],
  } = {},
) {
  await page.addInitScript(
    ({
      results,
      lastOpened,
      lastAttempt,
      picked,
      holdPicker,
      revealRace,
      holdIncident,
      lookupError,
      pickerErrors,
      resumePoint,
      staleAttempt,
      restores,
    }) => {
      window.vaultRequests = [];
      window.restoreRequests = [];
      window.settingRequests = [];
      window.folderRequests = [];
      window.libraryFolders = [];
      window.ideaScopeReads = [];
      window.resumeReads = 0;
      const incident = { reloaded: 0, previous_outcome: "clean" };
      let mostRecentAttempt = lastAttempt;
      let workspaceFolder = null;
      // Lõi luôn trả thư mục của kho vừa mở; thiếu trường này thì dải tab của Thư viện không dựng được.
      const withFolder = (result) =>
        result.status === "opened"
          ? {
              ...result,
              vault_status: {
                ...result.vault_status,
                vault_folder: mostRecentAttempt?.vault_folder ?? null,
              },
            }
          : result;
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
            case "vault_open": {
              const index = window.vaultRequests.push(args.req) - 1;
              if (
                revealRace &&
                args.req.vault_folder === lastAttempt.vault_folder
              ) {
                return new Promise((_, reject) => {
                  window.rejectVaultRetry = () => reject(results[0]);
                });
              }
              if (revealRace && args.req.vault_folder === picked) {
                mostRecentAttempt = {
                  vault_folder: picked,
                  folder_exists: true,
                };
                return withFolder(results[1]);
              }
              const result = results[index];
              if (!result) throw new Error("Unexpected vault open");
              if (result.status === "unknown") return result;
              if (args.req.vault_folder !== null && !staleAttempt) {
                mostRecentAttempt = {
                  vault_folder: args.req.vault_folder,
                  folder_exists:
                    result.status === "opened"
                      ? result.vault_status.folder_exists
                      : result.code !== "vault.not_found",
                };
              }
              if (result.code) throw result;
              if (result.status === "opened") {
                workspaceFolder = mostRecentAttempt?.vault_folder ?? null;
              }
              return withFolder(result);
            }
            case "vault_folder_pick":
              window.folderRequests.push("pick");
              if (pickerErrors.length > 0) throw pickerErrors.shift();
              if (holdPicker) {
                return new Promise((resolve) => {
                  window.finishVaultPicker = () => resolve(picked);
                });
              }
              return Array.isArray(picked) ? (picked.shift() ?? null) : picked;
            case "vault_backup_restore":
              window.restoreRequests.push(args.req);
              return { status: "accepted", job_id: args.req.op_id };
            case "vault_job_status": {
              const result = restores[window.restoreRequests.length - 1];
              return {
                phase: result.code ? "failed" : "done",
                item_count: 0,
                receipt: result.code ? null : result,
                error: result.code ? result : null,
              };
            }
            case "vault_folder_show":
              window.folderRequests.push(args.req);
              return null;
            case "vault_last_get":
              if (lookupError !== null) throw lookupError;
              return {
                last_opened: lastOpened,
                last_attempt: mostRecentAttempt,
              };
            case "cfg_local_set":
              window.settingRequests.push(args.req);
              return { value: args.req.value };
            case "vault_backup_list":
              // Cầu thật kiểm nơi vừa chọn bằng lượt liệt kê trước khi ghi.
              if (args.req.destination === null)
                throw new Error(`Unexpected IPC command: ${command}`);
              return {
                generations: [],
                unreadable: [],
                coverage: null,
                failure: null,
              };
            case "cfg_diag_mark":
              return { accepted: true };
            case "cfg_diag_report_get":
              return {
                failures: [
                  {
                    kind: "restore_failed",
                    code: "io.unreadable",
                    duration_ms: 2_000,
                    recorded_utc_ms: new Date(2026, 11, 31, 8, 0).getTime(),
                  },
                ],
              };
            case "vault_app_info_get":
              return {
                version: "0.1.0",
                commit: "a1b2c3d4e5f60718293a4b5c6d7e8f9012345678",
              };
            case "cfg_incident_get":
              if (holdIncident) {
                return new Promise((resolve) => {
                  window.finishIncidentRead = () => resolve(incident);
                });
              }
              return incident;
            case "ed_resume_get":
              window.resumeReads += 1;
              return { point: resumePoint };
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
                window.ideaScopeReads.push(workspaceFolder);
                return { stories: [], total_stories: 0, library_id: null };
              }
              window.libraryFolders.push(workspaceFolder);
              return { stories: [], total_stories: 0 };
            default:
              throw new Error(`Unexpected IPC command: ${command}`);
          }
        },
      };
    },
    {
      results,
      lastOpened,
      lastAttempt,
      picked,
      holdPicker,
      revealRace,
      holdIncident,
      lookupError,
      pickerErrors,
      resumePoint,
      staleAttempt,
      restores,
    },
  );
  await page.goto("/");
}

test("B22 4a reopens the most recent directory with a new operation", async ({
  page,
}) => {
  await start(page, [cancelled, opened(true)]);
  await expect(
    page.getByRole("heading", { name: "Chưa mở kho nào" }),
  ).toBeVisible();
  await expect(page.getByText(recent, { exact: true })).toBeVisible();
  await expect(button(page, "Mở kho…")).toBeFocused();
  await page.keyboard.press("Shift+Tab");
  await expect(button(page, "Tạo kho mới…")).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(button(page, "Mở kho…")).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(button(page, "Mở lại")).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(
    page.getByRole("heading", { name: "Thư viện", exact: true }),
  ).toBeVisible();
  const [startup, reopen] = await page.evaluate(() => window.vaultRequests);
  expect(startup.vault_folder).toBeNull();
  expect(reopen.vault_folder).toBe(recent);
  expect(reopen.op_id).not.toBe(startup.op_id);
});

test("B22 4a hides the latest directory when it no longer exists", async ({
  page,
}) => {
  await start(page, [cancelled], folder(recent, false));
  await expect(
    page.getByRole("heading", { name: "Chưa mở kho nào" }),
  ).toBeVisible();
  await expect(button(page, "Mở lại")).toHaveCount(0);
});

test("B22 4b retries the picker target with the original operation", async ({
  page,
}) => {
  await start(page, [error("vault.locked", true), opened(true)]);
  await expect(
    page.getByRole("heading", {
      name: "Kho đang bị một chương trình khác giữ",
    }),
  ).toBeVisible();
  await expect(page.getByText(attempted, { exact: true })).toBeVisible();
  await expect(page.getByText(recent, { exact: true })).toHaveCount(0);
  await expect(button(page, "Thử lại")).toBeFocused();
  await page.keyboard.press("Shift+Tab");
  await expect(button(page, "Mở kho khác…")).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(button(page, "Thử lại")).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(
    page.getByRole("heading", { name: "Thư viện", exact: true }),
  ).toBeVisible();
  const [startup, retry] = await page.evaluate(() => window.vaultRequests);
  expect(retry).toEqual({ op_id: startup.op_id, vault_folder: attempted });
});

test("B22 4b keeps the successful vault after a retry attempt during the picker", async ({
  page,
}) => {
  await start(
    page,
    [error("vault.locked", true), opened(true)],
    folder(recent),
    folder(attempted),
    recent,
    {
      holdPicker: true,
      revealRace: true,
    },
  );
  await button(page, "Mở kho khác…").click();
  await expect
    .poll(() => page.evaluate(() => window.folderRequests))
    .toEqual(["pick"]);
  await button(page, "Thử lại").press("Enter");
  await page.evaluate(() => window.finishVaultPicker());
  const library = page.getByRole("heading", { name: "Thư viện", exact: true });
  await expect(library).toBeVisible();
  await page.evaluate(async () => {
    window.rejectVaultRetry?.();
    await new Promise((done) =>
      requestAnimationFrame(() => requestAnimationFrame(done)),
    );
  });
  await expect(library).toBeVisible();
  const [startup, selected, ...unexpected] = await page.evaluate(
    () => window.vaultRequests,
  );
  expect(unexpected).toEqual([]);
  expect(selected.vault_folder).toBe(recent);
  expect(selected.op_id).not.toBe(startup.op_id);
});

test("B22 4b cancelling the picker restores retry for its original target", async ({
  page,
}) => {
  await start(
    page,
    [error("vault.locked", true), opened(true)],
    folder(recent),
    folder(attempted),
    null,
    { holdPicker: true },
  );
  const picker = button(page, "Mở kho khác…");
  const retry = button(page, "Thử lại");
  await picker.click();
  await expect
    .poll(() => page.evaluate(() => window.folderRequests))
    .toEqual(["pick"]);
  await expect(retry).toBeDisabled();
  await page.evaluate(() => window.finishVaultPicker());
  await expect(picker).toBeFocused();
  await expect(retry).toBeEnabled();
  await retry.click();
  await expect(
    page.getByRole("heading", { name: "Thư viện", exact: true }),
  ).toBeVisible();
  const [startup, next, ...unexpected] = await page.evaluate(
    () => window.vaultRequests,
  );
  expect(unexpected).toEqual([]);
  expect(next).toEqual({ op_id: startup.op_id, vault_folder: attempted });
});

for (const [result, title, action] of [
  [cancelled, "Chưa mở kho nào", "Mở kho…"],
  [
    error("vault.locked", true),
    "Kho đang bị một chương trình khác giữ",
    "Mở kho khác…",
  ],
  [opened(false), "Không thấy thư mục kho", "Để sau, vẫn viết"],
]) {
  test(`B22 reports a lookup failure while keeping ${title}`, async ({
    page,
  }) => {
    await start(page, [result], folder(recent), folder(attempted), null, {
      lookupError: error("io.permission", false),
    });
    await expect(
      page.getByRole("heading", { name: title, exact: true }),
    ).toBeVisible();
    await expect(page.getByRole("alert")).toContainText(
      "Chưa đọc được thông tin kho.",
    );
    await expect(button(page, action)).toBeEnabled();
    if (result.code === "vault.locked") {
      await expect(button(page, "Thử lại")).toBeDisabled();
    }
  });
}

for (const result of [error("vault.not_found", false), opened(false)]) {
  test(`B22 4c identifies the attempted directory after ${result.code ?? result.status}`, async ({
    page,
  }) => {
    await start(
      page,
      [result],
      folder(recent),
      folder(attempted, false),
      null,
      {
        holdIncident: result.status === "opened",
      },
    );
    await expect(
      page.getByRole("heading", { name: "Không thấy thư mục kho" }),
    ).toBeVisible();
    await expect(page.getByText(attempted, { exact: true })).toBeVisible();
    await expect(page.getByText(recent, { exact: true })).toHaveCount(0);
    if (result.status === "opened") {
      await expect(button(page, "Chỉ chỗ mới…")).toBeFocused();
      await button(page, "Để sau, vẫn viết").focus();
      await page.keyboard.press("Enter");
      await page.keyboard.press("Enter");
      await page.evaluate(() => window.finishIncidentRead());
      await expect(
        page.getByRole("heading", { name: "Thư viện", exact: true }),
      ).toBeVisible();
      // Một lượt lúc khởi động, một lượt của thẻ Viết tiếp ở Thư viện (P-E26).
      await expect.poll(() => page.evaluate(() => window.resumeReads)).toBe(2);
    }
  });
}

for (const [name, result] of [
  ["empty", cancelled],
  ["locked", error("vault.locked", true)],
  ["missing", opened(false)],
]) {
  for (const width of [1000, 360]) {
    test(
      `B22 A19 geometry for ${name} at ${width} px`,
      { tag: width === 360 ? [] : "@lap" },
      async ({ page }, info) => {
        await page.setViewportSize({ width, height: 600 });
        await start(
          page,
          [result],
          folder(recent),
          folder(attempted, name === "locked"),
        );
        const rail = page.getByRole("navigation");
        const screen = page.getByRole("main");
        const badge = screen.locator("[data-vault-badge]");
        const actions = screen.locator("[data-vault-actions]");
        await expect(badge).toBeVisible();
        const [nav, content, mark, buttons] = await Promise.all(
          [rail, screen, badge, actions].map((item) => item.boundingBox()),
        );
        expect(nav).toMatchObject({ x: 0, y: 36, width: 52 });
        await expect(rail.getByRole("button")).toHaveCount(2);
        const [settings, help] = await rail.getByRole("button").all();
        await expect(settings).toHaveAccessibleName("Cài đặt");
        await expect(help).toHaveAccessibleName("Trợ giúp");
        for (const item of [settings, help]) {
          expect(await item.boundingBox()).toMatchObject({
            width: 40,
            height: 40,
          });
        }
        const heading = await screen.getByRole("heading").boundingBox();
        expect(heading.x).toBe(mark.x);
        expect(heading.y).toBeGreaterThanOrEqual(mark.y + mark.height);
        for (const item of await actions.getByRole("button").all()) {
          expect((await item.boundingBox()).height).toBe(32);
        }
        expect(content.x).toBe(nav.x + nav.width);
        expect(mark).toMatchObject({
          x: content.x + 32,
          width: 40,
          height: 40,
        });
        expect(buttons.x).toBe(mark.x);
        expect(buttons.y).toBeGreaterThan(mark.y + mark.height);
        expect(buttons.x + buttons.width).toBeLessThanOrEqual(width - 32);
        expect(await pageWidth(page)).toBe(width);
        const path = info.outputPath(`vault-${name}-${width}.png`);
        await page.screenshot({ path });
        await info.attach(`${name}-${width}`, {
          path,
          contentType: "image/png",
        });
      },
    );
  }
}

test("B22 a long Vietnamese directory wraps in the narrow 4b screen", async ({
  page,
}) => {
  await page.setViewportSize({ width: 360, height: 600 });
  // MHT-07: đường dẫn dài, nhưng từng tên thư mục vẫn nằm trong cận của NTFS.
  const names = Array.from({ length: 6 }, (_, index) =>
    `${index + 1} - ${"Thư mục viết truyện ".repeat(10)}`.padEnd(207, "ấ"),
  );
  const longPath = `E:\\${names.join("\\")}`;
  await start(
    page,
    [error("vault.locked", true)],
    folder(recent),
    folder(longPath),
  );
  const path = page.getByText(longPath, { exact: true });
  await expect(path).toBeVisible();
  await expect(button(page, "Thử lại")).toBeFocused();
  expect(await pageTop(page)).toBeGreaterThan(0);
  for (const label of ["Cài đặt", "Trợ giúp"]) {
    await expect(button(page, label)).toBeInViewport({ ratio: 1 });
  }
  const rect = await path.boundingBox();
  expect(rect.x + rect.width).toBeLessThanOrEqual(360 - 32);
  expect(await pageWidth(page)).toBe(360);
});

for (const [label, first] of [
  ["Tạo kho mới…", cancelled],
  ["Mở kho…", cancelled],
  ["Mở kho khác…", error("vault.locked", true)],
]) {
  test(`B22 ${label} picks a directory before the next vault open`, async ({
    page,
  }) => {
    await start(
      page,
      [first, opened(true)],
      folder(recent),
      folder(attempted),
      attempted,
    );
    await button(page, label).click();
    await expect(
      page.getByRole("heading", { name: "Thư viện", exact: true }),
    ).toBeVisible();
    const [startup, selected] = await page.evaluate(() => window.vaultRequests);
    expect(selected.vault_folder).toBe(attempted);
    expect(selected.op_id).not.toBe(startup.op_id);
    expect(await page.evaluate(() => window.folderRequests)).toEqual(["pick"]);
  });
}

for (const [result, parent, label] of [
  [error("vault.locked", true), false, "Mở thư mục kho"],
  [opened(false), true, "Mở nơi từng đặt kho"],
  [error("vault.not_found", false), true, "Mở nơi từng đặt kho"],
]) {
  test(`B22 ${result.code ?? result.status} opens an Explorer directory for the attempted vault`, async ({
    page,
  }) => {
    await start(page, [result], folder(recent), folder(attempted));
    const primary =
      result.status === "opened"
        ? "Chỉ chỗ mới…"
        : result.code === "vault.not_found"
          ? "Mở kho khác…"
          : "Thử lại";
    await expect(button(page, primary)).toBeFocused();
    await page.keyboard.press("Tab");
    if (result.status === "opened") {
      await expect(
        button(page, "Dựng lại bộ tệp từ bản làm việc…"),
      ).toBeFocused();
      await page.keyboard.press("Tab");
    }
    await expect(button(page, label)).toBeFocused();
    await page.keyboard.press("Enter");
    await expect
      .poll(() => page.evaluate(() => window.folderRequests))
      .toEqual([{ vault_folder: attempted, parent }]);
  });
}

const missing = error("vault.not_found", false);
const other = "F:\\Viết\\Kho khác";
const savedResume = {
  target: { context_id: "context-b", doc_id: "doc-b" },
  version_id: "version-b",
  revision_id: "revision-b",
  caret: null,
  scroll_ratio: null,
};
const missingHeading = (page) =>
  page.getByRole("heading", { name: "Không thấy thư mục kho" });
const libraryHeading = (page) =>
  page.getByRole("heading", { name: "Thư viện", exact: true });

test("B36 4c after selecting a missing vault focuses Open another vault", async ({
  page,
}) => {
  await start(
    page,
    [cancelled, missing],
    folder(recent),
    folder(attempted, false),
    attempted,
  );
  await button(page, "Mở kho…").click();
  await expect(missingHeading(page)).toBeVisible();
  await expect(page.getByText(attempted, { exact: true })).toBeVisible();
  await expect(button(page, "Để sau, vẫn viết")).toBeDisabled();
  const pick = button(page, "Mở kho khác…");
  await expect(pick).toBeFocused();
  await expect(pick).toHaveClass(/\bprimary\b/);
  await page.keyboard.press("Tab");
  await expect(button(page, "Mở nơi từng đặt kho")).toBeFocused();
  await page.keyboard.press("Enter");
  await expect
    .poll(() => page.evaluate(() => window.folderRequests))
    .toEqual(["pick", { vault_folder: attempted, parent: true }]);
});

test("B36 4c cancellation preserves the attempted vault and restores focus", async ({
  page,
}) => {
  await start(page, [missing], folder(recent), folder(attempted, false), null, {
    holdPicker: true,
  });
  const pick = button(page, "Mở kho khác…");
  await pick.press("Enter");
  await expect(pick).toHaveAttribute("aria-busy", "true");
  await page.keyboard.press("Tab");
  await expect(button(page, "Mở nơi từng đặt kho")).toBeFocused();
  await page.evaluate(() => window.finishVaultPicker());
  await expect(pick).toBeFocused();
  await expect(pick).toBeEnabled();
  await expect(missingHeading(page)).toBeVisible();
  await expect(page.getByText(attempted, { exact: true })).toBeVisible();
  expect(await page.evaluate(() => window.vaultRequests)).toHaveLength(1);
  await button(page, "Mở nơi từng đặt kho").click();
  await expect
    .poll(() => page.evaluate(() => window.folderRequests))
    .toEqual(["pick", { vault_folder: attempted, parent: true }]);
});

test("B36 4c owns the open attempt while the picker is pending", async ({
  page,
}) => {
  await start(
    page,
    [missing, opened(true)],
    folder(recent),
    folder(attempted, false),
    other,
    { holdPicker: true, resumePoint: savedResume },
  );
  const pick = button(page, "Mở kho khác…");
  const showParent = button(page, "Mở nơi từng đặt kho");
  await pick.press("Enter");
  await expect(pick).toHaveAttribute("aria-busy", "true");
  await expect(showParent).toBeDisabled();
  await showParent.press("Enter");
  await pick.press("Enter");
  expect(await page.evaluate(() => window.folderRequests)).toEqual(["pick"]);
  expect(await page.evaluate(() => window.vaultRequests)).toHaveLength(1);
  await page.evaluate(() => window.finishVaultPicker());
  await expect(libraryHeading(page)).toBeVisible();
  await expect
    .poll(() => page.evaluate(() => window.libraryFolders))
    .toEqual([other]);
  await openIdeas(page);
  await expect
    .poll(() => page.evaluate(() => window.ideaScopeReads))
    .toEqual([other]);
  const requests = await page.evaluate(() => window.vaultRequests);
  expect(requests).toHaveLength(2);
  expect(requests[1].vault_folder).toBe(other);
  expect(requests[1].op_id).not.toBe(requests[0].op_id);
  // Chỉ thẻ Viết tiếp đọc điểm (P-E26): đổi kho thì ở lại Thư viện, không tự vào Soạn thảo.
  await expect.poll(() => page.evaluate(() => window.resumeReads)).toBe(1);
  await expect(libraryHeading(page)).toBeVisible();
});

for (const [result, heading] of [
  [error("vault.locked", true), "Kho đang bị một chương trình khác giữ"],
  [missing, "Không thấy thư mục kho"],
]) {
  test(`B36 4c points to the selected vault after ${result.code}`, async ({
    page,
  }) => {
    await start(
      page,
      [missing, result, opened(true)],
      folder(recent),
      folder(attempted, false),
      other,
      { resumePoint: savedResume },
    );
    await button(page, "Mở kho khác…").click();
    await expect(page.getByRole("heading", { name: heading })).toBeVisible();
    await expect(page.getByText(other, { exact: true })).toBeVisible();
    await expect(page.getByText(attempted, { exact: true })).toHaveCount(0);
    const requests = await page.evaluate(() => window.vaultRequests);
    expect(requests).toHaveLength(2);
    expect(requests[1].vault_folder).toBe(other);
    expect(requests[1].op_id).not.toBe(requests[0].op_id);
    if (result.code === "vault.locked") {
      await button(page, "Thử lại").click();
      await expect(libraryHeading(page)).toBeVisible();
      expect(await page.evaluate(() => window.vaultRequests)).toEqual([
        ...requests,
        requests[1],
      ]);
    } else {
      await button(page, "Mở nơi từng đặt kho").click();
      await expect
        .poll(() => page.evaluate(() => window.folderRequests))
        .toEqual(["pick", { vault_folder: other, parent: true }]);
    }
  });
}

test("B36 retries a generic open failure for the selected vault", async ({
  page,
}) => {
  await start(
    page,
    [missing, error("io.unreadable", false), opened(true)],
    folder(recent),
    folder(attempted, false),
    other,
    { resumePoint: savedResume },
  );
  await button(page, "Mở kho khác…").click();
  await expect(page.getByRole("alert")).toBeVisible();
  await button(page, "Thử lại").click();
  await expect(libraryHeading(page)).toBeVisible();
  const [startup, selected, retry] = await page.evaluate(
    () => window.vaultRequests,
  );
  expect(selected.vault_folder).toBe(other);
  expect(selected.op_id).not.toBe(startup.op_id);
  expect(retry).toEqual(selected);
});

test("B36 4c keeps writing in the open workspace (regression)", async ({
  page,
}) => {
  await start(page, [opened(false)], folder(recent), folder(attempted, false));
  await expect(missingHeading(page)).toBeVisible();
  await expect(button(page, "Chỉ chỗ mới…")).toBeFocused();
  await button(page, "Để sau, vẫn viết").focus();
  await page.keyboard.press("Enter");
  await expect(libraryHeading(page)).toBeVisible();
  await expect
    .poll(() => page.evaluate(() => window.libraryFolders))
    .toEqual([attempted]);
  await openIdeas(page);
  await expect
    .poll(() => page.evaluate(() => window.ideaScopeReads))
    .toEqual([attempted]);
  expect(await page.evaluate(() => window.vaultRequests)).toHaveLength(1);
});

// Phiếu P-E76, ca 4: nút Thử lại ở 4c gửi lại cùng op_id và giữ nơi đến; ca 3: 4c hiện đúng một lần.
test("P-E76 4c retries with the original operation and lands on the resume point", async ({
  page,
}) => {
  await start(
    page,
    [opened(false), opened(false), opened(true)],
    folder(attempted, false),
    folder(attempted, false),
  );
  const retry = button(page, "Thử lại");
  await expect(button(page, "Chỉ chỗ mới…")).toBeFocused();
  await page.keyboard.press("Shift+Tab");
  await expect(retry).toBeFocused();
  // Ổ vẫn vắng thì ở lại 4c, đường dẫn không đổi.
  await page.keyboard.press("Enter");
  await expect
    .poll(() => page.evaluate(() => window.vaultRequests.length))
    .toBe(2);
  await expect(missingHeading(page)).toBeVisible();
  await expect(page.getByText(attempted, { exact: true })).toBeVisible();
  expect(await page.evaluate(() => window.resumeReads)).toBe(0);

  await retry.click();
  await expect(libraryHeading(page)).toBeVisible();
  await expect(missingHeading(page)).toHaveCount(0);
  const [startup, ...retries] = await page.evaluate(() => window.vaultRequests);
  expect(startup.vault_folder).toBeNull();
  const again = { op_id: startup.op_id, vault_folder: attempted };
  expect(retries).toEqual([again, again]);
  // Một lượt khởi động đọc điểm Viết tiếp, một lượt của thẻ ở Thư viện (P-E26).
  await expect.poll(() => page.evaluate(() => window.resumeReads)).toBe(2);
});

test("P-E76 4c offers retry only when the workspace is open", async ({
  page,
}) => {
  await start(page, [missing], folder(recent), folder(attempted, false));
  await expect(missingHeading(page)).toBeVisible();
  await expect(button(page, "Thử lại")).toHaveCount(0);
});

test("P-E76 4c shows once per launch while the folder stays away", async ({
  page,
}) => {
  await start(
    page,
    [opened(false)],
    folder(attempted, false),
    folder(attempted, false),
  );
  for (let launch = 0; launch < 2; launch += 1) {
    await button(page, "Để sau, vẫn viết").click();
    await expect(libraryHeading(page)).toBeVisible();
    await openIdeas(page);
    await expect(missingHeading(page)).toHaveCount(0);
    expect(await page.evaluate(() => window.vaultRequests)).toHaveLength(1);
    await page.reload();
  }
  await expect(missingHeading(page)).toBeVisible();
});

// Phiếu P-E76, Quyết định TL 29/12 22:00: có hai kho, kho gần nhất vắng thư mục vẫn sang được kho kia.
test("P-E76 4c opens another vault from the secondary link", async ({
  page,
}) => {
  await start(
    page,
    [opened(false), opened(true)],
    folder(attempted, false),
    folder(attempted, false),
    other,
    { resumePoint: savedResume },
  );
  await expect(button(page, "Chỉ chỗ mới…")).toBeFocused();
  for (let i = 0; i < 3; i += 1) await page.keyboard.press("Tab");
  await expect(button(page, "Mở kho khác…")).toBeFocused();
  expect(await page.evaluate(() => window.folderRequests)).toEqual([]);
  await page.keyboard.press("Enter");
  // Chọn kho khác từ 4c thì vào Thư viện của kho đó (P-B36).
  await expect(libraryHeading(page)).toBeVisible();
  await expect
    .poll(() => page.evaluate(() => window.libraryFolders))
    .toEqual([other]);
  const [startup, chosen, ...rest] = await page.evaluate(
    () => window.vaultRequests,
  );
  expect(rest).toEqual([]);
  expect(chosen.vault_folder).toBe(other);
  expect(chosen.op_id).not.toBe(startup.op_id);
});

test("P-E76 4c keeps writing after the picker fails or is cancelled", async ({
  page,
}) => {
  await start(
    page,
    [opened(false)],
    folder(attempted, false),
    folder(attempted, false),
    null,
    { pickerErrors: [error("io.permission", false)] },
  );
  const pick = button(page, "Mở kho khác…");
  await pick.press("Enter");
  await expect(page.getByRole("alert")).toHaveCount(1);
  await expect(pick).toBeFocused();
  await pick.press("Enter");
  await expect(page.getByRole("alert")).toHaveCount(0);
  await expect(pick).toBeFocused();
  await expect(missingHeading(page)).toBeVisible();
  await expect(page.getByText(attempted, { exact: true })).toBeVisible();
  await button(page, "Để sau, vẫn viết").click();
  await expect(libraryHeading(page)).toBeVisible();
  await expect
    .poll(() => page.evaluate(() => window.libraryFolders))
    .toEqual([attempted]);
  expect(await page.evaluate(() => window.vaultRequests)).toHaveLength(1);
});

// Phiếu P-E76, ca 5: màn lỗi chung nêu đúng mã, chỉ mở hộp chọn khi tác giả bấm.
for (const [code, message] of [
  [
    "io.unreadable",
    "Không đọc được tệp này. Tệp có thể bị hỏng hoặc không phải của Lilikan.",
  ],
  [
    "vault.format_newer",
    "Gói hoặc kho này do bản Lilikan mới hơn tạo. Cập nhật Lilikan để dùng.",
  ],
]) {
  test(`P-E76 ${code} names the error and offers another vault`, async ({
    page,
  }) => {
    await start(
      page,
      [error(code, false), opened(true)],
      folder(recent),
      folder(recent),
      other,
      { holdPicker: true },
    );
    await expect(page.getByRole("alert")).toContainText(message);
    expect(await page.evaluate(() => window.folderRequests)).toEqual([]);
    const pick = button(page, "Mở kho khác…");
    const open = button(page, "Thử lại");
    await pick.click();
    await expect
      .poll(() => page.evaluate(() => window.folderRequests))
      .toEqual(["pick"]);
    await expect(open).toHaveAttribute("aria-busy", "true");
    await page.evaluate(() => window.finishVaultPicker());
    await expect(libraryHeading(page)).toBeVisible();
    const [startup, chosen] = await page.evaluate(() => window.vaultRequests);
    expect(chosen.vault_folder).toBe(other);
    expect(chosen.op_id).not.toBe(startup.op_id);
  });
}

test("P-E76 the generic failure screen reports a picker error and keeps focus", async ({
  page,
}) => {
  await start(
    page,
    [error("io.unreadable", false)],
    folder(recent),
    folder(recent),
    null,
    { pickerErrors: [error("io.permission", false)] },
  );
  const alerts = page.getByRole("alert");
  await expect(alerts).toHaveCount(1);
  const pick = button(page, "Mở kho khác…");
  await pick.press("Enter");
  await expect(alerts).toHaveCount(2);
  await expect(alerts.nth(1)).toContainText(
    "Máy không cho phép đọc hoặc ghi tệp này.",
  );
  await expect(pick).toBeFocused();
  // Lượt sau tác giả bấm Hủy: lỗi cũ của hộp chọn không còn, màn giữ nguyên.
  await pick.press("Enter");
  await expect(alerts).toHaveCount(1);
  await expect(alerts).toContainText(
    "Không đọc được tệp này. Tệp có thể bị hỏng hoặc không phải của Lilikan.",
  );
  await expect(pick).toBeFocused();
  expect(await page.evaluate(() => window.vaultRequests)).toHaveLength(1);
});

for (const width of [1000, 360]) {
  test(
    `P-E76 the generic failure actions fit at ${width} px`,
    { tag: width === 360 ? [] : "@lap" },
    async ({ page }, info) => {
      await page.setViewportSize({ width, height: 600 });
      await start(page, [error("io.unreadable", false)]);
      const [first, second, title] = await Promise.all(
        [
          button(page, "Mở kho khác…"),
          button(page, "Thử lại"),
          page.getByRole("heading", { name: "Chưa mở được kho" }),
        ].map((locator) => locator.boundingBox()),
      );
      expect(first).toMatchObject({ x: title.x, height: 32 });
      expect(second).toMatchObject({ y: first.y, height: 32 });
      expect(second.x - first.x - first.width).toBe(8);
      expect(second.x + second.width).toBeLessThanOrEqual(width - 32);
      expect(await pageWidth(page)).toBe(width);
      const path = info.outputPath(`vault-failed-${width}.png`);
      await page.screenshot({ path });
      await info.attach(`failed-${width}`, { path, contentType: "image/png" });
    },
  );
}

for (const [name, result, primary] of [
  ["closed-workspace", missing, "Mở kho khác…"],
  ["open-workspace", opened(false), "Chỉ chỗ mới…"],
]) {
  for (const width of [1000, 360]) {
    test(
      `B36 4c geometry for ${name} at ${width} px`,
      { tag: width === 360 ? [] : "@lap" },
      async ({ page }, info) => {
        await page.setViewportSize({ width, height: 600 });
        await start(page, [result], folder(recent), folder(attempted, false));
        const main = page.getByRole("main");
        const rail = page.getByRole("navigation");
        const mark = main.locator("[data-vault-badge]");
        const actions = main.locator("[data-vault-actions]");
        const action = button(page, primary);
        const link = button(page, "Mở nơi từng đặt kho");
        await expect(action).toBeFocused();
        const [nav, content, badge, heading, row, control, footer] =
          await Promise.all(
            [rail, main, mark, missingHeading(page), actions, action, link].map(
              (locator) => locator.boundingBox(),
            ),
          );
        expect(nav).toMatchObject({ x: 0, y: 36, width: 52 });
        expect(content.x).toBe(nav.x + nav.width);
        expect(badge).toMatchObject({
          x: content.x + 32,
          width: 40,
          height: 40,
        });
        expect(heading.x).toBe(badge.x);
        expect(heading.y).toBeGreaterThanOrEqual(badge.y + badge.height);
        expect(row.x).toBe(badge.x);
        expect(row.y).toBeGreaterThanOrEqual(heading.y + heading.height);
        expect(control.height).toBe(32);
        expect(control.x + control.width).toBeLessThanOrEqual(width - 32);
        if (result.status !== "opened") {
          const disabled = await button(page, "Để sau, vẫn viết").boundingBox();
          expect(disabled).toMatchObject({ x: row.x, height: 32 });
          if (control.y === disabled.y) {
            expect(control.x - disabled.x - disabled.width).toBe(8);
          } else {
            expect(width).toBe(360);
            expect(control).toMatchObject({
              x: row.x,
              y: disabled.y + disabled.height + 8,
            });
          }
        }
        expect(footer.x).toBe(row.x);
        if (result.status === "opened") {
          // Liên kết phụ «Mở kho khác…» nối cùng dòng; cửa sổ hẹp không đủ chỗ thì xuống dòng, không tràn.
          const other = await button(page, "Mở kho khác…").boundingBox();
          if (other.y === footer.y) {
            expect(other.x).toBeGreaterThan(footer.x + footer.width);
          } else {
            expect(width).toBe(360);
            expect(other.x).toBe(footer.x);
            expect(other.y).toBeGreaterThanOrEqual(footer.y + footer.height);
          }
          expect(other.x + other.width).toBeLessThanOrEqual(width - 32);
        }
        if (result.status === "opened") {
          // «Dựng lại…» đứng riêng một dòng giữa hàng nút và các liên kết phụ (P-E90).
          const rebuild = await button(
            page,
            "Dựng lại bộ tệp từ bản làm việc…",
          ).boundingBox();
          expect(rebuild.x).toBe(row.x);
          expect(rebuild.y).toBeGreaterThanOrEqual(row.y + row.height);
          expect(footer.y - rebuild.y - rebuild.height).toBe(18);
        } else {
          expect(footer.y - row.y - row.height).toBe(18);
        }
        expect(await pageWidth(page)).toBe(width);
        const path = info.outputPath(`vault-missing-${name}-${width}.png`);
        await page.screenshot({ path });
        await info.attach(`${name}-${width}`, {
          path,
          contentType: "image/png",
        });
      },
    );
  }
}

test("B36 4c keeps both navigation controls visible with a long path at 360×600", async ({
  page,
}) => {
  await page.setViewportSize({ width: 360, height: 600 });
  // Tên từng thư mục nằm trong cận NTFS dù cả đường dẫn vượt 260 đơn vị UTF-16.
  const names = Array.from({ length: 6 }, (_, index) =>
    `${index + 1} - ${"Thư mục viết truyện ".repeat(10)}`.padEnd(207, "ấ"),
  );
  const longPath = `E:\\${names.join("\\")}`;
  await start(page, [missing], folder(recent), folder(longPath, false));
  const path = page.getByText(longPath, { exact: true });
  await expect(path).toBeVisible();
  await expect(button(page, "Mở kho khác…")).toBeFocused();
  await expect(button(page, "Cài đặt")).toBeInViewport({ ratio: 1 });
  await expect(button(page, "Trợ giúp")).toBeInViewport({ ratio: 1 });
  const rect = await path.boundingBox();
  expect(rect.x + rect.width).toBeLessThanOrEqual(360 - 32);
  expect(await pageWidth(page)).toBe(360);
});

const PE14_VAULT_THEMES = [
  { name: "sys-light", theme: "sys", colorScheme: "light", soft: "#3a4a42" },
  { name: "sang", theme: "sang", colorScheme: "dark", soft: "#3a4a42" },
  { name: "giay_am", theme: "giay_am", colorScheme: "light", soft: "#3d453a" },
  { name: "nga", theme: "nga", colorScheme: "light", soft: "#3d4f43" },
  { name: "dong_co", theme: "dong_co", colorScheme: "light", soft: "#3a4a41" },
  { name: "dark", theme: "dark", colorScheme: "light", soft: "#bfcbc2" },
  { name: "sys-dark", theme: "sys", colorScheme: "dark", soft: "#bfcbc2" },
];

async function resolveVaultColor(page, value) {
  return page.evaluate((input) => {
    const probe = document.createElement("span");
    probe.style.color = input;
    document.body.append(probe);
    const computed = getComputedStyle(probe).color;
    probe.remove();
    return computed;
  }, value);
}

test("P-E14 replaces the 4a L badge with LogoMark and styles body and link across six themes", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await start(page, [cancelled], folder(recent));
  const badge = page.locator("[data-vault-badge]");
  const svg = badge.locator("svg");
  await expect(svg).toHaveAttribute("viewBox", "0 0 64 64");
  const badgeBox = await badge.boundingBox();
  const svgBox = await svg.boundingBox();
  expect([badgeBox.width, badgeBox.height]).toEqual([40, 40]);
  expect([svgBox.width, svgBox.height]).toEqual([28, 28]);

  for (const { name, theme, colorScheme, soft } of PE14_VAULT_THEMES) {
    await page.emulateMedia({ colorScheme, forcedColors: "none" });
    await page.locator("html").evaluate((root, value) => {
      root.dataset.chuDe = value;
    }, theme);
    const [
      expectedTile,
      expectedInk,
      expectedSoft,
      expectedText,
      expectedMuted,
    ] = await Promise.all([
      resolveVaultColor(page, "var(--color-logo-tile)"),
      resolveVaultColor(page, "var(--color-logo-text)"),
      resolveVaultColor(page, soft),
      resolveVaultColor(page, "var(--color-text)"),
      resolveVaultColor(page, "var(--color-text-muted)"),
    ]);
    const actual = await page.evaluate(() => {
      const badgeEl = document.querySelector("[data-vault-badge]");
      const spines = badgeEl.querySelector("svg path.spines");
      const body = document.querySelector(
        "main.vault-gate > p:not(.secondary)",
      );
      const footerEl = document.querySelector("main.vault-gate > p.secondary");
      const heading = document.querySelector("#vault-gate-title");
      const link = document.querySelector("main.vault-gate button.link");
      return {
        tileBg: getComputedStyle(badgeEl).backgroundColor,
        spineFill: getComputedStyle(spines).fill,
        bodyColor: getComputedStyle(body).color,
        footerColor: getComputedStyle(footerEl).color,
        headingColor: getComputedStyle(heading).color,
        linkWeight: getComputedStyle(link).fontWeight,
        linkDecoration: getComputedStyle(link).textDecorationLine,
      };
    });
    expect(actual.tileBg, `${name} badge tile`).toBe(expectedTile);
    expect(actual.spineFill, `${name} logo ink`).toBe(expectedInk);
    expect(actual.bodyColor, `${name} body color`).toBe(expectedSoft);
    expect(actual.footerColor, `${name} footer color`).toBe(expectedMuted);
    expect(actual.headingColor, `${name} heading color`).toBe(expectedText);
    expect(actual.linkWeight, `${name} link weight`).toBe("600");
    expect(actual.linkDecoration, `${name} link underline`).toContain(
      "underline",
    );
  }

  await page.emulateMedia({ forcedColors: "active", colorScheme: "light" });
  const forced = await svg.evaluate((node) => ({
    spines: getComputedStyle(node.querySelector("path.spines")).fill,
    dots: getComputedStyle(node.querySelector("path.dots")).fill,
  }));
  expect(forced.dots).toBe(forced.spines);
});

for (const [name, result, hasLink] of [
  ["locked", error("vault.locked", true), true],
  ["missing", opened(false), false],
]) {
  test(`P-E14 keeps error badge and styles body text and link on 4b/4c (${name})`, async ({
    page,
  }) => {
    await page.setViewportSize({ width: 1440, height: 900 });
    await start(
      page,
      [result],
      folder(recent),
      folder(attempted, name === "locked"),
    );
    await page.emulateMedia({ colorScheme: "light", forcedColors: "none" });
    await page.locator("html").evaluate((root) => {
      root.dataset.chuDe = "sang";
    });
    const badge = page.locator("[data-vault-badge]");
    await expect(badge).toHaveText("!");
    await expect(badge.locator("svg")).toHaveCount(0);

    const [expectedSoft, expectedMuted] = await Promise.all([
      resolveVaultColor(page, "#3a4a42"),
      resolveVaultColor(page, "var(--color-text-muted)"),
    ]);
    const actual = await page.evaluate(() => {
      const body = document.querySelector(
        "main.vault-gate > p:not(.secondary)",
      );
      const sub = document.querySelector("main.vault-gate > p.secondary");
      const link = document.querySelector("main.vault-gate button.link");
      return {
        bodyColor: getComputedStyle(body).color,
        subColor: getComputedStyle(sub).color,
        linkWeight: link ? getComputedStyle(link).fontWeight : null,
        linkDecoration: link ? getComputedStyle(link).textDecorationLine : null,
      };
    });
    expect(actual.bodyColor).toBe(expectedSoft);
    expect(actual.subColor).toBe(expectedMuted);
    if (hasLink) {
      expect(actual.linkWeight).toBe("600");
      expect(actual.linkDecoration).toContain("underline");
    }
  });
}

// P-E71: thư mục chưa có trong sổ kho của máy.
const copied = "E:\\Viết\\Kho chép sang";
const generation = (id, story_count = 7) => ({
  id,
  directory: `${copied}\\backup\\${id}`,
  commit_seq: 412,
  journal: { status: "present", through_utc_ms: Date.UTC(2026, 11, 12, 4, 44) },
  published_utc_ms: Date.UTC(2026, 11, 12, 4, 44),
  story_count,
});
const unknown = (backup) => ({
  status: "unknown",
  vault_folder: copied,
  backup,
});
const foundLibrary = (extra = {}) =>
  unknown({
    kind: "library",
    generations: [generation("moi"), generation("cu")],
    newer_unreadable: false,
    other_vaults: false,
    registered_folder: null,
    ...extra,
  });
const nothing = unknown({ kind: "none" });
const closedHeading = (page) =>
  page.getByRole("heading", { name: "Chưa mở kho nào" });
const asked = (page, name) => page.getByRole("dialog", { name, exact: true });
const FOUND = "Thư mục này có bản sao lưu Lilikan";
const CREATE_HERE = "Tạo kho mới ở đây?";
const vaultCalls = (page) => page.evaluate(() => window.vaultRequests);

async function restoreFrom(page) {
  await button(asked(page, FOUND), "Phục hồi từ bản này…").click();
  const dialog = page.getByRole("dialog");
  await button(dialog, "Tiếp").click();
  await expect(dialog).toContainText("Đặt kho mới trong");
  await button(dialog, "Phục hồi").click();
}

test("P-E71 a copied vault folder is named, restored and opened (1)", async ({
  page,
}) => {
  await start(
    page,
    [cancelled, foundLibrary(), opened(true)],
    null,
    null,
    copied,
    { restores: [{ vault_folder: other }] },
  );
  await button(page, "Mở kho…").click();
  const dialog = asked(page, FOUND);
  await expect(dialog).toContainText(copied);
  await expect(dialog).toContainText(/7 Truyện, sao lưu lúc .*12\/12\/2026/);
  await expect(button(dialog, "Vẫn tạo kho mới")).toHaveCount(0);
  await restoreFrom(page);
  await expect(asked(page, "Đã phục hồi")).toBeVisible();
  // Hộp báo kết quả: Enter là đi tiếp (phiếu P-F42, hàng 6f).
  await expect(button(page, "Mở kho mới")).toBeFocused();
  await button(page, "Mở kho mới").click();
  await expect(libraryHeading(page)).toBeVisible();
  const [restore] = await page.evaluate(() => window.restoreRequests);
  expect(restore.package_directory).toBe(generation("moi").directory);
  // Thư mục kho mới do tác giả chọn, không mặc định là thư mục có bản sao lưu.
  expect(restore.vault_folder).toMatch(
    /^E:\\Viết\\Kho chép sang\\Kho phục hồi [\d-]+ \d\d-\d\d$/,
  );
  const requests = await vaultCalls(page);
  expect(requests).toHaveLength(3);
  expect(requests[2].vault_folder).toBe(other);
  expect(requests.some((req) => req.create_new)).toBe(false);
});

for (const [name, results, lastOpened, trigger, title] of [
  ["4a", [cancelled], folder(recent), "Mở kho…", closedHeading],
  [
    "4b",
    [error("vault.locked", true)],
    folder(recent),
    "Mở kho khác…",
    (page) =>
      page.getByRole("heading", {
        name: "Kho đang bị một chương trình khác giữ",
      }),
  ],
  ["4c", [missing], folder(recent), "Mở kho khác…", missingHeading],
  [
    "4c with an open workspace",
    [opened(false)],
    folder(recent),
    "Mở kho khác…",
    missingHeading,
  ],
  [
    "the general error screen",
    [error("io.unreadable", false)],
    folder(recent),
    "Mở kho khác…",
    (page) =>
      page.getByRole("heading", { name: "Chưa mở được kho", exact: true }),
  ],
]) {
  test(`P-E71 asks before creating and cancels back to ${name} (2)`, async ({
    page,
  }) => {
    await start(
      page,
      [...results, nothing, opened(true)],
      lastOpened,
      folder(attempted, !name.startsWith("4c")),
      copied,
    );
    await expect(title(page)).toBeVisible();
    const before = await page.locator("main").innerText();
    await button(page, trigger).click();
    const dialog = asked(page, CREATE_HERE);
    await expect(dialog).toBeVisible();
    await expect(button(dialog, "Tạo kho mới")).toBeFocused();
    expect(await vaultCalls(page)).toHaveLength(2);
    await page.keyboard.press("Escape");
    await expect(dialog).toHaveCount(0);
    await expect(title(page)).toBeVisible();
    expect(await page.locator("main").innerText()).toBe(before);
    // Hủy thì về đúng nút đã bấm (phiếu P-F42, hàng 6f).
    await expect(button(page, trigger)).toBeFocused();
    if (name === "4c with an open workspace") {
      await button(page, "Để sau, vẫn viết").click();
      await expect(libraryHeading(page)).toBeVisible();
      expect(await vaultCalls(page)).toHaveLength(2);
    }
    if (name === "4b") {
      // «Thử lại» vẫn là kho đang bị giữ, cùng `op_id`, không phải thư mục vừa hỏi.
      await button(page, "Thử lại").click();
      await expect(libraryHeading(page)).toBeVisible();
      const [startup, , retry] = await vaultCalls(page);
      expect(retry).toEqual({ op_id: startup.op_id, vault_folder: attempted });
    }
  });
}

test("P-E71 agreeing to create reuses the operation (2, 8)", async ({
  page,
}) => {
  await start(
    page,
    [cancelled, nothing, error("op.timeout", true), opened(true)],
    folder(recent),
    folder(attempted),
    copied,
  );
  await button(page, "Mở kho…").click();
  await button(asked(page, CREATE_HERE), "Tạo kho mới").click();
  // Mất phản hồi: gửi lại đúng yêu cầu, kể cả lựa chọn tạo.
  await expect(page.getByRole("status")).toContainText("quá nhiều thời gian");
  await button(page, "Thử lại").click();
  await expect(libraryHeading(page)).toBeVisible();
  const [, probe, create, retry] = await vaultCalls(page);
  expect(probe.create_new).toBeUndefined();
  expect(create).toEqual({ ...probe, create_new: true });
  expect(retry).toEqual(create);
});

test("P-E71 a locked new vault retries with the choice to create (8)", async ({
  page,
}) => {
  await start(
    page,
    [cancelled, nothing, error("vault.locked", true), opened(true)],
    null,
    null,
    copied,
  );
  await button(page, "Tạo kho mới…").click();
  await button(page, "Thử lại").click();
  await expect(libraryHeading(page)).toBeVisible();
  const [, , create, retry] = await vaultCalls(page);
  expect(create.create_new).toBe(true);
  expect(retry).toEqual(create);
});

test("P-E71 Create in an empty folder opens without asking (3)", async ({
  page,
}) => {
  await start(page, [cancelled, nothing, opened(true)], null, null, copied);
  await button(page, "Tạo kho mới…").click();
  await expect(libraryHeading(page)).toBeVisible();
  await expect(page.getByRole("dialog")).toHaveCount(0);
  const [, probe, create] = await vaultCalls(page);
  expect(create).toEqual({ ...probe, create_new: true });
});

test("P-E71 Create beside a backup asks and can still create (4)", async ({
  page,
}) => {
  await start(
    page,
    [cancelled, foundLibrary(), opened(true)],
    null,
    null,
    copied,
  );
  await button(page, "Tạo kho mới…").click();
  const dialog = asked(page, FOUND);
  await expect(button(dialog, "Phục hồi từ bản này…")).toBeVisible();
  await expect(dialog).toContainText("bản sao lưu cũ được giữ nguyên");
  await button(dialog, "Vẫn tạo kho mới").click();
  await expect(libraryHeading(page)).toBeVisible();
  const [, probe, create] = await vaultCalls(page);
  expect(create).toEqual({ ...probe, create_new: true });
});

for (const [code, reason] of [
  ["io.unreadable", "Không đọc được tệp này"],
  ["vault.format_newer", "do bản Lilikan mới hơn tạo"],
]) {
  for (const trigger of ["Mở kho…", "Tạo kho mới…"]) {
    test(`P-E71 ${trigger} names ${code} and never creates (5)`, async ({
      page,
    }) => {
      await start(
        page,
        [cancelled, unknown({ kind: "unreadable", error: error(code, false) })],
        null,
        null,
        copied,
      );
      await button(page, trigger).click();
      const dialog = asked(page, "Chưa dùng được bản sao lưu ở đây");
      await expect(dialog.getByRole("alert")).toContainText(reason);
      await expect(dialog.getByRole("button", { name: /ạo kho/ })).toHaveCount(
        0,
      );
      await button(dialog, "Hủy").click();
      await expect(closedHeading(page)).toBeVisible();
      expect(await vaultCalls(page)).toHaveLength(2);
    });
  }
}

test("P-E71 the first start leads with Create (6)", async ({ page }) => {
  await start(page, [cancelled], null, null);
  await expect(closedHeading(page)).toBeVisible();
  await expect(button(page, "Tạo kho mới…")).toBeFocused();
  await expect(button(page, "Tạo kho mới…")).toHaveClass(/\bprimary\b/);
  await expect(button(page, "Mở kho…")).not.toHaveClass(/\bprimary\b/);
  expect(await page.evaluate(() => window.folderRequests)).toEqual([]);
  await page.keyboard.press("Tab");
  await expect(button(page, "Phục hồi từ bản sao lưu…")).toBeFocused();
});

test("P-E71 a failed restore can run again for the same and another package (9, 12)", async ({
  page,
}) => {
  const full = error("io.disk_full", false);
  await start(
    page,
    [cancelled, foundLibrary({ newer_unreadable: true })],
    null,
    null,
    copied,
    {
      restores: [error("io.unreadable", false), full, { vault_folder: other }],
    },
  );
  await button(page, "Phục hồi từ bản sao lưu…").click();
  await expect(asked(page, FOUND)).toContainText("bản mới hơn nhưng không đọc");
  await restoreFrom(page);
  const card = page.getByRole("region", { name: "Việc nền" });
  await expect(card.getByRole("alert")).toContainText(
    "Không đọc được bản sao lưu này",
  );
  await expect(closedHeading(page)).toBeVisible();
  await expect(button(page, "Tạo kho mới…")).toBeEnabled();
  // Gói thiếu tệp: xem lại danh sách, thế hệ cũ hơn đã được chọn sẵn.
  await button(card, "Chọn bản khác…").click();
  const dialog = page.getByRole("dialog");
  await button(dialog, "Tiếp").click();
  await button(dialog, "Phục hồi").click();
  await expect(card.getByRole("alert")).toContainText("Ổ đích đã đầy");
  // Hết chỗ: chọn thư mục khác cho kho mới, rồi phục hồi lại được.
  await button(card, "Đổi nơi lưu…").click();
  await button(dialog, "Tiếp").click();
  await button(dialog, "Phục hồi").click();
  await expect(asked(page, "Đã phục hồi")).toBeVisible();
  const restores = await page.evaluate(() => window.restoreRequests);
  expect(restores.map((req) => req.package_directory)).toEqual(
    ["moi", "cu", "cu"].map((id) => generation(id).directory),
  );
  expect(restores[2].vault_folder.startsWith(`${copied}\\`)).toBe(true);
  expect(new Set(restores.map((req) => req.op_id)).size).toBe(3);
});

// P-G11 ca 10: kho chưa có trên máy. Nơi sao lưu trước đây không tự sang; chọn «Dùng tiếp» thì ghi sau khi mở.
test("P-G11 a kept backup place is saved after the new vault opens (10)", async ({
  page,
}) => {
  await start(
    page,
    [cancelled, foundLibrary(), opened(true)],
    null,
    null,
    copied,
    {
      restores: [{ vault_folder: other, backup_destination: "E:\\Sao luu" }],
    },
  );
  await button(page, "Mở kho…").click();
  await restoreFrom(page);
  const dialog = asked(page, "Đã phục hồi");
  await expect(dialog).toContainText("Trước đây bạn sao lưu vào E:\\Sao luu");
  const saved = () =>
    page.evaluate(() =>
      window.settingRequests.filter((req) => req.key === "backup.destination"),
    );
  await button(dialog, "Dùng tiếp").click();
  expect(await saved()).toHaveLength(0);
  await button(dialog, "Mở kho mới").click();
  await expect(libraryHeading(page)).toBeVisible();
  await expect.poll(saved).toHaveLength(1);
  expect((await saved())[0].value).toBe("E:\\Sao luu");
});

test("P-E71 says when the folder holds packages of another vault (10)", async ({
  page,
}) => {
  await start(
    page,
    [
      cancelled,
      foundLibrary({
        other_vaults: true,
        generations: [generation("moi", null)],
      }),
    ],
    null,
    null,
    copied,
  );
  await button(page, "Mở kho…").click();
  await expect(asked(page, FOUND)).toContainText(
    "còn có bản sao lưu của kho khác. Đây là bản mới nhất đọc được.",
  );
  // Gói cũ không ghi số Truyện: chỉ nêu ngày.
  await expect(asked(page, FOUND)).toContainText("Bản mới nhất sao lưu lúc");
  await expect(asked(page, FOUND)).not.toContainText("Truyện");
});

test("P-E71 story packages lead to a new vault, then import (11)", async ({
  page,
}) => {
  await start(
    page,
    [cancelled, unknown({ kind: "stories_only" }), opened(true)],
    null,
    null,
    copied,
  );
  await button(page, "Mở kho…").click();
  const dialog = asked(page, "Thư mục này có gói Truyện");
  await expect(dialog).toContainText("Nhập gói");
  await button(dialog, "Tạo kho mới").click();
  await expect(libraryHeading(page)).toBeVisible();
  expect((await vaultCalls(page))[2].create_new).toBe(true);
});

test("P-E71 offers the vault already on this machine (13)", async ({
  page,
}) => {
  await start(
    page,
    [cancelled, foundLibrary({ registered_folder: other }), opened(true)],
    null,
    null,
    copied,
  );
  await button(page, "Mở kho…").click();
  const dialog = asked(page, FOUND);
  await expect(dialog).toContainText(other);
  await expect(button(dialog, "Phục hồi từ bản này…")).toHaveCount(0);
  await button(dialog, "Mở kho đang có").click();
  await expect(libraryHeading(page)).toBeVisible();
  const [, probe, open] = await vaultCalls(page);
  expect(open.vault_folder).toBe(other);
  expect(open.op_id).not.toBe(probe.op_id);
});

test("P-E71 Restore says when a folder has no backup and picks again (14)", async ({
  page,
}) => {
  await start(page, [cancelled, nothing, foundLibrary()], null, null, copied);
  await button(page, "Phục hồi từ bản sao lưu…").click();
  const dialog = asked(page, "Không thấy bản sao lưu Lilikan ở đây");
  await expect(dialog).toBeVisible();
  await expect(dialog.getByRole("button", { name: /ạo kho/ })).toHaveCount(0);
  await button(dialog, "Chọn thư mục khác…").click();
  await expect(asked(page, FOUND)).toBeVisible();
  expect(await page.evaluate(() => window.folderRequests)).toEqual([
    "pick",
    "pick",
  ]);
});

for (const mode of ["mouse", "keyboard"]) {
  test(`P-E71 the whole goal works by ${mode} on the sample bridge`, async ({
    page,
  }) => {
    await page.goto("/?backup-found=library");
    await expect(closedHeading(page)).toBeVisible();
    const press = async (name) => {
      const target = button(page, name);
      await expect(target).toBeVisible();
      if (mode === "mouse") return target.click();
      const focused = () =>
        target.evaluate((node) => node === document.activeElement);
      for (let step = 0; step < 20 && !(await focused()); step += 1) {
        await page.keyboard.press("Tab");
      }
      await expect(target).toBeFocused();
      await page.keyboard.press("Enter");
    };
    for (const name of [
      "Mở kho…",
      "Phục hồi từ bản này…",
      "Tiếp",
      "Phục hồi",
      "Mở kho mới",
    ]) {
      await press(name);
    }
    await expect(libraryHeading(page)).toBeVisible();
    await expect(page.getByText("Mùa gió chướng").first()).toBeVisible();
  });
}

for (const width of [1000, 360]) {
  test(
    `P-E71 the question fits at ${width} px`,
    { tag: width === 360 ? [] : "@lap" },
    async ({ page }) => {
      await page.setViewportSize({ width, height: 700 });
      await page.goto("/?backup-found=library");
      await button(page, "Tạo kho mới…").click();
      const dialog = asked(page, FOUND);
      for (const name of ["Hủy", "Vẫn tạo kho mới", "Phục hồi từ bản này…"]) {
        await expect(button(dialog, name)).toBeInViewport({ ratio: 1 });
      }
      expect(await pageWidth(page)).toBe(width);
    },
  );
}

test("P-E75 the closed screen says where the text is and what the folder holds", async ({
  page,
}) => {
  await page.goto("/?backup-found=none");
  await expect(closedHeading(page)).toBeVisible();
  await expect(
    page.getByText(
      "Lilikan giữ bản đang viết trên máy này. Thư mục kho là nơi đặt bộ tệp của bạn, chép sang máy khác được. Chọn thư mục kho có sẵn, hoặc tạo kho mới ở chỗ bạn muốn.",
      { exact: true },
    ),
  ).toBeVisible();
});

// Nghiệm thu P-F28 hàng 6: màn lỗi mở kho nói kho nào, vì sao, và nút chính là việc có ích.
for (const [code, message, primary, secondary] of [
  ["io.unreadable", "Không đọc được tệp này.", "Thử lại", "Mở kho khác…"],
  ["io.permission", "Máy không cho phép", "Thử lại", "Mở kho khác…"],
  [
    "vault.format_newer",
    "do bản Lilikan mới hơn tạo",
    "Mở kho khác…",
    "Thử lại",
  ],
]) {
  test(`P-F28 row 6: ${code} names the vault and offers the useful action`, async ({
    page,
  }) => {
    await start(page, [error(code, false), opened(true)]);
    const main = page.getByRole("main");
    await expect(
      main.getByRole("heading", { name: "Chưa mở được kho", exact: true }),
    ).toBeVisible();
    await expect(main.locator("[data-vault-badge]")).toHaveText("!");
    await expect(main.getByText(attempted, { exact: true })).toBeVisible();
    await expect(main.getByRole("alert")).toContainText(message);
    await expect(
      page.getByRole("navigation", { name: "Điều hướng chính" }),
    ).toBeVisible();
    await expect(main.locator("[data-vault-actions] button")).toHaveText([
      secondary,
      primary,
    ]);
    await expect(button(page, primary)).toBeFocused();
    if (primary !== "Thử lại") return;
    await page.keyboard.press("Enter");
    await expect(libraryHeading(page)).toBeVisible();
    const [first, second] = await page.evaluate(() => window.vaultRequests);
    expect(second).toEqual(first);
  });
}

test("P-F28 row 6: an unreadable vault list only hides the path", async ({
  page,
}) => {
  await start(
    page,
    [error("io.unreadable", false)],
    folder(recent),
    folder(attempted),
    null,
    { lookupError: error("io.unreadable", true) },
  );
  await expect(
    page.getByRole("heading", { name: "Chưa mở được kho", exact: true }),
  ).toBeVisible();
  await expect(page.getByRole("alert")).toHaveCount(1);
  await expect(page.getByText(attempted)).toHaveCount(0);
  await expect(button(page, "Thử lại")).toBeFocused();
});

// Duyệt vòng 1 của P-F28: lõi chưa ghi lượt mở khi thư mục vừa chọn lỗi ngay lúc xem, sổ còn giữ kho trước.
test("P-F28 row 6: the screen names the folder just chosen, not the last recorded one", async ({
  page,
}) => {
  await start(
    page,
    [cancelled, error("io.permission", false)],
    folder(recent),
    folder(attempted),
    "F:\\Kho không đọc được",
    { staleAttempt: true },
  );
  await button(page, "Mở kho…").click();
  await expect(
    page.getByRole("heading", { name: "Chưa mở được kho", exact: true }),
  ).toBeVisible();
  await expect(
    page.getByText("F:\\Kho không đọc được", { exact: true }),
  ).toBeVisible();
  await expect(page.getByText(attempted)).toHaveCount(0);
});

// Nghiệm thu P-F28 hàng 9.
test("P-F28 row 9: errors and links keep 16 px, in one size", async ({
  page,
}) => {
  await start(page, [cancelled], folder(recent), folder(attempted), null, {
    pickerErrors: [error("io.permission", false)],
  });
  const main = page.getByRole("main");
  const reopenLink = button(page, "Mở lại");
  const restoreLink = button(page, "Phục hồi từ bản sao lưu…");
  await button(page, "Mở kho…").click();
  await expect(main.getByRole("alert")).toBeVisible();
  const boxes = await Promise.all(
    [
      main.locator("[data-vault-actions]"),
      main.locator("p", { has: reopenLink }),
      restoreLink,
      main.getByRole("alert"),
    ].map((locator) => locator.boundingBox()),
  );
  // Dòng «Kho lần trước» giữ 18 px như hình 4c (B36).
  for (const [index, gap] of [18, 16, 16].entries())
    expect(
      boxes[index + 1].y - boxes[index].y - boxes[index].height,
    ).toBeCloseTo(gap, 0);
  const size = (locator) =>
    locator.evaluate((el) => getComputedStyle(el).fontSize);
  expect(await size(restoreLink)).toBe(await size(reopenLink));
});

test("P-F28 row 9: the badge keeps its ring in forced colors", async ({
  page,
}) => {
  await page.emulateMedia({ forcedColors: "active" });
  await start(page, [error("vault.locked", true)]);
  const badge = page.locator("[data-vault-badge]");
  await expect(badge).toHaveText("!");
  expect(
    await badge.evaluate((el) => {
      const { borderTopWidth, borderTopStyle } = getComputedStyle(el);
      return [borderTopWidth, borderTopStyle];
    }),
  ).toEqual(["1px", "solid"]);
});

// Phiếu P-E78: máy chưa từng có kho thì lõi tự dựng; ở đây là phần giao diện khi việc đó không trọn.
const firstError = (page) => page.locator("[data-first-vault-error]");

for (const [code, reason] of [
  [
    "io.permission",
    "Máy không cho Lilikan tạo thư mục trong Documents hay trong thư mục cá nhân của bạn.",
  ],
  [
    "io.unreadable",
    "Documents và thư mục cá nhân của bạn đang được OneDrive hoặc Dropbox đồng bộ, hoặc không ghi được, nên Lilikan không đặt kho ở đó.",
  ],
  [
    "conflict.state",
    "Các tên thư mục từ «Lilikan» tới «Lilikan 100» đều đã có.",
  ],
]) {
  test(`P-E78 a first vault that cannot be created (${code}) leaves the closed screen with the reason (4, 5)`, async ({
    page,
  }) => {
    await start(
      page,
      [error(code, false), opened(true)],
      null,
      null,
      "D:\\Viết",
    );
    await expect(closedHeading(page)).toBeVisible();
    await expect(firstError(page)).toContainText(
      "Lilikan định tạo sẵn kho cho bạn nhưng chưa tạo được.",
    );
    await expect(
      firstError(page).getByText(reason, { exact: true }),
    ).toBeVisible();
    expect(await page.evaluate(() => window.vaultRequests)).toHaveLength(1);
    await expect(button(page, "Tạo kho mới…")).toBeFocused();
    await button(page, "Tạo kho mới…").click();
    await expect(libraryHeading(page)).toBeVisible();
  });
}

test("P-E78 a new vault that did not open names its folder (7b)", async ({
  page,
}) => {
  const made = "C:\\Users\\Hạnh\\Documents\\Lilikan";
  await start(page, [error("db.busy", true)], null, folder(made));
  await expect(closedHeading(page)).toBeVisible();
  await expect(firstError(page)).toContainText(
    `Kho mới đã tạo ở ${made} nhưng chưa mở được.`,
  );
  await expect(firstError(page)).toContainText("Kho đang bận.");
});

test("P-E78 a locked new vault still offers retry (7b)", async ({ page }) => {
  const made = folder("C:\\Users\\Hạnh\\Documents\\Lilikan");
  await start(page, [error("vault.locked", true), opened(true)], null, made);
  await expect(
    page.getByRole("heading", {
      name: "Kho đang bị một chương trình khác giữ",
      exact: true,
    }),
  ).toBeVisible();
  await button(page, "Thử lại").click();
  await expect(libraryHeading(page)).toBeVisible();
});

test("P-E78 a known vault that fails keeps its own error screen (7)", async ({
  page,
}) => {
  await start(page, [error("db.integrity", false)]);
  await expect(page.getByRole("alert")).toContainText(
    "Dữ liệu trong kho có chỗ không khớp.",
  );
  await expect(closedHeading(page)).toHaveCount(0);
  await expect(firstError(page)).toHaveCount(0);
});

test("P-E78 an unreadable registry keeps the general error screen (7)", async ({
  page,
}) => {
  await start(page, [error("io.permission", false)], null, null, null, {
    lookupError: error("io.permission", false),
  });
  await expect(button(page, "Mở kho khác…")).toBeVisible();
  await expect(closedHeading(page)).toHaveCount(0);
});

test("P-E78 a backup in the default folder is asked about at startup (3)", async ({
  page,
}) => {
  const found = "C:\\Users\\Hạnh\\Documents\\Lilikan";
  await start(
    page,
    [
      {
        status: "unknown",
        vault_folder: found,
        backup: { kind: "stories_only" },
      },
      opened(true),
    ],
    null,
    null,
  );
  const question = page.getByRole("dialog");
  await expect(question).toContainText("Thư mục này có gói Truyện");
  await expect(closedHeading(page)).toBeVisible();
  await expect(firstError(page)).toHaveCount(0);
  await question.getByRole("button", { name: /Tạo kho mới|Vẫn tạo/ }).click();
  await expect(libraryHeading(page)).toBeVisible();
  const [startup, created] = await page.evaluate(() => window.vaultRequests);
  expect(created).toEqual({
    ...startup,
    vault_folder: found,
    create_new: true,
  });
});

test("P-E78 the reason wraps in a narrow window (5)", async ({ page }) => {
  await page.setViewportSize({ width: 360, height: 600 });
  await start(page, [error("io.permission", false)], null, null);
  await expect(firstError(page)).toBeVisible();
  const box = await firstError(page).boundingBox();
  expect(box.x + box.width).toBeLessThanOrEqual(360);
  expect(await pageWidth(page)).toBeLessThanOrEqual(360);
});

// P-F88, ca 1: ba gói, hai gói mới hỏng.
const threeBackups = (...ids) =>
  foundLibrary({ generations: ids.map((id) => generation(id)) });
const UNREADABLE = "Không đọc được bản sao lưu này.";

test("P-F88 a broken package gives way to the next one (1)", async ({
  page,
}) => {
  const broken = error("io.unreadable", false);
  await start(
    page,
    [cancelled, threeBackups("moi", "giua", "cu")],
    null,
    null,
    copied,
    { restores: [broken, broken, { vault_folder: other }] },
  );
  await button(page, "Mở kho…").click();
  await restoreFrom(page);
  const card = page.getByRole("region", { name: "Việc nền" });
  const dialog = page.getByRole("dialog");
  for (const tried of [1, 2]) {
    await expect(card.getByRole("alert")).toHaveText(UNREADABLE);
    await button(card, "Chọn bản khác…").click();
    await expect(dialog.getByText("· không đọc được")).toHaveCount(tried);
    await expect(dialog.getByRole("radio").nth(tried)).toBeChecked();
    await button(dialog, "Tiếp").click();
    // Nơi đặt kho mới vẫn như đã chọn, không hỏi lại.
    await button(dialog, "Phục hồi").click();
  }
  await expect(asked(page, "Đã phục hồi")).toBeVisible();
  const restores = await page.evaluate(() => window.restoreRequests);
  expect(restores.map((req) => req.package_directory)).toEqual(
    ["moi", "giua", "cu"].map((id) => generation(id).directory),
  );
  expect(new Set(restores.map((req) => req.op_id)).size).toBe(3);
  // Một lần cho thư mục có bản sao lưu, một lần cho nơi đặt kho mới.
  expect(await page.evaluate(() => window.folderRequests)).toHaveLength(2);
});

// Rút ổ đích khi đang phục hồi: gói vẫn lành. Gói hỏng thật ở lượt sau thì mới gắn nhãn.
test("P-F88 a lost destination keeps the newest package (1)", async ({
  page,
}) => {
  const lost = {
    ...error("io.unreadable", false),
    detail: JSON.stringify({ reason: "target_lost" }),
  };
  await start(
    page,
    [cancelled, threeBackups("moi", "cu")],
    null,
    null,
    copied,
    { restores: [lost, error("io.unreadable", false)] },
  );
  await button(page, "Mở kho…").click();
  await restoreFrom(page);
  const card = page.getByRole("region", { name: "Việc nền" });
  const dialog = page.getByRole("dialog");
  await expect(card.getByRole("alert")).toContainText(
    "Không còn tới được nơi lưu",
  );
  await button(card, "Chọn lại nơi lưu…").click();
  await expect(dialog.getByRole("radio")).toHaveCount(2);
  await expect(dialog.getByText("· không đọc được")).toHaveCount(0);
  await expect(dialog.getByRole("radio").first()).toBeChecked();

  await button(dialog, "Tiếp").click();
  await button(dialog, "Phục hồi").click();
  await button(card, "Chọn bản khác…").click();
  await expect(dialog.getByText("· không đọc được")).toHaveCount(1);
  await expect(dialog.getByRole("radio").nth(1)).toBeChecked();
});

test("P-F88 another backup folder is listed once every package is broken (1b)", async ({
  page,
}) => {
  const broken = error("io.unreadable", false);
  const usb = "F:\\Sao lưu";
  // USB là bản chép của chính thư mục hỏng: cùng mã, khác chỗ nằm.
  const copies = ["moi", "cu"].map((id) => ({
    ...generation(id),
    directory: `${usb}\\${id}`,
  }));
  await start(
    page,
    [cancelled, foundLibrary(), foundLibrary({ generations: copies })],
    null,
    null,
    [copied, other, null, usb],
    { restores: [broken, broken, { vault_folder: other }] },
  );
  await button(page, "Phục hồi từ bản sao lưu…").click();
  await restoreFrom(page);
  const card = page.getByRole("region", { name: "Việc nền" });
  const dialog = page.getByRole("dialog");
  await button(card, "Chọn bản khác…").click();
  await button(dialog, "Tiếp").click();
  await button(dialog, "Phục hồi").click();
  await expect(card.getByRole("alert")).toHaveText(UNREADABLE);
  await expect(button(card, "Chọn bản khác…")).toHaveCount(0);
  // Hủy hộp chọn thì thẻ lỗi còn nguyên, bấm lại được.
  await button(card, "Chọn thư mục khác…").click();
  await expect
    .poll(() => page.evaluate(() => window.folderRequests.length))
    .toBe(3);
  await button(card, "Chọn thư mục khác…").click();
  await button(asked(page, FOUND), "Phục hồi từ bản này…").click();
  await expect(card).toHaveCount(0);
  await expect(dialog.getByRole("radio")).toHaveCount(2);
  await expect(dialog.getByRole("radio").first()).toBeChecked();
  await expect(dialog.getByText("· không đọc được")).toHaveCount(0);
  await button(dialog, "Tiếp").click();
  await button(dialog, "Phục hồi").click();
  await expect(asked(page, "Đã phục hồi")).toBeVisible();
  const [vaults, restores] = await page.evaluate(() => [
    window.vaultRequests,
    window.restoreRequests,
  ]);
  expect(vaults.at(-1).vault_folder).toBe(usb);
  expect(restores[2].package_directory).toBe(copies[0].directory);
  expect(
    restores.every((req) => req.vault_folder.startsWith(`${other}\\`)),
  ).toBe(true);
});

test("P-F88 a new vault inside another one asks for a different folder (4b)", async ({
  page,
}) => {
  const inUse = {
    ...error("conflict.state", false),
    fields: [{ field: "vault_folder", reason_key: "folder_in_use" }],
  };
  await start(
    page,
    [
      cancelled,
      nothing,
      inUse,
      { ...nothing, vault_folder: other },
      opened(true),
    ],
    null,
    null,
    [copied, other],
  );
  await button(page, "Tạo kho mới…").click();
  const dialog = asked(page, "Chưa đặt kho ở đây được");
  await expect(dialog).toContainText(copied);
  await expect(dialog.getByRole("alert")).toContainText(
    "đang là của một kho khác trên máy",
  );
  await expect(dialog.getByRole("button", { name: /ạo kho/ })).toHaveCount(0);
  await button(dialog, "Chọn thư mục khác…").click();
  await expect(libraryHeading(page)).toBeVisible();
  expect((await vaultCalls(page)).at(-1)).toMatchObject({
    vault_folder: other,
    create_new: true,
  });
});

// ---------- Trợ giúp khi kho chưa mở được (P-F70, ca 7 và Phần 2) ----------

const helpPage = (page) => page.locator("[data-vault-help]");
const setting = (page, id) => page.locator(`[data-setting="${id}"]`);

for (const [name, results, last, screen] of [
  ["the first start", [cancelled], null, "Chưa mở kho nào"],
  [
    "a vault held by another program",
    [error("vault.locked", true)],
    folder(attempted),
    "Kho đang bị một chương trình khác giữ",
  ],
  [
    "a damaged vault",
    [error("db.corrupt", false)],
    folder(attempted),
    "Chưa mở được kho",
  ],
])
  test(`P-F70 Help opens on ${name}, copies the version and goes back`, async ({
    page,
    context,
  }) => {
    await context.grantPermissions(["clipboard-read", "clipboard-write"]);
    await start(page, results, last, last);
    const heading = page.getByRole("heading", { level: 1, name: screen });
    await expect(heading).toBeVisible();
    const help = button(page, "Trợ giúp");
    await help.focus();
    await page.keyboard.press("Enter");
    await expect(helpPage(page).getByRole("heading", { level: 1 })).toHaveText(
      "Trợ giúp",
    );
    await expect(heading).toHaveCount(0);
    await expect(page.locator("[data-app-version]")).toHaveText(
      "Lilikan 0.1.0 · a1b2c3d",
    );
    await button(helpPage(page), "Sao chép").click();
    await expect(helpPage(page)).toContainText("Đã sao chép.");
    expect(await clipboardText(page)).toBe("Lilikan 0.1.0 · a1b2c3d");

    // P-F88, ca 20b: sổ lỗi nằm ngoài kho nên chép được cả lúc này.
    await button(setting(page, "report_problem"), "Sao chép báo lỗi").click();
    await expect(setting(page, "report_problem")).toContainText("Đã sao chép.");
    expect(await clipboardText(page)).toBe(
      "Lilikan 0.1.0 · a1b2c3d\n31/12 08:00 · phục hồi lỗi sau 2 giây · io.unreadable",
    );

    // Trang cần kho thì mờ kèm lý do; nội dung vẫn đọc được.
    const archive = setting(page, "recover_text");
    await expect(archive).toContainText("Lấy lại chữ đã xóa");
    await expect(button(archive, "Mở Lưu trữ")).toBeDisabled();
    await expect(archive).toContainText("Cần mở kho trước");
    await expect(button(setting(page, "guide"), "Đọc…")).toBeEnabled();
    await button(page, "Mở Thư viện chức năng").click();
    const search = button(page, "Mở Tìm kiếm");
    await expect(search).toHaveAttribute("aria-disabled", "true");
    await expect(search).toHaveAccessibleDescription("Cần mở kho trước");
    // Vẫn nhận được cú bấm nhưng không đi đâu.
    await search.click({ force: true });
    await expect(page.locator("[data-feature-library]")).toBeVisible();
    await button(page, "Quay lại").click();
    await expect(setting(page, "recover_text")).toBeVisible();

    await button(page, "Quay lại").click();
    await expect(heading).toBeVisible();
    await expect(helpPage(page)).toHaveCount(0);
    expect(await page.evaluate(() => window.vaultRequests.length)).toBe(1);
  });

// Hộp chọn thư mục còn mở mà bấm sang Trợ giúp: chọn xong thì màn của kho vừa chọn phải hiện ra.
test("P-F70 a new vault screen takes the place of Help", async ({ page }) => {
  await start(
    page,
    [cancelled, error("vault.locked", true)],
    folder(recent),
    folder(attempted),
    attempted,
    { holdPicker: true },
  );
  await button(page, "Mở kho…").click();
  await button(page, "Trợ giúp").click();
  await expect(helpPage(page)).toBeVisible();
  await page.evaluate(() => window.finishVaultPicker());
  await expect(
    page.getByRole("heading", {
      level: 1,
      name: "Kho đang bị một chương trình khác giữ",
    }),
  ).toBeVisible();
  await expect(helpPage(page)).toHaveCount(0);
});

test("P-F70 opening the vault leaves Help", async ({ page }) => {
  await start(page, [error("vault.locked", true), opened(true)]);
  await button(page, "Trợ giúp").click();
  await expect(helpPage(page)).toBeVisible();
  await button(page, "Trợ giúp").click();
  await button(page, "Thử lại").click();
  await expect(libraryHeading(page)).toBeVisible();
  await expect(helpPage(page)).toHaveCount(0);
});
