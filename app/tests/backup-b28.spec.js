// nhóm: settings
import { expect, test } from "@playwright/test";
import journalCases from "./backup-journal.json" with { type: "json" };
import unreadableCases from "./fixtures/backup-unreadable.json" with { type: "json" };
import {
  freezePageClock,
  installSampleHook,
  sampleIpc,
} from "./support/sample-ipc";

// Nút lặp ở nhiều hàng nên tên truy cập có thêm tên phạm vi.
const backupNow = (scope) =>
  scope.getByRole("button", { name: /^Sao lưu ngay/ });
const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const table = (page) =>
  page.getByRole("table", { name: "Độ phủ sao lưu theo phạm vi" });
const row = (page, name) =>
  table(page).getByRole("row", { name: new RegExp(name) });
const job = (page) => page.getByRole("region", { name: "Việc nền" });
const dialog = (page) => page.getByRole("dialog");

const ID = (n) => `00000000-0000-0000-0000-${String(n).padStart(12, "0")}`;
// Mốc UTC cố định khác xa Date.now() để chứng minh thẻ hiện published_utc_ms từ lõi.
const PUBLISHED_UTC_MS = Date.UTC(2025, 0, 15, 7, 30);
const EXPECTED_PUBLISHED_TEXT = (() => {
  const date = new Date(PUBLISHED_UTC_MS);
  const clock = date.toLocaleTimeString("vi-VN", {
    hour: "2-digit",
    minute: "2-digit",
    hourCycle: "h23",
  });
  const day = date.toLocaleDateString("vi-VN", {
    day: "2-digit",
    month: "2-digit",
    year: "numeric",
  });
  return `${clock}, ${day}`;
})();

