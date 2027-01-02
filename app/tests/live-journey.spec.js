// nhóm: journey
import { test, expect } from "@playwright/test";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";
import { readFileSync } from "node:fs";
const w = JSON.parse(
  readFileSync(
    new URL("../src/lib/samples/workspace.json", import.meta.url),
    "utf8",
  ),
);
const story = w.stories[0].story_id;
const url = "#/p/journey?story=" + story;
const ipc = (p) => sampleIpc((run, arg) => p.evaluate(run, arg));
const calls = async (p, c) =>
  (await ipc(p).calls()).filter((x) => x.command === c).map((x) => x.req);
const milestones = (p) => p.getByRole("tab", { name: "Cột mốc" }).click();
const button = (p, name) => p.getByRole("button", { name, exact: true });
const create = async (p, title = "Xong Quyển 1") => {
  await button(p, "Tạo cột mốc…").click();
  const form = p.getByRole("group", { name: "Tạo cột mốc", exact: true });
  await expect(form).toBeVisible();
  expect(
    await form.evaluate(
      (el) => el.offsetWidth <= 464 && el.scrollWidth <= el.clientWidth,
    ),
  ).toBe(true);
  await p.getByLabel("Tên cột mốc").fill(title);
  await button(p, "Lưu cột mốc").click();
};
const command = async (p, name) => {
  await button(p, "Lệnh cho cột mốc Xong Quyển 1").click();
  await p.getByRole("menuitem", { name, exact: true }).click();
};
test.beforeEach(async ({ page }) => {
  await page.addInitScript(installSampleHook);
  await page.clock.setFixedTime(new Date(2026, 11, 1, 12));
});
test("story opens a week and preserves hidden pin across undo and reload", async ({
  page: p,
}) => {
  await p.goto("/#/story/" + story);
  await p.getByText("Hành trình viết", { exact: true }).first().click();
  await expect(p).toHaveURL(new RegExp(url.replace("?", "\\?")));
  await expect(
    p.getByRole("listitem").filter({ hasText: "Cầu Bến Gió" }).last(),
  ).toContainText("22 phút");
  expect(await calls(p, "jourSessionList")).toEqual([
    { filter: { story }, from_day: "2026-11-25", through_day: "2026-12-01" },
  ]);
  await expect(p.getByRole("tab")).toHaveText([
    "Phiên",
    "Cột mốc",
    "Sản lượng",
  ]);
  await expect(p.getByRole("tabpanel").getByRole("link")).toHaveCount(0);
  await milestones(p);
  await create(p);
  await expect(p.locator("[data-toast]")).not.toContainText("Hoàn tác");
  const [created] = await calls(p, "jourMilestoneCreate");
  await command(p, "Ghim ở Thư viện");
  await expect(
    p.getByRole("listitem").filter({ hasText: "Xong Quyển 1" }),
  ).toContainText(/ghim/i);
  const [pin] = await calls(p, "jourPinAdd");
  expect(pin.milestone_id).toBe(created.op_id);
  expect(pin.op_id).not.toBe(created.op_id);
  await create(p, "Xong Quyển 2");
  await button(p, "Lệnh cho cột mốc Xong Quyển 2").click();
  await p.getByRole("menuitem", { name: "Ghim ở Thư viện" }).click();
  await expect(
    p.getByRole("listitem").filter({ hasText: "Xong Quyển 2" }),
  ).toContainText(/ghim/i);
  const order = () =>
    p.evaluate(() => JSON.parse(sessionStorage.getItem("lilikan.sample")).pins);
  const before = await order();
  expect(before).toHaveLength(2);
  await p.reload();
  await milestones(p);
  await command(p, "Ẩn cột mốc");
  await button(p, "Hoàn tác").click();
  await expect(
    p.getByRole("listitem").filter({ hasText: "Xong Quyển 1" }),
  ).toContainText(/ghim/i);
  expect(
    (await calls(p, "jourMilestoneHiddenSet")).map((x) => x.hidden),
  ).toEqual([true, false]);
  expect(await order()).toEqual(before);
  await p.reload();
  await milestones(p);
  await expect(button(p, "Lệnh cho cột mốc Xong Quyển 1")).toBeVisible();
});
for (const code of ["op.timeout", "internal.bug"])
  test("lost reply retries same operation " + code, async ({ page: p }) => {
    await p.goto("/" + url);
    await milestones(p);
    await ipc(p).fail("jourMilestoneCreate", 1, code, { after: true });
    await create(p);
    await expect(button(p, "Thử lại")).toBeVisible();
    await expect(p.locator("[data-toast]")).toHaveCount(0);
    await expect(button(p, "Tạo cột mốc…")).toBeDisabled();
    await button(p, "Thử lại").click();
    await expect(button(p, "Lệnh cho cột mốc Xong Quyển 1")).toHaveCount(1);
    const requests = await calls(p, "jourMilestoneCreate");
    expect(
      await p.evaluate(
        () => JSON.parse(sessionStorage.getItem("lilikan.sample")).milestones,
      ),
    ).toHaveLength(1);
    expect(requests).toEqual([requests[0], requests[0]]);
    expect(requests[0]).toMatchObject({
      name: "Xong Quyển 1",
      scope: { story },
    });
  });
