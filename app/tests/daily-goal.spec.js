// nhóm: journey
// Nghiệm thu P-E07 trên màn thật với cầu mẫu.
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
const field = (p) => p.getByLabel("Số tiếng mỗi ngày");
const today = (p) => p.getByText(/Hôm nay [\d.]+ trên/);
const focus = (p) => p.evaluate(() => window.dispatchEvent(new Event("focus")));
const tomorrow = async (p) => {
  await p.clock.setFixedTime(new Date("2026-12-02T00:01:00+07:00"));
  await focus(p);
};
const faults = (p, items) =>
  p.addInitScript((faults) => {
    globalThis.lilikanSample = { calls: [], held: [], faults };
  }, items);
const progress = (value, status = "measured", callNumber = 1) => ({
  command: "jourGoalProgressGet",
  callNumber,
  patch: {
    target: 800,
    days: [{ day: "2026-12-01", segment_target: 800, status, value }],
  },
});
// Mục tiêu đặt hôm nay chọn sẵn «Hôm nay» (P-U13); các ca ở đây xem lần hẹn sang ngày mai.
const tomorrowOnly = async (p) => {
  const later = p.getByRole("radio", { name: "Ngày mai", exact: true });
  if ((await later.count()) > 0) await later.check();
};
const submit = async (p, text) => {
  await open(p).click();
  await expect(field(p)).toBeVisible();
  await tomorrowOnly(p);
  await field(p).fill(text);
  await button(p, "Lưu").click();
};
const save = async (p, text) => {
  // Chờ lượt ghi mới xong. Không lấy thông báo Hoàn tác của lượt trước làm mốc.
  const writes = async () =>
    (await ipc(p).calls()).filter(
      (c) =>
        c.done && ["jourGoalCreate", "jourGoalTargetSet"].includes(c.command),
    ).length;
  const before = await writes();
  await submit(p, text);
  await expect.poll(writes).toBe(before + 1);
  await expect(p.getByRole("dialog")).toHaveCount(0);
  await expect(open(p)).toBeEnabled();
  await expect(button(p, "Hoàn tác")).toBeVisible();
};
const undo = (p) => button(p, "Hoàn tác").click();
test.use({ timezoneId: "Asia/Ho_Chi_Minh" });
test.beforeEach(async ({ page: p }) => {
  await p.addInitScript(installSampleHook);
  await p.clock.setFixedTime(new Date("2026-12-01T23:59:00+07:00"));
});

test("daily goal survives reopening, advances and restores", async ({
  page: p,
}) => {
  await faults(p, [progress(320)]);
  await p.goto(url);
  await save(p, "800");
  await expect(today(p)).toHaveText("Hôm nay 320 trên 800 tiếng");
  const [create] = await calls(p, "jourGoalCreate");
  expect(create).toMatchObject({
    start_day: "2026-12-01",
    scope: { story },
    measure: "words",
    period: "day",
    target: 800,
    pin: true,
  });
  expect(await calls(p, "jourGoalProgressGet")).toContainEqual({
    goal_id: create.op_id,
    day: create.start_day,
    tz_offset_min: 420,
  });
  await p.reload();
  await save(p, "1.000");
  await p.reload();
  await open(p).click();
  await expect(
    p.getByText("Hôm nay vẫn 800. Đã hẹn 1.000 từ 02/12."),
  ).toBeVisible();
  await button(p, "Hủy").click();
  await tomorrow(p);
  await expect(today(p)).toHaveText("Hôm nay 0 trên 1.000 tiếng");
  await open(p).click();
  await button(p, "Bỏ mục tiêu").click();
  await expect(today(p)).toHaveCount(0);
  await undo(p);
  await expect(today(p)).toHaveText("Hôm nay 0 trên 1.000 tiếng");
  expect((await calls(p, "jourGoalRestore"))[0].goal_id).toBe(create.op_id);
});

