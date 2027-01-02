// nhóm: journey, settings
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

const COUNTED =
  "Tính lúc gõ và sửa. Ngừng tay quá 3 phút thì khoảng đó không tính.";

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
  await expect(p.getByText("Tuần này 0 trên 2.143 tiếng")).toBeVisible();
});

// P-G98, ca 9b: phút của buổi đang viết được cộng ngay như ở Sản lượng, nên hộp không còn câu «cộng sau khi kết thúc».
test("case 2b: a minutes goal no longer waits for the open session", async ({
  page: p,
}) => {
  await p.goto(url);
  await open(p).click();
  await pick(p, "Phút");
  await pick(p, "Tuần");
  await expect(box(p).getByText(COUNTED)).toBeVisible();
  await expect(box(p).getByText(/Buổi đang viết/)).toHaveCount(0);
  await box(p).getByLabel("Số phút mỗi tuần").fill("600");
  await button(box(p), "Lưu").click();
  await expect(p.getByText("Tuần này 0 trên 429 phút")).toBeVisible();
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
  await expect(p.getByText("Tuần này 0 trên 2.143 tiếng")).toBeVisible();
  await expect(p.getByText("Hôm nay 0 trên 800 tiếng")).toHaveCount(0);
  await button(p, "Hoàn tác").click();
  await expect(p.getByText("Hôm nay 0 trên 800 tiếng")).toBeVisible();
  await expect(p.getByText("Tuần này 0 trên 2.143 tiếng")).toHaveCount(0);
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
  await expect(p.getByText("Tuần này 0 trên 2.143 tiếng")).toBeVisible();
  const weekly = (await calls(p, "jourGoalCreate")).filter(
    ({ period }) => period === "week",
  );
  expect(new Set(weekly.map(({ op_id }) => op_id)).size).toBe(1);
});

// Duyệt vòng 1 #1714: đổi cách đo là đặt mục tiêu mới rồi bỏ mục tiêu cũ. Hỏng giữa chừng mà bỏ cuộc thì còn đúng
// mục tiêu cũ, không để hai mục tiêu làm hộp khóa.
const WEEKLY = "Tuần này 0 trên 2.143 tiếng";
const kept = (p) =>
  p.evaluate(() =>
    JSON.parse(sessionStorage.getItem("lilikan.sample"))
      .goals.filter(({ state }) => state !== "archived")
      .map(({ measure, period, state }) => [measure, period, state]),
  );
const switchToMinutes = async (p) => {
  await open(p).click();
  await pick(p, "Phút");
  await box(p).getByLabel("Số phút mỗi tuần").fill("600");
  await button(box(p), "Lưu").click();
};
const reopensNormally = async (p) => {
  await open(p).click();
  await expect(box(p).getByLabel("Số tiếng mỗi tuần")).toHaveValue("3.000");
  await expect(box(p).getByText("đang có 2 mục tiêu")).toHaveCount(0);
};

for (const [name, command, code, extras] of [
  ["the old goal is busy", "jourGoalArchive", "db.busy", {}],
  [
    "the archive reply is lost",
    "jourGoalArchive",
    "op.timeout",
    { after: true },
  ],
  ["the create reply is lost", "jourGoalCreate", "op.timeout", { after: true }],
  ["the create never arrived", "jourGoalCreate", "op.timeout", {}],
])
  test(`case 9: giving up a switch keeps only the old goal when ${name}`, async ({
    page: p,
  }) => {
    await p.goto(url);
    await setWeekly(p, "3000");
    await expect(p.getByText(WEEKLY)).toBeVisible();
    const sent = (await calls(p, command)).length;
    await ipc(p).fail(command, sent + 1, code, extras);
    await switchToMinutes(p);
    await expect(button(box(p), "Thử lại")).toBeVisible();
    await button(box(p), "Hủy").click();
    await expect(open(p)).toBeEnabled();
    await expect(p.getByText(WEEKLY)).toBeVisible();
    await expect.poll(() => kept(p)).toEqual([["words", "week", "active"]]);
    await expect(p.getByRole("alert")).toHaveCount(0);
    await reopensNormally(p);
  });

test("case 9: a refused archive during a switch says why and keeps only the old goal", async ({
  page: p,
}) => {
  await p.goto(url);
  await setWeekly(p, "3000");
  await ipc(p).fail("jourGoalArchive", 1, "db.integrity");
  await switchToMinutes(p);
  await expect.poll(() => calls(p, "jourGoalArchive")).toHaveLength(2);
  await expect.poll(() => kept(p)).toEqual([["words", "week", "active"]]);
  await expect(p.getByText(WEEKLY)).toBeVisible();
  await expect(
    box(p).getByText("Dữ liệu trong kho có chỗ không khớp.", { exact: false }),
  ).toBeVisible();
  // Hộp ở lại với điều đã nhập; gửi lại là một mục tiêu mới (phiếu P-F95, ca 1).
  const minutes = box(p).getByLabel("Số phút mỗi tuần");
  await expect(minutes).toHaveValue("600");
  await expect(minutes).toBeEnabled();
  await button(box(p), "Hủy").click();
  await reopensNormally(p);
});

