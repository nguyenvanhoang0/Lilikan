// nhóm: structure, journey, wiki-browse, ui
// Hộp gửi lỗi không mất chữ, đóng hộp thì con trỏ về đúng chỗ (phiếu P-F95, Bảng ca), trên bộ lệnh mẫu.
import { readFileSync, readdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { expect, test } from "@playwright/test";
import { paperName } from "./support/paper-name.js";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

const STORY = "00000000-0000-0000-0000-000000000010";
const WORDS = "Đò ngang";
const KEEP = "Ở lại";
const DROP = "Bỏ phần chưa lưu";
const LEAVE = "Rời màn khi chưa lưu?";
const CLOSE = "Đóng khi chưa lưu?";
const QUICK_IDEA = "Control+Shift+I";
const DISK_FULL = "Ổ đích đã đầy";

const button = (root, name) => root.getByRole("button", { name, exact: true });
const box = (page) => page.getByRole("dialog");
const question = (page, name) => page.getByRole("dialog", { name });
const questions = (page) =>
  page.getByRole("dialog", { name: /khi chưa lưu\?$/ });
const ipc = (page) => sampleIpc((run, arg) => page.evaluate(run, arg));
const calls = async (page, name) =>
  (await ipc(page).calls())
    .filter(({ command }) => command === name)
    .map(({ req }) => req);
const held = (page) => expect.poll(() => ipc(page).held());
const hash = (page) => page.evaluate(() => location.hash);
const go = (page, to) =>
  page.evaluate((next) => {
    location.hash = next;
  }, to);
const close = (page) =>
  page.evaluate(() => {
    window.closing = window.lilikanSample.requestClose();
  });
const heading = (page, name) =>
  page.locator("main").getByRole("heading", { level: 1, name, exact: true });
const library = (page) => heading(page, "Thư viện");
const paper = (page) => page.locator(".ProseMirror").first();
const toast = (page) => page.locator("[data-toast]");
const versionRow = (page, no) =>
  page.locator("[data-tool-body] [data-version]").filter({
    has: page.locator("b", { hasText: new RegExp(`^v${no}( ·|$)`) }),
  });
const caretOf = (field) =>
  field.evaluate(({ selectionStart, selectionEnd }) => [
    selectionStart,
    selectionEnd,
  ]);
const setCaret = (field, start, end = start) =>
  field.evaluate(
    (node, range) => node.setSelectionRange(...range),
    [start, end],
  );

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.addInitScript(installSampleHook);
});

// Đi qua Thư viện trước để Lùi có chỗ về.
async function visit(page, to, query = "") {
  await page.goto(`/${query}#/library`);
  await expect(library(page)).toBeVisible();
  await go(page, to);
}
async function openChapter(page, text = "Một.") {
  await page.goto("/");
  await button(page, "+ Tạo Truyện").click();
  await button(page, "Chương mới").click();
  await expect(paper(page)).toBeFocused();
  await page.keyboard.type(text);
}
async function openVersions(page) {
  await openChapter(page);
  await page.locator('[data-tool-button="versions"]').click();
  await expect(versionRow(page, 1)).toBeVisible();
}
async function openCreateVersion(page) {
  await openVersions(page);
  await button(page, "Tạo phiên bản…").click();
  await box(page)
    .getByLabel(/^Tên cho v2/)
    .fill("Bản mưa");
  await box(page)
    .getByLabel(/^Tên cho v1/)
    .fill("Bản gửi chị Lam");
}
async function openMilestones(page) {
  await visit(page, `#/p/journey?story=${STORY}`);
  await page.getByRole("tab", { name: "Cột mốc" }).click();
  await button(page, "Tạo cột mốc…").click();
}
async function openProfile(page) {
  await visit(page, "#/p/wiki-new");
  await page.getByRole("textbox", { name: "Tên hồ sơ" }).fill("Ông Bảy");
  await page.keyboard.press("Enter");
  await expect(heading(page, "Ông Bảy")).toBeVisible();
}
async function profileCommand(page, name) {
  await button(page, "Lệnh của hồ sơ").click();
  await page.getByRole("menuitem", { name, exact: true }).click();
}
async function editProfile(page) {
  await openProfile(page);
  await go(page, (await hash(page)).replace("wiki-profile", "wiki-edit"));
  await button(page, "Mục Wiki").click();
  await page.getByRole("menuitem", { name: "Thêm hoặc bỏ mục…" }).click();
  await box(page).getByRole("checkbox", { name: "Tổng quan" }).check();
  await button(box(page), "Xong").click();
  await button(page, "Thêm nội dung cho Tổng quan").click();
}

// ---------- ca 1: ghi lỗi thì hộp ở lại ----------

test("case 1: a version that cannot be written keeps its box, both names and a way to retry", async ({
  page,
}) => {
  await openCreateVersion(page);
  await ipc(page).fail("verCreate", 1, "io.disk_full");
  await button(box(page), "Tạo phiên bản").click();
  await expect(box(page).getByRole("alert")).toContainText(DISK_FULL);
  await expect(box(page).getByLabel(/^Tên cho v2/)).toHaveValue("Bản mưa");
  await expect(box(page).getByLabel(/^Tên cho v1/)).toHaveValue(
    "Bản gửi chị Lam",
  );
  // Lỗi chỉ hiện một lần, không có bản thứ hai ở phía sau hộp.
  await expect(
    page.getByRole("alert", { includeHidden: true }).filter({
      hasText: DISK_FULL,
    }),
  ).toHaveCount(1);
  await expect(button(box(page), "Thử lại")).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(box(page)).toHaveCount(0);
  await expect(versionRow(page, 2).locator("b")).toHaveText("v2 · Bản mưa");
  await expect(versionRow(page, 1).locator("b")).toHaveText(
    "v1 · Bản gửi chị Lam",
  );
  await expect(toast(page)).toContainText("v2");
});

