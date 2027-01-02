// Hồ sơ Wiki từ Bảng lệnh và ở khung bên của Soạn thảo (phiếu P-F15), trên bộ lệnh mẫu.
import { readFile } from "node:fs/promises";
import { expect, test } from "@playwright/test";
import { sampleIpc } from "./support/sample-ipc.js";

const SAMPLE_KEY = "lilikan.sample";
const LIST = "wikiProfileList";
const LIBRARY = JSON.parse(
  await readFile(
    new URL("../src/lib/samples/workspace.json", import.meta.url),
    "utf8",
  ),
).library_id;
const TITLE = "Bến sáu nhịp";
const TYPES = [
  { code: "character", name: "Nhân vật", hidden: false, builtin: true },
  { code: "place", name: "Địa điểm", hidden: false, builtin: true },
];
const id = (number) =>
  "00000000-0000-0000-0000-" + String(number).padStart(12, "0");

const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const anyPalette = (page) => page.locator("dialog[open]:has([role=combobox])");
const input = (page) => page.locator("dialog[open] [role=combobox]");
const rows = (page) => page.locator("dialog[open] [role=option]");
const headings = (page) =>
  page.locator("dialog[open] [role=group] .heading:visible");
const cells = (page) =>
  page.locator("[data-panel]:not([inert]) [data-cell][data-frame]");
const writing = (page) =>
  page.locator("[data-panel]:not([inert]) .ProseMirror").first();
// Khung hồ sơ đang thấy, theo tên ở đầu khung.
const side = (page, title) =>
  cells(page).filter({
    has: page.locator("section > header .name", { hasText: title }),
  });
const named = (page, title) =>
  side(page, title).getByRole("heading", { level: 2, name: title });
const ipcOf = (page) => sampleIpc(page.evaluate.bind(page));

const profile = (number, title, extra = {}) => ({
  id: id(number),
  title,
  summary: `Tóm tắt ${title}`,
  type_codes: ["character"],
  types: TYPES,
  archived: false,
  shared: false,
  aliases: [],
  other_names: [],
  tags: [],
  updated_utc_ms: 0,
  redirected_from: null,
  sections: [],
  suggestions: [],
  ...extra,
});
// Mục có một trường chữ, và một trường trỏ tới hồ sơ khác khi có `target`.
const section = (code, name, value, target) => ({
  code,
  name,
  parent_code: null,
  hidden: false,
  on_page: true,
  collapsed: false,
  position: 0,
  fields: [
    { name, value: { kind: "text", text: value } },
    ...(target
      ? [
          {
            name: "Cháu",
            value: {
              kind: "ref",
              targets: [
                {
                  id: target.id,
                  title: target.title,
                  archived: false,
                  purged: false,
                  types: [],
                },
              ],
            },
          },
        ]
      : []),
  ].map((field, position) => ({
    code: `${code}-${position}`,
    attribute_id: `${code}-${position}`,
    kind: field.value.kind,
    unit: null,
    hidden: false,
    unreadable: false,
    updated_utc_ms: 0,
    position,
    ...field,
  })),
});
const HANH = profile(22, "Hạnh");
const SAU = profile(21, "Ông Sáu", {
  other_names: [
    { text: "Sáu Đò", merged: false },
    { text: "Lái đò già", merged: true },
  ],
  sections: [section("status", "Màu mắt", "Nâu sẫm", HANH)],
});
const CAST = [SAU, HANH, profile(23, "Con gái Ông Sáu")];

