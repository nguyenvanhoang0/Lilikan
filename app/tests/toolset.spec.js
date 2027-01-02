// nhóm: toolset
import { expect, test } from "@playwright/test";
import { scrollPageTo } from "./support/page-scroll.js";

// Bộ công cụ của Truyện, trên dữ liệu mẫu (phiếu P-B84; đường nối kho thật ở `live-toolset.spec.js`). Dữ liệu gốc: Viết tự do, không gói, Quyển 2 theo Truyện.

const WIKI = "Wiki";
const REL = "Quan hệ và thế giới";
const TL = "Timeline";
const PROP = "Mệnh đề";
const MOC = "Dữ kiện theo mốc";
const MYS = "Trinh thám, Bí ẩn, Kinh dị";

const row = (page, name) =>
  page
    .getByRole("listitem", { name, exact: true })
    .and(page.locator("[data-module]"));
const toggle = (page, name) => page.getByRole("switch", { name, exact: true });
const level = (page, name, value) =>
  page
    .getByRole("radiogroup", { name: `Mức ${name}`, exact: true })
    .getByRole("radio", { name: value });
const scope = (page, name) =>
  page
    .getByRole("radiogroup", { name: "Phạm vi" })
    .getByRole("radio", { name, exact: true });
const base = (page) => page.getByRole("combobox", { name: "Cách viết" });
const packs = (page) => page.getByRole("button", { name: /^Gói/ });
const dialog = (page) => page.getByRole("dialog").and(page.locator("dialog"));
const lines = (page) => dialog(page).locator("[data-line]");
const inDialog = (page, name) =>
  dialog(page).getByRole("button", { name, exact: true });
const toast = (page) => page.locator("[data-toast]");

async function open(page, query = "") {
  await page.goto(`/#/p/toolset-sample${query}`);
  await expect(page.locator("[data-feature-frame]")).toBeVisible();
}

async function apply(page) {
  await inDialog(page, "Áp thay đổi").click();
  await expect(dialog(page)).toHaveCount(0);
}

async function chooseBase(page, name) {
  await base(page).click();
  await page.getByRole("option", { name, exact: true }).click();
}

async function choosePack(page, name) {
  await packs(page).click();
  await page.getByRole("option", { name }).click();
}

async function expectOn(page, names) {
  for (const name of names)
    await expect(toggle(page, name)).toHaveAttribute("aria-checked", "true");
}
async function expectOff(page, names) {
  for (const name of names)
    await expect(toggle(page, name)).toHaveAttribute("aria-checked", "false");
}

test("choose a way of writing, back out of turning Wiki off, then set volume 2 apart", async ({
  page,
}) => {
  await open(page);
  await expectOff(page, [WIKI, REL, TL]);
  await chooseBase(page, "Kết hợp");
  await expect(dialog(page)).toContainText("Cách viết Kết hợp");
  await expect(lines(page)).toHaveText([
    /^Bật\s*Wiki · Cơ bản\.$/,
    /^Bật\s*Quan hệ và thế giới · Cơ bản\.$/,
    /^Bật\s*Timeline · Cơ bản\.$/,
  ]);
  await apply(page);
  await expect(toast(page)).toContainText("Đã áp: Cách viết Kết hợp.");
  await expect(base(page)).toContainText("Kết hợp");
  await expect(base(page)).toBeFocused();
  await expectOn(page, [WIKI, REL, TL]);

  await toggle(page, WIKI).click();
  await expect(lines(page)).toHaveText([
    /^Tắt\s*Wiki\.$/,
    /^Tắt\s*Quan hệ và thế giới, vì cần Wiki\.$/,
    /^Giữ\s*Dữ liệu đã ghi vẫn ở trong Kho, bật lại là thấy\.$/,
  ]);
  await inDialog(page, "Hủy").click();
  await expect(dialog(page)).toHaveCount(0);
  await expectOn(page, [WIKI, REL]);
  await expect(toggle(page, WIKI)).toBeFocused();

  await scope(page, "Quyển 2").click();
  await expect(row(page, TL)).toContainText("Theo Truyện");
  await level(page, TL, "Nâng cao").click();
  await expect(lines(page)).toHaveText([
    /^Đổi\s*Timeline: Cơ bản → Nâng cao\.$/,
    /^Giữ\s*Cấu hình của Truyện «Mùa gió chướng»\.$/,
  ]);
  await apply(page);
  await expect(level(page, TL, "Nâng cao")).toBeChecked();
  await expect(row(page, TL)).toContainText("Khác Truyện");
  await expect(row(page, WIKI)).toContainText("Theo Truyện");
  const follow = row(page, TL).getByRole("button", { name: "Theo Truyện" });
  await expect(follow).toBeVisible();

  await scope(page, "Truyện").click();
  await expect(level(page, TL, "Cơ bản")).toBeChecked();
  await toggle(page, "Ý tưởng").click();
  await expect(lines(page)).toContainText([
    "Ý tưởng.",
    "Quyển 2 vẫn dùng Timeline Nâng cao.",
    "Dữ liệu đã ghi",
  ]);
  await page.keyboard.press("Escape");

  await scope(page, "Quyển 2").click();
  await follow.click();
  await expect(dialog(page)).toContainText("Timeline theo Truyện");
  await apply(page);
  await expect(follow).toHaveCount(0);
  await expect(row(page, TL)).toBeFocused();
  await expect(level(page, TL, "Cơ bản")).toBeChecked();
});

