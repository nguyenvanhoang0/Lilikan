import { expect, test } from "@playwright/test";
import { pageOverflow, pageTop, scrollPageTo } from "./support/page-scroll.js";
import { sampleIpc } from "./support/sample-ipc.js";

// Vùng trang cuộn dưới dải khung (phiếu P-E18, A19 mục 1 · Kích thước, Mép màn hình):
//   E18-1 trang ngắn, dài: dải và ba nút đứng yên từng điểm ảnh, thanh cuộn bắt đầu dưới dải, sát mép phải;
//   E18-2 mỗi nút 46 × 36 px, rê thì cả ô đổi nền, không bo; Tương phản cao: viền nằm trong ô;
//   E18-3 mỗi lúc chỉ một thanh cuộn dọc ở Tìm kiếm, Cài đặt, và cuộn được tới hết trang;
//   E18-4 thanh dính của trang nằm sát dưới dải khung;
//   E18-5 Quay lại, Tiến, F5 giữ vị trí cuộn (hồi quy: trình duyệt tự nhớ khi cửa sổ cuộn);
//   E18-6 phím cuộn và con lăn chạy ngay khi vừa mở trang, không giành focus trang đã đặt;
//   E18-7 hộp thoại mở thì trang nền không cuộn; ẩn thanh cuộn vẫn cuộn được.

// Chromium headless tự ẩn thanh mặc định nếu giữ cờ này.
test.use({ launchOptions: { ignoreDefaultArgs: ["--hide-scrollbars"] } });

const FRAME = 36;
const EXACT = { exact: true };
const heading = (page) => page.getByRole("heading", { level: 1 });
const frameButtons = (page) =>
  page.getByRole("group", { name: "Điều khiển cửa sổ" }).getByRole("button");

async function frameBoxes(page) {
  const boxes = await frameButtons(page).evaluateAll((nodes) =>
    [nodes[0].closest("header"), ...nodes].map((node) => {
      const { left, top, right, bottom } = node.getBoundingClientRect();
      return [left, top, right, bottom];
    }),
  );
  expect(boxes).toHaveLength(4);
  return boxes;
}

const flush = (width) => [
  [0, 0, width, FRAME],
  [width - 138, 0, width - 92, FRAME],
  [width - 92, 0, width - 46, FRAME],
  [width - 46, 0, width, FRAME],
];

// Hộp của mọi vùng đang có thanh cuộn dọc chiếm chỗ, kể cả cửa sổ.
const gutters = (page) =>
  page.evaluate(() => {
    const window = document.documentElement;
    const found = [...document.querySelectorAll("body, body *")]
      .filter(
        (node) =>
          ["auto", "scroll"].includes(getComputedStyle(node).overflowY) &&
          node.scrollHeight > node.clientHeight &&
          node.clientHeight > 0,
      )
      .map((node) => {
        const { top, right, bottom } = node.getBoundingClientRect();
        return { top, right, bottom };
      });
    if (window.scrollHeight > window.clientHeight)
      found.push({ top: 0, right: innerWidth, bottom: innerHeight });
    return found;
  });

async function openLibrary(page) {
  await page.goto("/");
  await expect(heading(page)).toHaveText("Thư viện");
  await expect.poll(() => pageOverflow(page)).toBeGreaterThan(600);
}

async function follow(page, hash) {
  await page.evaluate((hash) => (location.hash = hash), hash);
}

for (const width of [1440, 840, 360])
  test(`E18-1 the frame stays put on short and long pages at ${width} px`, async ({
    page,
  }) => {
    await page.setViewportSize({ width, height: 600 });
    await openLibrary(page);
    expect(await frameBoxes(page)).toEqual(flush(width));
    expect(await gutters(page)).toEqual([
      { top: FRAME, right: width, bottom: 600 },
    ]);
    await scrollPageTo(page, 400);
    expect(await frameBoxes(page)).toEqual(flush(width));

    // Trang không có thanh cuộn rồi quay lại trang dài.
    await follow(page, "#/khong-co");
    await expect(heading(page)).toHaveText("Không có trang này");
    expect(await gutters(page)).toEqual([]);
    expect(await frameBoxes(page)).toEqual(flush(width));
    await page.goBack();
    await expect(heading(page)).toHaveText("Thư viện");
    await expect.poll(() => pageOverflow(page)).toBeGreaterThan(600);
    expect(await frameBoxes(page)).toEqual(flush(width));
  });

test("E18-1 a gate longer than the window scrolls below the frame", async ({
  page,
}) => {
  await page.addInitScript(() => {
    window.lilikanSample = {
      faults: [{ command: "vaultOpen", callNumber: 1, code: "io.permission" }],
      held: [],
      calls: [],
    };
  });
  await page.setViewportSize({ width: 360, height: 240 });
  await page.goto("/");
  await expect(
    page.getByRole("heading", { name: "Chưa mở kho" }),
  ).toBeVisible();
  expect(await pageOverflow(page)).toBeGreaterThan(0);
  expect(await gutters(page)).toEqual([
    { top: FRAME, right: 360, bottom: 240 },
  ]);
  expect(await frameBoxes(page)).toEqual(flush(360));
});