test("case 1: a version being written keeps its box busy, Esc does not close it, then typing goes on in the text", async ({
  page,
}) => {
  await openCreateVersion(page);
  await ipc(page).hold("verCreate", 1);
  await button(box(page), "Tạo phiên bản").click();
  await held(page).toHaveLength(1);
  await expect(button(box(page), "Tạo phiên bản")).toHaveAttribute(
    "aria-busy",
    "true",
  );
  await page.keyboard.press("Escape");
  await page.keyboard.press("Escape");
  await expect(box(page)).toBeVisible();
  await ipc(page).release("verCreate", 1);
  await expect(box(page)).toHaveCount(0);
  await expect(paper(page)).toBeFocused();
  await page.keyboard.type(" Hai.");
  await expect(paper(page)).toHaveText("Một. Hai.");
  expect(await calls(page, "verCreate")).toHaveLength(1);
});

test("case 1b: a version with a lost answer is sent again as the same one", async ({
  page,
}) => {
  await openCreateVersion(page);
  // Đã ghi mà mất phản hồi, và lượt đọc danh sách để đối chiếu ngay sau đó cũng lỗi.
  await ipc(page).fail("verCreate", 1, "op.timeout", {
    hold: true,
    after: true,
  });
  await button(box(page), "Tạo phiên bản").click();
  await held(page).toHaveLength(1);
  await ipc(page).fail("verList", undefined, "db.busy");
  await ipc(page).release("verCreate", 1);
  await expect(button(box(page), "Thử lại")).toBeFocused();
  // Chưa biết lượt trước đã vào kho chưa: tên chưa đổi được.
  await expect(box(page).getByLabel(/^Tên cho v2/)).toBeDisabled();
  await button(box(page), "Thử lại").click();
  await expect(box(page)).toHaveCount(0);
  const sent = await calls(page, "verCreate");
  expect(new Set(sent.map(({ op_id }) => op_id)).size).toBe(1);
  await expect(versionRow(page, 2)).toBeVisible();
  await expect(versionRow(page, 3)).toHaveCount(0);
});

test("case 1d: a kept name that fails after the version is made goes on in its row", async ({
  page,
}) => {
  await openCreateVersion(page);
  await ipc(page).fail("verRename", 1, "db.busy");
  await button(box(page), "Tạo phiên bản").click();
  await expect(box(page)).toHaveCount(0);
  const field = page.locator("[data-tool-body]").getByRole("textbox", {
    name: /v1/,
  });
  await expect(field).toHaveValue("Bản gửi chị Lam");
  await expect(field).toBeFocused();
  await expect(page.getByText("Kho đang bận")).toHaveCount(1);
  await expect(button(page, "Thử lại")).toHaveCount(1);
  await field.press("Enter");
  await expect(field).toHaveCount(0);
  await expect(versionRow(page, 1).locator("b")).toHaveText(
    "v1 · Bản gửi chị Lam",
  );
  await expect(button(page, "Thử lại")).toHaveCount(0);
  expect(await calls(page, "verCreate")).toHaveLength(1);
  await expect(versionRow(page, 3)).toHaveCount(0);
  // Hoàn tác lượt tạo trả cả tên cũ của v1.
  await button(toast(page), "Hoàn tác").click();
  await expect(versionRow(page, 2)).toHaveCount(0);
  await expect(versionRow(page, 1).locator("b")).toHaveText("v1");
});

test("case 1b: words changed after a refusal go out as a new request", async ({
  page,
}) => {
  await openCreateVersion(page);
  await ipc(page).fail("verCreate", 1, "input.invalid");
  await button(box(page), "Tạo phiên bản").click();
  await expect(box(page).getByRole("alert")).toBeVisible();
  await box(page)
    .getByLabel(/^Tên cho v2/)
    .fill("Bản nắng");
  await button(box(page), "Thử lại").click();
  await expect(box(page)).toHaveCount(0);
  await expect(versionRow(page, 2).locator("b")).toHaveText("v2 · Bản nắng");
  const [first, second] = await calls(page, "verCreate");
  expect(second.op_id).not.toBe(first.op_id);
});

test("case 1c: a chapter that cannot be saved stops the version and says so in the box", async ({
  page,
}) => {
  await openCreateVersion(page);
  await button(box(page), "Quay lại").click();
  await paper(page).click();
  await page.keyboard.press("Control+End");
  await page.evaluate(() => {
    for (let left = 40; left > 0; left -= 1)
      window.lilikanSample.faults.push({
        command: "edDocSave",
        code: "db.busy",
      });
  });
  await page.keyboard.type(" Hai.");
  await button(page, "Tạo phiên bản…").click();
  const name = box(page).getByLabel(/^Tên cho v2/);
  await name.fill("Bản mưa");
  await button(box(page), "Tạo phiên bản").click();
  await expect(box(page).getByRole("alert")).toContainText(
    "Chương chưa lưu được nên chưa tạo phiên bản.",
  );
  await expect(name).toHaveValue("Bản mưa");
  expect(await calls(page, "verCreate")).toEqual([]);
  await page.evaluate(() => window.lilikanSample.faults.splice(0));
  await button(box(page), "Thử lại").click();
  await expect(box(page)).toHaveCount(0);
  await expect(versionRow(page, 2).locator("b")).toHaveText("v2 · Bản mưa");
  await expect(paper(page)).toHaveText("Một. Hai.");
});

