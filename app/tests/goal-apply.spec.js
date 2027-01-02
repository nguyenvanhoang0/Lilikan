// nhóm: journey
// Nghiệm thu P-U13 phần 2: sửa số của mục tiêu đang có, «Áp từ» hôm nay hay kỳ sau (MD-425).
import { readFileSync } from "node:fs";
import { expect, test } from "@playwright/test";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

const { stories } = JSON.parse(
  readFileSync(
    new URL("../src/lib/samples/workspace.json", import.meta.url),
    "utf8",
  ),
);
const URL_JOURNEY = "/#/p/journey?story=" + stories[0].story_id;

const ipc = (p) => sampleIpc((run, arg) => p.evaluate(run, arg));
const changes = async (p) =>
  (await ipc(p).calls())
    .filter(({ command }) => command === "jourGoalTargetSet")
    .map(({ req }) => [req.effective_day, req.target]);
const button = (p, name) => p.getByRole("button", { name, exact: true });
const open = (p) => button(p, "Mục tiêu viết…");
const box = (p) => p.getByRole("dialog");
const radio = (p, name) => box(p).getByRole("radio", { name, exact: true });
const field = (p) => box(p).getByLabel(/Số (tiếng|phút) mỗi (ngày|tuần)/);
const toast = (p) => p.locator("[data-toast]");
const line = (p, text) => p.getByText(text, { exact: true });
const at = (p, day) =>
  p.clock.setFixedTime(new Date(`2026-12-${day}T10:00:00+07:00`));
// Hộp đóng trước khi lệnh gửi đi, nên chờ lệnh ghi xong rồi mới đổi ngày hay tải lại trang.
const WRITES = /^jourGoal(Create|TargetSet|PausedSet|Archive|Restore)$/;
const written = async (p, act) => {
  const done = async () =>
    (await ipc(p).calls()).filter(
      (call) => call.done && WRITES.test(call.command),
    ).length;
  const before = await done();
  await act();
  await expect.poll(done).toBeGreaterThan(before);
  await expect(box(p)).toHaveCount(0);
  await expect(open(p)).toBeEnabled();
};
const save = async (p, text) => {
  await field(p).fill(text);
  await written(p, () => button(box(p), "Lưu").click());
};
const create = async (p, period, text) => {
  await open(p).click();
  await radio(p, period).check();
  await save(p, text);
};
const press = async (p, name) => {
  await open(p).click();
  await written(p, () => button(box(p), name).click());
};

test.use({ timezoneId: "Asia/Ho_Chi_Minh" });
// Thứ Tư 02/12; tuần bắt đầu 30/11.
test.beforeEach(async ({ page: p }) => {
  await p.addInitScript(installSampleHook);
  await at(p, "02");
  await p.goto(URL_JOURNEY);
});

test("case 7: a number typed wrong today is corrected today", async ({
  page: p,
}) => {
  await open(p).click();
  await expect(box(p).getByRole("radiogroup", { name: "Áp từ" })).toHaveCount(
    0,
  );
  await save(p, "30.000");
  await open(p).click();
  await expect(radio(p, "Hôm nay")).toBeChecked();
  await field(p).fill("3.000");
  await expect(
    line(box(p), "Hôm nay theo 3.000. Những ngày đã qua giữ số cũ."),
  ).toBeVisible();
  await radio(p, "Ngày mai").check();
  await expect(
    line(box(p), "Hôm nay vẫn 30.000. Từ 03/12 là 3.000."),
  ).toBeVisible();
  await radio(p, "Hôm nay").check();
  await save(p, "3.000");
  await expect(toast(p)).toContainText(
    "Đã đổi mục tiêu thành 3.000 tiếng mỗi ngày, áp từ 02/12.",
  );
  await expect(line(p, "Hôm nay 0 trên 3.000 tiếng")).toBeVisible();
  await button(p, "Hoàn tác").click();
  await expect(line(p, "Hôm nay 0 trên 30.000 tiếng")).toBeVisible();
  expect(await changes(p)).toEqual([
    ["2026-12-02", 3000],
    ["2026-12-02", 30000],
  ]);
});

test("case 7: a goal set earlier keeps the next period preselected", async ({
  page: p,
}) => {
  await create(p, "Ngày", "800");
  await at(p, "04");
  await p.reload();
  await open(p).click();
  await expect(radio(p, "Ngày mai")).toBeChecked();
  await save(p, "1.000");
  await expect(toast(p)).toContainText("Đã hẹn 1.000 tiếng mỗi ngày từ 05/12.");
  // Số đã hẹn kéo về hôm nay được, không phải gõ lại; Hoàn tác trả cả số cũ lẫn lần hẹn.
  await open(p).click();
  await expect(field(p)).toHaveValue("1.000");
  await expect(radio(p, "Ngày mai")).toBeChecked();
  await radio(p, "Hôm nay").check();
  await save(p, "1.000");
  await expect(line(p, "Hôm nay 0 trên 1.000 tiếng")).toBeVisible();
  await button(p, "Hoàn tác").click();
  await expect(line(p, "Hôm nay 0 trên 800 tiếng")).toBeVisible();
  await open(p).click();
  await expect(
    box(p).getByText("Hôm nay vẫn 800. Đã hẹn 1.000 từ 05/12."),
  ).toBeVisible();
  expect(await changes(p)).toEqual([
    [null, 1000],
    ["2026-12-04", 1000],
    ["2026-12-04", 800],
    ["2026-12-05", 1000],
  ]);
});

