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
    { filter: "all", from_day: "2026-11-25", through_day: "2026-12-01" },
  ]);
  await expect(p.getByRole("tab")).toHaveCount(2);
  await expect(
    p.getByRole("tabpanel").getByRole("button", { name: /Cầu Bến Gió/ }),
  ).toHaveCount(0);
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
    { command: "jourSessionList", callNumber: 1, patch: { sessions } },
    {
      command: "jourNoteList",
      callNumber: 1,
      patch: {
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
    .filter({ hasText: "Tài liệu không còn trong kho" })
    .first();
  await expect(first).toContainText("30/11 · 23:48");
  await expect(first).toContainText("01/12 · ~00:13");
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
  await expect(rows.nth(24)).toContainText("Tài liệu không còn trong kho");
  await expect(rows.nth(24)).toContainText("2 phút");
  expect(await calls(p, "libDocPlaceGet")).toEqual([
    { context_id: w.stories[1].context_id, doc_id: w.act_sessions[0].doc_id },
    { context_id: w.stories[1].context_id, doc_id: deleted },
  ]);
  expect(await calls(p, "jourNoteList")).toEqual([{ session_id: "0" }]);
  expect(
    (await calls(p, "libStoryGet")).filter((r) => r.story_id === other),
  ).toHaveLength(1);
  expect(await calls(p, "jourSessionList")).toHaveLength(1);
  expect(
    await first.evaluate(
      (el) =>
        el.scrollWidth <= el.clientWidth &&
        el.offsetHeight >= 50 &&
        el.children[0].offsetWidth === 120 &&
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
            ? [
                {
                  command: "jourSessionList",
                  callNumber: 1,
                  patch: { sessions: [] },
                },
              ]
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
      note_count: 0,
    }));
    await patch(p, [
      { command: "jourSessionList", callNumber: 1, patch: { sessions } },
    ]);
    await p.goto("/" + url);
    await expect(p.getByRole("tabpanel")).toContainText("30/11 · 17:05–17:20");
    await expect(p.getByRole("tabpanel")).toContainText(
      "30/11 · 23:55–01/12 · ~00:10",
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
  await expect(p.getByRole("heading", { level: 1 })).toBeFocused();
  await expect.poll(() => calls(p, "jourPinAdd")).toHaveLength(2);
});