test("E18-2 the whole 46 × 36 px cell changes on hover, with square corners", async ({
  page,
}) => {
  await openLibrary(page);
  const cell = (button) =>
    button.evaluate((node) => {
      const box = node.getBoundingClientRect();
      const paint = getComputedStyle(node, "::before");
      return {
        size: [box.width, box.height],
        painted: [parseFloat(paint.width), parseFloat(paint.height)],
        radius: paint.borderRadius,
        background: paint.backgroundColor,
      };
    });
  for (const index of [0, 1, 2]) {
    const button = frameButtons(page).nth(index);
    const idle = await cell(button);
    expect(idle).toMatchObject({
      size: [46, FRAME],
      painted: [46, FRAME],
      radius: "0px",
      background: "rgba(0, 0, 0, 0)",
    });
    await button.hover();
    await expect
      .poll(async () => (await cell(button)).background)
      .not.toBe(idle.background);
  }
  // Góc trên phải của cửa sổ thuộc nút Đóng.
  expect(
    await page.evaluate(() =>
      document
        .elementFromPoint(innerWidth - 1, 0)
        ?.closest("button")
        ?.getAttribute("aria-label"),
    ),
  ).toBe("Đóng");
});

test("E18-2 forced colors draw the hover border inside the cell", async ({
  page,
}) => {
  await page.emulateMedia({ forcedColors: "active" });
  await openLibrary(page);
  const close = frameButtons(page).nth(2);
  await close.hover();
  expect(
    await close.evaluate((node) => {
      const { outlineStyle, outlineWidth, outlineOffset } = getComputedStyle(
        node,
        "::before",
      );
      return { outlineStyle, outlineWidth, outlineOffset };
    }),
  ).toEqual({
    outlineStyle: "solid",
    outlineWidth: "1px",
    outlineOffset: "-1px",
  });
});

for (const [width, height] of [
  [1440, 900],
  [1440, 500],
  [840, 700],
  [800, 700],
  [360, 700],
])
  test(`E18-3 search and settings show one scrollbar at ${width} × ${height}`, async ({
    page,
  }) => {
    await page.setViewportSize({ width, height });
    const expectOne = async (name) => {
      // Đổi nhóm thì khung cuộn đổi theo sau một nhịp vẽ: đợi yên rồi mới đếm.
      await expect
        .poll(async () => (await gutters(page)).length, { message: name })
        .toBeLessThanOrEqual(1);
      const found = await gutters(page);
      for (const { top } of found)
        expect(top, name).toBeGreaterThanOrEqual(FRAME);
      expect(await frameBoxes(page), name).toEqual(flush(width));
    };
    await page.goto("/#/search");
    await expect(page.getByRole("searchbox").first()).toBeVisible();
    await expectOne("search");
    await follow(page, "#/settings");
    const groups = page.locator("aside nav button");
    await expect(groups.first()).toBeVisible();
    for (const group of await groups.all()) {
      await group.click();
      const name = await group.innerText();
      await expect(group).toHaveAttribute("aria-current", "page");
      await expectOne(name);
      // Phần cuối trang vẫn tới được dù nhóm dài hơn cửa sổ.
      await scrollPageTo(page, 100_000);
      const rest = await page
        .locator("main")
        .evaluate((node) => node.getBoundingClientRect().bottom - innerHeight);
      expect(rest, name).toBeLessThanOrEqual(1);
      await scrollPageTo(page, 0);
    }
  });

const barTop = (locator) =>
  locator.evaluate((node) => node.getBoundingClientRect().top);

test("E18-4 sticky bars sit right below the frame", async ({ page }) => {
  await page.setViewportSize({ width: 1100, height: 360 });
  for (const [hash, bar, gap] of [
    [
      "#/p/wiki-profile-sample?id=00000000-0000-0000-0000-000000000022",
      heading(page).locator("xpath=.."),
      0,
    ],
    ["#/p/wiki-edit-sample", page.getByRole("toolbar"), 0],
    ["#/p/ideas-sample", page.locator("[data-idea-detail]"), 8],
  ]) {
    await page.goto(`/${hash}`);
    if (hash.includes("ideas"))
      await page.getByRole("button", { name: "Mở ý" }).first().click();
    await expect(bar).toBeVisible();
    await expect.poll(() => pageOverflow(page)).toBeGreaterThan(200);
    // Vẫn còn phần dưới của trang để thanh dính, không bị đẩy lên ở cuối.
    await scrollPageTo(page, 180);
    await expect.poll(() => barTop(bar), hash).toBe(FRAME + gap);
    // Không có khe giữa dải khung và thanh: điểm ngay dưới dải thuộc thanh.
    if (gap === 0)
      expect(
        await bar.evaluate((node) => {
          const { left, width } = node.getBoundingClientRect();
          return node.contains(document.elementFromPoint(left + width / 2, 38));
        }),
        hash,
      ).toBe(true);
  }
});