test("case 1: a goal stays in its box while it is written and when it fails", async ({
  page,
}) => {
  await visit(page, `#/p/journey?story=${STORY}`);
  await button(page, "Mục tiêu viết…").click();
  const field = box(page).getByLabel("Số tiếng mỗi ngày");
  await field.fill("1.200");
  // Cùng một hộp từ đầu tới cuối, không đóng rồi mở lại.
  await box(page).evaluate((node) => (node.dataset.same = "yes"));
  const same = page.locator("dialog[data-same]");
  await ipc(page).hold("jourGoalCreate", 1);
  await button(box(page), "Lưu").click();
  await held(page).toHaveLength(1);
  await expect(same).toBeVisible();
  await expect(button(same, "Lưu")).toHaveAttribute("aria-busy", "true");
  await page.keyboard.press("Escape");
  await page.keyboard.press("Escape");
  await expect(same).toBeVisible();
  await ipc(page).fail("jourGoalCreate", 2, "db.busy");
  await ipc(page).release("jourGoalCreate", 1);
  await expect(same).toHaveCount(0);
  await expect(toast(page)).toContainText("1.200");

  // Bỏ mục tiêu bị lỗi: cũng ở lại hộp, gửi lại đúng lượt đó.
  await button(page, "Mục tiêu viết…").click();
  await box(page).evaluate((node) => (node.dataset.same = "yes"));
  await ipc(page).fail("jourGoalArchive", 1, "db.busy");
  await button(same, "Bỏ mục tiêu").click();
  await expect(same.getByText("Kho đang bận")).toBeVisible();
  await expect(button(same, "Thử lại")).toBeFocused();
  await button(same, "Thử lại").click();
  await expect(same).toHaveCount(0);
  const archived = await calls(page, "jourGoalArchive");
  expect(archived).toEqual([archived[0], archived[0]]);
});

test("case 1: a goal that fails keeps its number, and sends the same goal again", async ({
  page,
}) => {
  await visit(page, `#/p/journey?story=${STORY}`);
  await button(page, "Mục tiêu viết…").click();
  const field = box(page).getByLabel("Số tiếng mỗi ngày");
  await field.fill("1.200");
  await box(page).evaluate((node) => (node.dataset.same = "yes"));
  const same = page.locator("dialog[data-same]");
  await ipc(page).fail("jourGoalCreate", 1, "op.timeout", { after: true });
  await button(box(page), "Lưu").click();
  await expect(button(same, "Thử lại")).toBeFocused();
  await expect(field).toHaveValue("1.200");
  await button(same, "Thử lại").click();
  await expect(box(page)).toHaveCount(0);
  const sent = await calls(page, "jourGoalCreate");
  expect(sent).toEqual([sent[0], sent[0]]);
});

test("case 1: switching a goal to a week, and pausing it, fail inside the box", async ({
  page,
}) => {
  await visit(page, `#/p/journey?story=${STORY}`);
  const open = button(page, "Mục tiêu viết…");
  const mark = () => box(page).evaluate((node) => (node.dataset.same = "yes"));
  const same = page.locator("dialog[data-same]");
  await open.click();
  await button(box(page), "Lưu").click();
  await expect(box(page)).toHaveCount(0);

  // Mục tiêu cũ không bỏ được: mục tiêu mới được bỏ, hộp giữ lựa chọn và số.
  await open.click();
  await mark();
  await same.getByRole("radio", { name: "Tuần", exact: true }).check();
  const weekly = same.getByLabel("Số tiếng mỗi tuần");
  await weekly.fill("3.000");
  await ipc(page).fail("jourGoalArchive", 1, "db.integrity");
  await button(same, "Lưu").click();
  await expect(same.getByText("có chỗ không khớp")).toBeVisible();
  await expect(weekly).toHaveValue("3.000");
  await expect(weekly).toBeEnabled();
  await button(same, "Lưu").click();
  await expect(same).toHaveCount(0);
  await expect(toast(page)).toContainText("3.000 tiếng mỗi tuần");
  const sent = (await calls(page, "jourGoalCreate")).slice(1);
  expect(sent).toHaveLength(2);
  expect(sent[0].op_id).not.toBe(sent[1].op_id);

  await open.click();
  await mark();
  await ipc(page).fail("jourGoalPausedSet", 1, "db.busy");
  await button(same, "Tạm dừng").click();
  await expect(same.getByText("Kho đang bận")).toBeVisible();
  await button(same, "Thử lại").click();
  await expect(same).toHaveCount(0);
  const paused = await calls(page, "jourGoalPausedSet");
  expect(paused).toEqual([paused[0], paused[0]]);
});