async function startTauri(page, options = {}) {
  const initial = {
    destination: options.destination ?? "",
    restoredJournal: options.restoredJournal ?? "restored",
    journal: options.journal ?? true,
    folderExists: options.folderExists ?? true,
    vaultSynced: options.vaultSynced ?? false,
    pickerResult:
      options.pickerResult === undefined
        ? "E:\\Sao lưu\\Lilikan"
        : options.pickerResult,
    cancelReturns: options.cancelReturns ?? true,
    pagedStories: options.pagedStories ?? false,
    pollPhases: options.pollPhases ?? null,
    generations: options.generations ?? null,
    unreadable: options.unreadable ?? [],
    emptyStories: options.emptyStories ?? false,
    publishedUtcMs: PUBLISHED_UTC_MS,
    restoredFolder: options.restoredFolder ?? "E:\\Viết\\Kho phục hồi",
    hash: options.hash ?? "#/settings/data",
  };
  await page.addInitScript(
    ({ cfg, id1, id2, id3, idCtx, idGen }) => {
      window.isTauri = true;
      window.backupIpc = [];
      const state = {
        destination: cfg.destination,
        journal: cfg.journal,
        generations: cfg.generations ?? [],
        jobs: new Map(),
        pollCounts: new Map(),
      };
      const allStories = cfg.emptyStories
        ? []
        : cfg.pagedStories
          ? [
              ...Array.from({ length: 24 }, (_, i) => ({
                story_id: `00000000-0000-0000-0001-${String(i + 1).padStart(12, "0")}`,
                title: `Truyện kệ ${i + 1}`,
                description: null,
                cover_asset_id: null,
                created_utc_ms: 1,
                updated_utc_ms: 1,
              })),
              {
                story_id: id2,
                title: "Truyện trang hai",
                description: null,
                cover_asset_id: null,
                created_utc_ms: 1,
                updated_utc_ms: 1,
              },
            ]
          : [
              {
                story_id: id1,
                title: "Mùa nước nổi",
                description: null,
                cover_asset_id: null,
                created_utc_ms: 1,
                updated_utc_ms: 1,
              },
            ];

      window.__backupMock = {
        setJob(jobId, status) {
          state.jobs.set(jobId, status);
        },
        setDestination(path) {
          state.destination = path;
        },
        setPicker(path) {
          cfg.pickerResult = path;
        },
        setFolderExists(exists) {
          cfg.folderExists = exists;
        },
        // Giữ lượt đọc danh sách kế tiếp để đổi trạng thái thư mục giữa lúc trang đang đọc.
        holdListing() {
          state.listingHeld = new Promise((resolve) => {
            state.releaseListing = resolve;
          });
        },
        releaseListing() {
          state.releaseListing();
          state.listingHeld = undefined;
        },
      };

      window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener() {} };
      window.__TAURI_INTERNALS__ = {
        metadata: { currentWindow: { label: "main" } },
        transformCallback: () => 1,
        async invoke(command, args) {
          window.backupIpc.push({ command, args });
          switch (command) {
            case "plugin:event|listen":
              return 1;
            case "plugin:window|is_maximized":
              return false;
            case "cfg_diag_mark":
              return { recorded: true };
            case "cfg_activity_mark":
              return { recorded: true };
            case "cfg_incident_get":
              return { reloaded: 0, previous_outcome: "clean" };
            case "vault_open":
              return {
                status: "opened",
                vault_status: {
                  vault_folder: args?.req?.vault_folder ?? "D:\\Kho thật",
                  folder_exists: cfg.folderExists,
                  folder_state: cfg.folderExists ? "ok" : "missing",
                },
              };
            case "vault_last_get":
              return {
                last_opened: {
                  vault_folder: "D:\\Kho thật",
                  folder_exists: cfg.folderExists,
                },
                last_attempt: {
                  vault_folder: "D:\\Kho thật",
                  folder_exists: cfg.folderExists,
                },
              };
            case "ed_resume_get":
              return {
                point: null,
                reason: null,
                recent: [],
                resume_relocated: false,
                point_source: null,
              };
            case "lib_shelf_list": {
              const offset = args?.req?.offset ?? 0;
              const limit = args?.req?.limit ?? 24;
              return {
                stories: allStories.slice(offset, offset + limit),
                total_stories: allStories.length,
                library_context_id: idCtx,
              };
            }
            case "vault_folder_pick":
              return cfg.pickerResult;
            case "cfg_local_get":
              if (args.req.key === "backup.destination") {
                return { value: state.destination };
              }
              if (args.req.key === "journal.in_backup") {
                return { value: state.journal };
              }
              throw {
                code: "input.invalid",
                retry: false,
                detail: "unknown key",
                fields: null,
              };
            case "cfg_local_set":
              if (args.req.key === "backup.destination") {
                state.destination = args.req.value;
              } else if (args.req.key === "journal.in_backup") {
                state.journal = args.req.value;
              }
              return { value: args.req.value };
            case "vault_backup_list": {
              // Không gửi đích thì đọc ở nơi lưu đang dùng: nơi đã chọn, không thì thư mục kho (P-E75).
              const active = {
                destination: cfg.vaultSynced
                  ? state.destination || null
                  : state.destination || "D:\\Kho thật",
                follows_vault: !cfg.vaultSynced && state.destination === "",
                same_drive: null,
                unavailable:
                  state.destination !== ""
                    ? null
                    : cfg.vaultSynced
                      ? "synced"
                      : cfg.folderExists
                        ? null
                        : "missing",
                unreadable: cfg.unreadable,
                failure: null,
              };
              await state.listingHeld;
              if (
                (args.req.destination ?? "")
                  .split(/[\\/]/)
                  .some((part) =>
                    /^(OneDrive|Dropbox)(?:$|\s-|\s\()/i.test(part),
                  )
              ) {
                throw {
                  code: "io.unreadable",
                  retry: false,
                  detail:
                    "Known OneDrive or Dropbox destination; choose a local NTFS directory",
                  fields: [
                    { field: "destination", reason_key: "synced_destination" },
                  ],
                };
              }
              if (
                args.req.scope.kind === "library" &&
                state.generations.length > 0
              ) {
                const latest = state.generations[state.generations.length - 1];
                return {
                  ...active,
                  state: "up_to_date",
                  generations: state.generations,
                  coverage: {
                    generation_id: latest.id,
                    source_vault_id: id3,
                    scope: args.req.scope,
                    commit_seq: latest.commit_seq,
                    shared_deps_stamp: null,
                    policy_version: 1,
                  },
                };
              }
              return {
                ...active,
                state: "pending",
                generations: [],
                coverage: null,
              };
            }
            case "vault_backup_now": {
              const target = args.req.destination ?? state.destination;
              if (!target) {
                if (cfg.pickerResult === null) return { status: "cancelled" };
                state.destination = cfg.pickerResult;
              }
              const dest = target || state.destination;
              const jobId = args.req.op_id;
              state.generations = [
                {
                  id: idGen,
                  directory: `${dest}\\gen-1`,
                  commit_seq: 42,
                  published_utc_ms: cfg.publishedUtcMs,
                  journal: state.journal
                    ? { status: "present", through_utc_ms: cfg.publishedUtcMs }
                    : { status: "not_included" },
                },
              ];
              state.jobs.set(jobId, {
                phase: "done",
                item_count: 2,
                receipt: { generation_id: idGen },
                error: null,
              });
              return { status: "accepted", job_id: jobId };
            }
            case "vault_backup_restore": {
              const jobId = args.req.op_id;
              state.jobs.set(jobId, {
                phase: "done",
                item_count: 5,
                receipt: {
                  vault_id: id3,
                  vault_folder: cfg.restoredFolder,
                  unsupported_codecs: [],
                  diagnostic: null,
                  search_job_id: null,
                  journal: cfg.restoredJournal,
                },
                error: null,
              });
              return {
                status: "accepted",
                job_id: jobId,
                diagnostic: null,
              };
            }
            case "vault_job_status": {
              const jobId = args.req.job_id;
              if (cfg.pollPhases) {
                const count = (state.pollCounts.get(jobId) ?? 0) + 1;
                state.pollCounts.set(jobId, count);
                const idx = Math.min(count - 1, cfg.pollPhases.length - 1);
                return cfg.pollPhases[idx];
              }
              return (
                state.jobs.get(jobId) ?? {
                  phase: "done",
                  item_count: 0,
                  receipt: null,
                  error: null,
                }
              );
            }
            case "vault_status":
              return {
                folder_exists: cfg.folderExists,
                read_only: false,
                last_backup_utc_ms: null,
              };
            case "vault_backup_auto":
              return { no_destination: false };
            case "vault_folder_relink":
            case "vault_rebuild_folder": {
              cfg.folderExists = true;
              state.jobs.set(args.req.op_id, {
                phase: "done",
                item_count: 0,
                receipt: {
                  vault_id: id3,
                  vault_folder: args.req.vault_folder ?? args.req.destination,
                },
                error: null,
              });
              return { status: "accepted", job_id: args.req.op_id };
            }
            case "vault_job_cancel":
              return { cancelled: cfg.cancelReturns };
            default:
              throw new Error(`Unexpected IPC command: ${command}`);
          }
        },
      };
    },
    {
      cfg: initial,
      id1: ID(1),
      id2: ID(2),
      id3: ID(3),
      idCtx: ID(7),
      idGen: ID(99),
    },
  );
  await page.goto(`/${initial.hash}`);
  if (initial.hash === "#/settings/data") {
    await expect(
      page.getByRole("heading", { name: "Dữ liệu", exact: true }),
    ).toBeVisible({ timeout: 2000 });
  }
}

