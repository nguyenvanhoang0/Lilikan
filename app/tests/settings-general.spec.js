import { expect, test } from "@playwright/test";
import { initialSearch } from "../src/lib/features/search/results.ts";

// Trang Cài đặt: giao diện, phím tắt, trợ giúp trên dữ liệu mẫu, và kiểu nhúng của Tìm kiếm, Cài đặt
// (phiếu P-B77).

const frame = (page) => page.locator("[data-settings-general]");
const group = (page, name) =>
  frame(page)
    .getByRole("navigation")
    .getByRole("button", { name: new RegExp(`^${name}`) });
const heading = (page) => frame(page).getByRole("heading", { level: 2 });
const setting = (page, id) => page.locator(`[data-setting="${id}"]`);
const command = (page, id) => page.locator(`[data-command="${id}"]`);
const search = (page) => page.getByLabel("Tìm trong Cài đặt");
const dialog = (page) => page.getByRole("dialog");
const inDialog = (page, name) =>
  dialog(page).getByRole("button", { name, exact: true });
const message = (page) => page.locator("[data-key-message]");
const undo = (page) =>
  page.locator("[data-toast]").getByRole("button", { name: "Hoàn tác" });
const theme = (page) => setting(page, "theme").locator("[data-control] button");
const look = (page) =>
  page.evaluate(() => ({ ...document.documentElement.dataset }));
const background = (page) =>
  page.evaluate(() => {
    const probe = document.createElement("div");
    probe.style.background = "var(--color-bg)";
    document.body.append(probe);
    const color = getComputedStyle(probe).backgroundColor;
    probe.remove();
    return color;
  });

async function open(page, query = "") {
  await page.goto(`/#/p/settings-general${query}`);
  await expect(heading(page)).toBeVisible();
}

async function openKeys(page, query = "") {
  await open(page, query);
  await group(page, "Phím tắt").click();
  await expect(heading(page)).toHaveText("Phím tắt");
}

async function assign(page, id) {
  await command(page, id).getByRole("button").click();
  await expect(dialog(page)).toBeVisible();
}

async function pickTheme(page, name) {
  await theme(page).click();
  await page.getByRole("option", { name, exact: true }).click();
}

test("finds a setting without diacritics and focuses its control", async ({
  page,
}) => {
  await open(page);
  await search(page).fill("thanh cuon");
  await expect(heading(page)).toHaveText("Kết quả cho «thanh cuon»");
  await page.getByRole("button", { name: /^Thanh cuộn/ }).click();
  await expect(search(page)).toHaveValue("");
  await expect(
    setting(page, "scrollbar").getByRole("radio", { checked: true }),
  ).toBeFocused();

  // Kết quả của nhóm khác mở đúng nhóm rồi mới focus.
  await search(page).fill("giay phep phong");
  await expect(page.getByRole("status")).toHaveText(
    "Không có thiết lập khớp. Thử từ khác.",
  );
  await search(page).fill("source serif");
  await page.getByRole("button", { name: /^Phông Source Serif 4/ }).click();
  await expect(heading(page)).toHaveText("Trợ giúp");
  await expect(
    page.getByRole("button", { name: "Xem giấy phép" }),
  ).toBeFocused();
  await search(page).fill("phim tat");
  await page.getByRole("button", { name: /^Phím tắt\s*Phím tắt$/ }).click();
  await expect(page.getByLabel("Lọc phím")).toBeFocused();
});

