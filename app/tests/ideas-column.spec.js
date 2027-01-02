// nhóm: ideas
import { expect, test } from "@playwright/test";

// Trang Ý tưởng: lỗi báo tại chỗ, focus, tình huống trống và chỉ đọc, hộp chọn bằng bàn phím (phiếu P-F45, Phần 1).

const STORY = "Mùa gió chướng";
const CHAPTER = "Chương 1 · Cầu Bến Gió";
const button = (root, name) => root.getByRole("button", { name, exact: true });
const main = (page) => page.locator("[data-ideas-main]");
const detail = (page) => page.locator("[data-idea-detail]");
const body = (page) => detail(page).getByLabel("Nội dung");
const row = (page, text) =>
  page.locator("[data-idea-id]").filter({ hasText: text });
const search = (page) => page.locator("[data-search] input");
const life = (page) =>
  detail(page).getByRole("combobox", { name: "Vòng đời", exact: true });
const toast = (page) => page.locator("[data-toast]");
const box = (page, name) => page.getByRole("dialog", { name });
const calls = (page, name) =>
  page.evaluate(
    (command) =>
      window.lilikanSample.calls
        .filter((c) => c.command === command)
        .map((c) => c.req),
    name,
  );
const fault = (page, ...values) =>
  page.evaluate((all) => window.lilikanSample.faults.push(...all), values);
const held = (page) => page.evaluate(() => window.lilikanSample.held.length);
const release = (page) =>
  page.evaluate(() => window.lilikanSample.held.shift()());

async function start(page, query = "") {
  await page.addInitScript(() => {
    window.lilikanSample = { faults: [], held: [], calls: [] };
  });
  await page.goto("/" + query + "#/p/ideas");
}
async function capture(page, ...texts) {
  for (const text of texts) {
    await button(page, "Ghi ý").first().click();
    const dialog = page.getByRole("dialog");
    await dialog.getByLabel("Nội dung").fill(text);
    await button(dialog, "Ghi ý").click();
    await expect(body(page)).toHaveValue(text);
  }
}
const open = async (page, text) => {
  await button(row(page, text), "Mở ý").click();
  await expect(body(page)).toHaveValue(new RegExp(text));
};
// Hai tính năng của ý bật: ô Vòng đời dùng được.
async function reviewing(page) {
  const on = { value: true, source: { kind: "catalog" } };
  await fault(page, {
    command: "cfgScopeGet",
    patch: { features: { "idea.quick": on, "idea.review": on } },
  });
}
async function pickLife(page, name) {
  await life(page).click();
  await page.getByRole("option", { name, exact: true }).click();
}
async function addTag(page, name) {
  await button(detail(page), "Thêm tag…").click();
  await page.getByRole("menuitem", { name: "Tạo tag mới…" }).click();
  const dialog = page.getByRole("dialog");
  await dialog.getByRole("textbox").fill(name);
  await button(dialog, "Tạo tag").click();
  await expect(detail(page)).toContainText(name);
}

test("row 1: a refused lifecycle goes back, says so below the field and retries the same request", async ({
  page,
}) => {
  await start(page);
  await reviewing(page);
  await capture(page, "Ý một", "Ý hai");
  await pickLife(page, "Giữ");
  await expect(life(page)).toContainText("Giữ");
  await expect(row(page, "Ý hai")).toContainText("Giữ");

  await fault(page, { command: "ideaLifecycleSet", code: "db.busy" });
  await pickLife(page, "Để sau");
  const problem = page.locator("[data-idea-life]").getByRole("alert");
  await expect(problem).toContainText("Chưa đổi được vòng đời.");
  await expect(life(page)).toContainText("Giữ");
  await expect(life(page)).toBeFocused();
  await expect(main(page).getByRole("alert")).toHaveCount(0);
  for (const name of ["Thêm tag…", "Gắn nơi dùng…", "Lưu trữ", "Đóng chi tiết"])
    await expect(button(detail(page), name)).toBeEnabled();

  await open(page, "Ý một");
  await expect(problem).toHaveCount(0);
  await open(page, "Ý hai");
  await expect(life(page)).toContainText("Giữ");
  await expect(problem).toBeVisible();
  await button(problem, "Thử lại").click();
  await expect(life(page)).toContainText("Để sau");
  await expect(problem).toHaveCount(0);
  const [, refused, again] = await calls(page, "ideaLifecycleSet");
  expect(again).toEqual(refused);
});