async function ipcCalls(page, command) {
  return page.evaluate(
    (name) => window.backupIpc.filter((entry) => entry.command === name),
    command,
  );
}

test("an empty destination lists the vault folder and loads paginated stories from lib_shelf_list", async ({
  page,
}) => {
  // P-E75 thay chốt 20/12 của P-B28: backup.destination rỗng thì gọi vault_backup_list không kèm đích; danh sách Truyện lấy từ lib_shelf_list.
  await startTauri(page, { destination: "", pagedStories: true });
  await expect(page.locator("[data-backup-destination]")).toHaveText(
    "Thư mục kho",
  );
  await button(page, /^Xem cả \d+ Truyện$/).click();
  await expect(row(page, "Truyện trang hai")).toBeVisible();
  const listCalls = await ipcCalls(page, "vault_backup_list");
  expect(listCalls.length).toBeGreaterThan(0);
  for (const { args } of listCalls) expect(args.req.destination).toBeNull();
  const shelfCalls = await ipcCalls(page, "lib_shelf_list");
  expect(shelfCalls.length).toBeGreaterThanOrEqual(2);
});

test("first backup sends null destination, saves path, shows published_utc_ms, and reuses saved destination", async ({
  page,
}) => {
  // Nghiệm thu P-B28: sao lưu đầu tiên gửi destination: null; lần sau gửi đích đã lưu; thẻ hiện giờ công bố từ vault_backup_list.
  await startTauri(page, {
    destination: "",
    vaultSynced: true,
    pickerResult: "E:\\Sao lưu\\Lilikan",
    emptyStories: true,
  });
  const library = row(page, "Toàn Thư viện");
  await expect(library).toContainText("Chưa có");
  await backupNow(library).click();
  await expect(job(page)).toContainText("Xong");
  await expect(page.locator("[data-backup-destination]")).toHaveText(
    "E:\\Sao lưu\\Lilikan",
  );
  await expect(library).toContainText(EXPECTED_PUBLISHED_TEXT);
  await expect(page.locator("[data-backup-card]")).toContainText(
    EXPECTED_PUBLISHED_TEXT,
  );

  const firstNow = (await ipcCalls(page, "vault_backup_now"))[0];
  expect(firstNow.args.req.destination).toBeNull();
  const listCalls = await ipcCalls(page, "vault_backup_list");
  expect(listCalls[0].args.req.destination).toBeNull();
  expect(listCalls.at(-1).args.req.destination).toBe("E:\\Sao lưu\\Lilikan");

  await button(job(page), "Đóng").click();
  await backupNow(library).click();
  await expect
    .poll(async () => (await ipcCalls(page, "vault_backup_now")).length)
    .toBe(2);
  const secondNow = (await ipcCalls(page, "vault_backup_now"))[1];
  expect(secondNow.args.req.destination).toBe("E:\\Sao lưu\\Lilikan");
});

test("destination picker uses vault_folder_pick without req and journal switch writes cfg_local_set", async ({
  page,
}) => {
  // Nghiệm thu P-B28: đổi nơi lưu gọi pickVaultFolder (vault_folder_pick); công tắc nhật ký gọi cfg_local_set.
  await startTauri(page, {
    destination: "D:\\Sao lưu cũ",
    pickerResult: "F:\\Sao lưu mới",
  });
  await button(page, "Đổi nơi lưu…").click();
  await expect(page.locator("[data-backup-destination]")).toHaveText(
    "F:\\Sao lưu mới",
  );
  const pickCalls = await ipcCalls(page, "vault_folder_pick");
  expect(pickCalls).toHaveLength(1);
  expect(pickCalls[0].args).toEqual({});
  const setCalls = await ipcCalls(page, "cfg_local_set");
  expect(setCalls[0].args.req).toMatchObject({
    key: "backup.destination",
    target: null,
    value: "F:\\Sao lưu mới",
  });

  const toggle = page.getByRole("switch", {
    name: "Đưa nhật ký vào bản sao lưu kho",
  });
  await toggle.click();
  await expect(toggle).toHaveAttribute("aria-checked", "false");
  const journalCalls = await ipcCalls(page, "cfg_local_set");
  expect(journalCalls[1].args.req).toMatchObject({
    key: "journal.in_backup",
    target: null,
    value: false,
  });
});