test("E18-5 going back, forward and reloading keep the scroll position", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1100, height: 400 });
  await openLibrary(page);
  await scrollPageTo(page, 230);
  await page.waitForTimeout(50);
  await follow(page, "#/settings");
  await expect(page.locator("aside nav button").first()).toBeVisible();
  await scrollPageTo(page, 60);
  await page.waitForTimeout(50);
  await page.goBack();
  await expect(heading(page)).toHaveText("Thư viện");
  await expect.poll(() => pageTop(page)).toBe(230);
  await page.goForward();
  await expect(page.locator("aside nav button").first()).toBeVisible();
  await expect.poll(() => pageTop(page)).toBe(60);
  await page.goBack();
  await expect.poll(() => pageTop(page)).toBe(230);

  await page.reload();
  await expect(heading(page)).toHaveText("Thư viện");
  await expect.poll(() => pageTop(page)).toBe(230);
  // Tác giả cuộn tiếp thì vị trí cũ không kéo trang lại.
  await page.keyboard.press("Home");
  await expect.poll(() => pageTop(page)).toBe(0);
  await page.setViewportSize({ width: 900, height: 400 });
  await page.waitForTimeout(100);
  expect(await pageTop(page)).toBe(0);
});

test("E18-6 scroll keys and the wheel work as soon as a page opens", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1100, height: 400 });
  const expectKeys = async () => {
    const end = await pageOverflow(page);
    for (const [key, reached] of [
      ["PageDown", (top) => top > 100],
      ["PageUp", (top) => top === 0],
      ["Space", (top) => top > 100],
      ["End", (top) => Math.abs(top - end) <= 1],
      ["Home", (top) => top === 0],
    ]) {
      await page.keyboard.press(key);
      await expect
        .poll(async () => reached(await pageTop(page)), key)
        .toBe(true);
    }
  };
  await openLibrary(page);
  await expectKeys();
  // Đi bằng thanh điều hướng: focus đang ở mục vừa bấm.
  const rail = page.getByRole("navigation", { name: "Điều hướng chính" });
  await rail.getByRole("link", { name: "Cài đặt" }).click();
  await expect(page.locator("aside nav button").first()).toBeVisible();
  await rail.getByRole("link", { name: "Thư viện" }).click();
  await expect(heading(page)).toHaveText("Thư viện");
  await expect.poll(() => pageOverflow(page)).toBeGreaterThan(600);
  await expectKeys();
  await page.mouse.move(600, 200);
  await page.mouse.wheel(0, 150);
  await expect.poll(() => pageTop(page)).toBe(150);
  // Focus rời đi rồi bấm chỗ trống: như khi cửa sổ cuộn, không điều khiển nào nhận focus và phím vẫn cuộn.
  await rail.getByRole("link", { name: "Thư viện" }).focus();
  await page.mouse.click(1090, 390);
  expect(await page.evaluate(() => document.activeElement.tagName)).toBe(
    "BODY",
  );
  await page.keyboard.press("Home");
  await expect.poll(() => pageTop(page)).toBe(0);
});

// Phiếu P-E70, phần 2, hàng 5: focus ở `body` hay ở thanh điều hướng thì phím vẫn cuộn trang.
for (const place of ["body", "rail"]) {
  test(`P-E70 scroll keys work with the focus on the ${place}`, async ({
    page,
  }) => {
    await page.setViewportSize({ width: 1100, height: 400 });
    await openLibrary(page);
    await expect.poll(() => pageOverflow(page)).toBeGreaterThan(600);
    const rail = page.getByRole("navigation", { name: "Điều hướng chính" });
    const hold = () =>
      place === "rail"
        ? rail.getByRole("link", { name: "Thư viện" }).focus()
        : page.evaluate(() => document.activeElement.blur());
    const end = await pageOverflow(page);
    for (const [key, reached] of [
      ["PageDown", (top) => top > 100 && top < 400],
      ["PageUp", (top) => top === 0],
      ["Space", (top) => top > 100 && top < 400],
      ["Shift+Space", (top) => top === 0],
      ["End", (top) => Math.abs(top - end) <= 1],
      ["Home", (top) => top === 0],
    ]) {
      await hold();
      await page.keyboard.press(key);
      await expect
        .poll(async () => reached(await pageTop(page)), key)
        .toBe(true);
    }
  });
}