test("replaces and cancels the waiting target and undoes the previous schedule", async ({
  page: p,
}) => {
  await p.goto(url);
  for (const n of ["800", "1000", "1200"]) await save(p, n);
  await open(p).click();
  await expect(field(p)).toHaveValue("1.200");
  await button(p, "Hủy").click();
  await undo(p);
  await open(p).click();
  await expect(field(p)).toHaveValue("1.000");
  await button(p, "Hủy").click();
  await save(p, "800");
  await open(p).click();
  await expect(field(p)).toHaveValue("800");
  await expect(p.getByText(/Hôm nay vẫn/)).toHaveCount(0);
  expect(
    (await calls(p, "jourGoalTargetSet")).map((r) => [
      r.effective_day,
      r.target,
    ]),
  ).toEqual([1000, 1200, 1000, 800].map((n) => [null, n]));
});

for (const kind of ["create", "update", "archive"])
  test("undo after midnight " + kind, async ({ page: p }) => {
    await p.goto(url);
    await save(p, "800");
    if (kind === "update") await save(p, "1000");
    if (kind === "archive") {
      await open(p).click();
      await button(p, "Bỏ mục tiêu").click();
      await expect(today(p)).toHaveCount(0);
    }
    await tomorrow(p);
    await undo(p);
    const cmd = { create: "Archive", update: "TargetSet", archive: "Restore" }[
      kind
    ];
    await expect
      .poll(async () => (await calls(p, "jourGoal" + cmd)).at(-1)?.today)
      .toBe("2026-12-02");
    if (kind === "update") {
      await expect(today(p)).toContainText("trên 1.000 tiếng");
      await expect(p.locator("[data-toast]")).toContainText("03/12");
      expect((await calls(p, "jourGoalTargetSet")).at(-1)).toMatchObject({
        target: 800,
        effective_day: null,
      });
    } else if (kind === "create") await expect(today(p)).toHaveCount(0);
    else await expect(today(p)).toContainText("trên 800 tiếng");
  });

for (const code of ["op.timeout", "internal.bug", "db.busy"])
  test("retry keeps the committed creation " + code, async ({ page: p }) => {
    await p.goto(url);
    await ipc(p).fail("jourGoalCreate", 1, code, { after: true });
    await submit(p, "1.000");
    await expect(field(p)).toBeDisabled();
    await expect(field(p)).toHaveValue("1.000");
    await tomorrow(p);
    await button(p, "Thử lại").click();
    await expect(today(p)).toContainText("trên 1.000 tiếng");
    // Focus có thể hiện số đã ghi trước khi Thử lại gửi yêu cầu.
    await expect.poll(() => calls(p, "jourGoalCreate")).toHaveLength(2);
    const req = await calls(p, "jourGoalCreate");
    expect(req).toEqual([req[0], req[0]]);
    const stored = await p.evaluate(() =>
      JSON.parse(sessionStorage.getItem("lilikan.sample")),
    );
    expect(stored.goals).toHaveLength(1);
    expect(stored.goalPins).toEqual([req[0].op_id]);
  });

test("cancel after lost reply reloads the committed goal", async ({
  page: p,
}) => {
  await p.goto(url);
  await ipc(p).fail("jourGoalCreate", 1, "op.timeout", { after: true });
  await submit(p, "800");
  await expect(field(p)).toBeDisabled();
  await p.keyboard.press("Escape");
  await expect(today(p)).toContainText("trên 800 tiếng");
});
test("validation and definite rejection preserve editable input", async ({
  page: p,
}) => {
  await p.goto(url);
  await open(p).click();
  for (const value of ["1.00", "0", "chữ"]) {
    await field(p).fill(value);
    await field(p).press("Enter");
    await expect(field(p)).toHaveAttribute("aria-invalid", "true");
  }
  expect(await calls(p, "jourGoalCreate")).toEqual([]);
  await ipc(p).fail("jourGoalCreate", 1, "input.invalid");
  await field(p).fill("1000");
  await field(p).press("Enter");
  await expect(field(p)).toHaveValue("1000");
  await expect(field(p)).toBeEnabled();
  await expect(field(p)).toHaveAttribute("aria-invalid", "true");
  await field(p).fill("900");
  await button(p, "Lưu").click();
  await expect(today(p)).toContainText("trên 900 tiếng");
  const [a, b] = await calls(p, "jourGoalCreate");
  expect(a.op_id).not.toBe(b.op_id);
});

