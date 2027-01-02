// «Trở lại vùng viết» về Chương có lần sửa gần nhất (phiếu P-E81, Bảng ca), trên bộ lệnh mẫu. Chương «Màu mắt» là
// Chương đang viết; kết quả Tìm kiếm mở ra «Cầu Bến Gió», Chương 1 của Truyện mẫu.
import { expect, test } from "@playwright/test";
import { paperName } from "./support/paper-name.js";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

const STORY = "#/story/00000000-0000-0000-0000-000000000010";
const FOUND =
  "#/studio/00000000-0000-0000-0000-000000000011/00000000-0000-0000-0000-000000000014";
const WRITE = "Trở lại vùng viết";
const NOTHING_OPEN = "Chưa mở tài liệu nào";
const HINT = "Trở lại vùng viết · Chương 3 · Màu mắt";
const FOUND_HINT = "Trở lại vùng viết · Chương 1 · Cầu Bến Gió";

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 800 });
  await page.addInitScript(installSampleHook);
  await page.addInitScript(desktopShell);
});

// Màn Tìm kiếm mẫu không mở được kết quả, nên app chạy qua cầu Tauri như bản máy bàn: mọi lệnh giao cho bộ lệnh mẫu,
// riêng tìm kiếm trả một đoạn khớp ở `searchFound`.
function desktopShell() {
  window.isTauri = true;
  window.searchFound = {
    context_id: "00000000-0000-0000-0000-000000000011",
    doc_id: "00000000-0000-0000-0000-000000000014",
    segment_key: "/content/0",
    offset_utf16: 5,
  };
  const status = { updating: false, generation: 1, analyzer_version: 1 };
  let sample;
  const loadSample = async () => {
    const { sampleCommands, sampleOptionsFor } =
      await import("/src/lib/bridge/sample-commands.ts");
    return sampleCommands(sessionStorage, sampleOptionsFor(""));
  };
  const invoke = async (command, args) => {
    const found = window.searchFound;
    const revision_id = () =>
      JSON.parse(sessionStorage.getItem("lilikan.sample") ?? "{}").docs?.[
        found.doc_id
      ]?.revision_id;
    switch (command) {
      case "plugin:event|listen":
        return 1;
      case "plugin:window|is_maximized":
        return false;
      case "search_status":
        return status;
      case "search_query":
        return {
          hits: [
            {
              source_part: "n3",
              source_kind: "doc",
              source_id: found.doc_id,
              context_id: found.context_id,
              revision_id: found.revision_id ?? revision_id(),
              segment_key: found.segment_key,
              excerpt: "ông Sáu",
              match_utf16: [0, 3],
              title: "",
              volume_title: null,
              chapter_title: "Kết quả",
            },
          ],
          counts: {
            segments: 1,
            chapters_matched: 1,
            chapters_in_scope: 1,
            drafts_matched: 0,
          },
        };
      case "search_target_resolve":
        return {
          status: "khop",
          doc_id: found.doc_id,
          revision_id: args.req.hit.revision_id,
          position: {
            kind: "segment",
            segment_key: found.segment_key,
            offset_utf16: found.offset_utf16,
          },
          snapshot: null,
        };
    }
    if (command.startsWith("plugin:")) return undefined;
    // Bộ lệnh mẫu chưa coi Doc của Chương đã lưu trữ là không còn, như lõi (`doc_place`).
    if (command === "lib_doc_place_get") {
      const { archive } = JSON.parse(
        sessionStorage.getItem("lilikan.sample") ?? "{}",
      );
      if (JSON.stringify(archive?.removed ?? {}).includes(args.req.doc_id))
        throw {
          code: "notfound.object",
          retry: false,
          detail: null,
          fields: null,
        };
    }
    sample ??= loadSample();
    const name = command.replace(/_([a-z])/g, (_, letter) =>
      letter.toUpperCase(),
    );
    const run = (await sample)[name];
    if (!run) throw { code: "internal.bug", retry: false, detail: command };
    return run(args?.req ?? {});
  };
  window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener() {} };
  window.__TAURI_INTERNALS__ = {
    metadata: { currentWindow: { label: "main" } },
    transformCallback: () => 1,
    invoke,
  };
}

