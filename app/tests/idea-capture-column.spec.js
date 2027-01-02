// nhóm: idea-capture, ideas
import { expect, test } from "@playwright/test";

// Ghi ý nhanh và cột Ý tưởng cạnh bản văn (phiếu P-F45, Phần 2), trên bộ lệnh mẫu.

const LINE = "Ông Sáu còn giữ một lá thư nữa";
const STORY = "Truyện chưa đặt tên";
const button = (root, name) => root.getByRole("button", { name, exact: true });
const writing = (page) =>
  page.locator(
    '[data-frame]:not([inert]) .ProseMirror[contenteditable="true"]',
  );
const box = (page) => page.locator("[data-quick-idea]");
const field = (root) =>
  root.getByRole("textbox", { name: "Ghi ý nhanh", exact: true });
const panel = (page) => page.locator("[data-tool-body]");
const cards = (page) => panel(page).locator("[data-idea]");
const card = (page, text) => cards(page).filter({ hasText: text });
const toast = (page) => page.locator("[data-toast]");
const saved = (page) => page.locator("[data-status-save]");
const scope = (page) =>
  panel(page).getByRole("combobox", { name: "Phạm vi", exact: true });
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

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.addInitScript(() => {
    window.lilikanSample = { faults: [], held: [], calls: [] };
  });
});

async function openChapter(page) {
  await page.goto("/");
  await button(page, "+ Tạo Truyện").click();
  await addChapter(page, "Chữ đầu.");
}
async function addChapter(page, text) {
  await button(page, "Chương mới").click();
  await expect(writing(page)).toBeFocused();
  await page.keyboard.type(text);
  await expect(saved(page)).toContainText("Đã lưu trên máy");
}
async function openDraft(page, text) {
  await page.goto("/");
  await page.keyboard.press("Control+n");
  await expect(writing(page)).toBeFocused();
  await page.keyboard.type(text);
  await expect(saved(page)).toContainText("Đã lưu trên máy");
}
async function openBox(page) {
  await expect(async () => {
    await page.keyboard.press("Control+Shift+I");
    await expect(field(box(page))).toBeFocused({ timeout: 500 });
  }).toPass();
}
const openPanel = (page) =>
  page.locator('[data-tool-button="idea-panel"]').click();
async function jot(page, text, attached = true) {
  const link = panel(page).getByRole("checkbox");
  await expect(link).toBeEnabled();
  await link.setChecked(attached);
  const before = (await calls(page, "ideaCreate")).length;
  await field(panel(page)).fill(text);
  await page.keyboard.press("Enter");
  await expect
    .poll(async () => (await calls(page, "ideaCreate")).length)
    .toBe(before + 1);
  await expect(field(panel(page))).toHaveValue("");
}
async function menu(page, text, item) {
  await card(page, text)
    .getByRole("button", { name: /^Lệnh của ý/ })
    .click();
  await page.getByRole("menuitem", { name: item, exact: true }).click();
}
async function choose(page, name) {
  await scope(page).click();
  await page.getByRole("option", { name }).click();
}

test("row 10: Tab walks the box, then goes back to the page with the text kept", async ({
  page,
}) => {
  await openChapter(page);
  for (const keys of [["Tab", "Tab"], ["Shift+Tab"]]) {
    await openBox(page);
    await field(box(page)).fill("gõ dở");
    for (const key of keys) {
      await expect(box(page)).toBeVisible();
      await page.keyboard.press(key);
    }
    await expect(box(page)).toBeHidden();
    await expect(writing(page)).toBeFocused();
    await page.keyboard.type("!");
  }
  await expect(writing(page)).toHaveText("Chữ đầu.!!");
  await openBox(page);
  await expect(field(box(page))).toHaveValue("gõ dở");
});