test("case 1: a milestone that fails stays in its form, and its new name in its box", async ({
  page,
}) => {
  await openMilestones(page);
  const name = page.getByLabel("Tên cột mốc");
  await name.fill("Xong Quyển 1");
  await ipc(page).fail("jourMilestoneCreate", 1, "op.timeout", { after: true });
  await button(page, "Lưu cột mốc").click();
  await expect(
    page.getByRole("group", { name: "Tạo cột mốc" }).getByRole("alert"),
  ).toBeVisible();
  await expect(name).toHaveValue("Xong Quyển 1");
  await button(page, "Thử lại").click();
  await expect(name).toHaveCount(0);
  const made = await calls(page, "jourMilestoneCreate");
  expect(made).toEqual([made[0], made[0]]);

  await button(page, "Lệnh cho cột mốc Xong Quyển 1").click();
  await page.getByRole("menuitem", { name: "Đổi tên…" }).click();
  const next = box(page).getByRole("textbox", { name: "Tên", exact: true });
  await next.fill("Xong Quyển 2");
  await ipc(page).fail("jourMilestoneRename", 1, "op.timeout", { after: true });
  await button(box(page), "Lưu tên").click();
  await expect(box(page).getByRole("alert")).toBeVisible();
  await expect(page.getByRole("alert", { includeHidden: true })).toHaveCount(1);
  await expect(next).toHaveValue("Xong Quyển 2");
  await button(box(page), "Thử lại").click();
  await expect(box(page)).toHaveCount(0);
  const named = await calls(page, "jourMilestoneRename");
  expect(named).toEqual([named[0], named[0]]);
  await expect(button(page, "Lệnh cho cột mốc Xong Quyển 2")).toBeVisible();
});

// Ô của từng hộp, nút gửi và lệnh của nó.
const SENDING = {
  "a new version": async (page) => {
    await openCreateVersion(page);
    return {
      fields: [
        box(page).getByLabel(/^Tên cho v2/),
        box(page).getByLabel(/^Tên cho v1/),
      ],
      submit: button(box(page), "Tạo phiên bản"),
      command: "verCreate",
    };
  },
  "a goal": async (page) => {
    await visit(page, `#/p/journey?story=${STORY}`);
    await button(page, "Mục tiêu viết…").click();
    const field = box(page).getByLabel("Số tiếng mỗi ngày");
    await field.fill("1.200");
    return {
      fields: [field],
      submit: button(box(page), "Lưu"),
      command: "jourGoalCreate",
    };
  },
  "a new milestone": async (page) => {
    await openMilestones(page);
    const field = page.getByLabel("Tên cột mốc");
    await field.fill("Xong Quyển 1");
    return {
      fields: [field],
      submit: button(page, "Lưu cột mốc"),
      command: "jourMilestoneCreate",
    };
  },
  "the new name of a milestone": async (page) => {
    await openMilestones(page);
    await page.getByLabel("Tên cột mốc").fill("Xong Quyển 1");
    await button(page, "Lưu cột mốc").click();
    await button(page, "Lệnh cho cột mốc Xong Quyển 1").click();
    await page.getByRole("menuitem", { name: "Đổi tên…" }).click();
    const field = box(page).getByRole("textbox", { name: "Tên", exact: true });
    await field.fill("Xong Quyển 2");
    return {
      fields: [field],
      submit: button(box(page), "Lưu tên"),
      command: "jourMilestoneRename",
    };
  },
};

for (const [name, open] of Object.entries(SENDING))
  test(`case 1: ${name} takes no more words while it is written, and takes them again after a refusal`, async ({
    page,
  }) => {
    const { fields, submit, command } = await open(page);
    await ipc(page).fail(command, 1, "input.invalid", { hold: true });
    const shown = await Promise.all(fields.map((field) => field.inputValue()));
    await fields[0].press("Enter");
    await held(page).toHaveLength(1);
    // Con trỏ vẫn ở ô vừa gõ; phím gõ lúc này không được hiện ra rồi mất.
    await expect(fields[0]).toBeFocused();
    for (const [at, field] of fields.entries()) {
      await field.press("End");
      await page.keyboard.type("9");
      await expect(field).toHaveValue(shown[at]);
    }
    await ipc(page).release(command, 1);
    await expect(submit.or(button(page, "Thử lại"))).toBeEnabled();
    for (const field of fields) {
      await expect(field).toBeEditable();
      await field.press("End");
      await page.keyboard.type("9");
    }
    for (const [at, field] of fields.entries())
      await expect(field).toHaveValue(`${shown[at]}9`);
  });

// ---------- ca 2: con trỏ về đúng chỗ ----------

const LEAVE_IDEA = {
  mouse: (page) => box(page).getByRole("button", { name: "Đóng" }).click(),
  Esc: (page) => page.keyboard.press("Escape"),
  // Enter trên nút ×.
  Enter: async (page) => {
    await box(page).getByRole("button", { name: "Đóng" }).focus();
    await page.keyboard.press("Enter");
  },
};