const rail = (page) =>
  page.getByRole("navigation", { name: "Điều hướng chính" });
const railLink = (page, name) =>
  rail(page).getByRole("link", { name, exact: true });
const write = (page) => railLink(page, WRITE);
const writeOff = (page) =>
  rail(page).getByRole("button", { name: WRITE, exact: true });
const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const editor = (page) =>
  page.locator('[data-panel]:not([inert]) .tiptap[contenteditable="true"]');
const title = (page) => page.getByRole("heading", { level: 1 });
const hash = (page) => page.evaluate(() => location.hash);
const query = (page) => page.getByRole("searchbox", { name: "Truy vấn" });
const go = (page, address) =>
  page.evaluate((next) => {
    location.hash = next;
  }, address);

async function newChapter(page, name, words) {
  await go(page, STORY);
  await expect(title(page)).toHaveText("Mùa gió chướng");
  await button(page, "Chương mới").click();
  await expect(editor(page)).toBeFocused();
  if (words) await page.keyboard.type(words);
  await paperName(page).click();
  await page.keyboard.type(name);
  await page.keyboard.press("Enter");
  await expect(title(page)).toHaveText(name);
  return hash(page);
}

// Viết «Mắt Hạnh màu nâu.», để con trỏ ngay trước «nâu».
async function writeColour(page) {
  await page.goto("/");
  const address = await newChapter(page, "Màu mắt", "Mắt Hạnh màu nâu.");
  await editor(page).focus();
  await page.keyboard.press("Control+End");
  for (let step = 0; step < "nâu.".length; step += 1)
    await page.keyboard.press("ArrowLeft");
  return address;
}

async function typeLines(page, count) {
  await editor(page).focus();
  for (let line = 1; line <= count; line += 1) {
    await page.keyboard.insertText(`Đoạn ${line}`);
    if (line < count) await page.keyboard.press("Enter");
  }
}

const preview = (page) =>
  page.getByRole("region", { name: "Xem nhanh", exact: true });

async function openFound(page) {
  await railLink(page, "Tìm kiếm").click();
  await query(page).fill("ông Sáu");
  await button(preview(page), "Mở ở đoạn này").click();
  await expect.poll(() => hash(page)).toBe(FOUND);
  await expect(title(page)).toHaveText("Cầu Bến Gió");
  await expect(editor(page)).toBeFocused();
}

async function backAtColour(page, address, words = "Mắt Hạnh màu XXnâu.") {
  await expect.poll(() => hash(page)).toBe(address);
  await expect(title(page)).toHaveText("Màu mắt");
  await expect(editor(page)).toBeFocused();
  await page.keyboard.type("XX");
  await expect(editor(page)).toHaveText(words);
}

async function saved(page, words) {
  await expect
    .poll(async () =>
      (await sampleIpc(page.evaluate.bind(page)).calls()).some(
        ({ command, req }) =>
          command === "edDocSave" &&
          JSON.stringify(req.content).includes(words),
      ),
    )
    .toBe(true);
  await expect(page.locator("[data-status-save]")).toHaveText(/đã lưu/i);
}

const LEAVE_SEARCH = {
  "the rail": (page) => write(page).click(),
  "the search button": (page) => button(page, "← Chương 3 · Màu mắt").click(),
  Escape: (page) => query(page).press("Escape"),
};

for (const [name, leave] of Object.entries(LEAVE_SEARCH))
  test(`case 1: after reading a search result, ${name} returns to the chapter being written`, async ({
    page,
  }) => {
    const address = await writeColour(page);
    await openFound(page);
    await railLink(page, "Tìm kiếm").click();
    await expect(query(page)).toHaveValue("ông Sáu");
    await leave(page);
    await backAtColour(page, address);
  });

test("case 2: editing the found chapter makes it the one being written", async ({
  page,
}) => {
  await writeColour(page);
  await openFound(page);
  await page.keyboard.type("Sửa ");
  await railLink(page, "Tìm kiếm").click();
  await expect(write(page)).toHaveAttribute("href", FOUND);
  await expect(write(page)).toHaveAttribute("title", FOUND_HINT);
});

