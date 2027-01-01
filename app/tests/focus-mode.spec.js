// nhóm: studio-tabs, command-palette, tool-rail, resume
// Chế độ Tập trung của Soạn thảo (phiếu P-E87, Bảng ca), trên bộ lệnh mẫu.
import { expect, test } from "@playwright/test";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

const SAMPLE_KEY = "lilikan.sample";
const PARAGRAPHS = 80;

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 800 });
  await page.addInitScript(installSampleHook);
});

const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const writing = (page) =>
  page.locator(
    '[data-frame]:not([inert]) .ProseMirror[contenteditable="true"]',
  );
// Kể cả khi chỉ đọc.
const paper = (page) => page.locator("[data-frame]:not([inert]) .ProseMirror");
const exit = (page) => page.locator("[data-focus-exit]");
const nav = (page) => page.locator("nav[data-position]");
const strip = (page) => page.locator("[data-tab-strip]");
const rail = (page) => page.locator("aside:has([data-tool-button])");
const frameBar = (page) => page.locator("header[data-focused]");
const shownFrames = (page) => page.locator("[data-frame]:not([inert])");
const ipcOf = (page) => sampleIpc(page.evaluate.bind(page));
const saves = async (page) =>
  (await ipcOf(page).calls()).filter(({ command }) => command === "edDocSave")
    .length;

const entered = async (page) => {
  await expect(exit(page)).toBeVisible();
  await settled(page);
};
const left = async (page) => {
  await expect(exit(page)).toHaveCount(0);
  await expect(nav(page)).toBeVisible();
  await settled(page);
};
// Bố cục yên và lượt giữ dòng đã xong: hai khung hình, cộng hai khung hình của chính lượt đó.
const settled = (page) =>
  page.evaluate(async () => {
    for (let count = 0; count < 6; count += 1)
      await new Promise((resolve) => requestAnimationFrame(resolve));
  });

// Một Truyện có hai Chương dài; mở Chương 2 «Bến». `side` mở thêm Chương 1 «Chợ» ở khung phụ.
async function openLong(page, { side = false } = {}) {
  await page.goto("/");
  await button(page, "+ Tạo Truyện").click();
  await button(page, "Chương mới").click();
  await expect(writing(page)).toBeFocused();
  await page.keyboard.type("Chữ đầu.");
  await expect(page.locator("[data-status-save]")).toContainText(
    "Đã lưu trên máy",
  );
  const { hash, seeded } = await page.evaluate(
    ({ key, count }) => {
      const state = JSON.parse(sessionStorage.getItem(key));
      const first = state.chapters.at(-1);
      const sample = state.docs[first.doc_id];
      const paragraph = sample.content.content[0];
      state.chapters.pop();
      const docs = ["Chợ", "Bến"].map((title, index) => {
        const doc = index === 0 ? first.doc_id : crypto.randomUUID();
        state.chapters.push({
          ...first,
          chapter_id: index === 0 ? first.chapter_id : crypto.randomUUID(),
          doc_id: doc,
          title,
          position_no: index + 1,
          chapter_no: index + 1,
          sort_key: String(index + 1).padStart(6, "0"),
        });
        const copy = structuredClone(sample);
        copy.content.content = Array.from({ length: count }, (_, at) => ({
          ...paragraph,
          attrs: { ...paragraph.attrs, id: crypto.randomUUID() },
          content: [{ type: "text", text: `${title} ${at + 1}. Nước lên.` }],
        }));
        state.docs[doc] = copy;
        return doc;
      });
      state.doc_points = {};
      state.space_point = null;
      state.recent = [];
      return {
        hash: location.hash.replace(first.doc_id, docs[1]),
        seeded: JSON.stringify(state),
      };
    },
    { key: SAMPLE_KEY, count: PARAGRAPHS },
  );
  await page.goto("about:blank");
  await page.addInitScript(
    ([key, value]) => {
      if (sessionStorage.getItem("seeded")) return;
      sessionStorage.setItem("seeded", "1");
      sessionStorage.setItem(key, value);
    },
    [SAMPLE_KEY, seeded],
  );
  await page.goto(`/${hash}`);
  await expect(writing(page)).toContainText("Bến 1.");
  if (side) {
    await page.getByRole("button", { name: /^Bố cục của tab/ }).click();
    await page
      .getByRole("menuitemradio", { name: "Hai cột", exact: true })
      .click();
    await page.locator(".openers button", { hasText: "Chợ" }).click();
    await expect(shownFrames(page)).toHaveCount(2);
    await expect(writing(page)).toContainText("Bến 1.");
  }
  await settled(page);
}

