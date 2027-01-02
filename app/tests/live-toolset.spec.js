import { expect, test } from "@playwright/test";
import { PARAMS } from "../src/lib/types/gen/params.ts";
import { pageWidth } from "./support/page-scroll.js";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

const DEADLINE = PARAMS.luu.cho_ket_qua_toi_da;

// Bộ công cụ trên đường lệnh của app (phiếu P-E04): mọi kết quả qua `cfg_tools_get`, `cfg_tools_change`.
const STORY = "00000000-0000-0000-0000-000000000010";
const VOLUME = "00000000-0000-0000-0000-000000000012";
const story = { kind: "story", id: STORY };
const volume = { kind: "volume", id: VOLUME };

const WIKI = "Wiki";
const REL = "Quan hệ và thế giới";
const TL = "Timeline";
const PROP = "Mệnh đề";

const button = (page, name) => page.getByRole("button", { name, exact: true });
const toggle = (page, name) => page.getByRole("switch", { name, exact: true });
const row = (page, name) =>
  page
    .getByRole("listitem", { name, exact: true })
    .and(page.locator("[data-module]"));
const scope = (page, name) =>
  page
    .getByRole("radiogroup", { name: "Phạm vi" })
    .getByRole("radio", { name });
const base = (page) => page.getByRole("combobox", { name: "Cách viết" });
const dialog = (page) => page.getByRole("dialog").and(page.locator("dialog"));
const lines = (page) => dialog(page).locator("[data-line]");
const applyButton = (page) => button(dialog(page), "Áp thay đổi");
const toast = (page) => page.locator("[data-toast]");
const ipc = (page) => sampleIpc((run, arg) => page.evaluate(run, arg));
const undo = (page) =>
  toast(page).getByRole("button", { name: "Hoàn tác" }).click();

test.beforeEach(async ({ page }) => {
  await page.addInitScript(installSampleHook);
});

const open = async (page, query = `?story=${STORY}`, search = "") => {
  await page.goto(`/${search}#/p/toolset${query}`);
  await expect(page.locator("[data-module]")).toHaveCount(10);
};
async function apply(page) {
  await applyButton(page).click();
  await expect(dialog(page)).toHaveCount(0);
}
async function chooseBase(page, name) {
  await base(page).click();
  await page.getByRole("option", { name, exact: true }).click();
}
async function expectOnly(page, names) {
  await expect(
    page.getByRole("switch", { checked: true }).and(page.locator(":visible")),
  ).toHaveCount(names.length);
  for (const name of names) await expect(toggle(page, name)).toBeChecked();
}
// Yêu cầu đã gửi của một loại thao tác, theo thứ tự.
const sent = async (page, kind) =>
  (await ipc(page).calls())
    .filter(({ command }) => command === "cfgToolsChange")
    .map(({ req }) => req)
    .filter(({ action }) => action.kind === kind);

// Số lượt màn khác hỏi lõi về tính năng của một phạm vi.
const scopeReads = async (page, id) =>
  (await ipc(page).calls()).filter(
    ({ command, req }) => command === "cfgScopeGet" && req.target.id === id,
  ).length;

