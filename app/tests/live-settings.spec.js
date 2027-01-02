// nhóm: settings-general
import { expect, test } from "@playwright/test";
import { pageWidth } from "./support/page-scroll.js";
import { readFileSync } from "node:fs";
import { installSampleHook, sampleIpc } from "./support/sample-ipc";
const row = (page, id) => page.locator(`[data-setting="${id}"]`);
const group = (page, name) =>
  page.locator("[data-settings-general] nav button").filter({ hasText: name });
async function choose(page, name) {
  await row(page, "theme").getByRole("combobox").click();
  await page.getByRole("option", { name, exact: true }).click();
}
test.beforeEach(async ({ page }) => {
  await page.addInitScript(installSampleHook);
  await page.goto("/");
  await page.getByRole("link", { name: "Cài đặt", exact: true }).waitFor();
  await page.keyboard.press("Control+,");
});
test("lists the palette and search keys that work", async ({ page }) => {
  await page.getByLabel("Tìm trong Cài đặt").fill("phim tat");
  await page.locator(".results button").first().click();
  for (const [id, key] of [
    ["quick_open", "Ctrl+P"],
    ["command_palette", "Ctrl+Shift+P"],
    ["search", "Ctrl+Shift+F"],
  ])
    await expect(page.locator(`[data-command=${id}] kbd`)).toHaveText(key);
});

test("opens live settings and filters rows at minimum width", async ({
  page,
}) => {
  await page.setViewportSize({ width: 840, height: 800 });
  await expect(page.locator("[data-setting]")).toHaveCount(5);
  expect(
    (await page.locator("[data-settings-general] aside").boundingBox()).width,
  ).toBe(272);
  expect(await pageWidth(page)).toBe(840);
  const search = page.getByLabel("Tìm trong Cài đặt");
  await search.fill("thanh trạng thái");
  await expect(page.locator(".results button")).toHaveCount(1);
  await search.fill("thanh cuon");
  await page.locator(".results button").click();
  await row(page, "scrollbar")
    .getByRole("radio", { name: "Hiện khi rê" })
    .click();
  await expect(page.locator("html")).toHaveAttribute("data-sb", "hover");
  await row(page, "page_size").getByRole("radio", { name: "48" }).click();
  await choose(page, "Ngà");
  await expect(page.locator("html")).toHaveAttribute("data-chu-de", "nga");
  await page.addInitScript(() => {
    new MutationObserver((_, observer) => {
      if (document.querySelector("#app > *")) {
        globalThis.firstTheme = document.documentElement.dataset.chuDe;
        observer.disconnect();
      }
    }).observe(document, { childList: true, subtree: true });
  });
  await page.reload();
  await expect
    .poll(() => page.evaluate(() => globalThis.firstTheme))
    .toBe("nga");
});
test("orders held writes and rolls back to last success", async ({ page }) => {
  const ipc = sampleIpc(page.evaluate.bind(page));
  const writes = async () =>
    (await ipc.calls())
      .filter((c) => c.command === "cfgLocalSet" && c.req.key === "ui.theme")
      .map((c) => c.req);
  await ipc.hold("cfgLocalSet", 1);
  await ipc.fail("cfgLocalSet", 3, "db.disk_full");
  await choose(page, "Ngà");
  await expect.poll(() => ipc.held()).toHaveLength(1);
  await choose(page, "Sáng");
  await choose(page, "Tối");
  expect(await writes()).toHaveLength(1);
  await ipc.release("cfgLocalSet", 1);
  await expect(page.locator("[data-toast]")).toBeVisible();
  await expect(page.locator("html")).toHaveAttribute("data-chu-de", "sang");
  expect((await writes()).map((r) => r.value)).toEqual(["nga", "sang", "dark"]);
  expect(new Set((await writes()).map((r) => r.op_id)).size).toBe(3);
});
const LICENSES = JSON.parse(readFileSync("public/licenses.json", "utf8"));
const licenseOf = (name) => LICENSES.packages.find((p) => p.name === name);
const dialog = (page) => page.getByRole("dialog");
const listed = (page) => dialog(page).getByRole("option");
const entry = (page, name) =>
  listed(page).filter({
    has: page.getByText(`${name} · ${licenseOf(name).license}`, {
      exact: true,
    }),
  });
async function openLicenses(page) {
  await group(page, "Trợ giúp").click();
  await row(page, "software_license").locator("button").click();
}