test("case 2: a save that fails does not move the writing place", async ({
  page,
}) => {
  const address = await writeColour(page);
  await openFound(page);
  const ipc = sampleIpc(page.evaluate.bind(page));
  await ipc.fail("edDocSave", undefined, "vault.read_only");
  await page.keyboard.type("Sửa ");
  await expect(page.locator("[data-save-cause]")).toBeVisible();
  await expect(
    page.getByRole("link", { name: "← Về Chương 3 đang viết" }),
  ).toHaveAttribute("href", address);
});

test("case 3: opening several chapters only to read keeps the writing place", async ({
  page,
}) => {
  await page.goto("/");
  const others = [
    await newChapter(page, "Bến", ""),
    await newChapter(page, "Đò", ""),
  ];
  const address = await newChapter(page, "Màu mắt", "Mắt Hạnh màu nâu.");
  await saved(page, "Mắt Hạnh");
  for (const other of others) {
    await go(page, STORY);
    await expect(title(page)).toHaveText("Mùa gió chướng");
    await go(page, other);
    await expect(editor(page)).toBeFocused();
  }
  await railLink(page, "Tìm kiếm").click();
  await expect(write(page)).toHaveAttribute("href", address);
});

test("case 4: every page outside the editor names the chapter and leads to it", async ({
  page,
}) => {
  const address = await writeColour(page);
  await go(page, STORY);
  await button(page, "Quyển mới").click();
  const volume = page.locator('a[href*="/volume/"]').first();
  const volumePage = await volume.getAttribute("href");
  for (const place of [
    "#/library",
    STORY,
    volumePage,
    "#/settings",
    "#/search",
    "#/p/demo-library",
  ]) {
    await go(page, place);
    await expect(write(page)).toHaveAttribute("href", address);
    await expect(write(page)).toHaveAttribute("title", HINT);
    await expect(write(page)).not.toHaveAttribute("aria-current", /./);
  }
  await write(page).click();
  await backAtColour(page, address);
});

// Nghiệm thu P-F77 ca 8l: số Chương đi kèm chỗ của Doc, không đọc cả danh sách Chương mỗi lần đổi trang.
test("case 4: naming the chapter does not read the whole chapter list", async ({
  page,
}) => {
  await writeColour(page);
  const count = async (name) =>
    (await sampleIpc(page.evaluate.bind(page)).calls()).filter(
      ({ command }) => command === name,
    ).length;
  await go(page, "#/search");
  await expect(query(page)).toBeVisible();
  await expect(write(page)).toHaveAttribute("title", HINT);
  const [lists, places] = [
    await count("libChapterList"),
    await count("libDocPlaceGet"),
  ];
  await go(page, "#/settings");
  await expect.poll(() => count("libDocPlaceGet")).toBeGreaterThan(places);
  await expect(write(page)).toHaveAttribute("title", HINT);
  expect(await count("libChapterList")).toBe(lists);
});

test("case 4: the hint follows a new chapter name", async ({ page }) => {
  await writeColour(page);
  await paperName(page).click();
  await page.keyboard.press("Control+a");
  await page.keyboard.type("Đôi mắt");
  await page.keyboard.press("Enter");
  await expect(write(page)).toHaveAttribute(
    "title",
    `${WRITE} · Chương 3 · Đôi mắt`,
  );
  await railLink(page, "Thư viện").click();
  await expect(write(page)).toHaveAttribute(
    "title",
    `${WRITE} · Chương 3 · Đôi mắt`,
  );
});

test("case 5: with nothing opened yet the entry is off and says so", async ({
  page,
}) => {
  await page.goto("/");
  await expect(title(page)).toHaveText("Thư viện");
  await expect(writeOff(page)).toHaveAttribute("aria-disabled", "true");
  await expect(writeOff(page)).toHaveAttribute("title", NOTHING_OPEN);
});