test("row 11: an attached idea offers another place, with nothing chosen", async ({
  page,
}) => {
  await openChapter(page);
  await openPanel(page);
  await jot(page, LINE);
  await menu(page, LINE, "Gắn nơi dùng…");
  const dialog = page.getByRole("dialog", { name: "Gắn nơi dùng" });
  await expect(dialog.getByRole("option").first()).toBeVisible();
  await expect(dialog.getByRole("option", { selected: true })).toHaveCount(0);
  await expect(dialog.getByRole("textbox")).toBeFocused();
  await page.keyboard.press("Escape");
  await jot(page, "Ý tự do", false);
  await choose(page, "Trong Truyện này");
  await menu(page, "Ý tự do", "Gắn vào Chương…");
  // Đích chọn sẵn: con trỏ ở dòng đó, Enter là nút chính.
  await expect(dialog.getByRole("option", { selected: true })).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(dialog).toBeHidden();
  expect(await calls(page, "ideaUseAttach")).toHaveLength(2);
});

test("row 12, 17: after a caret idea the notice opens it in the column", async ({
  page,
}) => {
  await openChapter(page);
  await openBox(page);
  await page.keyboard.type(LINE);
  await page.keyboard.press("Enter");
  await expect(toast(page)).toContainText(`Đã ghi ý vào ${STORY}.`);
  await expect(writing(page)).toBeFocused();
  await page.keyboard.type(" Chữ sau.");
  await expect(writing(page)).toHaveText("Chữ đầu. Chữ sau.");
  await button(toast(page), "Xem ý vừa ghi").click();
  const reader = panel(page).locator("[data-idea-reader]");
  await expect(reader).toContainText(LINE);
  await expect(button(reader, "Quay lại")).toBeFocused();
  await button(reader, "Quay lại").click();
  await expect(button(cards(page), `Đọc ý «${LINE}»`)).toBeFocused();
});

test("row 13: retrying a failed read keeps focus in the column", async ({
  page,
}) => {
  await openChapter(page);
  await fault(page, {
    command: "ideaList",
    match: { limit: 24 },
    code: "db.busy",
  });
  await openPanel(page);
  await button(panel(page).getByRole("alert"), "Thử lại").click();
  await expect(field(panel(page))).toBeFocused();
  const empty = panel(page).getByText("Chưa có ý gắn với Chương này.");
  await expect(empty).toBeVisible();
  const same = await empty.evaluate((node) => {
    const frame = node.closest("div");
    const probe = document.createElement("i");
    probe.style.color = "var(--color-control-line)";
    frame.append(probe);
    const wanted = getComputedStyle(probe).color;
    probe.remove();
    return getComputedStyle(frame).borderTopColor === wanted;
  });
  expect(same).toBe(true);
});

test("row 14: the notice names the chapter that was attached, not the open one", async ({
  page,
}) => {
  await openChapter(page);
  await openBox(page);
  await fault(page, { command: "ideaUseAttach", code: "db.busy" });
  await page.keyboard.type(LINE);
  await page.keyboard.press("Enter");
  await expect(button(box(page), "Thử lại")).toBeVisible();
  await writing(page).click();
  await page.locator("a.back").click();
  await addChapter(page, "Chương hai.");
  await openBox(page);
  await button(box(page), "Thử lại").click();
  await expect(toast(page)).toContainText("Đã gắn vào Chương 1.");
});

test("row 15: one refused attach does not hold back the others; Esc drops what is left", async ({
  page,
}) => {
  await openChapter(page);
  await openPanel(page);
  const busy = { command: "ideaUseAttach", code: "db.busy" };
  await fault(page, busy, busy, busy);
  await jot(page, "Ý một");
  // Lượt hai gửi lại cả phần gắn của ý một: cả hai cùng bị từ chối.
  await jot(page, "Ý hai");
  await expect
    .poll(async () => (await calls(page, "ideaUseAttach")).length)
    .toBe(3);
  await fault(page, { command: "ideaUseAttach", code: "notfound.object" });
  await button(panel(page), "Thử lại").click();
  await expect(cards(page)).toHaveCount(1);
  await expect(cards(page)).toContainText("Ý hai");
  await expect(button(panel(page), "Thử lại")).toBeVisible();
  await field(panel(page)).press("Escape");
  await expect(button(panel(page), "Thử lại")).toHaveCount(0);

  await fault(page, busy);
  await jot(page, "Ý ba");
  await button(panel(page), "Thử lại").focus();
  await page.keyboard.press("Escape");
  await expect(button(panel(page), "Thử lại")).toHaveCount(0);
  await expect(field(panel(page))).toBeFocused();
});

