// nhóm: library, progress, structure, toolset
// Nghiệm thu P-F18: tab trong trang Truyện. Số ca theo Bảng ca của phiếu.
import { expect, test } from "@playwright/test";
import { choices } from "./support/progress-list.js";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

const story = "00000000-0000-0000-0000-000000000010";
const home = `#/story/${story}`;
const at = (tab) => `${home}?tab=${tab}`;
const CHAPTERS = "Quyển và Chương";
const REVIEW = "Cần xử lý";
const PROGRESS = "Tiến độ";
const SCREENS = {
  [CHAPTERS]: (page) => page.locator("#story-volumes"),
  [REVIEW]: (page) => page.locator(".queue"),
  [PROGRESS]: (page) => page.getByRole("tab", { name: /Lần đăng/ }),
};

const strip = (page) => page.getByRole("tablist", { name: "Mục của Truyện" });
const tab = (page, name) => strip(page).getByRole("tab", { name, exact: true });
const button = (root, name) => root.getByRole("button", { name, exact: true });
const hash = (page) => page.evaluate(() => location.hash);
const go = (page, address) =>
  page.evaluate((next) => {
    location.hash = next;
  }, address);
const ipc = (page) => sampleIpc((run, arg) => page.evaluate(run, arg));
const frames = (page) =>
  page.evaluate(
    () =>
      new Promise((done) =>
        requestAnimationFrame(() => requestAnimationFrame(done)),
      ),
  );

async function shows(page, name, address) {
  await expect(tab(page, name)).toHaveAttribute("aria-selected", "true");
  await expect(strip(page).locator('[aria-selected="true"]')).toHaveCount(1);
  for (const [other, screen] of Object.entries(SCREENS))
    await expect(screen(page)).toHaveCount(other === name ? 1 : 0);
  if (address) await expect.poll(() => hash(page)).toBe(address);
}

async function addTarget(page) {
  await button(page, "Thêm nơi đăng").click();
  const dialog = page.getByRole("dialog");
  await dialog.getByRole("textbox").fill("Blog");
  await button(dialog, "Thêm").click();
  await expect(dialog).toHaveCount(0);
}

async function record(page, link) {
  await button(page, "Ghi lần đăng…").click();
  const dialog = page.getByRole("dialog");
  await dialog.getByRole("combobox", { name: /Chương/ }).click();
  await choices(page, /Cầu Bến Gió/).click();
  await dialog.getByLabel("Liên kết").fill(link);
  await button(dialog, "Ghi lần đăng").click();
  await expect(button(page, "Hoàn tác")).toBeVisible();
}

const flags = (value, extra = {}) => ({
  command: "cfgScopeGet",
  match: { target: { kind: "story", id: story } },
  patch: { features: { "lib.pub": { value } } },
  ...extra,
});
const fault = (page, item) =>
  page.addInitScript(
    (next) => globalThis.lilikanSample.faults.push(next),
    item,
  );

test.describe.configure({ mode: "parallel" });
test.beforeEach(async ({ page }) => {
  await page.addInitScript(installSampleHook);
});

test("P-F18 · 1 · chuột: mở Tiến độ tại chỗ, Lùi về Quyển và Chương", async ({
  page,
}) => {
  await page.goto("/" + home);
  await shows(page, CHAPTERS, home);
  const title = await page.getByRole("heading", { level: 1 }).textContent();
  await tab(page, PROGRESS).click();
  await shows(page, PROGRESS, at("progress"));
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(title);
  await expect(
    page.getByRole("heading", { name: PROGRESS, level: 2 }),
  ).toHaveCount(1);
  await expect(page.getByRole("button", { name: /^Về / })).toHaveCount(0);
  await page.goBack();
  await shows(page, CHAPTERS, home);
  await expect(tab(page, CHAPTERS)).toBeFocused();
});

test("P-F18 · 1 · bàn phím: mũi tên qua nhiều tab, Lùi đúng bấy nhiêu lần, focus ở tab", async ({
  page,
}) => {
  await page.goto("/" + home);
  await tab(page, CHAPTERS).focus();
  const before = await page.evaluate(() => history.length);
  await page.keyboard.press("ArrowRight");
  await shows(page, REVIEW, at("review-queue"));
  await expect(tab(page, REVIEW)).toBeFocused();
  await page.keyboard.press("ArrowRight");
  await shows(page, PROGRESS, at("progress"));
  await expect(tab(page, PROGRESS)).toBeFocused();
  expect(await page.evaluate(() => history.length)).toBe(before + 2);
  await page.goBack();
  await shows(page, REVIEW, at("review-queue"));
  await expect(tab(page, REVIEW)).toBeFocused();
  await page.goBack();
  await shows(page, CHAPTERS, home);
  await expect(tab(page, CHAPTERS)).toBeFocused();
});