test("case 6: archiving the chapter being written leaves the open one, undo brings it back", async ({
  page,
}) => {
  const address = await writeColour(page);
  await openFound(page);
  await go(page, STORY);
  await expect(write(page)).toHaveAttribute("href", address);
  const row = page.locator("[data-chapter]").filter({ hasText: "Màu mắt" });
  await row.locator("[data-more] button").click();
  await page.getByRole("menuitem", { name: "Lưu trữ", exact: true }).click();
  await expect(row).toHaveCount(0);
  await expect(write(page)).toHaveAttribute("href", FOUND);
  // Kho mẫu đánh số lại sau khi lưu trữ.
  await expect(write(page)).toHaveAttribute("title", /Cầu Bến Gió$/);
  await button(page.locator("[data-toast]"), "Hoàn tác").click();
  await expect(write(page)).toHaveAttribute("href", address);
});

test("case 6: a failed lookup keeps the place", async ({ page }) => {
  const address = await writeColour(page);
  await openFound(page);
  const ipc = sampleIpc(page.evaluate.bind(page));
  await ipc.fail("libDocPlaceGet", undefined, "db.busy");
  await railLink(page, "Tìm kiếm").click();
  await expect(write(page)).toHaveAttribute("href", address);
});

test("case 6: closing the tab of the only open chapter turns the entry off", async ({
  page,
}) => {
  await writeColour(page);
  await page.keyboard.press("Control+w");
  await button(page.getByRole("dialog"), "Lưu và đóng tab").click();
  await expect(title(page)).toHaveText("Chưa có tài liệu đang mở");
  await railLink(page, "Thư viện").click();
  await expect(writeOff(page)).toHaveAttribute("title", NOTHING_OPEN);
});

test("case 6: closing the frame of the chapter being written leaves the one beside it", async ({
  page,
}) => {
  await page.goto("/");
  const beside = await newChapter(page, "Bến", "");
  await newChapter(page, "Màu mắt", "Mắt Hạnh màu nâu.");
  await saved(page, "Mắt Hạnh");
  await page.getByRole("button", { name: /^Bố cục của tab/ }).click();
  await page
    .getByRole("menuitemradio", { name: "Hai cột", exact: true })
    .click();
  await page
    .locator("[data-panel]:not([inert]) .openers button", { hasText: "Bến" })
    .first()
    .click();
  await page
    .getByRole("button", { name: "Đóng khung Chương 4 · Màu mắt" })
    .click();
  await expect(title(page)).toHaveText("Chưa có tài liệu đang mở");
  await railLink(page, "Thư viện").click();
  await expect(write(page)).toHaveAttribute("href", beside);
});

test("case 7: with no edit in this run it goes to the last opened document", async ({
  page,
}) => {
  await page.goto("/");
  await newChapter(page, "Bến", "");
  await openFound(page);
  await railLink(page, "Tìm kiếm").click();
  await expect(write(page)).toHaveAttribute("href", FOUND);
});

test("case 8: a search result has a way back to the chapter being written", async ({
  page,
}) => {
  const address = await writeColour(page);
  const back = page.getByRole("link", { name: "← Về Chương 3 đang viết" });
  await expect(back).toHaveCount(0);
  await openFound(page);
  await expect(back).toBeVisible();
  await back.click();
  await backAtColour(page, address);
  await expect(back).toHaveCount(0);
});

test("case 8: the way back leaves once the found chapter is edited", async ({
  page,
}) => {
  await writeColour(page);
  await openFound(page);
  const back = page.getByRole("link", { name: /đang viết$/ });
  await expect(back).toBeVisible();
  await page.keyboard.type("Sửa ");
  await saved(page, "Sửa ");
  await expect(back).toHaveCount(0);
});

// Hàng tab của phiếu P-F63: lối về đứng cạnh «←», không đẩy bố cục và ⋯ ra ngoài.
for (const width of [1100, 840])
  test(`case 8: the way back shares the tab row at ${width} px`, async ({
    page,
  }) => {
    await writeColour(page);
    await openFound(page);
    await page.setViewportSize({ width, height: 700 });
    const strip = page.locator("[data-tab-strip]");
    const back = strip.locator("[data-writing-back]");
    await expect(back).toHaveText("← Về Chương 3 đang viết");
    expect(
      await back.evaluate((node) => node.scrollWidth <= node.clientWidth),
    ).toBe(true);
    let edge = 0;
    for (const item of [
      strip.locator("a.back").first(),
      back,
      strip.getByRole("tab").first(),
      strip.getByRole("button", { name: /^Bố cục của tab/ }),
      strip.getByRole("button", { name: "Lệnh của tài liệu" }),
    ]) {
      const at = await item.boundingBox();
      expect(at.x).toBeGreaterThanOrEqual(edge);
      edge = at.x + at.width;
    }
    expect(edge).toBeLessThanOrEqual(width);
  });

