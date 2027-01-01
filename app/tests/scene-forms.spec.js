// nhóm: scene-forms
import { expect, test } from "@playwright/test";

// Cảnh ở nơi đang viết và Timeline độc lập trên dữ liệu mẫu (phiếu P-B71).

const PAGE = "scene-from-text";
const CREATE = "Tạo cảnh từ vùng chọn…";
const DRAFT = "Bản thảo độc lập không thuộc Truyện nào nên chưa có Timeline.";
const NO_CHAPTER =
  "Truyện chưa có Chương. Thêm cảnh dự kiến để lập kế hoạch trước.";
const READ_ONLY = "Kho đang mở chỉ đọc. Bạn vẫn xem được nhưng chưa sửa được.";
const OFF = "Tính năng này đang tắt ở đây.";

const frame = (page) => page.locator("[data-feature-frame]");
const editor = (page) => page.getByRole("textbox", { name: "Vùng viết" });
const bar = (page) => page.locator("[data-selection-bar]");
// Tên mọi nút của thanh nổi, theo thứ tự.
async function barNames(page) {
  await expect(bar(page)).toBeVisible();
  return bar(page)
    .getByRole("button")
    .evaluateAll((all) =>
      all.map(
        (item) => item.getAttribute("aria-label") ?? item.textContent.trim(),
      ),
    );
}
const panel = (page) => page.locator("[data-scene-panel]");
const dialog = (page) => page.getByRole("dialog");
const scene = (page, title) =>
  panel(page).locator("[data-scene]").filter({ hasText: title });
const sceneTitles = (page) => panel(page).locator("[data-scene] b");
const marked = (page) => page.locator("[data-scene-passage]");
const toast = (page) => page.locator("[data-toast]");
const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const rows = (page) => page.locator("[data-item]");
const row = (page, name) => rows(page).filter({ hasText: name });
const inGroup = (page, group, name) =>
  page.getByRole("group", { name: group }).locator("[data-item]").filter({
    hasText: name,
  });
const reader = (page) => page.locator("[data-list-reader-page]");
const storyField = (page) =>
  page.locator("[data-timeline-story]").getByRole("combobox");
// Dòng của danh sách Timeline cũng là `option`, nên chỉ tìm trong hộp.
const storyOption = (page, name) => dialog(page).getByRole("option", { name });
const nameField = (page, name) =>
  dialog(page).getByRole("textbox", { name, exact: true });

async function open(page, view, query = "") {
  await page.goto(`/#/p/${view}${query ? `?${query}` : ""}`);
  await expect(frame(page)).toBeVisible();
}

// Đặt vùng chọn theo đoạn (đếm từ 0) và vị trí chữ; -1 là cuối đoạn.
async function select(page, from, to) {
  await editor(page).focus();
  await editor(page).evaluate(
    (root, [start, end]) => {
      const locate = ([paragraph, offset]) => {
        const text = root.querySelectorAll("p")[paragraph].firstChild;
        return [text, offset < 0 ? text.length : offset];
      };
      root.ownerDocument
        .getSelection()
        .setBaseAndExtent(...locate(start), ...locate(end));
    },
    [from, to],
  );
}
const selectParagraph = (page, index) => select(page, [index, 0], [index, -1]);
const selectedText = (page) =>
  page.evaluate(() => globalThis.getSelection().toString());

// Khung của phần tử khi phông đã nạp và hai khung hình liền nhau không xê dịch. Đo sớm hơn thì
// chuột bấm vào chỗ cũ của đoạn.
async function settledBox(page, locator) {
  await page.evaluate(() => document.fonts.ready.then(() => undefined));
  let previous = "";
  await expect
    .poll(async () => {
      const current = JSON.stringify(await locator.boundingBox());
      const settled = current === previous;
      previous = current;
      return settled;
    })
    .toBe(true);
  return JSON.parse(previous);
}

async function openCreate(page) {
  await button(bar(page), CREATE).click();
  await expect(dialog(page)).toBeVisible();
}