test("turning on a module whose root is off lists both", async ({ page }) => {
  await open(page);
  await toggle(page, REL).click();
  await expect(lines(page)).toHaveText([
    /^Bật\s*Wiki · Cơ bản\.$/,
    /^Bật\s*Quan hệ và thế giới · Cơ bản\.$/,
  ]);
  await apply(page);
  await expectOn(page, [WIKI, REL]);
  await expect(row(page, REL)).toContainText("Tự chỉnh");
  // Lõi ghim cả mô-đun gốc bật kèm (P-C25), nên nó cũng có dấu và nút Đặt lại.
  await expect(row(page, WIKI)).toContainText("Tự chỉnh");
  await expect(page.getByRole("button", { name: "Đặt lại" })).toHaveCount(2);
});

test("an own choice outlives a new way of writing and has its own reset", async ({
  page,
}) => {
  await open(page);
  await chooseBase(page, "Kết hợp");
  await apply(page);
  await toggle(page, WIKI).click();
  await apply(page);
  await expect(row(page, REL)).toContainText("Cần Wiki, bạn đã tắt.");

  await chooseBase(page, "Lập kế hoạch");
  await expect(lines(page).filter({ hasText: "Giữ" })).toContainText([
    "Quan hệ và thế giới vẫn tắt: cần Wiki, bạn đã tắt.",
    "Dữ kiện theo mốc vẫn tắt: cần Wiki, bạn đã tắt.",
  ]);
  await apply(page);
  await expectOff(page, [WIKI, REL, MOC]);
  await expect(row(page, MOC)).toContainText("Cần Wiki, bạn đã tắt.");
  await expect(page.getByRole("button", { name: "Đặt lại" })).toHaveCount(1);

  await row(page, WIKI).getByRole("button", { name: "Đặt lại" }).click();
  await expect(lines(page).filter({ hasText: "Bật" })).toHaveCount(3);
  await apply(page);
  await expectOn(page, [WIKI, REL, MOC]);
  await expect(page.getByRole("button", { name: "Đặt lại" })).toHaveCount(0);
});

test("a pack that only brings advanced relations still has a basic level", async ({
  page,
}) => {
  await open(page);
  await choosePack(page, MYS);
  await expect(dialog(page)).toContainText(`Thêm gói ${MYS}`);
  await apply(page);
  await expect(packs(page)).toBeFocused();
  await expect(packs(page)).toContainText(MYS);
  await expect(level(page, REL, "Nâng cao")).toBeChecked();
  await level(page, REL, "Cơ bản").click();
  await apply(page);
  await expectOn(page, [REL]);
  await expect(level(page, REL, "Cơ bản")).toBeChecked();
});