test("lists bundled software licenses after retry", async ({ page }) => {
  await page.route("**/licenses.json", (r) => r.abort(), { times: 1 });
  await openLicenses(page);
  // Bằng bàn phím: nút vừa bấm biến mất, focus sang danh sách chứ không rơi về đầu trang (phiếu P-F70, Phần 3).
  await dialog(page).getByRole("button", { name: "Thử lại" }).focus();
  await page.keyboard.press("Enter");
  await expect(listed(page)).toHaveCount(LICENSES.packages.length);
  await expect(listed(page).first()).toBeFocused();
  for (const name of [
    "tauri",
    "svelte",
    "@tiptap/core",
    "SQLite",
    "tauri-plugin-single-instance",
  ]) {
    await expect(entry(page, name)).toContainText(licenseOf(name).version);
  }
});

test("P-F88 the license list filters by name and has no empty column (15b)", async ({
  page,
}) => {
  await openLicenses(page);
  await expect(listed(page)).toHaveCount(LICENSES.packages.length);
  const first = listed(page).first();
  const gap = await first.evaluate(
    (node) =>
      node.querySelector(".text").getBoundingClientRect().left -
      node.getBoundingClientRect().left,
  );
  expect(gap).toBeLessThan(16);
  const filter = dialog(page).getByRole("searchbox", { name: "Lọc theo tên" });
  await filter.fill("TAURI");
  await expect(listed(page)).toHaveCount(
    LICENSES.packages.filter(({ name }) => name.toLowerCase().includes("tauri"))
      .length,
  );
  await entry(page, "tauri").click();
  await expect(filter).toHaveCount(0);
  await dialog(page).getByText("Về danh sách").click();
  // Quay lại thì còn chữ lọc và đúng mục vừa đọc.
  await expect(filter).toHaveValue("TAURI");
  await expect(entry(page, "tauri")).toBeFocused();
  await filter.fill("đèn kéo quân");
  await expect(listed(page)).toHaveCount(0);
  await expect(dialog(page)).toContainText("Không có thư viện nào khớp.");
  await page.keyboard.press("Escape");
  await page.keyboard.press("Escape");
  await row(page, "software_license").locator("button").click();
  await expect(listed(page)).toHaveCount(LICENSES.packages.length);
});

// Phiếu P-F70, Phần 3: hai phần của bộ cài, và Zstandard theo BSD.
test("lists the installer parts and no GPL text", async ({ page }) => {
  await openLicenses(page);
  const reading = dialog(page).getByRole("region");
  await entry(page, "Microsoft Edge WebView2 Runtime").click();
  await expect(reading).toContainText("không phải mã nguồn mở");
  await expect(reading).toContainText(
    `Điều khoản: ${licenseOf("Microsoft Edge WebView2 Runtime").terms}`,
  );
  await dialog(page).getByText("Về danh sách").click();
  await entry(page, "zstd-sys").click();
  await expect(reading).toContainText("Lilikan dùng theo giấy phép BSD.");
  await expect(reading).not.toContainText("GNU GENERAL PUBLIC LICENSE");
  expect(licenseOf("nsis_tauri_utils").texts).toHaveLength(1);
});

test("shows every text a license expression asks for", async ({ page }) => {
  await openLicenses(page);
  const reading = dialog(page).getByRole("region");
  for (const [name, ...phrases] of [
    [
      "brotli",
      "Permission is hereby granted, free of charge",
      "Redistribution and use in source and binary forms",
    ],
    [
      "unicode-ident",
      "Permission is hereby granted, free of charge",
      "UNICODE LICENSE V3",
    ],
    ["cssparser", "Mã nguồn: https://", "Mozilla Public License"],
    ["selectors", "Gói không kèm văn bản", "The Servo Project Developers"],
    ["SQLite", "The author disclaims copyright"],
  ]) {
    await entry(page, name).click();
    for (const phrase of phrases) await expect(reading).toContainText(phrase);
    await dialog(page).getByText("Về danh sách").click();
  }
});

test("reads a license with the keyboard alone", async ({ page }) => {
  await group(page, "Trợ giúp").click();
  await row(page, "software_license").locator("button").focus();
  await page.keyboard.press("Enter");
  await expect(listed(page).first()).toBeVisible();
  // Danh sách dài chỉ là một điểm dừng Tab, nên tới được nút Đóng mà không đi qua từng mục.
  await page.keyboard.press("Tab");
  await expect(
    dialog(page).getByRole("searchbox", { name: "Lọc theo tên" }),
  ).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(listed(page).first()).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(
    dialog(page).locator("footer").getByRole("button"),
  ).toBeFocused();
  await page.keyboard.press("Shift+Tab");
  await page.keyboard.press("End");
  await page.keyboard.press("ArrowUp");
  const target = listed(page).nth(LICENSES.packages.length - 2);
  await expect(target).toBeFocused();
  await page.keyboard.press("Enter");
  const reading = dialog(page).getByRole("region");
  await expect(reading).toBeFocused();
  await page.keyboard.press("PageDown");
  await expect.poll(() => reading.evaluate((n) => n.scrollTop)).not.toBe(0);
  await page.keyboard.press("Shift+Tab");
  await page.keyboard.press("Enter");
  await expect(target).toBeFocused();
  await expect(target).toBeInViewport();
  await page.keyboard.press("Escape");
  await expect(row(page, "software_license").locator("button")).toBeFocused();
});

