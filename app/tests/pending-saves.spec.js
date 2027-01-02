// nhóm: workspace, ideas
// Đóng cửa sổ, đổi màn khi còn chữ chưa lưu ở màn ngoài Soạn thảo (phiếu P-E60, Bảng ca). Ca 5, 8, 12, 13 ở mức cổng
// nằm trong `writing-session.test.js`; ca 7 là các ca đóng cửa sổ sẵn có của `story-progress.spec.js`.
import { expect, test } from "@playwright/test";

const LINE = "Hạnh giấu lá thư trong mái chèo";
const DROP = "Đóng và bỏ phần chưa lưu";
const button = (root, name) => root.getByRole("button", { name, exact: true });
const body = (page) =>
  page.locator("[data-idea-detail]").getByLabel("Nội dung");
const capture = (page) => page.getByRole("dialog", { name: "Ghi ý" });
const question = (page) =>
  page.getByRole("dialog", { name: "Đóng khi chưa lưu?" });
// Hộp của Soạn thảo có tiêu đề riêng (P-F28).
const studioQuestion = (page) =>
  page.getByRole("dialog", { name: "Chưa lưu được phần đang viết" });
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
// Yêu cầu đóng như Alt+F4, không chờ kết quả: `closes()` đọc lại từng lượt.
const close = (page) =>
  page.evaluate(() => {
    const results = (window.closeResults ??= []);
    const at = results.push("waiting") - 1;
    void window.lilikanSample.requestClose().then((ok) => (results[at] = ok));
  });
const closes = (page) => page.evaluate(() => window.closeResults);
const busy = { command: "ideaUpdate", code: "db.busy" };

async function start(page) {
  await page.addInitScript(() => {
    window.lilikanSample = { faults: [], held: [], calls: [] };
  });
  await page.goto("/#/p/ideas");
}
async function openIdea(page) {
  await start(page);
  await button(page, "Ghi ý").first().click();
  await capture(page).getByLabel("Nội dung").fill(LINE);
  await button(capture(page), "Ghi ý").click();
  await expect(body(page)).toHaveValue(LINE);
  await expect(body(page)).toBeEditable();
}
async function reopened(page, text) {
  await page.reload();
  await button(page, "Mở ý").first().click();
  await expect(body(page)).toHaveValue(text);
}
// Ghép chữ thật qua CDP: sự kiện giả không kết thúc khi ô mất focus.
async function compose(page, text) {
  const cdp = await page.context().newCDPSession(page);
  await cdp.send("Input.imeSetComposition", {
    text,
    selectionStart: text.length,
    selectionEnd: text.length,
  });
}

test("P-E60 case 1: closing right after typing keeps the last sentence", async ({
  page,
}) => {
  await openIdea(page);
  await body(page).fill(LINE + ". Thư gửi cho mẹ.");
  await close(page);
  await expect.poll(() => closes(page)).toEqual([true]);
  expect(await calls(page, "ideaUpdate")).toHaveLength(1);
  await reopened(page, LINE + ". Thư gửi cho mẹ.");
});

test("P-E60 case 2, 9, 12: a busy vault keeps the window, the next close asks once", async ({
  page,
}) => {
  await openIdea(page);
  await fault(page, busy, busy);
  await body(page).fill("Chữ chưa lưu");
  await close(page);
  await expect.poll(() => closes(page)).toEqual([false]);
  // Một lượt gửi cho một lần đóng, dù bỏ focus cũng tự gửi.
  expect(await calls(page, "ideaUpdate")).toHaveLength(1);
  await expect(question(page)).toBeHidden();
  await expect(
    button(page.locator("[data-idea-detail]"), "Thử lại"),
  ).toBeVisible();
  await expect(body(page)).toHaveValue("Chữ chưa lưu");
  await expect(body(page)).toBeFocused();

  await close(page);
  await expect(question(page)).toBeVisible();
  await expect(question(page).locator(":focus")).toHaveCount(1);
  expect(await calls(page, "ideaUpdate")).toHaveLength(2);
  // Bấm đóng khi hộp đang mở: vẫn một hộp, không gửi thêm.
  await close(page);
  await expect.poll(() => closes(page)).toEqual([false, false, false]);
  await expect(question(page)).toHaveCount(1);
  expect(await calls(page, "ideaUpdate")).toHaveLength(2);

  await button(question(page), "Ở lại").click();
  await expect(question(page)).toBeHidden();
  await expect(body(page)).toHaveValue("Chữ chưa lưu");
  await expect(body(page)).toBeFocused();
  // Ở lại rồi thì điều hướng mở lại, và lần đóng sau lưu được.
  await close(page);
  await expect.poll(async () => (await closes(page)).at(-1)).toBe(true);
  await reopened(page, "Chữ chưa lưu");
});