test("turning Wiki off with three modules on it goes and comes back in one step", async ({
  page,
}) => {
  await open(page);
  await choosePack(page, MYS);
  await apply(page);
  const all = [WIKI, REL, PROP, MOC];
  await expectOn(page, all);
  await toggle(page, WIKI).click();
  await expect(lines(page).filter({ hasText: /^Tắt/ })).toHaveCount(4);
  await apply(page);
  await expectOff(page, all);
  await toast(page).getByRole("button", { name: "Hoàn tác" }).click();
  await expect(toast(page)).toContainText("Đã hoàn tác: Tắt Wiki.");
  await expectOn(page, all);
  await expect(row(page, WIKI)).not.toContainText("Tự chỉnh");
  await expect(toggle(page, WIKI)).toBeFocused();
});

test("a pack that changes no tool says so and can still be added", async ({
  page,
}) => {
  await open(page);
  await choosePack(page, "Truyện ngắn, Tản văn");
  await expect(dialog(page)).toContainText("Không có công cụ nào đổi.");
  await expect(lines(page)).toHaveCount(0);
  await apply(page);
  await expect(packs(page)).toContainText("Truyện ngắn, Tản văn");
});

test("a volume loses its own tool when the story turns the root off", async ({
  page,
}) => {
  await open(page);
  await toggle(page, WIKI).click();
  await apply(page);
  await scope(page, "Quyển 2").click();
  await toggle(page, REL).click();
  await apply(page);
  await scope(page, "Truyện").click();
  await expectOff(page, [REL]);
  await toggle(page, WIKI).click();
  await expect(lines(page)).toContainText([
    "Wiki.",
    "Quan hệ và thế giới ở Quyển 2, vì cần Wiki.",
    "Dữ liệu đã ghi",
  ]);
  await apply(page);
  await scope(page, "Quyển 2").click();
  await expectOff(page, [WIKI, REL]);
  await expect(row(page, REL)).toContainText("Cần Wiki, bạn đã tắt.");
});

test("a volume that drops a tool keeps the root the story brought along", async ({
  page,
}) => {
  await open(page);
  await toggle(page, REL).click();
  await apply(page);
  await toggle(page, REL).click();
  await expect(lines(page).filter({ hasText: /^Tắt/ })).toHaveText([
    /^Tắt\s*Quan hệ và thế giới\.$/,
  ]);
  await inDialog(page, "Hủy").click();

  await scope(page, "Quyển 2").click();
  await toggle(page, REL).click();
  await expect(lines(page).filter({ hasText: /^Tắt/ })).toHaveText([
    /^Tắt\s*Quan hệ và thế giới\.$/,
  ]);
  await apply(page);
  await expectOn(page, [WIKI]);
  await expectOff(page, [REL]);
  await expect(row(page, WIKI)).toContainText("Theo Truyện");
  await expect(row(page, REL)).toContainText("Khác Truyện");
});

test("defaults for new stories leave the story alone", async ({ page }) => {
  await open(page, "?scope=new-story");
  await expect(
    page.getByRole("heading", { name: "Mặc định cho Truyện mới" }),
  ).toBeVisible();
  await expect(page.getByText("Chỉ áp cho Truyện tạo sau này")).toBeVisible();
  await expect(page.getByRole("radiogroup", { name: "Phạm vi" })).toHaveCount(
    0,
  );
  await expectOn(page, [WIKI, REL, TL]);
  await toggle(page, WIKI).click();
  await expect(lines(page)).toHaveCount(2);
  await expect(dialog(page)).not.toContainText("Giữ");
  await apply(page);
  await expectOff(page, [WIKI, REL]);

  // Đổi địa chỉ mà không tải lại, nên cấu hình trong bộ nhớ còn nguyên.
  await page.evaluate(() => (globalThis.location.hash = "#/p/toolset-sample"));
  await expect(base(page)).toContainText("Viết tự do");
  await expectOff(page, [WIKI, TL]);
  await expect(page.getByText("Tự chỉnh", { exact: true })).toHaveCount(0);
  await page.evaluate(
    () => (globalThis.location.hash = "#/p/toolset-sample?scope=new-story"),
  );
  await expectOn(page, [TL]);
  await expectOff(page, [WIKI]);
});

