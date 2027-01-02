// nhóm: studio-tabs, journey, translation-terms, toolset, command-palette
// Hành trình viết và Thuật ngữ bản dịch là tab trong Soạn thảo (phiếu P-E99).
import { expect, test } from "@playwright/test";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

const STORY = "00000000-0000-0000-0000-000000000010";
const JOURNEY = "Hành trình viết";
const TERMS = "Thuật ngữ bản dịch";
const TOOLSET = "Mở Bộ công cụ của Truyện này";

const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const strip = (page) => page.locator("[data-tab-strip]");
const tabs = (page) => strip(page).getByRole("tab");
const activeTab = (page) => strip(page).getByRole("tab", { selected: true });
const panel = (page) => page.locator("[data-panel]:not([inert])");
const writing = (page) =>
  page.locator('.ProseMirror[contenteditable="true"]').first();
const ipc = (page) => sampleIpc((run, arg) => page.evaluate(run, arg));
const count = async (page, name) =>
  (await ipc(page).calls()).filter(({ command }) => command === name).length;
const storiesRead = async (page) =>
  new Set(
    (await ipc(page).calls())
      .filter(({ command }) => command === "jourMilestoneList")
      .flatMap(({ req }) => req.filter.story ?? []),
  ).size;

async function plusMenu(page) {
  await button(strip(page), "Tab mới").click();
  return page.getByRole("menu");
}
async function openFromPlus(page, name) {
  const menu = await plusMenu(page);
  await menu.getByRole("menuitem", { name, exact: true }).click();
}
async function openPalette(page, typed) {
  await page.keyboard.press("Control+Shift+P");
  await expect(page.getByRole("dialog", { name: "Bảng lệnh" })).toBeVisible();
  await page.keyboard.type(`>${typed}`);
}
const journeyScope = (page) =>
  panel(page).getByRole("combobox", { name: "Phạm vi" });
const viewEntry = (menu, name) =>
  menu.getByRole("menuitem", { name, exact: true });
// Đổi một công cụ ở Bộ công cụ rồi về Soạn thảo. `scope` trống là ở Truyện.
async function changeTool(page, tool, scope) {
  await openPalette(page, "bo cong cu");
  await expect(
    page.locator("dialog[open] [role=option]").first(),
  ).toContainText(TOOLSET);
  await page.keyboard.press("Enter");
  if (scope)
    await page
      .getByRole("radiogroup", { name: "Phạm vi" })
      .getByRole("radio", { name: scope })
      .click();
  await page.getByRole("switch", { name: tool, exact: true }).click();
  await button(page.locator("dialog[open]"), "Áp thay đổi").click();
  await expect(page.locator("dialog[open]")).toHaveCount(0);
  await page.goBack();
  await expect(strip(page)).toBeVisible();
}
async function openChapter(page, search = "?terms=design") {
  await page.goto(`/${search}#/story/${STORY}`);
  await page
    .getByRole("link", { name: /Cầu Bến Gió/ })
    .first()
    .click();
  await expect(writing(page)).toBeVisible();
}
// Bản chính là Chương của một Truyện mới, khung phụ là «Cầu Bến Gió».
async function openTwoStories(page) {
  await openChapter(page);
  await writing(page).click();
  await page.keyboard.press("Control+End");
  await page.keyboard.type(" Sửa.");
  await expect(page.locator("[data-status-save]")).toContainText(
    "Đã lưu trên máy",
  );
  await page.evaluate(() => (window.location.hash = "#/library"));
  await button(page, "+ Tạo Truyện").click();
  await button(page, "Chương mới").click();
  await expect(writing(page)).toBeFocused();
  await page.keyboard.type("Truyện kia.");
  await page.keyboard.press("Control+p");
  const row = page
    .locator("dialog[open] [role=option]")
    .filter({ hasText: "Cầu Bến Gió" })
    .first();
  await expect(row).toBeVisible();
  while ((await row.getAttribute("aria-selected")) !== "true")
    await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Control+Enter");
  await expect(page.locator("[data-frame]")).toHaveCount(2);
}

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 800 });
  await page.addInitScript(installSampleHook);
});