for (const [status, label] of Object.entries({
  measured: "Đã đạt mục tiêu hôm nay: 800 trên 800 tiếng",
  recording_off: "Mục tiêu tạm dừng do tắt theo dõi",
  partially_unmeasured: "Hôm nay chưa đo đủ",
  unmeasured: "Hôm nay chưa đo đủ",
  paused: "Mục tiêu đang tạm dừng",
})) {
  test("rereads on same day focus " + status, async ({ page: p }) => {
    await faults(p, [progress(status === "measured" ? 800 : null, status, 2)]);
    await p.goto(url);
    await save(p, "800");
    await expect(today(p)).toHaveText("Hôm nay 0 trên 800 tiếng");
    await focus(p);
    await expect(p.getByText(label, { exact: true })).toBeVisible();
    await expect(today(p)).toHaveCount(0);
  });
}

test("empty sessions, story filter and geometry at 840px", async ({
  page: p,
}) => {
  await p.setViewportSize({ width: 840, height: 720 });
  // Cả Truyện lẫn mọi phạm vi đều chưa có phiên nào (P-F49, ca 3).
  const blank = { command: "jourSessionList", patch: { sessions: [] } };
  await faults(p, [blank, blank]);
  await p.goto(url);
  await save(p, "800");
  const box = async (l) => {
    await expect(l).toBeVisible();
    return l.boundingBox();
  };
  const line = await box(today(p)),
    empty = await box(p.getByText("Chưa có phiên được ghi.", { exact: true }));
  expect(line.y + line.height).toBeLessThanOrEqual(empty.y);
  const goal = await box(open(p)),
    back = await box(button(p.locator("header"), "Quay lại Truyện"));
  expect(goal.x + goal.width).toBeLessThanOrEqual(back.x);
  expect(back.x + back.width).toBeLessThanOrEqual(840);
  await open(p).click();
  const dialog = p.getByRole("dialog");
  // P-B72 dùng Dialog medium và chiều cao trường theo token điều khiển.
  expect((await box(dialog)).width).toBe(480);
  expect((await box(field(p))).height).toBeGreaterThanOrEqual(32);
  const cancel = await box(button(p, "Hủy")),
    saveBox = await box(button(p, "Lưu"));
  expect(saveBox.x - cancel.x - cancel.width).toBeCloseTo(8);
  expect(
    await dialog.evaluate((d) => d.scrollWidth <= d.clientWidth),
  ).toBeTruthy();
  await p.keyboard.press("Escape");
  await p.getByRole("combobox", { name: "Phạm vi" }).click();
  await p.getByRole("option", { name: /Quyển/ }).first().click();
  await expect(today(p)).toHaveCount(0);
});

for (const command of ["jourGoalList", "jourGoalProgressGet"])
  test("separate goal failure " + command, async ({ page: p }) => {
    await p.goto(url);
    await save(p, "800");
    await expect(today(p)).toBeVisible();
    await ipc(p).fail(command, (await calls(p, command)).length + 1, "db.busy");
    await focus(p);
    await expect(button(p, "Thử lại")).toBeVisible();
    await expect(p.getByRole("tabpanel")).toContainText("Cầu Bến Gió");
    await p.getByRole("tab", { name: "Cột mốc" }).click();
    await expect(button(p, "Tạo cột mốc…")).toBeEnabled();
    // HD-419: câu lỗi, «Thử lại» và lý do nút mờ có ở cả mục khác.
    await expect(p.getByText("Không đọc được mục tiêu viết.")).toBeVisible();
    await expect(open(p)).toBeDisabled();
    await expect(p.getByTitle("Không đọc được mục tiêu viết.")).toHaveCount(1);
    await p.getByRole("tab", { name: "Phiên", exact: true }).click();
    await button(p, "Thử lại").click();
    await expect(today(p)).toBeVisible();
  });