test("open from the story, turn a tool on, change the way of writing, and keep it all after a reload", async ({
  page,
}) => {
  await page.goto(`/#/story/${STORY}`);
  await page.getByRole("link", { name: "Bộ công cụ", exact: true }).click();
  await expect(
    page.getByRole("heading", { name: "Bộ công cụ", exact: true }),
  ).toBeVisible();
  await expect(base(page)).toContainText("Theo mặc định lúc tạo Truyện");
  await expect(page.getByRole("button", { name: /^Gói/ })).toBeDisabled();
  await expect(
    page.getByText("Chọn một cách viết rồi mới thêm được gói."),
  ).toBeVisible();
  const four = ["Ý tưởng", WIKI, REL, TL];
  await expectOnly(page, four);

  await toggle(page, PROP).click();
  await expect(lines(page)).toHaveText([/^Bật\s*Mệnh đề · Cơ bản\.$/]);
  await apply(page);
  await expect(toast(page)).toContainText("Đã áp: Bật Mệnh đề.");
  await expect(
    toast(page).getByRole("button", { name: "Hoàn tác" }),
  ).toBeVisible();
  await expect(toggle(page, PROP)).toBeFocused();
  const [first] = await sent(page, "apply");
  const [seen] = await sent(page, "preview");
  const edit = { kind: "switch", module: "m06_prop", on: true };
  expect(first).toMatchObject({
    target: story,
    action: { kind: "apply", edit },
  });
  expect(seen).toMatchObject({ target: story, stamp: null, action: { edit } });
  expect(first.stamp).not.toBeNull();

  await page.reload();
  await expectOnly(page, [...four, PROP]);
  await chooseBase(page, "Lập kế hoạch");
  await expect(lines(page).filter({ hasText: /^Bật/ })).toHaveText([
    /Lịch và thời gian thế giới/,
    /Dữ kiện theo mốc/,
  ]);
  await expect(lines(page).filter({ hasText: "→ Nâng cao" })).not.toHaveCount(
    0,
  );
  await apply(page);
  expect((await sent(page, "apply")).at(-1).action.edit).toEqual({
    kind: "kit",
    base: "plan",
    packs: [],
  });

  await page.reload();
  await expect(base(page)).toContainText("Lập kế hoạch");
  await expect(page.getByRole("button", { name: /^Gói/ })).toBeEnabled();
  await expect(toggle(page, "Dữ kiện theo mốc")).toBeChecked();
  await chooseBase(page, "Viết tự do");
  await apply(page);
  await page.reload();
  // Mệnh đề do tác giả bật nên còn, cùng Wiki mà nó cần.
  await expectOnly(page, ["Ý tưởng", WIKI, PROP]);
  await expect(row(page, PROP)).toContainText("Tự chỉnh");
});

test("free writing leaves only ideas, and undo brings the four tools back", async ({
  page,
}) => {
  await open(page);
  await chooseBase(page, "Viết tự do");
  await apply(page);
  await expectOnly(page, ["Ý tưởng"]);
  // Đổi Phạm vi trước khi hoàn tác: vẫn hoàn tác đúng lượt ở Truyện.
  await scope(page, /^Quyển 1/).click();
  await expect(row(page, TL)).toContainText("Theo Truyện");
  await undo(page);
  await expect(toast(page)).toContainText("Đã hoàn tác: Cách viết Viết tự do.");
  await expectOnly(page, ["Ý tưởng", WIKI, REL, TL]);
  const [turn] = await sent(page, "apply");
  expect(await sent(page, "undo")).toMatchObject([
    { target: story, action: { op_id: turn.op_id } },
  ]);
  await scope(page, "Truyện").first().click();
  await expect(base(page)).toContainText("Theo mặc định lúc tạo Truyện");
});

test("cancel after turning Wiki off writes nothing", async ({ page }) => {
  await open(page);
  await toggle(page, WIKI).click();
  await expect(lines(page)).toHaveText([
    /^Tắt\s*Wiki\.$/,
    /^Tắt\s*Quan hệ và thế giới, vì cần Wiki\.$/,
    /^Giữ\s*Dữ liệu đã ghi vẫn ở trong Kho/,
  ]);
  await button(dialog(page), "Hủy").click();
  await expect(dialog(page)).toHaveCount(0);
  await expect(toggle(page, WIKI)).toBeChecked();
  expect(await sent(page, "apply")).toEqual([]);
});