test("P-F20 row 7: after a retry has saved, the next failed close stays again before asking", async ({
  page,
}) => {
  await openIdea(page);
  await fault(page, busy);
  await body(page).fill("Chữ lần một");
  await close(page);
  await expect.poll(() => closes(page)).toEqual([false]);
  await button(page.locator("[data-idea-detail]"), "Thử lại").click();
  await expect.poll(() => calls(page, "ideaUpdate")).toHaveLength(2);
  await expect(
    button(page.locator("[data-idea-detail]"), "Thử lại"),
  ).toHaveCount(0);

  await fault(page, busy, busy);
  await body(page).fill("Chữ lần hai");
  await close(page);
  await expect.poll(() => closes(page)).toEqual([false, false]);
  await expect(question(page)).toBeHidden();
  await expect(body(page)).toHaveValue("Chữ lần hai");
  await close(page);
  await expect(question(page)).toBeVisible();
});

test("P-E60 case 9: dropping the unsaved words finishes the close without another save", async ({
  page,
}) => {
  await openIdea(page);
  await fault(page, busy, busy);
  await body(page).fill("Chữ bỏ đi");
  await close(page);
  await expect.poll(() => closes(page)).toEqual([false]);
  await close(page);
  await button(question(page), DROP).click();
  await expect(question(page)).toBeHidden();
  await expect
    .poll(() =>
      page.evaluate(() =>
        import("/src/lib/workspace/writing-session.ts").then((m) =>
          m.isWindowClosing(),
        ),
      ),
    )
    .toBe(true);
  expect(await calls(page, "ideaUpdate")).toHaveLength(2);
});

test("P-E60 case 2: an error shown before closing is retried exactly once", async ({
  page,
}) => {
  await openIdea(page);
  await fault(page, busy);
  await body(page).fill("Lỗi từ trước");
  await body(page).blur();
  await expect(
    button(page.locator("[data-idea-detail]"), "Thử lại"),
  ).toBeVisible();
  await body(page).focus();
  await close(page);
  await expect.poll(() => closes(page)).toEqual([true]);
  expect(await calls(page, "ideaUpdate")).toHaveLength(2);
  await reopened(page, "Lỗi từ trước");
});

test("P-E60 case 3: a conflict keeps the window and is not sent over", async ({
  page,
}) => {
  await openIdea(page);
  await fault(page, { command: "ideaUpdate", code: "conflict.stale" });
  await body(page).fill("Chữ xung đột");
  await close(page);
  await expect.poll(() => closes(page)).toEqual([false]);
  await expect(button(page, "Xem bản mới")).toBeVisible();
  await expect(body(page)).toHaveValue("Chữ xung đột");
  await close(page);
  await expect(question(page)).toBeVisible();
  expect(await calls(page, "ideaUpdate")).toHaveLength(1);
});

test("P-E60 case 4: words left in the capture dialog become an idea", async ({
  page,
}) => {
  await start(page);
  await button(page, "Ghi ý").first().click();
  await capture(page).getByLabel("Nội dung").fill("Ý chưa bấm lưu");
  await fault(page, { command: "ideaCreate", code: "db.busy" });
  await close(page);
  await expect.poll(() => closes(page)).toEqual([false]);
  await expect(capture(page).getByRole("alert")).toBeVisible();
  await expect(capture(page).getByLabel("Nội dung")).toHaveValue(
    "Ý chưa bấm lưu",
  );
  await expect(capture(page).getByLabel("Nội dung")).toBeFocused();
  await close(page);
  await expect.poll(() => closes(page)).toEqual([false, true]);
  await reopened(page, "Ý chưa bấm lưu");
  await expect(page.locator("[data-idea-id]")).toHaveCount(1);
});