for (const width of [1100, 1440])
  test(
    `opens the license list quickly and without overflow at ${width}`,
    { tag: width === 1100 ? [] : "@lap" },
    async ({ page }) => {
      await page.setViewportSize({ width, height: 800 });
      await group(page, "Trợ giúp").click();
      const button = row(page, "software_license").locator("button");
      // Lấy lần nhanh nhất trong ba lần mở: đo phần của màn, không đo lúc máy đang bận chạy ca khác.
      const elapsed = [];
      for (let turn = 0; turn < 3; turn++) {
        if (turn > 0) {
          await page.keyboard.press("Escape");
          await expect(dialog(page)).toHaveCount(0);
        }
        elapsed.push(
          await button.evaluate(async (node, count) => {
            const start = performance.now();
            node.click();
            // Chờ một khung hình trước khi đếm, để không đếm nhầm danh sách của lần mở trước.
            do await new Promise(requestAnimationFrame);
            while (
              document.querySelectorAll("dialog [role=option]").length < count
            );
            return performance.now() - start;
          }, LICENSES.packages.length),
        );
      }
      // Phiếu P-C39: dưới 200 ms trên Linux; máy Windows của CI không có hạn này.
      if (process.platform === "linux")
        expect(Math.min(...elapsed)).toBeLessThan(200);
      const region = dialog(page).getByRole("region");
      expect(
        await region.evaluate((node) => node.scrollWidth - node.clientWidth),
      ).toBe(0);
    },
  );
test("retries before next choice and remembers page size", async ({ page }) => {
  const ipc = sampleIpc(page.evaluate.bind(page));
  await ipc.fail("cfgLocalSet", 1, "op.timeout");
  await row(page, "page_size").getByRole("radio", { name: "48" }).click();
  await choose(page, "Ngà");
  const writes = async () =>
    (await ipc.calls())
      .filter((c) => c.command === "cfgLocalSet")
      .map((c) => c.req);
  await expect.poll(writes).toHaveLength(3);
  const [a, b, c] = await writes();
  expect(a).toEqual(b);
  expect(c.key).toBe("ui.theme");
  await page.getByRole("link", { name: "Thư viện", exact: true }).click();
  const picker = page.locator(".pager button").first();
  await expect(picker).toContainText("48");
  await picker.click();
  await page.getByRole("option", { name: /12/ }).click();
  await page.keyboard.press("Control+,");
  await expect(
    row(page, "page_size").getByRole("radio", { name: "12" }),
  ).toBeChecked();
});

