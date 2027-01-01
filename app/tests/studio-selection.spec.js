// Dọn Soạn thảo, thanh nổi và menu chuột phải (phiếu P-F03), trên bộ lệnh mẫu. Tên ca: «1.n» là Bảng ca đầu,
// «2.n» là Bảng ca của Phần 2.
import { expect, test } from "@playwright/test";
import { clipboardText } from "./support/clipboard.js";
import { paperName } from "./support/paper-name.js";

const SCENE = "Tạo cảnh từ vùng chọn…";
const LINES = ["Gió chướng về sớm.", "Hạnh bước lên cầu.", "Trời mưa."];
const BRACKETS = [
  ["Ngoặc tròn ( )", "(", ")"],
  ["Ngoặc vuông [ ]", "[", "]"],
  ["Ngoặc kép “ ”", "“", "”"],
  ["Ngoặc góc « »", "«", "»"],
  ["Gạch dài — —", "— ", " —"],
];

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 800 });
  await page.addInitScript(() => {
    globalThis.lilikanSample = { faults: [], held: [], calls: [] };
  });
});

const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const frame = (page, title) =>
  page.locator("[data-frame]:not([inert])").filter({
    has: page.locator("section > header .name", { hasText: title }),
  });
const text = (scope) => scope.locator(".ProseMirror");
const bar = (page) => page.locator("[data-selection-bar]");
const menu = (page) => page.getByRole("menu", { name: "Lệnh trong bài" });
const menuItem = (page, name) =>
  menu(page).getByRole(
    /Đậm|Nghiêng/.test(name) ? "menuitemcheckbox" : "menuitem",
    {
      name,
    },
  );
const formatBar = (page) =>
  page.getByRole("toolbar", { name: "Thanh định dạng" });
const railButtons = (page) =>
  page.locator("nav.rail:not([data-position]) button");
const chosen = (page) => page.evaluate(() => String(getSelection()));
const lines = (page) => text(page).first().locator("p").allTextContents();

async function write(page, paragraphs) {
  await expect(text(page).first()).toBeFocused();
  for (const [index, line] of paragraphs.entries()) {
    if (index > 0) await page.keyboard.press("Enter");
    if (line) await page.keyboard.insertText(line);
  }
}

async function newChapter(page, title, paragraphs) {
  await button(page, "Chương mới").click();
  await write(page, paragraphs);
  await paperName(page).click();
  await page.keyboard.type(title);
  await page.keyboard.press("Enter");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(title);
  await expect(page.locator("[data-status-save]")).toContainText("Đã lưu");
}

async function openChapter(page, paragraphs = LINES) {
  await page.goto("/");
  await button(page, "+ Tạo Truyện").click();
  await newChapter(page, "Cầu", paragraphs);
}

async function reopen(page, query) {
  const { hash } = new URL(page.url());
  await page.goto(`/?${query}${hash}`);
  await expect(text(page).first()).toBeVisible();
}

// «Cầu» là bản chính đang sửa, «Thư» ở khung bên chỉ đọc.
async function openPair(page) {
  await page.goto("/");
  await button(page, "+ Tạo Truyện").click();
  await newChapter(page, "Thư", ["Lá thư cũ.", "Mực đã phai."]);
  await page.getByRole("link", { name: /^(← |Về )/ }).click();
  await newChapter(page, "Cầu", LINES);
  await page.getByRole("button", { name: /^Bố cục của tab/ }).click();
  await page
    .getByRole("menuitemradio", { name: "Hai cột", exact: true })
    .click();
  await page
    .locator("[data-panel]:not([inert]) .openers button", { hasText: "Thư" })
    .first()
    .click();
  await expect(text(frame(page, "Thư"))).toContainText("Lá thư cũ.");
}

// Bài mất rồi nhận lại focus. ProseMirror đối chiếu vùng chọn thêm một lần, 20 ms sau khi nhận focus; phím bấm trước
// lúc đó có thể bị trả lại chỗ cũ, mà tác giả không bấm nhanh tới vậy. Hẹn giờ đặt trong trang, sau lượt của
// ProseMirror và dài hơn, nên luôn chạy sau lượt đó, kể cả khi máy bận.
const refocus = (page) =>
  text(page).evaluate(
    (root) =>
      new Promise((settled) => {
        root.blur();
        root.focus();
        setTimeout(settled, 40);
      }),
  );