// Đặt con trỏ ở đoạn `at`, cuộn để dòng đó cách mép trên khung `offset` px.
const placeCaret = async (page, at, offset = null) => {
  await writing(page)
    .locator("p")
    .nth(at)
    .evaluate((node, offset) => {
      const area = node.closest("[data-frame-body]");
      const top = node.getBoundingClientRect().top;
      area.scrollTop +=
        top - area.getBoundingClientRect().top - (offset ?? 200);
      node.closest(".ProseMirror").focus({ preventScroll: true });
      const range = document.createRange();
      range.setStart(node.firstChild, 3);
      range.collapse(true);
      getSelection().removeAllRanges();
      getSelection().addRange(range);
    }, offset);
  await settled(page);
};
// Cuộn thêm `by` px, không đụng con trỏ.
const scrollOn = async (page, by) => {
  await paper(page).evaluate((node, by) => {
    node.closest("[data-frame-body]").scrollTop += by;
  }, by);
  await settled(page);
};
// Mở lại đúng Chương đang xem, ở kho chỉ đọc.
const openReadOnly = async (page) => {
  const hash = await page.evaluate(() => location.hash);
  await page.goto("about:blank");
  await page.goto(`/?vault=read-only${hash}`);
  await expect(paper(page)).toContainText("Bến 1.");
};
const lineTop = (page, at) =>
  paper(page)
    .locator("p")
    .nth(at)
    .evaluate((node) => {
      const range = document.createRange();
      range.selectNodeContents(node);
      return range.getBoundingClientRect().top;
    });
const areaBox = (page) =>
  page.evaluate(() => {
    const area = document.querySelector(
      "[data-frame]:not([inert]) [data-frame-body]",
    );
    const { top, bottom } = area.getBoundingClientRect();
    return { top, bottom, scroll: area.scrollTop };
  });
const caretAt = (page) =>
  page.evaluate(() => {
    const { anchorNode, anchorOffset } = getSelection();
    return `${anchorNode?.textContent} @${anchorOffset}`;
  });
const LINE = 32;

test.describe("case 1: every way in leaves only the paper, the format bar and one foot line", () => {
  const ways = {
    F11: (page) => page.keyboard.press("F11"),
    palette: async (page) => {
      await page.keyboard.press("Control+Shift+P");
      await page.keyboard.type(">Tập trung");
      await page.keyboard.press("Enter");
    },
    menu: async (page) => {
      await button(page, "Lệnh của tài liệu").click();
      await page.getByRole("menuitem", { name: /^Tập trung/ }).click();
    },
  };
  for (const [name, enter] of Object.entries(ways))
    test(name, async ({ page }) => {
      await openLong(page);
      await placeCaret(page, 40);
      const before = await caretAt(page);
      const count = await saves(page);
      await enter(page);
      await entered(page);
      for (const part of [nav, strip, rail, frameBar])
        await expect(part(page)).toBeHidden();
      await expect(button(page, "Lệnh của tài liệu")).toBeHidden();
      await expect(page.getByRole("toolbar").first()).toBeVisible();
      const foot = page.locator("[data-status-bar]");
      await expect(foot).toContainText(/tiếng/);
      await expect(foot).toContainText(/đã lưu/i);
      await expect(exit(page)).toHaveText("Thoát tập trung · Esc");
      await expect(foot.getByRole("button")).toHaveCount(1);
      await expect(page.locator("[data-focus-said]")).toHaveText(
        "Đã vào Tập trung. Nhấn Esc để thoát.",
      );
      await expect(writing(page)).toBeFocused();
      expect(await caretAt(page)).toBe(before);
      expect(await saves(page)).toBe(count);
      await page.keyboard.type("Q");
      await expect(writing(page).locator("p").nth(40)).toContainText("Q");
      await page.keyboard.press("Escape");
      await left(page);
      for (const part of [strip, rail, frameBar])
        await expect(part(page)).toBeVisible();
      await expect(writing(page)).toBeFocused();
    });
});