// Một Truyện có hai Chương, đang mở Chương 1 và con trỏ ở giữa câu. `count` nhân hồ sơ đầu lên cho kho lớn.
async function openStudio(
  page,
  { profiles = CAST, count = 0, off = false, library = false } = {},
) {
  await page.setViewportSize({ width: 1440, height: 800 });
  await page.addInitScript(() => {
    globalThis.lilikanSample = { faults: [], held: [], calls: [] };
  });
  await page.goto("/");
  if (library) await button(page, "+ Tạo nháp").click();
  else {
    await button(page, "+ Tạo Truyện").click();
    await button(page, "Chương mới").click();
  }
  await expect(writing(page)).toBeFocused();
  await page.keyboard.type("Mắt màu gì.");
  await expect(page.locator("[data-status-save]")).toContainText(
    "Đã lưu trên máy",
  );
  const [hash, seeded] = await page.evaluate(
    ({ key, profiles, count, library, title }) => {
      const state = JSON.parse(sessionStorage.getItem(key));
      const first = state.chapters.at(-1);
      const story = first.story_id;
      if (!library) {
        const doc = crypto.randomUUID();
        state.docs[doc] = structuredClone(state.docs[first.doc_id]);
        first.title = "Qua cầu";
        state.chapters.push({
          ...first,
          chapter_id: crypto.randomUUID(),
          doc_id: doc,
          title,
          position_no: 2,
          chapter_no: 2,
          sort_key: "000002",
        });
      }
      const many = Array.from({ length: count }, (_, at) => ({
        ...profiles[0],
        id: "00000000-0000-0000-0002-" + String(at).padStart(12, "0"),
        title: `Người ${at}`,
        other_names: [],
        tags: [],
        sections: [],
      }));
      // Truyện đang viết dùng mọi hồ sơ Dùng chung của ca.
      if (!library)
        state.wikiShares = profiles
          .filter(({ shared }) => shared)
          .map(({ id }) => ({ profile_id: id, story_id: story }));
      state.wiki = [...profiles, ...many].map((item) => ({
        ...item,
        scope_id: item.scope_id ?? story,
      }));
      return [location.hash, JSON.stringify(state)];
    },
    { key: SAMPLE_KEY, profiles, count, library, title: TITLE },
  );
  // Rời trang trước khi mẫu cũ kịp ghi đè.
  await page.goto("about:blank");
  await page.addInitScript(
    ([key, value]) => {
      if (sessionStorage.getItem("seeded")) return;
      sessionStorage.setItem("seeded", "1");
      sessionStorage.setItem(key, value);
    },
    [SAMPLE_KEY, seeded],
  );
  await page.goto(`/${off ? "?wiki=off" : ""}${hash}`);
  await expect(writing(page)).toContainText("Mắt màu gì.");
  await writing(page).click();
  await page.keyboard.press("Home");
  for (let step = 0; step < 3; step += 1)
    await page.keyboard.press("ArrowRight");
}

async function openPalette(page, typed, keys = "Control+p") {
  await page.keyboard.press(keys);
  await expect(anyPalette(page)).toBeVisible();
  await expect(anyPalette(page)).not.toContainText("Đang tải…");
  await input(page).fill(typed);
  await expect(anyPalette(page)).not.toContainText("Đang đọc hồ sơ Wiki…");
}
async function openBeside(page, typed, title) {
  await openPalette(page, typed);
  await expect(rows(page).first()).toContainText(title);
  await page.keyboard.press("Control+Enter");
  await expect(named(page, title)).toBeVisible();
}
// Con trỏ còn ở sau chữ «Mắt» và gõ được ngay.
async function typesAtCaret(page) {
  await page.keyboard.type("X");
  await expect(writing(page)).toHaveText("MắtX màu gì.");
}

// Sang Bộ công cụ của Truyện, gạt một công cụ rồi về Soạn thảo.
async function toggleTool(page, name) {
  const story = await page.evaluate(
    (key) => JSON.parse(sessionStorage.getItem(key)).chapters.at(-1).story_id,
    SAMPLE_KEY,
  );
  await page.evaluate((story) => {
    location.hash = `#/p/toolset?story=${story}`;
  }, story);
  await page.getByRole("switch", { name, exact: true }).click();
  await button(page.getByRole("dialog"), "Áp thay đổi").click();
  await expect(page.locator("[data-toast]")).toContainText("Đã áp:");
  await page.goBack();
  await expect(writing(page)).toHaveText("Mắt màu gì.");
}