for (const width of [1100, 1440])
  test(
    `case 1: ＋ and the palette open one tab for the story at ${width} px`,
    { tag: width === 1100 ? [] : "@lap" },
    async ({ page }) => {
      await page.setViewportSize({ width, height: 800 });
      await openChapter(page);
      const address = page.url();
      await openFromPlus(page, JOURNEY);
      await expect(activeTab(page)).toHaveAccessibleName(JOURNEY);
      await expect(
        panel(page).getByRole("tab", { name: "Phiên" }),
      ).toBeVisible();
      await expect(panel(page).getByRole("heading", { level: 1 })).toHaveCount(
        0,
      );
      await expect(
        panel(page).getByRole("button", { name: /^Quay lại( Truyện)?$/ }),
      ).toHaveCount(0);
      await expect(button(panel(page), "Mục tiêu viết…").first()).toBeVisible();

      await openPalette(page, "thuat ngu");
      await page.keyboard.press("Enter");
      await expect(activeTab(page)).toHaveAccessibleName(TERMS);
      await expect(panel(page).locator("[data-item]").first()).toBeVisible();
      await expect(panel(page).getByRole("heading", { level: 1 })).toHaveCount(
        0,
      );
      expect(
        await panel(page)
          .locator(".view")
          .evaluate((view) => view.scrollWidth <= view.clientWidth),
      ).toBe(true);

      await openPalette(page, "hanh trinh");
      await page.keyboard.press("Enter");
      await expect(activeTab(page)).toHaveAccessibleName(JOURNEY);
      await expect(tabs(page)).toHaveCount(3);
      expect(page.url()).toBe(address);
    },
  );

test("cases 2 and 3: one tab per story, named by story, kept when the frames are hidden", async ({
  page,
}) => {
  await openTwoStories(page);
  await openFromPlus(page, JOURNEY);
  await expect(activeTab(page)).toHaveAccessibleName(JOURNEY);
  await page.keyboard.press("Control+1");
  await page
    .getByRole("button", { name: /Sửa ở đây|Nhận quyền sửa/ })
    .first()
    .click();
  await expect(
    page.locator("[data-frame]").filter({ hasText: "Đang sửa" }),
  ).toContainText("Cầu Bến Gió");
  await openFromPlus(page, JOURNEY);
  await expect(tabs(page)).toHaveCount(3);
  await expect(activeTab(page)).toHaveAccessibleName(
    `${JOURNEY} · Mùa gió chướng`,
  );
  await expect(tabs(page).nth(1)).toHaveAccessibleName(
    new RegExp(`^${JOURNEY} · (?!Mùa gió chướng)`),
  );
  expect(await storiesRead(page)).toBe(2);
  // Mọi khung viết đang ẩn: mở lại vẫn là Truyện của khung vừa viết, không phải của bản chính.
  await openFromPlus(page, JOURNEY);
  await expect(tabs(page)).toHaveCount(3);
  await expect(activeTab(page)).toHaveAccessibleName(
    `${JOURNEY} · Mùa gió chướng`,
  );
  // Khung vừa viết nay là của «Mùa gió chướng», nhưng tab mở trước vẫn hiện Truyện của chính nó.
  await expect(journeyScope(page)).toContainText("Mùa gió chướng");
  await tabs(page).nth(1).click();
  await expect(activeTab(page)).not.toHaveAccessibleName(/Mùa gió chướng/);
  await expect(journeyScope(page)).toBeVisible();
  await expect(journeyScope(page)).not.toContainText("Mùa gió chướng");
  await tabs(page).nth(2).click();
  await expect(journeyScope(page)).toContainText("Mùa gió chướng");
});