test.describe("invariant 1: the caret line stands still", () => {
  for (const [name, at, offset] of [
    ["at the start", 0, null],
    ["in the middle", 40, 200],
    ["at the end", PARAGRAPHS - 1, 200],
  ])
    test(name, async ({ page }) => {
      await openLong(page);
      await placeCaret(page, at, offset);
      const line = await lineTop(page, at);
      const { scroll } = await areaBox(page);
      await page.keyboard.press("F11");
      await entered(page);
      expect(Math.abs((await lineTop(page, at)) - line)).toBeLessThan(LINE);
      await page.keyboard.press("F11");
      await left(page);
      expect(Math.abs((await lineTop(page, at)) - line)).toBeLessThanOrEqual(1);
      expect((await areaBox(page)).scroll).toBeCloseTo(scroll, 0);
    });

  test("leaving scrolls just enough when the bars would cover the line", async ({
    page,
  }) => {
    await openLong(page);
    await placeCaret(page, 40);
    await page.keyboard.press("F11");
    await entered(page);
    await placeCaret(page, 40, 10);
    await page.keyboard.press("Escape");
    await left(page);
    const { top } = await areaBox(page);
    const line = await lineTop(page, 40);
    expect(line).toBeGreaterThanOrEqual(top - 1);
    expect(line).toBeLessThan(top + LINE);
  });

  test("a caret scrolled out of view gives way to the first line on screen", async ({
    page,
  }) => {
    await openLong(page);
    await placeCaret(page, 5);
    await page.keyboard.press("F11");
    await entered(page);
    const first = 50;
    await writing(page)
      .locator("p")
      .nth(first)
      .evaluate((node) => {
        const area = node.closest("[data-frame-body]");
        area.scrollTop +=
          node.getBoundingClientRect().top - area.getBoundingClientRect().top;
      });
    await settled(page);
    await page.keyboard.press("Escape");
    await left(page);
    const { top } = await areaBox(page);
    expect(Math.abs((await lineTop(page, first)) - top)).toBeLessThan(LINE);
  });

  test("the spare room at the start goes away once scrolled past, without a jump", async ({
    page,
  }) => {
    await openLong(page);
    await placeCaret(page, 0, null);
    await page.keyboard.press("F11");
    await entered(page);
    const lead = () =>
      page.evaluate(() =>
        document
          .querySelector("[data-frame]:not([inert]) [data-frame-body]")
          .style.getPropertyValue("--focus-lead"),
      );
    expect(Number.parseFloat(await lead())).toBeGreaterThan(LINE);
    const line = await lineTop(page, 30);
    const { scroll } = await areaBox(page);
    await page.evaluate(() => {
      document.querySelector(
        "[data-frame]:not([inert]) [data-frame-body]",
      ).scrollTop = 600;
    });
    await settled(page);
    expect(await lead()).toBe("");
    expect(
      Math.abs(line - (await lineTop(page, 30)) - (600 - scroll)),
    ).toBeLessThanOrEqual(1);
  });

  for (const [name, prepare] of [
    ["the caret on screen", (page) => placeCaret(page, 40, 201.3)],
    [
      "the caret scrolled out of view",
      async (page) => {
        await placeCaret(page, 5);
        await scrollOn(page, 1600.3);
      },
    ],
    [
      "a read-only vault",
      async (page) => {
        await openReadOnly(page);
        await scrollOn(page, 2000);
      },
    ],
  ])
    test(`fifty rounds save nothing and do not drift: ${name}`, async ({
      page,
    }) => {
      await openLong(page);
      await prepare(page);
      const line = await lineTop(page, 40);
      const { scroll } = await areaBox(page);
      const count = await saves(page);
      for (let round = 0; round < 50; round += 1) {
        await page.keyboard.press("F11");
        await expect(exit(page)).toBeVisible();
        await page.keyboard.press("F11");
        await expect(exit(page)).toHaveCount(0);
      }
      await left(page);
      expect((await areaBox(page)).scroll).toBeCloseTo(scroll, 0);
      expect(Math.abs((await lineTop(page, 40)) - line)).toBeLessThanOrEqual(1);
      expect(await saves(page)).toBe(count);
    });

  test("a line picked in focus mode is the one that stands still", async ({
    page,
  }) => {
    await openLong(page);
    await placeCaret(page, 5);
    await scrollOn(page, 1600);
    await page.keyboard.press("F11");
    await entered(page);
    const { scroll } = await areaBox(page);
    await writing(page).locator("p").nth(50).click();
    await settled(page);
    expect((await areaBox(page)).scroll).toBeCloseTo(scroll, 0);
    const line = await lineTop(page, 50);
    await page.keyboard.press("Escape");
    await left(page);
    expect(Math.abs((await lineTop(page, 50)) - line)).toBeLessThanOrEqual(1);
  });
});

test("case 2: two frames become one and come back with the same split", async ({
  page,
}) => {
  await openLong(page, { side: true });
  const boxes = () =>
    page.locator("[data-frame]").evaluateAll((frames) =>
      frames.map((frame) => {
        const { left, width, top, height } = frame.getBoundingClientRect();
        return [left, width, top, height].map(Math.round);
      }),
    );
  // Khung phụ đang sửa và đang cuộn dở.
  await page.locator('[data-role="side"] [data-frame-body]').click();
  await page.keyboard.press("Control+Shift+E");
  await expect(writing(page)).toContainText("Chợ 1.");
  await page
    .locator('[data-role="main"] [data-frame-body]')
    .evaluate((area) => {
      area.scrollTop = 500;
    });
  await placeCaret(page, 20);
  const before = await boxes();
  await page.keyboard.press("F11");
  await entered(page);
  await expect(shownFrames(page)).toHaveCount(1);
  await expect(writing(page)).toContainText("Chợ 1.");
  expect((await shownFrames(page).boundingBox()).width).toBe(1440);
  await page.keyboard.press("Escape");
  await left(page);
  await expect(shownFrames(page)).toHaveCount(2);
  expect(await boxes()).toEqual(before);
  expect(
    await page
      .locator('[data-role="main"] [data-frame-body]')
      .evaluate((area) => area.scrollTop),
  ).toBe(500);
});