test("polls vault_job_status every 500ms, every 2000ms when minimized, and stops when done", async ({
  page,
}) => {
  // Nghiệm thu P-B28: đếm lần gọi vault_job_status theo chu kỳ 500 ms bằng đồng hồ giả P-B19.
  await freezePageClock(page);
  await startTauri(page, {
    destination: "E:\\Sao lưu",
    pollPhases: [
      { phase: "queued", item_count: 0, receipt: null, error: null },
      { phase: "running", item_count: 3, receipt: null, error: null },
      { phase: "running", item_count: 5, receipt: null, error: null },
      { phase: "running", item_count: 6, receipt: null, error: null },
      { phase: "done", item_count: 5, receipt: null, error: null },
    ],
  });
  await backupNow(row(page, "Toàn Thư viện")).click();
  await expect(job(page)).toContainText("Đang chờ tới lượt");
  expect(await ipcCalls(page, "vault_job_status")).toHaveLength(1);

  await page.clock.runFor(499);
  expect(await ipcCalls(page, "vault_job_status")).toHaveLength(1);

  await page.clock.runFor(1);
  await expect(job(page)).toContainText("Đang chạy · đã xử lý 3 mục");
  expect(await ipcCalls(page, "vault_job_status")).toHaveLength(2);

  await button(job(page), "Thu gọn thẻ việc nền").click();
  // P-F42: thu gọn vẫn hỏi, mỗi 2.000 ms; mở lại thì hỏi ngay.
  await page.clock.runFor(1999);
  expect(await ipcCalls(page, "vault_job_status")).toHaveLength(2);
  await page.clock.runFor(1);
  expect(await ipcCalls(page, "vault_job_status")).toHaveLength(3);

  await button(page, "Sao lưu · Toàn Thư viện").click();
  await expect(job(page)).toContainText("Đang chạy · đã xử lý 6 mục");
  expect(await ipcCalls(page, "vault_job_status")).toHaveLength(4);

  await page.clock.runFor(500);
  await expect(job(page)).toContainText("Xong");
  expect(await ipcCalls(page, "vault_job_status")).toHaveLength(5);

  await page.clock.runFor(1500);
  expect(await ipcCalls(page, "vault_job_status")).toHaveLength(5);
});

test("cancel returning cancelled=false keeps progress and shows no error", async ({
  page,
}) => {
  // Nghiệm thu P-B28: hủy trả cancelled = false thì thẻ giữ tiến độ đang có, không báo lỗi.
  await freezePageClock(page);
  await startTauri(page, {
    destination: "E:\\Sao lưu",
    cancelReturns: false,
    pollPhases: [
      { phase: "running", item_count: 4, receipt: null, error: null },
    ],
  });
  await backupNow(row(page, "Toàn Thư viện")).click();
  await expect(job(page)).toContainText("Đang chạy · đã xử lý 4 mục");
  await button(job(page), "Hủy").click();
  await expect
    .poll(async () => (await ipcCalls(page, "vault_job_cancel")).length)
    .toBe(1);
  await expect(job(page)).toContainText("Đang chạy · đã xử lý 4 mục");
  await expect(job(page).getByRole("alert")).toHaveCount(0);
  await page.clock.runFor(500);
  expect(await ipcCalls(page, "vault_job_status")).toHaveLength(2);
});

test("restores a vault via Tauri commands and opens the new vault folder from receipt", async ({
  page,
}) => {
  // Nghiệm thu P-B28: phục hồi đi qua vault_backup_restore và đọc vault_folder từ biên nhận thật.
  await startTauri(page, {
    destination: "E:\\Sao lưu",
    restoredFolder: "E:\\Viết\\Kho phục hồi",
    generations: [
      {
        id: ID(99),
        directory: "E:\\Sao lưu\\gen-1",
        commit_seq: 42,
        published_utc_ms: PUBLISHED_UTC_MS,
        journal: { status: "present", through_utc_ms: PUBLISHED_UTC_MS },
      },
    ],
  });
  await button(page, "Phục hồi toàn Thư viện…").click();
  await button(dialog(page), "Tiếp").click();
  await button(dialog(page), "Phục hồi").click();
  await expect(dialog(page)).toContainText(
    "Kho mới nằm ở Cài đặt › Dữ liệu › Kho.",
  );
  const restoreCalls = await ipcCalls(page, "vault_backup_restore");
  expect(restoreCalls).toHaveLength(1);
  expect(restoreCalls[0].args.req).toMatchObject({
    package_directory: "E:\\Sao lưu\\gen-1",
    // Gợi ý chỗ cạnh kho đang mở, tên theo giờ của bản sao lưu (P-G43).
    vault_folder: expect.stringMatching(/\\Kho phục hồi [\d-]+ \d\d-\d\d$/),
  });
  await button(dialog(page), "Mở kho mới").click();
  await expect
    .poll(async () => (await ipcCalls(page, "vault_open")).length)
    .toBe(2);
  const openCalls = await ipcCalls(page, "vault_open");
  expect(openCalls[1].args.req.vault_folder).toBe("E:\\Viết\\Kho phục hồi");
});

test("pauses backups in Tauri when vault opened with missing folder", async ({
  page,
}) => {
  // P-B28: ở chế độ Tauri, thư mục kho đi theo vault_status của vault_open; nơi lưu là chính thư mục đó (P-E90).
  await startTauri(page, {
    folderExists: false,
    hash: "",
  });
  await button(page, "Để sau, vẫn viết").click();
  await page.getByRole("link", { name: "Cài đặt", exact: true }).click();
  await page
    .locator("[data-settings-general] nav button")
    .filter({ hasText: "Dữ liệu" })
    .click();
  await expect(
    page.getByText(/sao lưu tạm dừng tới khi nối lại thư mục/i),
  ).toBeVisible();
  await expect(backupNow(row(page, "Toàn Thư viện"))).toBeDisabled();
});