async function openNewTimeline(page) {
  await button(frame(page), "+ Timeline").click();
  await expect(dialog(page)).toBeVisible();
}

async function chooseStory(page, title) {
  await storyField(page).click();
  await page.getByRole("option", { name: title }).first().click();
}

// Enter đang ghép chữ: trình duyệt báo `isComposing`, không phải phím gửi hộp.
const composingEnter = (locator) =>
  locator.evaluate((field) =>
    field.dispatchEvent(
      new KeyboardEvent("keydown", {
        key: "Enter",
        keyCode: 229,
        isComposing: true,
        bubbles: true,
        cancelable: true,
      }),
    ),
  );

test.describe("scene from text", () => {
  test("a selected paragraph becomes a scene in the column", async ({
    page,
  }) => {
    await open(page, PAGE);
    await selectParagraph(page, 1);
    await openCreate(page);
    await expect(nameField(page, "Tên cảnh")).toHaveValue("Hạnh bước lên cầu");
    await expect(page.locator("[data-scene-anchor]")).toHaveText(
      "Bản văn · Chương 12, đoạn 2",
    );
    await button(dialog(page), "Tạo cảnh").click();
    await expect(dialog(page)).toBeHidden();
    await expect(toast(page)).toContainText("Đã tạo cảnh «Hạnh bước lên cầu».");
    await expect(sceneTitles(page)).toHaveText([
      "Gặp ông lái đò",
      "Hạnh bước lên cầu",
      "Nước dâng dưới cầu",
      "Lời hẹn ở bến",
    ]);
    // Loại lấy theo cảnh ngay trước.
    await expect(scene(page, "Hạnh bước lên cầu")).toContainText(
      "Đoạn 2 · Đối thoại",
    );
    await expect(bar(page)).toBeHidden();
    await expect(editor(page)).toBeFocused();

    await button(toast(page), "Hoàn tác").click();
    await expect(scene(page, "Hạnh bước lên cầu")).toHaveCount(0);
    await expect(toast(page)).toContainText("Đã hoàn tác. Bỏ cảnh vừa tạo.");
  });

  test("a selection across three paragraphs is anchored and marked in full", async ({
    page,
  }) => {
    await open(page, PAGE);
    await select(page, [1, 5], [3, 6]);
    await openCreate(page);
    await expect(page.locator("[data-scene-anchor]")).toHaveText(
      "Bản văn · Chương 12, đoạn 2–4",
    );
    await nameField(page, "Tên cảnh").fill("Qua cầu");
    await page.keyboard.press("Enter");
    await scene(page, "Qua cầu").click();
    await expect(marked(page)).toHaveCount(3);
    await expect(marked(page).first()).toContainText("Hạnh bước lên cầu");
    await expect(marked(page).last()).toContainText("Ông Sáu ơi");
    await button(panel(page), "Bỏ tô").click();
    await expect(marked(page)).toHaveCount(0);
    await expect(button(panel(page), "Bỏ tô")).toHaveCount(0);
  });

  test("edges that only touch a neighbour paragraph do not count", async ({
    page,
  }) => {
    await open(page, PAGE);
    await select(page, [0, -1], [2, 0]);
    await openCreate(page);
    await expect(page.locator("[data-scene-anchor]")).toHaveText(
      "Bản văn · Chương 12, đoạn 2",
    );
  });

  test("a spoken line takes its name after the dash", async ({ page }) => {
    await open(page, PAGE);
    await selectParagraph(page, 3);
    await openCreate(page);
    await expect(nameField(page, "Tên cảnh")).toHaveValue("Ông Sáu ơi");
  });

  test("a selection without letters falls back to the default name", async ({
    page,
  }) => {
    await open(page, PAGE);
    await select(page, [3, 0], [3, 1]);
    await openCreate(page);
    await expect(nameField(page, "Tên cảnh")).toHaveValue("Cảnh mới");
  });

  test("P-F75 case 20 the bar is the shared one, with formatting and the scene command", async ({
    page,
  }) => {
    await open(page, PAGE);
    await selectParagraph(page, 1);
    expect(await barNames(page)).toEqual(["Đậm", "Nghiêng", "Ngoặc", CREATE]);
    await expect(bar(page)).not.toContainText("Đoạn đang chọn");
    await button(bar(page), "Nghiêng").click();
    await expect(editor(page).locator("em")).toContainText("Hạnh bước lên cầu");
  });

  // Đo ở màn mẫu: bản thảo độc lập có ba nút, khung chỉ đọc có một nút.
  for (const query of ["doc=draft", "state=off", "state=read_only", ""])
    test(`P-F75 case 19 the bar is as wide as its buttons at «${query}»`, async ({
      page,
    }) => {
      await open(page, PAGE, query);
      await selectParagraph(page, 0);
      await expect(bar(page)).toBeVisible();
      const gaps = await bar(page).evaluate((node) => {
        const outer = node.getBoundingClientRect();
        const buttons = [...node.querySelectorAll("button")].map((item) =>
          item.getBoundingClientRect(),
        );
        return {
          left: buttons[0].left - outer.left,
          right: outer.right - buttons.at(-1).right,
          rows: new Set(buttons.map(({ top }) => top)).size,
        };
      });
      expect(Math.abs(gaps.right - gaps.left)).toBeLessThan(1);
      expect(gaps.rows).toBe(1);
    });

  test("an empty selection shows no bar", async ({ page }) => {
    await open(page, PAGE);
    await selectParagraph(page, 1);
    await expect(bar(page)).toBeVisible();
    await select(page, [1, 3], [1, 3]);
    await expect(bar(page)).toBeHidden();
  });

  for (const [name, blank] of [
    ["a space", " "],
    ["U+00A0", "\u00a0"],
    ["U+202F", "\u202f"],
    ["U+2007", "\u2007"],
  ])
    test(`selecting only ${name} shows no bar`, async ({ page }) => {
      await open(page, PAGE);
      await editor(page).locator("p").first().click();
      await page.keyboard.insertText(`[${blank}]`);
      const at = await editor(page)
        .locator("p")
        .first()
        .evaluate((p) => p.firstChild.data.indexOf("["));
      const text = () =>
        page.evaluate(() => {
          const { startContainer, startOffset, endOffset } =
            getSelection().getRangeAt(0);
          return startContainer.data.slice(startOffset, endOffset);
        });
      // Chọn cả dấu ngoặc thì có thanh, chỉ chọn khoảng trắng thì không: chứng minh vùng chọn đã được đọc.
      await select(page, [0, at], [0, at + 3]);
      await expect(bar(page)).toBeVisible();
      await select(page, [0, at + 1], [0, at + 2]);
      expect(await text()).toBe(blank);
      await expect(bar(page)).toBeHidden();
    });

  test("dragging shows the bar only after the button is released", async ({
    page,
  }) => {
    await open(page, PAGE);
    const passage = editor(page).locator("p").nth(1);
    const box = await settledBox(page, passage);
    await page.mouse.move(box.x + 5, box.y + 12);
    await page.mouse.down();
    await page.mouse.move(box.x + 200, box.y + 12, { steps: 5 });
    await expect.poll(() => selectedText(page)).not.toBe("");
    // Kéo trượt sang đoạn khác thì báo ở đây, không chờ tới bước thanh nổi.
    expect(await passage.textContent()).toContain(await selectedText(page));
    await expect(bar(page)).toBeHidden();
    await page.mouse.up();
    await expect(bar(page)).toBeVisible();
  });

  for (const how of ["Escape", "Hủy"]) {
    test(`closing with ${how} keeps the selection and returns focus`, async ({
      page,
    }) => {
      await open(page, PAGE);
      await selectParagraph(page, 1);
      const before = await selectedText(page);
      await openCreate(page);
      if (how === "Escape") await page.keyboard.press("Escape");
      else await button(dialog(page), how).click();
      await expect(dialog(page)).toBeHidden();
      await expect(button(bar(page), CREATE)).toBeFocused();
      expect(await selectedText(page)).toBe(before);
    });
  }

  test("the keyboard reaches the bar and Escape closes it", async ({
    page,
  }) => {
    await open(page, PAGE);
    await selectParagraph(page, 1);
    await expect(bar(page)).toBeVisible();
    await page.keyboard.press("Tab");
    await expect(button(bar(page), "Đậm")).toBeFocused();
    await page.keyboard.press("End");
    await expect(button(bar(page), CREATE)).toBeFocused();
    await page.keyboard.press("Escape");
    await expect(bar(page)).toBeHidden();
    await expect(editor(page)).toBeFocused();
    expect(await selectedText(page)).toContain("Hạnh bước lên cầu");
  });

  test("Enter during composition does not submit and a blank name is refused", async ({
    page,
  }) => {
    await open(page, PAGE);
    await selectParagraph(page, 1);
    await openCreate(page);
    expect(await composingEnter(nameField(page, "Tên cảnh"))).toBe(false);
    await expect(dialog(page)).toBeVisible();
    await nameField(page, "Tên cảnh").fill("\u00a0 ");
    await expect(button(dialog(page), "Tạo cảnh")).toBeDisabled();
    await page.keyboard.press("Enter");
    await expect(dialog(page)).toBeVisible();
  });

  test("the column steps to the neighbour chapters and back", async ({
    page,
  }) => {
    await open(page, PAGE);
    await editor(page).locator("p").first().click();
    await page.keyboard.press("Home");
    await page.keyboard.type("Sửa. ");
    await button(panel(page), "Chương sau").click();
    await expect(sceneTitles(page)).toHaveText(["Đèn tắt bên sông"]);
    await expect(button(panel(page), "Chương sau")).toBeDisabled();
    await expect(editor(page)).toContainText("Con nước ròng");
    await scene(page, "Đèn tắt bên sông").click();
    await expect(marked(page)).toHaveText(/ngọn đèn cuối cùng/);
    await button(panel(page), "Chương trước").click();
    await expect(marked(page)).toHaveCount(0);
    await expect(editor(page)).toContainText("Sửa. ");
  });

  for (const view of [PAGE, "scene-panel-sample"]) {
    test(`focus stays in the column of ${view} when a button goes away`, async ({
      page,
    }) => {
      await open(page, view);
      const previous = button(panel(page), "Chương trước");
      const next = button(panel(page), "Chương sau");
      await next.focus();
      await page.keyboard.press("Enter");
      await expect(next).toBeDisabled();
      await expect(previous).toBeFocused();
      // Còn Chương phía trước thì focus ở lại nút vừa bấm.
      await page.keyboard.press("Enter");
      await expect(next).toBeEnabled();
      await expect(previous).toBeFocused();
      await page.keyboard.press("Enter");
      await expect(previous).toBeDisabled();
      await expect(next).toBeFocused();
      await page.keyboard.press("Enter");

      const clear = button(panel(page), "Bỏ tô");
      await scene(page, "Nước dâng dưới cầu").click();
      await clear.focus();
      await page.keyboard.press("Enter");
      await expect(clear).toHaveCount(0);
      await expect(scene(page, "Nước dâng dưới cầu")).toBeFocused();
    });
  }

  test("a planned scene is added last and can be undone", async ({ page }) => {
    await open(page, PAGE);
    await button(panel(page), "Cảnh dự kiến").click();
    await expect(sceneTitles(page).last()).toHaveText("Cảnh dự kiến 2");
    await button(toast(page), "Hoàn tác").click();
    await expect(sceneTitles(page).last()).toHaveText("Lời hẹn ở bến");
  });

  test("an independent draft explains why it has no Timeline", async ({
    page,
  }) => {
    await open(page, PAGE, "doc=draft");
    await expect(panel(page)).toHaveText(DRAFT);
    await expect(panel(page).getByRole("button")).toHaveCount(0);
    await selectParagraph(page, 0);
    expect(await selectedText(page)).not.toBe("");
    // Như bản thảo thật: thanh còn định dạng, không có lệnh Cảnh (P-F03, Phần 2, ca 9).
    expect(await barNames(page)).toEqual(["Đậm", "Nghiêng", "Ngoặc"]);
  });
});