test("applies a theme at once and keeps it across pages and the narrow breakpoint", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1100, height: 900 });
  await open(page);
  const before = await background(page);
  await expect(theme(page)).toBeEnabled();
  await theme(page).click();
  await expect(page.getByRole("option")).toHaveText([
    "Theo hệ thống",
    "Sáng",
    "Ngà",
    "Đồng cỏ",
    "Giấy ấm",
    "Tối",
  ]);
  await page.getByRole("option", { name: "Ngà", exact: true }).click();
  expect((await look(page)).chuDe).toBe("nga");
  const ivory = await background(page);
  expect(ivory).not.toBe(before);

  await page.setViewportSize({ width: 1000, height: 900 });
  await expect
    .poll(() => look(page))
    .toMatchObject({
      chuDe: "nga",
      kieu: "flat",
    });
  // Đổi ở cửa sổ hẹp không làm mất kiểu Phẳng.
  await pickTheme(page, "Đồng cỏ");
  expect(await look(page)).toMatchObject({ chuDe: "dong_co", kieu: "flat" });
  await page.setViewportSize({ width: 1100, height: 900 });
  await expect
    .poll(() => look(page))
    .toMatchObject({
      chuDe: "dong_co",
      kieu: "paper",
    });

  await page.evaluate(() => (location.hash = "#/"));
  await expect(frame(page)).toHaveCount(0);
  expect((await look(page)).chuDe).toBe("dong_co");
  await page.evaluate(() => (location.hash = "#/p/settings-general"));
  await expect(theme(page)).toContainText("Đồng cỏ");
});

test("light stays light on a dark system, system follows it", async ({
  page,
}) => {
  await page.emulateMedia({ colorScheme: "dark" });
  await open(page);
  const dark = await background(page);
  await pickTheme(page, "Sáng");
  const light = await background(page);
  expect(light).not.toBe(dark);
  await pickTheme(page, "Theo hệ thống");
  expect(await background(page)).toBe(dark);
});

test("offers the agreed choices and defaults", async ({ page }) => {
  await open(page);
  const radios = (id) =>
    setting(page, id).getByRole("radiogroup").locator("label");
  await expect(radios("nav_position")).toHaveText(["Trái", "Phải", "Trên"]);
  await expect(radios("page_size")).toHaveText(["12", "24", "48"]);
  await expect(radios("page_target")).toHaveText([
    "Trang riêng",
    "Tab trong Soạn thảo",
  ]);
  await expect(radios("frame_gap")).toHaveText(["Có khe", "Liền khung"]);
  for (const [name, checked] of [
    ["Cần xử lý", true],
    ["Độ dài Chương dự kiến", false],
    ["Số Ý tưởng", false],
  ])
    await expect(page.getByRole("checkbox", { name })).toBeChecked({ checked });
  await page.getByRole("radio", { name: "Liền khung" }).click();
  await page.getByRole("checkbox", { name: "Số Ý tưởng" }).click();
  await group(page, "Trợ giúp").click();
  await group(page, "Giao diện").click();
  await expect(page.getByRole("radio", { name: "Liền khung" })).toBeChecked();
  await expect(
    page.getByRole("checkbox", { name: "Số Ý tưởng" }),
  ).toBeChecked();
});

test("moves a used key only after confirming, and undo returns both", async ({
  page,
}) => {
  await openKeys(page);
  await assign(page, "underline");
  await expect(inDialog(page, "Gán")).toBeDisabled();
  await page.keyboard.press("Control+b");
  await expect(message(page)).toHaveText(
    "Đang dùng cho «In đậm». Gán sẽ bỏ phím khỏi lệnh đó.",
  );
  await expect(message(page).locator("svg")).toBeVisible();
  await expect(inDialog(page, "Gán và bỏ ở lệnh kia")).toBeFocused();
  await inDialog(page, "Hủy").click();
  await expect(dialog(page)).toHaveCount(0);
  await expect(command(page, "underline").getByRole("button")).toBeFocused();
  await expect(command(page, "underline").locator("kbd")).toHaveText("Ctrl+U");
  await expect(command(page, "bold").locator("kbd")).toHaveText("Ctrl+B");

  // Mở lại thì chờ phím từ đầu, không giữ phím của lần trước.
  await assign(page, "underline");
  await expect(page.locator("[data-chord]")).toHaveText("Đang chờ phím…");
  await page.keyboard.press("Control+b");
  await expect(inDialog(page, "Gán và bỏ ở lệnh kia")).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(command(page, "underline").locator("kbd")).toHaveText("Ctrl+B");
  await expect(command(page, "bold")).toContainText("Chưa gán");
  await expect(command(page, "underline").getByRole("button")).toBeFocused();

  await undo(page).click();
  await expect(command(page, "underline").locator("kbd")).toHaveText("Ctrl+U");
  await expect(command(page, "bold").locator("kbd")).toHaveText("Ctrl+B");
  await expect(command(page, "underline").getByRole("button")).toBeFocused();
});