// Bôi như tác giả kéo chuột từ (đoạn, vị trí) tới (đoạn, vị trí); đoạn đếm từ 1.
async function select(scope, [fromNo, from], [toNo, to]) {
  const area = text(scope).first();
  if ((await area.getAttribute("contenteditable")) === "true")
    await area.evaluate((root) => root.focus({ preventScroll: true }));
  await area.evaluate(
    (root, [a, x, b, y]) => {
      const point = (no, offset) => {
        const walker = document.createTreeWalker(
          root.querySelectorAll("p")[no - 1],
          NodeFilter.SHOW_TEXT,
        );
        let left = offset;
        let node = walker.nextNode();
        while (left > node.length) {
          left -= node.length;
          node = walker.nextNode();
        }
        return [node, left];
      };
      getSelection().setBaseAndExtent(...point(a, x), ...point(b, y));
    },
    [fromNo, from, toNo, to],
  );
}

// Tọa độ giữa chữ thứ `at` của đoạn.
const pointOf = (scope, no, at) =>
  text(scope)
    .first()
    .evaluate(
      (root, [paragraph, offset]) => {
        const range = document.createRange();
        const node = document
          .createTreeWalker(
            root.querySelectorAll("p")[paragraph - 1],
            NodeFilter.SHOW_TEXT,
          )
          .nextNode();
        range.setStart(node, offset);
        range.setEnd(node, offset + 1);
        const box = range.getBoundingClientRect();
        return { x: box.left + box.width / 2, y: box.top + box.height / 2 };
      },
      [no, at],
    );
const rightClick = async (page, scope, no, at) => {
  const { x, y } = await pointOf(scope, no, at);
  await page.mouse.click(x, y, { button: "right" });
};
const selectionBox = (page) =>
  page.evaluate(() => {
    const { top, bottom } = getSelection()
      .getRangeAt(0)
      .getBoundingClientRect();
    return { top, bottom };
  });
const token = (page, name, property) =>
  page.evaluate(
    ([variable, key]) => {
      const probe = document.createElement("span");
      probe.style.setProperty(key, `var(${variable})`);
      document.body.append(probe);
      const value = getComputedStyle(probe).getPropertyValue(key);
      probe.remove();
      return value;
    },
    [name, property],
  );
const styleOf = (locator, property) =>
  locator.evaluate(
    (node, key) => getComputedStyle(node).getPropertyValue(key),
    property,
  );