test("row 1: a later change drops the old retry; a lost reply shows what the vault holds", async ({
  page,
}) => {
  await start(page);
  await reviewing(page);
  await capture(page, "Ý một");
  const problem = page.locator("[data-idea-life]").getByRole("alert");
  await fault(page, { command: "ideaLifecycleSet", code: "db.busy" });
  await pickLife(page, "Để sau");
  await expect(problem).toBeVisible();
  await pickLife(page, "Giữ");
  await expect(life(page)).toContainText("Giữ");
  await expect(problem).toHaveCount(0);

  await fault(page, {
    command: "ideaLifecycleSet",
    after: true,
    code: "op.timeout",
  });
  await pickLife(page, "Để sau");
  await expect(life(page)).toContainText("Để sau");
  await expect(problem).toHaveCount(0);
  expect(await calls(page, "ideaLifecycleSet")).toHaveLength(3);
});

test("row 2: failures of an idea stay in the column, the list keeps only its own", async ({
  page,
}) => {
  await start(page);
  await capture(page, "Ý một", "Ý hai");
  const alert = detail(page).getByRole("alert");

  await fault(page, { command: "ideaGet", code: "db.busy" });
  await button(row(page, "Ý một"), "Mở ý").click();
  await expect(alert).toContainText("Chưa mở được «Ý một».");
  await expect(body(page)).toHaveValue("Ý hai");
  await expect(main(page).getByRole("alert")).toHaveCount(0);
  await button(alert, "Thử lại").click();
  await expect(body(page)).toHaveValue("Ý một");
  await expect(alert).toHaveCount(0);

  // Chưa có ý nào mở: cột chỉ có câu lỗi, đóng được.
  await button(detail(page), "Đóng chi tiết").click();
  await fault(page, { command: "ideaGet", code: "db.busy" });
  await button(row(page, "Ý hai"), "Mở ý").click();
  await expect(alert).toContainText("Chưa mở được «Ý hai».");
  await button(detail(page), "Đóng chi tiết").click();
  await expect(detail(page)).toHaveCount(0);

  await open(page, "Ý hai");
  await fault(page, { command: "ideaArchive", code: "db.busy" });
  await button(detail(page), "Lưu trữ").click();
  await expect(alert).toContainText("Chưa lưu trữ được ý.");
  await expect(main(page).getByRole("alert")).toHaveCount(0);
  await button(alert, "Thử lại").click();
  await expect(row(page, "Ý hai")).toHaveCount(0);
  const [refused, again] = await calls(page, "ideaArchive");
  expect(again).toEqual(refused);

  await open(page, "Ý một");
  await fault(page, { command: "ideaTagCreate", code: "db.busy" });
  await button(detail(page), "Thêm tag…").click();
  await page.getByRole("menuitem", { name: "Tạo tag mới…" }).click();
  await page.getByRole("dialog").getByRole("textbox").fill("Sông");
  await button(page.getByRole("dialog"), "Tạo tag").click();
  await expect(alert).toContainText("Chưa đổi được tag.");
  await expect(main(page).getByRole("alert")).toHaveCount(0);
});

test("row 2: archiving that lost its reply does not claim to have failed", async ({
  page,
}) => {
  await start(page);
  await capture(page, "Ý một");
  await fault(page, {
    command: "ideaArchive",
    after: true,
    code: "op.timeout",
  });
  await button(detail(page), "Lưu trữ").click();
  await expect(detail(page)).toContainText("Ý đang ở Lưu trữ");
  await expect(detail(page).getByRole("alert")).toHaveCount(0);
  await expect(page.locator("[data-idea-id]")).toHaveCount(0);
  await expect(button(detail(page), "Khôi phục")).toBeEnabled();
});