test("undo after leaving and returning changes the visible table too", async ({
  page,
}) => {
  await openKeys(page);
  await assign(page, "underline");
  await page.keyboard.press("Control+b");
  await inDialog(page, "Gán và bỏ ở lệnh kia").click();
  await expect(command(page, "underline").locator("kbd")).toHaveText("Ctrl+B");
  await page.evaluate(() => (location.hash = "#/"));
  await expect(frame(page)).toHaveCount(0);
  await page.evaluate(() => (location.hash = "#/p/settings-general"));
  await group(page, "Phím tắt").click();
  await expect(command(page, "bold")).toContainText("Chưa gán");

  await undo(page).click();
  await expect(command(page, "underline").locator("kbd")).toHaveText("Ctrl+U");
  await expect(command(page, "bold").locator("kbd")).toHaveText("Ctrl+B");
  await expect(command(page, "underline").getByRole("button")).toBeFocused();

  // Lần gán kế không ghi lại bảng cũ.
  await assign(page, "clear_format");
  await page.keyboard.press("Control+j");
  await inDialog(page, "Gán").click();
  await expect(command(page, "underline").locator("kbd")).toHaveText("Ctrl+U");
  await expect(command(page, "bold").locator("kbd")).toHaveText("Ctrl+B");
});

test("undo from another group or from search results focuses the heading", async ({
  page,
}) => {
  await openKeys(page);
  for (const leave of [
    () => group(page, "Trợ giúp").click(),
    () => search(page).fill("chu de"),
  ]) {
    await assign(page, "italic");
    await inDialog(page, "Bỏ phím").click();
    await expect(command(page, "italic")).toContainText("Chưa gán");
    await leave();
    await expect(command(page, "italic")).toHaveCount(0);
    await undo(page).click();
    await expect(heading(page)).toBeFocused();
    await group(page, "Phím tắt").click();
    await expect(command(page, "italic").locator("kbd")).toHaveText("Ctrl+I");
  }
  // «Về mặc định» đi cùng đường.
  await assign(page, "italic");
  await inDialog(page, "Bỏ phím").click();
  await page.getByRole("button", { name: "Về mặc định", exact: true }).click();
  await expect(page.getByLabel("Lọc phím")).toBeFocused();
  await group(page, "Trợ giúp").click();
  await undo(page).click();
  await expect(heading(page)).toBeFocused();
});

test("a refused key after a valid one keeps focus in the dialog", async ({
  page,
}) => {
  await openKeys(page);
  await assign(page, "underline");
  const box = page.locator("[data-chord]");
  for (let round = 0; round < 2; round += 1) {
    await page.keyboard.press("Control+j");
    await expect(inDialog(page, "Gán")).toBeFocused();
    await page.keyboard.press("Control+Alt+m");
    await expect(message(page)).toContainText("AltGr");
    await expect(box).toBeFocused();
    // Enter lúc này không gán gì và không đóng hộp.
    await page.keyboard.press("Enter");
    await expect(dialog(page)).toBeVisible();
  }
  await page.keyboard.press("Tab");
  await expect(inDialog(page, "Bỏ phím")).toBeFocused();
});

test("names redo as the owner of Ctrl+Y", async ({ page }) => {
  await openKeys(page);
  await assign(page, "outline");
  await page.keyboard.press("Control+y");
  await expect(message(page)).toContainText("Đang dùng cho «Làm lại»");
});

test("refuses reserved keys with a reason", async ({ page }) => {
  await openKeys(page);
  await assign(page, "note_selection");
  for (const [keys, reason] of [
    ["Control+Alt+m", "AltGr"],
    ["Control+Space", "đổi bộ gõ"],
    ["Alt+Shift+k", "đổi bộ gõ"],
    ["Alt+F4", "Phím của hệ thống, không gán được."],
    ["Control+Tab", "Phím cố định của «Tab kế / tab trước»"],
    ["Control+3", "Phím cố định của «Tới tab thứ n»"],
    ["k", "phím này dùng để gõ"],
  ]) {
    await page.keyboard.press(keys);
    await expect(message(page)).toContainText(reason);
    await expect(inDialog(page, "Gán")).toBeDisabled();
  }
  // Dễ trùng thì chỉ cảnh báo.
  await page.keyboard.press("Alt+i");
  await expect(message(page)).toContainText("Alt + chữ cái mở menu");
  await inDialog(page, "Gán").click();
  await expect(command(page, "note_selection").locator("kbd")).toHaveText(
    "Alt+I",
  );
  await expect(command(page, "note_selection")).toContainText(
    "Trùng phím truy cập menu",
  );
});