for (const [way, leave] of Object.entries(LEAVE_IDEA))
  for (const [what, range] of Object.entries({
    "the caret": [3, 3],
    "the selected part": [2, 5],
  }))
    test(`case 2: closing a box by ${way} gives ${what} of a search field back`, async ({
      page,
    }) => {
      await visit(page, "#/p/wiki");
      const field = page.getByRole("textbox", { name: /^Tìm theo tên/ });
      await field.fill("bến sông");
      await setCaret(field, ...range);
      await page.keyboard.press(QUICK_IDEA);
      // Bấm vào chữ của hộp: con trỏ của trang rời ô tìm.
      await box(page).getByLabel("Nội dung").click();
      await leave(page);
      await expect(box(page)).toHaveCount(0);
      await expect(field).toBeFocused();
      expect(await caretOf(field)).toEqual(range);
      await page.keyboard.type("X");
      const [start, end] = range;
      await expect(field).toHaveValue(
        "bến sông".slice(0, start) + "X" + "bến sông".slice(end),
      );
    });

async function renameStory(page) {
  await visit(page, `#/story/${STORY}`);
  await page.getByRole("heading", { level: 1 }).getByRole("button").click();
  const field = page.getByRole("textbox", { name: /^Đổi tên / });
  await field.fill(WORDS);
  await setCaret(field, 2);
  return field;
}

test("case 2a: a name saved while a box is open leaves the focus on the name", async ({
  page,
}) => {
  const field = await renameStory(page);
  await page.keyboard.press(QUICK_IDEA);
  await expect(heading(page, WORDS)).toBeVisible();
  await box(page).getByRole("button", { name: "Đóng" }).click();
  await expect(field).toHaveCount(0);
  await expect(
    page.getByRole("heading", { level: 1 }).getByRole("button"),
  ).toBeFocused();
});

test("case 2a: a name that fails to save while a box is open keeps its caret", async ({
  page,
}) => {
  const field = await renameStory(page);
  await ipc(page).fail("libStoryUpdate", undefined, "db.busy");
  await page.keyboard.press(QUICK_IDEA);
  await expect(field).toHaveAttribute("aria-invalid", "true");
  await box(page).getByRole("button", { name: "Đóng" }).click();
  await expect(field).toBeFocused();
  expect(await caretOf(field)).toEqual([2, 2]);
  await page.keyboard.type("X");
  await expect(field).toHaveValue("ĐòX ngang");
});

// Mở, đóng một hộp thật quanh một ô dựng riêng; `between` chạy khi hộp đang mở, `after` ngay khi vừa đóng.
const aroundModal = (page, { between = "", after = "" }) =>
  page.evaluate(
    async ([between, after]) => {
      const { ModalFocus } = await import("/src/lib/ui/overlay/modal.ts");
      const host = document.createElement("div");
      host.innerHTML =
        '<p><input id="from" value="bến sông"></p><p><input id="other" value="khác"><button>nút</button></p><dialog><button>trong hộp</button></dialog>';
      document.body.append(host);
      const [from, other] = host.querySelectorAll("input");
      const dialog = host.querySelector("dialog");
      const run = (code) =>
        new Function("from", "other", "dialog", code)(from, other, dialog);
      from.focus();
      from.setSelectionRange(3, 3);
      const focus = new ModalFocus();
      focus.sync(dialog, true);
      run(between);
      const closed = new Promise((resolve) =>
        dialog.addEventListener("close", resolve, { once: true }),
      );
      focus.sync(dialog, false);
      run(after);
      await closed;
      focus.restore(dialog);
      // Trình duyệt bỏ focus khỏi nút vừa ẩn ở lượt vẽ kế.
      for (let left = 3; left > 0; left -= 1)
        await new Promise(requestAnimationFrame);
      const { activeElement } = document;
      const result = [
        activeElement?.id || activeElement?.tagName.toLowerCase(),
        activeElement?.selectionStart ?? null,
      ];
      host.remove();
      return result;
    },
    [between, after],
  );

test("case 2b: no focus is pulled back to a field that is gone, or away from where the author went", async ({
  page,
}) => {
  await page.goto("/#/library");
  await expect(library(page)).toBeVisible();
  expect(await aroundModal(page, {})).toEqual(["from", 3]);
  expect(await aroundModal(page, { between: "from.remove()" })).toEqual([
    "body",
    null,
  ]);
  expect(
    await aroundModal(page, { between: "from.parentNode.remove()" }),
  ).toEqual(["body", null]);
  expect(
    await aroundModal(page, {
      after: "other.focus(); other.setSelectionRange(1, 1)",
    }),
  ).toEqual(["other", 1]);
  // Đã gõ tiếp trước khi sự kiện `close` tới thì con trỏ theo chỗ vừa gõ.
  expect(
    await aroundModal(page, { after: 'from.setRangeText("X", 3, 3, "end")' }),
  ).toEqual(["from", 4]);
});

test("case 2c: closing a box opened from the text goes on composing at the same place", async ({
  page,
}) => {
  await openChapter(page, "Một ba.");
  for (let left = 3; left > 0; left -= 1)
    await page.keyboard.press("ArrowLeft");
  // Hộp hỏi khi đóng cửa sổ là hộp mở được mà con trỏ còn ở trong bài.
  await page.evaluate(() => {
    for (let left = 40; left > 0; left -= 1)
      window.lilikanSample.faults.push({
        command: "edDocSave",
        code: "db.busy",
      });
  });
  await page.keyboard.type("x");
  // Lần đầu app giữ cửa sổ để ghi lại, lần sau mới hỏi (P-E60).
  await close(page);
  await expect.poll(() => page.evaluate(() => window.closing)).toBe(false);
  await close(page);
  await expect(box(page)).toBeVisible();
  await page.evaluate(() => window.lilikanSample.faults.splice(0));
  await button(box(page), "Tiếp tục viết").click();
  await expect(box(page)).toHaveCount(0);
  await expect(paper(page)).toBeFocused();
  const client = await page.context().newCDPSession(page);
  await client.send("Input.imeSetComposition", {
    text: "tiêng",
    selectionStart: 5,
    selectionEnd: 5,
  });
  await client.send("Input.imeSetComposition", {
    text: "tiếng",
    selectionStart: 5,
    selectionEnd: 5,
  });
  await client.send("Input.insertText", { text: "tiếng" });
  await expect(paper(page)).toHaveText("Một xtiếngba.");
});