test("row 3: changing the filter keeps the rows, dimmed and out of reach, without moving them", async ({
  page,
}) => {
  await start(page);
  await capture(page, "Ý một", "Ý hai");
  await button(detail(page), "Đóng chi tiết").click();
  const list = page.locator("[data-idea-list]");
  const before = await row(page, "Ý một").boundingBox();
  const height = (await main(page).boundingBox()).height;
  await fault(page, {
    command: "ideaList",
    match: { text: "một" },
    hold: true,
  });
  await search(page).fill("một");
  await expect.poll(() => held(page)).toBe(1);
  await expect(list).toHaveAttribute("aria-busy", "true");
  await expect(list).toHaveCSS("opacity", "0.5");
  await expect(list).toHaveJSProperty("inert", true);
  await expect(page.locator("[data-idea-id]")).toHaveCount(2);
  expect(await row(page, "Ý một").boundingBox()).toEqual(before);
  expect((await main(page).boundingBox()).height).toBe(height);
  await expect(page.getByText("Đang đọc ý tưởng…")).toHaveCount(0);
  await release(page);
  await expect(page.locator("[data-idea-id]")).toHaveCount(1);
  await expect(list).toHaveJSProperty("inert", false);
});

test("row 3: the first read draws waiting rows under the toolbar", async ({
  page,
}) => {
  await page.addInitScript(() => {
    window.lilikanSample = {
      // Tab của Thư viện cũng đọc `ideaList` với `limit: 1` để lấy số: chỉ giữ lượt đọc danh sách.
      faults: [{ command: "ideaList", match: { limit: 24 }, hold: true }],
      held: [],
      calls: [],
    };
  });
  await page.goto("/#/p/ideas");
  const waiting = page.getByRole("status", { name: "Đang đọc ý tưởng…" });
  await expect(waiting).toHaveAttribute("aria-busy", "true");
  await expect(waiting.locator("span")).toHaveCount(4);
  await expect(main(page)).toContainText("Vòng đời · nơi dùng");
  await release(page);
  await expect(waiting).toHaveCount(0);
});

test("row 4, 6: tags are 24 px chips; removing one leaves focus on the group title", async ({
  page,
}) => {
  await start(page);
  await capture(page, "Ý một");
  await addTag(page, "Nhân vật");
  await addTag(page, "Sông");
  const remove = (name) => button(detail(page), `Bỏ tag ${name} khỏi ý`);
  const [a, b] = [
    await remove("Nhân vật").boundingBox(),
    await remove("Sông").boundingBox(),
  ];
  expect(a.height).toBe(24);
  expect(a.y).toBe(b.y);
  await expect(remove("Sông")).toHaveText("×");
  await remove("Nhân vật").click();
  await expect(remove("Nhân vật")).toHaveCount(0);
  await expect(
    detail(page).getByRole("heading", { name: "Tag", exact: true }),
  ).toBeFocused();
});

test("row 5: an unnamed idea prints each line once", async ({ page }) => {
  await start(page);
  await capture(page, "Chỉ một dòng", "Dòng đầu\nDòng sau");
  const name = (text) => row(page, text).locator("> span").first();
  await expect(name("Chỉ một dòng")).toHaveText("Chỉ một dòng");
  await expect(name("Dòng đầu").locator("b")).toHaveText("Dòng đầu");
  await expect(name("Dòng đầu").locator("small")).toHaveText("Dòng sau");
  // Lõi cắt tên thay ở 80 cụm tự vị.
  const long = "sóng ".repeat(30).trim();
  await fault(page, {
    command: "ideaList",
    patch: {
      items: [
        {
          id: "00000000-0000-0000-0000-0000000000f1",
          scope_id: "00000000-0000-0000-0000-000000000001",
          story_title: null,
          lifecycle_code: "new",
          tags: [],
          use_summary: { reference: 0, planned: 0, used: 0 },
          display_title: long.slice(0, 80),
          excerpt: long,
          source: "owned",
          updated_utc_ms: 1,
        },
      ],
      total: 1,
      next: null,
    },
  });
  await search(page).fill("sóng");
  await expect(name("sóng")).toHaveText(long);
});

test("row 6: focus goes to the next row, then to the search field", async ({
  page,
}) => {
  await start(page);
  await capture(page, "Ý một", "Ý hai", "Ý ba");
  await open(page, "Ý hai");
  await button(detail(page), "Lưu trữ").click();
  await expect(button(row(page, "Ý một"), "Mở ý")).toBeFocused();
  await button(toast(page), "Hoàn tác").click();
  await expect(toast(page)).toContainText("Đã khôi phục ý.");
  await expect(row(page, "Ý hai")).toBeVisible();
  await expect(page.locator("body")).not.toBeFocused();

  await open(page, "Ý ba");
  await search(page).fill("hai");
  await expect(page.locator("[data-idea-id]")).toHaveCount(1);
  await button(detail(page), "Đóng chi tiết").click();
  await expect(search(page)).toBeFocused();

  await fault(page, { command: "ideaList", code: "db.busy" });
  await search(page).fill("một");
  await button(main(page).getByRole("alert"), "Thử lại").click();
  await expect(search(page)).toBeFocused();
  await expect(row(page, "Ý một")).toBeVisible();
});