test("a volume keeps relations while the story goes free, and says Wiki is missing", async ({
  page,
}) => {
  await open(page);
  await scope(page, /^Quyển 1/).click();
  for (const _ of ["off", "on"]) {
    await toggle(page, REL).click();
    await apply(page);
  }
  expect((await sent(page, "apply")).at(-1).target).toEqual(volume);
  await scope(page, "Truyện").first().click();
  await expect(base(page)).toBeEnabled();
  await chooseBase(page, "Viết tự do");
  await expect(lines(page)).toContainText([
    /Quyển 1 · Quyển 2 vẫn dùng Quan hệ và thế giới Cơ bản, còn thiếu Wiki\./,
  ]);
  await apply(page);
  await scope(page, /^Quyển 1/).click();
  await expect(row(page, REL)).toContainText("Còn thiếu Wiki.");
  await expect(toggle(page, REL)).toBeChecked();
});

test("a volume goes back to the story", async ({ page }) => {
  await open(page);
  await scope(page, /^Quyển 1/).click();
  await toggle(page, TL).click();
  await apply(page);
  await expect(row(page, TL)).toContainText("Khác Truyện");
  await row(page, TL).getByRole("button", { name: "Theo Truyện" }).click();
  await apply(page);
  await expect(toggle(page, TL)).toBeChecked();
  await expect(row(page, TL)).toBeFocused();
  expect((await sent(page, "apply")).map(({ target }) => target)).toEqual([
    volume,
    volume,
  ]);
});

test("an empty library sets the default, and only the next story follows it", async ({
  page,
}) => {
  await page.goto("/?sample=empty");
  await button(page, "Lệnh của Thư viện").click();
  await page
    .getByRole("menuitem", { name: "Bộ công cụ cho Truyện mới" })
    .click();
  await expect(
    page.getByRole("heading", { name: "Mặc định cho Truyện mới" }),
  ).toBeVisible();
  await expect(page.getByLabel("Phạm vi")).toHaveCount(0);
  await expect(base(page)).toContainText("Kết hợp");
  await expectOnly(page, ["Ý tưởng", WIKI, REL, TL]);
  await chooseBase(page, "Viết tự do");
  await expect(dialog(page)).not.toContainText("Giữ");
  await apply(page);
  expect((await sent(page, "apply"))[0].target).toEqual({ kind: "library" });

  await page.getByRole("button", { name: "Thư viện", exact: true }).click();
  await button(page, "+ Tạo Truyện").click();
  await page.getByRole("link", { name: "Bộ công cụ", exact: true }).click();
  await expectOnly(page, ["Ý tưởng"]);
});

test("a new default leaves the story that is already there", async ({
  page,
}) => {
  await open(page);
  await scope(page, "Mặc định cho Truyện mới").click();
  await expect(page.getByText("Chỉ áp cho Truyện tạo sau này")).toBeVisible();
  await toggle(page, WIKI).click();
  await apply(page);
  await expect(toggle(page, REL)).not.toBeChecked();
  await scope(page, "Truyện").first().click();
  await expectOnly(page, ["Ý tưởng", WIKI, REL, TL]);
});

test("tools changed elsewhere while the dialog is open must be reloaded", async ({
  page,
}) => {
  await open(page);
  await toggle(page, WIKI).click();
  await expect(lines(page)).toHaveCount(3);
  await ipc(page).fail("cfgToolsChange", 2, "conflict.stale");
  await applyButton(page).click();
  await expect(dialog(page)).toContainText("Cấu hình đã thay đổi.");
  await expect(applyButton(page)).toBeDisabled();
  await button(dialog(page), "Tải lại").click();
  await expect(lines(page)).toHaveCount(3);
  await expect(dialog(page).locator("[data-preview]")).toBeFocused();
  await apply(page);
  await expect(toggle(page, WIKI)).not.toBeChecked();
});

