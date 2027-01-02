// nhóm: settings, app
// P-F42 Phần 2, hàng 2b, 2b2, 2c, 9b: việc nền của mọi màn có chung một ô ở góc dưới, và nối lại kho không khóa app.
import { expect, test } from "@playwright/test";
import {
  freezePageClock,
  installSampleHook,
  sampleIpc,
} from "./support/sample-ipc";

const button = (root, name) => root.getByRole("button", { name, exact: true });
const heading = (page) => page.getByRole("heading", { level: 1 });
const card = (page) => page.getByRole("region", { name: "Việc nền" });
const dialog = (page) => page.getByRole("dialog");
// Ô ở góc dưới khi đang ở ngoài Cài đặt › Dữ liệu.
const slot = (page) =>
  page
    .getByRole("region", { name: "Thanh trạng thái", exact: true })
    .getByRole("button");
const mark = (page, state) => slot(page).locator(`[data-state="${state}"]`);
const go = (page, hash) =>
  page.evaluate((next) => {
    location.hash = next;
  }, hash);
const status = (extra = {}) => ({
  phase: "done",
  item_count: 1,
  receipt: null,
  error: null,
  ...extra,
});
const FULL = { code: "io.disk_full", retry: false, detail: null, fields: null };

async function open(page, url) {
  await page.addInitScript(installSampleHook);
  await page.goto(url);
  return sampleIpc(page.evaluate.bind(page));
}

async function library(page) {
  await go(page, "#/library");
  await expect(heading(page)).toHaveText("Thư viện");
}

const addFaults = (page, faults) =>
  page.evaluate(
    (list) => globalThis.lilikanSample.faults.push(...list),
    faults,
  );

// Bắt đầu xuất Truyện đầu tiên và giữ lượt hỏi tiến độ đầu, để rời màn khi còn đang chạy. Trả tên việc và hàm thả
// lượt đang giữ; `then` là trạng thái của lượt hỏi kế.
async function startExport(page, ipc, then) {
  await addFaults(page, [
    { command: "vaultJobStatus", hold: true },
    ...(then ? [{ command: "vaultJobStatus", replace: then }] : []),
  ]);
  await button(page, "Chọn…").click();
  await expect(button(page, "Xuất")).toBeEnabled();
  await button(page, "Xuất").click();
  await expect.poll(ipc.held).toHaveLength(1);
  const [{ callNumber }] = await ipc.held();
  return {
    title: (await card(page).locator("strong").textContent()).trim(),
    resume: () => ipc.release("vaultJobStatus", callNumber),
  };
}