test("case 4: text not saved yet stays, saves by itself, and no session is closed", async ({
  page,
}) => {
  await openChapter(page);
  await writing(page).click();
  await page.keyboard.press("Control+End");
  await ipc(page).hold("edDocSave");
  await page.keyboard.type(" Chưa lưu.");
  const ended = await count(page, "actSessionEnd");
  await openPalette(page, "hanh trinh");
  await page.keyboard.press("Enter");
  await expect(activeTab(page)).toHaveAccessibleName(JOURNEY);
  await expect.poll(async () => (await ipc(page).held()).length).toBe(1);
  await ipc(page).release("edDocSave", (await ipc(page).held())[0].callNumber);
  await expect(page.locator("[data-status-save]")).toContainText(
    "Đã lưu trên máy",
  );
  expect(await count(page, "actSessionEnd")).toBe(ended);
  await page.keyboard.press("Control+1");
  await expect(writing(page)).toBeFocused();
  await page.keyboard.type("X");
  await expect(writing(page)).toContainText("Chưa lưu.X");
  await page.keyboard.press("Control+z");
  await expect(writing(page)).not.toContainText("Chưa lưu.X");
});

test("case 5: Ctrl+W does nothing while a dialog of the view is open", async ({
  page,
}) => {
  await openChapter(page);
  for (const [name, opener] of [
    [JOURNEY, "Mục tiêu viết…"],
    [TERMS, "Thêm thuật ngữ…"],
  ]) {
    await openFromPlus(page, name);
    await button(panel(page), opener).first().click();
    await expect(page.locator("dialog[open]")).toBeVisible();
    await page.keyboard.press("Control+w");
    await page.evaluate(() => document.activeElement?.blur());
    await page.keyboard.press("Control+w");
    await expect(page.locator("dialog[open]")).toBeVisible();
    await expect(activeTab(page)).toHaveAccessibleName(name);
    await page.locator("dialog[open]").press("Escape");
    await expect(page.locator("dialog[open]")).toHaveCount(0);
    // Esc đóng hộp không đi tiếp tới dải tab.
    await expect(activeTab(page)).not.toBeFocused();
  }
  await expect(tabs(page)).toHaveCount(3);
});

test("case 6: Escape stays in the chapter, and goes to the tab from the view", async ({
  page,
}) => {
  await openChapter(page);
  const address = page.url();
  for (const name of [JOURNEY, TERMS]) {
    await openFromPlus(page, name);
    await expect(activeTab(page)).toHaveAccessibleName(name);
    await panel(page).getByRole("button").first().focus();
    await page.keyboard.press("Escape");
    await expect(activeTab(page)).toBeFocused();
    await expect(activeTab(page)).toHaveAccessibleName(name);
  }
  await page.keyboard.press("Control+1");
  await expect(writing(page)).toBeFocused();
  await page.keyboard.press("Escape");
  await page.evaluate(() => document.activeElement?.blur());
  await page.keyboard.press("Escape");
  await expect(writing(page)).toBeVisible();
  expect(page.url()).toBe(address);
  await expect(tabs(page)).toHaveCount(3);
});

// Phiếu P-F82, ca 7: tab đang xem là một màn thì phím thuộc về màn đó.
test("P-F82 case 7: Ctrl+F in a view tab does not open the find bar of the hidden chapter", async ({
  page,
}) => {
  await openChapter(page);
  await writing(page).click();
  await page.keyboard.press("Control+f");
  await expect(page.locator(".find-bar")).toHaveCount(1);
  await page.keyboard.press("Escape");
  await expect(page.locator(".find-bar")).toHaveCount(0);
  await openFromPlus(page, "Hành trình viết");
  await expect(journeyScope(page)).toBeVisible();
  await page.keyboard.press("Control+f");
  await page.keyboard.press("Control+h");
  await expect(page.locator(".find-bar")).toHaveCount(0);
});

test("case 7: no way in when translation is off", async ({ page }) => {
  await openChapter(page, "");
  const menu = await plusMenu(page);
  await expect(
    menu.getByRole("menuitem", { name: JOURNEY, exact: true }),
  ).toBeVisible();
  await expect(
    menu.getByRole("menuitem", { name: TERMS, exact: true }),
  ).toHaveCount(0);
  await page.keyboard.press("Escape");
  await openPalette(page, "thuat ngu");
  await expect(page.locator("dialog[open] [role=option]")).toHaveCount(0);
});