test("a lost answer keeps the dialog and sends the same operation again", async ({
  page,
}) => {
  await open(page);
  await toggle(page, PROP).click();
  await expect(lines(page)).toHaveCount(1);
  await ipc(page).fail("cfgToolsChange", 2, "op.timeout", { after: true });
  await applyButton(page).click();
  await expect(dialog(page)).toContainText(
    "Việc đang chạy mất quá nhiều thời gian.",
  );
  await apply(page);
  const [first, again] = await sent(page, "apply");
  expect(again).toEqual(first);
  await expect(toggle(page, PROP)).toBeChecked();
  await expect(toast(page)).toContainText("Đã áp: Bật Mệnh đề.");

  // Lần bấm khác là lượt khác.
  await toggle(page, PROP).click();
  await apply(page);
  expect((await sent(page, "apply")).at(-1).op_id).not.toBe(first.op_id);
});

test("closing after a lost answer shows what the vault really has", async ({
  page,
}) => {
  await open(page);
  await toggle(page, PROP).click();
  await expect(lines(page)).toHaveCount(1);
  await ipc(page).fail("cfgToolsChange", 2, "op.timeout", { after: true });
  await applyButton(page).click();
  await expect(dialog(page)).toContainText("Việc đang chạy");
  await page.keyboard.press("Escape");
  await expect(dialog(page)).toHaveCount(0);
  await expect(toggle(page, PROP)).toBeChecked();
});

test("undo that lost its answer is confirmed on the second press", async ({
  page,
}) => {
  await open(page);
  await toggle(page, PROP).click();
  await apply(page);
  await ipc(page).fail("cfgToolsChange", 3, "op.timeout", { after: true });
  await undo(page);
  await expect(toast(page)).toContainText("Chưa hoàn tác được.");
  await undo(page);
  await expect(toast(page)).toContainText("Đã hoàn tác: Bật Mệnh đề.");
  await expect(toggle(page, PROP)).not.toBeChecked();
  const [first, again] = await sent(page, "undo");
  expect(again).toEqual(first);
});

test("P-F77 row 8c2: a silent core frees the dialog and the undo, and both resend the same operation", async ({
  page,
}) => {
  await page.clock.install();
  await open(page);
  await toggle(page, PROP).click();
  await expect(lines(page)).toHaveCount(1);
  await ipc(page).hold("cfgToolsChange", 2);
  await applyButton(page).click();
  await expect.poll(() => sent(page, "apply")).toHaveLength(1);
  await page.clock.fastForward(DEADLINE);
  await expect(dialog(page)).toContainText(
    "Việc đang chạy mất quá nhiều thời gian.",
  );
  await expect(button(dialog(page), "Hủy")).toBeEnabled();
  await apply(page);
  const [first, again] = await sent(page, "apply");
  expect(again).toEqual(first);
  await expect(toggle(page, PROP)).toBeChecked();

  await ipc(page).hold("cfgToolsChange", 4);
  await undo(page);
  await expect.poll(() => sent(page, "undo")).toHaveLength(1);
  await page.clock.fastForward(DEADLINE);
  await expect(toast(page)).toContainText("Chưa hoàn tác được.");
  await undo(page);
  await expect(toast(page)).toContainText("Đã hoàn tác: Bật Mệnh đề.");
  const undone = await sent(page, "undo");
  expect(undone[1]).toEqual(undone[0]);
  await expect(toggle(page, PROP)).not.toBeChecked();
});

for (const [code, message] of [
  ["conflict.state", "Công cụ đã đổi tiếp, không hoàn tác được."],
  ["notfound.object", "Lượt này đã quá cũ, không hoàn tác được."],
])
  test(`undo refused with ${code} says why and offers no second try`, async ({
    page,
  }) => {
    await open(page);
    await toggle(page, PROP).click();
    await apply(page);
    await ipc(page).fail("cfgToolsChange", 3, code);
    await undo(page);
    await expect(toast(page)).toContainText(message);
    await expect(
      toast(page).getByRole("button", { name: "Hoàn tác" }),
    ).toHaveCount(0);
  });