test("P-E60 case 4: a capture already being sent is waited for, not sent again", async ({
  page,
}) => {
  await start(page);
  await button(page, "Ghi ý").first().click();
  await capture(page).getByLabel("Nội dung").fill("Ý đang gửi");
  await fault(page, { command: "ideaCreate", hold: true });
  await button(capture(page), "Ghi ý").click();
  await expect.poll(() => calls(page, "ideaCreate")).toHaveLength(1);
  await close(page);
  expect(await closes(page)).toEqual(["waiting"]);
  await page.evaluate(() => window.lilikanSample.held.shift()());
  await expect.poll(() => closes(page)).toEqual([true]);
  expect(await calls(page, "ideaCreate")).toHaveLength(1);
});

test("P-E60 case 6: leaving saves once, from the editor and from the capture dialog", async ({
  page,
}) => {
  await openIdea(page);
  await body(page).fill("Đổi màn");
  await page.evaluate(() => (location.hash = "#/library"));
  await expect(page.locator("[data-ideas-main]")).toHaveCount(0);
  expect(await calls(page, "ideaUpdate")).toHaveLength(1);
  await page.goBack();
  await button(page, "Mở ý").first().click();
  await expect(body(page)).toHaveValue("Đổi màn");

  await button(page, "Ghi ý").first().click();
  await capture(page).getByLabel("Nội dung").fill("Ý lúc đổi màn");
  await fault(page, { command: "ideaCreate", code: "db.busy" });
  await button(capture(page), "Ghi ý").click();
  await expect(capture(page).getByRole("alert")).toBeVisible();
  // Đổi màn thì chữ ở hộp giữ lại như Esc, không tự thành ý (P-F11, ca 5c).
  await page.evaluate(() => (location.hash = "#/library"));
  await expect(page.locator("[data-ideas-main]")).toHaveCount(0);
  expect(await calls(page, "ideaCreate")).toHaveLength(2);
  await page.goBack();
  await button(page, "Ghi ý").first().click();
  await expect(capture(page).getByLabel("Nội dung")).toHaveValue(
    "Ý lúc đổi màn",
  );
  await button(capture(page), "Thử lại").click();
  await expect(body(page)).toHaveValue("Ý lúc đổi màn");
  const [, failed, sent] = await calls(page, "ideaCreate");
  expect(sent.body).toBe("Ý lúc đổi màn");
  expect(sent.op_id).toBe(failed.op_id);
});

test("P-E60 case 11: closing commits the word being composed", async ({
  page,
}) => {
  await openIdea(page);
  await body(page).fill("");
  await compose(page, "Mái chèo");
  await close(page);
  await expect.poll(() => closes(page)).toEqual([true]);
  await page.reload();
  await button(page, "Ghi ý").first().click();
  await capture(page).getByLabel("Nội dung").focus();
  await compose(page, "Lá thư");
  await close(page);
  await expect.poll(() => closes(page)).toEqual([true]);
  await page.reload();
  const rows = page.locator("[data-idea-id]");
  await expect(rows).toHaveCount(2);
  await expect(rows.filter({ hasText: "Mái chèo" })).toHaveCount(1);
  await expect(rows.filter({ hasText: "Lá thư" })).toHaveCount(1);
});

