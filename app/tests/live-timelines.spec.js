// nhóm: timeline, scene-forms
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
// Tạo xong, bấm đúp hay Enter ở một dòng thì mở màn Timeline (phiếu P-E19, P-F73).
const opened = (p, name) => p.getByRole("heading", { name, level: 1 });
const rows = (p) => p.locator("[data-item]");
const reader = (p) => p.locator("[data-list-reader-page]");
const lastScenes = (p) => reader(p).locator("[data-last-scene]");
const place = (p) => p.locator("[data-timeline-place]");
async function open(p, patch = {}, faults = [], query = "") {
  await p.addInitScript(
    (f) => {
      globalThis.lilikanSample = { calls: [], held: [], faults: f };
    },
    // Lượt 1 đếm cho số trên tab của Thư viện, lượt 2 mới là của danh sách (phiếu P-F97).
    [
      { command: list, callNumber: 1, patch },
      { command: list, callNumber: 2, patch },
      ...faults,
    ],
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
  const river = rows(p).filter({ hasText: "Sông" });
  await expect(river).toHaveCount(1);
  await river.dblclick();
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
  await expect(rows(p).getByText("Gió", { exact: true })).toHaveCount(1);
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
  await expect(rows(p).first()).toBeVisible();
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
  // Chỉ vẽ các dòng nhìn thấy; tổng số đọc ở `aria-setsize`.
  await expect(rows(p).first()).toHaveAttribute("aria-setsize", "1000");
  expect(await rows(p).count()).toBeLessThan(60);
  expect(await calls(p, list)).toHaveLength(2);
  expect(
    await rows(p).evaluateAll((rs) =>
      rs.every(
        (r) =>
          r.scrollWidth <= r.clientWidth &&
          r.getBoundingClientRect().right <= innerWidth,
      ),
    ),
  ).toBe(true);
  await rows(p).first().click();
  await expect(reader(p)).toContainText("Chủ · 0 cảnh");
  await btn(p, "Danh sách").click();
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
  await expect(panel.locator("[data-item]")).toContainText(["Mùa gió chướng"]);
  expect(await calls(p, list)).toHaveLength(3);
});

// Lỗi còn lại của P-E01 (phiếu P-E19): tạo xong mà đọc lại lỗi thì không mời Tạo lần nữa, không tự mở Timeline mới.
test("a failed reread after creating closes the dialog and offers a retry", async ({
  page: p,
}) => {
  // Ghi xong thì vừa đọc lại danh sách vừa đếm lại số trên tab.
  await open(p, {}, [
    { command: list, callNumber: 3, code: "db.busy" },
    { command: list, callNumber: 4, code: "db.busy" },
  ]);
  await btn(p, "+ Timeline").click();
  await independent(p).click();
  await field(p).fill("Sông");
  await btn(p, "Tạo").click();
  await expect(p.getByRole("alert")).toBeVisible();
  await expect(dialog(p)).toHaveCount(0);
  await expect(btn(p, "Tạo")).toHaveCount(0);
  await expect(p).toHaveURL(/library\?tab=timelines$/);
  await btn(p, "Thử lại").click();
  await expect(rows(p).filter({ hasText: "Sông" })).toHaveCount(1);
  expect(await calls(p, create)).toHaveLength(1);
});
test("timelines of a story come before the standalone ones", async ({
  page: p,
}) => {
  await open(p);
  await btn(p, "+ Timeline").click();
  await independent(p).click();
  await field(p).fill("Vùng nước");
  await btn(p, "Tạo").click();
  await expect(opened(p, "Vùng nước")).toBeVisible();
  await p.goBack();
  await expect(p.getByRole("listbox").getByRole("group")).toHaveCount(2);
  await expect(rows(p)).toContainText(["Mùa gió chướng", "Vùng nước"]);
  // Quay lại thì đứng đúng Timeline vừa mở.
  await expect(rows(p).last()).toHaveAttribute("aria-selected", "true");
  await expect(reader(p)).toContainText("Không gắn Truyện · 0 mục");
  await expect(reader(p)).toContainText(
    "Timeline này còn trống. Mở ra để thêm cảnh hoặc sự kiện đầu tiên.",
  );
});

test("P-F73 case 1 one click reads the last scenes, two open the timeline", async ({
  page: p,
}) => {
  await open(p);
  await expect(p.getByRole("group", { name: "Thuộc Truyện" })).toBeVisible();
  await rows(p).first().click();
  await expect(lastScenes(p)).toHaveCount(3);
  await expect(reader(p)).toContainText(/Mùa gió chướng · \d+ cảnh/);
  await expect(p).toHaveURL(/library\?tab=timelines$/);
  await rows(p).first().dblclick();
  await expect(place(p)).toHaveText("Soạn thảo › Mùa gió chướng");
  await p.goBack();
  await expect(rows(p).first()).toHaveAttribute("aria-selected", "true");
  await expect(lastScenes(p)).toHaveCount(3);
});