async function patch(p, faults) {
  await p.addInitScript((items) => {
    globalThis.lilikanSample = { calls: [], held: [], faults: items };
  }, faults);
}
test("500 sessions resolve only visible contexts and notes", async ({
  page: p,
}) => {
  await p.setViewportSize({ width: 840, height: 720 });
  const other = w.stories[1].story_id;
  const deleted = w.act_sessions[0].session_id;
  const sessions = Array.from({ length: 500 }, (_, i) => ({
    ...w.act_sessions[0],
    session_id: String(i),
    scope_id: i ? other : story,
    doc_id: i === 24 ? deleted : i ? w.act_sessions[0].doc_id : null,
    active_ms: i === 23 ? 60000 : i === 24 ? 120000 : null,
    started_utc_ms: +new Date(2026, 10, 30, 23, 48),
    local_day: "2026-11-30",
    ended_utc_ms: +new Date(2026, 11, 1, 0, 13),

    end_estimated: true,
    targets: [],
    docs: i
      ? [
          {
            doc_id: i === 24 ? deleted : w.act_sessions[0].doc_id,
            story_id: other,
            words: 1,
            active_ms: null,
          },
        ]
      : [],
    open: false,
    note_count: i ? 0 : 2,
  }));
  await p.addInitScript(
    ({ stories, foreign, id }) => {
      sessionStorage.setItem(
        "lilikan.sample",
        JSON.stringify({
          stories: stories.map((story) => ({
            story,
            context_id: story.context_id,
            volumes: [],
          })),
          chapters: [],
          docs: {
            [id]: {
              context_id: foreign.context_id,
              title: "Tài liệu Truyện kia",
              draft: { volume_id: null },
            },
          },
          ops: {},
        }),
      );
    },
    {
      stories: w.stories.slice(0, 2),
      foreign: w.stories[1],
      id: w.act_sessions[0].doc_id,
    },
  );
  await patch(p, [
    {
      command: "jourSessionList",
      callNumber: 1,
      patch: { sessions: sessions.slice(0, 1) },
    },
    { command: "jourSessionList", callNumber: 2, patch: { sessions } },
    {
      command: "jourNoteList",
      callNumber: 1,
      replace: {
        notes: [
          { note_no: 1, body: "Một" },
          { note_no: 2, body: "Hai" },
        ],
      },
    },
  ]);
  await p.goto("/" + url);
  const first = p
    .getByRole("listitem")
    .filter({ hasText: "Bài đã dời đi hoặc đã xóa" })
    .first();
  await expect(first).toContainText("30/11 · 23:48–~00:13 hôm sau");
  await expect(first).toContainText("Chưa đo");
  await expect(first).toContainText("Hai");
  await expect(first.locator("small")).toHaveText(["Một", "Hai"]);

  expect(await calls(p, "libDocPlaceGet")).toHaveLength(0);
  await p.getByRole("combobox", { name: "Phạm vi" }).click();
  await p.getByRole("option", { name: "Tất cả" }).click();
  await expect
    .poll(async () => (await calls(p, "libDocPlaceGet")).length)
    .toBe(1);
  await expect(p.getByText("Tài liệu Truyện kia").first()).toBeVisible();
  expect(await calls(p, "libDocPlaceGet")).toEqual([
    { context_id: w.stories[1].context_id, doc_id: w.act_sessions[0].doc_id },
  ]);
  await expect(async () => {
    await p.getByText(/^500 phiên/).evaluate((node) => node.scrollIntoView());
    expect(await p.getByRole("tabpanel").getByRole("listitem").count()).toBe(
      500,
    );
  }).toPass({ intervals: [50] });
  const rows = p.getByRole("tabpanel").getByRole("listitem");
  await expect(rows.nth(23)).toContainText("Tài liệu Truyện kia");
  await expect(rows.nth(23)).toContainText("1 phút");
  await expect(rows.nth(24)).toContainText("Bài đã dời đi hoặc đã xóa");
  await expect(rows.nth(24)).toContainText("2 phút");
  expect(await calls(p, "libDocPlaceGet")).toEqual([
    { context_id: w.stories[1].context_id, doc_id: w.act_sessions[0].doc_id },
    { context_id: w.stories[1].context_id, doc_id: deleted },
  ]);
  expect(await calls(p, "jourNoteList")).toEqual([{ session_id: "0" }]);
  expect(
    (await calls(p, "libStoryGet")).filter((r) => r.story_id === other),
  ).toHaveLength(1);
  expect((await calls(p, "jourSessionList")).map((r) => r.filter)).toEqual([
    { story },
    "all",
  ]);
  expect(
    await first.evaluate(
      (el) =>
        el.scrollWidth <= el.clientWidth &&
        el.offsetHeight >= 50 &&
        el.children[0].offsetWidth >= 192 &&
        el.children[1].getBoundingClientRect().left -
          el.children[0].getBoundingClientRect().right ===
          12 &&
        el.children[1].getBoundingClientRect().right <=
          el.children[2].getBoundingClientRect().left &&
        el.children[0].getBoundingClientRect().right <=
          el.children[1].getBoundingClientRect().left,
    ),
  ).toBeTruthy();
});
for (const mode of ["empty", "off", "read-only", "error"])
  test("journal " + mode, async ({ page: p }) => {
    await patch(
      p,
      mode === "error"
        ? [{ command: "jourSessionList", callNumber: 1, code: "db.busy" }]
        : mode === "off"
          ? [
              {
                command: "cfgScopeGet",
                callNumber: 1,
                patch: { features: { "jour.goal": { value: false } } },
              },
            ]
          : mode === "empty"
            ? [1, 2].map((callNumber) => ({
                command: "jourSessionList",
                callNumber,
                patch: { sessions: [] },
              }))
            : [],
    );
    await p.goto((mode === "read-only" ? "/?vault=read-only" : "/") + url);
    if (mode === "error") await button(p, "Thử lại").click();
    await expect(p.getByRole("tabpanel")).toContainText(
      mode === "empty" ? "Chưa có phiên được ghi." : "Cầu Bến Gió",
    );
    await milestones(p);
    if (mode === "off" || mode === "read-only")
      await expect(button(p, "Tạo cột mốc…")).toBeDisabled();
    else await expect(button(p, "Tạo cột mốc…")).toBeEnabled();
  });