test("app shortcuts become the new key while the dialog waits", async ({
  page,
}) => {
  await openKeys(page);
  const { hash } = new URL(page.url());
  await assign(page, "note_selection");
  await page.evaluate(() => {
    // Nghe ở `document` như phím của app: chỉ pha capture của cửa sổ mới chặn kịp.
    window.leaked = [];
    document.addEventListener("keydown", (event) =>
      window.leaked.push(event.key),
    );
  });
  for (const [keys, chord] of [
    ["Control+Shift+F", "Ctrl+Shift+F"],
    ["Control+n", "Ctrl+N"],
    ["Control+Shift+P", "Ctrl+Shift+P"],
  ]) {
    await page.keyboard.press(keys);
    await expect(page.locator("[data-chord]")).toHaveText(chord);
  }
  expect(new URL(page.url()).hash).toBe(hash);
  await expect(dialog(page)).toHaveCount(1);
  expect(await page.evaluate(() => window.leaked)).toEqual([]);
  // Đóng hộp rồi thì phím của app chạy lại.
  await page.keyboard.press("Escape");
  await expect(dialog(page)).toHaveCount(0);
  await page.keyboard.press("Control+n");
  await expect.poll(() => new URL(page.url()).hash).not.toBe(hash);
});

test("composing keys neither assign nor close the dialog", async ({ page }) => {
  await openKeys(page);
  await assign(page, "underline");
  await page.keyboard.press("Control+b");
  await expect(inDialog(page, "Gán và bỏ ở lệnh kia")).toBeFocused();
  const prevented = await page.evaluate(() =>
    ["Enter", "Escape", "a"].map((key) => {
      const event = new KeyboardEvent("keydown", {
        key,
        isComposing: true,
        bubbles: true,
        cancelable: true,
      });
      document.activeElement.dispatchEvent(event);
      return event.defaultPrevented;
    }),
  );
  // Chỉ Esc bị chặn, để `<dialog>` không tự đóng.
  expect(prevented).toEqual([false, true, false]);
  await expect(dialog(page)).toBeVisible();
  await expect(page.locator("[data-chord]")).toHaveText("Ctrl+B");
  await expect(command(page, "bold").locator("kbd")).toHaveText("Ctrl+B");
});

test("removes a key, returns one or all to default", async ({ page }) => {
  await openKeys(page);
  const reset = page.getByRole("button", { name: "Về mặc định", exact: true });
  await expect(reset).toBeDisabled();
  await assign(page, "italic");
  await inDialog(page, "Bỏ phím").click();
  await expect(command(page, "italic")).toContainText("Chưa gán");
  await expect(command(page, "italic")).toContainText("Đã đổi");

  // Phím mặc định đã sang lệnh khác thì vẫn phải xác nhận.
  await assign(page, "outline");
  await page.keyboard.press("Control+i");
  await inDialog(page, "Gán").click();
  await assign(page, "italic");
  await inDialog(page, "Về mặc định (Ctrl+I)").click();
  await expect(message(page)).toContainText("Đang dùng cho «Mục lục");
  await inDialog(page, "Gán và bỏ ở lệnh kia").click();
  await expect(command(page, "italic").locator("kbd")).toHaveText("Ctrl+I");
  await expect(command(page, "outline")).toContainText("Chưa gán");

  await reset.click();
  await expect(command(page, "outline").locator("kbd")).toHaveText(
    "Ctrl+Shift+O",
  );
  await undo(page).click();
  await expect(command(page, "outline")).toContainText("Chưa gán");
});

