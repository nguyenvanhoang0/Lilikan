import { expect, test } from "@playwright/test";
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
const openIdeas = (page) =>
  page.getByRole("tab", { name: "Ý tưởng", exact: true }).click();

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
    }) => {
      window.vaultRequests = [];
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
              if (args.req.vault_folder !== null) {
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
              return picked;
            case "vault_folder_show":
              window.folderRequests.push(args.req);
              return null;
            case "vault_last_get":
              if (lookupError !== null) throw lookupError;
              return {
                last_opened: lastOpened,
                last_attempt: mostRecentAttempt,
              };
            case "cfg_diag_mark":
              return { accepted: true };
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
      await expect(button(page, "Để sau, vẫn viết")).toBeFocused();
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
    test(`B22 A19 geometry for ${name} at ${width} px`, async ({
      page,
    }, info) => {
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
      const heading = await screen.getByRole("heading").boundingBox();
      expect(heading.x).toBe(mark.x);
      expect(heading.y).toBeGreaterThanOrEqual(mark.y + mark.height);
      for (const item of await actions.getByRole("button").all()) {
        expect((await item.boundingBox()).height).toBe(32);
      }
      expect(content.x).toBe(nav.x + nav.width);
      expect(mark).toMatchObject({ x: content.x + 32, width: 40, height: 40 });
      expect(buttons.x).toBe(mark.x);
      expect(buttons.y).toBeGreaterThan(mark.y + mark.height);
      expect(buttons.x + buttons.width).toBeLessThanOrEqual(width - 32);
      expect(await pageWidth(page)).toBe(width);
      const path = info.outputPath(`vault-${name}-${width}.png`);
      await page.screenshot({ path });
      await info.attach(`${name}-${width}`, { path, contentType: "image/png" });
    });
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
  [opened(false), true, "Mở thư mục cha"],
  [error("vault.not_found", false), true, "Mở thư mục cha"],
]) {
  test(`B22 ${result.code ?? result.status} opens an Explorer directory for the attempted vault`, async ({
    page,
  }) => {
    await start(page, [result], folder(recent), folder(attempted));
    const primary =
      result.status === "opened"
        ? "Để sau, vẫn viết"
        : result.code === "vault.not_found"
          ? "Mở kho khác…"
          : "Thử lại";
    await expect(button(page, primary)).toBeFocused();
    await page.keyboard.press("Tab");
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
  await expect(button(page, "Mở thư mục cha")).toBeFocused();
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
  await expect(button(page, "Mở thư mục cha")).toBeFocused();
  await page.evaluate(() => window.finishVaultPicker());
  await expect(pick).toBeFocused();
  await expect(pick).toBeEnabled();
  await expect(missingHeading(page)).toBeVisible();
  await expect(page.getByText(attempted, { exact: true })).toBeVisible();
  expect(await page.evaluate(() => window.vaultRequests)).toHaveLength(1);
  await button(page, "Mở thư mục cha").click();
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
  const showParent = button(page, "Mở thư mục cha");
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
      await button(page, "Mở thư mục cha").click();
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
  await button(page, "Mở kho").click();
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
  await expect(button(page, "Để sau, vẫn viết")).toBeFocused();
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
  await expect(button(page, "Để sau, vẫn viết")).toBeFocused();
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
  await expect(button(page, "Để sau, vẫn viết")).toBeFocused();
  await page.keyboard.press("Tab");
  await page.keyboard.press("Tab");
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
    const open = button(page, "Mở kho");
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
  test(`P-E76 the generic failure actions fit at ${width} px`, async ({
    page,
  }, info) => {
    await page.setViewportSize({ width, height: 600 });
    await start(page, [error("io.unreadable", false)]);
    const [first, second, title] = await Promise.all(
      [
        button(page, "Mở kho khác…"),
        button(page, "Mở kho"),
        page.getByRole("heading", { name: "Chưa mở kho" }),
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
  });
}

for (const [name, result, primary] of [
  ["closed-workspace", missing, "Mở kho khác…"],
  ["open-workspace", opened(false), "Để sau, vẫn viết"],
]) {
  for (const width of [1000, 360]) {
    test(`B36 4c geometry for ${name} at ${width} px`, async ({
      page,
    }, info) => {
      await page.setViewportSize({ width, height: 600 });
      await start(page, [result], folder(recent), folder(attempted, false));
      const main = page.getByRole("main");
      const rail = page.getByRole("navigation");
      const mark = main.locator("[data-vault-badge]");
      const actions = main.locator("[data-vault-actions]");
      const action = button(page, primary);
      const link = button(page, "Mở thư mục cha");
      await expect(action).toBeFocused();
      const [nav, content, badge, heading, row, control, footer] =
        await Promise.all(
          [rail, main, mark, missingHeading(page), actions, action, link].map(
            (locator) => locator.boundingBox(),
          ),
        );
      expect(nav).toMatchObject({ x: 0, y: 36, width: 52 });
      expect(content.x).toBe(nav.x + nav.width);
      expect(badge).toMatchObject({ x: content.x + 32, width: 40, height: 40 });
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
        // Liên kết phụ «Mở kho khác…» nối cùng dòng, không tràn ở cửa sổ hẹp.
        const other = await button(page, "Mở kho khác…").boundingBox();
        expect(other.y).toBe(footer.y);
        expect(other.x).toBeGreaterThan(footer.x + footer.width);
        expect(other.x + other.width).toBeLessThanOrEqual(width - 32);
      }
      expect(footer.y - row.y - row.height).toBe(18);
      expect(await pageWidth(page)).toBe(width);
      const path = info.outputPath(`vault-missing-${name}-${width}.png`);
      await page.screenshot({ path });
      await info.attach(`${name}-${width}`, { path, contentType: "image/png" });
    });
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
  { name: "dark", theme: "dark", colorScheme: "light", soft: "#cbd6ce" },
  { name: "sys-dark", theme: "sys", colorScheme: "dark", soft: "#cbd6ce" },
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