test("cases 7 and 8: Back returns to the open tab, which says it is off and leads to the tools", async ({
  page,
}) => {
  await openChapter(page);
  await openFromPlus(page, TERMS);
  await expect(panel(page).locator("[data-item]").first()).toBeVisible();
  await openPalette(page, "bo cong cu");
  await expect(
    page.locator("dialog[open] [role=option]").first(),
  ).toContainText(TOOLSET);
  await page.keyboard.press("Enter");
  await expect(page).toHaveURL(new RegExp(`#/p/toolset\\?story=${STORY}$`));
  // Đổi một công cụ thì Truyện mẫu theo cấu hình của nó, trong đó Đối chiếu bản dịch tắt.
  await page.getByRole("switch", { name: "Timeline", exact: true }).click();
  await button(page.locator("dialog[open]"), "Áp thay đổi").click();
  await expect(page.locator("dialog[open]")).toHaveCount(0);
  // Bảng thuật ngữ mẫu không theo Bộ công cụ mẫu, nên báo tắt riêng cho nó.
  await page.evaluate(() =>
    globalThis.lilikanSample.faults.push({
      command: "trTermList",
      patch: { enabled: false },
    }),
  );
  await page.goBack();
  await expect(activeTab(page)).toHaveAccessibleName(TERMS);
  await expect(panel(page).locator("[data-terms-off]")).toBeVisible();
  const menu = await plusMenu(page);
  // Hành trình viết xét ở Thư viện nên vẫn còn; chỉ Thuật ngữ mất.
  await expect(viewEntry(menu, JOURNEY)).toBeVisible();
  await expect(viewEntry(menu, TERMS)).toHaveCount(0);
  await page.keyboard.press("Escape");
  await button(panel(page), TOOLSET).click();
  await expect(page).toHaveURL(new RegExp(`#/p/toolset\\?story=${STORY}$`));
});

test("P-F76 case 3b: in a narrow tab Escape goes to the list, then to the tab", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1000, height: 800 });
  await openChapter(page);
  await openFromPlus(page, TERMS);
  const rows = panel(page).locator("[data-item]");
  await rows.first().click();
  await expect(rows).toHaveCount(0);
  await page.keyboard.press("Escape");
  await expect(rows.first()).toBeFocused();
  await expect(activeTab(page)).not.toBeFocused();
  await page.keyboard.press("Escape");
  await expect(activeTab(page)).toBeFocused();
  await expect(activeTab(page)).toHaveAccessibleName(TERMS);
});

test("P-F76 in a wide tab the two halves end above the status bar", async ({
  page,
}) => {
  await openChapter(page);
  await openFromPlus(page, TERMS);
  const frame = await panel(page).locator("[data-list-reader]").boundingBox();
  const status = await page.locator("[data-status-save]").boundingBox();
  expect(frame.y + frame.height).toBeLessThanOrEqual(status.y);
});

test("case 7: writing journey off in the story only keeps its way in", async ({
  page,
}) => {
  await openChapter(page);
  await openFromPlus(page, JOURNEY);
  const off = panel(page).getByText("Tính năng này đang tắt ở đây.");
  await expect(journeyScope(page)).toBeVisible();

  // Tắt ở Truyện, bật ở Thư viện: lõi vẫn nhận, nên tab dùng được và còn lối mở.
  await changeTool(page, "Timeline");
  await expect(activeTab(page)).toHaveAccessibleName(JOURNEY);
  await expect(journeyScope(page)).toBeVisible();
  await expect(off).toHaveCount(0);
  const menu = await plusMenu(page);
  await expect(viewEntry(menu, JOURNEY)).toBeVisible();
  await expect(viewEntry(menu, TERMS)).toHaveCount(0);
  await page.keyboard.press("Escape");
  await openPalette(page, "hanh trinh");
  await expect(
    page.locator("dialog[open] [role=option]").filter({ hasText: JOURNEY }),
  ).toHaveCount(1);
});