// Chương 3 đang được sửa ở khung phụ, khung Chính là kết quả Tìm kiếm: liên kết trùng địa chỉ đang mở.
async function foundBesideColour(page) {
  await writeColour(page);
  await saved(page, "Mắt Hạnh");
  await go(page, FOUND);
  await expect(title(page)).toHaveText("Cầu Bến Gió");
  await expect(editor(page)).toBeFocused();
  await page.getByRole("button", { name: /^Bố cục của tab/ }).click();
  await page
    .getByRole("menuitemradio", { name: "Hai cột", exact: true })
    .click();
  await page
    .locator("[data-panel]:not([inert]) .openers button", {
      hasText: "Màu mắt",
    })
    .first()
    .click();
  await button(page, "Sửa ở đây").click();
  await expect(editor(page)).toHaveText("Mắt Hạnh màu nâu.");
  // Lệnh focus của Tiptap chạy ở khung hình kế: chờ xong để nó không đặt lại con trỏ sau Ctrl+End.
  await page.evaluate(
    () =>
      new Promise((done) =>
        requestAnimationFrame(() => requestAnimationFrame(done)),
      ),
  );
  await page.keyboard.press("Control+End");
  await page.keyboard.type("!");
  await saved(page, "nâu.!");
  await railLink(page, "Tìm kiếm").click();
  await query(page).fill("ông Sáu");
  await button(preview(page), "Mở ở đoạn này").click();
  await expect.poll(() => hash(page)).toBe(FOUND);
  await expect(title(page)).toHaveText("Cầu Bến Gió");
}

for (const way of ["click", "Enter"])
  test(`case 8: with the chapter being written in the other frame, the way back gives the caret back (${way})`, async ({
    page,
  }) => {
    await foundBesideColour(page);
    const back = page.getByRole("link", { name: "← Về Chương 3 đang viết" });
    if (way === "click") await back.click();
    else {
      await back.focus();
      await page.keyboard.press("Enter");
    }
    await expect(editor(page)).toBeFocused();
    await page.keyboard.type("ZZ");
    await expect(editor(page)).toHaveText("Mắt Hạnh màu nâu.!ZZ");
    expect(await hash(page)).toBe(FOUND);
  });

test("case 8: with the chapter being written in a hidden tab, the way back goes to it", async ({
  page,
}) => {
  await foundBesideColour(page);
  await page.keyboard.press("Control+t");
  await expect(editor(page)).toHaveCount(0);
  await page.getByRole("link", { name: "← Về Chương 3 đang viết" }).click();
  await expect(editor(page)).toBeFocused();
  await page.keyboard.type("ZZ");
  await expect(editor(page)).toHaveText("Mắt Hạnh màu nâu.!ZZ");
});

test("case 1: with the chapter being written beside a search result, the entry returns to it from the Library", async ({
  page,
}) => {
  await foundBesideColour(page);
  await railLink(page, "Thư viện").click();
  await write(page).click();
  await expect(editor(page)).toBeFocused();
  await page.keyboard.type("ZZ");
  await expect(editor(page)).toHaveText("Mắt Hạnh màu nâu.!ZZ");
});

const relaunch = (page) =>
  page.evaluate(() => {
    history.replaceState(null, "", "/");
    location.reload();
  });

test("case 9: relaunching into a chapter leads back to its story", async ({
  page,
}) => {
  await writeColour(page);
  await saved(page, "Mắt Hạnh");
  await relaunch(page);
  await expect(title(page)).toHaveText("Màu mắt");
  const back = page.getByRole("link", { name: "Về Truyện" });
  await expect(back).toHaveAttribute("href", STORY);
  await back.click();
  await expect(title(page)).toHaveText("Mùa gió chướng");
});

