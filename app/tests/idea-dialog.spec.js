// nhóm: ideas
// Hộp «Ghi ý»: gõ được ngay, lỡ đóng không mất chữ, mở được từ mọi màn (phiếu P-F11, Bảng ca), trên bộ lệnh mẫu.
import { expect, test } from "@playwright/test";

const LINE = "Hạnh giấu lá thư trong mái chèo";
const KEY = "Control+Shift+I";
const button = (root, name) => root.getByRole("button", { name, exact: true });
const box = (page) => page.getByRole("dialog", { name: "Ghi ý" });
const field = (page) => box(page).getByLabel("Nội dung");
const scope = (page) => box(page).locator("button[aria-haspopup=listbox]");
const detail = (page) =>
  page.locator("[data-idea-detail]").getByLabel("Nội dung");
const toast = (page) => page.locator("[data-toast]");
const question = (page) =>
  page.getByRole("dialog", { name: "Đóng khi chưa lưu?" });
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
const go = (page, hash) =>
  page.evaluate((next) => (location.hash = next), hash);
const close = (page) =>
  page.evaluate(() => {
    const results = (window.closeResults ??= []);
    const at = results.push("waiting") - 1;
    void window.lilikanSample.requestClose().then((ok) => (results[at] = ok));
  });
const closes = (page) => page.evaluate(() => window.closeResults);

test.beforeEach(async ({ page }) => {
  await page.addInitScript(() => {
    window.lilikanSample = { faults: [], held: [], calls: [] };
  });
});