for (const typed of ["@ông sáu", "@ong sau", "@Sáu Đò"])
  test(`case 1: «${typed}» and Ctrl+Enter reads the profile beside the text`, async ({
    page,
  }) => {
    await openStudio(page);
    await openBeside(page, typed, "Ông Sáu");
    await expect(cells(page)).toHaveCount(2);
    await expect(side(page, "Ông Sáu")).toContainText("Nâu sẫm");
    await typesAtCaret(page);
    // Hỏi lại đúng hồ sơ đó thì tới khung đang mở.
    await openPalette(page, typed);
    await page.keyboard.press("Control+Enter");
    await expect(anyPalette(page)).toHaveCount(0);
    await expect(cells(page)).toHaveCount(2);
  });

test("case 2: Enter opens the page, going back returns to the caret", async ({
  page,
}) => {
  await openStudio(page);
  await openPalette(page, "@ông sáu");
  await page.keyboard.press("Enter");
  await expect(page).toHaveURL(new RegExp(`#/p/wiki-profile\\?id=${SAU.id}$`));
  await expect(
    page.getByRole("heading", { level: 1, name: "Ông Sáu" }),
  ).toBeVisible();
  await button(page, "Quay lại").click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Qua cầu");
  await expect(writing(page)).toBeFocused();
  await typesAtCaret(page);
});

test("case 3: the command palette lists profiles after chapters, quick open needs «@»", async ({
  page,
}) => {
  await openStudio(page);
  await openPalette(page, "sáu", "Control+Shift+P");
  await expect(headings(page)).toHaveText([
    "Chương và tài liệu · 1",
    "Hồ sơ Wiki · 2",
  ]);
  await expect(rows(page).first()).toContainText(TITLE);
  await expect(input(page)).toHaveAttribute(
    "placeholder",
    "Gõ lệnh, tên hồ sơ, số Chương…",
  );
  await page.keyboard.press("Escape");
  await openPalette(page, "sáu");
  await expect(headings(page)).toHaveText(["Chương và tài liệu · 1"]);
  await input(page).fill("@sáu");
  await expect(headings(page)).toHaveText(["Hồ sơ Wiki · 2"]);
  await expect(anyPalette(page)).toContainText("Chỉ hồ sơ Wiki");
  await expect(anyPalette(page)).toContainText("@ Wiki");
  await expect(anyPalette(page)).not.toContainText("# thẻ");
});

test("case 4: two profiles of one name differ by type and place", async ({
  page,
}) => {
  await openStudio(page, {
    profiles: [
      SAU,
      profile(31, "Ông Sáu", { shared: true, scope_id: LIBRARY }),
      profile(32, "Ông Sáu", { type_codes: ["place"] }),
    ],
  });
  await openPalette(page, "@ông sáu");
  const details = await rows(page).locator("small").allTextContents();
  expect(details.toSorted()).toEqual([
    "Hồ sơ Wiki · Nhân vật · Dùng chung",
    expect.stringMatching(/^Hồ sơ Wiki · Nhân vật · Truyện/u),
    expect.stringMatching(/^Hồ sơ Wiki · Địa điểm · Truyện/u),
  ]);
});

test("case 5: with the wiki off there is no profile group and «@» says why", async ({
  page,
}) => {
  await openStudio(page, { off: true });
  await openPalette(page, "sáu", "Control+Shift+P");
  await expect(headings(page)).toHaveText(["Chương và tài liệu · 1"]);
  await input(page).fill("@sáu");
  await expect(rows(page)).toHaveCount(0);
  await expect(anyPalette(page)).toContainText("Wiki đang tắt");
});