test("P-E90 ca 9: losing the vault folder while Settings is open pauses «Sao lưu ngay» until it returns", async ({
  page,
}) => {
  await startTauri(page);
  const backUpNow = backupNow(row(page, "Toàn Thư viện"));
  const missing = page.locator("[data-vault-missing]");
  const comeBack = (exists) =>
    page.evaluate((value) => {
      window.__backupMock.setFolderExists(value);
      window.dispatchEvent(new Event("focus"));
    }, exists);
  await expect(backUpNow).toBeEnabled();

  await comeBack(false);
  await expect(missing).toBeVisible();
  await expect(page.getByText(/sao lưu tạm dừng tới khi/i)).toBeVisible();
  await expect(backUpNow).toBeDisabled();

  await comeBack(true);
  await expect(missing).toHaveCount(0);
  await expect(page.getByText(/sao lưu tạm dừng tới khi/i)).toHaveCount(0);
  await expect(backUpNow).toBeEnabled();

  // Mất đúng lúc trang đang đọc danh sách theo trạng thái cũ: kết quả cũ không được mở lại nút.
  await page.evaluate(() => window.__backupMock.holdListing());
  const listed = (await ipcCalls(page, "vault_backup_list")).length;
  await page.evaluate(() => {
    window.location.hash = "#/";
  });
  await page.evaluate(() => {
    window.location.hash = "#/settings/data";
  });
  await expect
    .poll(async () => (await ipcCalls(page, "vault_backup_list")).length)
    .toBeGreaterThan(listed);
  await comeBack(false);
  await expect(missing).toBeVisible();
  await page.evaluate(() => window.__backupMock.releaseListing());
  await expect(page.getByText(/sao lưu tạm dừng tới khi/i)).toBeVisible();
  await expect(backUpNow).toBeDisabled();
  expect(await ipcCalls(page, "vault_backup_now")).toHaveLength(0);
});

for (const kind of ["relink", "rebuild"]) {
  test(`P-E90 ca 1, 5: ${kind} on the missing-folder screen calls the real command and reports the opening`, async ({
    page,
  }) => {
    const folder = "E:\\Viết\\Kho dời sang";
    await startTauri(page, {
      folderExists: false,
      pickerResult: folder,
      hash: "",
    });
    if (kind === "relink") {
      await button(page, "Chỉ chỗ mới…").click();
    } else {
      await button(page, "Dựng lại bộ tệp từ bản làm việc…").click();
      await button(dialog(page), "Chọn…").click();
      await button(dialog(page), "Dựng lại").click();
    }
    await expect(dialog(page)).toContainText(folder);
    await expect
      .poll(async () =>
        (await ipcCalls(page, "vault_backup_auto"))
          .map(({ args }) => args.req.trigger)
          .filter((trigger) => trigger !== "screen_changed"),
      )
      .toEqual(["opened"]);
    await button(dialog(page), "Xong").click();
    const sent = await ipcCalls(
      page,
      kind === "relink" ? "vault_folder_relink" : "vault_rebuild_folder",
    );
    expect(sent.map(({ args }) => args.req)).toEqual([
      kind === "relink"
        ? { vault_folder: folder, op_id: expect.any(String) }
        : {
            destination: folder,
            op_id: expect.any(String),
            policy_version: 1,
            config_version: 1,
          },
    ]);
    await page.getByRole("link", { name: "Cài đặt", exact: true }).click();
    await page
      .locator("[data-settings-general] nav button")
      .filter({ hasText: "Dữ liệu" })
      .click();
    await expect(page.getByTitle(folder, { exact: true })).toBeVisible();
    await expect(page.locator("[data-vault-missing]")).toHaveCount(0);
    const reports = (await ipcCalls(page, "vault_backup_auto")).filter(
      ({ args }) => args.req.trigger !== "screen_changed",
    );
    expect(reports).toHaveLength(1);
  });
}