// ---------- ca 3: ở lại không để lại mục lịch sử thừa ----------

test("case 3: staying after being asked leaves one step back to the screen before", async ({
  page,
}) => {
  await visit(page, `#/story/${STORY}`);
  await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
  await go(page, `#/p/journey?story=${STORY}`);
  await page.getByRole("tab", { name: "Cột mốc" }).click();
  await button(page, "Tạo cột mốc…").click();
  const field = page.getByLabel("Tên cột mốc");
  await field.fill(WORDS);
  const here = await hash(page);
  const stay = async () => {
    await button(question(page, LEAVE), KEEP).click();
    await expect(questions(page)).toHaveCount(0);
    await expect(field).toHaveValue(WORDS);
    await expect.poll(() => hash(page)).toBe(here);
  };
  // Bị hỏi vì sang màn khác, rồi vì Lùi, hai lần liền: không lần nào đổi lịch sử.
  await go(page, "#/library");
  await stay();
  await go(page, "#/search");
  await stay();
  await page.evaluate(() => history.back());
  await stay();
  await page.evaluate(() => history.back());
  await stay();
  await field.fill("");
  await page.evaluate(() => history.back());
  await expect(field).toHaveCount(0);
  await expect.poll(() => hash(page)).toBe(`#/story/${STORY}`);
  await page.evaluate(() => history.back());
  await expect(library(page)).toBeVisible();
});

test("case 3: staying in the Studio after a failed save also leaves one step back", async ({
  page,
}) => {
  await openChapter(page);
  const here = await hash(page);
  await page.evaluate(() => {
    for (let left = 40; left > 0; left -= 1)
      window.lilikanSample.faults.push({
        command: "edDocSave",
        code: "db.busy",
      });
  });
  await page.keyboard.type(" Hai.");
  const before = await page.evaluate(() => navigation.currentEntry.key);
  await go(page, "#/library");
  await expect.poll(() => hash(page)).toBe(here);
  await expect
    .poll(() => page.evaluate(() => navigation.currentEntry.key))
    .toBe(before);
  await page.evaluate(() => window.lilikanSample.faults.splice(0));
  await page.evaluate(() => history.back());
  await expect(page.locator(".ProseMirror")).toHaveCount(0);
});

// Lúc địa chỉ thứ nhất được xét thì lịch sử đã đứng ở địa chỉ thứ hai. Hai màn của mỗi cặp có cùng `routeHref`.
const goTwice = (page, first, second) =>
  page.evaluate(
    (addresses) => {
      for (const address of addresses) location.hash = address;
    },
    [first, second],
  );

test("case 3: of two address changes in a row the second one is shown", async ({
  page,
}) => {
  await page.goto("/#/settings");
  await expect(heading(page, "Cài đặt")).toBeVisible();
  await goTwice(page, "#/library", "#/p/khong-co");
  await expect(heading(page, "Không có trang này")).toBeVisible();

  await go(page, "#/settings");
  await expect(heading(page, "Cài đặt")).toBeVisible();
  await goTwice(page, "#/p/khong-co", "#/library");
  await expect(library(page)).toBeVisible();
});

test("case 3: of two address changes in a row to one chapter the saved text is still opened", async ({
  page,
}) => {
  await openChapter(page);
  const chapter = await hash(page);
  await go(page, "#/library");
  await expect(library(page)).toBeVisible();
  await goTwice(
    page,
    chapter,
    `${chapter}?revision=${crypto.randomUUID()}&version=1`,
  );
  await expect(paper(page)).toBeVisible();
  await expect(page.getByText("Không còn mốc này.").first()).toBeVisible();
});

// ---------- ca 4: các hộp còn lại qua cổng chờ lưu ----------

// Mở ô rồi trả ô chữ của nó.
const PLACES = {
  "a scene from the selected text": async (page) => {
    await openChapter(page, "Hạnh bước lên cầu.");
    await page.keyboard.press("Shift+Home");
    await button(
      page.locator("[data-selection-bar]"),
      "Tạo cảnh từ vùng chọn…",
    ).click();
    return box(page).getByRole("textbox");
  },
  "a new timeline": async (page) => {
    await visit(page, "#/p/timelines");
    await button(page, "+ Timeline").click();
    return box(page).getByRole("textbox");
  },
  "the new name of a profile": async (page) => {
    await openProfile(page);
    await profileCommand(page, "Đổi tên…");
    return box(page).getByRole("textbox");
  },
  "another name of a profile": async (page) => {
    await openProfile(page);
    await profileCommand(page, "Tên khác…");
    return box(page).getByLabel("Tên khác mới");
  },
  "a tag of a profile": async (page) => {
    await openProfile(page);
    await button(page, "Thêm tag…").click();
    await page.getByRole("menuitem", { name: "Tạo tag mới…" }).click();
    return box(page).getByRole("textbox");
  },
  "a new field of a profile": async (page) => {
    await editProfile(page);
    await button(page, "Thêm trường vào Tổng quan").click();
    await page.getByRole("menuitem", { name: "Tạo trường mới…" }).click();
    return box(page).getByLabel("Tên trường");
  },
  "a part of a section": async (page) => {
    await editProfile(page);
    await button(page, "+ Mục nhỏ").click();
    return box(page).getByRole("textbox");
  },
};

