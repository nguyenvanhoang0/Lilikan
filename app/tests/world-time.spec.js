import { expect, test } from "@playwright/test";

// Hộp Gắn thời gian và Timeline theo thời gian thế giới trên dữ liệu mẫu (phiếu P-E23).

const LAMP = "Đèn tắt bên sông";
const PROMISE = "Lời hẹn ở bến";
const HORN = "Tiếng còi ngoài cửa biển";
const MEMORY = "Chuyện cũ trong quán";
const RAFT = "Gặp ông lái đò";
const PLANNED = "Chờ nước xuống";
const READ_ONLY = "Kho đang mở chỉ đọc. Bạn vẫn xem được nhưng chưa sửa được.";

const tab = (page) => page.locator("[data-world-time]");
const axis = (page) => page.locator("[data-axis]");
const dots = (page) => page.locator("[data-dot]");
const dot = (page, name) =>
  axis(page).getByRole("button", { name: new RegExp(`· ${name},`) });
const dialog = (page) => page.getByRole("dialog");
const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const mark = (page, name) => dialog(page).getByRole("group", { name });
const field = (page, group, name) =>
  mark(page, group).getByRole("textbox", { name, exact: true });
const ending = (page) => page.locator("[data-ending]");
const row = (page, name) =>
  page.locator("[data-scene]").filter({ hasText: name });
const cell = (page, name, edge) =>
  row(page, name).getByRole("button", { name: new RegExp(`^${edge} của`) });
const unplaced = (page) => page.locator("[data-unplaced]");
const toast = (page) => page.locator("[data-toast]");

const pick = (scope, name) =>
  scope.getByRole("radio", { name, exact: true }).check();

async function open(page, query = "") {
  await page.goto(`/#/p/world-time${query ? `?${query}` : ""}`);
  await expect(tab(page)).toBeVisible();
}

async function choose(page, group, name) {
  await pick(mark(page, group), name);
}

async function fill(page, group, values) {
  for (const [name, value] of Object.entries(values))
    await field(page, group, name).fill(value);
}

async function openLamp(page) {
  await button(unplaced(page), LAMP).click();
  await expect(dialog(page)).toBeVisible();
}

const LAMP_TIME = { Năm: "1", Tháng: "10", Ngày: "13", Giờ: "22" };
const x = async (locator) => {
  const box = await locator.boundingBox();
  return box.x + box.width / 2;
};

test("sets the start with the mouse and settles the scene before it", async ({
  page,
}) => {
  await open(page);
  // «Lời hẹn ở bến» đang thiếu giờ cuối vì cảnh sau nó chưa có giờ.
  await expect(cell(page, PROMISE, "Cuối")).toHaveAttribute(
    "data-missing",
    "true",
  );
  await openLamp(page);
  await expect(field(page, "Đầu", "Ngày")).toBeFocused();
  await choose(page, "Đầu", "Lịch bến");
  await fill(page, "Đầu", LAMP_TIME);
  // Phút 400.200, cuối 400.620; câu hiện ngay khi chưa lưu.
  await expect(mark(page, "Đầu").locator("[data-echo]")).toHaveText(
    "Tức là ngày 278, 22 giờ.",
  );
  await expect(ending(page)).toHaveText(
    `Cuối lấy từ đầu cảnh sau: «${HORN}», ngày 14 tháng 10 năm 1, 5:00.`,
  );
  await button(dialog(page), "Lưu").click();
  await expect(dialog(page)).toBeHidden();
  await expect(cell(page, LAMP, "Đầu")).toHaveText("ngày 278, 22 giờ");
  await expect(cell(page, LAMP, "Cuối")).toContainText("→ ngày 279, 5 giờ");
  await expect(cell(page, PROMISE, "Cuối")).toContainText("→ ngày 278, 22 giờ");
  await expect(cell(page, PROMISE, "Cuối")).not.toHaveAttribute("data-missing");
  await expect(unplaced(page)).toBeHidden();
  // Nút đã mở hộp không còn, focus sang chấm mới của chính cảnh đó.
  await expect(dot(page, LAMP)).toBeFocused();
  await button(toast(page), "Hoàn tác").click();
  await expect(button(unplaced(page), LAMP)).toBeVisible();
  await expect(cell(page, PROMISE, "Cuối")).toHaveAttribute(
    "data-missing",
    "true",
  );
});