test.describe("situations", () => {
  test("no chapter still takes a planned scene", async ({ page }) => {
    await open(page, PAGE, "state=first");
    await expect(page.getByText(NO_CHAPTER)).toHaveCount(2);
    await button(panel(page), "Cảnh dự kiến").click();
    await expect(sceneTitles(page)).toHaveText(["Cảnh dự kiến 1"]);
    await open(page, "scene-panel-sample", "state=first");
    await expect(panel(page)).toContainText(NO_CHAPTER);
  });

  test("read only dims every write and keeps viewing", async ({ page }) => {
    await open(page, PAGE, "state=read_only");
    await expect(page.getByText(READ_ONLY)).toHaveCount(1);
    await expect(button(panel(page), "Cảnh dự kiến")).toBeDisabled();
    await selectParagraph(page, 1);
    expect(await barNames(page)).toEqual(["Sao chép"]);
    await scene(page, "Nước dâng dưới cầu").click();
    await expect(marked(page)).toHaveCount(1);
    await button(panel(page), "Chương sau").click();
    await expect(sceneTitles(page)).toHaveText(["Đèn tắt bên sông"]);

    await open(page, "timelines-sample", "state=read_only");
    await expect(page.getByText(READ_ONLY)).toHaveCount(1);
    await expect(button(frame(page), "+ Timeline")).toBeDisabled();
    // Màn thật mở Timeline này (phiếu P-E19); cầu mẫu không có dòng riêng của danh sách mẫu nên ca tự trả.
    const timeline = {
      context_id: "library",
      timeline_id: "sample-tl-song-nuoc",
      kind: "standalone",
      name: "Lịch sử vùng sông nước",
    };
    await page.evaluate((item) => {
      const list = { ...item, story_id: null, story_title: null };
      const view = { volumes: [], chapters: [], unallocated: [], arcs: [] };
      globalThis.lilikanSample = {
        calls: [],
        held: [],
        faults: [
          {
            command: "tlTimelineAllList",
            patch: { timelines: [{ ...list, scene_count: 0 }] },
          },
          {
            command: "tlViewGet",
            replace: { timeline: item, scene_types: [], ...view },
          },
        ],
      };
    }, timeline);
    await row(page, "Lịch sử vùng sông nước").dblclick();
    await expect(
      page.getByRole("heading", { name: "Lịch sử vùng sông nước", level: 1 }),
    ).toBeVisible();
  });

  // Cột vẫn cho xem cảnh đã có, chỉ mờ lệnh ghi (P-B48).
  test("off dims every Timeline command and keeps the scenes", async ({
    page,
  }) => {
    await open(page, PAGE, "state=off");
    await expect(panel(page)).toContainText(OFF);
    await expect(panel(page).getByRole("listitem").first()).toBeVisible();
    await expect(
      panel(page).getByRole("button", { name: "Cảnh dự kiến", exact: true }),
    ).toBeDisabled();
    await selectParagraph(page, 1);
    expect(await barNames(page)).toEqual(["Đậm", "Nghiêng", "Ngoặc"]);
    await open(page, "timelines-sample", "state=off");
    await expect(frame(page)).toContainText(OFF);
    await expect(frame(page).getByRole("button")).toHaveCount(0);
  });

  test("loading keeps the tools and shows the waiting line", async ({
    page,
  }) => {
    for (const view of ["scene-panel-sample", "timelines-sample"]) {
      await open(page, view, "state=loading");
      await expect(frame(page).getByRole("status").first()).toBeVisible();
      await expect(page.locator("[data-scene], [data-item]")).toHaveCount(0);
    }
  });
});