test("case 6: a merged name leads to the kept profile, an archived one is absent", async ({
  page,
}) => {
  await openStudio(page, {
    profiles: [SAU, profile(41, "Bà Tư", { archived: true })],
  });
  await openPalette(page, "@bà tư");
  await expect(rows(page)).toHaveCount(0);
  await input(page).fill("@lái đò già");
  await expect(rows(page)).toHaveCount(1);
  await page.keyboard.press("Control+Enter");
  await expect(named(page, "Ông Sáu")).toBeVisible();
});

test("case 7: a narrow window asks first, and the new tab shows the profile", async ({
  page,
}) => {
  await openStudio(page);
  await page.setViewportSize({ width: 1100, height: 800 });
  await openPalette(page, "@ông sáu");
  await page.keyboard.press("Control+Enter");
  const asked = page.getByRole("dialog", {
    name: "Không đủ chỗ để mở thêm khung",
  });
  await expect(asked).toContainText(
    "Vùng viết hiện tại không đủ rộng cho khung Phụ.",
  );
  await page.keyboard.press("Escape");
  await expect(asked).toHaveCount(0);
  await expect(cells(page)).toHaveCount(1);
  await typesAtCaret(page);
  await openPalette(page, "@ông sáu");
  await page.keyboard.press("Control+Enter");
  await button(asked, "Mở ở tab mới").click();
  await expect(named(page, "Ông Sáu")).toBeVisible();
  await expect(cells(page)).toHaveCount(1);
  await expect(page.getByRole("tab", { selected: true })).toContainText(
    "Ông Sáu",
  );
});

for (const name of ["Hủy", "Đóng"])
  test(`P-F88 clicking «${name}» in the no-room question keeps the caret (23)`, async ({
    page,
  }) => {
    await openStudio(page);
    await page.setViewportSize({ width: 1100, height: 800 });
    await openPalette(page, "@ông sáu");
    await page.keyboard.press("Control+Enter");
    const asked = page.getByRole("dialog", {
      name: "Không đủ chỗ để mở thêm khung",
    });
    await button(asked, name).click();
    await typesAtCaret(page);
  });

test("P-F88 clicking «Thay khung Phụ đang mở» keeps the caret (23)", async ({
  page,
}) => {
  await openStudio(page);
  await openBeside(page, "@ông sáu", "Ông Sáu");
  await page.setViewportSize({ width: 1280, height: 600 });
  await openPalette(page, "@hạnh");
  await page.keyboard.press("Control+Enter");
  const asked = page.getByRole("dialog", {
    name: "Không đủ chỗ để mở thêm khung",
  });
  await button(asked, "Thay khung Phụ đang mở").click();
  await expect(named(page, "Hạnh")).toBeVisible();
  await expect(cells(page)).toHaveCount(2);
  await typesAtCaret(page);
});

test("case 8: a link in the frame changes that frame only, by mouse and by keyboard", async ({
  page,
}) => {
  await openStudio(page);
  await openBeside(page, "@ông sáu", "Ông Sáu");
  const before = page.url();
  // Không phải liên kết của trình duyệt nên bấm chuột giữa hay Ctrl+bấm cũng không rời trang.
  await expect(side(page, "Ông Sáu").locator("a[href]")).toHaveCount(0);
  await button(side(page, "Ông Sáu"), "Hạnh").click({
    modifiers: ["Control"],
  });
  await expect(named(page, "Hạnh")).toBeFocused();
  await expect(cells(page)).toHaveCount(2);
  expect(page.url()).toBe(before);
  await expect(writing(page)).toHaveText("Mắt màu gì.");
  // Chỉ dùng bàn phím: F6 tới khung, Tab tới «Soạn».
  await writing(page).click();
  await page.keyboard.press("F6");
  await page.keyboard.press("Tab");
  await expect(button(side(page, "Hạnh"), "Soạn")).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(page).toHaveURL(new RegExp(`#/p/wiki-profile\\?id=${HANH.id}$`));
});