const goal = {
  goal_id: "a",
  measure: "words",
  scope: { story },
  period: "day",
  state: "active",
  target: 800,
  waiting: null,
  pinned: true,
  created_utc_ms: 0,
};
test("counts only the goals of this story", async ({ page: p }) => {
  const goals = [
    goal,
    { ...goal, goal_id: "b" },
    { ...goal, goal_id: "c", scope: { story: workspace.stories[1].story_id } },
  ];
  await faults(
    p,
    [1, 2].map((callNumber) => ({
      command: "jourGoalList",
      callNumber,
      patch: { goals },
    })),
  );
  await p.goto(url);
  await open(p).click();
  await expect(
    p.getByText("Truyện này đang có 2 mục tiêu, chưa sửa được ở đây"),
  ).toBeVisible();
  await expect(button(p, "Mở Hành trình viết › Mục tiêu")).toHaveCount(0);
  await expect(today(p)).toHaveCount(0);
  expect(await calls(p, "jourGoalProgressGet")).toHaveLength(0);
});
for (const disabled of ["off", "read-only"])
  test("keeps progress when " + disabled, async ({ page: p }) => {
    await p.goto(url);
    await save(p, "800");
    await expect(today(p)).toBeVisible();
    if (disabled === "off")
      await faults(p, [
        {
          command: "cfgScopeGet",
          patch: { features: { "jour.goal": { value: false } } },
        },
      ]);
    if (disabled === "off") await p.reload();
    else await p.goto(url.replace("/#", "/?vault=read-only#"));
    await expect(open(p)).toBeDisabled();
    await expect(today(p)).toBeVisible();
  });

// Nghiệm thu P-F51 phần 2, ca 5b, 5d: có số thì giữ số kèm «đo một phần»; cả ngày tắt ghi thì nói vì sao.
for (const [status, value, text] of [
  ["partially_unmeasured", 200, "Hôm nay 200 trên 800 tiếng · đo một phần"],
  [
    "partially_unmeasured",
    900,
    "Đã đạt mục tiêu hôm nay: 900 trên 800 tiếng · đo một phần",
  ],
  ["partially_unmeasured", null, "Hôm nay chưa đo đủ"],
  ["recording_off", null, "Mục tiêu tạm dừng do tắt theo dõi"],
])
  test(`today's line for ${status} with ${value}`, async ({ page: p }) => {
    await faults(p, [progress(value, status, 1)]);
    await p.goto(url);
    await save(p, "800");
    await expect(p.getByText(text, { exact: true })).toBeVisible();
  });

test("an older progress reply cannot overwrite the latest focus", async ({
  page: p,
}) => {
  await faults(p, [
    { ...progress(20, "measured", 2), hold: true },
    progress(320, "measured", 3),
  ]);
  await p.goto(url);
  await save(p, "800");
  await expect(today(p)).toBeVisible();
  await focus(p);
  await expect
    .poll(() => ipc(p).held())
    .toContainEqual({ command: "jourGoalProgressGet", callNumber: 2 });
  await focus(p);
  await expect(today(p)).toHaveText("Hôm nay 320 trên 800 tiếng");
  await ipc(p).release("jourGoalProgressGet", 2);
  await expect
    .poll(async () =>
      (await ipc(p).calls()).filter(
        (c) => c.command === "jourGoalProgressGet" && c.done,
      ),
    )
    .toHaveLength(3);
  await expect(today(p)).toHaveText("Hôm nay 320 trên 800 tiếng");
});

test("midnight refreshes without window focus", async ({ page: p }) => {
  await p.clock.install({ time: new Date("2026-12-01T23:58:00+07:00") });
  await p.clock.pauseAt(new Date("2026-12-01T23:59:00+07:00"));
  await p.goto(url);
  await expect(open(p)).toBeEnabled();
  await p.clock.fastForward(60000);
  await expect
    .poll(async () => (await calls(p, "jourGoalList")).at(-1)?.today)
    .toBe("2026-12-02");
});

test("closing an uncertain creation blocks another create until the list returns", async ({
  page: p,
}) => {
  await p.goto(url);
  await ipc(p).fail("jourGoalCreate", 1, "op.timeout", { after: true });
  await submit(p, "800");
  await expect(field(p)).toBeDisabled();
  await ipc(p).hold("jourGoalList", 2);
  await button(p, "Hủy").click();
  await expect
    .poll(() => ipc(p).held())
    .toContainEqual({ command: "jourGoalList", callNumber: 2 });
  await expect(open(p)).toBeDisabled();
  await ipc(p).release("jourGoalList", 2);
  await expect(today(p)).toHaveText("Hôm nay 0 trên 800 tiếng");
  await open(p).click();
  await expect(button(p, "Bỏ mục tiêu")).toBeVisible();
});

