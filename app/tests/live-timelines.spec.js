import { test, expect } from "@playwright/test";
import { sampleIpc } from "./support/sample-ipc.js";
const list = "tlTimelineAllList",
  create = "tlTimelineCreate";
const ipc = (p) => sampleIpc((run, arg) => p.evaluate(run, arg));
const calls = async (p, c) =>
  (await ipc(p).calls()).filter((x) => x.command === c).map((x) => x.req);
const btn = (p, name) => p.getByRole("button", { name, exact: true });
const dialog = (p) => p.getByRole("dialog");
const independent = (p) => p.getByRole("radio", { name: "Độc lập" });
const field = (p) => dialog(p).getByRole("textbox");
// Tạo xong hay bấm một dòng thì mở màn Timeline (phiếu P-E19).
const opened = (p, name) => p.getByRole("heading", { name, level: 1 });
const place = (p) => p.locator("[data-timeline-place]");
async function open(p, patch = {}, faults = [], query = "") {
  await p.addInitScript(
    (f) => {
      globalThis.lilikanSample = { calls: [], held: [], faults: f };
    },
    [{ command: list, callNumber: 1, patch }, ...faults],
  );
  await p.goto("/" + query + "#/p/timelines");
  await expect(btn(p, "+ Timeline")).toBeVisible();
}
test("retry after commit, reload and open the new timeline", async ({
  page: p,
}) => {
  await open(p, {}, [
    {
      command: create,
      callNumber: 1,
      hold: true,
      after: true,
      code: "op.timeout",
    },
  ]);
  await btn(p, "+ Timeline").click();
  await independent(p).click();
  await field(p).fill("Sông");
  expect(
    await field(p).evaluate((e) =>
      e.dispatchEvent(
        new KeyboardEvent("keydown", {
          key: "Enter",
          isComposing: true,
          bubbles: true,
          cancelable: true,
        }),
      ),
    ),
  ).toBe(false);
  expect(await calls(p, create)).toHaveLength(0);
  await btn(p, "Tạo").click();
  await expect(btn(p, "Tạo")).toBeDisabled();
  await ipc(p).release(create, 1);
  await expect(dialog(p).getByRole("alert")).toContainText(
    "quá nhiều thời gian",
  );
  await expect(field(p)).toHaveValue("Sông");
  await btn(p, "Tạo").click();
  await expect(opened(p, "Sông")).toBeVisible();
  const req = await calls(p, create);
  expect(req).toHaveLength(2);
  expect(req[0]).toEqual(req[1]);
  await expect(p.locator("[data-toast]")).not.toContainText("Hoàn tác");
  await p.goto("/#/p/timelines");
  await p.reload();
  const river = p.locator("[data-timeline]").filter({ hasText: "Sông" });
  await expect(river).toHaveCount(1);
  await river.click();
  await expect(opened(p, "Sông")).toBeVisible();
  await expect(p).toHaveURL(/p\/timeline\?timeline=[0-9a-f-]+$/);
});
test("library off still permits a story; story off keeps name", async ({
  page: p,
}) => {
  await open(p, { enabled: false }, [
    { command: create, callNumber: 1, code: "module.off" },
  ]);
  await btn(p, "+ Timeline").click();
  await expect(independent(p)).toBeDisabled();
  await expect(dialog(p)).toContainText("Tính năng này đang tắt");
  await field(p).fill("Gió");
  await btn(p, "Tạo").click();
  await expect(dialog(p).getByRole("alert")).toContainText(
    "Tính năng này đang tắt",
  );
  await expect(field(p)).toHaveValue("Gió");
  await btn(p, "Tạo").click();
  await expect(place(p)).toContainText("Soạn thảo ›");
  await p.goBack();
  await expect(
    p.locator("[data-timeline]").getByText("Gió", { exact: true }),
  ).toHaveCount(1);
});
test("a concurrent story creation selects the original", async ({
  page: p,
}) => {
  await open(p, { timelines: [] });
  await btn(p, "+ Timeline").click();
  await p.locator("[data-timeline-story]").getByRole("combobox").click();
  await p.getByRole("option", { name: "Mùa gió chướng" }).click();
  await field(p).fill("Khác");
  await btn(p, "Tạo").click();
  await expect(place(p)).toHaveText("Soạn thảo › Mùa gió chướng");
  await expect(p.locator("[data-toast]")).toContainText("Đã có Timeline");
});
test("read only", async ({ page: p }) => {
  await open(p, {}, [], "?vault=read-only");
  await expect(btn(p, "+ Timeline")).toBeDisabled();
  await expect(p.locator("[data-timeline]").first()).toBeVisible();
});
test("empty without library context", async ({ page: p }) => {
  await open(p, { library_context_id: null, timelines: [], stories: [] });
  await btn(p, "+ Timeline").click();
  await expect(independent(p)).toBeDisabled();
  await field(p).fill("A");
  await expect(btn(p, "Tạo")).toBeDisabled();
});
test("one call for 500 stories, 1000 rows fit 840 px", async ({ page: p }) => {
  await p.setViewportSize({ width: 840, height: 720 });
  const stories = Array.from({ length: 500 }, (_, i) => ({
    story_id: String(i),
    context_id: String(i),
    title: "",
  }));
  const timelines = Array.from({ length: 1000 }, (_, i) => ({
    timeline_id: String(i),
    name: "Gió",
    scene_count: i,
    story_id: i < 500 ? String(i) : null,
    story_title: i === 0 ? "Chủ" : null,
  }));
  await open(p, { stories, timelines });
  const rows = p.locator("[data-timeline]");
  await expect(rows).toHaveCount(1000);
  await expect(rows.first()).toContainText("Chủ");
  expect(await calls(p, list)).toHaveLength(1);
  expect(
    await rows.evaluateAll((rs) =>
      rs.every(
        (r) =>
          r.scrollWidth <= r.clientWidth &&
          r.getBoundingClientRect().right <= innerWidth,
      ),
    ),
  ).toBe(true);
  await btn(p, "+ Timeline").click();
  const box = await dialog(p).boundingBox();
  expect(box.x).toBeGreaterThanOrEqual(0);
  expect(box.x + box.width).toBeLessThanOrEqual(840);
});

