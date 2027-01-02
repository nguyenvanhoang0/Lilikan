// nhóm: settings
// P-G72, phần hộp Phục hồi: phần viết sau bản sao lưu cả kho. Việc ghép ở lõi: `tests/restore_merge.rs`.
import { expect, test } from "@playwright/test";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

const TAKE = "Lấy cả phần viết sau bản này";
const button = (page, name) => page.getByRole("button", { name, exact: true });
const dialog = (page) => page.getByRole("dialog");
const later = (page) => dialog(page).locator("[data-later]");
const take = (page) => dialog(page).getByRole("checkbox", { name: TAKE });
const done = (page) => page.getByRole("dialog", { name: "Đã phục hồi" });

async function open(page, query, hash = "#/settings/data") {
  await page.addInitScript(installSampleHook);
  await page.goto(`/${query}${hash}`);
  return sampleIpc(page.evaluate.bind(page));
}

// Ba lối vào hộp: Cài đặt, màn chưa mở kho, kho hỏng (ca 10). Dừng ở bước chọn thế hệ.
const ENTRIES = {
  settings: async (page, query) => {
    const ipc = await open(page, `?${query}`);
    await button(page, "Phục hồi toàn Thư viện…").click();
    return ipc;
  },
  closed: async (page, query) => {
    const ipc = await open(page, `?backup-found=library&${query}`, "");
    await button(page, "Mở kho…").click();
    await button(dialog(page), "Phục hồi từ bản này…").click();
    return ipc;
  },
  damaged: async (page, query) => {
    const ipc = await open(page, `?backup-workspace=damaged&${query}`, "");
    await button(page, "Phục hồi từ bản sao lưu…").click();
    return ipc;
  },
};

const included = async (ipc) =>
  (await ipc.calls())
    .filter((call) => call.command === "vaultBackupRestore")
    .map((call) => call.req.include_later);

const generation = (id, commit_seq, extras = {}) => ({
  id,
  directory: `D:\\Sao lưu\\${id}`,
  commit_seq,
  journal: {
    status: "present",
    through_utc_ms: new Date(2026, 11, commit_seq, 7, 5).getTime(),
  },
  published_utc_ms: new Date(2026, 11, commit_seq, 7, 10).getTime(),
  ...extras,
});

// Danh sách thế hệ do bộ thử đặt, cho hình dạng mà kho mẫu không có.
async function listed(page, generations) {
  await page.addInitScript((items) => {
    const replace = {
      state: "up_to_date",
      generations: items,
      coverage: null,
      failure: null,
      destination: "D:\\Sao lưu",
      follows_vault: false,
      same_drive: false,
      unavailable: null,
      vault_folder_unavailable: null,
    };
    for (let count = 0; count < 20; count += 1)
      globalThis.lilikanSample.faults.push({
        command: "vaultBackupList",
        match: { scope: { kind: "library" } },
        replace,
      });
  }, generations);
}

// Ca 2, 9, 10: nói trước khi lấy, chọn sẵn ở bản mới nhất, và nói lại sau khi xong.
for (const [entry, start] of Object.entries(ENTRIES)) {
  test(`P-G72 the newest backup brings the later writing from ${entry} (2, 9, 10)`, async ({
    page,
  }) => {
    const ipc = await start(page, "backup-later=taken");
    await button(dialog(page), "Tiếp").click();
    await expect(later(page)).toContainText(
      /^Bản sao lưu cả kho lúc \d\d:\d\d, 12\/12\/2026\. Có 2 Truyện được sao lưu sau đó, mới nhất \d\d:\d\d, 12\/12\/2026\./,
    );
    await expect(take(page)).toBeChecked();
    await expect(later(page)).toContainText(
      entry === "damaged"
        ? /Phần ở Thư viện tới \d\d:\d\d, 12\/12\/2026\.$/
        : /Phần ở Thư viện và nhật ký viết tới \d\d:\d\d, 12\/12\/2026\.$/,
    );
    await button(dialog(page), "Phục hồi").click();
    await expect(done(page).locator("[data-later-taken]")).toHaveText(
      "Đã lấy cả phần viết sau của 2 Truyện.",
    );
    await expect(done(page).locator("[data-later-problems]")).toHaveCount(0);
    await expect(done(page)).not.toContainText("Nhập gói");
    expect(await included(ipc)).toEqual([true]);
  });
}