test("row 7: nothing yet is one button; only archived ideas keep the filters", async ({
  page,
}) => {
  await start(page);
  await expect(main(page)).toContainText("Chưa có ý tưởng nào.");
  await expect(main(page).getByRole("button")).toHaveCount(1);
  await expect(main(page).getByRole("combobox")).toHaveCount(0);
  await expect(search(page)).toHaveCount(0);
  await capture(page, "Ý một");
  await button(detail(page), "Lưu trữ").click();
  await expect(page.locator("[data-idea-id]")).toHaveCount(0);
  await expect(button(page, "Ghi ý")).toHaveCount(1);
  await page.getByRole("combobox", { name: "Vòng đời" }).click();
  await page.getByRole("option", { name: "Lưu trữ" }).click();
  await expect(row(page, "Ý một")).toBeVisible();
});

test("row 7: a failed read is a band that says nothing changed", async ({
  page,
}) => {
  await start(page);
  await capture(page, "Ý một");
  await fault(page, { command: "ideaList", code: "db.busy" });
  await search(page).fill("một");
  const band = main(page).getByRole("alert");
  await expect(band).toContainText("Kho đang bận. Thử lại sau giây lát.");
  await expect(band).toContainText("Chưa có gì bị đổi.");
  await expect(band.locator("svg")).toBeVisible();
  await fault(page, { command: "ideaList", code: "module.off" });
  await button(band, "Thử lại").click();
  await expect(band).toContainText("Bật lại ở Bộ công cụ.");
});

test("row 7: a read-only vault says so once at the top", async ({ page }) => {
  await start(page);
  await capture(page, "Ý một");
  await page.goto("/?vault=read-only#/p/ideas");
  const reason = "Kho đang mở chỉ đọc. Bạn vẫn xem được nhưng chưa sửa được.";
  // Trang mở trong tab của Thư viện (phiếu P-F97), câu này đứng ở đầu Thư viện.
  await expect(page.getByText(reason)).toBeVisible();
  await expect(button(page, "Ghi ý")).toBeDisabled();
  await expect(page.getByTitle(reason)).toHaveCount(1);
  await button(page, "Mở ý").click();
  await expect(body(page)).toHaveValue("Ý một");
  await expect(page.getByText(reason)).toHaveCount(1);
  await page.goto("/?vault=read-only#/library");
  await page.getByRole("tab", { name: /^Ý tưởng/ }).click();
  await expect(row(page, "Ý một")).toBeVisible();
  await expect(page.getByText(reason)).toHaveCount(1);
});

test("row 8: both text boxes read as fields", async ({ page }) => {
  await start(page);
  const colors = (locator) =>
    locator.evaluate((node) => {
      const probe = document.createElement("i");
      probe.style.cssText =
        "color:var(--color-control-line);background:var(--color-paper)";
      node.parentElement.append(probe);
      const wanted = getComputedStyle(probe);
      const own = getComputedStyle(node);
      const pairs = [
        [own.borderTopColor, wanted.color],
        [own.backgroundColor, wanted.backgroundColor],
      ];
      probe.remove();
      return pairs.every(([a, b]) => a === b);
    });
  await button(page, "Ghi ý").first().click();
  const dialog = page.getByRole("dialog");
  const field = dialog.getByLabel("Nội dung");
  expect(await colors(field)).toBe(true);
  const text = await field.boundingBox();
  const place = await dialog.getByRole("combobox").boundingBox();
  expect(place.y - (text.y + text.height)).toBeGreaterThanOrEqual(12);
  await field.fill("Ý một");
  await button(dialog, "Ghi ý").click();
  await expect(body(page)).toHaveValue("Ý một");
  expect(await colors(body(page))).toBe(true);
});