test("case 8: today in the middle of a week moves the whole week, past weeks keep theirs", async ({
  page: p,
}) => {
  await create(p, "Tuần", "7.000");
  const goal = (await ipc(p).calls()).find(
    ({ command }) => command === "jourGoalCreate",
  ).req.op_id;
  await at(p, "09");
  await p.reload();
  await open(p).click();
  await expect(radio(p, "Tuần sau")).toBeChecked();
  await field(p).fill("3.000");
  await expect(
    line(box(p), "Tuần này vẫn 7.000. Từ 14/12 là 3.000."),
  ).toBeVisible();
  await radio(p, "Tuần này").check();
  await expect(
    line(box(p), "Cả tuần này theo 3.000. Các tuần đã qua giữ số cũ."),
  ).toBeVisible();
  await save(p, "3.000");
  await expect(line(p, "Tuần này 0 trên 3.000 tiếng")).toBeVisible();
  expect(await changes(p)).toEqual([["2026-12-07", 3000]]);
  const week = (day) =>
    p.evaluate(
      ([goal_id, day]) => {
        const { goals } = JSON.parse(sessionStorage.getItem("lilikan.sample"));
        const { segments, waiting } = goals.find((g) => g.goal_id === goal_id);
        return [...segments, waiting].findLast(
          (segment) => segment && segment.start_day <= day,
        ).target;
      },
      [goal, day],
    );
  expect([await week("2026-12-06"), await week("2026-12-07")]).toEqual([
    7000, 3000,
  ]);
});

test("cases 7b and 8b: a week set on Tuesday and fixed on Thursday counts from Tuesday, and undo brings both numbers back", async ({
  page: p,
}) => {
  await at(p, "01");
  await p.reload();
  await create(p, "Tuần", "30.000");
  await at(p, "03");
  await p.reload();
  await open(p).click();
  await save(p, "20.000");
  await open(p).click();
  await radio(p, "Tuần này").check();
  await save(p, "3.000");
  // Sáu ngày từ thứ Ba, không phải bốn ngày từ thứ Năm.
  await expect(p.getByText(/^Tuần này 0 trên 2\.572 tiếng/)).toBeVisible();
  await button(p, "Hoàn tác").click();
  await expect(p.getByText(/^Tuần này 0 trên 25\.715 tiếng/)).toBeVisible();
  await open(p).click();
  await expect(
    box(p).getByText("Tuần này vẫn 30.000. Đã hẹn 20.000 từ 07/12."),
  ).toBeVisible();
  expect(await changes(p)).toEqual([
    [null, 20000],
    ["2026-12-01", 3000],
    ["2026-12-01", 30000],
    ["2026-12-07", 20000],
  ]);
  const ids = (await ipc(p).calls())
    .filter(({ command }) => command === "jourGoalTargetSet")
    .map(({ req }) => req.op_id);
  expect(new Set(ids).size).toBe(ids.length);
});

test("case 8: in the first week the new number counts from the day the goal was set", async ({
  page: p,
}) => {
  await create(p, "Tuần", "30.000");
  await open(p).click();
  await expect(radio(p, "Tuần này")).toBeChecked();
  await field(p).fill("3.000");
  await expect(
    line(
      box(p),
      "Tuần này theo 3.000 từ 02/12, cả tuần tính 2.143 tiếng. Các tuần đã qua giữ số cũ.",
    ),
  ).toBeVisible();
  await save(p, "3.000");
  await expect(p.getByText("Tuần này 0 trên 2.143 tiếng")).toBeVisible();
  expect(await changes(p)).toEqual([["2026-12-02", 3000]]);
});

test("case 8: paused days split the week, and the sentence gives the real total", async ({
  page: p,
}) => {
  await create(p, "Tuần", "7.000");
  await at(p, "08");
  await p.reload();
  await press(p, "Tạm dừng");
  await at(p, "10");
  await p.reload();
  await press(p, "Tiếp tục");
  await open(p).click();
  await radio(p, "Tuần này").check();
  await field(p).fill("3.500");
  // Thứ Hai theo 7.000, hai ngày nghỉ, bốn ngày còn lại theo 3.500: 1.000 + 2.000.
  await expect(
    line(
      box(p),
      "Tuần này theo 3.500 từ 10/12, cả tuần tính 3.000 tiếng. Các tuần đã qua giữ số cũ.",
    ),
  ).toBeVisible();
  await save(p, "3.500");
  await expect(p.getByText(/^Tuần này 0 trên 3\.000 tiếng/)).toBeVisible();
});