test("missing_codec, unsupported_table, and missing_record map to module names and close-only button", async ({
  page,
}) => {
  // Nghiệm thu P-B28: kiểm cả luồng thẻ UI (cầu mẫu) và backupError cho cả sao lưu lẫn phục hồi.
  await page.addInitScript(installSampleHook);
  await page.goto("/#/settings/data");
  await expect(
    page.getByRole("heading", { name: "Dữ liệu", exact: true }),
  ).toBeVisible({ timeout: 2000 });
  const ipc = sampleIpc(page.evaluate.bind(page));

  const results = await page.evaluate(async () => {
    const { backupError } =
      await import("/src/lib/features/settings/backup-text.ts");
    const err = (fields) => ({
      code: "io.unreadable",
      retry: false,
      detail: null,
      fields,
    });
    return {
      missingCodec: backupError(
        err([{ field: "m01_idea", reason_key: "missing_codec" }]),
        false,
      ),
      missingCodecRestore: backupError(
        err([{ field: "m01_idea", reason_key: "missing_codec" }]),
        true,
      ),
      trTerms: backupError(
        err([{ field: "tr_terms", reason_key: "unsupported_table" }]),
        false,
      ),
      trTermsRestore: backupError(
        err([{ field: "tr_terms", reason_key: "unsupported_table" }]),
        true,
      ),
      ideasTable: backupError(
        err([{ field: "ideas", reason_key: "unsupported_table" }]),
        false,
      ),
      deduped: backupError(
        err([
          { field: "tr_terms", reason_key: "unsupported_table" },
          { field: "tr_sources", reason_key: "unsupported_table" },
          { field: "ideas", reason_key: "unsupported_table" },
          { field: "m01_idea", reason_key: "missing_codec" },
        ]),
        true,
      ),
      unknownTable: backupError(
        err([{ field: "mystery_tbl", reason_key: "unsupported_table" }]),
        true,
      ),
      unknownModule: backupError(
        err([{ field: "m99_unknown", reason_key: "missing_codec" }]),
        true,
      ),
      missingRecord: backupError(
        err([{ field: "doc_1", reason_key: "missing_record" }]),
        false,
      ),
      missingRecordRestore: backupError(
        err([{ field: "doc_1", reason_key: "missing_record" }]),
        true,
      ),
    };
  });

  expect(results.missingCodec.message).toBe(
    "Chưa sao lưu được vì phần Ý tưởng chưa hỗ trợ sao lưu ở bản này.",
  );
  expect(results.missingCodec.message).not.toContain("{module}");
  expect(results.missingCodec.message).not.toContain("m01_idea");
  expect(results.missingCodec.action).toBe("close");
  expect(results.missingCodec.label).toBe("Đóng");
  expect(results.missingCodecRestore).toEqual(results.missingCodec);

  expect(results.trTerms.message).toContain("Đối chiếu bản dịch");
  expect(results.trTerms.message).not.toContain("tr_terms");
  expect(results.trTerms.action).toBe("close");
  expect(results.trTermsRestore).toEqual(results.trTerms);

  expect(results.ideasTable.message).toContain("Ý tưởng");
  expect(results.ideasTable.message).not.toContain("ideas");
  expect(results.ideasTable.action).toBe("close");

  expect(results.deduped.message).toBe(
    "Chưa sao lưu được vì phần Đối chiếu bản dịch, Ý tưởng chưa hỗ trợ sao lưu ở bản này.",
  );
  expect(results.deduped.action).toBe("close");

  expect(results.unknownTable.message).toBe(
    "Không đọc được tệp này. Tệp có thể bị hỏng hoặc không phải của Lilikan.",
  );
  expect(results.unknownTable.message).not.toContain("mystery_tbl");
  expect(results.unknownTable.action).toBe("close");

  expect(results.unknownModule.message).toBe(results.unknownTable.message);
  expect(results.unknownModule.message).not.toContain("m99_unknown");
  expect(results.unknownModule.action).toBe("close");

  expect(results.missingRecord.message).toBe(results.unknownTable.message);
  expect(results.missingRecord.action).toBe("close");
  expect(results.missingRecord.label).toBe("Đóng");
  expect(results.missingRecordRestore).toEqual(results.missingRecord);

  // Kiểm hiển thị trên thẻ việc nền thật qua cầu mẫu.
  await ipc.fail("vaultBackupNow", 1, "io.unreadable", {
    fields: [{ field: "m01_idea", reason_key: "missing_codec" }],
  });
  await backupNow(row(page, "Mùa gió chướng")).click();
  await expect(job(page).getByRole("alert")).toContainText("Ý tưởng");
  await expect(job(page)).not.toContainText("m01_idea");
  await expect(job(page)).not.toContainText("{module}");
  await expect(job(page).getByRole("button")).toHaveCount(2);
  await expect(button(job(page), "Thu gọn thẻ việc nền")).toHaveCount(1);
  await expect(button(job(page), "Đóng")).toHaveCount(1);
  await button(job(page), "Đóng").click();

  await ipc.fail("vaultBackupNow", 2, "io.unreadable", {
    fields: [{ field: "tr_terms", reason_key: "unsupported_table" }],
  });
  await backupNow(row(page, "Mùa gió chướng")).click();
  await expect(job(page).getByRole("alert")).toContainText(
    "Đối chiếu bản dịch",
  );
  await expect(job(page)).not.toContainText("tr_terms");
  await expect(job(page).getByRole("button")).toHaveCount(2);
  await expect(button(job(page), "Thu gọn thẻ việc nền")).toHaveCount(1);
  await expect(button(job(page), "Đóng")).toHaveCount(1);
  await button(job(page), "Đóng").click();

  await ipc.fail("vaultBackupNow", 3, "io.unreadable", {
    fields: [{ field: "ideas", reason_key: "unsupported_table" }],
  });
  await backupNow(row(page, "Mùa gió chướng")).click();
  await expect(job(page).getByRole("alert")).toContainText("Ý tưởng");
  await expect(job(page).getByRole("button")).toHaveCount(2);
  await expect(button(job(page), "Thu gọn thẻ việc nền")).toHaveCount(1);
  await expect(button(job(page), "Đóng")).toHaveCount(1);
  await button(job(page), "Đóng").click();

  await ipc.fail("vaultBackupNow", 4, "io.unreadable", {
    fields: [{ field: "doc_1", reason_key: "missing_record" }],
  });
  await backupNow(row(page, "Mùa gió chướng")).click();
  await expect(job(page).getByRole("alert")).toContainText("Không đọc được");
  await expect(button(job(page), "Thử lại")).toHaveCount(0);
  await expect(job(page).getByRole("button")).toHaveCount(2);
  await expect(button(job(page), "Đóng")).toHaveCount(1);
});

const THREE_GENERATIONS = [
  {
    id: ID(290),
    directory: "E:\\Sao lưu\\gen-290",
    commit_seq: 290,
    published_utc_ms: PUBLISHED_UTC_MS - 172_800_000,
    journal: { status: "present", through_utc_ms: PUBLISHED_UTC_MS },
  },
  {
    id: ID(355),
    directory: "E:\\Sao lưu\\gen-355",
    commit_seq: 355,
    published_utc_ms: PUBLISHED_UTC_MS - 86_400_000,
    journal: { status: "present", through_utc_ms: PUBLISHED_UTC_MS },
  },
  {
    id: ID(412),
    directory: "E:\\Sao lưu\\gen-412",
    commit_seq: 412,
    published_utc_ms: PUBLISHED_UTC_MS,
    journal: { status: "present", through_utc_ms: PUBLISHED_UTC_MS },
  },
];