test("case 9: a chapter opened from the Library still leads back there", async ({
  page,
}) => {
  await writeColour(page);
  await railLink(page, "Thư viện").click();
  await page.getByRole("button", { name: "Viết tiếp", exact: true }).click();
  await expect(title(page)).toHaveText("Màu mắt");
  await expect(page.getByRole("link", { name: "Về Thư viện" })).toHaveAttribute(
    "href",
    "#/library",
  );
});

// Khoảng cách từ giữa dòng có con trỏ tới giữa vùng viết, tính theo chiều cao vùng viết.
const caretPlace = (page) =>
  page.evaluate(() => {
    const area = document
      .querySelector('.tiptap[contenteditable="true"]')
      .closest("[data-frame-body]");
    const box = area.getBoundingClientRect();
    const line = getSelection().getRangeAt(0).getBoundingClientRect();
    return {
      ratio: ((line.top + line.bottom) / 2 - box.top) / box.height,
      top: area.scrollTop,
      text: getSelection().anchorNode.textContent,
    };
  });

for (const width of [1100, 1440])
  test(`case 10: relaunching puts the line being written in the middle at ${width} px`, async ({
    page,
  }) => {
    await page.setViewportSize({ width, height: 800 });
    await page.goto("/");
    await newChapter(page, "Dài", "");
    await typeLines(page, 60);
    await editor(page).locator("p").nth(29).click();
    await page.keyboard.press("End");
    await page.keyboard.type("!");
    await saved(page, "Đoạn 30!");
    await relaunch(page);
    await expect(title(page)).toHaveText("Dài");
    await expect(editor(page)).toBeFocused();
    const place = await caretPlace(page);
    expect(place.text).toBe("Đoạn 30!");
    expect(place.ratio).toBeGreaterThan(0.35);
    expect(place.ratio).toBeLessThan(0.65);
  });

test("case 10: a search result opens with the match in the middle", async ({
  page,
}) => {
  await page.goto("/");
  const address = await newChapter(page, "Dài", "");
  await typeLines(page, 60);
  await saved(page, "Đoạn 60");
  const [context_id, doc_id] = address.split("/").slice(2);
  await page.evaluate(
    (found) => {
      window.searchFound = found;
    },
    { context_id, doc_id, segment_key: "/content/39", offset_utf16: 5 },
  );
  await railLink(page, "Tìm kiếm").click();
  await query(page).fill("ông Sáu");
  await button(preview(page), "Mở ở đoạn này").click();
  await expect(editor(page)).toBeFocused();
  const place = await caretPlace(page);
  expect(place.text).toBe("Đoạn 40");
  expect(place.ratio).toBeGreaterThan(0.35);
  expect(place.ratio).toBeLessThan(0.65);
});

test("case 10: a short chapter does not scroll", async ({ page }) => {
  await writeColour(page);
  await saved(page, "Mắt Hạnh");
  await relaunch(page);
  await expect(editor(page)).toBeFocused();
  expect((await caretPlace(page)).top).toBe(0);
});

test("case 11: in the editor the entry is the current page and gives the caret back", async ({
  page,
}) => {
  const address = await writeColour(page);
  await expect(write(page)).toHaveAttribute("aria-current", "page");
  await expect(write(page)).toHaveAttribute("title", HINT);
  await write(page).click();
  await page.keyboard.type("rất ");
  await expect(editor(page)).toHaveText("Mắt Hạnh màu rất nâu.");
  // Từ bàn phím: tiêu điểm đang ở thanh điều hướng.
  await write(page).focus();
  await page.keyboard.press("Enter");
  await expect(editor(page)).toBeFocused();
  await page.keyboard.type("đậm ");
  await expect(editor(page)).toHaveText("Mắt Hạnh màu rất đậm nâu.");
  expect(await hash(page)).toBe(address);
});