test.describe("row 2b: Markdown export", () => {
  test("the slot follows a running export and opens its result once", async ({
    page,
  }) => {
    const ipc = await open(page, "/#/p/export-markdown");
    const { title, resume } = await startExport(page, ipc);
    await expect(slot(page)).toHaveCount(0);
    await library(page);
    await expect(slot(page)).toHaveText(`${title} Mở lại`);
    await expect(mark(page, "running")).toHaveCount(1);
    await resume();
    await expect(slot(page)).toHaveText(`Xong · ${title} Mở lại`, {
      timeout: 10000,
    });
    await expect(mark(page, "up_to_date")).toHaveCount(1);
    await slot(page).click();
    await expect(page).toHaveURL(/#\/p\/export-markdown$/);
    await expect(heading(page)).toHaveText(/^Đã xuất/);
    await expect(slot(page)).toHaveCount(0);
    // Đã thấy kết quả tại màn: không nhắc lại, dù chưa đóng thẻ.
    await library(page);
    await expect(slot(page)).toHaveCount(0);
  });

  test("an export that fails away says so and leads back to its error", async ({
    page,
  }) => {
    const ipc = await open(page, "/#/p/export-markdown");
    const { title, resume } = await startExport(
      page,
      ipc,
      status({ phase: "failed", error: FULL }),
    );
    await library(page);
    await resume();
    await expect(slot(page)).toHaveText(`Lỗi · ${title} Mở lại`, {
      timeout: 10000,
    });
    await expect(mark(page, "failed")).toHaveCount(1);
    await expect(dialog(page)).toHaveCount(0);
    await slot(page).click();
    await expect(card(page).getByRole("alert")).toBeVisible();
    await expect(slot(page)).toHaveCount(0);
  });

  test("a minimized window asks nothing about the export, and asks once as soon as it is back", async ({
    page,
  }) => {
    await freezePageClock(page);
    const ipc = await open(page, "/#/p/export-markdown");
    const { resume } = await startExport(
      page,
      ipc,
      status({ phase: "running" }),
    );
    await library(page);
    const asked = async () =>
      (await ipc.calls()).filter(({ command }) => command === "vaultJobStatus")
        .length;
    const visibility = (hidden) =>
      page.evaluate((value) => {
        Object.defineProperty(document, "hidden", {
          configurable: true,
          get: () => value,
        });
        document.dispatchEvent(new Event("visibilitychange"));
      }, hidden);
    // Thu nhỏ khi đang chờ trả lời, rồi khi đang chờ tới nhịp kế: cả hai đều thôi hỏi.
    await visibility(true);
    await resume();
    await page.clock.runFor(10_000);
    expect(await asked()).toBe(1);
    await addFaults(page, [
      {
        command: "vaultJobStatus",
        callNumber: 2,
        replace: status({ phase: "running" }),
      },
    ]);
    await visibility(false);
    await expect.poll(asked).toBe(2);
    await visibility(true);
    await page.clock.runFor(10_000);
    expect(await asked()).toBe(2);
    await visibility(false);
    await expect.poll(asked).toBe(3);
    await expect(mark(page, "up_to_date")).toHaveCount(1);
  });

  test("a cancelled export leaves no slot", async ({ page }) => {
    const ipc = await open(page, "/#/p/export-markdown");
    const { resume } = await startExport(page, ipc);
    await button(card(page), "Hủy").click();
    await library(page);
    await expect(slot(page)).toHaveCount(1);
    await resume();
    await expect(slot(page)).toHaveCount(0, { timeout: 10000 });
  });
});

// Gói nhỏ nhất màn nhập đọc được; lõi trả thật có nhiều trường hơn ở `import-package.spec.js`.
const PREVIEW = {
  status: "ready",
  package_path: "D:\\Gói\\Mua-gio-chuong.lilikan",
  story_title: "Mùa gió chướng",
  package_utc_ms: 0,
  new_count: 1,
  same_count: 0,
  kind_counts: [
    { kind: "chapter", new: 1, same: 0, different: 0, collides: 0 },
  ],
  items: [],
  pulled_items: [],
  conflicts: [],
  story_copy_blocked: null,
  other_library: false,
  job_id: "0195c000-0000-7000-8000-000000000099",
  scope: { kind: "story", id: "0195c000-0000-7000-8000-000000000001" },
  snapshot_commit_seq: 355,
  missing_endpoints: [],
  matches: [],
  unsupported_codecs: [],
};
const IMPORT = "Nhập gói · Mua-gio-chuong.lilikan";

for (const [name, result, label, state] of [
  [
    "a full disk",
    status({ phase: "failed", error: FULL }),
    `Lỗi · ${IMPORT} Mở lại`,
    "failed",
  ],
  [
    "items left over",
    status({
      receipt: {
        leftover_items: [
          {
            kind: "chapter",
            id: "0195c000-0000-7000-8000-000000000007",
            title: null,
            chapter_no: null,
            story_title: "Mùa gió chướng",
            reason: "conflict.state",
          },
        ],
      },
    }),
    `Xong, còn 1 mục chưa xử lý · ${IMPORT} Mở lại`,
    "pending",
  ],
]) {
  test(`row 2b: a package import that ends away with ${name} is reported`, async ({
    page,
  }) => {
    const ipc = await open(page, "/#/p/import-package");
    await addFaults(page, [
      { command: "vaultImportPreview", callNumber: 1, replace: PREVIEW },
      { command: "vaultJobStatus", callNumber: 2, replace: result },
    ]);
    await ipc.hold("vaultJobStatus", 1);
    await button(page, "Chọn tệp gói…").click();
    await button(page, "Nhập").click();
    await expect.poll(ipc.held).toHaveLength(1);
    await library(page);
    await expect(slot(page)).toHaveText(`${IMPORT} Mở lại`);
    await ipc.release("vaultJobStatus", 1);
    await expect(slot(page)).toHaveText(label, { timeout: 10000 });
    await expect(mark(page, state)).toHaveCount(1);
    await slot(page).click();
    await expect(page).toHaveURL(/#\/p\/import-package$/);
    await expect(card(page)).toBeVisible();
    await expect(slot(page)).toHaveCount(0);
  });
}

test("row 2c: the slot names the failed job first, then the one that started last", async ({
  page,
}) => {
  const ipc = await open(page, "/#/settings/data");
  const row = page
    .getByRole("table", { name: "Độ phủ sao lưu theo phạm vi" })
    .getByRole("row", { name: /Mùa gió chướng/ });
  await ipc.hold("vaultJobStatus", 1);
  await row.getByRole("button", { name: /^Sao lưu ngay/ }).click();
  await expect.poll(ipc.held).toHaveLength(1);
  const { req } = (await ipc.calls()).find(
    ({ command }) => command === "vaultJobStatus",
  );
  // Lượt sao lưu chạy suốt ca.
  await addFaults(
    page,
    Array(60).fill({
      command: "vaultJobStatus",
      match: req,
      replace: status({ phase: "running" }),
    }),
  );
  await ipc.release("vaultJobStatus", 1);
  await button(card(page), "Thu gọn thẻ việc nền").click();
  await go(page, "#/p/export-markdown");
  await expect(slot(page)).toHaveText("Sao lưu · Mùa gió chướng");
  const { title, resume } = await startExport(
    page,
    ipc,
    status({ phase: "failed", error: FULL }),
  );
  await library(page);
  // Cùng đang chạy: việc bắt đầu sau.
  await expect(slot(page)).toHaveText(`${title} Mở lại`);
  await resume();
  await expect(slot(page)).toHaveText(`Lỗi · ${title} Mở lại`, {
    timeout: 10000,
  });
  await slot(page).click();
  await expect(page).toHaveURL(/#\/p\/export-markdown$/);
  // Lỗi đã thấy tại màn: ô nói tới việc còn lại, và bấm vào mở đúng thẻ của nó.
  await expect(slot(page)).toHaveText("Sao lưu · Mùa gió chướng");
  await slot(page).click();
  await expect(
    card(page).filter({ hasText: "Sao lưu · Mùa gió chướng" }),
  ).toBeVisible();
});

test.describe("row 2b2: finding the vault folder again runs in the background", () => {
  const missing = (page) => page.locator("[data-vault-missing]");

  async function start(page, query = "") {
    const ipc = await open(page, `/?backup-missing=workspace${query}`);
    await button(page, "Để sau, vẫn viết").click();
    await go(page, "#/settings/data");
    await expect(missing(page)).toBeVisible();
    return ipc;
  }

  test("rebuilding leaves the app usable and reports in the slot", async ({
    page,
  }) => {
    const ipc = await start(page);
    await ipc.hold("vaultJobStatus", 1);
    await button(missing(page), "Dựng lại bộ tệp từ bản làm việc…").click();
    // Hàng 9b: chưa biết chỗ nào dùng được thì con trỏ ở nút chọn, không ở dấu ×.
    await expect(button(dialog(page), "Chọn…")).toBeFocused();
    await button(dialog(page), "Chọn…").click();
    await button(dialog(page), "Dựng lại").click();
    await expect.poll(ipc.held).toHaveLength(1);
    await expect(dialog(page)).toHaveCount(0);
    await expect(card(page)).toContainText("Dựng lại bộ tệp kho");
    await expect(card(page)).toContainText("Bạn vẫn viết được trong lúc chạy.");
    await button(card(page), "Thu gọn thẻ việc nền").click();
    await library(page);
    await expect(slot(page)).toHaveText("Dựng lại bộ tệp kho");
    await ipc.release("vaultJobStatus", 1);
    await expect(slot(page)).toHaveText("Đã dựng lại bộ tệp kho", {
      timeout: 10000,
    });
    await expect(dialog(page)).toHaveCount(0);
    await slot(page).click();
    await expect(card(page)).toContainText("Kho đang trỏ tới E:\\Viết");
  });

  test("row 9b: closing the finished card in Settings returns to «Dữ liệu»", async ({
    page,
  }) => {
    await start(page);
    await button(missing(page), "Dựng lại bộ tệp từ bản làm việc…").click();
    await button(dialog(page), "Chọn…").click();
    await button(dialog(page), "Dựng lại").click();
    await expect(card(page)).toContainText("Kho đang trỏ tới");
    await expect(missing(page)).toHaveCount(0);
    await button(card(page), "Đóng").click();
    await expect(card(page)).toHaveCount(0);
    await expect(
      page.getByRole("heading", { name: "Dữ liệu", exact: true }),
    ).toBeFocused();
  });

  for (const minimized of [false, true]) {
    test(`a folder of another vault is still reported after leaving Settings${minimized ? ", card minimized" : ""}`, async ({
      page,
    }) => {
      const ipc = await start(page, "&backup-picker=other-vault");
      await ipc.hold("vaultJobStatus", 1);
      await button(missing(page), "Chỉ chỗ mới…").click();
      await expect.poll(ipc.held).toHaveLength(1);
      if (minimized) await button(card(page), "Thu gọn thẻ việc nền").click();
      await library(page);
      await ipc.release("vaultJobStatus", 1);
      if (minimized) {
        await expect(slot(page)).toHaveText("Chưa nối lại được thư mục kho", {
          timeout: 10000,
        });
        await expect(mark(page, "failed")).toHaveCount(1);
        await slot(page).click();
      }
      await expect(card(page).getByRole("alert")).toHaveText(
        /thuộc một kho khác/,
        { timeout: 10000 },
      );
      await expect(dialog(page)).toHaveCount(0);
      await expect(button(card(page), "Chọn thư mục khác…")).toBeVisible();
    });
  }

  test("three failed progress reads are told in the slot, never in a dialog", async ({
    page,
  }) => {
    await freezePageClock(page);
    const ipc = await start(page);
    for (const call of [2, 3, 4])
      await ipc.fail("vaultJobStatus", call, "internal.bug");
    await button(missing(page), "Chỉ chỗ mới…").click();
    await button(card(page), "Thu gọn thẻ việc nền").click();
    for (const count of [2, 3, 4]) {
      await page.clock.runFor(2000);
      await expect
        .poll(
          async () =>
            (await ipc.calls()).filter(
              ({ command }) => command === "vaultJobStatus",
            ).length,
        )
        .toBe(count);
    }
    const unread = "Chưa đọc được tiến độ · Nối lại thư mục kho";
    await expect(button(page, unread)).toBeVisible();
    await expect(dialog(page)).toHaveCount(0);
    await button(page, unread).click();
    await expect(card(page)).toContainText(unread);
    await button(card(page), "Thử lại").click();
    await expect(card(page)).toContainText("Kho đang trỏ tới");
  });
});