// Nghiệm thu P-E01: tab trong Thư viện không có đích quay lại, lỗi đọc phải thử lại tại chỗ.
test("the Library tab retries failed reads in place", async ({ page: p }) => {
  await p.addInitScript((command) => {
    globalThis.lilikanSample = {
      calls: [],
      held: [],
      // Lượt đầu là lượt đếm cho số trên tab (P-E73).
      faults: [{ command, callNumber: 2, code: "db.busy" }],
    };
  }, list);
  await p.goto("/#/library");
  await p.getByRole("tab", { name: /^Timeline/ }).click();
  const panel = p.getByRole("tabpanel", { name: "Timeline" });
  await expect(panel.getByRole("alert")).toBeVisible();
  await btn(panel, "Thử lại").click();
  await expect(panel.locator("[data-timeline]")).toContainText([
    "Mùa gió chướng",
  ]);
  expect(await calls(p, list)).toHaveLength(3);
});

// Lỗi còn lại của P-E01 (phiếu P-E19): tạo xong mà đọc lại lỗi thì không mời Tạo lần nữa, không tự mở Timeline mới.
test("a failed reread after creating closes the dialog and offers a retry", async ({
  page: p,
}) => {
  await open(p, {}, [{ command: list, callNumber: 2, code: "db.busy" }]);
  await btn(p, "+ Timeline").click();
  await independent(p).click();
  await field(p).fill("Sông");
  await btn(p, "Tạo").click();
  await expect(p.getByRole("alert")).toBeVisible();
  await expect(dialog(p)).toHaveCount(0);
  await expect(btn(p, "Tạo")).toHaveCount(0);
  await expect(p).toHaveURL(/p\/timelines$/);
  await btn(p, "Thử lại").click();
  await expect(
    p.locator("[data-timeline]").filter({ hasText: "Sông" }),
  ).toHaveCount(1);
  expect(await calls(p, create)).toHaveLength(1);
});
test("standalone timelines come before the ones of a story", async ({
  page: p,
}) => {
  await open(p);
  await btn(p, "+ Timeline").click();
  await independent(p).click();
  await field(p).fill("Vùng nước");
  await btn(p, "Tạo").click();
  await expect(opened(p, "Vùng nước")).toBeVisible();
  await p.goBack();
  await expect(p.locator("[data-timeline] b")).toHaveText([
    "Vùng nước",
    "Mùa gió chướng",
  ]);
});
test("P-E56 case 13 a locked choice uses the disabled system color in high contrast", async ({
  page: p,
}) => {
  await p.emulateMedia({ forcedColors: "active" });
  await open(p, { enabled: false });
  await btn(p, "+ Timeline").click();
  await expect(independent(p)).toBeDisabled();
  const colors = await independent(p).evaluate((input) => {
    const probe = document.createElement("span");
    probe.style.color = "GrayText";
    input.parentElement.append(probe);
    const gray = getComputedStyle(probe).color;
    probe.remove();
    const label = input.nextElementSibling;
    const locked = getComputedStyle(label).color;
    // Vừa bị khóa vừa đang chọn vẫn là màu khóa.
    input.checked = true;
    return { gray, locked, chosen: getComputedStyle(label).color };
  });
  expect(colors.locked).toBe(colors.gray);
  expect(colors.chosen).toBe(colors.gray);
});
// Phiếu P-E70, hàng 8.
test("P-E70 a library without stories starts on a standalone timeline", async ({
  page: p,
}) => {
  await open(p, { timelines: [], stories: [] });
  await btn(p, "+ Timeline").click();
  await expect(independent(p)).toBeChecked();
  await field(p).fill("Lịch sử Bến Gió");
  await expect(btn(p, "Tạo")).toBeEnabled();
});