test("case 2: a tab scrolled while in focus mode keeps its new place", async ({
  page,
}) => {
  await openLong(page);
  await page.keyboard.press("Control+t");
  await page
    .locator("[data-panel]:not([inert]) .openers button", { hasText: "Chợ" })
    .first()
    .click();
  // Khung ở tab đang ẩn không mang `inert` riêng: tìm trong tab đang mở.
  const area = page.locator(
    "[data-panel]:not([inert]) [data-frame]:not([inert]) [data-frame-body]",
  );
  const shown = async (name) => {
    await expect(area.filter({ hasText: `${name} 1.` })).toBeVisible();
    await settled(page);
  };
  const scrollOf = (name) =>
    area.filter({ hasText: `${name} 1.` }).evaluate((node) => node.scrollTop);
  await shown("Chợ");
  await page.keyboard.press("Control+Tab");
  await shown("Bến");
  await placeCaret(page, 40);
  const scroll = await scrollOf("Bến");
  await page.keyboard.press("F11");
  await entered(page);
  await page.keyboard.press("Control+Tab");
  await shown("Chợ");
  const moved = 1200;
  await area.evaluate((node, top) => {
    node.scrollTop = top;
  }, moved);
  await settled(page);
  await page.keyboard.press("Control+Tab");
  await shown("Bến");
  await page.keyboard.press("Escape");
  await left(page);
  expect(await scrollOf("Bến")).toBeCloseTo(scroll, 0);
  await page.keyboard.press("Control+Tab");
  await shown("Chợ");
  expect(Math.abs((await scrollOf("Chợ")) - moved)).toBeLessThan(LINE);
});

test("case 3: a word being composed survives F11, and its Esc is the input method's", async ({
  page,
}) => {
  await openLong(page);
  await placeCaret(page, 40);
  const cdp = await page.context().newCDPSession(page);
  const compose = (text) =>
    cdp.send("Input.imeSetComposition", {
      text,
      selectionStart: text.length,
      selectionEnd: text.length,
    });
  const press = (code, key) =>
    writing(page).evaluate(
      (node, { code, key }) =>
        node.dispatchEvent(
          new KeyboardEvent("keydown", {
            key,
            code,
            isComposing: true,
            bubbles: true,
            cancelable: true,
          }),
        ),
      { code, key },
    );
  await compose("tiê");
  await press("F11", "Process");
  await entered(page);
  await compose("tiến");
  await press("Escape", "Escape");
  await expect(exit(page)).toBeVisible();
  await cdp.send("Input.insertText", { text: "tiến" });
  await expect(writing(page).locator("p").nth(40)).toContainText("Bếntiến");
});

test("case 4: Esc closes the menu, the floating bar and the find bar before leaving", async ({
  page,
}) => {
  await openLong(page);
  await placeCaret(page, 40);
  await page.keyboard.press("F11");
  await entered(page);
  for (let count = 0; count < 3; count += 1)
    await page.keyboard.press("Shift+ArrowRight");
  const floating = page.locator("[data-selection-bar]");
  await expect(floating).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(floating).toBeHidden();
  await expect(exit(page)).toBeVisible();
  await button(page, "Chèn").click();
  await expect(page.getByRole("menu")).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(page.getByRole("menu")).toHaveCount(0);
  await expect(exit(page)).toBeVisible();
  // Thanh Tìm mở nhưng focus đã về bài.
  await page.keyboard.press("Control+f");
  await expect(page.locator(".find-bar")).toBeVisible();
  await writing(page).focus();
  await page.keyboard.press("Escape");
  await expect(page.locator(".find-bar")).toHaveCount(0);
  await expect(exit(page)).toBeVisible();
  await page.keyboard.press("Control+p");
  await expect(page.locator("dialog[open]")).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(page.locator("dialog[open]")).toHaveCount(0);
  await expect(exit(page)).toBeVisible();
  await page.keyboard.press("Escape");
  await left(page);
});