test.describe("timelines-sample", () => {
  test("independent timelines can be created many times", async ({ page }) => {
    await open(page, "timelines-sample");
    const before = await rows(page).count();
    for (const name of ["Biên niên làng Bến Gió", "Mùa nước cũ"]) {
      await openNewTimeline(page);
      await dialog(page).getByRole("radio", { name: "Độc lập" }).click();
      await expect(storyField(page)).toHaveCount(0);
      await nameField(page, "Tên").fill(name);
      expect(await composingEnter(nameField(page, "Tên"))).toBe(false);
      await expect(dialog(page)).toBeVisible();
      await page.keyboard.press("Enter");
      await expect(dialog(page)).toBeHidden();
      await expect(inGroup(page, "Độc lập", name)).toContainText("0 mục");
    }
    await expect(rows(page)).toHaveCount(before + 2);
    await button(toast(page), "Hoàn tác").click();
    await expect(row(page, "Mùa nước cũ")).toHaveCount(0);
    await expect(row(page, "Biên niên làng Bến Gió")).toHaveCount(1);
  });

  test("a story that has a Timeline can only be opened", async ({ page }) => {
    await open(page, "timelines-sample");
    await openNewTimeline(page);
    await nameField(page, "Tên").fill("Thêm một");
    await expect(button(dialog(page), "Tạo")).toBeEnabled();
    await storyField(page).click();
    await expect(storyOption(page, "Mùa gió chướng")).toContainText(
      "Đã có Timeline",
    );
    await storyOption(page, "Mùa gió chướng").click();
    await expect(button(dialog(page), "Tạo")).toBeDisabled();
    await nameField(page, "Tên").press("Enter");
    await expect(dialog(page)).toBeVisible();
    const timeline = await row(page, "Mùa gió chướng").getAttribute(
      "data-item",
    );
    await button(dialog(page), "Mở Timeline").click();
    await expect(dialog(page)).toBeHidden();
    // Màn Timeline của P-B70 mở đúng Timeline của Truyện đã chọn.
    await expect(page).toHaveURL(
      RegExp(`#/p/timeline\\?timeline=${timeline}$`),
    );
    await expect(page.locator("[data-timeline-place]")).toHaveText(
      "Soạn thảo › Mùa gió chướng",
    );
  });

  test("creating for a free story blocks a second one", async ({ page }) => {
    await open(page, "timelines-sample");
    await openNewTimeline(page);
    await chooseStory(page, "Nhà ga cuối tuyến");
    await nameField(page, "Tên").fill("Chuyến tàu");
    await button(dialog(page), "Tạo").click();
    await expect(inGroup(page, "Thuộc Truyện", "Chuyến tàu")).toHaveCount(1);
    await row(page, "Chuyến tàu").click();
    await expect(reader(page)).toContainText("Nhà ga cuối tuyến · 0 cảnh");
    await openNewTimeline(page);
    await expect(nameField(page, "Tên")).toHaveValue("");
    await chooseStory(page, "Nhà ga cuối tuyến");
    await expect(button(dialog(page), "Mở Timeline")).toBeVisible();
  });

  test("creating the first Timeline moves focus to the header button", async ({
    page,
  }) => {
    await open(page, "timelines-sample", "state=first");
    await button(frame(page), "+ Timeline").focus();
    await page.keyboard.press("Enter");
    await dialog(page).getByRole("radio", { name: "Độc lập" }).click();
    await nameField(page, "Tên").fill("Biên niên làng Bến Gió");
    await page.keyboard.press("Enter");
    await expect(dialog(page)).toBeHidden();
    await expect(rows(page)).toHaveCount(1);
    await expect(button(frame(page), "+ Timeline")).toBeFocused();
  });

  test("Escape returns focus to the button that opened the dialog", async ({
    page,
  }) => {
    await open(page, "timelines-sample", "state=first");
    await expect(frame(page)).toContainText("Chưa có Timeline nào.");
    await openNewTimeline(page);
    await page.keyboard.press("Escape");
    await expect(dialog(page)).toBeHidden();
    await expect(button(frame(page), "+ Timeline")).toBeFocused();
  });
});