test("sets the start with the keyboard only", async ({ page }) => {
  await open(page);
  await button(unplaced(page), LAMP).focus();
  await page.keyboard.press("Enter");
  await expect(field(page, "Đầu", "Ngày")).toBeFocused();
  await page.keyboard.press("Shift+Tab");
  await page.keyboard.press("Shift+Tab");
  await page.keyboard.press("ArrowRight");
  await expect(field(page, "Đầu", "Năm")).toBeVisible();
  await page.keyboard.press("Tab");
  for (const value of Object.values(LAMP_TIME)) {
    await page.keyboard.type(value);
    await page.keyboard.press("Tab");
  }
  await page.keyboard.press("Enter");
  await expect(dialog(page)).toBeHidden();
  await expect(cell(page, LAMP, "Đầu")).toHaveText("ngày 278, 22 giờ");
});

test("orders dots by world time and keeps the narrative number", async ({
  page,
}) => {
  await open(page);
  await expect(dot(page, MEMORY)).toHaveText("7");
  await expect(dot(page, HORN)).toHaveText("6");
  expect(await x(dot(page, MEMORY))).toBeLessThan(await x(dot(page, HORN)));
  expect(await x(dot(page, MEMORY))).toBeLessThan(
    await x(dot(page, "Đêm trước khi đi")),
  );
  // Đã đặt cuối thì thanh đặc, suy ra thì thanh nhạt.
  await expect(page.locator("[data-bar]:not(.inferred)")).toHaveCount(1);
  await dot(page, MEMORY).focus();
  const order = [];
  for (let step = 0; step < 8; step += 1) {
    const label = await page
      .locator("[data-dot]:focus")
      .getAttribute("aria-label");
    order.push(label.split(" · ")[0]);
    await page.keyboard.press("ArrowRight");
  }
  expect(order).toEqual(["7", "1", "Cảnh dự kiến", "2", "3", "4", "6", "8"]);
  await expect(page.locator("[data-dot]:focus")).toHaveText("9");
  await page.keyboard.press("Home");
  await page.keyboard.press("Enter");
  await expect(dialog(page)).toHaveAccessibleName(`Gắn thời gian · ${MEMORY}`);
  await page.keyboard.press("Escape");
  await expect(dot(page, MEMORY)).toBeFocused();
});

test("writes the day under the first dot of each day without overlap", async ({
  page,
}) => {
  await open(page);
  const labels = page.locator("[data-axis-labels]");
  for (const day of [209, 276, 277, 278, 279])
    await expect(labels).toContainText(`ngày ${day}`);
  for (const name of ["Thời gian thế giới", "Lịch bến"]) {
    await pick(tab(page), name);
    for (const line of ["span", "b"]) {
      const boxes = await labels.locator(line).evaluateAll((nodes) =>
        nodes
          .filter((node) => node.textContent)
          .map((node) => node.getBoundingClientRect())
          .map(({ left, right }) => ({ left, right })),
      );
      for (const [index, box] of boxes.slice(1).entries())
        expect(box.left).toBeGreaterThanOrEqual(boxes[index].right);
    }
  }
});

test("stacks and counts scenes of the same minute", async ({ page }) => {
  await open(page);
  const pair = [dot(page, "Sáng trên bến"), dot(page, "Bên kia sông")];
  for (const item of pair)
    await expect(item).toHaveAccessibleName(/Cùng lúc với 1 cảnh khác\.$/);
  const [a, b] = await Promise.all(pair.map((item) => item.boundingBox()));
  expect(Math.abs(a.x + a.width / 2 - b.x - b.width / 2)).toBeLessThan(1);
  expect(a.y).toBeGreaterThanOrEqual(b.y + b.height);
});

test("reaches every scene at true scale by zooming in", async ({ page }) => {
  await open(page);
  await pick(tab(page), "Theo tỉ lệ");
  const merged = axis(page).getByRole("button", { name: /Phóng to để tách/ });
  await expect(merged.first()).toBeVisible();
  // Trước khi phóng đã không có hai chấm nào chồng nhau.
  const boxes = await dots(page).evaluateAll((nodes) =>
    nodes
      .map((node) => node.getBoundingClientRect())
      .map(({ left, right, top }) => ({ left, right, top }))
      .sort((p, q) => p.left - q.left),
  );
  for (const [index, box] of boxes.slice(1).entries())
    if (box.top === boxes[index].top)
      expect(box.left).toBeGreaterThanOrEqual(boxes[index].right);
  for (const name of [
    "Đêm trước khi đi",
    RAFT,
    "Nước dâng dưới cầu",
    PROMISE,
    HORN,
    MEMORY,
    "Bên kia sông",
  ]) {
    // Đổi cách chia khoảng thì trục về cỡ ban đầu.
    await pick(tab(page), "Đều");
    await pick(tab(page), "Theo tỉ lệ");
    // Bấm chấm gộp chứa cảnh cho tới khi cảnh có chấm riêng, rồi đi tới bằng phím.
    for (let step = 0; step < 6 && !(await dot(page, name).count()); step += 1)
      await merged.first().click();
    await dot(page, name).click();
    await expect(dialog(page)).toHaveAccessibleName(`Gắn thời gian · ${name}`);
    await page.keyboard.press("Escape");
  }
});