// Cài đặt và Tìm kiếm cuộn trong vùng con, vùng trang không tràn: phím phải tới đúng vùng con đó.
const openDataSettings = async (page) => {
  await page.goto("/");
  const rail = page.getByRole("navigation", { name: "Điều hướng chính" });
  await rail.getByRole("link", { name: "Cài đặt" }).click();
  await page
    .getByRole("navigation", { name: "Nhóm cài đặt" })
    .getByRole("button", { name: "Dữ liệu" })
    .click();
};
const openSearchResults = async (page) => {
  await page.goto("/#/search");
  await page.getByRole("searchbox", { name: "Truy vấn" }).fill("ông Sáu");
  await expect(page.locator("[data-search-result]").first()).toBeVisible();
};
const areaTop = (area) => area.evaluate((node) => Math.round(node.scrollTop));
const areaEnd = (area) =>
  area.evaluate((node) => node.scrollHeight - node.clientHeight);
// Bấm mép trong của vùng, nơi không có điều khiển nào, nên focus về `body`.
async function pressBlank(page, area, position) {
  await area.click({ position });
  expect(await page.evaluate(() => document.activeElement.tagName)).toBe(
    "BODY",
  );
}

for (const [name, link, open, selector, blank, sizes] of [
  [
    "settings",
    "Cài đặt",
    openDataSettings,
    ".settings-content",
    { x: 20, y: 20 },
    [
      [1100, 700],
      [1440, 900],
    ],
  ],
  [
    "search",
    "Tìm kiếm",
    openSearchResults,
    ".results",
    { x: 1, y: 100 },
    [
      // Khung Xem nhanh cũng tràn.
      [1100, 620],
      [1100, 700],
      [1440, 900],
    ],
  ],
])
  for (const [width, height] of sizes)
    for (const place of ["body", "rail"])
      test(`P-E70 scroll keys move the ${name} area at ${width} × ${height} with the focus on the ${place}`, async ({
        page,
      }) => {
        await page.setViewportSize({ width, height });
        await open(page);
        const area = page.locator(selector);
        await expect.poll(() => areaEnd(area)).toBeGreaterThan(100);
        if (height === 620) {
          // Cửa sổ thấp nhất app cho kéo (`nho_nhat_cao`): đoạn mẫu ngắn, phải đệm thì khung Xem nhanh mới tràn.
          const preview = page.locator(".preview .body");
          await preview.evaluate((node) => {
            node.style.paddingBlockEnd = "200px";
          });
          await expect.poll(() => areaEnd(preview)).toBeGreaterThan(50);
        }
        expect(await pageOverflow(page)).toBe(0);
        if (place === "body") await pressBlank(page, area, blank);
        else
          await page
            .getByRole("navigation", { name: "Điều hướng chính" })
            .getByRole("link", { name: link })
            .focus();
        const end = await areaEnd(area);
        for (const [key, reached] of [
          ["PageDown", (top) => top > 100],
          ["PageUp", (top) => top === 0],
          ["Space", (top) => top > 100],
          ["Shift+Space", (top) => top === 0],
          ["End", (top) => Math.abs(top - end) <= 1],
          ["Home", (top) => top === 0],
        ]) {
          await page.keyboard.press(key);
          await expect
            .poll(async () => reached(await areaTop(area)), key)
            .toBe(true);
        }
      });

// Trang cuộn được mà bên trong còn vùng cuộn nhỏ: bấm chỗ trống ở đâu thì phím cuộn chỗ đó, như trình duyệt.
test("P-E70 scroll keys follow the last press into a smaller area", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1100, height: 400 });
  await openLibrary(page);
  await page.evaluate(() => {
    const box = document.createElement("div");
    box.dataset.box = "";
    box.style.cssText = "block-size: 120px; overflow: auto";
    box.innerHTML = '<div style="block-size: 300px"></div>';
    document.querySelector("main").prepend(box);
  });
  const rail = page.getByRole("navigation", { name: "Điều hướng chính" });
  const box = page.locator("[data-box]");
  await rail.getByRole("link", { name: "Thư viện" }).focus();
  await pressBlank(page, box, { x: 20, y: 20 });
  await page.keyboard.press("PageDown");
  await expect.poll(() => areaTop(box)).toBeGreaterThan(80);
  expect(await pageTop(page)).toBe(0);
  await page.keyboard.press("End");
  await expect.poll(() => areaTop(box)).toBe(180);
  expect(await pageTop(page)).toBe(0);
  // Vùng nhỏ hết đường thì tới trang.
  await page.keyboard.press("PageDown");
  await expect.poll(() => pageTop(page)).toBeGreaterThan(100);
  expect(await areaTop(box)).toBe(180);
  await page.keyboard.press("Home");
  await expect.poll(() => areaTop(box)).toBe(0);
  await page.keyboard.press("Home");
  await expect.poll(() => pageTop(page)).toBe(0);
  // Focus ở thanh điều hướng thì chỗ bấm trước đó không còn tính.
  await rail.getByRole("link", { name: "Thư viện" }).focus();
  await page.keyboard.press("PageDown");
  await expect.poll(() => pageTop(page)).toBeGreaterThan(100);
  expect(await areaTop(box)).toBe(0);
  // Vùng đã bấm bị gỡ khỏi trang.
  await page.keyboard.press("Home");
  await expect.poll(() => pageTop(page)).toBe(0);
  await pressBlank(page, box, { x: 20, y: 20 });
  await box.evaluate((node) => node.remove());
  await page.keyboard.press("PageDown");
  await expect.poll(() => pageTop(page)).toBeGreaterThan(100);
});