test("row 17: a card shows a few lines; opening it reads the whole idea and comes back", async ({
  page,
}) => {
  await openChapter(page);
  await openPanel(page);
  for (let i = 0; i < 14; i += 1)
    await jot(page, `Ý ${i}\nDòng hai của ý ${i}`);
  const long = `Lá thư\n${"Sóng vỗ vào mạn thuyền. ".repeat(40).trim()}\nHết.`;
  await jot(page, long);
  const open = button(card(page, "Lá thư"), "Đọc ý «Lá thư»");
  const body = open.locator(".rest");
  const lines = await body.evaluate(
    (node) => node.clientHeight / parseFloat(getComputedStyle(node).lineHeight),
  );
  expect(Math.round(lines)).toBe(3);
  await expect(card(page, "Ý 3").locator(".rest")).toHaveText(
    "Dòng hai của ý 3",
  );

  const last = button(card(page, "Ý 0"), "Đọc ý «Ý 0»");
  await last.scrollIntoViewIfNeeded();
  const before = await last.boundingBox();
  await last.click();
  const reader = panel(page).locator("[data-idea-reader]");
  await expect(reader).toContainText("Dòng hai của ý 0");
  await button(reader, "Quay lại").click();
  await expect(last).toBeFocused();
  expect(Math.abs((await last.boundingBox()).y - before.y)).toBeLessThan(2);

  await open.click();
  await expect(reader.locator("p")).toHaveText(long.slice("Lá thư\n".length), {
    useInnerText: true,
  });
  await expect(page.locator("[data-frame]").first()).toBeVisible();
});

test("row 17: «Đã dùng ở Chương này» attaches or changes the use, and undoes exactly that", async ({
  page,
}) => {
  await openChapter(page);
  await openPanel(page);
  await jot(page, "Ý có gắn");
  await jot(page, "Ý tự do", false);
  await choose(page, "Trong Truyện này");
  const USED = "Đã dùng ở Chương này";
  await menu(page, "Ý có gắn", USED);
  await expect(toast(page)).toContainText("Đã ghi là đã dùng ở Chương 1.");
  await expect(card(page, "Ý có gắn")).toContainText("Đã dùng");
  await button(toast(page), "Hoàn tác").click();
  await expect(card(page, "Ý có gắn")).toContainText("Tham khảo");

  await menu(page, "Ý tự do", USED);
  await expect(card(page, "Ý tự do")).toContainText("Đã dùng");
  await button(toast(page), "Hoàn tác").click();
  await expect(card(page, "Ý tự do")).toContainText("Chưa gắn");

  await fault(page, { command: "ideaUseSet", code: "db.busy" });
  await menu(page, "Ý tự do", USED);
  await expect(toast(page)).toContainText("Đã gắn, chưa ghi là đã dùng.");
  await expect(card(page, "Ý tự do")).toContainText("Tham khảo");
  await button(toast(page), "Thử lại").click();
  await expect(card(page, "Ý tự do")).toContainText("Đã dùng");
});

test("row 17: in a loose draft the command names the draft, and undoes too", async ({
  page,
}) => {
  await openDraft(page, "Đêm trước khi đi");
  await openPanel(page);
  await jot(page, LINE);
  const USED = "Đã dùng ở bản thảo này";
  await menu(page, LINE, USED);
  await expect(toast(page)).toContainText(
    "Đã ghi là đã dùng ở Đêm trước khi đi.",
  );
  await expect(card(page, LINE)).toContainText("Đã dùng");
  await button(toast(page), "Hoàn tác").click();
  await expect(card(page, LINE)).toContainText("Tham khảo");
});