test("P-F73 case 1 the keyboard alone reads and opens", async ({ page: p }) => {
  await open(p);
  await btn(p, "+ Timeline").focus();
  await p.keyboard.press("Tab");
  await expect(lastScenes(p)).toHaveCount(3);
  await p.keyboard.press("Enter");
  await expect(place(p)).toHaveText("Soạn thảo › Mùa gió chướng");
});

const scene = (scene_id, title) => ({
  scene_id,
  title,
  summary: null,
  type_code: null,
  arc_ids: [],
});
const written = (count) =>
  Array.from({ length: count }, (_, index) => ({
    ...scene("w" + index, "Đã viết " + (index + 1)),
    number: "12." + (index + 1),
  }));
const planned = ["Dời nhà", "Ra chợ nổi"].map((title) => ({
  ...scene(title, title),
  volume_id: null,
}));
const lastOfStory = (scenes) => ({
  command: "tlLastScenes",
  patch: {
    scenes: scenes.map(({ scene_id, title, number = null }) => ({
      scene_id,
      title,
      number,
    })),
  },
});

// Quyết định TL 30/12 trên PR #1534.
// P-C44: trang đọc chỉ xin ba cảnh cuối của đúng Truyện, không đọc mọi cảnh.
test("P-F73 a story shows its last three written scenes", async ({
  page: p,
}) => {
  await open(p, {}, [lastOfStory(written(40).slice(-3))]);
  await rows(p).first().click();
  await expect(lastScenes(p)).toHaveText([
    /12\.38\s*Đã viết 38/,
    /12\.39\s*Đã viết 39/,
    /12\.40\s*Đã viết 40/,
  ]);
  const asked = await calls(p, "tlLastScenes");
  expect(asked.map(({ limit }) => limit)).toEqual([3]);
  expect(await calls(p, "tlNarrativeList")).toEqual([]);
});

test("P-F73 a story without written scenes shows its planned ones", async ({
  page: p,
}) => {
  await open(p, {}, [lastOfStory(planned)]);
  await rows(p).first().click();
  await expect(lastScenes(p)).toHaveText([
    /Dự kiến\s*Dời nhà/,
    /Dự kiến\s*Ra chợ nổi/,
  ]);
});

test("P-F73 a standalone timeline shows its last three events", async ({
  page: p,
}) => {
  const events = ["Lập làng", "Lũ lớn", "Đắp đê", "Mở chợ"];
  const timeline = {
    context_id: "library",
    timeline_id: "tl-river",
    kind: "standalone",
    name: "Sông",
  };
  const row = { ...timeline, story_id: null, story_title: null };
  await open(p, { timelines: [{ ...row, scene_count: 4 }] }, [
    {
      command: "tlViewGet",
      replace: {
        timeline,
        volumes: [],
        chapters: [],
        unallocated: events.map((title) => scene(title, title)),
        arcs: [],
        scene_types: [],
      },
    },
  ]);
  await rows(p).first().click();
  await expect(lastScenes(p)).toHaveText(events.slice(1));
  await expect(reader(p)).toContainText("Không gắn Truyện · 4 mục");
  await expect(reader(p)).not.toContainText("Dự kiến");
});

test("P-F73 case 8 a failed scene read keeps the list and is retried in place", async ({
  page: p,
}) => {
  await open(p, {}, [
    { command: "tlLastScenes", callNumber: 1, code: "db.busy" },
  ]);
  await rows(p).first().click();
  await expect(reader(p).getByRole("alert")).toBeVisible();
  await expect(btn(reader(p), "Mở Timeline")).toBeEnabled();
  await expect(rows(p).first()).toBeVisible();
  await btn(reader(p), "Thử lại").click();
  await expect(lastScenes(p)).toHaveCount(3);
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

test("P-F88 the first timeline of an empty library takes its name at once (22)", async ({
  page: p,
}) => {
  await open(p, {}, [], "?sample=empty");
  await btn(p, "+ Timeline").click();
  await p.keyboard.type("Dòng sông");
  await expect(field(p)).toHaveValue("Dòng sông");
  await expect(independent(p)).toBeChecked();
  await p.keyboard.press("Enter");
  await expect(opened(p, "Dòng sông")).toBeVisible();
});