test("row 9, 9e, 9g: sizes of the detail column hold when it scrolls", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1100, height: 420 });
  await start(page);
  await capture(page, "Ý một");
  const origin = {
    id: "00000000-0000-0000-0000-0000000000f2",
    title: "Ý chung",
  };
  await fault(page, { command: "ideaGet", patch: { copied_from: origin } });
  await button(detail(page), "Đóng chi tiết").click();
  await open(page, "Ý một");
  const close = await button(detail(page), "Đóng chi tiết").boundingBox();
  expect.soft([close.width, close.height]).toEqual([32, 32]);
  expect.soft((await life(page).boundingBox()).height).toBe(32);
  await expect.soft(detail(page).getByText("Thư viện · Mới")).toBeVisible();
  const place = await detail(page)
    .locator("small")
    .filter({ hasText: /^\s*Thư viện/ })
    .boundingBox();
  const from = await detail(page)
    .getByText("Sao chép từ «Ý chung»")
    .boundingBox();
  expect.soft(from.y).toBeGreaterThanOrEqual(place.y + place.height);
  const size = (name) =>
    detail(page)
      .getByRole("heading", { name })
      .evaluate((node) => getComputedStyle(node).fontSize);
  expect(await size("Tag")).toBe(await size(/^Nơi dùng/));
});

test("row 9b: the name is edited in place; empty shows the first line again", async ({
  page,
}) => {
  await start(page);
  await capture(page, "Dòng đầu\nDòng sau");
  const field = nameField(page);
  await button(detail(page), "Dòng đầu").click();
  await expect(field).toHaveValue("");
  // Chữ vừa gõ ở nội dung đi trước, tên đi sau trên mốc mới.
  await body(page).fill("Dòng đầu\nDòng sau nữa");
  await button(detail(page), "Dòng đầu").click();
  await field.fill("Lá thư");
  await fault(page, { command: "ideaUpdate", after: true, code: "op.timeout" });
  await field.press("Enter");
  await button(detail(page).locator("[data-idea-name]"), "Thử lại").click();
  await expect(button(detail(page), "Lá thư")).toBeFocused();
  await expect(row(page, "Lá thư")).toContainText("Dòng đầu");
  const sent = await calls(page, "ideaUpdate");
  const named = sent.filter(({ title }) => title === "Lá thư");
  expect(new Set(named.map(({ op_id }) => op_id)).size).toBe(1);
  expect(named[0].body).toBe("Dòng đầu\nDòng sau nữa");

  await button(detail(page), "Lá thư").click();
  await field.fill("Tên bỏ dở");
  await field.press("Escape");
  await expect(button(detail(page), "Lá thư")).toBeVisible();
  await button(detail(page), "Lá thư").click();
  await field.fill("");
  await field.press("Enter");
  await expect(button(detail(page), "Dòng đầu")).toBeVisible();
  await page.reload();
  await button(page, "Mở ý").click();
  await expect(body(page)).toHaveValue("Dòng đầu\nDòng sau nữa");
});

// Tên bị từ chối trong lúc tác giả đã gõ tiếp ở nội dung: lượt ghi sau chỉ mang nội dung, nên tên không được coi là xong.
async function renameThenType(page, ...faults) {
  await start(page);
  await capture(page, "Ý khác", "Dòng đầu\nDòng sau");
  await fault(page, ...faults);
  await button(detail(page), "Dòng đầu").click();
  await nameField(page).fill("Lá thư");
  await body(page).click();
  await expect.poll(() => held(page)).toBe(1);
  await page.keyboard.press("Control+End");
  await page.keyboard.type("!");
}
const nameField = (page) =>
  detail(page).getByRole("textbox", { name: /^Đổi tên/ });
const nameBox = (page) => detail(page).locator("[data-idea-name]");
// Kho bận báo bằng `status` ở ô tên, `alert` ở ô nội dung, nên nhận ô tên đang lỗi qua nút của nó.
const nameRetry = (page) => button(nameBox(page), "Thử lại");
const refusedName = { command: "ideaUpdate", hold: true, code: "db.busy" };