test("case 7: writing journey off in the library has no way in, though the story has it on", async ({
  page,
}) => {
  await openChapter(page);
  await openFromPlus(page, JOURNEY);
  const off = panel(page).getByText("Tính năng này đang tắt ở đây.");
  await expect(journeyScope(page)).toBeVisible();

  // Bật ở Truyện, tắt ở Thư viện: lõi từ chối, nên tab báo tắt và không còn lối mở.
  await changeTool(page, "Timeline", "Mặc định cho Truyện mới");
  await expect(off).toBeVisible();
  const menu = await plusMenu(page);
  // Thuật ngữ xét ở Truyện nên vẫn còn: danh sách đã đọc xong, chỉ Hành trình viết mất.
  await expect(viewEntry(menu, TERMS)).toBeVisible();
  await expect(viewEntry(menu, JOURNEY)).toHaveCount(0);
  await page.keyboard.press("Escape");
  await openPalette(page, "hanh trinh");
  await expect(
    page.locator("dialog[open] [role=option]").filter({ hasText: JOURNEY }),
  ).toHaveCount(0);
  await page.keyboard.press("Escape");

  // Bật lại ở Thư viện thì lối mở và tab cùng trở lại.
  await changeTool(page, JOURNEY, "Mặc định cho Truyện mới");
  await expect(off).toHaveCount(0);
  await expect(viewEntry(await plusMenu(page), JOURNEY)).toBeVisible();
});

test("case 8: Forward returns to the tab open on leaving, a new visit goes to the text", async ({
  page,
}) => {
  await openChapter(page);
  await openFromPlus(page, JOURNEY);
  await expect(activeTab(page)).toHaveAccessibleName(JOURNEY);
  await page.goBack();
  await expect(page).toHaveURL(new RegExp(`#/story/${STORY}$`));
  await page.goForward();
  await expect(activeTab(page)).toHaveAccessibleName(JOURNEY);
  await page.goBack();
  await page
    .getByRole("link", { name: /Cầu Bến Gió/ })
    .first()
    .click();
  await expect(writing(page)).toBeVisible();
  await expect(activeTab(page)).not.toHaveAccessibleName(JOURNEY);
  await expect(tabs(page)).toHaveCount(2);
});

test("case 9: back to writing shows the frame being edited and keeps the tab", async ({
  page,
}) => {
  await page.goto("/");
  await button(page, "+ Tạo Truyện").click();
  await button(page, "Chương mới").click();
  await expect(writing(page)).toBeFocused();
  await openFromPlus(page, JOURNEY);
  await button(panel(page), "Quay lại vùng viết").click();
  await expect(writing(page)).toBeFocused();
  await expect(tabs(page)).toHaveCount(2);
});

// HD-421, HD-423 (P-F51): nút mục tiêu cùng hàng với các mục, sát mép phải, lề trên 12 px; chữ trong tab cỡ nội dung.
test("the goal button shares the row of the journey sections", async ({
  page,
}) => {
  await openChapter(page);
  await openFromPlus(page, JOURNEY);
  const goal = button(panel(page), "Mục tiêu viết…");
  await expect(goal).toBeEnabled();
  const root = panel(page).locator(".page").first();
  const [box, sections, frame] = await Promise.all(
    [goal, panel(page).getByRole("tab", { name: "Phiên" }), root].map((item) =>
      item.boundingBox(),
    ),
  );
  expect(box.y - frame.y).toBeCloseTo(12, 0);
  expect(box.y).toBeLessThan(sections.y + sections.height);
  expect(sections.y).toBeLessThan(box.y + box.height);
  expect(frame.x + frame.width - box.x - box.width).toBeCloseTo(32, 0);
  await expect(root).toHaveCSS(
    "font-size",
    await page.evaluate(() => {
      const probe = globalThis.document.createElement("div");
      probe.style.fontSize = "var(--font-size-body)";
      globalThis.document.body.append(probe);
      const size = globalThis.getComputedStyle(probe).fontSize;
      probe.remove();
      return size;
    }),
  );
});