test("row 17: an open idea does not follow the author into another story", async ({
  page,
}) => {
  await openChapter(page);
  await openPanel(page);
  await jot(page, LINE);
  await button(cards(page), `Đọc ý «${LINE}»`).click();
  const reader = panel(page).locator("[data-idea-reader]");
  await expect(reader).toContainText(LINE);
  // Cùng Truyện thì ý đang đọc còn nguyên.
  await page.locator("a.back").click();
  await addChapter(page, "Chương hai.");
  await expect(reader).toContainText(LINE);

  await page.goto("/#/");
  await button(page, "+ Tạo Truyện").click();
  await addChapter(page, "Truyện khác.");
  await expect(panel(page)).toContainText("Chưa có ý gắn với Chương này.");
  await expect(reader).toHaveCount(0);
});

test("row 18: line breaks stay; Shift+Enter breaks, Enter saves, a composing Enter does neither", async ({
  page,
}) => {
  await openChapter(page);
  await openBox(page);
  const input = field(box(page));
  const one = (await input.boundingBox()).height;
  expect(one).toBe(32);
  await page.evaluate(() => {
    const data = new DataTransfer();
    data.setData("text/plain", "");
    document.execCommand("insertText", false, "Dòng một\nDòng hai");
  });
  await expect(input).toHaveValue("Dòng một\nDòng hai");
  await page.keyboard.press("Shift+Enter");
  await page.keyboard.type("Dòng ba");
  expect((await input.boundingBox()).height).toBeGreaterThan(one);
  await input.dispatchEvent("keydown", { key: "Enter", isComposing: true });
  expect(await calls(page, "ideaCreate")).toHaveLength(0);
  await page.keyboard.press("Enter");
  await expect(box(page)).toBeHidden();
  const [{ body }] = await calls(page, "ideaCreate");
  expect(body).toBe("Dòng một\nDòng hai\nDòng ba");
});

test("row 20: a read-only vault keeps the command, dimmed, and the key says why", async ({
  page,
}) => {
  const reason = "Kho đang mở chỉ đọc. Bạn vẫn xem được nhưng chưa sửa được.";
  await openChapter(page);
  const hash = await page.evaluate(() => location.hash);
  await page.goto(`/?vault=read-only${hash}`);
  await expect(page.locator(".ProseMirror").first()).toBeVisible();
  await button(page, "Lệnh của tài liệu").click();
  const item = page.getByRole("menuitem", { name: /^Ghi ý nhanh/ });
  await expect(item).toBeDisabled();
  await expect(item).toContainText(reason);
  await page.keyboard.press("Escape");
  await page.keyboard.press("Control+Shift+I");
  await expect(toast(page)).toContainText(reason);
  await expect(box(page)).toBeHidden();
  await page.goto(`/?vault=read-only&ideas=off${hash}`);
  await expect(page.locator(".ProseMirror").first()).toBeVisible();
  await button(page, "Lệnh của tài liệu").click();
  await expect(item).toHaveCount(0);
});

test("row 21: a slow save says so and keeps what was typed meanwhile", async ({
  page,
}) => {
  await openChapter(page);
  await openBox(page);
  await fault(page, { command: "ideaCreate", hold: true });
  await page.keyboard.type(LINE);
  await page.keyboard.press("Enter");
  await expect.poll(() => held(page)).toBe(1);
  const input = field(box(page));
  await expect(input).toHaveAttribute("aria-busy", "true");
  await expect(box(page)).toContainText("Đang ghi…");
  await expect(box(page)).not.toContainText("Enter lưu");
  await page.keyboard.type("Ý kế tiếp");
  await release(page);
  await expect(toast(page)).toContainText("Đã ghi ý vào");
  await expect(input).toHaveValue("Ý kế tiếp");
  await expect(input).toBeFocused();
  await expect(input).not.toHaveAttribute("aria-busy", "true");
  await page.keyboard.press("Enter");
  await expect(box(page)).toBeHidden();
  const bodies = (await calls(page, "ideaCreate")).map(({ body }) => body);
  expect(bodies).toEqual([LINE, "Ý kế tiếp"]);
});