async function ideas(page, query = "") {
  await page.goto(`/${query}#/p/ideas`);
  await expect(button(page, "Ghi ý").first()).toBeVisible();
}
async function openBox(page) {
  await button(page, "Ghi ý").first().click();
  await expect(box(page)).toBeVisible();
}
// Tạo một Truyện, trả mã của nó.
async function story(page) {
  await page.goto("/");
  await button(page, "+ Tạo Truyện").click();
  await expect(page).toHaveURL(/#\/story\//);
  return (await page.evaluate(() => location.hash)).split("/")[2];
}
async function pick(page, name) {
  await scope(page).click();
  await page.getByRole("option", { name, exact: true }).click();
}

test("case 1: typing starts in the field, plain and composed", async ({
  page,
}) => {
  await ideas(page);
  await openBox(page);
  await page.keyboard.type("Hạnh giấu ");
  const cdp = await page.context().newCDPSession(page);
  for (const text of ["l", "la", "lá"])
    await cdp.send("Input.imeSetComposition", {
      text,
      selectionStart: text.length,
      selectionEnd: text.length,
    });
  await cdp.send("Input.insertText", { text: "lá" });
  await expect(field(page)).toHaveValue("Hạnh giấu lá");
});

test("case 2, 3: Esc and × keep the text and its place, Cancel drops it", async ({
  page,
}) => {
  await story(page);
  await go(page, "#/p/ideas");
  await openBox(page);
  await expect(box(page)).not.toContainText("Đoạn ghi dở lúc trước");
  await field(page).fill(LINE);
  await field(page).press("Escape");
  await expect(box(page)).toBeHidden();
  await openBox(page);
  await expect(field(page)).toHaveValue(LINE);
  await pick(page, "Truyện chưa đặt tên");
  await field(page).press("Escape");
  await openBox(page);
  await expect(scope(page)).toContainText("Truyện chưa đặt tên");
  await expect(box(page)).toContainText("Đoạn ghi dở lúc trước");
  await page.keyboard.type(" cũ");
  await expect(field(page)).toHaveValue(`${LINE} cũ`);
  await button(box(page), "Đóng").click();
  await openBox(page);
  await expect(field(page)).toHaveValue(`${LINE} cũ`);
  await button(box(page), "Hủy").click();
  await openBox(page);
  await expect(field(page)).toHaveValue("");
  await expect(box(page)).not.toContainText("Đoạn ghi dở lúc trước");
  expect(await calls(page, "ideaCreate")).toHaveLength(0);
});

test("case 4, 5d: a refused save keeps the text and the operation, then the field is empty", async ({
  page,
}) => {
  await ideas(page);
  await openBox(page);
  await field(page).fill(LINE);
  await fault(page, { command: "ideaCreate", code: "db.busy" });
  await page.keyboard.press("Control+Enter");
  await expect(box(page).getByRole("alert")).toBeVisible();
  await expect(field(page)).toHaveValue(LINE);
  await field(page).press("Escape");
  await openBox(page);
  await button(box(page), "Thử lại").click();
  await expect(detail(page)).toHaveValue(LINE);
  const [first, second, ...rest] = await calls(page, "ideaCreate");
  expect(second).toEqual(first);
  expect(rest).toEqual([]);
  await openBox(page);
  await expect(field(page)).toHaveValue("");
});

test("case 4a: after a lost reply the text can be edited and stays one idea", async ({
  page,
}) => {
  await ideas(page);
  await openBox(page);
  await field(page).fill(LINE);
  await fault(page, { command: "ideaCreate", after: true, code: "op.timeout" });
  await button(box(page), "Ghi ý").click();
  await expect(box(page).getByRole("alert")).toBeVisible();
  await field(page).press("Escape");
  await openBox(page);
  await expect(field(page)).toBeEditable();
  await expect(scope(page)).toBeDisabled();
  await field(page).fill("Chữ mới nhất");
  await button(box(page), "Thử lại").click();
  await expect(detail(page)).toHaveValue("Chữ mới nhất");
  await expect(page.locator("[data-idea-id]")).toHaveCount(1);
  const [first, second] = await calls(page, "ideaCreate");
  expect(second).toEqual(first);
  expect(await calls(page, "ideaUpdate")).toHaveLength(1);
});

test("case 4b: a lost reply, a busy vault, then one idea only", async ({
  page,
}) => {
  await ideas(page);
  await openBox(page);
  await field(page).fill(LINE);
  await fault(
    page,
    { command: "ideaCreate", callNumber: 1, after: true, code: "op.timeout" },
    { command: "ideaCreate", callNumber: 2, code: "db.busy" },
  );
  await button(box(page), "Ghi ý").click();
  for (const sent of [1, 2]) {
    await expect.poll(() => calls(page, "ideaCreate")).toHaveLength(sent);
    await button(box(page), "Thử lại").click();
  }
  await expect(detail(page)).toHaveValue(LINE);
  await expect(page.locator("[data-idea-id]")).toHaveCount(1);
});

test("case 4b: the open idea keeps its save through a busy retry", async ({
  page,
}) => {
  await ideas(page);
  await openBox(page);
  await field(page).fill(LINE);
  await button(box(page), "Ghi ý").click();
  await expect(detail(page)).toBeEditable();
  await fault(
    page,
    { command: "ideaUpdate", callNumber: 1, after: true, code: "op.timeout" },
    { command: "ideaUpdate", callNumber: 2, code: "db.busy" },
  );
  await detail(page).fill("Đã sửa");
  await detail(page).blur();
  const retry = button(page.locator("[data-idea-detail]"), "Thử lại");
  for (const sent of [1, 2]) {
    await expect.poll(() => calls(page, "ideaUpdate")).toHaveLength(sent);
    await retry.click();
  }
  await expect.poll(() => calls(page, "ideaUpdate")).toHaveLength(3);
  await expect(retry).toHaveCount(0);
  const sent = await calls(page, "ideaUpdate");
  expect(new Set(sent.map(({ op_id }) => op_id)).size).toBe(1);
  await expect(page.getByText("Ý này đã đổi ở nơi khác")).toHaveCount(0);
});

test("case 5, 5c: text left behind survives another screen, closing makes it an idea", async ({
  page,
}) => {
  await ideas(page);
  await openBox(page);
  await field(page).fill(LINE);
  await go(page, "#/library");
  await expect(box(page)).toBeHidden();
  expect(await calls(page, "ideaCreate")).toHaveLength(0);
  await fault(
    page,
    { command: "ideaCreate", callNumber: 1, code: "db.busy" },
    { command: "ideaCreate", callNumber: 2, code: "db.busy" },
  );
  await close(page);
  await expect.poll(() => closes(page)).toEqual([false]);
  await expect(toast(page)).toContainText("Ý đang gõ chưa ghi được.");
  await close(page);
  await expect(question(page)).toBeVisible();
  await button(question(page), "Ở lại").click();
  await close(page);
  await expect.poll(async () => (await closes(page)).at(-1)).toBe(true);
  const sent = await calls(page, "ideaCreate");
  expect(sent.map(({ body }) => body)).toEqual([LINE, LINE, LINE]);
  expect(new Set(sent.map(({ op_id }) => op_id)).size).toBe(1);
});

test("case 5b: text of one vault never enters another", async ({ page }) => {
  await ideas(page);
  await openBox(page);
  await field(page).fill(LINE);
  await go(page, "#/settings/data");
  await button(page, "Phục hồi toàn Thư viện…").click();
  const restore = page.getByRole("dialog");
  await button(restore, "Tiếp").click();
  await button(restore, "Phục hồi").click();
  await button(restore, "Mở kho mới").click();
  await expect
    .poll(async () => (await calls(page, "vaultOpen")).length)
    .toBe(2);
  await expect(page).toHaveURL(/#\/library$/);
  await go(page, "#/p/ideas");
  await openBox(page);
  await expect(field(page)).toHaveValue("");
  await field(page).press("Escape");
  // Chữ đã thành ý ở kho cũ ngay trước lúc đổi (P-F25, ca 4b), nên đóng cửa sổ ở kho mới không còn gì để hỏi.
  const all = await page.evaluate(() =>
    window.lilikanSample.calls.map(({ command }) => command),
  );
  expect(all.indexOf("ideaCreate")).toBeLessThan(all.lastIndexOf("vaultOpen"));
  await close(page);
  await expect.poll(async () => (await closes(page)).at(-1)).toBe(true);
  expect(await calls(page, "ideaCreate")).toHaveLength(1);
});

test("case 6: the key opens the box on every screen, with the story preselected", async ({
  page,
}) => {
  const id = await story(page);
  await go(page, "#/library");
  const heading = (name) =>
    page.locator("main").getByRole("heading", { name, exact: true, level: 1 });
  const screens = [
    ["#/library", "Thư viện", heading("Thư viện")],
    [`#/story/${id}`, "Truyện chưa đặt tên", heading("Truyện chưa đặt tên")],
    [`#/p/timeline?story=${id}`, "Truyện chưa đặt tên", heading("Timeline")],
    ["#/library?tab=wiki", "Thư viện", button(page, "+ Tạo hồ sơ")],
    ["#/settings", "Thư viện", heading("Cài đặt")],
    ["#/search", "Thư viện", heading("Tìm kiếm")],
  ];
  for (const [n, [hash, place, landmark]] of screens.entries()) {
    await go(page, hash);
    // Địa chỉ đổi trước khi màn đổi (tuyến `#/p/…` đầu tiên còn chờ nạp màn mẫu): chờ thứ chỉ màn mới có.
    await expect(landmark).toBeVisible();
    const opener = page.locator("main button:visible:enabled").first();
    await opener.focus();
    const from = await opener.elementHandle();
    await page.keyboard.press(KEY);
    await expect(field(page)).toBeFocused();
    await expect(scope(page)).toContainText(place);
    await page.keyboard.type(`Ý ${n}`);
    await page.keyboard.press("Control+Enter");
    await expect(box(page)).toBeHidden();
    await expect(toast(page)).toContainText("Đã ghi ý vào");
    await expect
      .poll(() => page.evaluate(() => location.hash))
      .toContain(hash.split("?")[0]);
    expect(await from.evaluate((el) => el === document.activeElement)).toBe(
      true,
    );
    const sent = await calls(page, "ideaCreate");
    expect(sent).toHaveLength(n + 1);
    expect(sent[n].scope_id === id).toBe(place !== "Thư viện");
  }
  // Trang Ý tưởng đang mở thì danh sách đọc lại.
  await go(page, "#/p/ideas");
  await expect(page.locator("[data-idea-id]")).toHaveCount(screens.length);
  await page.keyboard.press(KEY);
  await page.keyboard.type("Ý cuối");
  await page.keyboard.press("Control+Enter");
  await expect(page.locator("[data-idea-id]")).toHaveCount(screens.length + 1);
});

test("case 7: at the writing area the key stays with the caret box", async ({
  page,
}) => {
  await story(page);
  await button(page, "Chương mới").click();
  await expect(page.locator(".ProseMirror").first()).toBeFocused();
  await expect(async () => {
    await page.keyboard.press(KEY);
    await expect(page.locator("[data-quick-idea]")).toBeVisible({
      timeout: 500,
    });
  }).toPass();
  await expect(box(page)).toBeHidden();
});

test("case 8: ideas off or a read-only vault says why and opens nothing", async ({
  page,
}) => {
  await page.goto("/?ideas=off");
  await expect(button(page, "+ Tạo Truyện")).toBeVisible();
  await page.keyboard.press(KEY);
  await expect(toast(page)).toContainText("Ý tưởng đang tắt ở Thư viện");
  await expect(box(page)).toBeHidden();
  await button(page, "+ Tạo Truyện").click();
  await expect(
    page.getByRole("heading", { name: "Truyện chưa đặt tên", level: 1 }),
  ).toBeVisible();
  await page.keyboard.press(KEY);
  await expect(toast(page)).toContainText(
    "Ý tưởng đang tắt ở Truyện chưa đặt tên",
  );
  await expect(box(page)).toBeHidden();
  await page.goto("/?vault=read-only#/p/wiki");
  await expect(page.locator("main")).toBeVisible();
  await expect(async () => {
    await page.keyboard.press(KEY);
    await expect(toast(page)).toContainText("Kho đang mở chỉ đọc", {
      timeout: 500,
    });
  }).toPass();
  await expect(box(page)).toBeHidden();
});

test("case 8: with another dialog open the key does nothing", async ({
  page,
}) => {
  await ideas(page);
  // Trống lần đầu thì chưa có ⋯, nên ghi một ý trước.
  await button(page, "Ghi ý").click();
  await field(page).fill("Một ý");
  await button(box(page), "Ghi ý").click();
  await expect(box(page)).toBeHidden();
  await button(page, "Thêm lệnh của Ý tưởng").click();
  await page.getByRole("menuitem", { name: "Quản lý tag" }).click();
  await expect(page.getByRole("dialog")).toBeVisible();
  await page.keyboard.press(KEY);
  await page.waitForTimeout(200);
  await expect(page.locator("dialog[open]")).toHaveCount(1);
  await expect(box(page)).toBeHidden();
  await expect(toast(page)).toHaveCount(0);
});

// Focus của mọi hộp có ô nhập đi qua `ModalFocus`: thử trên một hộp dựng tay cho từng loại trường đứng đầu.
for (const [name, body, wanted] of [
  ["text field", "<button>Khác</button><input id=a value=cũ>", "a"],
  [
    "dropdown before text",
    "<button id=a aria-haspopup=listbox>L</button><input>",
    "a",
  ],
  [
    "button group",
    "<div role=radiogroup><input type=radio name=g><input id=a type=radio name=g checked></div><input>",
    "a",
  ],
  ["checkbox only", "<input id=a type=checkbox>", "a"],
  ["buttons only", "<button>Khác</button>", "x"],
])
  test(`case 9: a dialog led by a ${name}`, async ({ page }) => {
    await page.goto("/");
    await expect(button(page, "+ Tạo Truyện")).toBeVisible();
    const focused = await page.evaluate(async (html) => {
      const { ModalFocus } = await import("/src/lib/ui/overlay/modal.ts");
      const node = document.createElement("dialog");
      node.innerHTML = `<button id=x>×</button>${html}`;
      document.body.append(node);
      new ModalFocus().sync(node, true);
      const { id, value, selectionStart } = document.activeElement;
      return {
        id,
        atEnd:
          !value || selectionStart === null || selectionStart === value.length,
      };
    }, body);
    expect(focused).toEqual({ id: wanted, atEnd: true });
  });

test("case 9: naming a tag starts in the name", async ({ page }) => {
  await ideas(page);
  await openBox(page);
  await field(page).fill(LINE);
  await button(box(page), "Ghi ý").click();
  await expect(detail(page)).toBeEditable();
  await button(page, "Thêm tag…").click();
  await page.getByRole("menuitem", { name: "Tạo tag mới…" }).click();
  await page.keyboard.type("manh mối");
  await expect(
    page.getByRole("dialog").getByRole("textbox").first(),
  ).toHaveValue("manh mối");
});