test("P-F18 · 2, 3 · từ Kệ vào tab đầu; quay về từ màn khác thì đúng tab cũ", async ({
  page,
}) => {
  await page.goto("/" + at("progress"));
  await shows(page, PROGRESS, at("progress"));
  await page.getByRole("link", { name: "Bộ công cụ", exact: true }).click();
  await expect(strip(page)).toHaveCount(0);
  await page.goBack();
  await shows(page, PROGRESS, at("progress"));
  await page.getByRole("link", { name: "← Thư viện", exact: true }).click();
  await page.locator(`a[href="${home}"]`).first().click();
  await shows(page, CHAPTERS, home);
});

test("P-F18 · 3 · nút về của Soạn thảo mang theo tab đã đứng", async ({
  page,
}) => {
  await page.goto("/" + home);
  const doc = await page
    .locator('a[href^="#/studio/"]')
    .first()
    .getAttribute("href");
  await tab(page, REVIEW).click();
  await shows(page, REVIEW, at("review-queue"));
  await go(page, doc);
  const back = page.getByRole("link", { name: "Về Truyện", exact: true });
  await expect(back).toHaveAttribute("href", at("review-queue"));
  await back.click();
  await shows(page, REVIEW, at("review-queue"));
});

for (const [id, name] of [
  ["progress", PROGRESS],
  ["review-queue", REVIEW],
])
  test(`P-F18 · 4, 4b · địa chỉ cũ của ${name}`, async ({ page }) => {
    await page.goto(`/#/p/${id}?story=${story}`);
    await shows(page, name, at(id));
    await go(page, home);
    await shows(page, CHAPTERS, home);
    await go(page, `#/p/${id}?story=${story}`);
    await shows(page, name, at(id));
    // Truyện không còn: địa chỉ cũ về Thư viện, địa chỉ của trang Truyện giữ màn lỗi.
    const gone = "00000000-0000-0000-0000-0000000000ff";
    await go(page, `#/p/${id}?story=${gone}`);
    await expect.poll(() => hash(page)).toBe("#/library");
    await go(page, `#/story/${gone}`);
    await expect(
      page.getByRole("heading", { name: "Truyện", level: 1, exact: true }),
    ).toBeVisible();
    await expect(strip(page)).toHaveCount(0);
    expect(await hash(page)).toBe(`#/story/${gone}`);
  });

const leaves = {
  chuột: (page) => tab(page, CHAPTERS).click(),
  "bàn phím": async (page) => {
    await tab(page, PROGRESS).focus();
    await page.keyboard.press("Home");
  },
  Lùi: (page) => page.goBack(),
  "địa chỉ": (page) => go(page, home),
};
for (const [how, leave] of Object.entries(leaves))
  test(`P-F18 · 5 · lượt ghi chưa xong, đổi tab bằng ${how} thì ở lại`, async ({
    page,
  }) => {
    await page.goto("/" + home);
    await tab(page, PROGRESS).click();
    await addTarget(page);
    const hook = ipc(page);
    for (const n of [1, 2])
      await hook.fail("pubRecordAdd", n, "op.timeout", {
        after: true,
        hold: n === 1,
      });
    await record(page, "https://example.com/A");
    // Đánh dấu nút trong màn để biết màn có bị dựng lại không.
    await SCREENS[PROGRESS](page).evaluate((node) => (node.dataset.same = "1"));
    await leave(page);
    await expect.poll(() => hook.held()).toHaveLength(1);
    // Cổng chưa trả lời: chưa có gì đổi.
    await frames(page);
    await shows(page, PROGRESS);
    if (how === "bàn phím") await expect(tab(page, PROGRESS)).toBeFocused();
    await hook.release("pubRecordAdd", 1);
    await expect(page.getByRole("alert")).toContainText(
      "https://example.com/A",
    );
    await shows(page, PROGRESS, at("progress"));
    if (how === "bàn phím") await expect(tab(page, PROGRESS)).toBeFocused();
    await expect(SCREENS[PROGRESS](page)).toHaveAttribute("data-same", "1");
    // Gửi lại được thì đi được, và chỉ có một lần đăng.
    await button(page.getByRole("alert"), "Thử lại").click();
    await expect(page.getByRole("alert")).toHaveCount(0);
    await tab(page, CHAPTERS).click();
    await shows(page, CHAPTERS, home);
  });