test("row 9b: a refused name stays in its field when the text moved on meanwhile", async ({
  page,
}) => {
  await renameThenType(page, refusedName);
  await release(page);
  await expect(nameRetry(page)).toBeVisible();
  await expect(nameField(page)).toHaveValue("Lá thư");
  // Nội dung đã vào kho, nên chỉ ô tên còn báo lỗi.
  await expect(detail(page).getByRole("alert")).toHaveCount(0);
  await expect(body(page)).toHaveValue("Dòng đầu\nDòng sau!");
  await nameRetry(page).click();
  await expect(button(detail(page), "Lá thư")).toBeVisible();
  const last = (await calls(page, "ideaUpdate")).at(-1);
  expect(last).toMatchObject({
    title: "Lá thư",
    body: "Dòng đầu\nDòng sau!",
  });
});

test("row 9b: a name and a text refused together are both still there, each with its error", async ({
  page,
}) => {
  const busy = { command: "ideaUpdate", code: "db.busy" };
  await renameThenType(page, refusedName, busy);
  await release(page);
  await expect(nameRetry(page)).toBeVisible();
  await expect(detail(page).getByRole("alert")).toHaveCount(1);
  await expect(nameField(page)).toHaveValue("Lá thư");
  await nameRetry(page).click();
  await expect(button(detail(page), "Lá thư")).toBeVisible();
  await expect(detail(page).getByRole("alert")).toHaveCount(0);
  await page.reload();
  await expect(row(page, "Lá thư")).toBeVisible();
  await button(row(page, "Lá thư"), "Mở ý").click();
  await expect(body(page)).toHaveValue("Dòng đầu\nDòng sau!");
});

test("row 9b: a name that was written is not blamed for a text that was not", async ({
  page,
}) => {
  const busy = { command: "ideaUpdate", code: "db.busy" };
  await renameThenType(page, { command: "ideaUpdate", hold: true }, busy);
  await release(page);
  await expect(button(detail(page), "Lá thư")).toBeVisible();
  await expect(detail(page).getByRole("alert")).toHaveCount(1);
  await expect(nameRetry(page)).toHaveCount(0);
  await button(detail(page).getByRole("alert"), "Thử lại").click();
  await expect(detail(page).getByRole("alert")).toHaveCount(0);
});

test("row 9b: a refused name keeps its idea open when another one is asked for", async ({
  page,
}) => {
  await renameThenType(page, refusedName);
  await button(row(page, "Ý khác"), "Mở ý").click();
  await release(page);
  await expect(nameRetry(page)).toBeVisible();
  await expect(nameField(page)).toHaveValue("Lá thư");
  await expect(body(page)).toHaveValue("Dòng đầu\nDòng sau!");
});

test("row 9c: the story picker works from its search field", async ({
  page,
}) => {
  await start(page);
  await capture(page, "Ý một");
  await button(detail(page), "Dùng trong Truyện…").click();
  const dialog = box(page, "Dùng trong Truyện");
  const field = dialog.getByRole("textbox", { name: "Tìm Truyện" });
  await expect(field).toBeFocused();
  const option = dialog.getByRole("option", { name: STORY });
  await expect(option).toBeVisible();
  await field.fill("gio chuong");
  // Enter chốt từ của bộ gõ thì chưa chọn gì.
  await field.dispatchEvent("keydown", { key: "Enter", isComposing: true });
  await expect(option).toHaveAttribute("aria-selected", "false");
  await field.press("ArrowDown");
  await expect(option).toBeFocused();
  await field.focus();
  await field.press("Enter");
  await expect(option).toHaveAttribute("aria-selected", "true");
  await expect(dialog).toBeVisible();
  await field.press("Enter");
  await expect(dialog).toBeHidden();
  expect(await calls(page, "ideaShare")).toHaveLength(1);
});

test("row 9c: attaching starts in the search field and skips what is attached", async ({
  page,
}) => {
  await start(page);
  await button(page, "Ghi ý").first().click();
  await page.getByRole("combobox", { name: "Nơi chứa" }).click();
  await page.getByRole("option", { name: STORY }).first().click();
  await page.getByRole("dialog").getByLabel("Nội dung").fill("Ý một");
  await button(page.getByRole("dialog"), "Ghi ý").click();
  await expect(body(page)).toHaveValue("Ý một");
  const dialog = box(page, "Gắn nơi dùng");
  const field = dialog.getByRole("textbox");
  for (const count of [1, 2]) {
    await button(detail(page), "Gắn nơi dùng…").click();
    await expect(field).toBeFocused();
    await expect(dialog.getByRole("option", { name: CHAPTER })).toBeVisible();
    await field.press("Enter");
    await expect(dialog.getByRole("option", { selected: true })).toHaveCount(1);
    await field.press("Enter");
    await expect(dialog).toBeHidden();
    await expect(detail(page).locator("[data-use]")).toHaveCount(count);
  }
});