test("the dialog opens at once, waits, reports a failure, and drops an answer that comes late", async ({
  page,
}) => {
  await open(page);
  await ipc(page).hold("cfgToolsChange", 1);
  await toggle(page, WIKI).click();
  await expect(dialog(page)).toContainText("Đang tải…");
  await expect(applyButton(page)).toBeDisabled();
  await page.keyboard.press("Escape");
  await expect(dialog(page)).toHaveCount(0);

  await toggle(page, PROP).click();
  await expect(lines(page)).toHaveText([/Mệnh đề · Cơ bản/]);
  await ipc(page).release("cfgToolsChange", 1);
  await page.evaluate(
    () =>
      new Promise((done) =>
        requestAnimationFrame(() => requestAnimationFrame(done)),
      ),
  );
  await expect(lines(page)).toHaveText([/Mệnh đề · Cơ bản/]);
  await page.keyboard.press("Escape");

  await ipc(page).fail("cfgToolsChange", 3, "db.busy");
  await toggle(page, PROP).click();
  await expect(dialog(page)).toContainText("Kho đang bận.");
  await expect(applyButton(page)).toBeDisabled();
  await button(dialog(page), "Thử lại").click();
  await expect(lines(page)).toHaveText([/Mệnh đề · Cơ bản/]);
  await expect(applyButton(page)).toBeEnabled();
});

test("after a change at the story, the volume is read again from the core", async ({
  page,
}) => {
  await open(page);
  // Trang Quyển hỏi `lib.pub` ở phạm vi Quyển qua bộ nhớ chung. Cầu mẫu mở sẵn tính năng này cho Truyện chưa chỉnh.
  const visit = (hash) =>
    page.evaluate((next) => (globalThis.location.hash = next), hash);
  const published = async () => {
    await visit(`#/story/${STORY}/volume/${VOLUME}`);
    await page.locator("[data-stage] button").first().click();
    const option = page.getByRole("menuitemradio", {
      name: "Đã đăng",
    });
    await expect(option).toBeVisible();
    return option;
  };
  const tools = async () => {
    await page.keyboard.press("Escape");
    await visit(`#/p/toolset?story=${STORY}`);
    await expect(page.locator("[data-module]")).toHaveCount(10);
  };
  await expect(await published()).toHaveAttribute("aria-disabled", "true");
  expect(await scopeReads(page, VOLUME)).toBe(1);
  await tools();
  await expect(await published()).toHaveAttribute("aria-disabled", "true");
  expect(await scopeReads(page, VOLUME)).toBe(1);

  await tools();
  await chooseBase(page, "Viết tự do");
  await apply(page);
  await expect(await published()).not.toHaveAttribute("aria-disabled", "true");
  expect(await scopeReads(page, VOLUME)).toBe(2);
  await tools();
  await undo(page);
  await expect(toast(page)).toContainText("Đã hoàn tác");
  await expect(await published()).toHaveAttribute("aria-disabled", "true");
  expect(await scopeReads(page, VOLUME)).toBe(3);
});

test("a read-only vault shows everything and changes nothing", async ({
  page,
}) => {
  await open(page, `?story=${STORY}`, "?vault=read-only");
  await expect(page.getByText("Kho đang mở chỉ đọc.").first()).toBeVisible();
  for (const name of [WIKI, TL, PROP])
    await expect(toggle(page, name)).toBeDisabled();
  await expect(base(page)).toBeDisabled();
  await scope(page, /^Quyển 1/).click();
  await expect(row(page, TL)).toContainText("Theo Truyện");
});

test("a failed read can be tried again", async ({ page }) => {
  await page.addInitScript(() =>
    globalThis.lilikanSample.faults.push({
      command: "cfgToolsGet",
      code: "db.busy",
    }),
  );
  await page.goto(`/#/p/toolset?story=${STORY}`);
  await expect(page.getByText("Kho đang bận.")).toBeVisible();
  await button(page, "Thử lại").click();
  await expect(page.locator("[data-module]")).toHaveCount(10);
});

test("fits an 840 px window", async ({ page }) => {
  await page.setViewportSize({ width: 840, height: 800 });
  await open(page);
  expect(await pageWidth(page)).toBeLessThanOrEqual(840);
});