test.describe("case 4: Esc belongs to the quick idea box while it is open", () => {
  const box = (page) => page.locator("[data-quick-idea]");
  const field = (page) => box(page).getByRole("textbox");
  const openBox = async (page) => {
    await page.keyboard.press("Control+Shift+I");
    await expect(field(page)).toBeFocused();
  };
  test.beforeEach(async ({ page }) => {
    await openLong(page);
    await placeCaret(page, 40);
    await page.keyboard.press("F11");
    await entered(page);
  });

  test("Esc closes the box, the next one leaves", async ({ page }) => {
    await openBox(page);
    await page.keyboard.type("y moi");
    await page.keyboard.press("Escape");
    await expect(box(page)).toBeHidden();
    await settled(page);
    await expect(exit(page)).toBeVisible();
    await expect(writing(page)).toBeFocused();
    await page.keyboard.press("Escape");
    await left(page);
  });

  test("opened over a selection: the box, the floating bar, then out", async ({
    page,
  }) => {
    for (let count = 0; count < 3; count += 1)
      await page.keyboard.press("Shift+ArrowRight");
    const floating = page.locator("[data-selection-bar]");
    await expect(floating).toBeVisible();
    await openBox(page);
    await page.keyboard.press("Escape");
    await expect(box(page)).toBeHidden();
    await expect(floating).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(floating).toBeHidden();
    await settled(page);
    await expect(exit(page)).toBeVisible();
    await page.keyboard.press("Escape");
    await left(page);
  });

  test("a box still saving, then failing, keeps focus mode", async ({
    page,
  }) => {
    await openBox(page);
    await page.evaluate(() =>
      globalThis.lilikanSample.faults.push({
        command: "ideaCreate",
        hold: true,
        code: "db.busy",
      }),
    );
    await page.keyboard.type("y moi");
    await page.keyboard.press("Enter");
    await expect
      .poll(() => page.evaluate(() => globalThis.lilikanSample.held.length))
      .toBe(1);
    await page.keyboard.press("Escape");
    await settled(page);
    await expect(box(page)).toBeVisible();
    await expect(exit(page)).toBeVisible();
    await page.evaluate(() => globalThis.lilikanSample.held.shift()());
    await expect(button(box(page), "Thử lại")).toBeVisible();
    await button(box(page), "Thử lại").focus();
    await page.keyboard.press("Escape");
    await expect(box(page)).toBeHidden();
    await settled(page);
    await expect(exit(page)).toBeVisible();
  });
});

test("case 4: a box put away with the tool column does not hold on to Esc", async ({
  page,
}) => {
  await openLong(page);
  await placeCaret(page, 40);
  await button(page, "Sắp xếp và ẩn").click();
  const arrange = page.getByRole("dialog");
  await expect(arrange).toBeVisible();
  await page.keyboard.press("F11");
  await entered(page);
  await expect(arrange).toBeHidden();
  await page.keyboard.press("Escape");
  await left(page);
});

test.describe("case 4: a layer still open but out of sight does not hold on to Esc", () => {
  // Focus rơi về `body` trước khi về bài (hay gặp ở máy chậm) thì `ArrangeTools` không tự đóng.
  const layer = (page) =>
    page.locator(':popover-open[role="dialog"]:has([data-tool])');
  test.beforeEach(async ({ page }) => {
    await openLong(page);
    await placeCaret(page, 40);
    await button(page, "Sắp xếp và ẩn").click();
    await expect(layer(page)).toBeVisible();
    await page.evaluate(() => document.activeElement.blur());
    await page.keyboard.press("F11");
    await entered(page);
    await expect(layer(page)).toHaveCount(1);
    await expect(layer(page)).toBeHidden();
  });

  test("Esc leaves", async ({ page }) => {
    await page.keyboard.press("Escape");
    await left(page);
  });

  test("a box in sight still takes Esc first", async ({ page }) => {
    const box = page.locator("[data-quick-idea]");
    await page.keyboard.press("Control+Shift+I");
    await expect(box.getByRole("textbox")).toBeFocused();
    await expect(layer(page)).toHaveCount(1);
    await page.keyboard.press("Escape");
    await expect(box).toBeHidden();
    await settled(page);
    await expect(exit(page)).toBeVisible();
    await page.keyboard.press("Escape");
    await left(page);
  });
});

test("case 5: a failed save shows at the end of a long chapter, with a way to retry", async ({
  page,
}) => {
  await openLong(page);
  await placeCaret(page, PARAGRAPHS - 1);
  await page.keyboard.press("F11");
  await entered(page);
  await page.evaluate(() => {
    globalThis.lilikanSample.faults.push(
      ...Array.from({ length: 200 }, () => ({
        command: "edDocSave",
        code: "db.disk_full",
      })),
    );
  });
  await page.keyboard.type("Q");
  const cause = page.locator("[data-save-cause]");
  // Hết giờ chờ tự lưu, rồi thêm một lượt app tự thử lại.
  await expect(cause).toBeInViewport({ timeout: 15_000 });
  await page.keyboard.type("W");
  await expect(writing(page)).toContainText("QW");
  await expect(exit(page)).toBeInViewport();
  await page.evaluate(() => {
    globalThis.lilikanSample.faults.length = 0;
  });
  await button(cause, "Thử lại").click();
  await expect(cause).toHaveCount(0);
  await expect(writing(page)).toBeFocused();
});