for (const [name, open] of Object.entries(PLACES)) {
  test(`case 4: words in ${name} are asked about on every way out`, async ({
    page,
  }) => {
    const field = await open(page);
    await field.fill(WORDS);
    const here = await hash(page);
    const stays = async (title) => {
      await expect(question(page, title)).toBeVisible();
      await expect(questions(page)).toHaveCount(1);
      await button(question(page, title), KEEP).click();
      await expect(questions(page)).toHaveCount(0);
      await expect(field).toHaveValue(WORDS);
      await expect(field).toBeFocused();
      await expect.poll(() => hash(page)).toBe(here);
    };
    await close(page);
    await stays(CLOSE);
    await go(page, "#/library");
    await stays(LEAVE);
    await page.evaluate(() => history.back());
    await stays(LEAVE);
    await go(page, "#/library");
    await button(question(page, LEAVE), DROP).click();
    await expect(library(page)).toBeVisible();
    await expect(box(page)).toHaveCount(0);
  });

  test(`case 4: ${name} left as it was does not hold the screen`, async ({
    page,
  }) => {
    const field = await open(page);
    const kept = await field.inputValue();
    await field.fill(WORDS);
    await field.fill(kept);
    await go(page, "#/library");
    await expect(library(page)).toBeVisible();
    await expect(box(page)).toHaveCount(0);
  });
}

test("case 4b: a name being corrected among the other names is asked about", async ({
  page,
}) => {
  const added = await PLACES["another name of a profile"](page);
  await added.fill("Hạt");
  await page.keyboard.press("Enter");
  await button(box(page), "Sửa tên «Hạt»").click();
  const field = box(page).getByLabel("Sửa «Hạt»", { exact: true });
  await field.fill(WORDS);
  await go(page, "#/library");
  await button(question(page, LEAVE), KEEP).click();
  await expect(field).toHaveValue(WORDS);
  await expect(field).toBeFocused();
});

test("case 4b: a new profile with only a name typed is asked about once on every way out", async ({
  page,
}) => {
  await visit(page, "#/p/wiki-new");
  const field = page.getByRole("textbox", { name: "Tên hồ sơ" });
  await expect(field).toBeFocused();
  await field.fill(WORDS);
  await close(page);
  await button(question(page, CLOSE), KEEP).click();
  await expect(field).toHaveValue(WORDS);
  await expect(field).toBeFocused();
  // Rời trang thì hộp của chính trang này hỏi, không có hộp thứ hai nối theo.
  const ask = page.getByRole("dialog", { name: "Bỏ trang hồ sơ mới?" });
  await page.getByRole("link", { name: "Thư viện" }).first().click();
  await expect(ask).toBeVisible();
  await ask.getByRole("button", { name: KEEP }).click();
  await expect(field).toHaveValue(WORDS);
  await page.getByRole("link", { name: "Thư viện" }).first().click();
  await ask.getByRole("button", { name: /^Bỏ/ }).click();
  await expect(library(page)).toBeVisible();
  await expect(box(page)).toHaveCount(0);
  expect(await calls(page, "wikiProfileCreate")).toEqual([]);
});

// Hộp có ô chữ mà chữ không phải thứ để ghi, hoặc chưa có màn thật.
const NOT_ASKED = {
  "facts-timeline/FactDialog.svelte": "màn mẫu",
  "idea-capture/AttachDialog.svelte": "ô tìm",
  "ideas/AttachDialog.svelte": "ô tìm",
  "ideas/CaptureDialog.svelte": "`idea-capture.svelte.ts` tự giữ và tự ghi",
  "library/CoverDialog.svelte": "ô tìm ảnh",
  "propositions/NewPropositionDialog.svelte": "màn mẫu",
  "settings/RestoreDialog.svelte":
    "tên thư mục điền sẵn, không phải chữ của bài",
  "timeline/MemberArcsDialog.svelte": "ô tìm",
  "wiki-edit/ProfileEditor.svelte": "`leave-guard.ts` của chính trang",
  "wiki-edit/ProfilePicker.svelte": "ô tìm",
};