test("row 9d, 9h: one small × per story, one line for a long unnamed idea", async ({
  page,
}) => {
  await start(page);
  await capture(page, "sóng ".repeat(120).trim());
  const crumb = async (open, title) => {
    await button(detail(page), open).click();
    const line = box(page, title).getByText(/^Ý tưởng › /);
    await expect(line).toHaveAttribute("title", /sóng$/);
    expect((await line.boundingBox()).height).toBeLessThan(24);
    await expect(line).toHaveCSS("text-overflow", "ellipsis");
  };
  await crumb("Gắn nơi dùng…", "Gắn nơi dùng");
  await page.keyboard.press("Escape");
  await crumb("Sao chép để dùng riêng…", "Sao chép để dùng riêng");
  await page.keyboard.press("Escape");
  await crumb("Dùng trong Truyện…", "Dùng trong Truyện");
  const dialog = box(page, "Dùng trong Truyện");
  await dialog.getByRole("option", { name: STORY }).click();
  await button(dialog, "Dùng").click();
  const stop = button(detail(page), `Thôi dùng trong ${STORY}`);
  expect((await stop.boundingBox()).width).toBe(32);
});

test("row 9i: no story, no buttons that need one", async ({ page }) => {
  await page.addInitScript(() => {
    window.lilikanSample = {
      faults: [
        {
          command: "libShelfList",
          match: { sort: "title_asc" },
          patch: { stories: [], total_stories: 0 },
        },
      ],
      held: [],
      calls: [],
    };
  });
  await page.goto("/#/p/ideas");
  await capture(page, "Ý một");
  await expect(button(detail(page), "Gắn nơi dùng…")).toBeVisible();
  for (const name of ["Dùng trong Truyện…", "Sao chép để dùng riêng…"])
    await expect(button(detail(page), name)).toHaveCount(0);
});

test("row 22b: a story without a name still has one everywhere on the page", async ({
  page,
}) => {
  await page.addInitScript(() => {
    window.lilikanSample = { faults: [], held: [], calls: [] };
  });
  const name = "Truyện chưa đặt tên";
  await page.goto("/");
  await button(page, "+ Tạo Truyện").click();
  await button(page, "Chương mới").click();
  await expect(page.locator(".ProseMirror")).toBeVisible();
  await page.goto("/#/p/ideas");
  await capture(page, "Ý một");
  await page.getByRole("combobox", { name: "Phạm vi" }).click();
  await expect(page.getByRole("option", { name })).toHaveCount(1);
  await page.keyboard.press("Escape");
  await button(detail(page), "Gắn nơi dùng…").click();
  const dialog = box(page, "Gắn nơi dùng");
  await dialog.getByRole("combobox", { name: "Truyện" }).click();
  await page.getByRole("option", { name }).click();
  await dialog.getByRole("option").first().click();
  await button(dialog, "Gắn").click();
  await expect(toast(page)).toContainText(`Ý hiện ở Ý tưởng của ${name}.`);
  await expect(button(detail(page), `Thôi dùng trong ${name}`)).toBeVisible();
});

test("row 19: on the search page Esc closes the box, not the page", async ({
  page,
}) => {
  await page.addInitScript(() => {
    window.lilikanSample = { faults: [], held: [], calls: [] };
  });
  await page.goto("/");
  await page.goto("/#/search");
  const field = page.locator("#search-query, input[type=search]").first();
  await field.focus();
  await page.keyboard.press("Control+Shift+I");
  await expect(page.getByRole("dialog", { name: "Ghi ý" })).toBeVisible();
  const hash = await page.evaluate(() => location.hash);
  await page.keyboard.press("Escape");
  await expect(page.getByRole("dialog", { name: "Ghi ý" })).toBeHidden();
  await page.waitForTimeout(200);
  expect(await page.evaluate(() => location.hash)).toBe(hash);
  await expect(field).toBeFocused();
});