test.describe("1 · dọn Soạn thảo", () => {
  test("1.1 a read-only vault says so in the shared band, not as another frame's right", async ({
    page,
  }) => {
    await openChapter(page);
    await reopen(page, "vault=read-only");
    await expect(
      page.getByRole("status").filter({
        hasText: "Kho đang mở chỉ đọc. Bạn vẫn xem được nhưng chưa sửa được.",
      }),
    ).toHaveCount(1);
    await expect(page.getByText("chỉ đọc ở khung này")).toHaveCount(0);
  });

  test("1.2 dim format buttons say why and still take the focus", async ({
    page,
  }) => {
    await openChapter(page);
    const bold = button(formatBar(page), "Đậm");
    await expect(bold).toHaveAccessibleDescription("Đậm (Ctrl+B)");
    await page.keyboard.press("Control+t");
    await expect(bold).toHaveAttribute("aria-disabled", "true");
    await expect(bold).toHaveAccessibleDescription(
      "Đậm (Ctrl+B) · Quyền sửa đang ở khung khác",
    );
    await reopen(page, "vault=read-only");
    await expect(bold).toHaveAccessibleDescription(
      "Đậm (Ctrl+B) · Kho chỉ đọc",
    );
    await bold.focus();
    await expect(bold).toBeFocused();
  });

  test("1.3 F6 and Shift+F6 go through every region on screen", async ({
    page,
  }) => {
    // Đủ rộng để mở cột công cụ mà hai khung vẫn cùng hiện.
    await page.setViewportSize({ width: 1900, height: 800 });
    await openPair(page);
    const inFrame = (title) => async () =>
      expect
        .poll(() =>
          frame(page, title).evaluate((node) =>
            node.contains(document.activeElement),
          ),
        )
        .toBe(true);
    const on = (locator) => () => expect(locator).toBeFocused();
    const stops = [
      on(page.locator('nav[data-position] [aria-current="page"]')),
      on(page.locator('[data-tab-strip] [aria-selected="true"]')),
      on(formatBar(page).locator('[tabindex="0"]')),
      inFrame("Cầu"),
      inFrame("Thư"),
      on(railButtons(page).first()),
      on(page.locator("[data-status-bar] button:visible").first()),
    ];
    await page.locator('nav[data-position] [aria-current="page"]').focus();
    for (const stop of [...stops.slice(1), stops[0]]) {
      await page.keyboard.press("F6");
      await stop();
    }
    for (const stop of stops.toReversed()) {
      await page.keyboard.press("Shift+F6");
      await stop();
    }
    // Công cụ đang mở thì vào đúng nút của nó.
    const open = railButtons(page).first();
    await open.click();
    await expect(open).toHaveAttribute("aria-pressed", "true");
    // Focus trong bảng cũng là ở cột công cụ.
    await page.locator("[data-tool-body] textarea").first().focus();
    await page.keyboard.press("Shift+F6");
    await inFrame("Thư")();
    await text(frame(page, "Thư")).click();
    await page.keyboard.press("F6");
    await expect(open).toBeFocused();
  });

  test("1.4 the floating bar hides for the find bar and when the focus leaves the frame", async ({
    page,
  }) => {
    await openChapter(page);
    await select(page, [1, 0], [1, 3]);
    await expect(bar(page)).toBeVisible();
    await page.keyboard.press("Control+f");
    await expect(page.getByRole("search")).toBeVisible();
    await expect(bar(page)).toHaveCount(0);
    await page.keyboard.press("Escape");
    await select(page, [2, 0], [2, 4]);
    await expect(bar(page)).toBeVisible();
    await railButtons(page).first().focus();
    await expect(bar(page)).toHaveCount(0);
    await text(page).focus();
    await expect(bar(page)).toBeVisible();
    // Trong thanh và trong hộp của chính thanh thì không ẩn; đóng hộp thì về đúng nút.
    await button(bar(page), SCENE).click();
    await page.getByRole("dialog").getByRole("textbox").focus();
    await page.keyboard.press("Escape");
    await expect(button(bar(page), SCENE)).toBeFocused();
  });

  test("1.5 the style button and the find input have a control border in all six themes", async ({
    page,
  }) => {
    await openChapter(page);
    await page.keyboard.press("Control+f");
    const seen = new Set();
    for (const theme of ["sys", "sang", "giay_am", "nga", "dong_co", "dark"]) {
      await page.evaluate((name) => {
        document.documentElement.dataset.chuDe = name;
      }, theme);
      const line = await token(page, "--color-control-line", "color");
      seen.add(line);
      for (const control of [
        formatBar(page).getByRole("button", { name: /^Kiểu đoạn/ }),
        page.getByRole("search").getByRole("textbox"),
      ])
        await expect
          .poll(() => styleOf(control, "border-top-color"))
          .toBe(line);
    }
    expect(seen.size).toBeGreaterThan(3);
  });

  test("1.6 the way back is no larger than body text", async ({ page }) => {
    await openChapter(page);
    const back = page.locator("[data-tab-strip] a.back");
    expect(parseFloat(await styleOf(back, "font-size"))).toBeLessThanOrEqual(
      parseFloat(await token(page, "--font-size-body", "font-size")),
    );
  });

  test("1.7 the ⋯ menu is named after the document, for a draft too", async ({
    page,
  }) => {
    await page.goto("/");
    await page
      .getByRole("button", { name: /Tạo nháp$/ })
      .first()
      .click();
    await expect(text(page)).toBeFocused();
    await expect(button(page, "Lệnh của tài liệu")).toBeVisible();
  });

  test("1.8 arrows walk the tool rail and Esc returns to the text", async ({
    page,
  }) => {
    await openChapter(page);
    const buttons = railButtons(page);
    const last = (await buttons.count()) - 1;
    await buttons.first().focus();
    await page.keyboard.press("ArrowDown");
    await expect(buttons.nth(1)).toBeFocused();
    await page.keyboard.press("ArrowUp");
    await expect(buttons.first()).toBeFocused();
    await page.keyboard.press("End");
    await expect(buttons.nth(last)).toBeFocused();
    await expect(buttons.nth(last)).toHaveAttribute(
      "aria-label",
      "Sắp xếp và ẩn",
    );
    // Lớp đang mở thì Esc đóng lớp trước, lần sau mới về vùng viết.
    await page.keyboard.press("Enter");
    await expect(
      page.getByRole("dialog", { name: "Sắp xếp và ẩn" }),
    ).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(
      page.getByRole("dialog", { name: "Sắp xếp và ẩn" }),
    ).toBeHidden();
    await expect(buttons.nth(last)).toBeFocused();
    await page.keyboard.press("Escape");
    await expect(text(page)).toBeFocused();
    await buttons.first().focus();
    await page.keyboard.press("Enter");
    await expect(buttons.first()).toHaveAttribute("aria-pressed", "true");
  });

  test("1.9 a command run right after selecting reaches the new selection", async ({
    page,
  }) => {
    await openChapter(page);
    await text(page).focus();
    // Bôi và mở Bảng lệnh trong cùng một nhịp: trình duyệt chưa kịp báo vùng chọn đổi.
    await text(page).evaluate((root) => {
      const node = root.querySelector("p").firstChild;
      getSelection().setBaseAndExtent(node, 0, node, 3);
      root.dispatchEvent(
        new KeyboardEvent("keydown", {
          key: "P",
          code: "KeyP",
          ctrlKey: true,
          shiftKey: true,
          bubbles: true,
          cancelable: true,
        }),
      );
    });
    await expect(page.getByRole("dialog", { name: "Bảng lệnh" })).toBeVisible();
    await page.keyboard.type(">dam");
    await page.keyboard.press("Enter");
    await expect(text(page).locator("strong")).toHaveText("Gió");
  });

  test("1.9 Home pressed right after the text takes the focus is not undone", async ({
    page,
  }) => {
    await openChapter(page);
    await refocus(page);
    await page.keyboard.press("Control+End");
    for (let turn = 0; turn < 5; turn += 1) {
      await refocus(page);
      await page.keyboard.press("Control+Home");
      for (let step = 0; step < 3; step += 1)
        await page.keyboard.press("Shift+ArrowRight");
      expect(await chosen(page)).toBe("Gió");
      await page.keyboard.press("Control+End");
      await expect.poll(() => chosen(page)).toBe("");
    }
  });

  test("1.8 with no frame to edit, Esc on the rail goes to the frame last viewed", async ({
    page,
  }) => {
    await openPair(page);
    await reopen(page, "vault=read-only");
    await page.getByRole("button", { name: /^Bố cục của tab/ }).click();
    await page
      .getByRole("menuitemradio", { name: "Hai cột", exact: true })
      .click();
    await page
      .locator("[data-panel]:not([inert]) .openers button", { hasText: "Thư" })
      .first()
      .click();
    await text(frame(page, "Thư")).click();
    await railButtons(page).first().focus();
    await page.keyboard.press("Escape");
    await expect(frame(page, "Thư").locator("[data-frame-body]")).toBeFocused();
  });
});