test("reloads settings on each vault open, including read-only and unknown values", async ({
  page,
}) => {
  const result = await page.evaluate(async () => {
    const { sampleCommands } =
      await import("/src/lib/bridge/sample-commands.ts");
    const { liveSettings } =
      await import("/src/lib/features/settings-general/live.ts");
    const { DEFAULT_APPEARANCE } =
      await import("/src/lib/features/settings-general/settings.ts");
    const commands = sampleCommands(sessionStorage, { readOnly: true });
    let current;
    const prefs = liveSettings(
      commands,
      DEFAULT_APPEARANCE,
      (next) => (current = next),
      () => {
        throw Error("unexpected write");
      },
    );
    const values = [];
    for (const [folder, theme] of [
      ["A", "nga"],
      ["B", "dark"],
      ["A", "nga"],
      ["C", "future"],
    ]) {
      const path = "D:\\" + folder;
      const key = JSON.stringify(["lilikan.sample", path, "ui.theme"]);
      if (!sessionStorage.getItem(key))
        sessionStorage.setItem(key, JSON.stringify(theme));
      await commands.vaultOpen({
        vault_folder: path,
        op_id: crypto.randomUUID(),
      });
      await prefs.load();
      values.push([
        current.theme,
        document.documentElement.dataset.chuDe,
        JSON.parse(localStorage.getItem("lilikan.appearance")).theme,
        JSON.parse(sessionStorage.getItem(key)),
      ]);
    }
    return values;
  });
  expect(result).toEqual([
    ["nga", "nga", "nga", "nga"],
    ["dark", "dark", "dark", "dark"],
    ["nga", "nga", "nga", "nga"],
    ["sys", "sys", "sys", "future"],
  ]);
});
for (const blocked of [true, false]) {
  test(`opens with invalid or unavailable local storage, blocked=${blocked}`, async ({
    page,
  }) => {
    await page.addInitScript((block) => {
      if (block)
        Object.defineProperty(window, "localStorage", {
          get() {
            throw new Error("blocked");
          },
        });
      else localStorage.setItem("lilikan.appearance", "{");
    }, blocked);
    await page.goto("/?vault=read-only#/settings");
    await expect(row(page, "theme").getByRole("combobox")).toBeDisabled();
    await expect(page.locator("html")).toHaveAttribute("data-chu-de", "sys");
    await group(page, "Phím tắt").click();
    await expect(page.locator("[data-command=settings] kbd")).toHaveText(
      "Ctrl+,",
    );
    await expect(page.locator("[data-command] button")).toHaveCount(0);
    await group(page, "Trợ giúp").click();
    await expect(row(page, "software_license").locator("button")).toBeEnabled();
  });
}
test("keeps the running backup across groups and pages", async ({ page }) => {
  const ipc = sampleIpc(page.evaluate.bind(page));
  await ipc.hold("vaultJobStatus", 1);
  await group(page, "Dữ liệu").click();
  const scope = page.getByRole("row", { name: /Mùa gió chướng/ });
  await scope.getByRole("button", { name: /^Sao lưu ngay/ }).click();
  await expect
    .poll(ipc.held)
    .toContainEqual({ command: "vaultJobStatus", callNumber: 1 });
  await group(page, "Giao diện").click();
  await page.getByRole("link", { name: "Thư viện", exact: true }).click();
  await expect(page).toHaveURL(/#\/library$/);
  await page.keyboard.press("Control+,");
  await expect(row(page, "theme")).toBeVisible();
  await group(page, "Dữ liệu").click();
  await expect(scope).toContainText("Đang sao lưu");
  expect(
    (await ipc.calls()).filter((c) => c.command === "vaultBackupNow"),
  ).toHaveLength(1);
  await ipc.release("vaultJobStatus", 1);
  await expect(scope).toContainText("Đã sao lưu");
});
test("ignores composing keys and open dialogs", async ({ page }) => {
  await page.getByRole("link", { name: "Thư viện", exact: true }).click();
  await expect(page).toHaveURL(/#\/library$/);
  await page.evaluate(() =>
    window.dispatchEvent(
      new KeyboardEvent("keydown", {
        key: ",",
        ctrlKey: true,
        isComposing: true,
      }),
    ),
  );
  await page.evaluate(() => {
    const dialog = document.createElement("dialog");
    document.body.append(dialog);
    dialog.showModal();
  });
  await page.keyboard.press("Control+,");
  await expect(page).toHaveURL(/#\/library$/);
});

test("the last choice survives an older error and a reload", async ({
  page,
}) => {
  const ipc = sampleIpc(page.evaluate.bind(page));
  await ipc.fail("cfgLocalSet", 1, "db.disk_full", { hold: true });
  await choose(page, "Ngà");
  await expect.poll(ipc.held).toHaveLength(1);
  await choose(page, "Sáng");
  await choose(page, "Tối");
  await ipc.release("cfgLocalSet", 1);
  await expect
    .poll(async () =>
      (await ipc.calls()).filter((c) => c.command === "cfgLocalSet" && c.done),
    )
    .toHaveLength(3);
  await expect(page.locator("[data-toast]")).toHaveCount(0);
  await expect(page.locator("html")).toHaveAttribute("data-chu-de", "dark");
  await page.reload();
  await expect(row(page, "theme").getByRole("combobox")).toContainText("Tối");
  await page.setViewportSize({ width: 960, height: 760 });
  await expect(page.locator("html")).toHaveAttribute("data-kieu", "flat");
  await expect(page.locator("html")).toHaveAttribute("data-chu-de", "dark");
});
test("a failed size write from the shelf restores the saved choice", async ({
  page,
}) => {
  const ipc = sampleIpc(page.evaluate.bind(page));
  await ipc.fail("cfgLocalSet", 1, "db.disk_full");
  await page.getByRole("link", { name: "Thư viện", exact: true }).click();
  const picker = page.locator(".pager button").first();
  await picker.click();
  await page.getByRole("option", { name: /48/ }).click();
  await expect(page.locator("[data-toast]")).toBeVisible();
  await expect(picker).toContainText("24");
  await page.keyboard.press("Control+,");
  await expect(
    row(page, "page_size").getByRole("radio", { name: "24" }),
  ).toBeChecked();
});
test("restores the theme button on an immediate failure", async ({ page }) => {
  const ipc = sampleIpc(page.evaluate.bind(page));
  await ipc.fail("cfgLocalSet", 1, "db.disk_full");
  await choose(page, "Ngà");
  await expect(page.locator("[data-toast]")).toBeVisible();
  await expect(row(page, "theme").getByRole("combobox")).toContainText(
    "Theo hệ thống",
  );
  await expect(page.locator("html")).toHaveAttribute("data-chu-de", "sys");
});