test("case 9: a profile renamed on its page is read again by the frame", async ({
  page,
}) => {
  await openStudio(page);
  await openBeside(page, "@ông sáu", "Ông Sáu");
  await button(side(page, "Ông Sáu"), "Soạn").click();
  await button(page, "Lệnh của hồ sơ").click();
  await page.getByRole("menuitem", { name: "Đổi tên" }).click();
  await page.getByRole("dialog").getByRole("textbox").fill("Ông Sáu Đò");
  await page.keyboard.press("Enter");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(
    "Ông Sáu Đò",
  );
  await button(page, "Quay lại").click();
  await expect(named(page, "Ông Sáu Đò")).toBeVisible();
  await expect(cells(page)).toHaveCount(2);
});

test("case 10: chapters do not wait for 5000 profiles, whose suggestions come within 200 ms", async ({
  page,
}) => {
  await openStudio(page, { count: 5000 });
  await ipcOf(page).hold(LIST);
  await page.keyboard.press("Control+Shift+P");
  await input(page).fill("sáu");
  await expect(rows(page)).toHaveCount(1);
  await expect(rows(page)).toContainText(TITLE);
  await expect(anyPalette(page)).toContainText("Đang đọc hồ sơ Wiki…");
  const [{ command, callNumber }] = await ipcOf(page).held();
  await ipcOf(page).release(command, callNumber);
  await expect(headings(page)).toHaveText([
    "Chương và tài liệu · 1",
    "Hồ sơ Wiki · 2",
  ]);
  // Từ phím gõ tới lúc trình duyệt vẽ xong gợi ý.
  const spent = await input(page).evaluate(async (node) => {
    const times = [];
    for (const typed of ["@n", "@ng", "@người 4", "@người 49", "@ông sáu"]) {
      const started = performance.now();
      node.value = typed;
      node.dispatchEvent(new InputEvent("input", { bubbles: true }));
      await new Promise((resolve) =>
        requestAnimationFrame(() => setTimeout(resolve)),
      );
      times.push(performance.now() - started);
    }
    return times;
  });
  expect(Math.max(...spent)).toBeLessThan(200);
  await expect(rows(page).first()).toContainText("Ông Sáu");
});

test("case 10: a failed profile read is told apart from the chapters and can be retried", async ({
  page,
}) => {
  await openStudio(page);
  await ipcOf(page).fail(LIST, undefined, "db.busy");
  await openPalette(page, "sáu", "Control+Shift+P");
  await expect(rows(page)).toHaveCount(1);
  await expect(rows(page)).toContainText(TITLE);
  const again = anyPalette(page).getByRole("button", { name: "Thử lại" });
  await expect(again).toBeVisible();
  await page.keyboard.press("Tab");
  await expect(again).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(input(page)).toBeFocused();
  await expect(rows(page)).toHaveCount(3);
});

for (const typed of ["zzz", "@zzz"])
  test(`P-F77 row 1: «${typed}» with a failed profile read shows only the error`, async ({
    page,
  }) => {
    await openStudio(page);
    await ipcOf(page).fail(LIST, undefined, "db.busy");
    await openPalette(page, typed, "Control+Shift+P");
    await expect(
      anyPalette(page).getByRole("button", { name: "Thử lại" }),
    ).toBeVisible();
    await expect(rows(page)).toHaveCount(0);
    await expect(anyPalette(page)).not.toContainText("Không có kết quả khớp");
    // Đọc lại được thì câu «không có» mới đúng.
    await button(anyPalette(page), "Thử lại").click();
    await expect(anyPalette(page)).toContainText("Không có kết quả khớp");
  });

test("case 10: Enter pressed while profiles are read opens the first one", async ({
  page,
}) => {
  await openStudio(page);
  await ipcOf(page).hold(LIST);
  await page.keyboard.press("Control+p");
  await expect.poll(() => ipcOf(page).held()).toHaveLength(1);
  await page.keyboard.type("@ông sáu");
  await page.keyboard.press("Control+Enter");
  await expect(anyPalette(page)).toBeVisible();
  const [{ command, callNumber }] = await ipcOf(page).held();
  await ipcOf(page).release(command, callNumber);
  await expect(named(page, "Ông Sáu")).toBeVisible();
});