test("P-E70 scroll keys pass through when nothing can scroll", async ({
  page,
}) => {
  await page.goto("/#/khong-co");
  await expect(heading(page)).toHaveText("Không có trang này");
  await page.evaluate(() => {
    document.activeElement.blur();
    window.addEventListener("keydown", (event) => {
      document.body.dataset.taken = String(event.defaultPrevented);
    });
  });
  await page.keyboard.press("PageDown");
  await expect(page.locator("body")).toHaveAttribute("data-taken", "false");
});

// Trình duyệt bỏ phím tới lúc hiệu ứng cuộn của phím trước còn chạy: bấm liền nhau để chạm đúng lúc đó.
test("P-E70 a scroll key pressed right after another is not lost", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1100, height: 400 });
  await openLibrary(page);
  await expect(page.locator("[data-scroll-pane]")).toBeFocused();
  for (let round = 0; round < 5; round += 1) {
    await page.keyboard.press("PageDown");
    await expect.poll(() => pageTop(page)).toBeGreaterThan(0);
    await page.keyboard.press("PageUp");
    await expect.poll(() => pageTop(page)).toBe(0);
  }
});

test("P-E70 scroll keys leave buttons, dialogs and tabs alone", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1100, height: 400 });
  await openLibrary(page);
  await expect.poll(() => pageOverflow(page)).toBeGreaterThan(600);
  const still = async (key) => {
    await page.keyboard.press(key);
    await page.evaluate(
      () =>
        new Promise((done) =>
          requestAnimationFrame(() => requestAnimationFrame(done)),
        ),
    );
    expect(await pageTop(page), key).toBe(0);
  };
  // Phím cách trên nút của thanh điều hướng là bấm nút.
  await page.evaluate(() => {
    const nav = document.querySelector("nav[data-position]");
    const added = document.createElement("button");
    added.dataset.probe = "";
    added.addEventListener("click", () => (added.dataset.probe = "pressed"));
    nav.append(added);
    added.focus();
  });
  await still("Space");
  await expect(page.locator("[data-probe]")).toHaveAttribute(
    "data-probe",
    "pressed",
  );
  // Nơi khác đã xử lý phím.
  await page.evaluate(() => {
    document.activeElement.blur();
    document.addEventListener("keydown", (event) => event.preventDefault(), {
      once: true,
    });
  });
  await still("End");
  // Dải tab trong trang giữ Home, End cho mình.
  await page.evaluate(() => {
    const list = document.createElement("div");
    list.setAttribute("role", "tablist");
    list.innerHTML = '<button role="tab" data-tab-probe>A</button>';
    document.querySelector("[data-scroll-pane]").parentElement.append(list);
    list.addEventListener("keydown", (event) => event.preventDefault());
    list.firstChild.focus();
  });
  await still("End");
  await still("Home");
  // Có hộp thoại thì trang phía sau đứng yên, kể cả khi focus đang ở `body`.
  await page.evaluate(() => {
    const box = document.createElement("dialog");
    document.body.append(box);
    box.show();
    document.activeElement.blur();
  });
  await still("End");
});

test("E18-6 the pane leaves the focus a page or the writing area takes", async ({
  page,
}) => {
  await openLibrary(page);
  // Màn này tự nhận focus lúc mở để dùng được ← → ngay.
  await follow(page, "#/p/version-compare-sample");
  await expect(page.locator(".compare")).toBeFocused();
  await follow(page, "#/library");
  await page.getByRole("button", { name: "+ Tạo Truyện", exact: true }).click();
  await page.getByRole("button", { name: "Chương mới" }).click();
  const writing = page.getByRole("textbox", { name: "Vùng viết" });
  await expect(writing).toBeFocused();
  await page.keyboard.type("Gió");
  await expect(writing).toHaveText("Gió");
});

test("E18-7 the page behind a dialog does not scroll", async ({ page }) => {
  await page.setViewportSize({ width: 1100, height: 500 });
  await openLibrary(page);
  await page.evaluate(() => {
    const dialog = document.createElement("dialog");
    dialog.textContent = "Hộp thử";
    document.body.append(dialog);
    dialog.showModal();
  });
  await page.mouse.move(300, 300);
  await page.mouse.wheel(0, 400);
  for (const key of ["PageDown", "End", "Space"])
    await page.keyboard.press(key);
  await page.waitForTimeout(150);
  expect(await pageTop(page)).toBe(0);
});