test("case 11: a word being composed is kept once when the entry is clicked", async ({
  page,
}) => {
  await writeColour(page);
  const input = await page.context().newCDPSession(page);
  await input.send("Input.imeSetComposition", {
    text: "rất",
    selectionStart: 3,
    selectionEnd: 3,
  });
  await write(page).click();
  await input.send("Input.insertText", { text: "rất " });
  await expect(editor(page)).toHaveText("Mắt Hạnh màu rất nâu.");
  await expect(editor(page)).toBeFocused();
});

test("case 11: with the edited frame in another tab the entry goes to it", async ({
  page,
}) => {
  await writeColour(page);
  await page.keyboard.press("Control+t");
  await expect(editor(page)).toHaveCount(0);
  await write(page).click();
  await expect(editor(page)).toBeFocused();
  await page.keyboard.type("rất ");
  await expect(editor(page)).toHaveText("Mắt Hạnh màu rất nâu.");
});

// Mở lại app ở một địa chỉ khác, nên chưa tài liệu nào mở bằng Viết tiếp.
async function relaunchAt(page, address) {
  await page.evaluate((next) => {
    history.replaceState(null, "", `/${next}`);
    location.reload();
  }, address);
}

const palette = (page) => page.getByRole("dialog", { name: "Mở nhanh" });

async function quickOpen(page) {
  await page.keyboard.press("Control+p");
  await expect(
    palette(page).getByRole("listbox").getByRole("option").first(),
  ).toContainText("Viết tiếp · Chương 3 · Màu mắt");
}

const RESUME = {
  "a relaunch": relaunch,
  "the Library card": async (page) => {
    await relaunchAt(page, "#/library");
    await page.getByRole("button", { name: "Viết tiếp", exact: true }).click();
  },
  "the empty frame": async (page) => {
    await relaunchAt(page, FOUND);
    await expect(title(page)).toHaveText("Cầu Bến Gió");
    await page.keyboard.press("Control+w");
    await button(page.getByRole("dialog"), "Lưu và đóng tab").click();
    const empty = page
      .locator("[data-panel]:not([inert])")
      .getByRole("group", { name: "Khung trống" });
    await button(empty.first(), "Viết tiếp · Màu mắt").click();
  },
  "the quick open box": async (page) => {
    await relaunchAt(page, FOUND);
    await expect(title(page)).toHaveText("Cầu Bến Gió");
    await expect(editor(page)).toBeFocused();
    await quickOpen(page);
    await page.keyboard.press("Enter");
  },
};

for (const [name, resume] of Object.entries(RESUME))
  test(`case 12: a chapter resumed from ${name} is the one being written before any edit`, async ({
    page,
  }) => {
    const address = await writeColour(page);
    await saved(page, "Mắt Hạnh");
    await resume(page);
    await expect(title(page)).toHaveText("Màu mắt");
    await expect(editor(page)).toBeFocused();
    await openFound(page);
    await expect(
      page.getByRole("link", { name: "← Về Chương 3 đang viết" }),
    ).toHaveAttribute("href", address);
    await railLink(page, "Tìm kiếm").click();
    await expect(write(page)).toHaveAttribute("title", HINT);
    await write(page).click();
    await backAtColour(page, address);
  });

test("case 12: an edit after resuming moves the writing place", async ({
  page,
}) => {
  await writeColour(page);
  await saved(page, "Mắt Hạnh");
  await relaunch(page);
  await expect(title(page)).toHaveText("Màu mắt");
  await expect(editor(page)).toBeFocused();
  await openFound(page);
  await page.keyboard.type("Sửa ");
  await railLink(page, "Tìm kiếm").click();
  await expect(write(page)).toHaveAttribute("href", FOUND);
});

test("case 12: a resume chapter opened beside only to read is not being written", async ({
  page,
}) => {
  await writeColour(page);
  await saved(page, "Mắt Hạnh");
  await relaunchAt(page, FOUND);
  await expect(title(page)).toHaveText("Cầu Bến Gió");
  await expect(editor(page)).toBeFocused();
  await quickOpen(page);
  await page.keyboard.press("Control+Enter");
  await expect(page.locator("[data-frame]")).toHaveCount(2);
  await railLink(page, "Thư viện").click();
  await expect(write(page)).toHaveAttribute("href", FOUND);
});