test("a profile that cannot be read says so in the frame and can be retried", async ({
  page,
}) => {
  await openStudio(page);
  await ipcOf(page).fail("wikiProfileGet", 1, "db.busy");
  await openPalette(page, "@ông sáu");
  await page.keyboard.press("Control+Enter");
  await button(side(page, "Ông Sáu"), "Thử lại").click();
  await expect(named(page, "Ông Sáu")).toBeVisible();
  await expect(writing(page)).toHaveText("Mắt màu gì.");
});

test("case 10b: a Library draft finds shared profiles only", async ({
  page,
}) => {
  await openStudio(page, {
    library: true,
    profiles: [
      profile(31, "Ông Sáu", { shared: true, scope_id: LIBRARY }),
      profile(32, "Ông Sáu Truyện"),
    ],
  });
  await openPalette(page, "@ông sáu");
  await expect(rows(page)).toHaveCount(1);
  await expect(rows(page)).toContainText("Dùng chung");
  await page.keyboard.press("Control+Enter");
  await expect(named(page, "Ông Sáu")).toBeVisible();
  await typesAtCaret(page);
});

test("case 10b: turning the wiki off leaves the open frame saying so, the text unchanged", async ({
  page,
}) => {
  await openStudio(page);
  await openBeside(page, "@ông sáu", "Ông Sáu");
  await toggleTool(page, "Wiki");
  await expect(cells(page)).toHaveCount(2);
  await expect(side(page, "Ông Sáu")).toContainText("Wiki đang tắt.");
  await expect(side(page, "Ông Sáu")).not.toContainText("Nâu sẫm");
  await openPalette(page, "@ông sáu");
  await expect(rows(page)).toHaveCount(0);
  await expect(anyPalette(page)).toContainText("Wiki đang tắt");
});

test("case 11: the status group speaks of a point in time only when facts are on", async ({
  page,
}) => {
  const shared = profile(31, "Bến Gió", {
    shared: true,
    scope_id: LIBRARY,
    sections: [section("status", "Mực nước", "Cạn")],
  });
  await openStudio(page, { profiles: [...CAST, shared] });
  // Đủ cao cho hai khung bên chồng nhau.
  await page.setViewportSize({ width: 1440, height: 900 });
  await openBeside(page, "@bến gió", "Bến Gió");
  const status = (title, name) =>
    side(page, title).getByRole("region", { name, exact: true });
  await expect(status("Bến Gió", "Tình trạng")).toContainText("Cạn");
  await toggleTool(page, "Dữ kiện theo mốc");
  // Hồ sơ Dùng chung đọc cạnh bài thì theo Truyện đang viết, mở thành trang thì theo Thư viện.
  await expect(status("Bến Gió", "Tình trạng tại mốc")).toContainText("Cạn");
  await openBeside(page, "@ông sáu", "Ông Sáu");
  await expect(status("Ông Sáu", "Tình trạng tại mốc")).toContainText(
    "Nâu sẫm",
  );
  await button(side(page, "Bến Gió"), "Soạn").click();
  await expect(
    page.getByRole("region", { name: "Tình trạng", exact: true }),
  ).toContainText("Cạn");
});