test("E18-7 hiding the scrollbar still lets the page scroll", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1100, height: 500 });
  await openLibrary(page);
  await page.evaluate(() => (document.documentElement.dataset.sb = "hide"));
  const gutter = () =>
    page
      .locator("[data-scroll-pane]")
      .evaluate((node) => node.offsetWidth - node.clientWidth);
  expect(await gutter()).toBe(0);
  await page.keyboard.press("PageDown");
  await expect.poll(() => pageTop(page)).toBeGreaterThan(100);
  await page.evaluate(() => (document.documentElement.dataset.sb = "thin"));
  expect(await gutter()).toBe(8);
  await page.emulateMedia({ forcedColors: "active" });
  expect(await gutter()).toBe(8);
});

// Phiếu P-U16: sang trang khác thì trang hiện từ đầu. Truyện có ba Quyển, mỗi Quyển 20 Chương; Lưu trữ có 60 mục.
const LONG_STORY = "e1600000-0000-4000-8000-000000000001";
const longId = (group, number) =>
  `e1600000-0000-4000-800${group}-${String(number).padStart(12, "0")}`;
const VOLUMES = ["Một", "Mùa nước nổi", "Ba"];
const STORY_HASH = `#/story/${LONG_STORY}`;
const VOLUME_HASH = `${STORY_HASH}/volume/${longId(1, 2)}`;

async function openLongStory(page, width = 1100, height = 400) {
  await page.addInitScript(() => {
    window.lilikanSample = { faults: [], held: [], calls: [] };
  });
  await page.setViewportSize({ width, height });
  await page.goto("/");
  await expect(heading(page)).toHaveText("Thư viện");
  const chapters = Array.from({ length: 60 }, (_, index) => ({
    chapter_id: longId(2, index + 1),
    story_id: LONG_STORY,
    volume_id: longId(1, Math.floor(index / 20) + 1),
    title: `Tên ${index + 1}`,
    kind_id: "main",
    position_no: index + 1,
    chapter_no: index + 1,
    sort_key: String(index + 1).padStart(8, "0"),
    doc_id: longId(3, index + 1),
  }));
  const blank = {
    context_id: "long-context",
    version_id: "v",
    revision_id: "r",
    content: { type: "doc", content: [{ type: "paragraph" }] },
  };
  const state = {
    stories: [
      {
        story: {
          story_id: LONG_STORY,
          title: "Mùa gió chướng",
          description: null,
          cover_asset_id: null,
          created_utc_ms: 1,
          updated_utc_ms: 1,
        },
        context_id: "long-context",
        volumes: VOLUMES.map((title, index) => ({
          volume_id: longId(1, index + 1),
          title,
          cover_asset_id: null,
        })),
        genre: null,
        word_count: null,
      },
    ],
    chapters,
    docs: Object.fromEntries(chapters.map(({ doc_id }) => [doc_id, blank])),
    ops: {},
    doc_points: {},
    space_point: null,
    diagnostics: [],
    archive: {
      restored: {},
      rows: Array.from({ length: 60 }, (_, index) => ({
        number: null,
        object_id: `d${index + 1}`,
        item_kind: "doc",
        title: `Nháp ${index + 1}`,
        scope_id: LONG_STORY,
        story_id: LONG_STORY,
        story_title: "Mùa gió chướng",
        archived_utc_ms: 1_000_000 - index,
        root_id: `d${index + 1}`,
        volume: null,
        attached: null,
      })),
    },
  };
  await page.evaluate((state) => {
    sessionStorage.setItem("lilikan.sample", JSON.stringify(state));
  }, state);
  await page.goto("about:blank");
  await page.goto(`/${STORY_HASH}`);
  await expect(heading(page)).toHaveText("Mùa gió chướng");
  await expect.poll(() => pageOverflow(page)).toBeGreaterThan(1000);
}

// Sự kiện cuộn tới sau khung hình đặt vị trí: qua hai khung hình thì vị trí của trang đang hiện đã được ghi.
const settle = (page) =>
  page.evaluate(
    () =>
      new Promise((done) =>
        requestAnimationFrame(() => requestAnimationFrame(done)),
      ),
  );

async function scrollAndSettle(page, top) {
  await scrollPageTo(page, top);
  await settle(page);
  expect(await pageTop(page)).toBe(top);
}

for (const width of [1100, 1440])
  for (const way of ["a click", "Enter"])
    test(`P-U16 a volume opened by ${way} far down the story page starts at the top at ${width} px`, async ({
      page,
    }) => {
      await openLongStory(page, width, width === 1100 ? 700 : 900);
      const link = page.locator(`main a[href='${VOLUME_HASH}']`).first();
      await link.evaluate((node) => node.scrollIntoView({ block: "center" }));
      await settle(page);
      expect(await pageTop(page)).toBeGreaterThan(300);
      if (way === "Enter") await link.press("Enter");
      else await link.click();
      await expect(heading(page)).toHaveText("Mùa nước nổi");
      await expect.poll(() => pageOverflow(page)).toBeGreaterThan(300);
      await settle(page);
      expect(await pageTop(page)).toBe(0);
      await expect(heading(page)).toBeInViewport({ ratio: 1 });
    });