test("writes minutes around the origin in words", async ({ page }) => {
  await open(page);
  await openLamp(page);
  const echo = mark(page, "Đầu").locator("[data-echo]");
  const save = async (text) => {
    await button(dialog(page), "Lưu").click();
    await expect(cell(page, LAMP, "Đầu")).toHaveText(text);
    await cell(page, LAMP, "Đầu").click();
  };
  await fill(page, "Đầu", { Ngày: "1" });
  await expect(echo).toHaveText("Tức là ngày 1 tháng 1 năm 1, 0:00.");
  await save("ngày 1, 0 giờ");
  await fill(page, "Đầu", { Ngày: "2" });
  await save("ngày 2, 0 giờ");
  await button(mark(page, "Đầu"), "Trước mốc 0").click();
  await fill(page, "Đầu", { "Số ngày": "0", Phút: "1" });
  await save("trước mốc 0: 1 phút");
  await fill(page, "Đầu", { "Số ngày": "3", Giờ: "2", Phút: "" });
  await save("trước mốc 0: 3 ngày 2 giờ");
  // Lịch của bản mẫu không viết được phút trước mốc 0: báo dưới ô, đổi lại cách ghi thì phút còn nguyên.
  await choose(page, "Đầu", "Lịch bến");
  await expect(dialog(page)).toContainText(
    "Bản mẫu chỉ có lịch Âm dương năm 1–3.",
  );
  await expect(button(dialog(page), "Lưu")).toBeDisabled();
  await choose(page, "Đầu", "Thời gian thế giới");
  await expect(field(page, "Đầu", "Số ngày")).toHaveValue("3");
});

test("reports a missing day under its field and keeps the minute across ways", async ({
  page,
}) => {
  await open(page);
  await openLamp(page);
  await choose(page, "Đầu", "Lịch bến");
  await fill(page, "Đầu", { Năm: "1", Tháng: "1", Ngày: "30" });
  await expect(field(page, "Đầu", "Ngày")).toHaveAccessibleDescription(
    "Tháng 1 năm 1 chỉ có 29 ngày.",
  );
  await expect(button(dialog(page), "Lưu")).toBeDisabled();
  await fill(page, "Đầu", LAMP_TIME);
  await choose(page, "Đầu", "Thời gian thế giới");
  await expect(field(page, "Đầu", "Ngày")).toHaveValue("278");
  await expect(field(page, "Đầu", "Giờ")).toHaveValue("22");
});

const REASONS = [
  [PROMISE, `Chưa lấy được giờ cuối: cảnh sau «${LAMP}» chưa có giờ.`],
  [
    HORN,
    `Chưa lấy được giờ cuối: cảnh sau «${MEMORY}» ở ngày 3 tháng 8 năm 1, 20:10, sớm hơn cảnh này.`,
  ],
  [
    MEMORY,
    "Chưa lấy được giờ cuối: cảnh sau «Sáng trên bến» ở ngày 14 tháng 10 năm 1, 17:00, cách hơn 3 ngày.",
  ],
  ["Bên kia sông", "Chưa lấy được giờ cuối: không có cảnh sau."],
  [PLANNED, "Cảnh chưa có bản văn nên chưa lấy được giờ cuối."],
];

test("says why a blank end cannot be filled", async ({ page }) => {
  await open(page);
  for (const [name, sentence] of REASONS) {
    await cell(page, name, "Đầu").click();
    await expect(ending(page)).toHaveText(sentence);
    await page.keyboard.press("Escape");
    await expect(cell(page, name, "Đầu")).toBeFocused();
  }
  // Chỉ ba lý do ở cảnh sau mới là việc cần báo.
  await expect(page.locator("[data-missing]")).toHaveCount(3);
});