test("backing out leaves the switch, the level and both choices as applied", async ({
  page,
}) => {
  await open(page, "?scope=new-story");
  await toggle(page, TL).click();
  await page.keyboard.press("Escape");
  await expect(dialog(page)).toHaveCount(0);
  await expectOn(page, [TL]);
  await expect(toggle(page, TL)).toBeFocused();

  await level(page, TL, "Cơ bản").focus();
  await page.keyboard.press("ArrowRight");
  await expect(dialog(page)).toContainText("Timeline · Nâng cao");
  await page.keyboard.press("Escape");
  await expect(level(page, TL, "Cơ bản")).toBeChecked();
  await expect(level(page, TL, "Nâng cao")).not.toBeChecked();
  await expect(level(page, TL, "Nâng cao")).toBeFocused();
  // Bấm lại đúng mức vừa hủy vẫn mở xem trước.
  await level(page, TL, "Nâng cao").click();
  await inDialog(page, "Hủy").click();
  await expect(level(page, TL, "Cơ bản")).toBeChecked();

  await chooseBase(page, "Lập kế hoạch");
  await inDialog(page, "Hủy").click();
  await expect(base(page)).toContainText("Kết hợp");
  await expect(base(page)).toBeFocused();

  await choosePack(page, MYS);
  await page.keyboard.press("Escape");
  await expect(dialog(page)).toHaveCount(0);
  await expect(packs(page)).toContainText("Chưa chọn gói");
  await expect(packs(page)).toBeFocused();
  await expect(toast(page)).toHaveCount(0);
});

test("a module without advanced features has that level greyed out with a note", async ({
  page,
}) => {
  await open(page);
  await toggle(page, "Hành trình viết").click();
  await apply(page);
  await expect(level(page, "Hành trình viết", "Nâng cao")).toBeDisabled();
  await expect(row(page, "Hành trình viết")).toContainText(
    "Chỉ có mức Cơ bản.",
  );
});

test("settings changed elsewhere must be reloaded before applying", async ({
  page,
}) => {
  await open(page, "?case=stale");
  await toggle(page, WIKI).click();
  await expect(dialog(page)).toContainText("Cấu hình đã thay đổi.");
  await expect(inDialog(page, "Áp thay đổi")).toBeDisabled();
  await inDialog(page, "Tải lại").click();
  await expect(inDialog(page, "Tải lại")).toHaveCount(0);
  await expect(dialog(page).locator("[data-preview]")).toBeFocused();
  await apply(page);
  await expectOn(page, [WIKI, "Hành trình viết"]);
});

test("opening from another tool marks and focuses its row", async ({
  page,
}) => {
  await open(page, "?scope=volume&focus=m04_tl");
  await expect(row(page, TL)).toBeFocused();
  await expect(row(page, TL)).toHaveClass(/marked/);
  await expect(page.locator("li.marked")).toHaveCount(1);
  await expect(page.getByText(/^Mục đổi riêng ở Quyển ghi/)).toBeVisible();
  await expect(
    page.getByRole("button", { name: "Cột Timeline" }),
  ).toBeVisible();
  // Cách viết và gói là của Truyện.
  await expect(base(page)).toBeDisabled();
  await expect(packs(page)).toBeDisabled();
});

test("the reminder for linking scenes stays until volume 2 has the level", async ({
  page,
}) => {
  await open(page, "?scope=volume&focus=m04_tl");
  const hint = page.getByText(
    "Gắn cảnh cần Timeline ở mức Nâng cao cho Quyển 2. Đổi mức ở dòng được đánh dấu.",
  );
  await expect(hint).toBeVisible();
  await toggle(page, TL).click();
  await apply(page);
  await expect(hint).toBeVisible();
  await scope(page, "Truyện").click();
  await expect(hint).toHaveCount(0);
  await scope(page, "Quyển 2").click();
  await level(page, TL, "Nâng cao").click();
  await apply(page);
  await expect(hint).toHaveCount(0);

  await open(page, "?scope=volume&focus=m02_wiki");
  await expect(row(page, WIKI)).toHaveClass(/marked/);
  await expect(hint).toHaveCount(0);
});