test("filters commands and keeps focus when a row leaves the filter", async ({
  page,
}) => {
  await openKeys(page);
  const rows = page.locator("[data-command]");
  await expect(rows).toHaveCount(31);
  await expect(page.getByRole("list")).toHaveCount(5);
  for (const id of ["next_tab", "nth_tab", "next_region", "previous_region"])
    await expect(command(page, id).getByRole("button")).toHaveCount(0);
  const filter = page.getByLabel("Lọc phím");
  await filter.fill("muc luc");
  await expect(rows).toHaveCount(1);
  await filter.fill("ctrl+shift+k");
  await expect(rows).toHaveCount(1);
  await filter.fill("xyz");
  await expect(page.getByRole("status")).toHaveText(
    "Không có phím khớp bộ lọc.",
  );
  await filter.fill("");
  await page.getByRole("combobox", { name: "Nhóm lệnh" }).click();
  await page.getByRole("option", { name: "Cần chú ý" }).click();
  await expect(rows).toHaveCount(3);
  await assign(page, "clear_format");
  await page.keyboard.press("Control+Shift+X");
  await inDialog(page, "Gán").click();
  await expect(rows).toHaveCount(2);
  await expect(filter).toBeFocused();
});

test("help and licenses open offline and return focus", async ({
  page,
  context,
}) => {
  await open(page);
  await group(page, "Trợ giúp").click();
  await context.setOffline(true);
  for (const [button, text] of [
    ["Đọc…", "Viết tiếp đưa bạn về đúng chỗ đang viết lần trước."],
    ["Xem giấy phép", "PERMISSION & CONDITIONS"],
    ["Xem danh sách", "Tiptap · MIT"],
  ]) {
    await page.getByRole("button", { name: button }).click();
    await expect(dialog(page).getByRole("region")).toContainText(text);
    expect((await dialog(page).boundingBox()).width).toBe(560);
    await page.keyboard.press("Escape");
    await expect(dialog(page)).toHaveCount(0);
    await expect(page.getByRole("button", { name: button })).toBeFocused();
  }
  await context.setOffline(false);
  await page.getByRole("button", { name: "Xem Phím tắt" }).click();
  await expect(page.getByLabel("Lọc phím")).toBeFocused();
});

test("a read-only or locked vault dims writes and keeps reading open", async ({
  page,
}) => {
  for (const [state, text] of [
    ["read_only", /chỉ đọc/i],
    ["locked", /./],
  ]) {
    await open(page, `?state=${state}`);
    await expect(
      frame(page).getByRole("status").filter({ hasText: text }).first(),
    ).toBeVisible();
    await expect(frame(page)).toContainText(
      "Bạn vẫn đọc được Trợ giúp và giấy phép; các thiết lập của kho chưa đổi được.",
    );
    await expect(theme(page)).toBeDisabled();
    for (const radio of await frame(page).getByRole("radio").all())
      await expect(radio).toBeDisabled();
    // Cả lựa chọn đang chọn cũng mờ, không chỉ bị khóa.
    for (const id of ["scrollbar", "nav_position", "library_view"])
      await expect(
        setting(page, id).getByRole("radiogroup").locator(".."),
      ).toHaveCSS("opacity", "0.45");
    for (const box of await frame(page).getByRole("checkbox").all())
      await expect(box).toBeDisabled();
    await search(page).fill("chu de");
    await page.getByRole("button", { name: /^Chủ đề/ }).click();
    await expect(setting(page, "theme").locator("[data-label]")).toBeFocused();
    await group(page, "Phím tắt").click();
    await expect(page.locator("[data-command]")).toHaveCount(31);
    await expect(command(page, "bold").getByRole("button")).toBeDisabled();
    await group(page, "Trợ giúp").click();
    await page.getByRole("button", { name: "Xem giấy phép" }).click();
    await expect(dialog(page).getByRole("region")).toContainText(
      "SIL OPEN FONT LICENSE",
    );
  }
});

test("says when no setting matches", async ({ page }) => {
  await open(page, "?state=no_match");
  await expect(heading(page)).toHaveText("Kết quả cho «gió mùa»");
  await expect(frame(page).getByRole("status")).toHaveText(
    "Không có thiết lập khớp. Thử từ khác.",
  );
});