test("warns about an end before the start and still saves it", async ({
  page,
}) => {
  await open(page);
  await cell(page, RAFT, "Cuối").click();
  await expect(field(page, "Cuối", "Năm")).toBeFocused();
  await fill(page, "Cuối", { Giờ: "16" });
  await expect(ending(page)).toHaveText(
    "Cuối sớm hơn đầu. Vẫn lưu được, nhưng nên xem lại.",
  );
  await page.keyboard.press("Enter");
  await expect(row(page, RAFT)).toContainText("Cuối trước đầu");
});

test("needs a start once an end is typed", async ({ page }) => {
  await open(page);
  await openLamp(page);
  await fill(page, "Cuối", { Ngày: "5" });
  await expect(dialog(page)).toContainText("Có cuối thì phải có đầu.");
  await expect(button(dialog(page), "Lưu")).toBeDisabled();
});

test("clears a time and brings it back as it was written", async ({ page }) => {
  await open(page);
  await cell(page, HORN, "Đầu").click();
  await button(dialog(page), "Xóa giờ").click();
  await expect(button(unplaced(page), HORN)).toBeVisible();
  await expect(dot(page, HORN)).toHaveCount(0);
  await button(toast(page), "Hoàn tác").click();
  await cell(page, HORN, "Đầu").click();
  await expect(field(page, "Đầu", "Tháng")).toHaveValue("10");
  await expect(field(page, "Đầu", "Ngày")).toHaveValue("14");
});

test("shows every time by the chosen calendar", async ({ page }) => {
  await open(page);
  await pick(tab(page), "Lịch bến");
  await expect(cell(page, HORN, "Đầu")).toHaveText(
    "ngày 14 tháng 10 năm 1, 5:00",
  );
  await expect(dot(page, HORN)).toHaveAccessibleName(
    `6 · ${HORN}, ngày 14 tháng 10 năm 1, 5:00`,
  );
});

test("leaves no trace of the calendar when only world time is on", async ({
  page,
}) => {
  await open(page, "case=world_only");
  await expect(tab(page)).not.toContainText(/Lịch|lịch|tháng|Hiện theo/);
  await cell(page, RAFT, "Cuối").click();
  await expect(dialog(page)).not.toContainText(/Lịch|lịch|tháng|Cách ghi/);
  await expect(field(page, "Đầu", "Ngày")).toHaveValue("277");
  await fill(page, "Cuối", { Giờ: "19" });
  await button(dialog(page), "Lưu").click();
  await expect(row(page, RAFT)).toContainText("2 giờ 30 phút");
});

for (const [query, note] of [
  ["state=read_only", READ_ONLY],
  [
    "state=off",
    "Giờ của cảnh đang tắt ở Truyện này. Giờ đã gắn vẫn xem được, nhưng chưa gắn thêm được.",
  ],
  [
    "case=no_timeline",
    "Timeline đang tắt ở Truyện này. Giờ đã gắn vẫn xem được, nhưng chưa gắn thêm được.",
  ],
]) {
  test(`opens but does not write with ${query}`, async ({ page }) => {
    await open(page, query);
    await expect(tab(page).getByRole("status")).toHaveText(note);
    await expect(dot(page, HORN)).toBeVisible();
    await cell(page, HORN, "Đầu").click();
    await expect(dialog(page)).toContainText(note);
    await expect(button(dialog(page), "Lưu")).toBeDisabled();
    await expect(button(dialog(page), "Xóa giờ")).toBeDisabled();
    await expect(mark(page, "Đầu").getByRole("textbox").first()).toBeDisabled();
    await button(dialog(page), "Đóng").last().click();
    await expect(dialog(page)).toBeHidden();
  });
}

test("does not take ends from other scenes while Timeline is off", async ({
  page,
}) => {
  await open(page, "case=no_timeline");
  await expect(page.locator("[data-missing]")).toHaveCount(0);
  await expect(page.locator("[data-bar]")).toHaveCount(1);
  await cell(page, "Đêm trước khi đi", "Đầu").click();
  await expect(ending(page)).toHaveText(
    "Timeline đang tắt nên không lấy giờ cuối từ cảnh sau.",
  );
});

test("starts empty and shows the loading state", async ({ page }) => {
  await open(page, "state=first");
  await expect(tab(page)).toContainText("Chưa cảnh nào có giờ.");
  await button(unplaced(page), MEMORY).click();
  await fill(page, "Đầu", { Ngày: "5" });
  await button(dialog(page), "Lưu").click();
  await expect(dot(page, MEMORY)).toBeFocused();
  await open(page, "state=loading");
  await expect(tab(page).getByRole("status")).toBeVisible();
  await expect(axis(page)).toHaveCount(0);
});