// Mỗi trang mở từ trang Truyện đang cuộn xa; cửa sổ thấp để trang nào cũng có phần khuất, trừ Tìm kiếm. Mở trước một
// lần để lượt sau hiện ngay từ bộ nhớ: trang rút ngắn lúc «Đang tải…» thì vị trí tự về 0.
for (const [name, hash, shown] of [
  ["library", "#/library", (page) => heading(page).getByText("Thư viện")],
  ["search", "#/search", (page) => page.getByRole("searchbox").first()],
  ["wiki", "#/p/wiki", (page) => page.getByRole("link", { name: /Ông Sáu/ })],
  [
    "wiki profile",
    "#/p/wiki-profile-sample?id=00000000-0000-0000-0000-000000000022",
    (page) => heading(page).getByText("Ông Sáu"),
  ],
  [
    "ideas",
    "#/p/ideas-sample",
    (page) => page.getByRole("button", { name: "Mở ý" }),
  ],
  ["archive", "#/p/archive", (page) => page.getByText("Nháp 1", EXACT)],
  [
    "settings",
    "#/settings/look",
    (page) => page.locator("aside nav button").first(),
  ],
])
  test(`P-U16 the ${name} page starts at the top when it opens from far down another page`, async ({
    page,
  }) => {
    await openLongStory(page);
    await follow(page, hash);
    await expect(shown(page).first()).toBeVisible();
    await follow(page, STORY_HASH);
    await expect(heading(page)).toHaveText("Mùa gió chướng");
    await settle(page);
    await scrollAndSettle(page, 900);
    await follow(page, hash);
    await expect(shown(page).first()).toBeVisible();
    if (name !== "search")
      await expect.poll(() => pageOverflow(page)).toBeGreaterThan(50);
    await settle(page);
    expect(await pageTop(page)).toBe(0);
  });

test("P-U16 back, forward and a reload still return to the old place", async ({
  page,
}) => {
  await openLongStory(page);
  await scrollAndSettle(page, 900);
  await follow(page, VOLUME_HASH);
  await expect(heading(page)).toHaveText("Mùa nước nổi");
  await settle(page);
  await scrollAndSettle(page, 240);
  await page.goBack();
  await expect(heading(page)).toHaveText("Mùa gió chướng");
  await expect.poll(() => pageTop(page)).toBe(900);
  await page.goForward();
  await expect(heading(page)).toHaveText("Mùa nước nổi");
  await expect.poll(() => pageTop(page)).toBe(240);
  await page.reload();
  await expect(heading(page)).toHaveText("Mùa nước nổi");
  await expect.poll(() => pageTop(page)).toBe(240);
  await page.goBack();
  await expect.poll(() => pageTop(page)).toBe(900);
});

test("P-U16 a tab, a settings group, a filter or an address parameter keeps the place", async ({
  page,
}) => {
  await openLongStory(page);
  const top = 20;
  const expectStill = async (change, shown) => {
    await scrollAndSettle(page, top);
    await change();
    await expect(shown).toBeVisible();
    await settle(page);
    expect(await pageTop(page)).toBe(top);
  };
  const progress = page.getByRole("tab", { name: "Tiến độ" });
  await expectStill(
    () => follow(page, `${STORY_HASH}?tab=progress`),
    progress.and(page.locator("[aria-selected='true']")),
  );

  await follow(page, "#/settings/look");
  const group = (name) =>
    page
      .getByRole("navigation", { name: "Nhóm cài đặt" })
      .getByRole("button", { name })
      .and(page.locator("[aria-current='page']"));
  await expect(group("Giao diện")).toBeVisible();
  await settle(page);
  await expectStill(() => follow(page, "#/settings/data"), group("Dữ liệu"));

  await follow(page, "#/p/ideas-sample");
  const ideas = page.getByRole("button", { name: "Mở ý" }).first();
  await expect(ideas).toBeVisible();
  await settle(page);
  await expectStill(() => follow(page, "#/p/ideas-sample?from=x"), ideas);

  await follow(page, "#/p/archive");
  const drafts = page.getByText("Nháp 1", EXACT);
  await expect(drafts).toBeVisible();
  await settle(page);
  await expectStill(
    () => page.getByRole("textbox", { name: "Tìm trong Lưu trữ" }).fill("nhap"),
    drafts,
  );
});