// Khung bên đọc công cụ hai lượt khi Truyện đang viết chỉ biết được sau hồ sơ: lượt đầu theo Thư viện, lượt sau theo
// Truyện. Lượt đầu về muộn không được đè lượt sau.
test("P-F77 row 2: a slower answer for the earlier scope does not win", async ({
  page,
}) => {
  const shared = profile(31, "Bến Gió", {
    shared: true,
    scope_id: LIBRARY,
    sections: [section("status", "Mực nước", "Cạn")],
  });
  await openStudio(page, { profiles: [shared] });
  await openBeside(page, "@bến gió", "Bến Gió");
  await toggleTool(page, "Dữ kiện theo mốc");
  const status = (name) =>
    side(page, "Bến Gió").getByRole("region", { name, exact: true });
  await expect(status("Tình trạng tại mốc")).toBeVisible();

  // Lượt hỏi chỗ của bài đầu tiên là của bước khởi động; lượt sau mới cho khung bên biết Truyện.
  await page.addInitScript((id) => {
    globalThis.lilikanSample.faults.push(
      { command: "libDocPlaceGet", callNumber: 2, hold: true },
      {
        command: "cfgScopeGet",
        match: { target: { kind: "library", id } },
        hold: true,
      },
    );
  }, LIBRARY);
  await page.reload();
  const held = async (command) =>
    (await ipcOf(page).held()).filter((call) => call.command === command);
  await expect.poll(() => held("cfgScopeGet")).toHaveLength(1);
  const release = async (command) => {
    for (const call of await held(command))
      await ipcOf(page).release(call.command, call.callNumber);
  };
  await release("libDocPlaceGet");
  await expect
    .poll(async () =>
      (await ipcOf(page).calls()).some(
        ({ command, req, done }) =>
          command === "cfgScopeGet" && req.target.kind === "story" && done,
      ),
    )
    .toBe(true);
  await release("cfgScopeGet");
  await expect(named(page, "Bến Gió")).toBeVisible();
  await expect(status("Tình trạng tại mốc")).toBeVisible();
});

test("a profile link in the wiki page still goes by address", async ({
  page,
}) => {
  await openStudio(page);
  await openPalette(page, "@ông sáu");
  await page.keyboard.press("Enter");
  await expect(
    page.getByRole("link", { name: "Hạnh", exact: true }),
  ).toHaveAttribute("href", `#/p/wiki-profile?id=${HANH.id}`);
});

// Chế độ Tập trung (phiếu P-E87): khung hồ sơ không phải bài viết.
test("focus mode keeps the text, not the profile beside it, and brings both back", async ({
  page,
}) => {
  const exit = page.locator("[data-focus-exit]");
  const shown = page.locator("[data-frame]:not([inert])");
  await openStudio(page);
  await page.keyboard.press("F11");
  await expect(exit).toBeVisible();
  // Mở hồ sơ cạnh bài cần hai khung nên ra khỏi Tập trung trước.
  await openBeside(page, "@ông sáu", "Ông Sáu");
  await expect(exit).toHaveCount(0);
  await expect(shown).toHaveCount(2);
  await side(page, "Ông Sáu").getByText("Nâu sẫm").click();
  await page.keyboard.press("F11");
  await expect(exit).toBeVisible();
  await expect(shown).toHaveCount(1);
  await expect(shown.locator(".ProseMirror")).toHaveText("Mắt màu gì.");
  await page.keyboard.press("Escape");
  await expect(exit).toHaveCount(0);
  await expect(shown).toHaveCount(2);
  await expect(named(page, "Ông Sáu")).toBeVisible();
});

test("a tab holding only a profile has no focus mode", async ({ page }) => {
  await openStudio(page);
  await page.setViewportSize({ width: 1100, height: 800 });
  await openPalette(page, "@ông sáu");
  await page.keyboard.press("Control+Enter");
  await button(page.getByRole("dialog"), "Mở ở tab mới").click();
  await expect(named(page, "Ông Sáu")).toBeVisible();
  await page.keyboard.press("F11");
  await openPalette(page, "tập trung", "Control+Shift+P");
  await expect(
    anyPalette(page).getByRole("option", { name: /^Tập trung/ }),
  ).toHaveCount(0);
  await expect(page.locator("[data-focus-exit]")).toHaveCount(0);
  await expect(named(page, "Ông Sáu")).toBeVisible();
});