test("case 4b: every box with a text field reports its words to the shared gate", () => {
  const root = fileURLToPath(new URL("../src/lib/features/", import.meta.url));
  const boxes = readdirSync(root, { recursive: true })
    .filter((file) => file.endsWith(".svelte"))
    .map((file) => [file, readFileSync(root + file, "utf8")])
    .filter(
      ([, text]) =>
        /<(Dialog|StoryDialog|ProfileDialog|FormDialog|UsageDialog)\b/.test(
          text,
        ) && /<(TextField|textarea)\b|<input\b[^>]*type="text"/.test(text),
    );
  expect(boxes.length).toBeGreaterThan(20);
  const silent = boxes
    .filter(
      ([file, text]) =>
        !(file in NOT_ASKED) &&
        !/\b(askAboutForm|registerPendingSave)\(/.test(text) &&
        !/<(ProfileDialog|FormDialog|UsageDialog)\b[^>]*\sdirty=/.test(
          text.replaceAll("=>", ""),
        ),
    )
    .map(([file]) => file);
  expect(silent).toEqual([]);
});

// ---------- ca 4c: tên phiên bản đang gõ ở hàng ----------

async function renameVersion(page) {
  await openVersions(page);
  await versionRow(page, 1).focus();
  await page.keyboard.press("F2");
  const field = page.getByRole("textbox", { name: /v1/ });
  await expect(field).toBeFocused();
  await field.fill(WORDS);
  return field;
}

for (const [way, leave] of Object.entries({
  "changing the screen": (page) => go(page, "#/library"),
  "closing the window": close,
}))
  test(`case 4c: a version name being typed is saved before ${way}`, async ({
    page,
  }) => {
    await renameVersion(page);
    await ipc(page).hold("verRename", 1);
    await leave(page);
    await held(page).toHaveLength(1);
    await expect(library(page)).toHaveCount(0);
    await ipc(page).release("verRename", 1);
    if (way === "closing the window")
      expect(await page.evaluate(() => window.closing)).toBe(true);
    else await expect(library(page)).toBeVisible();
    await expect(questions(page)).toHaveCount(0);
    const sent = await calls(page, "verRename");
    expect(sent.map(({ label }) => label)).toEqual([WORDS]);
  });

test("case 4c: a version name that cannot be saved is asked about, and dropping never sends it again", async ({
  page,
}) => {
  const field = await renameVersion(page);
  await ipc(page).fail("verRename", 1, "db.busy");
  await go(page, "#/library");
  await button(question(page, LEAVE), KEEP).click();
  await expect(field).toHaveValue(WORDS);
  await expect(field).toBeFocused();
  await expect(field).toBeEditable();
  await ipc(page).fail("verRename", undefined, "db.busy");
  await ipc(page).fail("verRename", undefined, "db.busy");
  await go(page, "#/library");
  await expect(question(page, LEAVE)).toBeVisible();
  const sent = (await calls(page, "verRename")).length;
  await button(question(page, LEAVE), DROP).click();
  await expect(library(page)).toBeVisible();
  expect(await calls(page, "verRename")).toHaveLength(sent);
});

test("case 4c: a version name that failed in its row stays there and is saved by the next Enter", async ({
  page,
}) => {
  const field = await renameVersion(page);
  await ipc(page).fail("verRename", 1, "db.busy");
  await page.keyboard.press("Enter");
  await expect(button(page, "Thử lại")).toBeVisible();
  await expect(field).toHaveValue(WORDS);
  await field.press("Enter");
  await expect(versionRow(page, 1).locator("b")).toHaveText(`v1 · ${WORDS}`);
  await expect(versionRow(page, 1)).toBeFocused();
});

// ---------- ca 4d: dải chọn bản khi Tập trung ----------

test("case 4d: focus mode still tells that the shown version takes no text, and both ways out work", async ({
  page,
}) => {
  await openVersions(page);
  await button(page, "Tạo phiên bản…").click();
  await button(box(page), "Tạo phiên bản").click();
  await expect(versionRow(page, 2)).toBeVisible();
  await paper(page).click();
  await page.keyboard.press("Control+End");
  await page.keyboard.type(" Hai.");
  await button(versionRow(page, 1), "Đặt làm bản chính…").click();
  await button(box(page), "Đặt làm bản chính").click();
  await expect(box(page)).toHaveCount(0);
  const chapter = await hash(page);
  await page.evaluate(() => history.back());
  await expect(page.locator(".ProseMirror")).toHaveCount(0);
  await go(page, chapter);
  const notice = page.locator("[data-working-notice]");
  await expect(notice).toBeVisible();
  await page.keyboard.press("F11");
  await expect(page.locator("[data-tool-body]")).toBeHidden();
  await expect(notice).toBeVisible();
  await expect(notice).toContainText("Bạn đang viết v2. Khung này đang mở v1.");
  await button(notice, "Mở v2").click();
  await expect(paper(page)).toHaveText("Một. Hai.");
  await expect(paper(page)).toBeFocused();
  await page.keyboard.type(" Ba.");
  await expect(paper(page)).toHaveText("Một. Hai. Ba.");
  await expect(notice).toHaveCount(0);
});

test("case 2a: the name of a chapter keeps its caret when it fails to save behind a box", async ({
  page,
}) => {
  await openChapter(page);
  await paperName(page).click();
  const field = page.getByRole("textbox", { name: /^Đổi tên / });
  await field.fill(WORDS);
  await setCaret(field, 2);
  await page.evaluate(() => {
    for (let left = 8; left > 0; left -= 1)
      window.lilikanSample.faults.push({
        command: "libChapterUpdate",
        code: "db.busy",
      });
  });
  await close(page);
  await button(question(page, CLOSE), KEEP).click();
  await expect(box(page)).toHaveCount(0);
  await expect(field).toBeFocused();
  await expect(field).toBeEditable();
  await page.keyboard.type("X");
  await expect(field).toHaveValue("ĐòX ngang");
  await expect(paper(page)).toHaveText("Một.");
});