test("P-U16 a page opened at one of its rows shows that row", async ({
  page,
}) => {
  await openLongStory(page);
  for (const [hash, row] of [
    ["#/p/archive?focus=d20", page.locator("[data-highlighted]")],
    [
      `#/p/toolset?story=${LONG_STORY}&focus=m07_moc`,
      page.locator("[data-module='m07_moc']"),
    ],
  ]) {
    await scrollAndSettle(page, 900);
    await follow(page, hash);
    await expect(row).toBeInViewport({ ratio: 1 });
    await settle(page);
    await expect(row).toBeInViewport({ ratio: 1 });
    expect(await pageTop(page), hash).toBeGreaterThan(0);
    await follow(page, STORY_HASH);
    await expect(heading(page)).toHaveText("Mùa gió chướng");
  }
});

// Cùng một màn theo thư mục nhưng của mục khác thì là trang khác. Trang Quyển mẫu dựng ngay, không qua lúc «Đang tải…»
// nên vị trí không tự về 0.
test("P-U16 the same screen of another item starts at the top", async ({
  page,
}) => {
  const volume = (no) =>
    `#/p/structure-volume?id=b7900000-0000-4000-8001-${String(no).padStart(12, "0")}`;
  await page.setViewportSize({ width: 1100, height: 200 });
  await openLibrary(page);
  await follow(page, volume(1));
  await expect(heading(page)).toHaveText("Mùa nước nổi");
  await settle(page);
  await scrollAndSettle(page, 100);
  await follow(page, volume(2));
  await expect(heading(page)).toHaveText("Gió chướng");
  await expect.poll(() => pageOverflow(page)).toBeGreaterThan(100);
  await settle(page);
  expect(await pageTop(page)).toBe(0);
});

// Kệ, danh sách Wiki và Timeline tự về hàng vừa mở: đặt về 0 phải xong trước lượt tự cuộn đó. Trang vừa mở cũng cuộn
// xa, để chỗ cũ không đúng sẵn.
async function expectBackAtRow(page, row, opened, back) {
  await row.evaluate((node) => node.scrollIntoView({ block: "center" }));
  await settle(page);
  const top = await pageTop(page);
  expect(top).toBeGreaterThan(50);
  const before = await row.boundingBox();
  await row.press("Enter");
  await expect(opened).toBeVisible();
  await settle(page);
  await scrollPageTo(page, 100_000);
  await settle(page);
  // Bấm từ mã, vì bấm chuột hay đặt focus sẽ cuộn trang về chỗ nút.
  await back.evaluate((node) => node.click());
  await expect(row).toBeFocused();
  await settle(page);
  const after = await row.boundingBox();
  expect(Math.abs(after.y - before.y)).toBeLessThanOrEqual(1);
  expect(Math.abs((await pageTop(page)) - top)).toBeLessThanOrEqual(1);
}

test("P-U16 going back to the shelf returns to the opened story", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1100, height: 400 });
  await openLibrary(page);
  const row = page.locator("main [data-story-id]").last();
  const title = (await row.innerText()).split("\n")[0];
  await expectBackAtRow(
    page,
    row,
    heading(page).getByText(title, EXACT),
    page.getByRole("link", { name: "← Thư viện" }),
  );
});

test("P-U16 going back to the wiki list returns to the opened profile", async ({
  page,
}) => {
  await openLongStory(page);
  await follow(page, "#/p/wiki");
  const row = page.locator("main [data-profile-id]").last();
  await expect(row).toBeVisible();
  const name = await row.locator("[data-profile-name]").innerText();
  await expectBackAtRow(
    page,
    row,
    heading(page).getByText(name, EXACT),
    page.getByRole("button", { name: "Quay lại" }),
  );
});

test("P-U16 going back to the timeline returns to the opened chapter", async ({
  page,
}) => {
  await openLongStory(page);
  await follow(page, `#/p/timeline?story=${LONG_STORY}`);
  const row = page.locator("[data-chapter]").nth(40).locator("[data-open]");
  await expect(row).toBeVisible();
  await expectBackAtRow(
    page,
    row,
    page.locator(".ProseMirror"),
    page.getByRole("link", { name: "Về Timeline" }),
  );
});

test("P-U16 the author scrolling first wins over the old place", async ({
  page,
}) => {
  await openLongStory(page);
  await scrollAndSettle(page, 900);
  await page.addInitScript(() => {
    window.lilikanSample.faults.push({
      command: "libStoryGet",
      callNumber: 1,
      hold: true,
    });
  });
  await page.reload();
  const { held, release } = sampleIpc((run, arg) => page.evaluate(run, arg));
  await expect.poll(async () => (await held()).length).toBe(1);
  await page.mouse.move(600, 200);
  await page.mouse.wheel(0, 30);
  await settle(page);
  await release("libStoryGet", 1);
  await expect(heading(page)).toHaveText("Mùa gió chướng");
  await expect.poll(() => pageOverflow(page)).toBeGreaterThan(1000);
  await settle(page);
  expect(await pageTop(page)).toBeLessThan(100);
});