test("group column, one-line descriptions, no sideways scroll, 24 px targets", async ({
  page,
}) => {
  for (const width of [1440, 1100]) {
    await page.setViewportSize({ width, height: 900 });
    await open(page);
    const column = await frame(page).locator("aside").boundingBox();
    expect(column.width).toBe(272);
    for (const name of ["Giao diện", "Phím tắt", "Trợ giúp"]) {
      await group(page, name).click();
      const problems = await page.evaluate(() => {
        const found = [];
        const root = document.querySelector("[data-scroll-pane]");
        if (root.scrollWidth > root.clientWidth) found.push("page scrolls");
        for (const text of document.querySelectorAll("[data-description]")) {
          const lines =
            text.getBoundingClientRect().height /
            parseFloat(getComputedStyle(text).lineHeight);
          if (lines > 1.1) found.push(`${lines} lines: ${text.textContent}`);
        }
        for (const target of document.querySelectorAll(
          "[data-settings-general] :is(button, label, [role=radio], [role=checkbox])",
        )) {
          const { width, height } = target.getBoundingClientRect();
          if (width && Math.min(width, height) < 24)
            found.push(`${width}×${height}: ${target.outerHTML.slice(0, 90)}`);
        }
        return found;
      });
      expect(problems, `${width} · ${name}`).toEqual([]);
    }
  }
});

test("the ? button explains on focus and Esc closes only the tip", async ({
  page,
}) => {
  await open(page);
  const button = page.getByRole("button", { name: "Giải thích: Thanh cuộn" });
  await button.focus();
  await expect(page.getByRole("tooltip")).toContainText(
    "Ẩn vẫn cuộn được bằng bánh xe và phím",
  );
  // A22 `.htip`: nền tối, bên phải nút ?, rộng 300 px.
  const tip = page.getByRole("tooltip");
  const [place, anchor] = [await tip.boundingBox(), await button.boundingBox()];
  expect(place.width).toBe(300);
  expect(place.x).toBeGreaterThan(anchor.x + anchor.width);
  expect(place.y).toBeLessThan(anchor.y);
  await expect(tip).toHaveCSS("background-color", "rgb(35, 61, 50)");
  await expect(tip).toHaveCSS("color", "rgb(255, 255, 255)");
  await page.keyboard.press("Escape");
  await expect(tip).toHaveCount(0);
  await expect(button).toBeFocused();
});

// Dựng thẳng một trang trong trình duyệt, như `editor.spec.js`: hai thư mục tính năng không import nhau (RG-06).
async function mountPage(page, path, props) {
  await page.goto("/");
  await expect(page.getByRole("navigation").first()).toBeVisible();
  await page.evaluate(
    async ([source, initial]) => {
      const compiled = await (await fetch(source)).text();
      const [, runtime] = compiled.match(
        /from "(\/node_modules\/[^"]*\/svelte\.js[^"]*)"/,
      );
      const { mount } = await import(runtime);
      const { default: Component } = await import(source);
      document.querySelector("#app").remove();
      const host = document.createElement("div");
      host.id = "host";
      document.body.append(host);
      window.left = 0;
      const leave = () => (window.left += 1);
      mount(Component, {
        target: host,
        props: { ...initial, onback: leave, onreturn: leave, onopen: leave },
      });
    },
    [path, props],
  );
}

const SEARCH = "/src/lib/features/search/SearchPage.svelte";
const SETTINGS = "/src/lib/features/settings/SettingsPage.svelte";
const settingsProps = {
  active: true,
  vaultFolder: null,
  returnLabel: "Quay lại",
};