test("case 9: giving up a switch leaves a paused goal paused", async ({
  page: p,
}) => {
  await p.goto(url);
  await setWeekly(p, "3000");
  await open(p).click();
  await button(box(p), "Tạm dừng").click();
  await expect(p.getByText("Mục tiêu đang tạm dừng")).toBeVisible();
  await ipc(p).fail("jourGoalArchive", 1, "db.busy");
  await switchToMinutes(p);
  await button(box(p), "Hủy").click();
  await expect.poll(() => kept(p)).toEqual([["words", "week", "paused"]]);
  await expect(p.getByText("Mục tiêu đang tạm dừng")).toBeVisible();
});

test("the trip week: pause, no missed line, then resume", async ({
  page: p,
}) => {
  await p.goto(url);
  await setWeekly(p, "3000");
  await open(p).click();
  await button(box(p), "Tạm dừng").click();
  await expect(p.getByText("Mục tiêu đang tạm dừng")).toBeVisible();
  await expect(p.getByText("Tuần này 0 trên 2.143 tiếng")).toHaveCount(0);
  await open(p).click();
  await expect(button(box(p), "Tạm dừng")).toHaveCount(0);
  await button(box(p), "Tiếp tục").click();
  await expect(p.getByText("Tuần này 0 trên 2.143 tiếng")).toBeVisible();
  expect(
    (await calls(p, "jourGoalPausedSet")).map(({ paused }) => paused),
  ).toEqual([true, false]);
});