test.describe("case 6: the window strip slides over the paper", () => {
  test.beforeEach(async ({ page }) => {
    await openLong(page);
    await placeCaret(page, 40);
    await page.mouse.move(700, 400);
    await page.keyboard.press("F11");
    await entered(page);
  });

  test("the top edge brings it, leaving hides it after 1.2 s", async ({
    page,
  }) => {
    const line = await lineTop(page, 40);
    await page.mouse.move(700, 10);
    await expect(frameBar(page)).toBeHidden();
    await page.mouse.move(700, 2);
    await expect(frameBar(page)).toBeVisible();
    await page.waitForTimeout(1500);
    await expect(button(frameBar(page), "Đóng")).toBeVisible();
    expect(await lineTop(page, 40)).toBe(line);
    await page.mouse.move(700, 300);
    await page.waitForTimeout(700);
    await expect(frameBar(page)).toBeVisible();
    await expect(frameBar(page)).toBeHidden({ timeout: 1500 });
  });

  test("Alt alone toggles it; Alt with another key does not", async ({
    page,
  }) => {
    await page.keyboard.press("Alt+z");
    await expect(frameBar(page)).toBeHidden();
    await page.keyboard.press("Alt");
    await expect(frameBar(page)).toBeVisible();
    await page.keyboard.press("Alt");
    await expect(frameBar(page)).toBeHidden({ timeout: 600 });
    await page.keyboard.press("Alt");
    await expect(frameBar(page)).toBeVisible();
    await expect(frameBar(page)).toBeHidden({ timeout: 2500 });
  });
});

const quickOpen = async (page, name) => {
  await page.keyboard.press("Control+p");
  await expect(page.locator("dialog[open]")).toBeVisible();
  await expect(page.locator("dialog[open]")).not.toContainText("Đang tải…");
  await page.keyboard.type(name);
  await expect(
    page.locator("dialog[open] [role=option]").first(),
  ).toContainText(name);
  await page.keyboard.press("Enter");
};

test("case 7: another chapter opens inside focus mode; leaving the page ends it", async ({
  page,
}) => {
  await openLong(page);
  await page.keyboard.press("F11");
  await entered(page);
  await quickOpen(page, "Chợ");
  await expect(writing(page)).toContainText("Chợ 1.");
  await expect(exit(page)).toBeVisible();
  await page.keyboard.press("Control+Shift+F");
  await expect(nav(page)).toBeVisible();
  await expect(frameBar(page)).toBeVisible();
  await page.goBack();
  await expect(writing(page)).toBeVisible();
  await expect(exit(page)).toHaveCount(0);
});

test("case 7: closing the window while a save is pending shows the strip", async ({
  page,
}) => {
  await openLong(page);
  await placeCaret(page, 40);
  await page.keyboard.press("F11");
  await entered(page);
  await (await ipcOf(page)).hold("edDocSave", (await saves(page)) + 1);
  await page.keyboard.type("Q");
  await page.evaluate(() => void globalThis.lilikanSample.requestClose());
  await expect(frameBar(page)).toContainText("lưu");
  await expect(frameBar(page)).toBeVisible();
});

test("case 8: a running export shows as usual and never covers the way out", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1100, height: 600 });
  await openLong(page);
  await page.keyboard.press("F11");
  await entered(page);
  await page.keyboard.press("Control+Shift+P");
  await page.keyboard.type(">Xuất Markdown");
  await page.keyboard.press("Enter");
  const way = await exit(page).boundingBox();
  const clear = async (locator) => {
    await expect(locator).toBeVisible();
    const box = await locator.boundingBox();
    expect(
      box.x >= way.x + way.width || box.y + box.height <= way.y,
      JSON.stringify({ box, way }),
    ).toBe(true);
  };
  await clear(page.locator(".job-slot"));
  await button(page.locator(".job-slot"), "Thu gọn thẻ việc nền").click();
  await clear(page.locator(".outside-status"));
  await exit(page).click();
  await left(page);
  await expect(page.locator(".outside-status")).toBeVisible();
});

for (const width of [1100, 1440])
  test(
    `case 8: an undo toast works and stays clear of the exit at ${width} px`,
    { tag: width === 1100 ? [] : "@lap" },
    async ({ page }) => {
      await page.setViewportSize({ width, height: 600 });
      await openLong(page);
      await placeCaret(page, 40);
      await page.keyboard.press("F11");
      await entered(page);
      await page.keyboard.press("Shift+End");
      await button(
        page.locator("[data-selection-bar]"),
        "Tạo cảnh từ vùng chọn…",
      ).click();
      const dialog = page.locator("dialog[open]");
      await button(dialog, "Tạo cảnh").click();
      await expect(dialog).toHaveCount(0);
      const toast = page.locator("[data-toast]");
      await expect(button(toast, "Hoàn tác")).toBeVisible();
      const [card, way] = [
        await toast.boundingBox(),
        await exit(page).boundingBox(),
      ];
      expect(
        card.y + card.height <= way.y || card.x >= way.x + way.width,
        JSON.stringify({ card, way }),
      ).toBe(true);
      await button(toast, "Hoàn tác").click();
      await expect(page.locator("[data-scene-passage]")).toHaveCount(0);
      await expect(exit(page)).toBeVisible();
    },
  );

