// Nghiệm thu P-F51 trên màn thật với cầu mẫu: mục tiêu theo phút, theo tuần, tạm dừng; lối vào hộp; chỗ nói đang tắt ghi.
import { test, expect } from "@playwright/test";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";
import { readFileSync } from "node:fs";
const workspace = JSON.parse(
  readFileSync(
    new URL("../src/lib/samples/workspace.json", import.meta.url),
    "utf8",
  ),
);
const story = workspace.stories[0].story_id;
const url = "/#/p/journey?story=" + story;
const ipc = (p) => sampleIpc((run, arg) => p.evaluate(run, arg));
const calls = async (p, name) =>
  (await ipc(p).calls()).filter((c) => c.command === name).map((c) => c.req);
const button = (p, name) => p.getByRole("button", { name, exact: true });
const open = (p) => button(p, "Mục tiêu viết…");
const box = (p) => p.getByRole("dialog");
const pick = (p, name) =>
  box(p).getByRole("radio", { name, exact: true }).check();

test.use({ timezoneId: "Asia/Ho_Chi_Minh" });
test.beforeEach(async ({ page: p }) => {
  await p.addInitScript(installSampleHook);
  await p.clock.setFixedTime(new Date("2026-12-02T10:00:00+07:00"));
});

const setWeekly = async (p, text) => {
  await open(p).click();
  await pick(p, "Tuần");
  await box(p).getByLabel("Số tiếng mỗi tuần").fill(text);
  await button(box(p), "Lưu").click();
  await expect(box(p)).toHaveCount(0);
};

test("cases 2, 7: words a day stay preselected, a week starts empty and is saved", async ({
  page: p,
}) => {
  await p.goto(url);
  await open(p).click();
  await expect(box(p).getByLabel("Số tiếng mỗi ngày")).toHaveValue("800");
  await expect(box(p).getByRole("radio", { name: "Tiếng" })).toBeChecked();
  await expect(box(p).getByRole("radio", { name: "Ngày" })).toBeChecked();
  await pick(p, "Tuần");
  await expect(box(p).getByLabel("Số tiếng mỗi tuần")).toHaveValue("");
  await button(box(p), "Lưu").click();
  await expect(box(p).getByText("Nhập số tiếng lớn hơn 0.")).toBeVisible();
  await box(p).getByLabel("Số tiếng mỗi tuần").fill("3.000");
  await button(box(p), "Lưu").click();
  await expect(
    p.getByText("Đã đặt mục tiêu 3.000 tiếng mỗi tuần."),
  ).toBeVisible();
  const [created] = await calls(p, "jourGoalCreate");
  expect(created).toMatchObject({
    measure: "words",
    period: "week",
    target: 3000,
    scope: { story },
  });
  await expect(p.getByText("Tuần này 0 trên 3.000 tiếng")).toBeVisible();
});

test("case 2b: a minutes goal says when the open session counts", async ({
  page: p,
}) => {
  await p.goto(url);
  await open(p).click();
  const note = box(p).getByText("Buổi đang viết được cộng sau khi kết thúc.");
  await expect(note).toHaveCount(0);
  await pick(p, "Phút");
  await pick(p, "Tuần");
  await expect(note).toBeVisible();
  await box(p).getByLabel("Số phút mỗi tuần").fill("600");
  await button(box(p), "Lưu").click();
  await expect(p.getByText("Tuần này 0 trên 600 phút")).toBeVisible();
});

test("case 7: switching to a week drops the daily goal, undo brings it back", async ({
  page: p,
}) => {
  await p.goto(url);
  await open(p).click();
  await button(box(p), "Lưu").click();
  await expect(p.getByText("Hôm nay 0 trên 800 tiếng")).toBeVisible();
  await open(p).click();
  await pick(p, "Tuần");
  await expect(
    box(p).getByText("bỏ mục tiêu 800 tiếng mỗi ngày", { exact: false }),
  ).toBeVisible();
  await box(p).getByLabel("Số tiếng mỗi tuần").fill("3000");
  await button(box(p), "Lưu").click();
  await expect(p.getByText("Tuần này 0 trên 3.000 tiếng")).toBeVisible();
  await expect(p.getByText("Hôm nay 0 trên 800 tiếng")).toHaveCount(0);
  await button(p, "Hoàn tác").click();
  await expect(p.getByText("Hôm nay 0 trên 800 tiếng")).toBeVisible();
  await expect(p.getByText("Tuần này 0 trên 3.000 tiếng")).toHaveCount(0);
});