test("opens one scene from the address", async ({ page }) => {
  await open(page, "scene=ba65596c-e5e7-52b3-a944-553841ec681a");
  await expect(dialog(page)).toHaveAccessibleName(`Gắn thời gian · ${LAMP}`);
});

test("Enter belongs to the input method while composing", async ({ page }) => {
  await open(page);
  await openLamp(page);
  const day = field(page, "Đầu", "Ngày");
  await day.fill("5");
  await day.dispatchEvent("keydown", {
    key: "Enter",
    isComposing: true,
    bubbles: true,
    cancelable: true,
  });
  await expect(dialog(page)).toBeVisible();
  await page.keyboard.press("Enter");
  await expect(dialog(page)).toBeHidden();
});

test("zooms around the pointer", async ({ page }) => {
  await open(page);
  const horn = dot(page, HORN);
  const box = await horn.boundingBox();
  const at = await x(horn);
  const scale = await axis(page).getAttribute("data-scale");
  await page.mouse.move(at, box.y + box.height / 2);
  await page.keyboard.down("Control");
  await page.mouse.wheel(0, -100);
  await page.keyboard.up("Control");
  await expect(axis(page)).not.toHaveAttribute("data-scale", scale);
  expect(Math.abs((await x(horn)) - at)).toBeLessThan(1);
});

test("draws only what is seen and pans both ways with 3,000 scenes", async ({
  page,
}) => {
  await open(page, "state=many");
  await expect(dots(page).first()).toBeVisible();
  expect(await dots(page).count()).toBeLessThan(60);
  expect(await page.locator("[data-scene]").count()).toBeLessThan(30);
  const first = axis(page).getByRole("button", { name: /· Cảnh 1,/ });
  const before = await first.boundingBox();
  // Bắt đầu kéo ngay trên một chấm: chấm đi theo chuột cả hai chiều, thả ra không mở hộp.
  await page.mouse.move(before.x + 13, before.y + 13);
  await page.mouse.down();
  await page.mouse.move(before.x - 17, before.y + 73, { steps: 5 });
  const after = await first.boundingBox();
  expect(after.x - before.x).toBeCloseTo(-30, 0);
  expect(after.y - before.y).toBeCloseTo(60, 0);
  await page.mouse.up();
  await expect(dialog(page)).toBeHidden();

  await pick(tab(page), "Theo tỉ lệ");
  await button(tab(page), "Phóng to").click();

  // Số đo: thời gian một khung hình khi kéo liên tục.
  const frames = await axis(page).evaluate(async (node) => {
    const box = node.getBoundingClientRect();
    const send = (type, dx) =>
      node.dispatchEvent(
        new PointerEvent(type, {
          bubbles: true,
          button: 0,
          clientX: box.left + 600 + dx,
          clientY: box.top + 20,
          pointerId: 1,
        }),
      );
    node.setPointerCapture = () => undefined;
    const frame = () => new Promise(requestAnimationFrame);
    send("pointerdown", 0);
    const times = [];
    for (let step = 1; step <= 90; step += 1) {
      const from = performance.now();
      send("pointermove", -step * 12);
      await Promise.resolve();
      node.getBoundingClientRect();
      times.push(performance.now() - from);
      await frame();
    }
    send("pointerup", 0);
    return times.sort((a, b) => a - b);
  });
  const p95 = frames[Math.floor(frames.length * 0.95)];
  test.info().annotations.push({
    type: "pan-ms",
    description: `median ${frames[45].toFixed(1)}, p95 ${p95.toFixed(1)}`,
  });
  console.log(`pan 3000 scenes: median ${frames[45]}, p95 ${p95} ms`);
  // Ngưỡng rộng để máy chậm không làm đỏ; số thật ghi ở Bàn giao.
  expect(p95).toBeLessThan(100);
});

test("keeps targets at 24 px and the page inside 1,100 px", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1100, height: 900 });
  for (const query of ["", "state=many"]) {
    await open(page, query);
    await expect(dots(page).first()).toBeVisible();
    const small = await tab(page)
      .locator("button")
      .evaluateAll((nodes) =>
        nodes
          .map((node) => node.getBoundingClientRect())
          .filter(({ width, height }) => width < 24 || height < 24)
          .map(({ width, height }) => [width, height]),
      );
    expect(small).toEqual([]);
    expect(
      await page.evaluate(
        () =>
          document.documentElement.scrollWidth <=
          document.documentElement.clientWidth,
      ),
    ).toBe(true);
  }
});