test("case 8: the question before closing a tab shows, and its Esc closes only it", async ({
  page,
}) => {
  await openLong(page);
  await placeCaret(page, 40);
  await page.keyboard.press("F11");
  await entered(page);
  await page.keyboard.press("Control+w");
  const question = page.locator("dialog[open]");
  await expect(button(question, "Lưu và đóng tab")).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(question).toHaveCount(0);
  await settled(page);
  await expect(exit(page)).toBeVisible();
  await expect(writing(page)).toContainText("Bến 1.");
});

test("F6 walks only the regions still on screen", async ({ page }) => {
  await openLong(page);
  await placeCaret(page, 40);
  await page.keyboard.press("F11");
  await entered(page);
  const region = () =>
    page.evaluate(() => {
      const { activeElement: at } = document;
      if (at.closest("[inert]")) return "hidden";
      if (at.closest("[data-toolbar]")) return "toolbar";
      if (at.closest("[data-frame]")) return "frame";
      return at.closest("[data-status-bar]") ? "status" : "elsewhere";
    });
  const walked = [];
  for (let step = 0; step < 4; step += 1) {
    walked.push(await region());
    await page.keyboard.press("F6");
  }
  expect(walked).toEqual(["frame", "status", "toolbar", "frame"]);
});

test("case 9: a read-only vault can be read in focus mode", async ({
  page,
}) => {
  await openLong(page);
  await openReadOnly(page);
  const notices = page.locator("[data-studio-notices]");
  await expect(notices).toBeVisible();
  await page.keyboard.press("F11");
  await entered(page);
  await expect(notices).toBeHidden();
  await page.keyboard.press("Escape");
  await left(page);
  await expect(notices).toBeVisible();
});

test("case 10: F11 outside the studio does nothing and never reaches the browser", async ({
  page,
}) => {
  await page.goto("/");
  await expect(button(page, "+ Tạo Truyện")).toBeVisible();
  await page.evaluate(() => {
    globalThis.addEventListener("keydown", (event) => {
      globalThis.prevented = event.defaultPrevented;
    });
  });
  await page.keyboard.press("F11");
  expect(await page.evaluate(() => globalThis.prevented)).toBe(true);
  await expect(nav(page)).toBeVisible();
  await expect(exit(page)).toHaveCount(0);
});

test("case 11: quick open to a chapter in the hidden frame shows that frame", async ({
  page,
}) => {
  await openLong(page, { side: true });
  await placeCaret(page, 0, null);
  await page.keyboard.press("F11");
  await entered(page);
  await expect(shownFrames(page)).toContainText("Bến 1.");
  await quickOpen(page, "Chợ");
  await expect(shownFrames(page)).toHaveCount(1);
  await expect(shownFrames(page).locator(".ProseMirror")).toContainText(
    "Chợ 1.",
  );
  await expect(exit(page)).toBeVisible();
  expect(
    await page.evaluate(
      () =>
        document.activeElement.closest("[data-frame]:not([inert])") !== null,
    ),
  ).toBe(true);
});

test("case 12: a new tab, a layout change and renaming leave focus mode first", async ({
  page,
}) => {
  await openLong(page);
  const enter = async () => {
    await page.keyboard.press("F11");
    await entered(page);
  };
  await enter();
  await page.keyboard.press("Control+Backslash");
  await left(page);
  await expect(page.locator("[data-layout]:visible")).not.toHaveAttribute(
    "data-layout",
    "one",
  );
  await enter();
  await page.keyboard.press("Control+Shift+P");
  await page.keyboard.type(">Đổi tên");
  await page.keyboard.press("Enter");
  await left(page);
  await expect(
    page.locator("[data-paper-name]").getByRole("textbox"),
  ).toBeFocused();
  await page.keyboard.press("Escape");
  await writing(page).locator("p").first().click();
  await enter();
  await page.keyboard.press("Control+t");
  await left(page);
  await expect(page.getByRole("tab")).toHaveCount(2);
  // Từ Tập trung, đổi sang tab trống cũng ra.
  await page.keyboard.press("Control+Tab");
  await expect(writing(page)).toBeFocused();
  await enter();
  await page.keyboard.press("Control+Tab");
  await left(page);
});

test("case 12: opening a screen from the command palette leaves focus mode", async ({
  page,
}) => {
  await openLong(page);
  await page.keyboard.press("F11");
  await entered(page);
  await page.keyboard.press("Control+Shift+P");
  await page.keyboard.type(">Timeline");
  await expect(
    page.locator("dialog[open] [role=option]").first(),
  ).toContainText("Timeline");
  await page.keyboard.press("Enter");
  await left(page);
  await expect(page.getByRole("heading", { name: "Timeline" })).toBeVisible();
});