test("live dialog points to sessions for today's count", async ({
  page: p,
}) => {
  await p.goto(url);
  await open(p).click();
  await expect(p.getByRole("dialog")).toContainText(
    "Số hôm nay hiện ở mục Phiên",
  );
});

// B1: chỉ danh sách mới nhất sau ghi mới được phép mở hộp.
for (const operation of ["create", "restore", "latest first", "failed read"]) {
  test("B1 focus during " + operation, async ({ page: p }) => {
    await p.goto(url);
    await expect(open(p)).toBeEnabled();
    if (operation === "restore") {
      await save(p, "800");
      await open(p).click();
      await button(p, "Bỏ mục tiêu").click();
      await expect(today(p)).toHaveCount(0);
      await expect(open(p)).toBeEnabled();
    }
    const bridge = ipc(p),
      cmd = "jourGoalList";
    const first = (await calls(p, cmd)).length + 1;
    const last = first + 1;
    await bridge.hold(cmd, first);
    if (operation === "failed read")
      await bridge.fail(cmd, last, "db.busy", { hold: true });
    else await bridge.hold(cmd, last);
    if (operation === "restore") await undo(p);
    else await submit(p, "800");
    const held = (callNumber) =>
      expect
        .poll(() => bridge.held())
        .toContainEqual({ command: cmd, callNumber });
    await held(first);
    await focus(p);
    await held(last);
    const release = async (n) => {
      await bridge.release(cmd, n);
      await expect
        .poll(
          async () =>
            (await bridge.calls()).find(
              (c) => c.command === cmd && c.callNumber === n,
            )?.done,
        )
        .toBe(true);
    };
    if (operation === "latest first") await release(last);
    await release(first);
    if (operation !== "latest first") {
      await expect(open(p)).toBeDisabled();
      await bridge.release(cmd, last);
    }
    if (operation === "failed read") {
      await expect(button(p, "Thử lại")).toBeVisible();
      await expect(open(p)).toBeDisabled();
      await button(p, "Thử lại").click();
    }
    await expect(today(p)).toHaveText("Hôm nay 0 trên 800 tiếng");
    await save(p, "900");
    expect(await calls(p, "jourGoalCreate")).toHaveLength(1);
    expect(await calls(p, "jourGoalTargetSet")).toMatchObject([
      { target: 900, effective_day: null },
    ]);
    await open(p).click();
    await expect(
      p.getByText("Hôm nay vẫn 800. Đã hẹn 900 từ 02/12."),
    ).toBeVisible();
  });
}
test("open dialog across midnight confirms the new schedule", async ({
  page: p,
}) => {
  await p.goto(url);
  await save(p, "800");
  await save(p, "1000");
  await open(p).click();
  await field(p).fill("800");
  await tomorrow(p);
  await expect(field(p)).toHaveValue("800");
  await button(p, "Lưu").click();
  await expect(p.locator("[data-toast]")).toContainText(
    "Đã hẹn 800 tiếng mỗi ngày từ 03/12.",
  );
  await open(p).click();
  await expect(
    p.getByText("Hôm nay vẫn 1.000. Đã hẹn 800 từ 03/12."),
  ).toBeVisible();
});

// HD-417: ô có sẵn «800»; gõ 1000 phải thay số, không nối thành 8.001.000.
test("typing in the opened goal dialog replaces the suggested number", async ({
  page: p,
}) => {
  await p.goto(url);
  await open(p).click();
  await expect(field(p)).toBeFocused();
  await p.keyboard.type("1000");
  await expect(field(p)).toHaveValue("1000");
  await p.keyboard.press("Enter");
  await expect
    .poll(async () => (await calls(p, "jourGoalCreate"))[0]?.target)
    .toBe(1000);
});

// HD-419: nút mờ nói lý do khi kho chỉ đọc.
test("a disabled goal button explains the read-only vault", async ({
  page: p,
}) => {
  await p.goto(url.replace("/#", "/?vault=read-only#"));
  await expect(open(p)).toBeDisabled();
  // Nút ghi chú ở hàng phiên cũng mang câu này (P-F49, ca 11).
  await expect(
    p.getByTitle(/^Kho đang mở chỉ đọc/).filter({ has: open(p) }),
  ).toBeVisible();
});