test("P-E60 case 14: a save with no answer stops waiting, then asks", async ({
  page,
}) => {
  const { PARAMS } = await import("../src/lib/types/gen/params.ts");
  const deadline = PARAMS.luu.cho_ket_qua_toi_da;
  await page.clock.install();
  await openIdea(page);
  await fault(
    page,
    { command: "ideaUpdate", hold: true },
    { command: "ideaUpdate", hold: true },
  );
  await body(page).fill("Không ai trả lời");
  await close(page);
  await expect.poll(() => calls(page, "ideaUpdate")).toHaveLength(1);
  await page.clock.fastForward(deadline);
  await expect.poll(() => closes(page)).toEqual([false]);
  await expect(page.locator("[data-idea-detail]")).toContainText(
    "mất quá nhiều thời gian",
  );
  await close(page);
  await expect.poll(() => calls(page, "ideaUpdate")).toHaveLength(2);
  await page.clock.fastForward(deadline);
  await expect(question(page)).toBeVisible();
  await expect(body(page)).toHaveValue("Không ai trả lời");
  const [first, again] = await calls(page, "ideaUpdate");
  expect(again).toEqual(first);
});

test("P-E60 case 10: another screen refusing keeps the text and unlocks the editor", async ({
  page,
}) => {
  await page.addInitScript(() => {
    window.lilikanSample = { faults: [], held: [], calls: [] };
  });
  await page.goto("/");
  await button(page, "+ Tạo Truyện").click();
  await button(page, "Chương mới").click();
  const paper = page.locator(".ProseMirror");
  await expect(paper).toBeFocused();
  // Màn khác chưa có trong Soạn thảo hôm nay: đăng ký thẳng một hàm, kết quả do bộ thử đặt.
  await page.evaluate(async () => {
    const gate = await import("/src/lib/workspace/pending-saves.ts");
    window.outcome = "done";
    gate.registerPendingSave(() => Promise.resolve(window.outcome));
  });
  const full = { command: "edDocSave", code: "io.disk_full" };
  await fault(page, full, full, full, full);
  await page.keyboard.type("Đò đêm");
  await close(page);
  await expect.poll(() => closes(page)).toEqual([false]);
  await close(page);
  await expect(studioQuestion(page)).toBeVisible();
  await page.evaluate(() => (window.outcome = "blocked"));
  await button(studioQuestion(page), DROP).click();
  await expect(paper).toHaveAttribute("contenteditable", "true");
  await expect(paper).toContainText("Đò đêm");
  await paper.click();
  await page.keyboard.press("End");
  await page.keyboard.type(" qua sông");
  await expect(paper).toContainText("Đò đêm qua sông");

  // Màn khác cần hỏi: hộp chung mở sau hộp của Soạn thảo; ở lại thì vùng viết cũng mở lại.
  await page.evaluate(() => (window.outcome = "done"));
  await fault(page, full, full, full, full);
  await close(page);
  await expect(button(studioQuestion(page), "Tiếp tục viết")).toBeVisible();
  await page.evaluate(() => (window.outcome = "ask"));
  await button(studioQuestion(page), DROP).click();
  await button(question(page), "Ở lại").click();
  await expect(paper).toHaveAttribute("contenteditable", "true");
  await expect(paper).toContainText("Đò đêm qua sông");
});

// Nghiệm thu P-F28 hàng 2.
test("P-F28 row 2: the shared close question also stays by default", async ({
  page,
}) => {
  await openIdea(page);
  await fault(page, busy, busy, busy);
  await body(page).fill("Chữ chưa lưu");
  await close(page);
  await expect.poll(() => closes(page)).toEqual([false]);
  await close(page);
  const dialog = question(page);
  await expect(dialog).toBeVisible();
  await expect(dialog.locator("footer button")).toHaveText([DROP, "Ở lại"]);
  const stay = button(dialog, "Ở lại");
  await expect(stay).toBeFocused();
  const [danger, expected] = await dialog.evaluate((el) => {
    const probe = el.appendChild(document.createElement("i"));
    probe.style.backgroundColor = "var(--color-error)";
    const colors = [el.querySelector("footer button"), probe].map(
      (node) => getComputedStyle(node).backgroundColor,
    );
    probe.remove();
    return colors;
  });
  expect(danger).toBe(expected);
  await page.evaluate(() => document.activeElement.blur());
  await close(page);
  await expect(stay).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(dialog).toBeHidden();
  await expect(body(page)).toHaveValue("Chữ chưa lưu");
});