test("P-F18 · 6 · công cụ vừa tắt mà lượt ghi bị từ chối: ở lại tới khi bấm Tiếp tục", async ({
  page,
}) => {
  await page.goto("/" + home);
  await tab(page, PROGRESS).click();
  await addTarget(page);
  const hook = ipc(page);
  await hook.fail("pubRecordAdd", 1, "module.off");
  await page.evaluate(
    (items) => globalThis.lilikanSample.faults.push(...items),
    // Mỗi mục dùng một lần: cờ đọc lúc bị từ chối, rồi lúc bấm «Tiếp tục».
    [
      flags(false),
      flags(false),
      { command: "pubStoryProgressGet", patch: { enabled: false } },
    ],
  );
  await record(page, "https://example.com/A");
  await tab(page, CHAPTERS).click();
  await expect(page.getByRole("alert")).toBeVisible();
  await expect(page.getByText(/Đăng kỳ đang tắt/)).toBeVisible();
  // Lượt đọc lại cờ đã về mà tab vẫn giữ.
  await expect
    .poll(
      async () =>
        (await hook.calls()).filter(
          (call) =>
            call.command === "cfgScopeGet" &&
            call.req.target.id === story &&
            call.done,
        ).length,
    )
    .toBe(2);
  await frames(page);
  await shows(page, PROGRESS, at("progress"));
  await button(page.getByRole("alert"), "Tiếp tục").click();
  await shows(page, CHAPTERS, home);
  await expect(tab(page, PROGRESS)).toHaveCount(0);
  await expect(tab(page, REVIEW)).toHaveCount(1);
});

test("P-F18 · 7 · tải lại, Lùi, Tiến giữ đúng tab", async ({ page }) => {
  await page.goto("/" + home);
  await tab(page, REVIEW).click();
  await shows(page, REVIEW, at("review-queue"));
  await page.reload();
  await shows(page, REVIEW, at("review-queue"));
  await page.goBack();
  await shows(page, CHAPTERS, home);
  await page.goForward();
  await shows(page, REVIEW, at("review-queue"));
});

test("P-F18 · 7 · địa chỉ trỏ tab của công cụ đang tắt, và tab lạ", async ({
  page,
}) => {
  await fault(page, flags(false));
  await page.goto("/" + at("progress"));
  await shows(page, CHAPTERS, home);
  await expect(tab(page, PROGRESS)).toHaveCount(0);
  await go(page, at("progress"));
  await shows(page, CHAPTERS, home);
  // Bộ công cụ là trang riêng, không phải tab.
  for (const strange of ["toolset", "absent"]) {
    await go(page, at(strange));
    await shows(page, CHAPTERS, home);
  }
});

// Hai lần đổi địa chỉ trong cùng một tác vụ: sự kiện của Truyện tới khi địa chỉ đã sang nơi khác.
const hop = (page, ...addresses) =>
  page.evaluate((list) => {
    for (const next of list) location.hash = next;
  }, addresses);

test("P-F18 · 7 · qua Truyện rồi sang màn khác ngay: Quay lại về đúng Truyện", async ({
  page,
}) => {
  const back = button(page, "Quay lại");
  // Màn mẫu phải nạp xong trước, nếu không địa chỉ của nó còn chờ sổ đăng ký.
  await page.goto("/#/p/demo-library");
  await expect(back).toBeVisible();
  for (const [passed, address] of [
    [home, home],
    [at("progress"), at("progress")],
    [`#/p/progress?story=${story}`, at("progress")],
  ]) {
    await page.goto("/#/library");
    await expect(
      page.getByRole("heading", { name: "Thư viện", level: 1 }),
    ).toBeVisible();
    await hop(page, passed, "#/p/demo-library");
    await expect(back).toBeVisible();
    expect(await hash(page)).toBe("#/p/demo-library");
    await back.click();
    await expect.poll(() => hash(page)).toBe(address);
    await expect(strip(page)).toBeVisible();
  }
});

for (const [name, address] of [
  ["Thư viện", "#/library"],
  ["Cài đặt", "#/settings"],
  ["Tìm kiếm", "#/search"],
])
  test(`P-F18 · 7 · qua Truyện rồi sang ${name} ngay: địa chỉ khớp màn đang hiện`, async ({
    page,
  }) => {
    for (const passed of [home, `#/p/progress?story=${story}`]) {
      await page.goto("/#/p/demo-library");
      await expect(button(page, "Quay lại")).toBeVisible();
      await hop(page, passed, address);
      await expect(page.getByRole("heading", { name, level: 1 })).toBeVisible();
      await frames(page);
      expect(await hash(page)).toBe(address);
    }
  });

test("P-F18 · 7 · qua hai tab ngay: đứng ở tab sau, Lùi từng tab một", async ({
  page,
}) => {
  await page.goto("/" + home);
  await shows(page, CHAPTERS, home);
  await hop(page, at("review-queue"), at("progress"));
  await shows(page, PROGRESS, at("progress"));
  await page.goBack();
  await shows(page, REVIEW, at("review-queue"));
  await page.goBack();
  await shows(page, CHAPTERS, home);
});