// Ca 5, 5b: gói hỏng thì nêu tên, lý do và lối làm lại; lùi về gói trước thì nói giờ.
for (const [entry, start] of Object.entries(ENTRIES)) {
  test(`P-G72 damaged story backups are named from ${entry} (5, 5b)`, async ({
    page,
  }) => {
    await start(page, "backup-later=damaged");
    await button(dialog(page), "Tiếp").click();
    await expect(later(page)).toContainText("Có 1 Truyện được sao lưu sau đó");
    await button(dialog(page), "Phục hồi").click();
    const problems = done(page).locator("[data-later-problems] li");
    await expect(problems).toHaveCount(2);
    await expect(problems.nth(0)).toHaveText(
      /^Chưa lấy được bản mới của «.+»\. Không đọc được tệp này\./,
    );
    await expect(problems.nth(1)).toHaveText(
      /^Bản mới nhất của «Mùa gió chướng» không dùng được\. Đã lấy bản lúc \d\d:\d\d, 12\/12\/2026\.$/,
    );
    await expect(done(page)).toContainText(
      entry === "damaged"
        ? "Muốn thử lại, vào Cài đặt › Dữ liệu › Nhập gói…"
        : "Muốn thử lại, mở kho mới rồi vào Cài đặt › Dữ liệu › Nhập gói…",
    );
  });
}

// Ca 6: bản cũ hơn thì bỏ chọn sẵn; lựa chọn giữ qua «Quay lại», đổi thế hệ thì về mặc định của thế hệ đó.
test("P-G72 an older backup does not bring the later writing by itself (6)", async ({
  page,
}) => {
  const ipc = await ENTRIES.settings(page, "backup-later=taken");
  await dialog(page).getByRole("radio").nth(1).check({ force: true });
  await button(dialog(page), "Tiếp").click();
  await expect(later(page)).toContainText("Có 2 Truyện được sao lưu sau đó");
  await expect(take(page)).not.toBeChecked();
  await expect(later(page)).not.toContainText("Phần ở Thư viện");
  await take(page).focus();
  await page.keyboard.press("Space");
  await expect(take(page)).toBeChecked();
  await expect(later(page)).toContainText("Phần ở Thư viện");
  await button(dialog(page), "Quay lại").click();
  await button(dialog(page), "Tiếp").click();
  await expect(take(page)).toBeChecked();
  await button(dialog(page), "Quay lại").click();
  await dialog(page).getByRole("radio").nth(2).check({ force: true });
  await button(dialog(page), "Tiếp").click();
  await expect(take(page)).not.toBeChecked();
  await button(dialog(page), "Phục hồi").click();
  await expect(done(page)).toBeVisible();
  await expect(done(page).locator("[data-later-taken]")).toHaveCount(0);
  expect(await included(ipc)).toEqual([false]);
});

// Ca 6: tác giả tự tick ở bản cũ, tự bỏ ở bản mới nhất.
for (const [index, wanted] of [
  [0, false],
  [1, true],
]) {
  test(`P-G72 the author's own choice is sent: ${wanted} (6)`, async ({
    page,
  }) => {
    const ipc = await ENTRIES.settings(page, "backup-later=taken");
    await dialog(page).getByRole("radio").nth(index).check({ force: true });
    await button(dialog(page), "Tiếp").click();
    await take(page).setChecked(wanted);
    await button(dialog(page), "Phục hồi").click();
    await expect(done(page)).toBeVisible();
    expect(await included(ipc)).toEqual([wanted]);
  });
}

// Ca 4: không có gói mới hơn thì hộp như cũ. Vẫn gửi yêu cầu lấy, vì gói hỏng chỉ lõi mới biết.
test("P-G72 nothing is added when no later backup exists (4)", async ({
  page,
}) => {
  const ipc = await ENTRIES.settings(page, "");
  await button(dialog(page), "Tiếp").click();
  await expect(dialog(page)).toContainText("Một kho mới");
  await expect(later(page)).toHaveCount(0);
  await expect(take(page)).toHaveCount(0);
  await button(dialog(page), "Phục hồi").click();
  await expect(done(page)).toBeVisible();
  await expect(done(page)).not.toContainText("phần viết sau");
  expect(await included(ipc)).toEqual([true]);
});