test("rejects OneDrive destination before cfg_local_set and keeps previous destination across visits", async ({
  page,
}) => {
  // B1 (PR #547): xác thực đích qua vault_backup_list trước khi ghi cfg_local_set.
  await startTauri(page, {
    destination: "D:\\Backups",
    pickerResult: "C:\\Users\\An\\OneDrive",
    emptyStories: true,
    generations: THREE_GENERATIONS,
  });
  await expect(page.locator("[data-backup-card]")).toContainText(
    EXPECTED_PUBLISHED_TEXT,
  );
  await button(page, "Đổi nơi lưu…").click();
  await expect(dialog(page)).toContainText("OneDrive");
  await expect(button(dialog(page), "Chọn thư mục trên máy…")).toBeVisible();
  expect(await ipcCalls(page, "cfg_local_set")).toHaveLength(0);

  await page.keyboard.press("Escape");
  await expect(dialog(page)).toHaveCount(0);
  await expect(page.locator("[data-backup-destination]")).toHaveText(
    "D:\\Backups",
  );
  await expect(page.locator("[data-backup-card]")).toContainText(
    EXPECTED_PUBLISHED_TEXT,
  );

  // Rời Cài đặt rồi mở lại để chắc thiết lập thật và danh sách phục hồi cũ còn nguyên.
  await page.evaluate(() => {
    location.hash = "#/library";
  });
  await expect(
    page.getByRole("heading", { name: "Dữ liệu", exact: true }),
  ).toHaveCount(0);
  await page.evaluate(() => {
    location.hash = "#/settings/data";
  });
  await expect(
    page.getByRole("heading", { name: "Dữ liệu", exact: true }),
  ).toBeVisible();

  const saved = await page.evaluate(() =>
    window.__TAURI_INTERNALS__.invoke("cfg_local_get", {
      req: { key: "backup.destination", target: null },
    }),
  );
  expect(saved).toEqual({ value: "D:\\Backups" });
  await expect(page.locator("[data-backup-destination]")).toHaveText(
    "D:\\Backups",
  );
  await expect(page.locator("[data-backup-card]")).toContainText(
    EXPECTED_PUBLISHED_TEXT,
  );

  await button(page, "Phục hồi toàn Thư viện…").click();
  await expect(dialog(page)).toContainText("412");
});

test("reverses oldest-first generations for RestoreDialog while keeping coverage by ID", async ({
  page,
}) => {
  // Nên sửa #1 (PR #547): P-A35 trả cũ → mới; hộp phục hồi phải chọn sẵn 412 thay vì 290.
  await startTauri(page, {
    destination: "E:\\Sao lưu",
    emptyStories: true,
    generations: THREE_GENERATIONS,
  });
  await expect(page.locator("[data-backup-card]")).toContainText(
    EXPECTED_PUBLISHED_TEXT,
  );
  await expect(row(page, "Toàn Thư viện")).toContainText(
    EXPECTED_PUBLISHED_TEXT,
  );

  await button(page, "Phục hồi toàn Thư viện…").click();
  await button(dialog(page), "Tiếp").click();
  await expect(dialog(page)).toContainText("412");
  await expect(dialog(page)).not.toContainText("290");
  await button(dialog(page), "Phục hồi").click();

  await expect
    .poll(async () => (await ipcCalls(page, "vault_backup_restore")).length)
    .toBe(1);
  const restoreCalls = await ipcCalls(page, "vault_backup_restore");
  expect(restoreCalls[0].args.req.package_directory).toBe(
    "E:\\Sao lưu\\gen-412",
  );
});

test("P-G59 ca 1, 3: Settings names unchecked and damaged old packages as the real core lists it", async ({
  page,
}) => {
  await startTauri(page, {
    destination: "E:\\Sao lưu",
    emptyStories: true,
    generations: THREE_GENERATIONS,
    unreadable: unreadableCases,
  });
  const [unchecked, , damaged] = unreadableCases.map(({ published_utc_ms }) =>
    new Date(published_utc_ms).toLocaleDateString("vi-VN", {
      day: "2-digit",
      month: "2-digit",
      year: "numeric",
    }),
  );
  // Bản đọc được mà sai nội dung là bản hỏng, không phải bản chờ kiểm.
  await expect(row(page, "Toàn Thư viện")).toContainText(
    `2 bản cũ chưa kiểm được: ${unchecked}, bản số 12 · Một bản cũ bị hỏng: ${damaged}`,
  );
});

test("dismissing destination picker with null does not write cfg_local_set", async ({
  page,
}) => {
  // Nên sửa #2 (PR #547): pickerResult: null không được rơi về giá trị mặc định.
  await startTauri(page, {
    destination: "D:\\Sao lưu cũ",
    pickerResult: null,
  });
  await button(page, "Đổi nơi lưu…").click();
  await expect
    .poll(async () => (await ipcCalls(page, "vault_folder_pick")).length)
    .toBe(1);
  expect(await ipcCalls(page, "cfg_local_set")).toHaveLength(0);
  await expect(page.locator("[data-backup-destination]")).toHaveText(
    "D:\\Sao lưu cũ",
  );
  await expect(dialog(page)).toHaveCount(0);
});