// Nghiệm thu P-C44 phần 2, ca 4: phiên viết ở nháp nay là Chương của Truyện có trong danh sách của Truyện, nói rõ
// lúc đó là bản thảo độc lập, và không tra bài ở nơi cũ.
test("a session written in a draft is listed in the story that holds it now", async ({
  page: p,
}) => {
  const [first] = w.act_sessions;
  const at = {
    ended_utc_ms: +new Date(2026, 10, 30, 22, 10),
    started_utc_ms: +new Date(2026, 10, 30, 22),
    local_day: "2026-11-30",
    active_ms: 600_000,
    end_estimated: false,
    targets: [],
    note_count: 0,
    open: false,
  };
  // Lõi đã lọc theo nơi bài đang thuộc về; `docs` giữ nơi bài thuộc về lúc viết.
  const docs = (story_id) => [
    { doc_id: first.doc_id, story_id, words: 10, active_ms: null },
  ];
  const sessions = [
    { ...first, ...at, session_id: "1", scope_id: null, docs: docs(null) },
    { ...first, ...at, session_id: "2", active_ms: 300_000, docs: docs(story) },
  ];
  await patch(p, [
    { command: "jourSessionList", callNumber: 1, patch: { sessions } },
    { command: "jourSessionList", callNumber: 2, patch: { sessions: [] } },
  ]);
  await p.goto("/" + url);
  const rows = p.getByRole("tabpanel").getByRole("listitem");
  const label = "Lúc còn là bản thảo độc lập";
  await expect(rows).toHaveCount(2);
  await expect(rows.filter({ hasText: label })).toContainText("Cầu Bến Gió");
  await expect(rows.filter({ hasText: label })).toContainText("10 phút");
  await expect(rows.filter({ hasNotText: label })).toContainText("5 phút");
  await p.getByRole("combobox", { name: "Phạm vi" }).click();
  await p.getByRole("option", { name: "Bản thảo độc lập" }).click();
  await expect(rows).toHaveCount(0);
  expect(await calls(p, "libDocPlaceGet")).toEqual([]);
});