test("case 8: a pause and resume on one day, which the week does not show, still lets the number through", async ({
  page: p,
}) => {
  await create(p, "Tuần", "7.000");
  await at(p, "08");
  await p.reload();
  await press(p, "Tạm dừng");
  await press(p, "Tiếp tục");
  await at(p, "09");
  await p.reload();
  await open(p).click();
  await radio(p, "Tuần này").check();
  await save(p, "3.500");
  // Lõi chỉ nhận từ ngày đoạn đang áp bắt đầu: thông báo nói đúng ngày đó.
  await expect(toast(p)).toContainText("áp từ 08/12.");
  expect(await changes(p)).toEqual([
    ["2026-12-07", 3500],
    ["2026-12-08", 3500],
  ]);
  await button(p, "Hoàn tác").click();
  await expect(p.getByText(/^Tuần này 0 trên 7\.000 tiếng/)).toBeVisible();
});

test("case 7: a paused goal takes the new number when it resumes", async ({
  page: p,
}) => {
  await create(p, "Ngày", "800");
  await press(p, "Tạm dừng");
  await open(p).click();
  await radio(p, "Hôm nay").check();
  await field(p).fill("500");
  await expect(
    line(box(p), "Mục tiêu đang tạm dừng. Bấm Tiếp tục là theo 500."),
  ).toBeVisible();
  await save(p, "500");
  await press(p, "Tiếp tục");
  await expect(line(p, "Hôm nay 0 trên 500 tiếng")).toBeVisible();
});

test("saving without a change sends nothing, and the same number only drops the schedule", async ({
  page: p,
}) => {
  await create(p, "Ngày", "800");
  await open(p).click();
  await button(box(p), "Lưu").click();
  await expect(box(p)).toHaveCount(0);
  expect(await changes(p)).toEqual([]);
  await open(p).click();
  await radio(p, "Ngày mai").check();
  await save(p, "900");
  await open(p).click();
  await radio(p, "Hôm nay").check();
  await save(p, "800");
  await expect(toast(p)).toContainText(
    "Đã bỏ lần hẹn, giữ 800 tiếng mỗi ngày.",
  );
  await open(p).click();
  await expect(box(p).getByText(/Đã hẹn/)).toHaveCount(0);
});

test("case 10: a lost reply keeps the choice and sends the same change again", async ({
  page: p,
}) => {
  await create(p, "Ngày", "800");
  await ipc(p).fail("jourGoalTargetSet", 1, "op.timeout", { after: true });
  await open(p).click();
  await field(p).fill("500");
  await button(box(p), "Lưu").click();
  await expect(button(box(p), "Thử lại")).toBeVisible();
  await expect(radio(p, "Hôm nay")).toBeChecked();
  await expect(radio(p, "Hôm nay")).toBeDisabled();
  await button(box(p), "Thử lại").click();
  await expect(line(p, "Hôm nay 0 trên 500 tiếng")).toBeVisible();
  const sent = (await ipc(p).calls())
    .filter(({ command }) => command === "jourGoalTargetSet")
    .map(({ req }) => req);
  expect(sent).toHaveLength(2);
  expect(sent[1]).toEqual(sent[0]);
});

for (const width of [1100, 1440])
  test(`the choice works by keyboard and nothing spills at ${width} px`, async ({
    page: p,
  }) => {
    await p.setViewportSize({ width, height: 720 });
    await create(p, "Tuần", "30.000");
    await open(p).click();
    await expect(field(p)).toBeFocused();
    await p.keyboard.type("3000");
    await p.keyboard.press("Tab");
    await expect(radio(p, "Tuần này")).toBeFocused();
    await p.keyboard.press("ArrowRight");
    await expect(radio(p, "Tuần sau")).toBeChecked();
    const [story, group, hint] = await Promise.all(
      [
        box(p).locator("p").first(),
        box(p).getByRole("radiogroup", { name: "Áp từ" }),
        box(p).getByText(/^Tuần này vẫn/),
      ].map((item) => item.boundingBox()),
    );
    const input = await field(p).boundingBox();
    expect(story.y + story.height).toBeLessThanOrEqual(input.y);
    expect(input.y + input.height).toBeLessThanOrEqual(group.y);
    expect(group.y + group.height).toBeLessThanOrEqual(hint.y);
    expect(
      await box(p).evaluate(
        (d) =>
          d.scrollWidth <= d.clientWidth && d.scrollHeight <= d.clientHeight,
      ),
    ).toBe(true);
  });