// P-G65, ca 1c, 3, 4, 4b, 4c, 6: chữ của hộp theo đúng tệp mẫu mà bộ thử Rust so với lõi thật.
const JOURNAL_THROUGH = PUBLISHED_UTC_MS - 3_600_000;
const throughText = (utcMs, year) => {
  const date = new Date(utcMs);
  const two = (value) => String(value).padStart(2, "0");
  const day = `${two(date.getDate())}/${two(date.getMonth() + 1)}${year ? `/${date.getFullYear()}` : ""}`;
  return `Nhật ký tới ${day} ${two(date.getHours())}:${two(date.getMinutes())}`;
};
const JOURNAL_TEXT = {
  present: throughText(JOURNAL_THROUGH, false),
  damaged: "Nhật ký hỏng",
  missing: "Không có nhật ký",
  not_included: "Không kèm nhật ký",
};
const RESULT_TEXT = {
  restored: "Nhật ký cá nhân Đã phục hồi",
  damaged:
    "Nhật ký chưa phục hồi được, còn trong bản sao lưu. Tệp nhật ký ở đó bị hỏng.",
  missing: "Nhật ký chưa phục hồi được. Bản sao lưu không còn tệp nhật ký.",
  unreadable:
    "Nhật ký chưa phục hồi được, còn trong bản sao lưu. Chưa đọc được tệp nhật ký ở nơi lưu.",
  not_included: "Bản sao lưu không kèm nhật ký",
  format_newer:
    "Nhật ký chưa phục hồi được, còn trong bản sao lưu. Cần cập nhật Lilikan để đọc nhật ký này.",
};

for (const { journal, result } of [
  ...journalCases,
  // Danh sách chưa mở tệp nên không biết nhật ký do app mới hơn tạo; chỉ biên nhận nói được.
  { journal: { status: "present" }, result: "format_newer" },
  // Tệp đọc được lúc liệt kê rồi không đọc được nữa khi phục hồi, như khi ổ bị rút.
  { journal: { status: "present" }, result: "unreadable" },
]) {
  test(`restore dialog tells the journal truth: ${journal.status} then ${result}`, async ({
    page,
  }) => {
    const listed = { ...journal };
    if (listed.status === "present") listed.through_utc_ms = JOURNAL_THROUGH;
    await startTauri(page, {
      destination: "E:\\Sao lưu",
      restoredFolder: "E:\\Viết\\Kho phục hồi",
      restoredJournal: result,
      generations: [
        {
          id: ID(99),
          directory: "E:\\Sao lưu\\gen-1",
          commit_seq: 42,
          published_utc_ms: PUBLISHED_UTC_MS,
          journal: listed,
        },
      ],
    });
    await button(page, "Phục hồi toàn Thư viện…").click();
    await expect(dialog(page)).toContainText(
      `Mốc 42 · ${JOURNAL_TEXT[journal.status]}`,
    );
    await button(dialog(page), "Tiếp").click();
    await expect(dialog(page)).toContainText(
      `Nhật ký cá nhân ${JOURNAL_TEXT[journal.status]}`,
    );
    await button(dialog(page), "Phục hồi").click();
    await expect(dialog(page)).toContainText(RESULT_TEXT[result]);
  });
}

test("restore dialog names the year of a journal older than its backup", async ({
  page,
}) => {
  const through = PUBLISHED_UTC_MS - 60 * 86_400_000;
  await startTauri(page, {
    destination: "E:\\Sao lưu",
    generations: [
      {
        id: ID(99),
        directory: "E:\\Sao lưu\\gen-1",
        commit_seq: 42,
        published_utc_ms: PUBLISHED_UTC_MS,
        journal: { status: "present", through_utc_ms: through },
      },
    ],
  });
  await button(page, "Phục hồi toàn Thư viện…").click();
  await expect(dialog(page)).toContainText(throughText(through, true));
});

test("sample bridge answers journals like the real core", async ({ page }) => {
  await page.goto("/");
  const answer = await page.evaluate(async () => {
    const { sampleBackup } = await import("/src/lib/bridge/sample-backup.ts");
    const { commands } = sampleBackup(sessionStorage, {}, () => []);
    const rows = [];
    for (const included of [true, false]) {
      await commands.cfgLocalSet({
        op_id: crypto.randomUUID(),
        key: "journal.in_backup",
        target: null,
        value: included,
      });
      const run = async (submitted) => {
        const { job_id } = await submitted;
        let status;
        do {
          await new Promise((resolve) => setTimeout(resolve, 20));
          status = await commands.vaultJobStatus({ job_id });
        } while (status.phase === "queued" || status.phase === "running");
        return status;
      };
      const scope = { kind: "library" };
      await run(
        commands.vaultBackupNow({
          op_id: crypto.randomUUID(),
          destination: null,
          scope,
        }),
      );
      const listing = await commands.vaultBackupList({
        destination: null,
        scope,
      });
      const newest = listing.generations.reduce((a, b) =>
        a.commit_seq > b.commit_seq ? a : b,
      );
      const restored = await run(
        commands.vaultBackupRestore({
          op_id: crypto.randomUUID(),
          package_directory: newest.directory,
          vault_folder: `E:\\Viết\\Kho ${included}`,
        }),
      );
      const journal = { ...newest.journal };
      if ("through_utc_ms" in journal) journal.through_utc_ms = 0;
      rows.push({ journal, result: restored.receipt?.journal });
    }
    return rows;
  });
  expect(answer).toEqual(
    journalCases.filter(({ journal }) =>
      ["present", "not_included"].includes(journal.status),
    ),
  );
});