test("row 21: a word corrected while saving goes into the idea, not back into the box", async ({
  page,
}) => {
  await openChapter(page);
  await openBox(page);
  const input = field(box(page));
  await fault(page, { command: "ideaCreate", hold: true });
  await input.fill("Ông Sau");
  await page.keyboard.press("Enter");
  await expect.poll(() => held(page)).toBe(1);
  // Như bộ gõ bỏ dấu sau: xóa lùi tới nguyên âm rồi gõ lại.
  await page.keyboard.press("Backspace");
  await page.keyboard.press("Backspace");
  await page.keyboard.type("áu");
  await release(page);
  await expect(box(page)).toBeHidden();
  const [created] = await calls(page, "ideaCreate");
  const [updated, ...more] = await calls(page, "ideaUpdate");
  expect(updated).toMatchObject({ idea_id: created.op_id, body: "Ông Sáu" });
  expect(more).toEqual([]);
});

test("row 21: a word still being composed is finished before the box takes the rest", async ({
  page,
}) => {
  await openChapter(page);
  await openBox(page);
  const input = field(box(page));
  await fault(page, { command: "ideaCreate", hold: true });
  await page.keyboard.type(LINE);
  await page.keyboard.press("Enter");
  await expect.poll(() => held(page)).toBe(1);
  const cdp = await page.context().newCDPSession(page);
  const compose = (text) =>
    cdp.send("Input.imeSetComposition", {
      text,
      selectionStart: text.length,
      selectionEnd: text.length,
    });
  await compose(" gio");
  await release(page);
  await page.waitForTimeout(200);
  await expect(input).toHaveValue(`${LINE} gio`);
  await compose(" gió");
  await cdp.send("Input.insertText", { text: " gió" });
  await expect(input).toHaveValue(" gió");
  expect(await calls(page, "ideaUpdate")).toEqual([]);
});

// Ý đã bấm Enter không bị ý kế tiếp thay, dù tác giả xóa hết hay gõ đè lên chữ còn thấy trong ô.
const NEXT = "Ông Hai bán đò trong đêm rằm";
async function startSlowSave(page, root, ...faults) {
  await fault(page, ...faults);
  await field(root).fill(LINE);
  await page.keyboard.press("Enter");
  await expect.poll(() => held(page)).toBe(1);
}
const slow = { command: "ideaCreate", hold: true };
const bodies = async (page, command) =>
  (await calls(page, command)).map(({ body }) => body);

for (const [how, keys] of [
  ["emptying the box", ["Control+a", "Delete"]],
  ["typing over it", ["Control+a"]],
])
  for (const where of ["box", "column"])
    test(`row 21: the next idea written by ${how} in the ${where} leaves the sent one alone`, async ({
      page,
    }) => {
      await openChapter(page);
      const root = where === "box" ? box(page) : panel(page);
      if (where === "box") await openBox(page);
      else {
        await openPanel(page);
        await expect(panel(page).getByRole("checkbox")).toBeEnabled();
      }
      await startSlowSave(page, root, slow);
      for (const key of keys) await page.keyboard.press(key);
      await page.keyboard.type(NEXT);
      await release(page);
      await expect(toast(page)).toContainText("Đã g");
      await expect(field(root)).toHaveValue(NEXT);
      await expect(field(root)).toBeFocused();
      await page.keyboard.press("Enter");
      await expect.poll(() => bodies(page, "ideaCreate")).toEqual([LINE, NEXT]);
      expect(await calls(page, "ideaUpdate")).toEqual([]);
    });