// Nghiệm thu P-F51, HD-418: từ vùng viết có hai lối mở thẳng hộp «Mục tiêu viết…».
for (const way of ["menu", "palette"])
  test(`the goal dialog opens from the writing area by ${way}`, async ({
    page,
  }) => {
    await openChapter(page);
    if (way === "menu") {
      await button(page, "Lệnh của tài liệu").click();
      await page
        .getByRole("menuitem", { name: "Mục tiêu viết…", exact: true })
        .click();
    } else {
      await openPalette(page, "muc tieu");
      await expect(
        page.locator("dialog[open] [role=option]").first(),
      ).toContainText("Mục tiêu viết…");
      await page.keyboard.press("Enter");
    }
    const dialog = page.getByRole("dialog", { name: "Mục tiêu viết" });
    await expect(dialog.getByLabel("Số tiếng mỗi ngày")).toBeFocused();
    await expect(activeTab(page)).toHaveAccessibleName(JOURNEY);
    // Đóng rồi sang tab khác và quay lại thì hộp không tự mở nữa.
    await page.keyboard.press("Escape");
    await expect(dialog).toHaveCount(0);
    await strip(page).getByRole("tab").first().click();
    await strip(page).getByRole("tab", { name: JOURNEY, exact: true }).click();
    await expect(journeyScope(page)).toBeVisible();
    await expect(dialog).toHaveCount(0);
  });

// Nghiệm thu P-F51, Hợp đồng: danh sách Phiên đọc lại mỗi lần tab hiện ra, kể cả trong cùng ngày.
test("the session list is read again when the journey tab comes back", async ({
  page,
}) => {
  await openChapter(page);
  await openFromPlus(page, JOURNEY);
  await expect(journeyScope(page)).toBeVisible();
  const reads = () =>
    page.evaluate(
      () =>
        globalThis.lilikanSample.calls.filter(
          ({ command }) => command === "jourSessionList",
        ).length,
    );
  const before = await reads();
  await strip(page).getByRole("tab").first().click();
  await expect(writing(page)).toBeVisible();
  await strip(page).getByRole("tab", { name: JOURNEY, exact: true }).click();
  await expect.poll(reads).toBeGreaterThan(before);
});

// Chỗ giao của P-F49 và P-F51: lượt đọc ngầm giữ kỳ đang xem và danh sách đang có, kể cả khi lượt đó hỏng.
test("coming back to the journey tab keeps the list until the new one is read", async ({
  page,
}) => {
  await page.clock.setFixedTime(new Date(2026, 11, 8, 12));
  await openChapter(page);
  await openFromPlus(page, JOURNEY);
  const rows = panel(page).locator("[data-session]");
  const period = panel(page).getByRole("group", { name: "Kỳ" });
  await button(period, "Bảy ngày trước").click();
  await expect(period).toContainText("25/11–01/12");
  await expect(rows).toHaveCount(2);

  const away = async () => {
    await strip(page).getByRole("tab").first().click();
    await expect(writing(page)).toBeVisible();
    const next = (await count(page, "jourSessionList")) + 1;
    return {
      next,
      back: () =>
        strip(page).getByRole("tab", { name: JOURNEY, exact: true }).click(),
    };
  };

  const slow = await away();
  await ipc(page).hold("jourSessionList", slow.next);
  await slow.back();
  await expect.poll(() => ipc(page).held()).toHaveLength(1);
  await expect(rows).toHaveCount(2);
  const call = (await ipc(page).calls()).findLast(
    ({ command }) => command === "jourSessionList",
  );
  expect(call.req).toMatchObject({
    from_day: "2026-11-25",
    through_day: "2026-12-01",
  });
  await ipc(page).release("jourSessionList", slow.next);

  const broken = await away();
  await ipc(page).fail("jourSessionList", broken.next, "db.busy");
  await broken.back();
  await expect
    .poll(() => count(page, "jourSessionList"))
    .toBeGreaterThanOrEqual(broken.next);
  await expect(rows).toHaveCount(2);
  await expect(panel(page).getByRole("alert")).toHaveCount(0);

  const [session] = (
    await page.evaluate(() =>
      fetch("/src/lib/samples/workspace.json").then((r) => r.json()),
    )
  ).act_sessions;
  const fresh = await away();
  await page.evaluate(
    ([callNumber, sessions]) =>
      globalThis.lilikanSample.faults.push({
        command: "jourSessionList",
        callNumber,
        replace: {
          sessions,
          nearest_before_day: null,
          nearest_after_day: null,
        },
      }),
    [
      fresh.next,
      [
        {
          session_id: session.session_id,
          local_day: "2026-12-01",
          started_utc_ms: new Date(2026, 11, 1, 19, 10).getTime(),
          ended_utc_ms: new Date(2026, 11, 1, 21, 8).getTime(),
          open: false,
          end_estimated: false,
          active_ms: 118 * 60_000,
          total_active_ms: 118 * 60_000,
          scope_id: STORY,
          doc_id: null,
          targets: [],
          docs: [],
          note_count: 0,
        },
      ],
    ],
  );
  await fresh.back();
  await expect(rows).toHaveCount(1);
  await expect(rows).toContainText("118 phút");
  await expect(period).toContainText("25/11–01/12");
});