test.describe("2 · thanh nổi và menu chuột phải", () => {
  test("2.1 the goal, from the bar", async ({ page }) => {
    await openChapter(page);
    await select(page, [1, 0], [1, 10]);
    await expect(bar(page).getByRole("button")).toHaveCount(5);
    expect(
      await bar(page)
        .getByRole("button")
        .evaluateAll((all) =>
          all.map(
            (item) =>
              item.getAttribute("aria-label") ?? item.textContent.trim(),
          ),
        ),
    ).toEqual(["Đậm", "Nghiêng", "Ngoặc", "Ghi chú", SCENE]);
    await button(bar(page), "Nghiêng").click();
    await expect(text(page).locator("em")).toHaveText("Gió chướng");
    expect(await chosen(page)).toBe("Gió chướng");
    await expect(button(bar(page), "Nghiêng")).toHaveAttribute(
      "aria-pressed",
      "true",
    );
    await expect(text(page)).toBeFocused();
  });

  for (const open of ["mouse", "ContextMenu", "Shift+F10"])
    test(`2.1 the menu of the app opens by ${open} with the same commands`, async ({
      page,
    }) => {
      await openChapter(page);
      await select(page, [1, 0], [1, 10]);
      if (open === "mouse") await rightClick(page, page, 1, 5);
      else await page.keyboard.press(open);
      await expect(menu(page)).toBeVisible();
      await expect(bar(page)).toHaveCount(0);
      const names = await menu(page)
        .locator('[role^="menuitem"] .label')
        .allTextContents();
      expect(names.map((name) => name.trim())).toEqual([
        "Cắt",
        "Sao chép",
        "Dán",
        "Đậm",
        "Nghiêng",
        ...BRACKETS.map(([name]) => name),
        "Ghi chú",
        SCENE,
      ]);
      await menuItem(page, "Đậm").click();
      await expect(text(page).locator("strong")).toHaveText("Gió chướng");
      expect(await chosen(page)).toBe("Gió chướng");
      await expect(text(page)).toBeFocused();
    });

  for (const [index, [name, before, after]] of BRACKETS.entries())
    test(`2.2 ${name} wraps the trimmed selection in one undo step`, async ({
      page,
    }) => {
      await openChapter(page);
      // Vùng bôi có khoảng trắng ở cả hai đầu: « chướng ».
      await select(page, [1, 3], [1, 11]);
      if (index % 2 === 0) {
        await button(bar(page), "Ngoặc").click();
        await page.getByRole("menuitem", { name }).click();
      } else {
        await rightClick(page, page, 1, 6);
        await menuItem(page, name).click();
      }
      await expect
        .poll(() => lines(page))
        .toEqual([`Gió ${before}chướng${after} về sớm.`, LINES[1], LINES[2]]);
      expect(await chosen(page)).toBe("chướng");
      await page.keyboard.press("Control+z");
      await expect.poll(() => lines(page)).toEqual(LINES);
    });

  test("2.2 by keyboard the focus stays on the bar and the brackets take the marks beside them", async ({
    page,
  }) => {
    await openChapter(page);
    await select(page, [1, 0], [1, 3]);
    await button(bar(page), "Đậm").focus();
    await page.keyboard.press("Enter");
    await expect(text(page).locator("strong")).toHaveText("Gió");
    await page.keyboard.press("ArrowRight");
    await page.keyboard.press("ArrowRight");
    await expect(button(bar(page), "Ngoặc")).toBeFocused();
    await page.keyboard.press("Enter");
    await page.keyboard.press("Enter");
    await expect(text(page).locator("strong")).toHaveText("(Gió)");
    await expect(button(bar(page), "Ngoặc")).toBeFocused();
  });

  test("2.3 the bar stands above the selection and drops below at the top edge", async ({
    page,
  }) => {
    await page.setViewportSize({ width: 1100, height: 700 });
    await openChapter(
      page,
      Array.from({ length: 60 }, (_, index) => `Đoạn thứ ${index + 1}.`),
    );
    const boxes = async () => {
      const box = await bar(page).boundingBox();
      return { bar: box, text: await selectionBox(page) };
    };
    await text(page)
      .locator("p")
      .nth(29)
      .evaluate((node) => node.scrollIntoView({ block: "center" }));
    await select(page, [30, 0], [30, 4]);
    await expect(bar(page)).toBeVisible();
    await expect
      .poll(async () => {
        const at = await boxes();
        return at.bar.y + at.bar.height <= at.text.top;
      })
      .toBe(true);
    // Cuộn dòng đang bôi tới sát mép trên của khung.
    await text(page).evaluate((root) => {
      const body = root.closest("[data-frame-body]");
      const line = root.querySelectorAll("p")[29].getBoundingClientRect();
      body.scrollTop += line.top - body.getBoundingClientRect().top - 2;
    });
    await expect
      .poll(async () => {
        const at = await boxes();
        return at.bar.y >= at.text.bottom;
      })
      .toBe(true);
    // Bôi cả bài: thanh còn trong cửa sổ, không che dòng có con trỏ.
    await text(page)
      .locator("p")
      .nth(29)
      .evaluate((node) => node.scrollIntoView({ block: "center" }));
    await select(page, [1, 0], [30, 4]);
    await expect
      .poll(async () => {
        const box = await bar(page).boundingBox();
        const caret = await text(page)
          .locator("p")
          .nth(29)
          .evaluate((node) => {
            const { top, bottom } = node.getBoundingClientRect();
            return { top, bottom };
          });
        return (
          box.height > 20 &&
          box.y >= 0 &&
          box.y + box.height <= 700 &&
          (box.y >= caret.bottom || box.y + box.height <= caret.top)
        );
      })
      .toBe(true);
  });

  test("2.4 Esc closes the bar, its menu and the context menu and keeps the selection", async ({
    page,
  }) => {
    await openChapter(page);
    await select(page, [1, 0], [1, 10]);
    await button(bar(page), "Ngoặc").click();
    await expect(page.getByRole("menu")).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(page.getByRole("menu")).toHaveCount(0);
    await expect(bar(page)).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(bar(page)).toHaveCount(0);
    expect(await chosen(page)).toBe("Gió chướng");
    await page.keyboard.press("Shift+F10");
    await expect(menu(page)).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(menu(page)).toHaveCount(0);
    expect(await chosen(page)).toBe("Gió chướng");
    await expect(text(page)).toBeFocused();
    await page.keyboard.press("Control+b");
    await expect(text(page).locator("strong")).toHaveText("Gió chướng");
  });

  test("2.5 a read-only frame offers Copy alone, by mouse and by key", async ({
    page,
    context,
  }) => {
    await context.grantPermissions(["clipboard-read", "clipboard-write"]);
    await openPair(page);
    const side = frame(page, "Thư");
    await text(side).click();
    await select(side, [1, 0], [1, 6]);
    await expect(bar(page).getByRole("button")).toHaveCount(1);
    await button(bar(page), "Sao chép").click();
    const clipboard = () => clipboardText(page);
    await expect.poll(clipboard).toBe("Lá thư");
    // Hết vùng chọn thì thanh hết; bôi lại đúng chỗ cũ thì hiện lại.
    await page.evaluate(() => getSelection().removeAllRanges());
    await expect(bar(page)).toHaveCount(0);
    await select(side, [1, 0], [1, 6]);
    await expect(bar(page)).toBeVisible();

    await select(side, [2, 0], [2, 3]);
    await rightClick(page, side, 2, 1);
    await expect(menu(page).locator('[role^="menuitem"]')).toHaveCount(1);
    await menuItem(page, "Sao chép").click();
    await expect.poll(clipboard).toBe("Mực");

    await side.locator("[data-frame-body]").focus();
    await page.keyboard.press("ContextMenu");
    await expect(menu(page).locator('[role^="menuitem"]')).toHaveCount(1);
    await page.keyboard.press("Escape");
    await expect(side.locator("[data-frame-body]")).toBeFocused();
    await expect(text(side)).toHaveText("Lá thư cũ.Mực đã phai.");
  });

  test("2.6 cut, copy and paste go through the paste filter and keep the format", async ({
    page,
    context,
  }) => {
    await context.grantPermissions(["clipboard-read", "clipboard-write"]);
    await openChapter(page);
    await select(page, [1, 0], [1, 3]);
    await page.keyboard.press("Control+i");
    await rightClick(page, page, 1, 1);
    await menuItem(page, "Cắt").click();
    await expect
      .poll(async () => (await lines(page))[0])
      .toBe(" chướng về sớm.");
    await select(page, [3, 9], [3, 9]);
    await page.keyboard.press("Shift+F10");
    await menuItem(page, "Dán").click();
    await expect.poll(async () => (await lines(page))[2]).toBe("Trời mưa.Gió");
    await expect(text(page).locator("p").nth(2).locator("em")).toHaveText(
      "Gió",
    );
    await page.keyboard.press("Control+z");
    await expect.poll(async () => (await lines(page))[2]).toBe("Trời mưa.");

    await page.evaluate(() =>
      navigator.clipboard.write([
        new ClipboardItem({
          "text/html": new Blob(
            ['<p>An <b>toàn</b><img src="x" onerror="globalThis.hit = 1"></p>'],
            { type: "text/html" },
          ),
        }),
      ]),
    );
    await page.keyboard.press("Shift+F10");
    await menuItem(page, "Dán").click();
    await expect
      .poll(async () => (await lines(page))[2])
      .toBe("Trời mưa.An toàn");
    await expect(
      text(page).locator("img:not(.ProseMirror-separator)"),
    ).toHaveCount(0);
    expect(await page.evaluate(() => globalThis.hit)).toBeUndefined();
  });

  test("2.6 a refused paste is told and points to Ctrl+V", async ({ page }) => {
    await openChapter(page);
    await page.evaluate(() => {
      navigator.clipboard.read = () =>
        Promise.reject(new DOMException("denied", "NotAllowedError"));
    });
    await text(page).focus();
    await page.keyboard.press("Shift+F10");
    await menuItem(page, "Dán").click();
    await expect(
      page.getByText(
        "Máy không cho Lilikan lấy chữ vừa sao chép. Bấm Ctrl+V để dán.",
      ),
    ).toBeVisible();
    expect(await lines(page)).toEqual(LINES);
  });

  test("2.7 a right click outside the selection moves the caret there", async ({
    page,
  }) => {
    await openChapter(page);
    await select(page, [1, 0], [1, 10]);
    await rightClick(page, page, 2, 5);
    await expect(menu(page)).toBeVisible();
    await expect(menuItem(page, "Cắt")).toHaveAttribute(
      "aria-disabled",
      "true",
    );
    await page.keyboard.press("Escape");
    expect(await chosen(page)).toBe("");
    await page.keyboard.insertText("|");
    const [first, second] = await lines(page);
    expect(first).toBe(LINES[0]);
    expect(second).toMatch(/^Hạnh (\||b\|)/);
  });

  test("2.8 the bar waits while a word is being composed", async ({ page }) => {
    await openChapter(page);
    const client = await page.context().newCDPSession(page);
    await select(page, [2, 0], [2, 4]);
    await expect(bar(page)).toBeVisible();
    await client.send("Input.imeSetComposition", {
      text: "Hanh",
      selectionStart: 0,
      selectionEnd: 4,
    });
    await expect(bar(page)).toHaveCount(0);
    await client.send("Input.insertText", { text: "Hạnh" });
    await expect.poll(() => lines(page)).toEqual(LINES);
    await expect(bar(page)).toHaveCount(0);
    await select(page, [2, 0], [2, 4]);
    await expect(bar(page)).toBeVisible();
  });

  test("2.9 with Timeline off the bar keeps the format and drops the scene command", async ({
    page,
  }) => {
    await openChapter(page);
    await reopen(page, "timeline=off");
    await select(page, [1, 0], [1, 3]);
    await expect(button(bar(page), "Đậm")).toBeVisible();
    await expect(bar(page).getByRole("button")).toHaveCount(4);
    await page.keyboard.press("Shift+F10");
    await expect(menu(page).locator('[role^="menuitem"]')).toHaveCount(11);
  });

  test("2.9 an independent draft has the format and no scene command", async ({
    page,
  }) => {
    await page.goto("/");
    await page
      .getByRole("button", { name: /Tạo nháp$/ })
      .first()
      .click();
    await write(page, ["Nháp một."]);
    await select(page, [1, 0], [1, 4]);
    await expect(bar(page).getByRole("button")).toHaveCount(4);
  });

  test("2.10 brackets over several paragraphs open in the first and close in the last", async ({
    page,
  }) => {
    await openChapter(page);
    await select(page, [1, 4], [3, 4]);
    await button(bar(page), "Ngoặc").click();
    await page.getByRole("menuitem", { name: "Ngoặc kép “ ”" }).click();
    await expect
      .poll(() => lines(page))
      .toEqual(["Gió “chướng về sớm.", LINES[1], "Trời” mưa."]);
    await page.keyboard.press("Control+z");
    await expect.poll(() => lines(page)).toEqual(LINES);
  });

  test("2.11 the menu key opens beside the caret of a long chapter", async ({
    page,
  }) => {
    await openChapter(
      page,
      Array.from({ length: 60 }, (_, index) => `Đoạn thứ ${index + 1}.`),
    );
    await select(page, [31, 4], [31, 4]);
    await text(page)
      .locator("p")
      .nth(29)
      .evaluate((node) => node.scrollIntoView({ block: "start" }));
    const scroll = () =>
      page.locator("[data-frame-body]").evaluate((node) => node.scrollTop);
    const before = await scroll();
    await page.keyboard.press("ContextMenu");
    const at = await menu(page).boundingBox();
    const line = await text(page).locator("p").nth(30).boundingBox();
    expect(Math.abs(at.y - (line.y + line.height))).toBeLessThan(24);
    expect(at.y + at.height).toBeLessThanOrEqual(800);
    await page.keyboard.press("Escape");
    expect(await scroll()).toBe(before);
  });
});