test("row 21: a word composed over the sent text belongs to the next idea", async ({
  page,
}) => {
  await openChapter(page);
  await openBox(page);
  await startSlowSave(page, box(page), slow);
  await page.keyboard.press("Control+a");
  const cdp = await page.context().newCDPSession(page);
  for (const text of ["O", "Ô", "Ôn", "Ông"])
    await cdp.send("Input.imeSetComposition", {
      text,
      selectionStart: text.length,
      selectionEnd: text.length,
    });
  await release(page);
  await page.waitForTimeout(200);
  await expect(field(box(page))).toHaveValue("Ông");
  await cdp.send("Input.insertText", { text: "Ông" });
  await expect(toast(page)).toContainText("Đã ghi ý vào");
  await expect(field(box(page))).toHaveValue("Ông");
  expect(await calls(page, "ideaUpdate")).toEqual([]);
});

test("row 21: emptying the box, or taking that back, keeps the sent idea as it was", async ({
  page,
}) => {
  await openChapter(page);
  for (const keys of [[], ["Control+z"]]) {
    await openBox(page);
    await startSlowSave(page, box(page), slow);
    for (const key of ["Control+a", "Delete", ...keys])
      await page.keyboard.press(key);
    await expect(field(box(page))).toHaveValue(keys.length ? LINE : "");
    await release(page);
    await expect(box(page)).toBeHidden();
  }
  expect(await bodies(page, "ideaCreate")).toEqual([LINE, LINE]);
  expect(await calls(page, "ideaUpdate")).toEqual([]);
});

for (const [kind, problem] of [
  ["refused", { code: "db.busy" }],
  ["without a reply", { code: "op.timeout", after: true }],
])
  test(`row 21: a save ${kind} puts the sent idea back before the next one`, async ({
    page,
  }) => {
    await openChapter(page);
    await openBox(page);
    await startSlowSave(page, box(page), { ...slow, ...problem });
    await page.keyboard.press("Control+a");
    await page.keyboard.type(NEXT);
    await release(page);
    const both = `${LINE}\n${NEXT}`;
    await expect(button(box(page), "Thử lại")).toBeVisible();
    await expect(field(box(page))).toHaveValue(both);
    await button(box(page), "Thử lại").click();
    await expect(box(page)).toBeHidden();
    const last = [
      ...(await bodies(page, "ideaCreate")),
      ...(await bodies(page, "ideaUpdate")),
    ].at(-1);
    expect(last).toBe(both);
  });

test("row 22: an unnamed draft is called what its tab is called, on one line", async ({
  page,
}) => {
  const first = "Đêm trước khi đi, bến vắng chỉ còn tiếng nước vỗ vào mạn đò";
  await openDraft(page, first);
  await openPanel(page);
  await expect(panel(page)).toContainText("Chưa có ý gắn với bản thảo này.");
  const label = panel(page)
    .locator("[data-capture-link]")
    .getByText(`Gắn vào ${first}`);
  await expect(label).toBeVisible();
  expect((await label.boundingBox()).height).toBeLessThan(24);
  await expect(label).toHaveCSS("text-overflow", "ellipsis");
  await writing(page).focus();
  await openBox(page);
  await expect(
    box(page).getByRole("checkbox", { name: `Gắn vào ${first}` }),
  ).toBeChecked();
});

test("row 23: a story without ideas says so and offers all of them", async ({
  page,
}) => {
  await openChapter(page);
  await openPanel(page);
  await button(panel(page), "Xem ý của cả Truyện").click();
  await expect(panel(page)).toContainText("Truyện này chưa có ý nào.");
  await button(panel(page), "Xem tất cả").click();
  await expect(scope(page)).toContainText("Tất cả");
  await expect(scope(page)).toBeFocused();
  await expect(panel(page)).toContainText("Chưa có ý tưởng nào.");
});

test("row 23: no loose ideas yet says so and offers all of them", async ({
  page,
}) => {
  await openDraft(page, "Đêm trước khi đi");
  await openPanel(page);
  await choose(page, "Độc lập");
  await expect(panel(page)).toContainText("Chưa có ý độc lập nào.");
  await button(panel(page), "Xem tất cả").click();
  await expect(scope(page)).toContainText("Tất cả");
  await expect(scope(page)).toBeFocused();
});