for (const width of [1100, 1440])
  test(
    `the foot line keeps its exit clear of the job cards at ${width} px`,
    { tag: width === 1100 ? [] : "@lap" },
    async ({ page }) => {
      await page.setViewportSize({ width, height: 600 });
      await openLong(page);
      await page.keyboard.press("F11");
      await entered(page);
      const box = await exit(page).boundingBox();
      expect(box.x + box.width).toBeLessThan(width / 2);
      expect(box.y + box.height).toBeLessThanOrEqual(600);
      // Vùng viết trải hết khung để bấm chỗ trống cũng viết được (P-F01): đo bề rộng của dòng chữ.
      const line = writing(page).locator(":scope > p").first();
      const { width: paper } = await line.boundingBox();
      await exit(page).click();
      await left(page);
      await expect(writing(page)).toBeFocused();
      expect((await line.boundingBox()).width).toBeCloseTo(paper, 0);
    },
  );

test("closing an old version alone in its tab, in focus mode, goes back to writing", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1100, height: 800 });
  await openLong(page);
  await page.locator('[data-tool-button="versions"]').click();
  const column = page.locator("[data-tool-body]");
  await button(column, "Tạo phiên bản…").click();
  await button(page.getByRole("dialog"), "Lưu phiên bản").click();
  await button(
    column.locator("[data-version]").last(),
    "Mở ở khung Phụ",
  ).click();
  await button(page.getByRole("dialog"), "Mở ở tab mới").click();
  await expect(page.locator("[data-pane-text]")).toHaveCount(1);
  await settled(page);
  await page.keyboard.press("F11");
  await entered(page);
  await page.keyboard.press("Control+w");
  // Hàng đã mở nó đang bị cất cùng cột công cụ, nên không nhận được focus.
  await expect(rail(page)).toBeHidden();
  await expect(writing(page)).toBeFocused();
  await expect(exit(page)).toBeVisible();
});

test("the strip of a copied vault is put away in focus mode and comes back", async ({
  page,
}) => {
  await page.goto("/#/settings/data");
  const dialog = page.getByRole("dialog");
  await button(page, "Phục hồi toàn Thư viện…").click();
  await button(dialog, "Tiếp").click();
  await dialog
    .getByRole("textbox", { name: "Tên thư mục kho mới" })
    .fill("Kho cũ");
  await button(dialog, "Phục hồi").click();
  await button(dialog, "Mở kho mới").click();
  await page
    .getByRole("link", { name: /Mùa gió chướng/ })
    .first()
    .click();
  await button(page, "Chương mới").click();
  await expect(writing(page)).toBeFocused();
  const copy = page.getByRole("region", { name: "Kho bản sao" });
  await expect(copy).toBeVisible();
  await page.keyboard.press("F11");
  await entered(page);
  await expect(copy).toBeHidden();
  // Hàng chân còn trong cửa sổ.
  await expect(exit(page)).toBeInViewport({ ratio: 1 });
  await page.keyboard.press("Escape");
  await left(page);
  await expect(copy).toBeVisible();
});

test("a tool column covering the paper is put away and comes back as it was", async ({
  page,
}) => {
  // Hẹp hơn mức này thì cột nằm đè (P-F63).
  await page.setViewportSize({ width: 1036, height: 800 });
  await openLong(page);
  const column = rail(page).locator("[data-tool-body]");
  await rail(page).locator("[data-tool-button]").first().click();
  await expect(rail(page)).toHaveAttribute("data-tool-overlay", "true");
  await expect(column).toBeVisible();
  await placeCaret(page, 40);
  const [top, { width }] = [
    await lineTop(page, 40),
    await writing(page).boundingBox(),
  ];
  await page.keyboard.press("F11");
  await entered(page);
  await expect(column).toBeHidden();
  // Esc thuộc về ô ghi ý rồi tới Tập trung, không tới bảng đang bị cất.
  await page.keyboard.press("Control+Shift+I");
  await expect(page.locator("[data-quick-idea]")).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(page.locator("[data-quick-idea]")).toBeHidden();
  await expect(exit(page)).toBeVisible();
  await page.keyboard.press("Escape");
  await left(page);
  await expect(rail(page)).toHaveAttribute("data-tool-overlay", "true");
  await expect(column).toBeVisible();
  expect((await writing(page).boundingBox()).width).toBeCloseTo(width, 0);
  expect(Math.abs((await lineTop(page, 40)) - top)).toBeLessThanOrEqual(1);
});

test("the name on the paper: its Esc stays with the field, F2 leaves focus mode first", async ({
  page,
}) => {
  await openLong(page);
  const name = page.locator("[data-paper-name]");
  await page.keyboard.press("F11");
  await entered(page);
  await name.getByText("Bến", { exact: true }).click();
  await expect(name.locator("input")).toBeFocused();
  await page.keyboard.type("Khác");
  await page.keyboard.press("Escape");
  await expect(name.locator("input")).toHaveCount(0);
  await expect(name).toContainText("Bến");
  await expect(exit(page)).toBeVisible();
  await placeCaret(page, 2);
  await page.keyboard.press("F2");
  await left(page);
  await expect(name.locator("input")).toBeFocused();
});