for (const embedded of [true, false]) {
  test(`search ${embedded ? "embedded in a tab has" : "as a page keeps"} title and ways out`, async ({
    page,
  }) => {
    await mountPage(page, SEARCH, {
      commands: null,
      hint: {},
      preferences: initialSearch(),
      embedded,
    });
    const host = page.locator("#host");
    const region = host.getByRole("region", { name: "Tìm kiếm", exact: true });
    await expect(region).toBeVisible();
    const count = embedded ? 0 : 1;
    await expect(host.getByRole("heading", { level: 1 })).toHaveCount(count);
    await expect(host.locator("[data-search-header] .back")).toHaveCount(count);
    await page.keyboard.press("Escape");
    expect(await page.evaluate(() => window.left)).toBe(count);
  });

  test(`settings ${embedded ? "embedded in a tab has" : "as a page keeps"} title and ways out`, async ({
    page,
  }) => {
    await mountPage(page, SETTINGS, { ...settingsProps, embedded });
    const host = page.locator("#host");
    const count = embedded ? 0 : 1;
    await expect(
      host.getByRole("region", { name: "Cài đặt", exact: true }),
    ).toHaveCount(embedded ? 1 : 0);
    await expect(
      host.getByRole("region", { name: "Dữ liệu", exact: true }),
    ).toBeVisible();
    await expect(host.getByRole("heading", { level: 1 })).toHaveCount(count);
    await expect(
      host.getByRole("button", { name: "Quay lại", exact: true }),
    ).toHaveCount(count);
    const before = page.url();
    await page.keyboard.press("Escape");
    expect(await page.evaluate(() => window.left)).toBe(0);
    await host.getByRole("link", { name: /Dữ liệu/ }).click();
    if (embedded) expect(page.url()).toBe(before);
    else expect(page.url()).toContain("#/settings/data");
  });
}

test("P-F88, P-U02 the error report writes each failure, crash and broken run as one readable line", async ({
  page,
}) => {
  await page.goto("/");
  const [report, clean] = await page.evaluate(async () => {
    const { failureReport } =
      await import("/src/lib/features/settings-general/failure-report.ts");
    const line = (kind, code, duration_ms, ...at) => ({
      kind,
      code,
      duration_ms,
      recorded_utc_ms: new Date(2026, ...at).getTime(),
    });
    const run = (outcome, ...at) => ({
      outcome,
      started_utc_ms: new Date(2026, ...at).getTime(),
    });
    const failures = [
      line("save_recovered", "db.disk_full", 40_200, 11, 30, 21, 40),
      line("save_unrecovered", "db.busy", 185_000, 11, 30, 23, 5),
      line("backup_failed", "io.disk_full", 90, 11, 31, 0, 7),
      line("ui_recovery", "crash_reload", 0, 11, 31, 0, 30),
      line("ui_recovery", "unresponsive_reload", 0, 11, 31, 1, 2),
      line("ui_recovery", "startup_failed", 0, 11, 31, 1, 5),
      line("restore_failed", "io.unreadable", 2_000, 11, 31, 8, 0),
    ];
    const runs = [
      run("unknown", 11, 30, 8, 10),
      run("forced_close", 11, 30, 22, 0),
      run("crash", 11, 31, 0, 20),
    ];
    return [
      { failures, runs },
      { failures: [], runs: [] },
    ].map((found) => failureReport("Lilikan 0.3.0", found));
  });
  expect(report.split("\n")).toEqual([
    "Lilikan 0.3.0",
    "30/12 · lượt mở lúc 08:10: app đóng không bình thường, chưa rõ vì sao",
    "30/12 21:40 · chưa lưu được 40 giây rồi hết · db.disk_full",
    "30/12 · lượt mở lúc 22:00: app đóng khi giao diện không phản hồi",
    "30/12 23:05 · chưa lưu được 3 phút, chưa hết khi đóng kho · db.busy",
    "31/12 00:07 · sao lưu lỗi sau chưa tới 1 giây · io.disk_full",
    "31/12 · lượt mở lúc 00:20: giao diện lỗi lặp lại, đã thoát app",
    "31/12 00:30 · giao diện sập, đã mở lại",
    "31/12 01:02 · giao diện không phản hồi, đã mở lại",
    "31/12 01:05 · giao diện không dựng được",
    "31/12 08:00 · phục hồi lỗi sau 2 giây · io.unreadable",
  ]);
  expect(clean.split("\n")).toEqual([
    "Lilikan 0.3.0",
    "Chưa có lần lưu, sao lưu, phục hồi nào lỗi, và app chưa lần nào sập, trong 14 ngày qua.",
  ]);
});