test("case 9: a lost reply while switching sends the same goal again", async ({
  page: p,
}) => {
  await p.goto(url);
  await open(p).click();
  await button(box(p), "Lưu").click();
  await expect(p.getByText("Hôm nay 0 trên 800 tiếng")).toBeVisible();
  await p.evaluate(() =>
    globalThis.lilikanSample.faults.push({
      command: "jourGoalArchive",
      code: "internal.bug",
      after: true,
    }),
  );
  await open(p).click();
  await pick(p, "Tuần");
  await box(p).getByLabel("Số tiếng mỗi tuần").fill("3000");
  await button(box(p), "Lưu").click();
  await expect(box(p).getByLabel("Số tiếng mỗi tuần")).toHaveValue("3000");
  await expect(box(p).getByLabel("Số tiếng mỗi tuần")).toBeDisabled();
  await button(box(p), "Thử lại").click();
  await expect(p.getByText("Tuần này 0 trên 3.000 tiếng")).toBeVisible();
  const weekly = (await calls(p, "jourGoalCreate")).filter(
    ({ period }) => period === "week",
  );
  expect(new Set(weekly.map(({ op_id }) => op_id)).size).toBe(1);
});

test("the trip week: pause, no missed line, then resume", async ({
  page: p,
}) => {
  await p.goto(url);
  await setWeekly(p, "3000");
  await open(p).click();
  await button(box(p), "Tạm dừng").click();
  await expect(p.getByText("Mục tiêu đang tạm dừng")).toBeVisible();
  await expect(p.getByText("Tuần này 0 trên 3.000 tiếng")).toHaveCount(0);
  await open(p).click();
  await expect(button(box(p), "Tạm dừng")).toHaveCount(0);
  await button(box(p), "Tiếp tục").click();
  await expect(p.getByText("Tuần này 0 trên 3.000 tiếng")).toBeVisible();
  expect(
    (await calls(p, "jourGoalPausedSet")).map(({ paused }) => paused),
  ).toEqual([true, false]);
});

test("case 5: a new weekly number waits for Monday", async ({ page: p }) => {
  await p.goto(url);
  await setWeekly(p, "3000");
  await open(p).click();
  await box(p).getByLabel("Số tiếng mỗi tuần").fill("2000");
  await button(box(p), "Lưu").click();
  await expect(
    p.getByText("Đã hẹn 2.000 tiếng mỗi tuần từ 07/12."),
  ).toBeVisible();
  await expect(p.getByText("Tuần này 0 trên 3.000 tiếng")).toBeVisible();
  await open(p).click();
  await expect(
    box(p).getByText("Tuần này vẫn 3.000. Đã hẹn 2.000 từ 07/12."),
  ).toBeVisible();
});

test("case 5d: the week names the days taken out for recording being off", async ({
  page: p,
}) => {
  await p.addInitScript(() => {
    const day = (date, status, value) => ({
      day: `2026-12-0${date}`,
      segment_target: 2100,
      status,
      value,
    });
    globalThis.lilikanSample = {
      calls: [],
      held: [],
      faults: [
        {
          command: "jourGoalProgressGet",
          patch: {
            target: 1500,
            days: [
              day(1, "recording_off", null),
              day(2, "measured", 600),
              day(3, "recording_off", null),
            ],
          },
        },
      ],
    };
  });
  await p.goto(url);
  await setWeekly(p, "2100");
  await expect(
    p.getByText(
      "Tuần này 600 trên 1.500 tiếng · đo một phần · đã trừ 2 ngày tắt ghi",
    ),
  ).toBeVisible();
});

test("case 6: the notice turns the goal on in the status bar once", async ({
  page: p,
}) => {
  await p.goto(url);
  await setWeekly(p, "3000");
  await button(p, "Hiện khi viết").click();
  await expect
    .poll(async () =>
      (await calls(p, "cfgLocalSet")).some(
        ({ key, value }) =>
          key === "ui.status_items" &&
          JSON.stringify(value).includes("today_goal"),
      ),
    )
    .toBe(true);
  await open(p).click();
  await pick(p, "Ngày");
  await box(p).getByLabel("Số tiếng mỗi ngày").fill("500");
  await button(box(p), "Lưu").click();
  await expect(p.getByText("Hôm nay 0 trên 500 tiếng")).toBeVisible();
  await expect(button(p, "Hoàn tác")).toBeVisible();
  await expect(button(p, "Hiện khi viết")).toHaveCount(0);
});

for (const [where, scope, text] of [
  ["library", null, "Đang tắt ghi hoạt động cho cả Thư viện."],
  ["story", "story", "Đang tắt ghi hoạt động ở Truyện này."],
])
  test(`part 2: the journal says recording is off in the ${where} and leads back`, async ({
    page: p,
  }) => {
    await p.goto("/#/settings/data");
    await p
      .getByRole("tab", { name: "Hoạt động trên máy này", exact: true })
      .click();
    await p
      .getByRole("switch")
      .nth(scope ? 1 : 0)
      .click();
    await expect
      .poll(
        async () =>
          (await calls(p, "cfgLocalSet")).filter(
            ({ key }) => key === "journal.enabled",
          ).length,
      )
      .toBe(1);
    await p.goto(url);
    await expect(p.getByText(text, { exact: false })).toBeVisible();
    await button(p, "Bật lại ở Cài đặt › Dữ liệu").click();
    await expect(p).toHaveURL(/#\/settings\/data$/);
  });