test("the way back is named after where the page was opened", async ({
  page,
}) => {
  await open(page);
  await expect(
    page.getByRole("button", { name: "Mùa gió chướng", exact: true }),
  ).toBeVisible();
  await expect(page.locator("[data-module]").nth(3)).toHaveAttribute(
    "data-module",
    "m06_prop",
  );
  await open(page, "?scope=new-story");
  await expect(
    page
      .getByRole("button", { name: "Cài đặt", exact: true })
      .and(page.locator(".back")),
  ).toBeVisible();
});

for (const [state, message] of [
  ["read_only", "Kho đang mở chỉ đọc. Bạn vẫn xem được nhưng chưa sửa được."],
  ["locked", "Kho đang bị một chương trình khác giữ."],
]) {
  test(`${state} greys out every change but still shows both scopes`, async ({
    page,
  }) => {
    await open(page, `?state=${state}`);
    await expect(page.locator(".notice")).toHaveText(message);
    for (const name of [WIKI, TL, "Ý tưởng"])
      await expect(toggle(page, name)).toBeDisabled();
    await expect(level(page, "Ý tưởng", "Nâng cao")).toBeDisabled();
    await expect(base(page)).toBeDisabled();
    await expect(packs(page)).toBeDisabled();
    await scope(page, "Quyển 2").click();
    await expect(row(page, TL)).toContainText("Theo Truyện");
  });
}

test("loading shows the shared message instead of the list", async ({
  page,
}) => {
  await open(page, "?state=loading");
  await expect(page.getByText("Đang tải…")).toBeVisible();
  await expect(page.locator("[data-module]")).toHaveCount(0);
});

test("keys of a Telex composition stay with the input method", async ({
  page,
}) => {
  await open(page);
  await packs(page).click();
  const filter = page.getByRole("searchbox");
  await expect(filter).toBeFocused();
  const client = await page.context().newCDPSession(page);
  await client.send("Input.imeSetComposition", {
    text: "tiên",
    selectionStart: 4,
    selectionEnd: 4,
  });
  await expect(page.getByRole("option")).toHaveCount(1);
  for (const key of ["Enter", "Escape"]) {
    await filter.dispatchEvent("keydown", {
      key,
      isComposing: true,
      bubbles: true,
      cancelable: true,
    });
    await expect(filter).toBeVisible();
    await expect(dialog(page)).toHaveCount(0);
  }
  await client.send("Input.insertText", { text: "tiên" });
  await page.keyboard.press("Escape");
  await expect(filter).toHaveCount(0);
  await expect(packs(page)).toBeFocused();
});

test("ten tools fit at 1440 × 900 within 1000 px, and nothing overflows at 1100 px", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await open(page);
  await choosePack(page, MYS);
  await apply(page);
  await scope(page, "Quyển 2").click();
  await level(page, TL, "Cơ bản").click();
  await apply(page);
  await scrollPageTo(page, 0);
  const rows = page.locator("[data-module]");
  await expect(rows).toHaveCount(10);
  for (const item of await rows.all())
    await expect(item).toBeInViewport({ ratio: 1 });
  expect((await rows.first().boundingBox()).width).toBeLessThanOrEqual(1000);

  await page.setViewportSize({ width: 1100, height: 900 });
  expect(
    await page.evaluate(
      () =>
        document.querySelector("[data-scroll-pane]").scrollWidth -
        document.querySelector("[data-scroll-pane]").clientWidth,
    ),
  ).toBeLessThanOrEqual(0);
  const small = await page
    .locator("[data-feature-frame]")
    .locator("button:visible, label:visible")
    .evaluateAll((targets) =>
      targets
        .map((target) => {
          const { width, height } = target.getBoundingClientRect();
          return { text: target.textContent.trim(), width, height };
        })
        .filter(({ width, height }) => width < 24 || height < 24),
    );
  expect(small).toEqual([]);
});