// Ca 2, 9: có bản thảo độc lập; bản không kèm nhật ký. Bản mới nhất nhận theo mốc, không theo chỗ đứng.
test("P-G72 drafts are counted and the newest is found by its point (2, 6, 9)", async ({
  page,
}) => {
  await page.addInitScript(installSampleHook);
  const at = (day) => new Date(2026, 11, day, 21, 4).getTime();
  await listed(page, [
    generation("cu", 10, {
      later: { stories: 2, library_items: 1, latest_utc_ms: at(12) },
    }),
    generation("moi", 12, {
      journal: { status: "not_included" },
      later: { stories: 0, library_items: 1, latest_utc_ms: at(12) },
    }),
  ]);
  await page.goto("/#/settings/data");
  await button(page, "Phục hồi toàn Thư viện…").click();
  await expect(dialog(page).getByRole("radio")).toHaveCount(2);
  await button(dialog(page), "Tiếp").click();
  await expect(later(page)).toContainText(
    "Có 2 Truyện và 1 bản thảo độc lập được sao lưu sau đó, mới nhất 21:04, 12/12/2026.",
  );
  await expect(take(page)).not.toBeChecked();
  await button(dialog(page), "Quay lại").click();
  await dialog(page).getByRole("radio").nth(1).check({ force: true });
  await button(dialog(page), "Tiếp").click();
  await expect(later(page)).toContainText(
    "Có 1 bản thảo độc lập được sao lưu sau đó",
  );
  await expect(take(page)).toBeChecked();
  await expect(later(page)).toContainText(
    "Phần ở Thư viện tới 07:10, 12/12/2026.",
  );
});

// Cùng P-G65, P-F88: nhật ký hỏng thì không hứa nhật ký. Bản mới nhất không đọc được thì bản đọc được mới nhất
// được chọn thay, và phần viết sau vẫn được lấy sẵn.
test("P-G72 the newest readable backup still brings the later writing (6, 9)", async ({
  page,
}) => {
  await page.addInitScript(installSampleHook);
  const evening = {
    stories: 1,
    library_items: 0,
    latest_utc_ms: new Date(2026, 11, 12, 21, 4).getTime(),
  };
  await listed(page, [
    generation("hong", 12, { later: evening }),
    generation("lanh", 11, { journal: { status: "damaged" }, later: evening }),
    generation("cu", 10, { later: evening }),
  ]);
  await page.goto("/#/settings/data");
  await button(page, "Phục hồi toàn Thư viện…").click();
  await button(dialog(page), "Tiếp").click();
  await button(dialog(page), "Phục hồi").click();
  await button(page, "Chọn bản khác…").click();
  const rows = dialog(page).getByRole("radio");
  await expect(rows.nth(1)).toBeChecked();
  await expect(dialog(page)).toContainText("không đọc được");
  await expect(dialog(page)).toContainText("Nhật ký hỏng");
  await button(dialog(page), "Tiếp").click();
  await expect(take(page)).toBeChecked();
  await expect(later(page)).toContainText("Có 1 Truyện được sao lưu sau đó");
  await expect(later(page)).toContainText(
    "Phần ở Thư viện tới 07:10, 11/12/2026.",
  );
  await button(dialog(page), "Quay lại").click();
  await rows.nth(2).check({ force: true });
  await button(dialog(page), "Tiếp").click();
  await expect(take(page)).not.toBeChecked();
});

// Ca 10 với kho hỏng: câu nói về chữ mất theo đúng lựa chọn.
test("P-G72 the loss line of a damaged vault follows the choice (10)", async ({
  page,
}) => {
  await ENTRIES.damaged(page, "backup-later=taken");
  await button(dialog(page), "Tiếp").click();
  const loss = dialog(page).locator("[data-replace-loss]");
  await expect(loss).toContainText("sau lần sao lưu cuối của từng Truyện");
  await take(page).uncheck();
  await expect(loss).toContainText("Chữ viết sau giờ đó không có");
});

// Cửa sổ hẹp nhất: câu dài vẫn nằm trong hộp, nút ở chân bấm được.
for (const [width, height] of [
  [1100, 700],
  [1440, 900],
]) {
  test(`P-G72 the later writing fits at ${width} px`, async ({ page }) => {
    await page.setViewportSize({ width, height });
    await ENTRIES.settings(page, "backup-later=damaged");
    await button(dialog(page), "Tiếp").click();
    await expect(take(page)).toBeVisible();
    const fits = () =>
      dialog(page).evaluate((node) => node.scrollWidth <= node.clientWidth);
    expect(await fits()).toBe(true);
    const confirm = button(dialog(page), "Phục hồi");
    await expect(confirm).toBeInViewport({ ratio: 1 });
    await confirm.click();
    await expect(done(page)).toBeVisible();
    expect(await fits()).toBe(true);
  });
}