test.describe("geometry", () => {
  const boxOf = async (locator) => {
    const box = await locator.boundingBox();
    expect(box).not.toBeNull();
    return box;
  };

  test("the bar never covers the selection", async ({ page }) => {
    await page.setViewportSize({ width: 1100, height: 520 });
    await open(page, PAGE);
    for (const [from, to] of [
      [0, 0],
      [1, 3],
      [4, 4],
    ]) {
      await select(page, [from, 0], [to, -1]);
      await editor(page)
        .locator("p")
        .nth(to)
        .evaluate((p) => p.scrollIntoView({ block: "nearest" }));
      await expect(bar(page)).toBeVisible();
      await expect
        .poll(async () => {
          const floating = await boxOf(bar(page));
          const text = await page.evaluate(() => {
            const { top, bottom } = getSelection()
              .getRangeAt(0)
              .getBoundingClientRect();
            return { top, bottom };
          });
          return (
            floating.y >= text.bottom ||
            floating.y + floating.height <= text.top
          );
        })
        .toBe(true);
    }
  });

  for (const width of [240, 420]) {
    test(
      `the column fills its parent at ${width} px`,
      { tag: width === 240 ? [] : "@lap" },
      async ({ page }) => {
        await page.setViewportSize({ width: 1100, height: 900 });
        await open(page, PAGE, `width=${width}`);
        const aside = page.getByRole("complementary", { name: "Timeline" });
        const outer = await boxOf(aside);
        expect(outer.width).toBe(width);
        const inner = await boxOf(panel(page));
        const border = 1;
        expect(inner.width).toBeCloseTo(width - border, 0);
        const overflow = await page.evaluate(() => {
          const root = document.querySelector("[data-scroll-pane]");
          const column = document.querySelector(
            "aside:has([data-scene-panel])",
          );
          return [root, column].map((el) => el.scrollWidth - el.clientWidth);
        });
        expect(overflow).toEqual([0, 0]);
      },
    );
  }

  test("the column header keeps one row of small buttons at 280 px", async ({
    page,
  }) => {
    await open(page, PAGE);
    const add = button(panel(page), "Cảnh dự kiến");
    const [plan, next] = [
      await boxOf(add),
      await boxOf(button(panel(page), "Chương sau")),
    ];
    expect(plan.height).toBe(26);
    expect(next.height).toBe(26);
    expect(plan.y).toBe(next.y);
    await expect(add).toHaveCSS("font-size", "12px");
    const cut = await add
      .locator(".label")
      .evaluate((label) => label.scrollWidth - label.clientWidth);
    expect(cut).toBe(0);
  });

  test("targets are at least 24 px and pages do not scroll sideways", async ({
    page,
  }) => {
    await page.setViewportSize({ width: 1100, height: 900 });
    const check = async (scope) => {
      const small = await scope.evaluate((root) =>
        [...root.querySelectorAll("button, [role=combobox], input")]
          .map((el) => el.getBoundingClientRect())
          .filter((box) => box.width > 0 && (box.width < 24 || box.height < 24))
          .map(({ width, height }) => `${width}×${height}`),
      );
      expect(small).toEqual([]);
      expect(
        await page.evaluate(
          () =>
            document.querySelector("[data-scroll-pane]").scrollWidth -
            document.querySelector("[data-scroll-pane]").clientWidth,
        ),
      ).toBe(0);
    };
    await open(page, PAGE);
    await selectParagraph(page, 1);
    await expect(bar(page)).toBeVisible();
    await check(frame(page));
    await openCreate(page);
    await check(dialog(page));
    await open(page, "timelines-sample");
    await openNewTimeline(page);
    await check(dialog(page));
    await page.keyboard.press("Escape");
    await check(frame(page));
  });
});