test("case 5: a new weekly number waits for Monday", async ({ page: p }) => {
  await p.goto(url);
  await setWeekly(p, "3000");
  await open(p).click();
  await pick(p, "Tuần sau");
  await box(p).getByLabel("Số tiếng mỗi tuần").fill("2000");
  await button(box(p), "Lưu").click();
  await expect(
    p.getByText("Đã hẹn 2.000 tiếng mỗi tuần từ 07/12."),
  ).toBeVisible();
  await expect(p.getByText("Tuần này 0 trên 2.143 tiếng")).toBeVisible();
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
              { ...day(0, "measured", 0), day: "2026-11-30" },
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

const line = (p) => p.getByText(/^Tuần này \d/);
const at = (p, day) =>
  p.clock.setFixedTime(new Date(`2026-12-${day}T10:00:00+07:00`));

test("case 5e: a weekly goal set on Friday says the week is counted from Friday", async ({
  page: p,
}) => {
  await at(p, 18);
  await p.goto(url);
  await open(p).click();
  const note = box(p).getByText("Tuần này tính từ hôm nay", { exact: false });
  await pick(p, "Tuần");
  await expect(note).toHaveCount(0);
  await box(p).getByLabel("Số tiếng mỗi tuần").fill("3000");
  await expect(note).toHaveText(
    "Tuần này tính từ hôm nay, 1.286 tiếng cho 3 ngày. Từ 21/12 là 3.000.",
  );
  await pick(p, "Ngày");
  await expect(note).toHaveCount(0);
  await pick(p, "Tuần");
  await button(box(p), "Lưu").click();
  await expect(line(p)).toHaveText(
    "Tuần này 0 trên 1.286 tiếng · tuần đầu, tính từ 18/12",
  );
  await at(p, 21);
  await p.reload();
  await expect(line(p)).toHaveText("Tuần này 0 trên 3.000 tiếng");
});

test("case 5e: on Monday the week is whole; three paused days are named", async ({
  page: p,
}) => {
  await at(p, 14);
  await p.goto(url);
  await open(p).click();
  await pick(p, "Tuần");
  await box(p).getByLabel("Số tiếng mỗi tuần").fill("3000");
  await expect(
    box(p).getByText("Tuần này tính từ hôm nay", { exact: false }),
  ).toHaveCount(0);
  await button(box(p), "Lưu").click();
  await expect(line(p)).toHaveText("Tuần này 0 trên 3.000 tiếng");
  await at(p, 15);
  await p.reload();
  await open(p).click();
  await button(box(p), "Tạm dừng").click();
  await expect(p.getByText("Mục tiêu đang tạm dừng")).toBeVisible();
  await at(p, 18);
  await p.reload();
  await open(p).click();
  await button(box(p), "Tiếp tục").click();
  await expect(line(p)).toHaveText(
    "Tuần này 0 trên 1.715 tiếng · đã trừ 3 ngày tạm dừng",
  );
});

test("cases 2c, 5f: the dialog says how minutes and words are counted", async ({
  page: p,
}) => {
  await p.goto(url);
  await open(p).click();
  // MD-427: cả tiếng lẫn phút đều nói chữ ở Wiki không tính và xem ở đâu.
  const typed = box(p).getByText(
    "Chỉ tính chữ gõ ở bản thảo và Chương. Chữ ở hồ sơ Wiki xem ở Sản lượng.",
    { exact: true },
  );
  await expect(typed).toBeVisible();
  await expect(box(p).getByText(COUNTED)).toHaveCount(0);
  await pick(p, "Phút");
  await expect(box(p).getByText(COUNTED)).toBeVisible();
  await expect(typed).toBeVisible();
});

test("cases 2c, 5f: the output help says the same and explains a zero", async ({
  page: p,
}) => {
  await p.goto(url);
  await p.getByRole("tab", { name: "Sản lượng", exact: true }).click();
  await button(p, "Chi tiết cách đọc").click();
  await expect(p.getByText(COUNTED, { exact: false })).toBeVisible();
  await expect(
    p.getByText(
      "0 là đã đo mà không gõ thêm; chữ dán hay nhập từ tệp không tính.",
      { exact: false },
    ),
  ).toBeVisible();
});

// Ca 5g: lõi im lặng. Giữ câu trả lời rồi tua đồng hồ quá hạn chờ.
const silence = async (p, command, callNumber = 1) => {
  await ipc(p).hold(command, callNumber);
  return () => expect.poll(() => ipc(p).held()).toHaveLength(1);
};
const DEADLINE = 15_000;
const retry = (p) => button(p, "Thử lại");

test.describe("case 5g: the core stays silent", () => {
  test.beforeEach(async ({ page: p }) => {
    await p.clock.install({ time: new Date("2026-12-02T10:00:00+07:00") });
    await p.goto(url);
  });

  test("saving a goal times out and is sent again with the same op_id", async ({
    page: p,
  }) => {
    const held = await silence(p, "jourGoalCreate");
    await open(p).click();
    await button(box(p), "Lưu").click();
    await held();
    await expect(open(p)).toBeDisabled();
    await p.clock.runFor(DEADLINE);
    await retry(box(p)).click();
    await expect(p.getByText("Hôm nay 0 trên 800 tiếng")).toBeVisible();
    const sent = await calls(p, "jourGoalCreate");
    expect(sent).toHaveLength(2);
    expect(sent[1]).toEqual(sent[0]);
  });

  test("undo times out and is sent again with the same op_id", async ({
    page: p,
  }) => {
    await open(p).click();
    await button(box(p), "Lưu").click();
    await expect(p.getByText("Hôm nay 0 trên 800 tiếng")).toBeVisible();
    const held = await silence(p, "jourGoalArchive");
    await button(p, "Hoàn tác").click();
    await held();
    await p.clock.runFor(DEADLINE);
    await retry(p).click();
    await expect(p.getByText("Hôm nay 0 trên 800 tiếng")).toHaveCount(0);
    await expect(open(p)).toBeEnabled();
    const sent = await calls(p, "jourGoalArchive");
    expect(sent).toHaveLength(2);
    expect(sent[1]).toEqual(sent[0]);
  });

  test("reading goals times out and can be read again", async ({ page: p }) => {
    await expect(open(p)).toBeEnabled();
    const held = await silence(p, "jourGoalList", 2);
    await p.evaluate(() => globalThis.dispatchEvent(new Event("focus")));
    await held();
    await p.clock.runFor(DEADLINE);
    await expect(p.getByText("Không đọc được mục tiêu viết.")).toBeVisible();
    await retry(p).click();
    await expect(open(p)).toBeEnabled();
    await expect(p.getByText("Không đọc được mục tiêu viết.")).toHaveCount(0);
  });

  test("reading sessions times out inside its section and can be read again", async ({
    page: p,
  }) => {
    await expect(open(p)).toBeEnabled();
    const before = (await calls(p, "jourSessionList")).length;
    const held = await silence(p, "jourSessionList", before + 1);
    await p.getByRole("combobox", { name: "Phạm vi" }).click();
    await p.getByRole("option", { name: "Tất cả", exact: true }).click();
    await held();
    await p.clock.runFor(DEADLINE);
    await expect(p.getByText("Không đọc được nhật ký viết.")).toBeVisible();
    await expect(open(p)).toBeEnabled();
    await retry(p).click();
    await expect(p.getByText("Không đọc được nhật ký viết.")).toHaveCount(0);
    await expect(p.locator("[data-session]").first()).toBeVisible();
  });

  test("a milestone times out and is sent again with the same op_id", async ({
    page: p,
  }) => {
    await p.getByRole("tab", { name: "Cột mốc", exact: true }).click();
    const held = await silence(p, "jourMilestoneCreate");
    await button(p, "Tạo cột mốc…").click();
    await p.getByLabel("Tên cột mốc").fill("Xong nháp");
    await button(p, "Lưu cột mốc").click();
    await held();
    await p.clock.runFor(DEADLINE);
    await retry(p).click();
    await expect(p.getByText("Xong nháp").first()).toBeVisible();
    await expect(retry(p)).toHaveCount(0);
    const sent = await calls(p, "jourMilestoneCreate");
    expect(sent).toHaveLength(2);
    expect(sent[1]).toEqual(sent[0]);
  });
});