test("a missing story leads back to the library", async ({ page: p }) => {
  for (const suffix of [
    "",
    "?story=bad",
    "?story=00000000-0000-0000-0000-00000000ffff",
  ]) {
    await p.goto("/#/p/journey" + suffix);
    await p.getByRole("link", { name: "Về Thư viện" }).click();
    await expect(p).toHaveURL(/#\/library$/);
  }
});
test("returning after midnight updates the local period", async ({
  page: p,
}) => {
  await p.goto("/" + url);
  await expect(p.getByRole("tabpanel")).toContainText("Cầu Bến Gió");
  await p.clock.setFixedTime(new Date(2026, 11, 2, 1));
  await p.evaluate(() => window.dispatchEvent(new Event("focus")));
  await expect
    .poll(async () => (await calls(p, "jourSessionList")).at(-1)?.through_day)
    .toBe("2026-12-02");
  await button(p, "Quay lại Truyện").click();
  await expect(p).toHaveURL(new RegExp("#/story/" + story + "$"));
});
test("validation rejection lets the author submit a new operation", async ({
  page: p,
}) => {
  await p.goto("/" + url);
  await milestones(p);
  await ipc(p).fail("jourMilestoneCreate", 1, "input.invalid");
  await create(p);
  await expect(p.getByRole("alert")).toBeVisible();
  await expect(button(p, "Thử lại")).toHaveCount(0);
  await create(p, "Xong Quyển 2");
  await expect(button(p, "Lệnh cho cột mốc Xong Quyển 2")).toBeVisible();
  const [a, b] = await calls(p, "jourMilestoneCreate");
  expect(a.op_id).not.toBe(b.op_id);
});
test("leaving the journal expires only its undo", async ({ page: p }) => {
  await p.goto("/" + url);
  await milestones(p);
  await create(p);
  await command(p, "Ẩn cột mốc");
  const undo = button(p, "Hoàn tác");
  await expect(undo).toBeVisible();
  await button(p, "Quay lại Truyện").click();
  await expect(p.getByRole("link", { name: "Hành trình viết" })).toBeVisible();
  const visible = await undo.isVisible();
  if (visible) await undo.click();
  expect(
    (await calls(p, "jourMilestoneHiddenSet")).map((r) => r.hidden),
  ).toEqual(visible ? [true, false] : [true]);
  await p.getByRole("link", { name: "Hành trình viết" }).click();
  await milestones(p);
  if (visible)
    await expect(button(p, "Lệnh cho cột mốc Xong Quyển 1")).toBeVisible();
  else await expect(p.getByText("Đã ẩn 1 cột mốc")).toBeVisible();
});
test.describe("display zone", () => {
  test.use({ timezoneId: "UTC" });
  test("stored day filters while both ends use UTC", async ({ page: p }) => {
    await p.clock.setFixedTime(new Date("2026-12-07T12:00:00Z"));
    const sessions = ["00:05", "06:55"].map((time, i) => ({
      ...w.act_sessions[0],
      session_id: String(i),
      local_day: "2026-12-01",
      started_utc_ms: Date.parse("2026-12-01T" + time + ":00+07:00"),
      ended_utc_ms: Date.parse(
        "2026-12-01T" + (i ? "07:10" : "00:20") + ":00+07:00",
      ),
      end_estimated: !!i,
      active_ms: null,
      targets: [],
      docs: [],
      open: false,
      note_count: 0,
    }));
    await patch(p, [
      { command: "jourSessionList", callNumber: 1, patch: { sessions } },
    ]);
    await p.goto("/" + url);
    await expect(p.getByRole("tabpanel")).toContainText("30/11 · 17:05–17:20");
    await expect(p.getByRole("tabpanel")).toContainText(
      "30/11 · 23:55–~00:10 hôm sau",
    );
    expect((await calls(p, "jourSessionList"))[0].from_day).toBe("2026-12-01");
  });
});

test("P-E56 case 7 retrying a failed read by keyboard focuses the title", async ({
  page: p,
}) => {
  await patch(p, [
    { command: "jourSessionList", callNumber: 1, code: "db.busy" },
  ]);
  await p.goto("/" + url);
  await button(p, "Thử lại").focus();
  await p.keyboard.press("Enter");
  await expect(p.getByRole("tabpanel")).toContainText("Cầu Bến Gió");
  await expect(p.getByRole("heading", { level: 1 })).toBeFocused();
});
test("P-E56 case 7 a retry that fails again returns to the retry button", async ({
  page: p,
}) => {
  await patch(
    p,
    [1, 2].map((callNumber) => ({
      command: "jourSessionList",
      callNumber,
      code: "db.busy",
    })),
  );
  await p.goto("/" + url);
  await button(p, "Thử lại").focus();
  await p.keyboard.press("Enter");
  await expect
    .poll(async () => (await calls(p, "jourSessionList")).length)
    .toBe(2);
  await expect(button(p, "Thử lại")).toBeFocused();
});
test("P-E56 case 7 retrying a pin by keyboard keeps the focus on the page", async ({
  page: p,
}) => {
  await patch(p, [{ command: "jourPinAdd", callNumber: 1, code: "db.busy" }]);
  await p.goto("/" + url);
  await milestones(p);
  await create(p);
  await command(p, "Ghim ở Thư viện");
  await button(p, "Thử lại").focus();
  await p.keyboard.press("Enter");
  await expect(button(p, "Thử lại")).toHaveCount(0);
  // Lỗi nằm ở hàng, nên xong thì về nút của hàng đó (phiếu P-F95, ca 1; cùng lời giải với P-F49).
  await expect(button(p, "Lệnh cho cột mốc Xong Quyển 1")).toBeFocused();
  await expect.poll(() => calls(p, "jourPinAdd")).toHaveLength(2);
});

test.describe("P-E34 output", () => {
  const none = { words: null, minutes: null, sessions: null };
  const sum = (words, minutes, sessions, extra = {}) => ({
    words,
    minutes,
    sessions,
    ...extra,
  });
  const PERIOD = ["25", "26", "27", "28", "29", "30"]
    .map((day) => "2026-11-" + day)
    .concat("2026-12-01");
  // Bảy ngày của kỳ; `rows` theo thứ tự ngày, ngày thiếu là đã đo và không viết.
  const report = (rows, total) => ({
    days: PERIOD.map((day, i) => ({
      day,
      status: rows[i]?.status ?? "measured",
      amounts: rows[i]?.amounts ?? sum(0, 0, 0),
    })),
    total,
  });
  const unmeasured = { status: "unmeasured", amounts: none };
  const partial = (...amounts) => ({
    status: "partially_measured",
    amounts: sum(...amounts),
  });
  const typed = (...amounts) => ({ amounts: sum(...amounts) });
  // Ca ở Mục tiêu: 1.250 tiếng, 95 phút, 4 phiên, hai ngày tắt ghi.
  const week = report(
    [
      typed(800, 60.4, 2),
      unmeasured,
      unmeasured,
      partial(250, 20, 1),
      partial(0, 0, 0),
      typed(200, 14.4, 1),
    ],
    sum(1250, 94.8, 4),
  );
  // Mục Phiên mở trước và đọc một lượt để biết ngày tắt ghi, nên lượt đầu của Sản lượng là lượt thứ hai.
  const outputs = (p, items) =>
    patch(
      p,
      items.map(({ callNumber, ...item }, index) => ({
        command: "jourOutputGet",
        ...item,
        ...(!item.match && { callNumber: (callNumber ?? index + 1) + 1 }),
      })),
    );
  const open = (p) => p.getByRole("tab", { name: "Sản lượng" }).click();
  const panel = (p) => p.getByRole("tabpanel");
  const days = (p) => p.getByRole("list", { name: "Sản lượng theo ngày" });
  const row = (p, day) => days(p).getByRole("button", { name: day });
  const stats = (p) => panel(p).getByRole("list").first();
  const scope = async (p, name) => {
    await p.getByRole("combobox", { name: "Phạm vi" }).click();
    await p.getByRole("option", { name }).click();
  };
  const previous = (p) => button(p, "Bảy ngày trước");
  const period = (p) => p.getByRole("group", { name: "Kỳ" });
  const view = (p) => p.getByRole("radiogroup", { name: "Cách xem" });
  const last = async (p) => (await calls(p, "jourOutputGet")).at(-1);

  test("shows seven days with unmeasured, partial and zero kept apart", async ({
    page: p,
  }) => {
    await outputs(p, [{ replace: week }]);
    await p.goto("/" + url);
    await open(p);
    await expect(stats(p).getByRole("listitem")).toHaveText([
      /1\.250\s+tiếng/,
      /95\s+phút/,
      /4\s+phiên/,
    ]);
    await expect(days(p).getByRole("button")).toHaveText([
      /25\/11\s+800 tiếng\s*$/,
      /26\/11\s+Chưa đo\s*$/,
      /27\/11\s+Chưa đo\s*$/,
      /28\/11\s+250 tiếng\s+Đo một phần/,
      /29\/11\s+0 tiếng\s+Đo một phần/,
      /30\/11\s+200 tiếng\s*$/,
      /01\/12\s+0 tiếng\s*$/,
    ]);
    await expect(panel(p)).toContainText("26–27/11 chưa đo vì đã tắt ghi.");
    // Chưa có nơi mở ở màn thật.
    await expect(button(p, "Tùy chọn nhật ký…")).toHaveCount(0);
    await button(p, "Chi tiết cách đọc").click();
    await expect(panel(p)).toContainText(
      "Số phiên tính mọi phiên có gõ ở phạm vi này, nên có thể khác số hàng ở mục Phiên.",
    );
    await expect(panel(p)).toContainText("Thói quen viết: 4 phiên");
  });

  // Nghiệm thu P-C44 phần 2, ca 8b, 8d: thiếu phút lúc còn là bản thảo thì nói rõ, không ghi 0.
  test("says when the minutes leave out the time as a draft", async ({
    page: p,
  }) => {
    const note = "Số phút chưa gồm phút lúc còn là bản thảo.";
    const missing = { drafts_untimed: true };
    const day = { amounts: sum(2100, 120, 3, missing) };
    await outputs(p, [
      { replace: report([day], sum(2100, 120, 3, missing)) },
      { replace: report([], sum(670, null, 1, missing)) },
      { replace: week },
    ]);
    await p.goto("/" + url);
    await open(p);
    await expect(stats(p).getByRole("listitem").nth(1)).toHaveText(
      /^120\s+phút/,
    );
    await expect(panel(p).getByText(note)).toHaveCount(1);
    await previous(p).click();
    await expect(stats(p).getByRole("listitem").nth(1)).toHaveText(
      /^Chưa có dữ liệu\s+phút/,
    );
    await expect(panel(p).getByText(note)).toHaveCount(1);
    await scope(p, "Tất cả");
    await expect(stats(p).getByRole("listitem").nth(1)).toHaveText(
      /^95\s+phút/,
    );
    await expect(panel(p).getByText(note)).toHaveCount(0);
  });

  test("a period without any measure shows words, never a zero", async ({
    page: p,
  }) => {
    await outputs(p, [
      { replace: report(Array(7).fill(unmeasured), none) },
      {
        replace: report(
          [
            typed(300, null, 1),
            ...Array(6).fill({ status: "upcoming", amounts: none }),
          ],
          sum(300, null, 1),
        ),
      },
    ]);
    await p.goto("/" + url);
    await open(p);
    await expect(stats(p).getByRole("listitem")).toHaveText([
      /^Chưa đo\s+tiếng/,
      /^Chưa có dữ liệu\s+phút/,
      /^Chưa đo\s+phiên/,
    ]);
    await button(p, "Chi tiết cách đọc").click();
    await expect(panel(p)).not.toContainText("Thói quen viết");
    await expect(panel(p)).not.toContainText("null");
    // Quyển có tiếng mà phút trống; ngày chưa tới giữ hàng nhưng để trống.
    await scope(p, "Quyển 2");
    await expect(stats(p).getByRole("listitem").nth(1)).toHaveText(
      /^Chưa có dữ liệu/,
    );
    await expect(row(p, "26/11")).toHaveText(/^\s*26\/11\s*$/);
    await expect(panel(p)).not.toContainText("chưa đo vì đã tắt ghi");
  });

  test("reads the numbers of every scope from the core", async ({
    page: p,
  }) => {
    await p.goto("/" + url);
    await open(p);
    const range = { from: "2026-11-25", to: "2026-12-01", tz_offset_min: 0 };
    range.tz_offset_min = await p.evaluate(
      () => 0 - new Date().getTimezoneOffset(),
    );
    await expect(days(p)).toBeVisible();
    // Bộ mẫu: hai phiên ngày 01/12, 48 phút.
    await expect(stats(p)).toContainText("960");
    await scope(p, "Tất cả");
    await expect(stats(p)).toContainText("960");
    await scope(p, "Quyển 2");
    await expect(stats(p)).toContainText("Chưa có dữ liệu");
    await scope(p, "Bản thảo độc lập");
    await expect(stats(p).getByRole("listitem").first()).toHaveText(/^0/);
    const requests = await calls(p, "jourOutputGet");
    expect(requests).toEqual([
      { ...range, scope: { story } },
      { ...range, scope: { story } },
      { ...range, scope: "all" },
      { ...range, scope: { volume: w.volumes[0].volume_id } },
      { ...range, scope: "standalone" },
    ]);
  });

  test("only the last of several quick changes is shown", async ({
    page: p,
  }) => {
    const only = (words) => report([], sum(words, 1, 1));
    await outputs(p, [
      { callNumber: 1, hold: true, replace: only(111) },
      { callNumber: 2, hold: true, replace: only(222) },
      { callNumber: 3, hold: true, replace: only(333) },
      { callNumber: 4, replace: only(444) },
    ]);
    await p.goto("/" + url);
    await open(p);
    await previous(p).click();
    await scope(p, "Tất cả");
    await view(p).getByRole("radio", { name: "Truyện và Wiki" }).check();
    await expect(stats(p)).toContainText("444");
    for (const n of [4, 2, 3]) await ipc(p).release("jourOutputGet", n);
    await expect
      .poll(() =>
        p.evaluate(
          () =>
            globalThis.lilikanSample.calls.filter(
              (c) => c.command === "jourOutputGet" && c.done,
            ).length,
        ),
      )
      .toBe(5);
    await expect(stats(p)).toContainText("444");
  });

  test("a day opens its sessions until the scope or period changes", async ({
    page: p,
  }) => {
    await outputs(p, [{ callNumber: 1, replace: week }]);
    await p.goto("/" + url);
    await open(p);
    await row(p, "01/12").focus();
    await p.keyboard.press("Enter");
    await expect(p.getByRole("tab", { name: "Phiên" })).toHaveAttribute(
      "aria-selected",
      "true",
    );
    await expect(panel(p)).toContainText("Đang xem 01/12");
    await expect(panel(p)).not.toContainText("Thời gian viết tích cực từ");
    await expect(panel(p).getByRole("listitem")).toHaveCount(2);
    await expect(button(p, "Xem cả kỳ")).toBeFocused();
    await p.keyboard.press("Enter");
    await expect(panel(p)).toContainText("Thời gian viết tích cực từ");
    await expect(panel(p)).not.toContainText("Đang xem");
    await expect(p.getByRole("heading", { level: 1 })).toBeFocused();

    for (const change of [
      () => scope(p, "Tất cả"),
      () => previous(p).click(),
    ]) {
      await open(p);
      await days(p).getByRole("button").last().click();
      await expect(panel(p)).toContainText("Đang xem");
      await change();
      await expect(panel(p)).not.toContainText("Đang xem");
    }
  });

  test("a day without sessions says where its words are", async ({
    page: p,
  }) => {
    const wiki = (words, wiki_words) =>
      typed(words, 10, 0, { wiki_words, wiki_minutes: 5 });
    await patch(p, [
      // Cả nhật ký chưa có phiên nào: câu của ngày đứng trước «Chưa có phiên được ghi.».
      ...[1, 2].map((callNumber) => ({
        command: "jourSessionList",
        callNumber,
        patch: { sessions: [], nearest_before_day: null },
      })),
      ...[1, 2, 3, 4, 5, 6, 7, 8, 9].map((callNumber) => ({
        command: "jourOutputGet",
        callNumber,
        replace: report(
          [wiki(300, 300), wiki(350, 300), wiki(0, 0), typed(130, 30, 0)],
          sum(780, 30, 0),
        ),
      })),
    ]);
    await p.goto("/" + url);
    await expect(panel(p)).toContainText("Chưa có phiên được ghi.");
    for (const [day, text] of [
      ["25/11", "Ngày này chỉ viết ở hồ sơ Wiki, không có phiên viết Truyện."],
      ["26/11", "Chữ của ngày này thuộc phiên bắt đầu ở ngày hoặc nơi khác."],
      ["27/11", "Ngày này không có phiên viết."],
      ["28/11", "Chữ của ngày này thuộc phiên bắt đầu ở ngày hoặc nơi khác."],
    ]) {
      await open(p);
      await row(p, day).click();
      await expect(panel(p)).toContainText("Đang xem " + day);
      await expect(panel(p)).toContainText(text);
      await expect(panel(p)).not.toContainText("Chưa có phiên được ghi.");
    }
  });

  test("a failed read stays inside the output view", async ({ page: p }) => {
    await outputs(p, [
      // Lượt giữa là của mục Phiên khi tác giả ghé qua.
      { callNumber: 1, code: "db.busy" },
      { callNumber: 3, code: "db.busy" },
    ]);
    await p.goto("/" + url);
    await open(p);
    await expect(p.getByRole("alert")).toHaveText("Không đọc được sản lượng.");
    await p.getByRole("tab", { name: "Phiên" }).click();
    await expect(panel(p)).toContainText("Cầu Bến Gió");
    await open(p);
    await button(p, "Thử lại").focus();
    await p.keyboard.press("Enter");
    await expect(days(p)).toBeVisible();
    await expect(p.getByRole("tab", { name: "Sản lượng" })).toHaveAttribute(
      "aria-selected",
      "true",
    );
    await expect(p.getByRole("heading", { level: 1 })).toBeFocused();
  });

  test("a failed period keeps the view and the period after retrying", async ({
    page: p,
  }) => {
    await outputs(p, [{ callNumber: 2, code: "db.busy" }]);
    await p.goto("/" + url);
    await open(p);
    await expect(days(p)).toBeVisible();
    await previous(p).click();
    await button(p, "Thử lại").click();
    await expect(days(p)).toBeVisible();
    await expect(period(p)).toContainText("18–24/11");
    expect((await last(p)).from).toBe("2026-11-18");
  });

  test("the wiki view is remembered and never sent to a volume", async ({
    page: p,
  }) => {
    const both = report(
      [typed(400, 20, 1, { wiki_words: 300, wiki_minutes: 15 })],
      sum(6100, 260, 4, { wiki_words: 900, wiki_minutes: 50 }),
    );
    await outputs(p, [
      { callNumber: 1, replace: report([], sum(5200, 210, 4)) },
      { callNumber: 2, replace: both },
      { callNumber: 3, replace: report([], sum(5200, 210, 4)) },
    ]);
    await p.goto("/" + url);
    await expect(view(p)).toHaveCount(0);
    await open(p);
    await expect(stats(p)).toContainText("5.200");
    await expect(panel(p)).not.toContainText("hồ sơ Wiki.");
    await expect(panel(p)).not.toContainText("Trong đó");
    await view(p).getByRole("radio", { name: "Truyện và Wiki" }).check();
    await expect(stats(p)).toContainText("6.100");
    await expect(panel(p)).toContainText(
      "Trong đó 900 tiếng, 50 phút ở hồ sơ Wiki",
    );
    // Bằng bàn phím.
    await view(p).getByRole("radio", { name: "Truyện và Wiki" }).focus();
    await p.keyboard.press("ArrowLeft");
    await expect(stats(p)).toContainText("5.200");
    await p.keyboard.press("ArrowRight");
    // Bộ mẫu không có phần viết ở hồ sơ.
    await expect(panel(p)).toContainText("Chưa viết ở hồ sơ Wiki trong kỳ này");
    await button(p, "Chi tiết cách đọc").click();
    await expect(panel(p)).toContainText("Hồ sơ Dùng chung chỉ tính ở Tất cả.");
    await expect(panel(p)).toContainText(
      "Số phiên chỉ tính phiên viết Truyện.",
    );
    expect((await last(p)).include_wiki).toBe(true);

    for (const name of ["Quyển 2", "Bản thảo độc lập"]) {
      await scope(p, name);
      await expect(view(p)).toHaveCount(0);
      await expect(days(p)).toBeVisible();
      expect(await last(p)).not.toHaveProperty("include_wiki");
    }
    await scope(p, "Mùa gió chướng");
    await expect(
      view(p).getByRole("radio", { name: "Truyện và Wiki" }),
    ).toBeChecked();
    await expect(days(p)).toBeVisible();
    expect((await last(p)).include_wiki).toBe(true);

    // Rời trang rồi mở lại trong cùng lần mở app.
    await button(p, "Quay lại Truyện").click();
    await p.getByRole("link", { name: "Hành trình viết" }).click();
    await open(p);
    await expect(
      view(p).getByRole("radio", { name: "Truyện và Wiki" }),
    ).toBeChecked();
  });

  test("missing wiki minutes are not shown as zero", async ({ page: p }) => {
    // Thiếu căn cứ thì lõi bỏ hẳn `wiki_minutes`.
    await outputs(p, [
      {
        match: { include_wiki: true },
        replace: report([], sum(900, null, 0, { wiki_words: 900 })),
      },
    ]);
    await p.goto("/" + url);
    await open(p);
    await view(p).getByRole("radio", { name: "Truyện và Wiki" }).check();
    await expect(panel(p)).toContainText(
      "Trong đó 900 tiếng ở hồ sơ Wiki. Số phút ở đó chưa có dữ liệu.",
    );
    await expect(stats(p)).toContainText("Chưa có dữ liệu");
  });

  for (const width of [1440, 1100])
    test(
      "rows stay aligned and inside the page at " + width,
      { tag: width === 1100 ? [] : "@lap" },
      async ({ page: p }) => {
        await p.setViewportSize({ width, height: 900 });
        await outputs(p, [{ replace: week }]);
        await p.goto("/" + url);
        await open(p);
        await expect(days(p)).toBeVisible();
        const result = await days(p).evaluate((list) => {
          const rows = [...list.querySelectorAll("button")];
          const box = (node) => node.getBoundingClientRect();
          return {
            overflow: rows.filter((row) => row.scrollWidth > row.clientWidth)
              .length,
            small: rows.filter((row) => box(row).height < 24).length,
            edges: new Set(
              rows.map((row) => Math.round(box(row.lastElementChild).right)),
            ).size,
            width: box(list).width,
            crossed: rows.filter((row) => {
              const [, bar, amount] = row.children;
              return box(bar).right > box(amount).left;
            }).length,
          };
        });
        expect(result).toMatchObject({
          overflow: 0,
          small: 0,
          edges: 1,
          crossed: 0,
        });
        expect(result.width).toBeLessThanOrEqual(560);
        const pane = p.locator("[data-scroll-pane]");
        expect(
          await pane.evaluate((node) => node.scrollWidth - node.clientWidth),
        ).toBe(0);
      },
    );
});