test("P-F18 · 7b · cờ về chậm: giữ tab của địa chỉ, không dựng lại; đổi tab không đọc lại cờ", async ({
  page,
}) => {
  await fault(page, flags(true, { hold: true }));
  await page.goto("/" + at("progress"));
  await shows(page, PROGRESS, at("progress"));
  await SCREENS[PROGRESS](page).evaluate((node) => (node.dataset.same = "1"));
  const hook = ipc(page);
  const [{ callNumber }] = (await hook.held()).filter(
    ({ command }) => command === "cfgScopeGet",
  );
  await hook.release("cfgScopeGet", callNumber);
  await frames(page);
  await shows(page, PROGRESS, at("progress"));
  await expect(SCREENS[PROGRESS](page)).toHaveAttribute("data-same", "1");
  // Bắt cả lần tab biến mất chỉ trong một khung hình.
  await strip(page).evaluate((node) => {
    globalThis.lostTabs = 0;
    new MutationObserver((changes) => {
      for (const { removedNodes } of changes)
        globalThis.lostTabs += [...removedNodes].filter(
          (item) => item.role === "tab",
        ).length;
    }).observe(node, { childList: true });
  });
  await tab(page, REVIEW).click();
  await shows(page, REVIEW);
  await tab(page, PROGRESS).click();
  await shows(page, PROGRESS);
  expect(await page.evaluate(() => globalThis.lostTabs)).toBe(0);
});

test("P-F18 · 7b · đọc cờ lỗi: hiện tab đầu mà không đổi địa chỉ, tải lại thì đúng tab", async ({
  page,
}) => {
  await page.addInitScript(() => {
    if (sessionStorage.getItem("failedOnce")) return;
    sessionStorage.setItem("failedOnce", "1");
    globalThis.lilikanSample.faults.push({
      command: "cfgScopeGet",
      code: "db.busy",
    });
  });
  await page.goto("/" + at("progress"));
  await shows(page, CHAPTERS, at("progress"));
  await expect(tab(page, PROGRESS)).toHaveCount(0);
  await page.reload();
  await shows(page, PROGRESS, at("progress"));
});

test("P-F18 · 8 · kho chỉ đọc: tab nào cũng đọc được, nút ghi mờ kèm lý do", async ({
  page,
}) => {
  await page.goto("/?vault=read-only" + home);
  await shows(page, CHAPTERS);
  await expect(button(page, "Quyển mới")).toBeDisabled();
  await tab(page, REVIEW).click();
  await shows(page, REVIEW);
  await expect(page.getByRole("tabpanel")).toContainText("chỉ đọc");
  await tab(page, PROGRESS).click();
  await shows(page, PROGRESS);
  await expect(button(page, "Thêm nơi đăng")).toBeDisabled();
  await expect(page.getByText(/chỉ đọc/).first()).toBeVisible();
});

test("P-F18 · 9 · Truyện tắt Timeline, một Quyển bật riêng thì liên kết vẫn hiện", async ({
  page,
}) => {
  const timeline = (target, value) => ({
    command: "cfgScopeGet",
    match: { target },
    patch: { features: { "tl.lin": { value } } },
  });
  await fault(page, timeline({ kind: "story", id: story }, false));
  await page.goto("/" + home);
  await shows(page, CHAPTERS);
  const link = page.getByRole("link", { name: "Timeline", exact: true });
  await expect(link).toBeVisible();
  // Quyển cũng tắt thì không còn lối vào.
  await page.addInitScript(
    (items) => globalThis.lilikanSample.faults.push(...items),
    [
      timeline({ kind: "story", id: story }, false),
      ...Array(9).fill({
        command: "cfgScopeGet",
        patch: { features: { "tl.lin": { value: false } } },
      }),
    ],
  );
  await page.reload();
  await shows(page, CHAPTERS);
  await expect
    .poll(async () =>
      (await ipc(page).calls()).some(
        (call) =>
          call.command === "cfgScopeGet" &&
          call.req.target.kind === "volume" &&
          call.done,
      ),
    )
    .toBe(true);
  await frames(page);
  await expect(link).toHaveCount(0);
});

for (const width of [1100, 1440])
  test(
    `P-F18 · hình · hàng tab cao 44 px, không tràn ở ${width} px`,
    { tag: width === 1100 ? [] : "@lap" },
    async ({ page }) => {
      await page.setViewportSize({ width, height: 800 });
      await page.goto("/" + at("progress"));
      await shows(page, PROGRESS);
      for (const name of [CHAPTERS, REVIEW, PROGRESS])
        expect((await tab(page, name).boundingBox()).height).toBe(44);
      // Tab con của màn Tiến độ giữ cỡ của nó.
      expect((await SCREENS[PROGRESS](page).boundingBox()).height).toBeLessThan(
        44,
      );
      expect(
        await strip(page).evaluate(
          (node) => node.scrollWidth <= node.clientWidth,
        ),
      ).toBe(true);
    },
  );