// Duyệt vòng 1 #1714: số của mục tiêu đọc lại cùng lúc với danh sách Phiên, không đứng ở số cũ.
test("the goal line is read again when the journey tab comes back", async ({
  page,
}) => {
  await openChapter(page);
  await openFromPlus(page, JOURNEY);
  await button(panel(page), "Mục tiêu viết…").click();
  await button(page.getByRole("dialog"), "Lưu").click();
  const line = panel(page).getByText("Hôm nay 0 trên 800 tiếng");
  await expect(line).toBeVisible();
  await strip(page).getByRole("tab").first().click();
  await expect(writing(page)).toBeVisible();
  const before = await count(page, "jourGoalProgressGet");
  await strip(page).getByRole("tab", { name: JOURNEY, exact: true }).click();
  await expect.poll(() => count(page, "jourGoalProgressGet")).toBe(before + 1);
  await expect(line).toBeVisible();
});

for (const [what, command] of [
  ["goals", "jourGoalList"],
  ["the journal", "jourMilestoneList"],
])
  test(`a goal dialog asked for while ${what} cannot be read does not open later by itself`, async ({
    page,
  }) => {
    await openChapter(page);
    await ipc(page).fail(
      command,
      (await count(page, command)) + 1,
      "db.integrity",
    );
    await button(page, "Lệnh của tài liệu").click();
    await page
      .getByRole("menuitem", { name: "Mục tiêu viết…", exact: true })
      .click();
    await expect(panel(page).getByRole("alert")).toBeVisible();
    await button(panel(page), "Thử lại").click();
    await expect(button(panel(page), "Mục tiêu viết…")).toBeEnabled();
    await expect(page.getByRole("dialog")).toHaveCount(0);
    await button(panel(page), "Mục tiêu viết…").click();
    await expect(page.getByRole("dialog")).toBeVisible();
  });

// Nghiệm thu P-F51, phần 2 ca 4.
test("turning the journey tool off says the journal is still written", async ({
  page,
}) => {
  await page.goto("/#/p/toolset?scope=new-story");
  const note = page.getByText("Nhật ký vẫn được ghi.", { exact: false });
  const tool = page.getByRole("switch", {
    name: "Hành trình viết",
    exact: true,
  });
  const preview = page.locator("dialog[open]");
  // Cấu hình mẫu tắt sẵn: bật thì không có câu này, tắt mới có.
  await tool.click();
  await expect(preview).toBeVisible();
  await expect(note).toHaveCount(0);
  await button(preview, "Áp thay đổi").click();
  await expect(preview).toHaveCount(0);
  await tool.click();
  await expect(note).toBeVisible();
  await page.getByRole("link", { name: "Mở Cài đặt › Dữ liệu" }).click();
  await expect(page).toHaveURL(/#\/settings\/data$/);
});

test("P-F79 a read-only vault says so once, above the tabs, for both pages", async ({
  page,
}) => {
  await page.goto(`/?terms=design&vault=read-only#/story/${STORY}`);
  await page
    .getByRole("link", { name: /Cầu Bến Gió/ })
    .first()
    .click();
  await expect(strip(page)).toBeVisible();
  const notice = page.getByText("Kho đang mở chỉ đọc.");
  await expect(notice).toHaveCount(1);
  for (const name of [JOURNEY, TERMS]) {
    await openFromPlus(page, name);
    await expect(
      page.getByRole("tab", { name, exact: true, selected: true }),
    ).toBeVisible();
    await expect(panel(page).getByRole("button").first()).toBeVisible();
    await expect(notice, name).toHaveCount(1);
  }
});
